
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
    let found = read_epub(src)?;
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

        let book_file = folder.join(format!("{}.epub", base));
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
            notes.push("added without a cover: the EPUB has no readable cover image".to_string());
        }

        tx.execute(
            "UPDATE books SET path = ?1, has_cover = ?2 WHERE id = ?3",
            rusqlite::params![rel, has_cover as i64, id],
        )
        .map_err(|e| e.to_string())?;
        tx.execute(
            "INSERT INTO data (book, format, uncompressed_size, name) VALUES (?1, 'EPUB', ?2, ?3)",
            rusqlite::params![id, size, base],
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
        if !name.to_lowercase().ends_with(".epub") {
            report.skipped.push(SkipItem { file: name, reason: "Only EPUB files can be added".to_string() });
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
}
