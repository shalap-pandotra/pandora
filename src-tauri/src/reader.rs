use std::collections::HashMap;
use std::fs::File;
use std::io::{Cursor, Read, Seek};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use serde::{Deserialize, Serialize};
use tauri::http::{header, Request, Response, StatusCode};
use tauri::{AppHandle, Emitter, Manager, UriSchemeContext, UriSchemeResponder, WebviewUrl, WebviewWindowBuilder, Wry};
use zip::ZipArchive;

type Archive = Arc<Mutex<ZipArchive<Cursor<Vec<u8>>>>>;

#[derive(Default)]
pub struct ReaderState {
    next_id: AtomicU64,
    // The file each window shows, kept for as long as the window lives. If its page is
    // loaded again (a reload), it opens the same book again rather than finding nothing.
    files: Mutex<HashMap<String, PathBuf>>,
    // The calibre uuid of the book each window shows, when it came from a library.
    uuids: Mutex<HashMap<String, String>>,
    // What each window showed before its last replace, so a swap that fails can be undone.
    previous: Mutex<HashMap<String, (PathBuf, Option<String>)>>,
    open: Mutex<HashMap<String, Archive>>,
    // Read from disk the first time they are needed.
    settings: Mutex<Option<Settings>>,
    positions: Mutex<Option<HashMap<String, Position>>>,
    books: Mutex<Option<HashMap<String, BookSettings>>>,
}

#[derive(Serialize)]
pub struct Entry {
    name: String,
    size: u64,
}

#[derive(Serialize)]
pub struct OpenedBook {
    path: String,
    file_name: String,
    entries: Vec<Entry>,
    book_uuid: Option<String>,
    book_title: Option<String>,
}

impl OpenedBook {
    /// The calibre uuid of the book, when it came from a library.
    pub fn book_uuid(&self) -> Option<&str> {
        self.book_uuid.as_deref()
    }

    pub fn set_book_title(&mut self, title: Option<String>) {
        self.book_title = title;
    }
}

pub const PROTOCOL: &str = "book";

fn check_file(app: &AppHandle, path: &std::path::Path) -> Result<(), String> {
    if !path.is_file() {
        return Err("That file is missing".to_string());
    }
    let readable = crate::book_cache::readable(app, path)?;
    let file = File::open(&readable).map_err(|e| e.to_string())?;
    let mut archive = ZipArchive::new(file).map_err(|_| "That file isn't a readable EPUB".to_string())?;
    check_epub(&mut archive)
}
/// Opens a reader window for the file at `path`. The window loads the file itself once it is ready.
/// A file that cannot be shown is refused here, before any window opens for it.
pub fn open_window(app: &AppHandle, path: PathBuf, uuid: Option<String>) -> Result<(), String> {
    check_file(app, &path)?;
    let state = app.state::<ReaderState>();
    let label = format!("reader-{}", state.next_id.fetch_add(1, Ordering::Relaxed) + 1);
    if let Some(uuid) = uuid {
        state.uuids.lock().unwrap_or_else(PoisonError::into_inner).insert(label.clone(), uuid);
    }
    state.files.lock().unwrap_or_else(PoisonError::into_inner).insert(label.clone(), path);
    let built = WebviewWindowBuilder::new(app, &label, WebviewUrl::App("reader".into()))
        .title("Pandora Reader")
        .decorations(false)
        .inner_size(720.0, 900.0)
        .min_inner_size(400.0, 400.0)
        .build();
    let window = match built {
        Ok(window) => window,
        Err(e) => {
            state.uuids.lock().unwrap_or_else(PoisonError::into_inner).remove(&label);
            state.files.lock().unwrap_or_else(PoisonError::into_inner).remove(&label);
            return Err(e.to_string());
        }
    };
    #[cfg(windows)]
    crate::edge::watch(&window);
    #[cfg(not(windows))]
    let _ = window;
    Ok(())
}

/// The file a reader window shows, and the book's calibre uuid when it came from a library.
pub fn current(app: &AppHandle, label: &str) -> Option<(PathBuf, Option<String>)> {
    let state = app.state::<ReaderState>();
    let path = state.files.lock().unwrap_or_else(PoisonError::into_inner).get(label).cloned()?;
    let uuid = state.uuids.lock().unwrap_or_else(PoisonError::into_inner).get(label).cloned();
    Some((path, uuid))
}

/// The most of a book that is read into memory. A larger file is refused.
const MAX_BOOK: u64 = 512 * 1024 * 1024;

/// Reads a whole book file and lets go of it at once.
fn read_book(path: &std::path::Path) -> Result<Vec<u8>, String> {
    let size = std::fs::metadata(path).map_err(|e| e.to_string())?.len();
    if size > MAX_BOOK {
        return Err("That book is too large to open".to_string());
    }
    std::fs::read(path).map_err(|e| e.to_string())
}

/// Opens the file this window was created for and lists its entries.
pub fn load(app: &AppHandle, label: &str) -> Result<OpenedBook, String> {
    let state = app.state::<ReaderState>();
    let path = state.files.lock().unwrap_or_else(PoisonError::into_inner).get(label).cloned().ok_or("No book for this window")?;
    let bytes = read_book(&crate::book_cache::readable(app, &path)?)?;
    let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let mut entries = Vec::with_capacity(archive.len());
    for i in 0..archive.len() {
        let Ok(f) = archive.by_index_raw(i) else { continue };
        if !f.is_file() {
            continue;
        }
        if let Ok(name) = f.name() {
            entries.push(Entry { name: name.into_owned(), size: f.size() });
        }
    }
    let file_name = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    state.open.lock().unwrap_or_else(PoisonError::into_inner).insert(label.to_string(), Arc::new(Mutex::new(archive)));
    let book_uuid = state.uuids.lock().unwrap_or_else(PoisonError::into_inner).get(label).cloned();
    Ok(OpenedBook { path: path.to_string_lossy().to_string(), file_name, entries, book_uuid, book_title: None })
}

/// Gives a window that already has a book open another file, once it has been checked
/// to open. The window then loads it the same way as its first one. A file that does not
/// open is refused here, so the book being read stays open.
pub fn replace(app: &AppHandle, label: &str, path: PathBuf, uuid: Option<String>) -> Result<(), String> {
    check_file(app, &path)?;
    {
        let state = app.state::<ReaderState>();
        let now = state.files.lock().unwrap_or_else(PoisonError::into_inner).get(label).cloned();
        if let Some(now) = now {
            let uuid = state.uuids.lock().unwrap_or_else(PoisonError::into_inner).get(label).cloned();
            state.previous.lock().unwrap_or_else(PoisonError::into_inner).insert(label.to_string(), (now, uuid));
        }
    }
    {
        let state = app.state::<ReaderState>();
        let mut uuids = state.uuids.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(uuid) = uuid {
            uuids.insert(label.to_string(), uuid);
        } else {
            uuids.remove(label);
        }
    }
    app.state::<ReaderState>().files.lock().unwrap_or_else(PoisonError::into_inner).insert(label.to_string(), path);
    Ok(())
}

/// Font obfuscation is the only encryption an ordinary EPUB uses. Anything else listed in
/// encryption.xml means the book's text is locked.
const FONT_OBFUSCATION: [&str; 2] = ["http://www.idpf.org/2008/embedding", "http://ns.adobe.com/pdf/enc#RC"];

/// The values of one attribute wherever it appears in a piece of XML.
fn attr_values(xml: &str, name: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (at, _) in xml.match_indices(name) {
        if !xml[..at].chars().last().map_or(true, char::is_whitespace) {
            continue;
        }
        let Some(rest) = xml[at + name.len()..].trim_start().strip_prefix('=') else { continue };
        let rest = rest.trim_start();
        let Some(quote) = rest.chars().next().filter(|c| *c == '"' || *c == '\'') else { continue };
        if let Some(end) = rest[1..].find(quote) {
            out.push(rest[1..1 + end].to_string());
        }
    }
    out
}

/// Up to a megabyte of one entry as text, or nothing if it is not there.
fn read_text<R: Read + Seek>(archive: &mut ZipArchive<R>, name: &str) -> Option<String> {
    let mut entry = archive.by_name(name).ok()?;
    let mut bytes = Vec::new();
    entry.by_ref().take(1024 * 1024).read_to_end(&mut bytes).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

fn has_entry<R: Read + Seek>(archive: &mut ZipArchive<R>, name: &str) -> bool {
    archive.by_name(name).is_ok()
}

/// Checks that a zip is an EPUB a window can open before it gives up its book for it: it names
/// a main file that exists, and its text is not locked by DRM.
fn check_epub<R: Read + Seek>(archive: &mut ZipArchive<R>) -> Result<(), String> {
    let container = read_text(archive, "META-INF/container.xml").ok_or("That file isn't an EPUB")?;
    let main = attr_values(&container, "full-path").into_iter().next().ok_or("That file isn't an EPUB")?;
    let decoded = percent_encoding::percent_decode_str(&main).decode_utf8_lossy().to_string();
    if !has_entry(archive, &main) && !has_entry(archive, &decoded) {
        return Err("That EPUB is damaged: its main file is missing".to_string());
    }
    if let Some(locks) = read_text(archive, "META-INF/encryption.xml") {
        if attr_values(&locks, "Algorithm").iter().any(|a| !FONT_OBFUSCATION.contains(&a.as_str())) {
            return Err("Book is DRM protected.".to_string());
        }
    }
    Ok(())
}

/// Undoes the last `replace` for a window whose new book would not open, so it goes back to
/// the book it had before.
pub fn revert(app: &AppHandle, label: &str) -> Result<(), String> {
    let state = app.state::<ReaderState>();
    let (path, uuid) = state
        .previous
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(label)
        .ok_or("There is no earlier book to go back to")?;
    {
        let mut uuids = state.uuids.lock().unwrap_or_else(PoisonError::into_inner);
        match uuid {
            Some(uuid) => {
                uuids.insert(label.to_string(), uuid);
            }
            None => {
                uuids.remove(label);
            }
        }
    }
    state.files.lock().unwrap_or_else(PoisonError::into_inner).insert(label.to_string(), path);
    Ok(())
}

/// Lets go of everything held for a window once it is gone.
pub fn forget(app: &AppHandle, label: &str) {
    app.state::<ReaderState>().uuids.lock().unwrap_or_else(PoisonError::into_inner).remove(label);
    let state = app.state::<ReaderState>();
    state.files.lock().unwrap_or_else(PoisonError::into_inner).remove(label);
    state.open.lock().unwrap_or_else(PoisonError::into_inner).remove(label);
    state.previous.lock().unwrap_or_else(PoisonError::into_inner).remove(label);
}

/// Serves `book://localhost/<window label>/<entry name>`, with the whole path percent-encoded.
pub fn protocol(ctx: UriSchemeContext<'_, Wry>, request: Request<Vec<u8>>, responder: UriSchemeResponder) {
    let app = ctx.app_handle().clone();
    let raw = request.uri().path().trim_start_matches('/').to_string();
    std::thread::spawn(move || {
        let decoded = percent_encoding::percent_decode_str(&raw).decode_utf8_lossy().to_string();
        // However the lookup goes, the page gets an answer. A panic here would otherwise
        // leave its request waiting forever.
        let response = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match decoded.split_once('/') {
            Some((label, name)) => read_entry(&app, label, name),
            None => Err(StatusCode::BAD_REQUEST),
        }))
        .unwrap_or(Err(StatusCode::INTERNAL_SERVER_ERROR));
        responder.respond(response.unwrap_or_else(|status| {
            Response::builder()
                .status(status)
                .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
                .body(Vec::new())
                .unwrap()
        }));
    });
}

fn read_entry(app: &AppHandle, label: &str, name: &str) -> Result<Response<Vec<u8>>, StatusCode> {
    let archive = app
        .state::<ReaderState>()
        .open
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(label)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    let mut archive = archive.lock().unwrap_or_else(PoisonError::into_inner);
    let mut entry = archive.by_name(name).map_err(|_| StatusCode::NOT_FOUND)?;
    // The size in a zip header is only a claim. It is never trusted for the allocation, and
    // reading stops at a sane limit however far the entry inflates.
    const MAX_ENTRY: u64 = 256 * 1024 * 1024;
    let mut data = Vec::with_capacity(entry.size().min(16 * 1024 * 1024) as usize);
    entry
        .by_ref()
        .take(MAX_ENTRY + 1)
        .read_to_end(&mut data)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if data.len() as u64 > MAX_ENTRY {
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    }
    Response::builder()
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .body(data)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

// Settings: the defaults every book starts from, and what single books change from them.

const FONT_STEP_MIN: i32 = -5;
const FONT_STEP_MAX: i32 = 10;
const PADDING_MAX: u32 = 400;
const LINE_STEP_MIN: i32 = -2;
const LINE_STEP_MAX: i32 = 10;

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct Padding {
    top: u32,
    right: u32,
    bottom: u32,
    left: u32,
}

impl Default for Padding {
    fn default() -> Self {
        Padding { top: 32, right: 48, bottom: 32, left: 48 }
    }
}

#[derive(Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(default)]
pub struct Settings {
    font_step: i32,
    padding: Padding,
    /// Two pages side by side, turned a spread at a time, instead of one scrolling column.
    two_columns: bool,
    /// Line spacing in tenths above or below the book's own: 0 is as the book has it, 3 is 1.3 times.
    line_step: i32,
    /// The page's colours: one of THEMES.
    theme: String,
}

/// The reader's themes, the same four as calibre's viewer. The first is the default.
const THEMES: [&str; 4] = ["sepia-light", "light", "sepia-dark", "dark"];

impl Settings {
    fn clamped(mut self) -> Self {
        self.font_step = self.font_step.clamp(FONT_STEP_MIN, FONT_STEP_MAX);
        self.line_step = self.line_step.clamp(LINE_STEP_MIN, LINE_STEP_MAX);
        if !THEMES.contains(&self.theme.as_str()) {
            self.theme = THEMES[0].to_string();
        }
        for side in [&mut self.padding.top, &mut self.padding.right, &mut self.padding.bottom, &mut self.padding.left] {
            *side = (*side).min(PADDING_MAX);
        }
        self
    }
}

#[derive(Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(default)]
pub struct BookSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    font_step: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    padding: Option<Padding>,
    #[serde(skip_serializing_if = "Option::is_none")]
    two_columns: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    line_step: Option<i32>,
}

impl BookSettings {
    /// What `wanted` changes from `defaults`. A setting put back to the default is dropped.
    fn between(defaults: &Settings, wanted: &Settings) -> Self {
        BookSettings {
            font_step: (wanted.font_step != defaults.font_step).then_some(wanted.font_step),
            padding: (wanted.padding != defaults.padding).then(|| wanted.padding.clone()),
            two_columns: (wanted.two_columns != defaults.two_columns).then_some(wanted.two_columns),
            line_step: (wanted.line_step != defaults.line_step).then_some(wanted.line_step),
        }
    }

    /// The defaults with this book's changes on top.
    fn over(&self, defaults: &Settings) -> Settings {
        let mut settings = defaults.clone();
        if let Some(step) = self.font_step {
            settings.font_step = step;
        }
        if let Some(padding) = &self.padding {
            settings.padding = padding.clone();
        }
        if let Some(two) = self.two_columns {
            settings.two_columns = two;
        }
        if let Some(step) = self.line_step {
            settings.line_step = step;
        }
        settings.clamped()
    }

    fn is_empty(&self) -> bool {
        *self == BookSettings::default()
    }
}

/// The settings a reader window uses, and whether its book has its own.
#[derive(Serialize)]
pub struct BookView {
    settings: Settings,
    own: bool,
}

/// Sent to every reader window when settings change. With no key the defaults changed, which
/// reaches every book; with a key only that book's own settings did.
#[derive(Serialize, Clone)]
struct SettingsChanged {
    from: String,
    key: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Position {
    cfi: String,
    fraction: f64,
}

fn data_file(app: &AppHandle, name: &str) -> Result<PathBuf, String> {
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join(name))
}

/// Reads a saved file. A missing file is normal and reads as empty. A file that is there but is
/// not valid JSON is kept as a .bak and reads as empty. A read that fails for any other reason
/// (a lock held by antivirus or sync software, say) is tried twice more and then reported as an
/// error, so a busy file is never mistaken for an empty one and written over.
pub(crate) fn read_json<T: serde::de::DeserializeOwned + Default>(app: &AppHandle, name: &str) -> Result<T, String> {
    let path = data_file(app, name)?;
    let mut tries = 0;
    let bytes = loop {
        match std::fs::read(&path) {
            Ok(bytes) => break bytes,
            // Nothing saved yet is normal.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(T::default()),
            Err(e) => {
                tries += 1;
                if tries == 3 {
                    return Err(format!("{name} could not be read: {e}"));
                }
                std::thread::sleep(std::time::Duration::from_millis(if tries == 1 { 20 } else { 60 }));
            }
        }
    };
    serde_json::from_slice::<T>(&bytes).or_else(|why| {
        // The file is there but unusable. A copy is kept before the next save replaces it,
        // so one bad moment does not cost every saved position.
        eprintln!("{name} could not be parsed ({why}); keeping a copy as {name}.bak");
        let _ = std::fs::copy(&path, path.with_extension("json.bak"));
        Ok(T::default())
    })
}

// Written to a temporary file first, so a crash mid-write never leaves a broken file.
pub(crate) fn write_json<T: Serialize>(app: &AppHandle, name: &str, value: &T) -> Result<(), String> {
    let path = data_file(app, name)?;
    let tmp = path.with_extension("json.tmp");
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

const SETTINGS_FILE: &str = "reader-settings.json";
const POSITIONS_FILE: &str = "reader-positions.json";

pub fn settings(app: &AppHandle) -> Settings {
    let state = app.state::<ReaderState>();
    let mut cached = state.settings.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(known) = cached.as_ref() {
        return known.clone();
    }
    match read_json::<Settings>(app, SETTINGS_FILE) {
        Ok(read) => {
            let read = read.clamped();
            *cached = Some(read.clone());
            read
        }
        // Not remembered, so the next call tries the file again.
        Err(why) => {
            eprintln!("{why}");
            Settings::default().clamped()
        }
    }
}

/// Saves the settings and tells every reader window about them. Returns them as stored.
pub fn set_settings(app: &AppHandle, from: &str, settings: Settings) -> Result<Settings, String> {
    let settings = settings.clamped();
    let state = app.state::<ReaderState>();
    {
        let mut cached = state.settings.lock().unwrap_or_else(PoisonError::into_inner);
        if cached.is_none() {
            // Never write over a file that could not be read.
            *cached = Some(read_json::<Settings>(app, SETTINGS_FILE)?.clamped());
        }
        if cached.as_ref() == Some(&settings) {
            return Ok(settings);
        }
        write_json(app, SETTINGS_FILE, &settings)?;
        *cached = Some(settings.clone());
    }
    let _ = app.emit("reader-settings", SettingsChanged { from: from.to_string(), key: None });
    Ok(settings)
}

const BOOK_SETTINGS_FILE: &str = "reader-book-settings.json";

/// Runs `f` on every book's own settings, read from disk the first time they are needed.
fn with_books<T>(app: &AppHandle, f: impl FnOnce(&mut HashMap<String, BookSettings>) -> T) -> Result<T, String> {
    let state = app.state::<ReaderState>();
    let mut cached = state.books.lock().unwrap_or_else(PoisonError::into_inner);
    if cached.is_none() {
        // Never write over a file that could not be read.
        *cached = Some(read_json(app, BOOK_SETTINGS_FILE)?);
    }
    Ok(f(cached.get_or_insert_with(HashMap::new)))
}

/// Saves `own` as the book's settings, or forgets them when there are none. The file is written
/// first, so what is kept here never runs ahead of what is on disk. Says whether anything changed.
fn store_book(app: &AppHandle, key: &str, own: BookSettings) -> Result<bool, String> {
    with_books(app, |books| {
        let wanted = (!own.is_empty()).then_some(own);
        if books.get(key) == wanted.as_ref() {
            return Ok(false);
        }
        let mut next = books.clone();
        match wanted {
            Some(own) => next.insert(key.to_string(), own),
            None => next.remove(key),
        };
        write_json(app, BOOK_SETTINGS_FILE, &next)?;
        *books = next;
        Ok(true)
    })?
}

/// The settings for a book: the defaults with its own changes on top. With no book, the defaults.
pub fn book_settings(app: &AppHandle, key: Option<&str>) -> BookView {
    let defaults = settings(app);
    let own = key.and_then(|key| {
        with_books(app, |books| books.get(key).cloned()).unwrap_or_else(|why| {
            eprintln!("{why}");
            None
        })
    });
    match own {
        Some(own) => BookView { settings: own.over(&defaults), own: true },
        None => BookView { settings: defaults, own: false },
    }
}

/// Saves settings changed in a book as that book's own. The theme goes to the defaults, as it is
/// the same for every book. With no book, everything goes to the defaults.
pub fn set_book_settings(app: &AppHandle, from: &str, key: Option<String>, wanted: Settings) -> Result<BookView, String> {
    let wanted = wanted.clamped();
    let Some(key) = key else {
        set_settings(app, from, wanted)?;
        return Ok(book_settings(app, None));
    };
    let mut defaults = settings(app);
    if wanted.theme != defaults.theme {
        defaults.theme = wanted.theme.clone();
        defaults = set_settings(app, from, defaults)?;
    }
    if store_book(app, &key, BookSettings::between(&defaults, &wanted))? {
        let _ = app.emit("reader-settings", SettingsChanged { from: from.to_string(), key: Some(key.clone()) });
    }
    Ok(book_settings(app, Some(&key)))
}

/// Makes a book's settings the defaults for every book, and that book follows the defaults again.
pub fn set_default_settings(app: &AppHandle, from: &str, key: Option<String>, wanted: Settings) -> Result<BookView, String> {
    set_settings(app, from, wanted)?;
    if let Some(key) = &key {
        store_book(app, key, BookSettings::default())?;
    }
    let _ = app.emit("reader-settings", SettingsChanged { from: from.to_string(), key: None });
    Ok(book_settings(app, key.as_deref()))
}

/// Forgets a book's own settings, so it follows the defaults again.
pub fn reset_book_settings(app: &AppHandle, from: &str, key: String) -> Result<BookView, String> {
    if store_book(app, &key, BookSettings::default())? {
        let _ = app.emit("reader-settings", SettingsChanged { from: from.to_string(), key: Some(key.clone()) });
    }
    Ok(book_settings(app, Some(&key)))
}

pub fn position(app: &AppHandle, key: &str) -> Option<Position> {
    let state = app.state::<ReaderState>();
    let mut cached = state.positions.lock().unwrap_or_else(PoisonError::into_inner);
    if cached.is_none() {
        match read_json(app, POSITIONS_FILE) {
            Ok(all) => *cached = Some(all),
            // Not remembered, so the next call tries the file again.
            Err(why) => {
                eprintln!("{why}");
                return None;
            }
        }
    }
    cached.as_ref().and_then(|all| all.get(key)).cloned()
}

pub fn set_position(app: &AppHandle, key: String, position: Position) -> Result<(), String> {
    let state = app.state::<ReaderState>();
    let mut cached = state.positions.lock().unwrap_or_else(PoisonError::into_inner);
    if cached.is_none() {
        // Never write over a file that could not be read.
        *cached = Some(read_json(app, POSITIONS_FILE)?);
    }
    let all = cached.get_or_insert_with(HashMap::new);
    all.insert(key, position);
    write_json(app, POSITIONS_FILE, all)
}
