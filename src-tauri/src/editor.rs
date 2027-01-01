//! The book editor: a window per EPUB for editing the files inside it, with a live preview.
//!
//! The book is read into memory when its window opens. Changes typed in the window are kept here
//! (staged) as they are made, so the preview can show them, and are only written to the book file
//! on save. Before every save the file as it was is copied to Pandora's own folder, and the newest
//! few copies of each book are kept.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};

use serde::Serialize;
use tauri::http::{header, Request, Response, StatusCode};
use tauri::{AppHandle, Manager, UriSchemeContext, UriSchemeResponder, WebviewUrl, WebviewWindowBuilder, Wry};
use zip::ZipArchive;

use crate::epub_meta::{attr, opf_path_of};

pub const PROTOCOL: &str = "bookedit";

/// The most of a book that is read into memory. A larger file is refused.
const MAX_BOOK: u64 = 512 * 1024 * 1024;

/// How many copies of each book are kept from before its saves.
const BACKUPS_KEPT: usize = 5;

#[derive(Default)]
pub struct EditorState {
    next_id: AtomicU64,
    books: Mutex<HashMap<String, Editing>>,
}

struct Editing {
    path: PathBuf,
    /// The library the book is in and its id there, for a library book.
    book: Option<(String, i64)>,
    title: String,
    /// The book file as it was opened, or last saved.
    bytes: Vec<u8>,
    /// Text files changed since then, by entry name.
    staged: HashMap<String, String>,
    /// Binary files (pictures, fonts) changed or added since then, by entry name.
    binary: HashMap<String, Vec<u8>>,
    /// Files added since then, which the book file does not have yet.
    added: HashSet<String>,
    /// Files of the book file deleted or renamed away since then.
    removed: HashSet<String>,
    /// The library's cover picture for the book, for the cover tool.
    library_cover: Option<PathBuf>,
}

#[derive(Serialize)]
pub struct EditorEntry {
    name: String,
    size: u64,
    /// text, style, image, font, meta or other.
    kind: &'static str,
    /// Whether it opens as text in the editor.
    editable: bool,
    /// Its place in the reading order, for pages of the book.
    spine: Option<usize>,
}

#[derive(Serialize)]
pub struct EditorBook {
    title: String,
    file_name: String,
    opf: Option<String>,
    entries: Vec<EditorEntry>,
}

/// Opens an editor window for the EPUB at `path`. A book already open in an editor is brought
/// to the front instead of opening twice, so two windows can never save over each other.
pub fn open_window(
    app: &AppHandle,
    path: PathBuf,
    book: Option<(String, i64)>,
    title: String,
    library_cover: Option<PathBuf>,
) -> Result<(), String> {
    let state = app.state::<EditorState>();
    let open_already = state
        .books
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .find(|(_, e)| e.path == path)
        .map(|(label, _)| label.clone());
    if let Some(label) = open_already {
        if let Some(window) = app.get_webview_window(&label) {
            let _ = window.unminimize();
            let _ = window.set_focus();
            return Ok(());
        }
    }
    let bytes = read_book(&path)?;
    check_epub(&bytes)?;
    let label = format!("editor-{}", state.next_id.fetch_add(1, Ordering::Relaxed) + 1);
    state.books.lock().unwrap_or_else(PoisonError::into_inner).insert(
        label.clone(),
        Editing {
            path,
            book,
            title: title.clone(),
            bytes,
            staged: HashMap::new(),
            binary: HashMap::new(),
            added: HashSet::new(),
            removed: HashSet::new(),
            library_cover,
        },
    );
    let built = WebviewWindowBuilder::new(app, &label, WebviewUrl::App("editor".into()))
        .title(format!("Editing {title}"))
        .decorations(false)
        .inner_size(1400.0, 900.0)
        .min_inner_size(800.0, 500.0)
        .build();
    let window = match built {
        Ok(window) => window,
        Err(e) => {
            state.books.lock().unwrap_or_else(PoisonError::into_inner).remove(&label);
            return Err(e.to_string());
        }
    };
    #[cfg(windows)]
    crate::edge::watch(&window);
    #[cfg(not(windows))]
    let _ = window;
    Ok(())
}

/// Lets go of a closed window's book.
pub fn forget(app: &AppHandle, label: &str) {
    app.state::<EditorState>().books.lock().unwrap_or_else(PoisonError::into_inner).remove(label);
}

fn read_book(path: &Path) -> Result<Vec<u8>, String> {
    let size = std::fs::metadata(path).map_err(|_| "The book's file is missing from the library folder".to_string())?.len();
    if size > MAX_BOOK {
        return Err("That book is too large to edit".to_string());
    }
    std::fs::read(path).map_err(|e| format!("The book could not be read: {e}"))
}

fn archive(bytes: &[u8]) -> Result<ZipArchive<Cursor<&[u8]>>, String> {
    ZipArchive::new(Cursor::new(bytes)).map_err(|_| "That file isn't a readable EPUB".to_string())
}

fn entry_bytes(zip: &mut ZipArchive<Cursor<&[u8]>>, name: &str) -> Option<Vec<u8>> {
    let mut entry = zip.by_name(name).ok()?;
    let mut out = Vec::with_capacity(entry.size().min(16 * 1024 * 1024) as usize);
    entry.by_ref().take(MAX_BOOK).read_to_end(&mut out).ok()?;
    Some(out)
}

/// Font obfuscation is the only encryption an ordinary EPUB uses. Anything else listed in
/// encryption.xml means the book's text is locked, and an edited copy would be broken.
const FONT_OBFUSCATION: [&str; 2] = ["http://www.idpf.org/2008/embedding", "http://ns.adobe.com/pdf/enc#RC"];

fn check_epub(bytes: &[u8]) -> Result<(), String> {
    let mut zip = archive(bytes)?;
    let container = entry_bytes(&mut zip, "META-INF/container.xml").ok_or("That file isn't an EPUB")?;
    opf_path_of(&String::from_utf8_lossy(&container)).ok_or("That file isn't an EPUB")?;
    if let Some(locks) = entry_bytes(&mut zip, "META-INF/encryption.xml") {
        let locks = String::from_utf8_lossy(&locks);
        let locked = tags(&locks, "EncryptionMethod")
            .filter_map(|attrs| attr(attrs, "Algorithm"))
            .any(|a| !FONT_OBFUSCATION.contains(&a.as_str()));
        if locked {
            return Err("Book is DRM protected, so it can't be edited.".to_string());
        }
    }
    Ok(())
}

/// The attribute text of every opening tag with the local name `name`, prefix or not.
fn tags<'a>(xml: &'a str, name: &'a str) -> impl Iterator<Item = &'a str> + 'a {
    xml.match_indices('<').filter_map(move |(at, _)| {
        let rest = &xml[at + 1..];
        let end = rest.find('>')?;
        let tag = &rest[..end];
        let (tag_name, attrs) = tag.split_once(|c: char| c.is_whitespace()).unwrap_or((tag.trim_end_matches('/'), ""));
        let local = tag_name.rsplit(':').next().unwrap_or(tag_name);
        (local == name).then_some(attrs)
    })
}

/// A path inside the book, from an href in a file at `base_dir`: decoded, with `.` and `..` worked out.
fn resolve(base_dir: &str, href: &str) -> String {
    let href = href.split('#').next().unwrap_or("");
    let href = percent_encoding::percent_decode_str(href).decode_utf8_lossy();
    let mut parts: Vec<&str> = if base_dir.is_empty() { vec![] } else { base_dir.split('/').collect() };
    for part in href.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    parts.join("/")
}

fn kind_of(name: &str) -> (&'static str, bool) {
    let lower = name.to_ascii_lowercase();
    let ext = lower.rsplit('.').next().unwrap_or("");
    match ext {
        "xhtml" | "html" | "htm" => ("text", true),
        "css" => ("style", true),
        "svg" => ("image", true),
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" => ("image", false),
        "ttf" | "otf" | "woff" | "woff2" => ("font", false),
        "opf" | "ncx" | "xml" => ("meta", true),
        "txt" => ("other", true),
        _ if lower == "mimetype" => ("meta", false),
        _ => ("other", false),
    }
}

fn media_type(name: &str) -> &'static str {
    let lower = name.to_ascii_lowercase();
    match lower.rsplit('.').next().unwrap_or("") {
        "xhtml" => "application/xhtml+xml",
        "html" | "htm" => "text/html",
        "css" => "text/css",
        "svg" => "image/svg+xml",
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "xml" | "opf" | "ncx" => "application/xml",
        "txt" => "text/plain",
        _ => "application/octet-stream",
    }
}

fn with_book<T>(app: &AppHandle, label: &str, f: impl FnOnce(&mut Editing) -> Result<T, String>) -> Result<T, String> {
    let state = app.state::<EditorState>();
    let mut books = state.books.lock().unwrap_or_else(PoisonError::into_inner);
    let book = books.get_mut(label).ok_or("This window has no book")?;
    f(book)
}

/// The window's book: its files, in the order the editor lists them.
pub fn load(app: &AppHandle, label: &str) -> Result<EditorBook, String> {
    with_book(app, label, |book| {
        let mut zip = archive(&book.bytes)?;
        let container = entry_bytes(&mut zip, "META-INF/container.xml").unwrap_or_default();
        let opf = opf_path_of(&String::from_utf8_lossy(&container)).map(|p| resolve("", &p));
        // The reading order comes from the OPF's spine, through its manifest.
        let mut spine: HashMap<String, usize> = HashMap::new();
        if let Some(opf) = &opf {
            let text = current_text(book, &mut zip, opf).unwrap_or_default();
            let dir = opf.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
            let hrefs: HashMap<String, String> = tags(&text, "item")
                .filter_map(|attrs| Some((attr(attrs, "id")?, resolve(dir, &attr(attrs, "href")?))))
                .collect();
            for (i, idref) in tags(&text, "itemref").filter_map(|attrs| attr(attrs, "idref")).enumerate() {
                if let Some(name) = hrefs.get(&idref) {
                    spine.entry(name.clone()).or_insert(i);
                }
            }
        }
        let mut entries = Vec::new();
        for i in 0..zip.len() {
            let Ok(entry) = zip.by_index_raw(i) else { continue };
            let Ok(name) = entry.name().map(|n| n.to_string()) else { continue };
            if name.ends_with('/') || book.removed.contains(&name) {
                continue;
            }
            let (kind, editable) = kind_of(&name);
            entries.push(EditorEntry { spine: spine.get(&name).copied(), size: entry.size(), name, kind, editable });
        }
        let mut added: Vec<&String> = book.added.iter().collect();
        added.sort();
        for name in added {
            let (kind, editable) = kind_of(name);
            let size = book.binary.get(name).map(|b| b.len()).or_else(|| book.staged.get(name).map(|t| t.len())).unwrap_or(0) as u64;
            entries.push(EditorEntry { spine: spine.get(name).copied(), size, name: name.clone(), kind, editable });
        }
        let file_name = book.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        Ok(EditorBook { title: book.title.clone(), file_name, opf, entries })
    })
}

/// One text file of the book, with any change not yet saved.
pub fn read(app: &AppHandle, label: &str, name: &str) -> Result<String, String> {
    with_book(app, label, |book| {
        if let Some(text) = book.staged.get(name) {
            return Ok(text.clone());
        }
        // A file added since the book was opened starts out empty.
        if book.added.contains(name) {
            return Ok(String::new());
        }
        if book.removed.contains(name) {
            return Err(format!("{name} is not in the book"));
        }
        let bytes = entry_bytes(&mut archive(&book.bytes)?, name).ok_or_else(|| format!("{name} is not in the book"))?;
        let text = String::from_utf8(bytes).map_err(|_| format!("{name} is not UTF-8 text, so it can't be edited here"))?;
        // A byte order mark would show as a stray character at the start.
        Ok(text.strip_prefix('\u{feff}').map(str::to_string).unwrap_or(text))
    })
}

/// One text file as it is in the saved book, empty for a file added since. The editor compares
/// against this to know which files have unsaved changes.
pub fn saved(app: &AppHandle, label: &str, name: &str) -> Result<String, String> {
    with_book(app, label, |book| {
        if book.added.contains(name) && !book.removed.contains(name) {
            return Ok(String::new());
        }
        let Some(bytes) = entry_bytes(&mut archive(&book.bytes)?, name) else {
            return Ok(String::new());
        };
        let text = String::from_utf8_lossy(&bytes).into_owned();
        Ok(text.strip_prefix('\u{feff}').map(str::to_string).unwrap_or(text))
    })
}

/// Keeps a change to a text file for the preview and the next save. A file changed back to how
/// it is in the book is no longer counted as changed.
pub fn stage(app: &AppHandle, label: &str, name: String, text: String) -> Result<(), String> {
    with_book(app, label, |book| {
        let original = match entry_bytes(&mut archive(&book.bytes)?, &name) {
            Some(bytes) => bytes,
            None if book.added.contains(&name) => Vec::new(),
            None => return Err(format!("{name} is not in the book")),
        };
        let original = String::from_utf8_lossy(&original);
        if original.strip_prefix('\u{feff}').unwrap_or(&original) == text && !book.added.contains(&name) {
            book.staged.remove(&name);
        } else {
            book.staged.insert(name, text);
        }
        Ok(())
    })
}

/// Every page, stylesheet and XML file of the book tidied, with changes not yet saved. Files that
/// are already tidy, or that could not be tidied safely, are left out.
pub fn beautify_all(app: &AppHandle, label: &str) -> Result<Vec<(String, String)>, String> {
    let files: Vec<(String, String)> = with_book(app, label, |book| {
        let mut zip = archive(&book.bytes)?;
        let mut out = Vec::new();
        for name in all_paths(book, &mut zip) {
            let (kind, editable) = kind_of(&name);
            if !editable || kind == "other" {
                continue;
            }
            if let Some(text) = current_text(book, &mut zip, &name) {
                out.push((name, text));
            }
        }
        Ok(out)
    })?;
    Ok(files.into_iter().filter_map(|(name, text)| crate::beautify::beautify(&name, &text).map(|tidy| (name, tidy))).collect())
}

/// Every file in the book as the editor has it: the book file's, less any deleted or renamed
/// away, and any added since.
fn all_paths(book: &Editing, zip: &mut ZipArchive<Cursor<&[u8]>>) -> Vec<String> {
    let mut out: Vec<String> = (0..zip.len())
        .filter_map(|i| zip.by_index_raw(i).and_then(|e| Ok(e.name()?.to_string())).ok())
        .filter(|name| !name.ends_with('/') && !book.removed.contains(name))
        .collect();
    let mut added: Vec<String> = book.added.iter().filter(|n| !out.contains(n)).cloned().collect();
    added.sort();
    out.extend(added);
    out
}

/// A text file of the book as the editor has it: with changes not yet saved, and without a byte
/// order mark. Nothing for a file that is missing or not UTF-8.
fn current_text(book: &Editing, zip: &mut ZipArchive<Cursor<&[u8]>>, name: &str) -> Option<String> {
    if let Some(text) = book.staged.get(name) {
        return Some(text.clone());
    }
    if book.removed.contains(name) || book.added.contains(name) {
        return None;
    }
    let text = String::from_utf8(entry_bytes(zip, name)?).ok()?;
    Some(text.strip_prefix('\u{feff}').map(str::to_string).unwrap_or(text))
}

/// What the TOC tools need of the book: its pages in reading order, its NCX and nav documents
/// (found through the OPF), and the text of each.
fn toc_book(book: &Editing) -> Result<crate::toc::Book, String> {
    let mut zip = archive(&book.bytes)?;
    let container = entry_bytes(&mut zip, "META-INF/container.xml").unwrap_or_default();
    let opf = opf_path_of(&String::from_utf8_lossy(&container)).map(|p| resolve("", &p)).ok_or("The book has no OPF")?;
    let text = current_text(book, &mut zip, &opf).ok_or("The book's OPF could not be read")?;
    let dir = opf.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    // Each manifest item's path, media type and properties, by its id.
    let mut items: HashMap<String, (String, String, String)> = HashMap::new();
    let mut ncx = None;
    let mut nav = None;
    for attrs in tags(&text, "item") {
        let (Some(id), Some(href)) = (attr(attrs, "id"), attr(attrs, "href")) else { continue };
        let path = resolve(dir, &href);
        let media = attr(attrs, "media-type").unwrap_or_default();
        let props = attr(attrs, "properties").unwrap_or_default();
        if media == "application/x-dtbncx+xml" && ncx.is_none() {
            ncx = Some(path.clone());
        }
        if props.split_whitespace().any(|p| p == "nav") {
            nav = Some(path.clone());
        }
        items.insert(id, (path, media, props));
    }
    // The spine can name its NCX itself, which wins over guessing by media type.
    if let Some(toc_id) = tags(&text, "spine").next().and_then(|attrs| attr(attrs, "toc")) {
        if let Some((path, _, _)) = items.get(&toc_id) {
            ncx = Some(path.clone());
        }
    }
    let spine: Vec<String> = tags(&text, "itemref")
        .filter(|attrs| attr(attrs, "linear").as_deref() != Some("no"))
        .filter_map(|attrs| items.get(&attr(attrs, "idref")?).map(|(path, _, _)| path.clone()))
        .collect();
    let mut files = HashMap::new();
    for name in spine.iter().chain(ncx.iter()).chain(nav.iter()) {
        if !files.contains_key(name) {
            if let Some(text) = current_text(book, &mut zip, name) {
                files.insert(name.clone(), text);
            }
        }
    }
    Ok(crate::toc::Book { files, spine, ncx, nav })
}

/// The book's TOC as it is now.
pub fn toc_read(app: &AppHandle, label: &str) -> Result<crate::toc::Read, String> {
    with_book(app, label, |book| Ok(crate::toc::read(&toc_book(book)?)))
}

/// A TOC generated from the book's pages, for the TOC editor to show. Nothing in the book changes.
pub fn toc_generate(app: &AppHandle, label: &str, mode: &str, number: bool) -> Result<Vec<crate::toc::Entry>, String> {
    let book = with_book(app, label, |book| toc_book(book))?;
    Ok(crate::toc::generate(&book, mode, number))
}

/// The files that change for `entries` to become the book's TOC, with their new text. The editor
/// applies them as ordinary edits, so they can be undone and are only written on save.
pub fn toc_apply(app: &AppHandle, label: &str, entries: &[crate::toc::Entry]) -> Result<Vec<(String, String)>, String> {
    let book = with_book(app, label, |book| toc_book(book))?;
    crate::toc::apply(&book, entries)
}

/// The OPF's path and text, as the editor has it.
fn opf_of(book: &Editing, zip: &mut ZipArchive<Cursor<&[u8]>>) -> Result<(String, String), String> {
    let container = entry_bytes(zip, "META-INF/container.xml").unwrap_or_default();
    let opf = opf_path_of(&String::from_utf8_lossy(&container)).map(|p| resolve("", &p)).ok_or("The book has no OPF")?;
    let text = current_text(book, zip, &opf).ok_or("The book's OPF could not be read")?;
    Ok((opf, text))
}

#[derive(Serialize)]
pub struct CoverInfo {
    #[serde(flatten)]
    found: crate::cover::Info,
    /// Whether the library has a cover picture for the book.
    library_cover: bool,
}

/// Where the book's cover image and page are now.
pub fn cover_info(app: &AppHandle, label: &str) -> Result<CoverInfo, String> {
    with_book(app, label, |book| {
        let zip = RefCell::new(archive(&book.bytes)?);
        let (opf_path, opf) = opf_of(book, &mut zip.borrow_mut())?;
        let found = crate::cover::info(&opf_path, &opf, &|name| current_text(book, &mut zip.borrow_mut(), name));
        Ok(CoverInfo { found, library_cover: book.library_cover.as_ref().is_some_and(|p| p.is_file()) })
    })
}

/// Gives the book a cover picture and a cover page showing it. The picture comes from the
/// library (`library`), a file (`file`, at `path`), or is the one the book has (`current`). New
/// pictures and files are kept in the editor; the changed text files are given back for the
/// editor to apply as edits, like the TOC tool's.
pub fn cover_apply(app: &AppHandle, label: &str, source: &str, path: Option<String>) -> Result<Vec<(String, String)>, String> {
    let library_cover = with_book(app, label, |book| Ok(book.library_cover.clone()))?;
    let picture = match source {
        "current" => None,
        "library" => {
            let file = library_cover.ok_or("The library has no cover for this book")?;
            let bytes = std::fs::read(&file).map_err(|_| "The library's cover could not be read".to_string())?;
            Some(crate::library::cover_for_library(bytes)?)
        }
        "file" => {
            let file = path.ok_or("No picture was chosen")?;
            let bytes = std::fs::read(&file).map_err(|e| format!("{file} could not be read: {e}"))?;
            Some(crate::library::cover_for_library(bytes)?)
        }
        _ => return Err("Unknown cover source".to_string()),
    };
    with_book(app, label, |book| {
        let zip = RefCell::new(archive(&book.bytes)?);
        let (opf_path, opf) = opf_of(book, &mut zip.borrow_mut())?;
        let paths: HashSet<String> = all_paths(book, &mut zip.borrow_mut()).into_iter().collect();
        let plan = crate::cover::plan(
            &opf_path,
            &opf,
            &paths,
            &|name| current_text(book, &mut zip.borrow_mut(), name),
            &|name| book.binary.get(name).cloned().or_else(|| entry_bytes(&mut zip.borrow_mut(), name)),
            picture,
        )?;
        drop(zip);
        for name in &plan.new_files {
            book.added.insert(name.clone());
        }
        for (name, bytes) in plan.pictures {
            book.binary.insert(name, bytes);
        }
        Ok(plan.texts)
    })
}

// ---- File management

/// What the file tools need of the book: every file, and the text of each that can hold links.
fn files_book(book: &Editing, zip: &mut ZipArchive<Cursor<&[u8]>>) -> Result<crate::files::Book, String> {
    let (opf_path, _) = opf_of(book, zip)?;
    let paths: Vec<String> = all_paths(book, zip);
    let mut texts = HashMap::new();
    for name in &paths {
        let ext = name.to_ascii_lowercase().rsplit('.').next().unwrap_or("").to_string();
        if matches!(ext.as_str(), "xhtml" | "html" | "htm" | "css" | "svg" | "opf" | "ncx" | "xml") {
            if let Some(text) = current_text(book, zip, name) {
                texts.insert(name.clone(), text);
            }
        }
    }
    Ok(crate::files::Book { opf_path, paths: paths.into_iter().collect(), texts })
}

#[derive(Serialize)]
pub struct FileChange {
    /// The file the operation was about, at its new place for a rename or an added file.
    path: String,
    /// Text files that changed, with their new text, for the editor to apply as edits.
    changes: Vec<(String, String)>,
}

/// Keeps what an operation changed, and gives back the changed text files for the editor.
fn keep(book: &mut Editing, plan: crate::files::Plan) -> FileChange {
    for name in &plan.removed {
        book.added.remove(name);
        book.staged.remove(name);
        book.binary.remove(name);
        book.removed.insert(name.clone());
    }
    for name in &plan.added {
        book.added.insert(name.clone());
    }
    for (name, bytes) in plan.binary {
        book.binary.insert(name, bytes);
    }
    for (name, text) in &plan.texts {
        book.staged.insert(name.clone(), text.clone());
    }
    FileChange { path: plan.path, changes: plan.texts }
}

/// The files that link to a file, the OPF left out, so a delete can say which links will break.
pub fn file_links(app: &AppHandle, label: &str, name: &str) -> Result<Vec<String>, String> {
    with_book(app, label, |book| {
        let mut zip = archive(&book.bytes)?;
        Ok(crate::files::linked_from(&files_book(book, &mut zip)?, name))
    })
}

/// Renames a file in its folder, and every link to it in the book.
pub fn file_rename(app: &AppHandle, label: &str, name: &str, new_name: &str) -> Result<FileChange, String> {
    with_book(app, label, |book| {
        let mut zip = archive(&book.bytes)?;
        let files = files_book(book, &mut zip)?;
        let mut plan = crate::files::rename(&files, name, new_name)?;
        // A picture or font moves with its bytes.
        if !files.texts.contains_key(name) && plan.path != name {
            let bytes = book.binary.get(name).cloned().or_else(|| entry_bytes(&mut zip, name)).ok_or_else(|| format!("{name} could not be read"))?;
            plan.binary.push((plan.path.clone(), bytes));
        }
        drop(zip);
        Ok(keep(book, plan))
    })
}

/// Deletes a file, out of the OPF and the TOC.
pub fn file_delete(app: &AppHandle, label: &str, name: &str) -> Result<FileChange, String> {
    with_book(app, label, |book| {
        let mut zip = archive(&book.bytes)?;
        let files = files_book(book, &mut zip)?;
        drop(zip);
        let toc = toc_book(book).ok();
        let plan = crate::files::delete(&files, name, toc.as_ref())?;
        Ok(keep(book, plan))
    })
}

/// Adds a file: a blank page (`page`, after the page `after`), an empty stylesheet (`style`), or
/// a file from disk (`file`, at `path`).
pub fn file_add(app: &AppHandle, label: &str, kind: &str, path: Option<String>, after: Option<String>) -> Result<FileChange, String> {
    let new = match kind {
        "page" => crate::files::New::Page { after },
        "style" => crate::files::New::Stylesheet,
        "file" => {
            let path = path.ok_or("No file was chosen")?;
            let bytes = std::fs::read(&path).map_err(|e| format!("{path} could not be read: {e}"))?;
            let name = Path::new(&path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "file".to_string());
            crate::files::New::File { name, bytes }
        }
        _ => return Err("Unknown kind of file".to_string()),
    };
    with_book(app, label, |book| {
        let mut zip = archive(&book.bytes)?;
        let files = files_book(book, &mut zip)?;
        drop(zip);
        let plan = crate::files::add(&files, new)?;
        Ok(keep(book, plan))
    })
}

/// Writes every staged change into the book file. The old file is copied to the backups first,
/// and the new one has to open as an EPUB before it replaces the book. Gives back the book's
/// library and id, and its new size, so the library's record of the file can be updated.
pub fn save(app: &AppHandle, label: &str, backups: &Path) -> Result<(Option<(String, i64)>, u64), String> {
    let (path, bytes, changes, book) = with_book(app, label, |book| {
        let changes = Changes {
            staged: book.staged.clone(),
            binary: book.binary.clone(),
            added: book.added.clone(),
            removed: book.removed.clone(),
        };
        Ok((book.path.clone(), book.bytes.clone(), changes, book.book.clone()))
    })?;
    if changes.staged.is_empty() && changes.binary.is_empty() && changes.added.is_empty() && changes.removed.is_empty() {
        return Ok((book, bytes.len() as u64));
    }
    let new = rebuild(&bytes, &changes)?;
    check_epub(&new)?;
    backup(backups, &path, &bytes)?;
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".pandora-tmp");
    let tmp = PathBuf::from(tmp);
    let written = std::fs::write(&tmp, &new).and_then(|_| std::fs::rename(&tmp, &path));
    if let Err(e) = written {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("The book file could not be replaced: {e}"));
    }
    let size = new.len() as u64;
    with_book(app, label, |book| {
        book.bytes = new;
        // Anything typed while the save ran stays staged for the next one.
        book.staged.retain(|name, text| changes.staged.get(name) != Some(text));
        book.binary.retain(|name, bytes| changes.binary.get(name) != Some(bytes));
        book.added.retain(|name| !changes.added.contains(name));
        book.removed.retain(|name| !changes.removed.contains(name));
        Ok(())
    })?;
    Ok((book, size))
}

/// Everything changed in a book since it was opened or last saved.
struct Changes {
    staged: HashMap<String, String>,
    binary: HashMap<String, Vec<u8>>,
    added: HashSet<String>,
    removed: HashSet<String>,
}

/// A copy of the book with the changed files in place of their old versions and the added ones
/// at the end. Everything else is copied as it is, untouched, mimetype first as an EPUB needs.
fn rebuild(bytes: &[u8], changes: &Changes) -> Result<Vec<u8>, String> {
    let mut zin = archive(bytes)?;
    let mut zout = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let deflate = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    // Pictures are compressed already, so they are stored as they are.
    let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let write = |zout: &mut zip::ZipWriter<Cursor<Vec<u8>>>, name: &str| -> Result<bool, String> {
        if let Some(bytes) = changes.binary.get(name) {
            zout.start_file(name, stored).map_err(|e| e.to_string())?;
            zout.write_all(bytes).map_err(|e| e.to_string())?;
        } else if let Some(text) = changes.staged.get(name) {
            zout.start_file(name, deflate).map_err(|e| e.to_string())?;
            zout.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
        } else {
            return Ok(false);
        }
        Ok(true)
    };
    let mut written = HashSet::new();
    for i in 0..zin.len() {
        let name = zin.by_index_raw(i).map_err(|e| e.to_string())?.name().map_err(|e| e.to_string())?.to_string();
        // A deleted or renamed file is left out, unless a new file now has its name.
        if changes.removed.contains(&name) && !changes.added.contains(&name) {
            continue;
        }
        if !write(&mut zout, &name)? {
            let entry = zin.by_index_raw(i).map_err(|e| e.to_string())?;
            zout.raw_copy_file(entry).map_err(|e| e.to_string())?;
        }
        written.insert(name);
    }
    let mut added: Vec<&String> = changes.added.iter().filter(|n| !written.contains(*n)).collect();
    added.sort();
    for name in added {
        if !write(&mut zout, name)? {
            // An added text file nothing was typed into yet.
            zout.start_file(name.as_str(), deflate).map_err(|e| e.to_string())?;
        }
    }
    Ok(zout.finish().map_err(|e| e.to_string())?.into_inner())
}

/// Copies the book as it was before a save into its own folder of backups, and keeps only the newest few.
fn backup(backups: &Path, path: &Path, bytes: &[u8]) -> Result<(), String> {
    let stem: String = path
        .file_stem()
        .map(|s| s.to_string_lossy().chars().filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-').take(40).collect())
        .unwrap_or_default();
    let dir = backups.join(format!("{} {:016x}", stem.trim(), fnv1a(path.to_string_lossy().as_bytes())));
    std::fs::create_dir_all(&dir).map_err(|e| format!("The backup could not be made: {e}"))?;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    std::fs::write(dir.join(format!("{now}.epub")), bytes).map_err(|e| format!("The backup could not be made: {e}"))?;
    let mut copies: Vec<PathBuf> = std::fs::read_dir(&dir)
        .map(|r| r.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "epub")).collect())
        .unwrap_or_default();
    // The names are times, so sorting them puts the oldest first.
    copies.sort();
    let extra = copies.len().saturating_sub(BACKUPS_KEPT);
    for old in copies.into_iter().take(extra) {
        let _ = std::fs::remove_file(old);
    }
    Ok(())
}

/// FNV-1a, a hash that stays the same across Rust versions, so a book keeps its backup folder.
fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

/// Serves `bookedit://localhost/<window label>/<entry name>` for the preview, with changes not
/// yet saved. Nothing the book holds may run code, and nothing is cached, so every reload shows
/// the newest text.
pub fn protocol(ctx: UriSchemeContext<'_, Wry>, request: Request<Vec<u8>>, responder: UriSchemeResponder) {
    let app = ctx.app_handle().clone();
    let raw = request.uri().path().trim_start_matches('/').to_string();
    std::thread::spawn(move || {
        let decoded = percent_encoding::percent_decode_str(&raw).decode_utf8_lossy().to_string();
        let response = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match decoded.split_once('/') {
            Some((label, name)) => serve(&app, label, name),
            None => Err(StatusCode::BAD_REQUEST),
        }))
        .unwrap_or(Err(StatusCode::INTERNAL_SERVER_ERROR));
        responder.respond(response.unwrap_or_else(|status| Response::builder().status(status).body(Vec::new()).unwrap()));
    });
}

fn serve(app: &AppHandle, label: &str, name: &str) -> Result<Response<Vec<u8>>, StatusCode> {
    let state = app.state::<EditorState>();
    let books = state.books.lock().unwrap_or_else(PoisonError::into_inner);
    let book = books.get(label).ok_or(StatusCode::NOT_FOUND)?;
    if book.removed.contains(name) && !book.added.contains(name) {
        return Err(StatusCode::NOT_FOUND);
    }
    let data = match book.binary.get(name).cloned().or_else(|| book.staged.get(name).map(|t| t.clone().into_bytes())) {
        Some(data) => data,
        None => {
            let mut zip = archive(&book.bytes).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            entry_bytes(&mut zip, name).ok_or(StatusCode::NOT_FOUND)?
        }
    };
    Response::builder()
        .header(header::CONTENT_TYPE, media_type(name))
        .header(header::CACHE_CONTROL, "no-store")
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .header(
            "Content-Security-Policy",
            "default-src 'self' data: blob:; style-src 'self' 'unsafe-inline' data:; script-src 'none'; object-src 'none'",
        )
        .body(data)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hrefs_resolve_inside_the_book() {
        assert_eq!(resolve("OEBPS", "Text/ch%201.xhtml#top"), "OEBPS/Text/ch 1.xhtml");
        assert_eq!(resolve("OEBPS/Text", "../Styles/a.css"), "OEBPS/Styles/a.css");
        assert_eq!(resolve("", "./content.opf"), "content.opf");
    }

    #[test]
    fn tags_are_found_with_or_without_a_prefix() {
        let opf = r#"<opf:item id="a" href="x.xhtml"/><item id="b" href="y.xhtml" /><itemref idref="a"/>"#;
        let ids: Vec<_> = tags(opf, "item").filter_map(|a| attr(a, "id")).collect();
        assert_eq!(ids, ["a", "b"]);
        assert_eq!(tags(opf, "itemref").count(), 1);
    }

    #[test]
    fn a_rebuilt_book_keeps_everything_but_the_changes() {
        let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        z.start_file("mimetype", stored).unwrap();
        z.write_all(b"application/epub+zip").unwrap();
        z.start_file("a.xhtml", stored).unwrap();
        z.write_all(b"old").unwrap();
        z.start_file("b.css", stored).unwrap();
        z.write_all(b"keep").unwrap();
        let bytes = z.finish().unwrap().into_inner();
        let changes = Changes {
            staged: HashMap::from([("a.xhtml".to_string(), "new".to_string()), ("c.xhtml".to_string(), "added".to_string())]),
            binary: HashMap::from([("b.jpg".to_string(), vec![1, 2, 3])]),
            removed: HashSet::new(),
            added: HashSet::from(["c.xhtml".to_string(), "b.jpg".to_string()]),
        };
        let out = rebuild(&bytes, &changes).unwrap();
        let mut zip = archive(&out).unwrap();
        assert_eq!(zip.by_index(0).unwrap().name().unwrap(), "mimetype");
        assert_eq!(zip.by_index(0).unwrap().compression(), zip::CompressionMethod::Stored);
        assert_eq!(entry_bytes(&mut zip, "a.xhtml").unwrap(), b"new");
        assert_eq!(entry_bytes(&mut zip, "b.css").unwrap(), b"keep");
        assert_eq!(entry_bytes(&mut zip, "b.jpg").unwrap(), [1, 2, 3]);
        assert_eq!(entry_bytes(&mut zip, "c.xhtml").unwrap(), b"added");
        assert_eq!(zip.len(), 5);
    }
}
