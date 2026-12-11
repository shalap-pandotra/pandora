
use crate::library;
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Deserialize, Clone)]
pub struct ExportOptions {
    pub dest: String,
    pub format: String,
    /// "calibre" (Author/Title/Title - Author.epub), "author_title" (Author/Title.epub) or "flat".
    pub layout: String,
    pub cover: bool,
    pub opf: bool,
}

#[derive(Serialize)]
pub struct PlanItem {
    pub book_id: i64,
    pub title: String,
    pub status: String,
    pub message: String,
    /// Where the book file would go, relative to the chosen folder.
    pub file: String,
}

#[derive(Serialize)]
pub struct PlanReport {
    pub total: usize,
    pub ok: usize,
    pub problems: usize,
    /// Every book that cannot be exported (up to a limit) and the first few that can.
    pub items: Vec<PlanItem>,
    /// Set when nothing can be exported at all, for example when no folder is chosen.
    pub error: String,
}

#[derive(Serialize)]
pub struct SkipItem {
    pub title: String,
    pub reason: String,
}

#[derive(Serialize)]
pub struct ExportReport {
    pub exported: usize,
    pub skipped: Vec<SkipItem>,
    /// Books that were exported, but with something left undone (a cover that could not be replaced).
    pub notes: Vec<SkipItem>,
    pub dest: String,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Book,
    Cover,
    Opf,
}

const BAD: [char; 9] = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];
const RESERVED: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

const SHOWN_PROBLEMS: usize = 200;
const SHOWN_OK: usize = 100;

/// Makes one piece of a path safe on Windows and no longer than cap characters.
fn clean(name: &str, cap: usize) -> String {
    let swapped: String = name
        .chars()
        .map(|c| if BAD.contains(&c) || (c as u32) < 32 { '_' } else { c })
        .collect();
    let mut s: String = swapped.trim().chars().take(cap).collect();
    while s.ends_with('.') || s.ends_with(' ') {
        s.pop();
    }
    if s.starts_with('.') {
        s.replace_range(..1, "_");
    }
    if s.is_empty() {
        s = "Unknown".to_string();
    }
    let stem = s.split('.').next().unwrap_or("").to_uppercase();
    if RESERVED.contains(&stem.as_str()) {
        s.push('_');
    }
    s
}

/// The files one book is written as, relative to the chosen folder.
fn layout_paths(
    layout: &str,
    dest_len: usize,
    title: &str,
    authors: &str,
    author_dir: &str,
    ext: &str,
    cover: bool,
    opf: bool,
) -> Vec<(PathBuf, Kind)> {
    // Keeps the longest path under Windows' limit by shortening each piece.
    let cap = (250usize.saturating_sub(dest_len) / 4).clamp(16, 100);
    let t = clean(title, cap);
    let a = clean(authors, cap);
    let d = clean(author_dir, cap);
    let both = format!("{} - {}", t, a);
    let (folder, book, cover_stem, opf_stem) = match layout {
        "flat" => (PathBuf::new(), both.clone(), both.clone(), both),
        "author_title" => (PathBuf::from(&d), t.clone(), t.clone(), t),
        _ => (PathBuf::from(&d).join(&t), both, "cover".to_string(), "metadata".to_string()),
    };
    let mut out = vec![(folder.join(format!("{}.{}", book, ext)), Kind::Book)];
    if cover {
        out.push((folder.join(format!("{}.jpg", cover_stem)), Kind::Cover));
    }
    if opf {
        out.push((folder.join(format!("{}.opf", opf_stem)), Kind::Opf));
    }
    out
}

fn strings(conn: &Connection, sql: &str, id: i64) -> rusqlite::Result<Vec<String>> {
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt.query_map([id], |r| r.get::<_, String>(0))?;
    rows.collect()
}

fn first_string(conn: &Connection, sql: &str, id: i64) -> rusqlite::Result<Option<String>> {
    Ok(strings(conn, sql, id)?.into_iter().next())
}

struct Basics {
    title: String,
    folder: String,
    has_cover: bool,
    author_sort: String,
    authors: Vec<String>,
}

fn basics(conn: &Connection, id: i64) -> rusqlite::Result<Option<Basics>> {
    let row = conn
        .query_row("SELECT title, path, has_cover, author_sort FROM books WHERE id = ?1", [id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)? != 0,
                r.get::<_, Option<String>>(3)?.unwrap_or_default(),
            ))
        })
        .optional()?;
    let Some((title, folder, has_cover, author_sort)) = row else { return Ok(None) };
    let authors = strings(
        conn,
        "SELECT a.name FROM authors a JOIN books_authors_link l ON l.author = a.id WHERE l.book = ?1 ORDER BY l.id",
        id,
    )?
    .into_iter()
    .map(|n| n.replace('|', ","))
    .collect();
    Ok(Some(Basics { title, folder, has_cover, author_sort, authors }))
}

struct Planned {
    id: i64,
    title: String,
    status: &'static str,
    message: String,
    files: Vec<(PathBuf, Kind)>,
    src_book: Option<PathBuf>,
    src_cover: Option<PathBuf>,
    /// The library's cover for this book, whether or not a cover file is being saved.
    lib_cover: Option<PathBuf>,
}

impl Planned {
    fn problem(id: i64, title: String, status: &'static str, message: &str) -> Planned {
        Planned { id, title, status, message: message.to_string(), files: vec![], src_book: None, src_cover: None, lib_cover: None }
    }
}

fn plan_one(
    conn: &Connection,
    library_path: &str,
    dest: &Path,
    opts: &ExportOptions,
    id: i64,
    taken: &mut HashSet<String>,
) -> Planned {
    let Some(b) = basics(conn, id).ok().flatten() else {
        return Planned::problem(id, "(unknown book)".to_string(), "missing", "This book is not in the library");
    };
    let src = match library::epub_path(conn, library_path, id) {
        Ok(Some(p)) => p,
        _ => return Planned::problem(id, b.title, "nofile", "This book has no EPUB"),
    };
    if !src.is_file() {
        return Planned::problem(id, b.title, "missing", "The EPUB file is missing from the library folder");
    }
    let lib_cover = if b.has_cover {
        let c = Path::new(library_path).join(&b.folder).join("cover.jpg");
        c.is_file().then_some(c)
    } else {
        None
    };
    let cover_src = if opts.cover { lib_cover.clone() } else { None };
    let authors_text = if b.authors.is_empty() { "Unknown".to_string() } else { b.authors.join(" & ") };
    let author_dir = if b.author_sort.trim().is_empty() { authors_text.clone() } else { b.author_sort.clone() };
    let dest_len = dest.to_string_lossy().chars().count();
    let files: Vec<(PathBuf, Kind)> = layout_paths(
        &opts.layout,
        dest_len,
        &b.title,
        &authors_text,
        &author_dir,
        "epub",
        cover_src.is_some(),
        opts.opf,
    )
    .into_iter()
    .map(|(rel, kind)| (dest.join(rel), kind))
    .collect();

    if files.iter().any(|(p, _)| p.exists()) {
        return Planned::problem(id, b.title, "clash", "A file with this name is already in the folder");
    }
    let keys: Vec<String> = files.iter().map(|(p, _)| p.to_string_lossy().to_lowercase()).collect();
    if keys.iter().any(|k| taken.contains(k)) {
        return Planned::problem(id, b.title, "clash", "Another book in this export has the same name");
    }
    taken.extend(keys);
    Planned {
        id,
        title: b.title,
        status: "ok",
        message: String::new(),
        files,
        src_book: Some(src),
        src_cover: cover_src,
        lib_cover,
    }
}

fn check_dest(library_path: &str, dest: &str) -> Result<PathBuf, String> {
    let d = dest.trim();
    if d.is_empty() {
        return Err("Choose a folder to export to".to_string());
    }
    let p = PathBuf::from(d);
    if !p.is_dir() {
        return Err("That folder does not exist".to_string());
    }
    let canon = |x: &Path| std::fs::canonicalize(x).unwrap_or_else(|_| x.to_path_buf());
    if canon(&p).starts_with(canon(Path::new(library_path))) {
        return Err("Choose a folder outside the library".to_string());
    }
    Ok(p)
}

fn check_format(opts: &ExportOptions) -> Result<(), String> {
    if opts.format != "epub" {
        return Err(format!("Exporting to {} is not supported yet", opts.format));
    }
    Ok(())
}

/// What an export would do, without writing anything.
pub fn plan(conn: &Connection, library_path: &str, ids: &[i64], opts: &ExportOptions) -> PlanReport {
    let empty = |error: String| PlanReport { total: ids.len(), ok: 0, problems: 0, items: vec![], error };
    if let Err(e) = check_format(opts) {
        return empty(e);
    }
    let dest = match check_dest(library_path, &opts.dest) {
        Ok(d) => d,
        Err(e) => return empty(e),
    };
    let mut taken = HashSet::new();
    let mut ok = 0;
    let mut problems = 0;
    let mut bad: Vec<PlanItem> = vec![];
    let mut good: Vec<PlanItem> = vec![];
    for &id in ids {
        let p = plan_one(conn, library_path, &dest, opts, id, &mut taken);
        let file = p
            .files
            .iter()
            .find(|(_, k)| *k == Kind::Book)
            .and_then(|(path, _)| path.strip_prefix(&dest).ok())
            .map(|r| r.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        let item = PlanItem { book_id: p.id, title: p.title, status: p.status.to_string(), message: p.message, file };
        if p.status == "ok" {
            ok += 1;
            if good.len() < SHOWN_OK {
                good.push(item);
            }
        } else {
            problems += 1;
            if bad.len() < SHOWN_PROBLEMS {
                bad.push(item);
            }
        }
    }
    bad.extend(good);
    PlanReport { total: ids.len(), ok, problems, items: bad, error: String::new() }
}

pub(crate) fn esc(s: &str) -> String {
    s.chars()
        .filter(|c| *c >= ' ' || matches!(*c, '\n' | '\t' | '\r'))
        .collect::<String>()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// calibre keeps dates as "2008-05-01 00:00:00+00:00" and uses year 0101 for "no date".
pub(crate) fn opf_date(s: &str) -> Option<String> {
    let s = s.trim();
    if s.is_empty() || s.starts_with("0101") {
        None
    } else {
        Some(s.replace(' ', "T"))
    }
}

pub(crate) fn float_text(f: f64) -> String {
    if f.fract() == 0.0 {
        format!("{:.1}", f)
    } else {
        format!("{}", f)
    }
}

/// Everything the library knows about one book that goes into an OPF.
pub(crate) struct Meta {
    pub id: i64,
    pub title: String,
    pub title_sort: String,
    pub uuid: Option<String>,
    pub pubdate: Option<String>,
    pub timestamp: Option<String>,
    pub series: Option<(String, f64)>,
    /// Name and sort name, with the sort name filled in when the library has none.
    pub authors: Vec<(String, String)>,
    pub publisher: Option<String>,
    pub comments: Option<String>,
    pub languages: Vec<String>,
    pub tags: Vec<String>,
    pub identifiers: Vec<(String, String)>,
    pub rating: Option<i64>,
}

pub(crate) fn read_meta(conn: &Connection, id: i64) -> rusqlite::Result<Meta> {
    let (title, title_sort, uuid, pubdate, timestamp, series_index) = conn.query_row(
        "SELECT title, sort, uuid, pubdate, timestamp, series_index FROM books WHERE id = ?1",
        [id],
        |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Option<String>>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, Option<f64>>(5)?,
            ))
        },
    )?;
    let authors: Vec<(String, String)> = {
        let mut stmt = conn.prepare(
            "SELECT a.name, a.sort FROM authors a JOIN books_authors_link l ON l.author = a.id WHERE l.book = ?1 ORDER BY l.id",
        )?;
        let rows = stmt.query_map([id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?.unwrap_or_default())))?;
        rows.collect::<Result<_, _>>()?
    };
    let series = first_string(
        conn,
        "SELECT s.name FROM series s JOIN books_series_link l ON l.series = s.id WHERE l.book = ?1",
        id,
    )?;
    let publisher = first_string(
        conn,
        "SELECT p.name FROM publishers p JOIN books_publishers_link l ON l.publisher = p.id WHERE l.book = ?1",
        id,
    )?;
    let comments = first_string(conn, "SELECT text FROM comments WHERE book = ?1", id)?;
    let languages = strings(
        conn,
        "SELECT g.lang_code FROM books_languages_link l JOIN languages g ON g.id = l.lang_code WHERE l.book = ?1 ORDER BY l.item_order",
        id,
    )?;
    let tags = strings(
        conn,
        "SELECT t.name FROM tags t JOIN books_tags_link l ON l.tag = t.id WHERE l.book = ?1 ORDER BY t.name",
        id,
    )?;
    let identifiers: Vec<(String, String)> = {
        let mut stmt = conn.prepare("SELECT type, val FROM identifiers WHERE book = ?1 ORDER BY id")?;
        let rows = stmt.query_map([id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
        rows.collect::<Result<_, _>>()?
    };
    let rating: Option<i64> = conn
        .query_row(
            "SELECT r.rating FROM ratings r JOIN books_ratings_link l ON l.rating = r.id WHERE l.book = ?1",
            [id],
            |r| r.get(0),
        )
        .optional()?;

    let uuid = uuid.filter(|u| !u.trim().is_empty());
    let authors = authors
        .into_iter()
        .map(|(name, sort)| {
            let name = name.replace('|', ",");
            let sort = if sort.is_empty() { library::author_sort_for(&name) } else { sort.replace('|', ",") };
            (name, sort)
        })
        .collect();
    let title_sort = title_sort.filter(|s| !s.is_empty()).unwrap_or_else(|| library::title_sort(&title));
    Ok(Meta {
        id,
        title,
        title_sort,
        uuid,
        pubdate,
        timestamp,
        series: series.map(|s| (s, series_index.unwrap_or(1.0))),
        authors,
        publisher,
        comments,
        languages,
        tags,
        identifiers,
        rating,
    })
}

pub(crate) fn opf_xml(m: &Meta, cover_name: Option<&str>) -> String {
    let uuid = m.uuid.as_ref();
    let mut x = String::new();
    x.push_str("<?xml version='1.0' encoding='utf-8'?>\n");
    x.push_str(&format!(
        "<package xmlns=\"http://www.idpf.org/2007/opf\" unique-identifier=\"{}\" version=\"2.0\">\n",
        if uuid.is_some() { "uuid_id" } else { "calibre_id" }
    ));
    x.push_str("  <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:opf=\"http://www.idpf.org/2007/opf\">\n");
    x.push_str(&format!("    <dc:identifier opf:scheme=\"calibre\" id=\"calibre_id\">{}</dc:identifier>\n", m.id));
    if let Some(u) = uuid {
        x.push_str(&format!("    <dc:identifier opf:scheme=\"uuid\" id=\"uuid_id\">{}</dc:identifier>\n", esc(u)));
    }
    x.push_str(&format!("    <dc:title>{}</dc:title>\n", esc(&m.title)));
    for (name, sort) in &m.authors {
        x.push_str(&format!(
            "    <dc:creator opf:file-as=\"{}\" opf:role=\"aut\">{}</dc:creator>\n",
            esc(sort),
            esc(name)
        ));
    }
    if let Some(d) = m.pubdate.as_deref().and_then(opf_date) {
        x.push_str(&format!("    <dc:date>{}</dc:date>\n", esc(&d)));
    }
    if let Some(c) = m.comments.as_deref().filter(|c| !c.trim().is_empty()) {
        x.push_str(&format!("    <dc:description>{}</dc:description>\n", esc(c)));
    }
    if let Some(p) = &m.publisher {
        x.push_str(&format!("    <dc:publisher>{}</dc:publisher>\n", esc(p)));
    }
    for (kind, val) in &m.identifiers {
        x.push_str(&format!("    <dc:identifier opf:scheme=\"{}\">{}</dc:identifier>\n", esc(&kind.to_uppercase()), esc(val)));
    }
    for l in &m.languages {
        x.push_str(&format!("    <dc:language>{}</dc:language>\n", esc(l)));
    }
    for t in &m.tags {
        x.push_str(&format!("    <dc:subject>{}</dc:subject>\n", esc(t)));
    }
    if let Some((name, index)) = &m.series {
        x.push_str(&format!("    <meta name=\"calibre:series\" content=\"{}\"/>\n", esc(name)));
        x.push_str(&format!("    <meta name=\"calibre:series_index\" content=\"{}\"/>\n", float_text(*index)));
    }
    if let Some(t) = m.timestamp.as_deref().and_then(opf_date) {
        x.push_str(&format!("    <meta name=\"calibre:timestamp\" content=\"{}\"/>\n", esc(&t)));
    }
    x.push_str(&format!("    <meta name=\"calibre:title_sort\" content=\"{}\"/>\n", esc(&m.title_sort)));
    if let Some(r) = m.rating.filter(|r| *r > 0) {
        x.push_str(&format!("    <meta name=\"calibre:rating\" content=\"{}\"/>\n", float_text(r as f64)));
    }
    x.push_str("  </metadata>\n");
    if let Some(c) = cover_name {
        x.push_str(&format!("  <guide>\n    <reference type=\"cover\" title=\"Cover\" href=\"{}\"/>\n  </guide>\n", esc(c)));
    }
    x.push_str("</package>\n");
    x
}

/// Writes one planned book. If any file fails, the ones already written for it are removed.
fn write_book(conn: &Connection, p: &Planned) -> Result<Vec<String>, String> {
    let mut made: Vec<PathBuf> = vec![];
    let cover_name = p
        .files
        .iter()
        .find(|(_, k)| *k == Kind::Cover)
        .and_then(|(path, _)| path.file_name().map(|n| n.to_string_lossy().to_string()));
    let mut notes: Vec<String> = vec![];
    let result = (|| -> Result<(), String> {
        for (path, kind) in &p.files {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            match kind {
                Kind::Book => {
                    let src = p.src_book.as_ref().ok_or("No source file")?;
                    let mut embedded = false;
                    let meta = read_meta(conn, p.id).map_err(|e| e.to_string())?;
                    match crate::epub_meta::patch_epub(src, path, &meta, p.lib_cover.as_deref()) {
                        Ok(n) => {
                            notes.extend(n);
                            embedded = true;
                        }
                        Err(e) => {
                            // Never leave a half-written file; fall back to a plain copy.
                            let _ = std::fs::remove_file(path);
                            notes.push(format!("the metadata could not be written into the file ({}), so it is an unchanged copy", e));
                        }
                    }
                    if !embedded {
                        std::fs::copy(src, path).map_err(|e| e.to_string())?;
                    }
                }
                Kind::Cover => {
                    let src = p.src_cover.as_ref().ok_or("No cover file")?;
                    std::fs::copy(src, path).map_err(|e| e.to_string())?;
                }
                Kind::Opf => {
                    let meta = read_meta(conn, p.id).map_err(|e| e.to_string())?;
                    let xml = opf_xml(&meta, cover_name.as_deref());
                    std::fs::write(path, xml).map_err(|e| e.to_string())?;
                }
            }
            made.push(path.clone());
        }
        Ok(())
    })();
    if result.is_err() {
        for path in &made {
            let _ = std::fs::remove_file(path);
        }
    }
    result.map(|_| notes)
}

/// Exports the books, one at a time, and says how far it has got after each.
pub fn run(
    conn: &Connection,
    library_path: &str,
    ids: &[i64],
    opts: &ExportOptions,
    mut progress: impl FnMut(usize, usize),
) -> Result<ExportReport, String> {
    check_format(opts)?;
    let dest = check_dest(library_path, &opts.dest)?;
    let mut taken = HashSet::new();
    let mut exported = 0;
    let mut skipped: Vec<SkipItem> = vec![];
    let mut notes: Vec<SkipItem> = vec![];
    for (i, &id) in ids.iter().enumerate() {
        let p = plan_one(conn, library_path, &dest, opts, id, &mut taken);
        if p.status != "ok" {
            skipped.push(SkipItem { title: p.title.clone(), reason: p.message.clone() });
        } else {
            match write_book(conn, &p) {
                Ok(n) => {
                    exported += 1;
                    for reason in n {
                        notes.push(SkipItem { title: p.title.clone(), reason });
                    }
                }
                Err(e) => skipped.push(SkipItem { title: p.title.clone(), reason: e }),
            }
        }
        progress(i + 1, ids.len());
    }
    Ok(ExportReport { exported, skipped, notes, dest: dest.to_string_lossy().to_string() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_makes_names_safe_for_windows() {
        assert_eq!(clean("AC/DC: Live?", 100), "AC_DC_ Live_");
        assert_eq!(clean("CON", 100), "CON_");
        assert_eq!(clean("Dr.", 100), "Dr");
        assert_eq!(clean("  ", 100), "Unknown");
        assert_eq!(clean(".hidden", 100), "_hidden");
        assert_eq!(clean("abcdef", 3), "abc");
    }

    #[test]
    fn calibre_layout_puts_everything_in_the_book_folder() {
        let out = layout_paths("calibre", 10, "Three Body", "Cixin Liu", "Liu, Cixin", "epub", true, true);
        let folder = PathBuf::from("Liu, Cixin").join("Three Body");
        assert_eq!(out[0], (folder.join("Three Body - Cixin Liu.epub"), Kind::Book));
        assert_eq!(out[1], (folder.join("cover.jpg"), Kind::Cover));
        assert_eq!(out[2], (folder.join("metadata.opf"), Kind::Opf));
    }

    #[test]
    fn other_layouts_name_the_cover_and_opf_after_the_book() {
        let flat = layout_paths("flat", 10, "T", "A", "A", "epub", true, true);
        assert_eq!(flat[0].0, PathBuf::from("T - A.epub"));
        assert_eq!(flat[1].0, PathBuf::from("T - A.jpg"));
        assert_eq!(flat[2].0, PathBuf::from("T - A.opf"));
        let at = layout_paths("author_title", 10, "T", "A", "A", "epub", false, false);
        assert_eq!(at.len(), 1);
        assert_eq!(at[0].0, PathBuf::from("A").join("T.epub"));
    }

    #[test]
    fn xml_text_is_escaped_and_dates_are_calibre_style() {
        assert_eq!(esc("Tom & <Jerry> \"x\""), "Tom &amp; &lt;Jerry&gt; &quot;x&quot;");
        assert_eq!(opf_date("2008-05-01 00:00:00+00:00").as_deref(), Some("2008-05-01T00:00:00+00:00"));
        assert_eq!(opf_date("0101-01-01 00:00:00+00:00"), None);
        assert_eq!(float_text(3.0), "3.0");
        assert_eq!(float_text(1.5), "1.5");
    }
}
