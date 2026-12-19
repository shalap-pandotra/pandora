
use crate::epub_meta::{
    attr, find_cover, inner_text, metadata_section, opf_path_of, read_entry, resolve,
};
use crate::export::{opf_xml, read_meta};
use crate::library::{self, IdentifierEdit, MetadataEdit};
use rusqlite::Connection;
use serde::Serialize;
use std::fs::File;
use std::path::{Path, PathBuf};
use zip::ZipArchive;

#[derive(Serialize)]
pub struct AddedItem {
    pub id: i64,
    pub title: String,
}

#[derive(Serialize)]
pub struct SkipItem {
    pub file: String,
    pub reason: String,
}

#[derive(Serialize)]
pub struct AddReport {
    pub added: Vec<AddedItem>,
    pub skipped: Vec<SkipItem>,
    /// Books that were added, but with something left out (a cover that could not be read).
    pub notes: Vec<SkipItem>,
}

/// What an EPUB says about itself.
#[derive(Debug, Default)]
pub struct Found {
    pub title: String,
    pub authors: Vec<String>,
    pub publisher: Option<String>,
    /// In the form the library stores it: "2008-05-01 00:00:00+00:00".
    pub published: Option<String>,
    pub comments: Option<String>,
    pub languages: Vec<String>,
    pub tags: Vec<String>,
    pub series: Option<(String, f64)>,
    pub identifiers: Vec<(String, String)>,
    pub cover: Option<Vec<u8>>,
}

fn language_code(raw: &str) -> Option<String> {
    let base = raw.trim().split(|c| c == '-' || c == '_').next()?.to_lowercase();
    let lang = match base.len() {
        2 => isolang::Language::from_639_1(&base),
        3 => isolang::Language::from_639_3(&base),
        _ => None,
    }?;
    Some(lang.to_639_3().to_string())
}

/// "2008-05-01", "2008-05-01T10:00:00Z" and "2008" all become a stored date. Anything else is dropped.
fn stored_date(raw: &str) -> Option<String> {
    let raw = raw.trim();
    let head: String = raw.chars().take(10).collect();
    let mut parts = head.split('-');
    let y: i32 = parts.next()?.parse().ok()?;
    let m: u32 = parts.next().and_then(|p| p.parse().ok()).unwrap_or(1);
    let d: u32 = parts.next().and_then(|p| p.parse().ok()).unwrap_or(1);
    if !(1000..=9999).contains(&y) || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let s = format!("{:04}-{:02}-{:02} 00:00:00+00:00", y, m, d);
    library::valid_stored_date(&s).then_some(s)
}

fn identifier(scheme: Option<String>, value: &str) -> Option<(String, String)> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    let lower = value.to_lowercase();
    let digits_only = |s: &str| s.chars().filter(|c| *c != '-' && *c != ' ').collect::<String>();
    if let Some(s) = scheme {
        let s = s.trim().to_lowercase();
        if matches!(s.as_str(), "" | "uuid" | "uuid_id" | "calibre" | "calibre_id") {
            return None;
        }
        return Some((s, value.to_string()));
    }
    if let Some(rest) = lower.strip_prefix("urn:isbn:").or_else(|| lower.strip_prefix("isbn:")) {
        return Some(("isbn".to_string(), digits_only(rest)));
    }
    if lower.starts_with("urn:") {
        return None;
    }
    let d = digits_only(value);
    let looks_isbn = (d.len() == 13 && d.chars().all(|c| c.is_ascii_digit()))
        || (d.len() == 10 && d[..9].chars().all(|c| c.is_ascii_digit()));
    looks_isbn.then(|| ("isbn".to_string(), d))
}

pub fn read_epub(path: &Path) -> Result<Found, String> {
    let file = File::open(path).map_err(|e| format!("Could not open the file: {}", e))?;
    let mut zin = ZipArchive::new(file).map_err(|_| "This is not a valid EPUB file".to_string())?;
    let container = String::from_utf8(read_entry(&mut zin, "META-INF/container.xml").map_err(|_| "This is not a valid EPUB file")?)
        .map_err(|_| "The EPUB's container.xml is not readable")?;
    let opf_path = opf_path_of(&container).ok_or("The EPUB does not say where its metadata is")?;
    let raw = read_entry(&mut zin, &opf_path)?;
    let text = String::from_utf8(raw).map_err(|_| "The EPUB's metadata file is not UTF-8".to_string())?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text).to_string();
    let (_, _, children) = metadata_section(&text).ok_or("The EPUB has no metadata block")?;

    let mut f = Found::default();
    let mut series_index: Option<f64> = None;
    for c in &children {
        match c.name.as_str() {
            "title" if f.title.is_empty() && c.prefix != "" => f.title = inner_text(&text, c, false),
            "creator" => {
                let role = attr(&c.attrs, "opf:role");
                if matches!(role.as_deref(), None | Some("aut")) {
                    for name in inner_text(&text, c, false).split('&') {
                        let name = name.trim();
                        if !name.is_empty() {
                            f.authors.push(name.to_string());
                        }
                    }
                }
            }
            "publisher" if f.publisher.is_none() => {
                let p = inner_text(&text, c, false);
                if !p.is_empty() {
                    f.publisher = Some(p);
                }
            }
            "date" if f.published.is_none() => {
                let event = attr(&c.attrs, "opf:event");
                if matches!(event.as_deref(), None | Some("publication")) {
                    f.published = stored_date(&inner_text(&text, c, false));
                }
            }
            "description" if f.comments.is_none() => {
                let d = inner_text(&text, c, true);
                if !d.is_empty() {
                    f.comments = Some(d);
                }
            }
            "language" => {
                if let Some(code) = language_code(&inner_text(&text, c, false)) {
                    if !f.languages.contains(&code) {
                        f.languages.push(code);
                    }
                }
            }
            "subject" => {
                let t = inner_text(&text, c, false);
                if !t.is_empty() && t.chars().count() <= 200 && !f.tags.iter().any(|x| x.eq_ignore_ascii_case(&t)) {
                    f.tags.push(t);
                }
            }
            "identifier" if f.identifiers.len() < 8 => {
                if let Some((k, v)) = identifier(attr(&c.attrs, "opf:scheme"), &inner_text(&text, c, false)) {
                    if !f.identifiers.iter().any(|(ek, _)| *ek == k) {
                        f.identifiers.push((k, v));
                    }
                }
            }
            "meta" => match attr(&c.attrs, "name").as_deref() {
                Some("calibre:series") => {
                    if let Some(s) = attr(&c.attrs, "content").filter(|s| !s.trim().is_empty()) {
                        f.series = Some((s.trim().to_string(), 1.0));
                    }
                }
                Some("calibre:series_index") => {
                    series_index = attr(&c.attrs, "content").and_then(|s| s.trim().parse::<f64>().ok());
                }
                _ => {}
            },
            _ => {}
        }
    }
    if let (Some((_, idx)), Some(i)) = (f.series.as_mut(), series_index) {
        *idx = i;
    }
    if f.title.trim().is_empty() {
        f.title = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    }
    if f.title.trim().is_empty() {
        f.title = "Unknown".to_string();
    }

    if let Some((href, _media)) = find_cover(&text, &children) {
        let decoded = percent_encoding::percent_decode_str(&href).decode_utf8_lossy().to_string();
        let entry = resolve(&opf_path, &decoded);
        f.cover = read_entry(&mut zin, &entry).ok();
    }
    Ok(f)
}

// ---- AZW3 ------------------------------------------------------------------------------------

pub fn read_azw3(path: &Path) -> Result<Found, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Could not open the file: {}", e))?;
    ebook_rs::mobi::MobiBook::to_epub(&bytes).map_err(|e| match e {
        ebook_rs::EbookError::DrmProtected(_) => "Book is DRM protected.".to_string(),
        other => format!("This book cannot be read ({})", other.message()),
    })?;
    let mut f = azw3_metadata(&bytes).ok_or("This is not a valid AZW3 file")?;
    if f.title.trim().is_empty() {
        f.title = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    }
    if f.title.trim().is_empty() {
        f.title = "Unknown".to_string();
    }
    Ok(f)
}

fn be32_at(b: &[u8], o: usize) -> Option<u32> {
    b.get(o..o.checked_add(4)?).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// Record `i` of a Palm database (the container MOBI and AZW3 files use).
fn pdb_record(b: &[u8], i: usize) -> Option<&[u8]> {
    let n = u16::from_be_bytes([*b.get(76)?, *b.get(77)?]) as usize;
    if i >= n {
        return None;
    }
    let start = be32_at(b, 78 + 8 * i)? as usize;
    let end = if i + 1 < n { be32_at(b, 78 + 8 * (i + 1))? as usize } else { b.len() };
    b.get(start..end)
}

/// Windows-1252, which older Kindle books use. Only 0x80 to 0x9F differ from Latin-1.
fn decode_1252(b: &[u8]) -> String {
    const HIGH: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}',
        '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ',
    ];
    b.iter()
        .map(|&c| if (0x80..0xa0).contains(&c) { HIGH[(c - 0x80) as usize] } else { c as char })
        .collect()
}

/// Amazon's books give authors as "Last, First"; the library wants "First Last". "King, Jr."
/// style names, and anything with more than one comma, are left as they are.
fn kindle_author(raw: &str) -> String {
    let raw = raw.trim();
    let parts: Vec<&str> = raw.split(',').map(str::trim).collect();
    let suffix = |s: &str| matches!(s.trim_end_matches('.').to_lowercase().as_str(), "jr" | "sr" | "ii" | "iii" | "iv" | "phd" | "md");
    if parts.len() == 2 && !parts[0].is_empty() && !parts[1].is_empty() && !suffix(parts[1]) {
        format!("{} {}", parts[1], parts[0])
    } else {
        raw.to_string()
    }
}

fn azw3_metadata(bytes: &[u8]) -> Option<Found> {
    let rec0 = pdb_record(bytes, 0)?;
    if rec0.get(16..20) != Some(b"MOBI") {
        return None;
    }
    let utf8 = be32_at(rec0, 28)? != 1252;
    let text = |b: &[u8]| -> String {
        let s = if utf8 { String::from_utf8_lossy(b).into_owned() } else { decode_1252(b) };
        s.trim_matches(char::from(0)).trim().to_string()
    };
    let mut f = Found::default();
    let name_at = be32_at(rec0, 84)? as usize;
    let name_len = be32_at(rec0, 88)? as usize;
    let full_name = rec0.get(name_at..name_at.saturating_add(name_len)).map(text).unwrap_or_default();

    let mut title = None;
    let mut cover_offset = None;
    let header_len = be32_at(rec0, 20)? as usize;
    let exth_at = 16 + header_len;
    if be32_at(rec0, 128).is_some_and(|flags| flags & 0x40 != 0) && rec0.get(exth_at..exth_at + 4) == Some(b"EXTH") {
        let count = be32_at(rec0, exth_at + 8)? as usize;
        let mut pos = exth_at + 12;
        for _ in 0..count.min(4096) {
            let (Some(kind), Some(len)) = (be32_at(rec0, pos), be32_at(rec0, pos + 4)) else { break };
            let len = len as usize;
            let Some(value) = rec0.get(pos + 8..pos + len.max(8)) else { break };
            match kind {
                100 => {
                    for name in text(value).split('&') {
                        let name = kindle_author(name);
                        if !name.is_empty() && !f.authors.contains(&name) {
                            f.authors.push(name);
                        }
                    }
                }
                101 if f.publisher.is_none() => f.publisher = Some(text(value)).filter(|s| !s.is_empty()),
                103 if f.comments.is_none() => f.comments = Some(text(value)).filter(|s| !s.is_empty()),
                104 => {
                    let digits: String = text(value).chars().filter(|c| c.is_ascii_alphanumeric()).collect();
                    if let Some(id) = identifier(None, &digits) {
                        if !f.identifiers.iter().any(|(k, _)| *k == id.0) {
                            f.identifiers.push(id);
                        }
                    }
                }
                105 => {
                    for t in text(value).split(';') {
                        let t = t.trim().to_string();
                        if !t.is_empty() && t.chars().count() <= 200 && !f.tags.iter().any(|x| x.eq_ignore_ascii_case(&t)) {
                            f.tags.push(t);
                        }
                    }
                }
                106 if f.published.is_none() => f.published = stored_date(&text(value)),
                113 => {
                    // calibre writes its own book uuid here when there is no ASIN, so only a real
                    // ten-character ASIN counts.
                    let asin = text(value);
                    let real = asin.len() == 10 && asin.chars().all(|c| c.is_ascii_alphanumeric());
                    if real && !f.identifiers.iter().any(|(k, _)| k == "mobi-asin") {
                        f.identifiers.push(("mobi-asin".to_string(), asin));
                    }
                }
                201 if value.len() >= 4 => cover_offset = be32_at(value, 0),
                503 => title = Some(text(value)).filter(|s| !s.is_empty()),
                524 => {
                    if let Some(code) = language_code(&text(value)) {
                        if !f.languages.contains(&code) {
                            f.languages.push(code);
                        }
                    }
                }
                _ => {}
            }
            pos += len.max(8);
        }
    }
    f.title = title.unwrap_or(full_name);

    // The cover is an image record, counted from the first one.
    if let (Some(off), Some(first)) = (cover_offset.filter(|o| *o != u32::MAX), be32_at(rec0, 108)) {
        f.cover = pdb_record(bytes, first as usize + off as usize).map(<[u8]>::to_vec);
    }
    Some(f)
}

fn author_key(names: &[String]) -> Vec<String> {
    let mut v: Vec<String> = names
        .iter()
        .map(|n| n.trim().replace(',', "|").to_lowercase())
        .filter(|n| !n.is_empty())
        .collect();
    if v.is_empty() {
        v.push("unknown".to_string());
    }
    v.sort();
    v.dedup();
    v
}

/// A book already in the library with the same title and the same authors, as calibre counts duplicates.
fn duplicate_of(conn: &Connection, title: &str, authors: &[String]) -> rusqlite::Result<Option<i64>> {
    let want = author_key(authors);
    let mut stmt = conn.prepare("SELECT id FROM books WHERE title = ?1 COLLATE NOCASE")?;
    let ids: Vec<i64> = stmt.query_map([title.trim()], |r| r.get(0))?.collect::<Result<_, _>>()?;
    for id in ids {
        let mut s = conn.prepare(
            "SELECT a.name FROM authors a JOIN books_authors_link l ON l.author = a.id WHERE l.book = ?1",
        )?;
        let have: Vec<String> = s.query_map([id], |r| r.get::<_, String>(0))?.collect::<Result<_, _>>()?;
        if author_key(&have.iter().map(|n| n.replace('|', ",")).collect::<Vec<_>>()) == want {
            return Ok(Some(id));
        }
    }
    Ok(None)
}

/// The spelling the library already uses for a name that differs only in capitals. The library's
/// edit code renames the stored name to match what it is given, which is right when a person types
/// a correction but wrong for a book that merely arrived with different capitals.
fn stored_spelling(tx: &Connection, table: &str, name: &str) -> String {
    let sql = format!("SELECT name FROM {} WHERE name = ?1 COLLATE NOCASE", table);
    match tx.query_row(&sql, [name.trim().replace(',', "|")], |r| r.get::<_, String>(0)) {
        Ok(found) => found.replace('|', ","),
        Err(_) => name.trim().to_string(),
    }
}

/// The tables and columns this module writes to. A library laid out differently is not touched.
fn check_schema(conn: &Connection) -> Result<(), String> {
    let needs: [(&str, &[&str]); 2] = [
        (
            "books",
            &["id", "title", "sort", "timestamp", "pubdate", "series_index", "author_sort", "path", "uuid", "has_cover", "last_modified"],
        ),
        ("data", &["id", "book", "format", "uncompressed_size", "name"]),
    ];
    for (table, cols) in needs {
        let mut stmt = conn.prepare(&format!("PRAGMA table_info({})", table)).map_err(|e| e.to_string())?;
        let have: Vec<String> = stmt
            .query_map([], |r| r.get::<_, String>(1))
            .map_err(|e| e.to_string())?
            .collect::<Result<_, _>>()
            .map_err(|e| e.to_string())?;
        for c in cols {
            if !have.iter().any(|h| h == c) {
                return Err(format!("This library's `{}` table has no `{}` column, so books cannot be added safely", table, c));
            }
        }
    }
    Ok(())
}

/// Files and folders written for a book, so a failure can take them away again.
#[derive(Default)]
struct Written {
    files: Vec<PathBuf>,
    dirs: Vec<PathBuf>,
}

impl Written {
    fn undo(&self) {
        for f in self.files.iter().rev() {
            let _ = std::fs::remove_file(f);
        }
        for d in self.dirs.iter().rev() {
            let _ = std::fs::remove_dir(d);
        }
    }
}

fn add_one(conn: &mut Connection, library_path: &str, src: &Path, notes: &mut Vec<String>) -> Result<AddedItem, String> {
    let kindle = crate::book_cache::is_kindle(src);
    let found = if kindle { read_azw3(src)? } else { read_epub(src)? };
    let mobi = src.extension().is_some_and(|e| e.eq_ignore_ascii_case("mobi"));
    let (format, ext) = if mobi {
        ("MOBI", "mobi")
    } else if kindle {
        ("AZW3", "azw3")
    } else {
        ("EPUB", "epub")
    };
    if let Some(id) = duplicate_of(conn, &found.title, &found.authors).map_err(|e| e.to_string())? {
        return Err(format!("Already in the library (book {})", id));
    }
    let size = std::fs::metadata(src).map_err(|e| e.to_string())?.len() as i64;

    let mut written = Written::default();
    let result = (|| -> Result<AddedItem, String> {
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        tx.execute("INSERT INTO books (title, path) VALUES (?1, '')", [found.title.trim()])
            .map_err(|e| e.to_string())?;
        let id = tx.last_insert_rowid();
        tx.execute(
            "UPDATE books SET sort = title_sort(title), uuid = COALESCE(uuid, ?2), \
                timestamp = strftime('%Y-%m-%d %H:%M:%f+00:00', 'now'), \
                last_modified = strftime('%Y-%m-%d %H:%M:%f+00:00', 'now'), \
                pubdate = '0101-01-01 00:00:00+00:00' WHERE id = ?1",
            rusqlite::params![id, uuid::Uuid::new_v4().to_string()],
        )
        .map_err(|e| e.to_string())?;

        let authors: Vec<String> = found.authors.iter().map(|n| stored_spelling(&tx, "authors", n)).collect();
        let tags: Vec<String> = found.tags.iter().map(|n| stored_spelling(&tx, "tags", n)).collect();
        let series_name = found.series.as_ref().map(|(n, _)| stored_spelling(&tx, "series", n));
        let publisher = found.publisher.as_ref().map(|n| stored_spelling(&tx, "publishers", n));
        library::apply_authors(&tx, id, &authors).map_err(|e| e.to_string())?;
        let edit = MetadataEdit {
            cover: None,
            tags: Some(tags),
            series: series_name,
            series_index: found.series.as_ref().map(|(_, i)| *i),
            title: None,
            authors: None,
            custom: None,
            publisher,
            identifiers: Some(
                found.identifiers.iter().map(|(k, v)| IdentifierEdit { kind: k.clone(), val: v.clone() }).collect(),
            ),
            languages: Some(found.languages.clone()),
            date_added: None,
            published: found.published.clone(),
            comments: found.comments.clone(),
            rating: None,
        };
        library::apply_basic_fields(&tx, id, &edit).map_err(|e| e.to_string())?;

        let first_author: String = tx
            .query_row(
                "SELECT a.name FROM authors a JOIN books_authors_link l ON l.author = a.id \
                    WHERE l.book = ?1 ORDER BY l.id LIMIT 1",
                [id],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        let first_author = first_author.replace('|', ",");
        let rel = library::book_dir(library_path, id, &found.title, &first_author);
        let base = library::book_file_base(library_path, &found.title, &first_author);

        let lib = Path::new(library_path);
        let folder = lib.join(&rel);
        if folder.exists() {
            return Err("A folder for this book already exists in the library".to_string());
        }
        let author_dir = folder.parent().map(|p| p.to_path_buf());
        if let Some(a) = &author_dir {
            if !a.exists() {
                written.dirs.push(a.clone());
            }
        }
        std::fs::create_dir_all(&folder).map_err(|e| format!("Could not create the book's folder: {}", e))?;
        written.dirs.push(folder.clone());

        let book_file = folder.join(format!("{}.{}", base, ext));
        std::fs::copy(src, &book_file).map_err(|e| format!("Could not copy the book: {}", e))?;
        written.files.push(book_file);

        let mut has_cover = false;
        if let Some(bytes) = found.cover.clone() {
            match library::cover_for_library(bytes) {
                Ok(jpeg) => {
                    let cover_file = folder.join("cover.jpg");
                    std::fs::write(&cover_file, jpeg).map_err(|e| format!("Could not write the cover: {}", e))?;
                    written.files.push(cover_file);
                    has_cover = true;
                }
                Err(e) => notes.push(format!("added without a cover: {}", e)),
            }
        } else {
            notes.push("added without a cover: the book has no readable cover image".to_string());
        }

        tx.execute(
            "UPDATE books SET path = ?1, has_cover = ?2 WHERE id = ?3",
            rusqlite::params![rel, has_cover as i64, id],
        )
        .map_err(|e| e.to_string())?;
        tx.execute(
            "INSERT INTO data (book, format, uncompressed_size, name) VALUES (?1, ?4, ?2, ?3)",
            rusqlite::params![id, size, base, format],
        )
        .map_err(|e| e.to_string())?;

        let meta = read_meta(&tx, id).map_err(|e| e.to_string())?;
        let opf = opf_xml(&meta, if has_cover { Some("cover.jpg") } else { None });
        let opf_file = folder.join("metadata.opf");
        std::fs::write(&opf_file, opf).map_err(|e| format!("Could not write metadata.opf: {}", e))?;
        written.files.push(opf_file);

        tx.commit().map_err(|e| e.to_string())?;
        Ok(AddedItem { id, title: found.title.clone() })
    })();
    if result.is_err() {
        written.undo();
    }
    result
}

pub fn run(
    conn: &mut Connection,
    library_path: &str,
    files: &[String],
    mut progress: impl FnMut(usize, usize),
) -> Result<AddReport, String> {
    check_schema(conn)?;
    conn.create_scalar_function("uuid4", 0, rusqlite::functions::FunctionFlags::SQLITE_UTF8, |_| {
        Ok(uuid::Uuid::new_v4().to_string())
    })
    .map_err(|e| e.to_string())?;

    let mut report = AddReport { added: vec![], skipped: vec![], notes: vec![] };
    for (i, f) in files.iter().enumerate() {
        let path = Path::new(f);
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| f.clone());
        let lower = name.to_lowercase();
        if !(lower.ends_with(".epub") || lower.ends_with(".azw3") || lower.ends_with(".mobi")) {
            report.skipped.push(SkipItem { file: name, reason: "Only EPUB, AZW3 and MOBI files can be added".to_string() });
        } else {
            let mut notes: Vec<String> = vec![];
            match add_one(conn, library_path, path, &mut notes) {
                Ok(item) => {
                    for n in notes {
                        report.notes.push(SkipItem { file: item.title.clone(), reason: n });
                    }
                    report.added.push(item);
                }
                Err(reason) => report.skipped.push(SkipItem { file: name, reason }),
            }
        }
        progress(i + 1, files.len());
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn languages_become_three_letter_codes() {
        assert_eq!(language_code("en").as_deref(), Some("eng"));
        assert_eq!(language_code("en-US").as_deref(), Some("eng"));
        assert_eq!(language_code("deu").as_deref(), Some("deu"));
        assert_eq!(language_code("x"), None);
    }

    #[test]
    fn dates_become_stored_dates() {
        assert_eq!(stored_date("2008-05-01").as_deref(), Some("2008-05-01 00:00:00+00:00"));
        assert_eq!(stored_date("2008-05-01T10:00:00Z").as_deref(), Some("2008-05-01 00:00:00+00:00"));
        assert_eq!(stored_date("2008").as_deref(), Some("2008-01-01 00:00:00+00:00"));
        assert_eq!(stored_date("0000-00-00"), None);
        assert_eq!(stored_date("soon"), None);
    }

    #[test]
    fn identifiers_are_picked_out_of_the_noise() {
        assert_eq!(identifier(Some("ISBN".to_string()), "978-0"), Some(("isbn".to_string(), "978-0".to_string())));
        assert_eq!(identifier(Some("uuid".to_string()), "abc"), None);
        assert_eq!(identifier(None, "urn:uuid:123"), None);
        assert_eq!(identifier(None, "urn:isbn:9780441172719"), Some(("isbn".to_string(), "9780441172719".to_string())));
        assert_eq!(identifier(None, "9780441172719"), Some(("isbn".to_string(), "9780441172719".to_string())));
        assert_eq!(identifier(None, "something-else"), None);
    }

    #[test]
    fn author_lists_compare_without_order_or_case() {
        assert_eq!(author_key(&["B".to_string(), "a".to_string()]), author_key(&["A".to_string(), "b".to_string()]));
        assert_eq!(author_key(&[]), vec!["unknown".to_string()]);
    }

    fn fake_azw3(exth: &[(u32, &[u8])]) -> Vec<u8> {
        let mut entries = Vec::new();
        for (kind, value) in exth {
            entries.extend(kind.to_be_bytes());
            entries.extend(((value.len() + 8) as u32).to_be_bytes());
            entries.extend(*value);
        }
        let mut rec0 = vec![0u8; 16 + 232];
        rec0[16..20].copy_from_slice(b"MOBI");
        rec0[20..24].copy_from_slice(&232u32.to_be_bytes());
        rec0[28..32].copy_from_slice(&65001u32.to_be_bytes());
        rec0[108..112].copy_from_slice(&2u32.to_be_bytes());
        rec0[128..132].copy_from_slice(&0x40u32.to_be_bytes());
        rec0.extend(b"EXTH");
        rec0.extend(((12 + entries.len()) as u32).to_be_bytes());
        rec0.extend((exth.len() as u32).to_be_bytes());
        rec0.extend(entries);
        let name_at = rec0.len();
        rec0.extend(b"Fallback name");
        rec0[84..88].copy_from_slice(&(name_at as u32).to_be_bytes());
        rec0[88..92].copy_from_slice(&13u32.to_be_bytes());
        let records = [rec0, b"text".to_vec(), b"\xff\xd8\xff\xe0picture".to_vec()];
        let mut out = vec![0u8; 78 + 8 * records.len()];
        out[76..78].copy_from_slice(&(records.len() as u16).to_be_bytes());
        let mut at = out.len();
        for (i, r) in records.iter().enumerate() {
            out[78 + 8 * i..82 + 8 * i].copy_from_slice(&(at as u32).to_be_bytes());
            at += r.len();
        }
        for r in records {
            out.extend(r);
        }
        out
    }

    #[test]
    fn kindle_metadata_is_read() {
        let bytes = fake_azw3(&[
            (503, b"Chapterhouse: Dune"),
            (100, b"Herbert, Frank & Doe, Jane"),
            (101, b"Ace"),
            (106, b"1987-07-01"),
            (113, b"B001O1O6IQ"),
            (105, b"Science fiction; Dune"),
            (524, b"en"),
            (201, &0u32.to_be_bytes()),
        ]);
        let f = azw3_metadata(&bytes).unwrap();
        assert_eq!(f.title, "Chapterhouse: Dune");
        assert_eq!(f.authors, vec!["Frank Herbert".to_string(), "Jane Doe".to_string()]);
        assert_eq!(f.publisher.as_deref(), Some("Ace"));
        assert_eq!(f.published.as_deref(), Some("1987-07-01 00:00:00+00:00"));
        assert_eq!(f.identifiers, vec![("mobi-asin".to_string(), "B001O1O6IQ".to_string())]);
        assert_eq!(f.tags, vec!["Science fiction".to_string(), "Dune".to_string()]);
        assert_eq!(f.languages, vec!["eng".to_string()]);
        assert_eq!(f.cover.as_deref(), Some(&b"\xff\xd8\xff\xe0picture"[..]));
    }

    #[test]
    fn a_calibre_uuid_is_not_an_asin_and_the_name_is_the_fallback_title() {
        let f = azw3_metadata(&fake_azw3(&[(113, b"afc45438-5672-4ccb-a86d-e623f7e70a99")])).unwrap();
        assert!(f.identifiers.is_empty());
        assert_eq!(f.title, "Fallback name");
        assert!(f.cover.is_none());
    }

    #[test]
    fn not_a_kindle_file() {
        assert!(azw3_metadata(b"PK\x03\x04 a zip file, not a palm database").is_none());
    }

    #[test]
    fn kindle_authors_are_turned_around() {
        assert_eq!(kindle_author("Herbert, Frank"), "Frank Herbert");
        assert_eq!(kindle_author("Frank Herbert"), "Frank Herbert");
        assert_eq!(kindle_author("Martin Luther King, Jr."), "Martin Luther King, Jr.");
        assert_eq!(kindle_author("a, b, c"), "a, b, c");
    }

    #[test]
    fn windows_1252_quotes_come_out_right() {
        assert_eq!(decode_1252(b"\x93Hi\x94 \x96 caf\xe9"), "\u{201c}Hi\u{201d} \u{2013} café");
    }
}
