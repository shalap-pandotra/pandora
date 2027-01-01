//! Highlights made in the reader.
//!
//! A highlight is kept in calibre's own form: the same JSON calibre's viewer writes, with the same
//! fields (uuid, start_cfi, end_cfi, spine_index, spine_name, highlighted_text, style, notes,
//! timestamp). For an EPUB in a calibre library they go into the library's `annotations` table as
//! calibre's viewer saves them (user_type "local", user "viewer"), so calibre's viewer and its
//! annotations browser show Pandora's highlights and Pandora shows calibre's.
//!
//! Everything else is kept in Pandora's own file, reader-highlights.json, keyed the same way as
//! reading positions:
//! - a file that is not in a calibre library;
//! - a MOBI or AZW3, which calibre's viewer lays out differently from Pandora's converted copy, so
//!   the positions would not line up in calibre;
//! - a library Pandora may not write to (made by a newer calibre, say). Its calibre highlights are
//!   still shown.
//!
//! A deleted highlight is not removed but kept as a tombstone (removed: true, with the time it
//! was deleted), as calibre does. Calibre's viewer merges its own copy of a book's highlights with
//! the library's, newest wins, and would bring a highlight that simply vanished back.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;
use serde_json::{Map, Value};
use tauri::AppHandle;
use unicode_normalization::UnicodeNormalization;

const FILE: &str = "reader-highlights.json";
const USER_TYPE: &str = "local";
const USER: &str = "viewer";
/// Calibre writes this between a highlight's text and its note in `searchable_text`.
const NOTE_SEPARATOR: &str = "\n\u{1f}\n";

/// One writer at a time, across every reader window.
static LOCK: Mutex<()> = Mutex::new(());

/// A library book's place in calibre.
#[derive(Debug, PartialEq)]
struct CalibreBook {
    library: PathBuf,
    book: i64,
}

#[derive(Serialize)]
pub struct Loaded {
    highlights: Vec<Value>,
    /// "calibre" when new highlights go into the library, otherwise "pandora".
    place: &'static str,
}

/// The library and book id of a file in a calibre library, worked out from where the file is:
/// calibre keeps each book at <library>/<author folder>/<title folder>/<file>, and books.path is
/// "<author folder>/<title folder>". A known uuid must match the book found there.
fn calibre_book(path: &Path, uuid: Option<&str>) -> Option<CalibreBook> {
    let title_dir = path.parent()?;
    let author_dir = title_dir.parent()?;
    let library = author_dir.parent()?;
    if !library.join("metadata.db").is_file() {
        return None;
    }
    let rel = format!(
        "{}/{}",
        author_dir.file_name()?.to_string_lossy(),
        title_dir.file_name()?.to_string_lossy()
    );
    let conn = crate::library::open_library(&library.to_string_lossy()).ok()?;
    let (book, found_uuid): (i64, Option<String>) = conn
        .query_row("SELECT id, uuid FROM books WHERE path = ?1", [&rel], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()
        .ok()
        .flatten()?;
    if let Some(uuid) = uuid {
        if found_uuid.as_deref() != Some(uuid) {
            return None;
        }
    }
    Some(CalibreBook { library: library.to_path_buf(), book })
}

fn is_epub(path: &Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("epub"))
}

/// Whether this library has calibre's annotations table in the form the code below reads.
fn has_annotations(conn: &Connection) -> bool {
    let columns = |table: &str| -> Vec<String> {
        let Ok(mut stmt) = conn.prepare(&format!("PRAGMA table_info({table})")) else { return Vec::new() };
        stmt.query_map([], |r| r.get::<_, String>(1))
            .map(|rows| rows.filter_map(Result::ok).collect())
            .unwrap_or_default()
    };
    let found = columns("annotations");
    ["book", "format", "user_type", "user", "timestamp", "annot_id", "annot_type", "annot_data", "searchable_text"]
        .iter()
        .all(|c| found.iter().any(|f| f == c))
}

/// Ok when new highlights may be written into this library.
fn check_writable(conn: &Connection) -> Result<(), String> {
    crate::compat::check_write_support(conn)?;
    if !has_annotations(conn) {
        return Err("This library has no annotations table".into());
    }
    let dirtied: i64 = conn
        .query_row("SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'annotations_dirtied'", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    if dirtied == 0 {
        return Err("This library has no annotations_dirtied table".into());
    }
    Ok(())
}

// ---- Time, as calibre writes it

/// Now, as calibre's viewer writes it (2027-01-01T09:30:00.000Z), and as seconds.
fn now() -> (String, f64) {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let millis = since.as_millis() as i64;
    (iso(millis), millis as f64 / 1000.0)
}

fn iso(millis: i64) -> String {
    let secs = millis.div_euclid(1000);
    let ms = millis.rem_euclid(1000);
    let days = secs.div_euclid(86_400);
    let rest = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{ms:03}Z", rest / 3600, rest / 60 % 60, rest % 60)
}

// Howard Hinnant's days-to-date and date-to-days.
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Seconds since 1970 for an ISO 8601 time as calibre and Python write them: a date, a time with
/// or without a fraction, and Z, an offset or nothing (UTC). None if it is not one.
fn parse_iso(s: &str) -> Option<f64> {
    let s = s.trim();
    let (date, time) = s.split_once(['T', ' '])?;
    let mut parts = date.splitn(3, '-');
    let y: i64 = parts.next()?.parse().ok()?;
    let m: i64 = parts.next()?.parse().ok()?;
    let d: i64 = parts.next()?.parse().ok()?;
    let (clock, offset) = match time.find(['Z', 'z', '+', '-']) {
        Some(i) => (&time[..i], &time[i..]),
        None => (time, ""),
    };
    let mut hms = clock.splitn(3, ':');
    let h: f64 = hms.next()?.parse().ok()?;
    let mi: f64 = hms.next()?.parse().ok()?;
    let sec: f64 = hms.next().unwrap_or("0").parse().ok()?;
    let shift = match offset.chars().next() {
        Some(sign @ ('+' | '-')) => {
            let rest = offset[1..].replace(':', "");
            let oh: f64 = rest.get(..2)?.parse().ok()?;
            let om: f64 = rest.get(2..4).unwrap_or("0").parse().ok()?;
            let v = oh * 3600.0 + om * 60.0;
            if sign == '+' { v } else { -v }
        }
        _ => 0.0,
    };
    Some(days_from_civil(y, m, d) as f64 * 86_400.0 + h * 3600.0 + mi * 60.0 + sec - shift)
}

fn stamp(hl: &Value) -> f64 {
    hl.get("timestamp").and_then(Value::as_str).and_then(parse_iso).unwrap_or(0.0)
}

fn uuid_of(hl: &Value) -> Option<&str> {
    hl.get("uuid").and_then(Value::as_str).filter(|u| !u.is_empty())
}

/// Both lists together, one entry per uuid, the newest winning. Tombstones are kept, so that a
/// deletion in one place hides the highlight in the other.
fn merge(lists: impl IntoIterator<Item = Vec<Value>>) -> Vec<Value> {
    let mut order: Vec<String> = Vec::new();
    let mut best: HashMap<String, Value> = HashMap::new();
    for hl in lists.into_iter().flatten() {
        let Some(uuid) = uuid_of(&hl).map(str::to_string) else { continue };
        match best.get(&uuid) {
            Some(old) if stamp(old) >= stamp(&hl) => {}
            Some(_) => {
                best.insert(uuid, hl);
            }
            None => {
                order.push(uuid.clone());
                best.insert(uuid, hl);
            }
        }
    }
    order.into_iter().filter_map(|u| best.remove(&u)).collect()
}

fn is_removed(hl: &Value) -> bool {
    hl.get("removed").and_then(Value::as_bool).unwrap_or(false)
}

/// What calibre keeps of a deleted highlight.
fn tombstone(uuid: &str, style: Option<&Value>) -> Value {
    let mut map = Map::new();
    map.insert("type".into(), "highlight".into());
    map.insert("uuid".into(), uuid.into());
    if let Some(style) = style {
        map.insert("style".into(), style.clone());
    }
    map.insert("removed".into(), true.into());
    Value::Object(map)
}

/// The text calibre's annotation search looks in: the highlighted text, then the note.
fn searchable(hl: &Value) -> String {
    let mut text = hl.get("highlighted_text").and_then(Value::as_str).unwrap_or("").to_string();
    if let Some(notes) = hl.get("notes").and_then(Value::as_str).filter(|n| !n.is_empty()) {
        text.push_str(NOTE_SEPARATOR);
        text.push_str(notes);
    }
    text.nfkc().collect()
}

/// A highlight from the reader, checked and cut down to calibre's fields.
fn clean(hl: Value) -> Result<Value, String> {
    let Value::Object(map) = hl else { return Err("Not a highlight".into()) };
    let text = |k: &str| map.get(k).and_then(Value::as_str).map(str::to_string);
    let uuid = text("uuid").filter(|u| !u.is_empty() && u.len() <= 64).ok_or("A highlight needs a uuid")?;
    let start = text("start_cfi").filter(|c| c.starts_with('/')).ok_or("A highlight needs a start")?;
    let end = text("end_cfi").filter(|c| c.starts_with('/')).ok_or("A highlight needs an end")?;
    let spine_index = map.get("spine_index").and_then(Value::as_u64).ok_or("A highlight needs its spine index")?;
    let mut out = Map::new();
    out.insert("type".into(), "highlight".into());
    out.insert("uuid".into(), uuid.into());
    out.insert("start_cfi".into(), start.into());
    out.insert("end_cfi".into(), end.into());
    out.insert("spine_index".into(), spine_index.into());
    out.insert("spine_name".into(), text("spine_name").unwrap_or_default().into());
    out.insert("highlighted_text".into(), text("highlighted_text").unwrap_or_default().into());
    if let Some(style) = map.get("style").filter(|s| s.is_object()) {
        out.insert("style".into(), style.clone());
    }
    if let Some(notes) = text("notes").filter(|n| !n.trim().is_empty()) {
        out.insert("notes".into(), notes.into());
    }
    if let Some(Value::Array(titles)) = map.get("toc_family_titles") {
        let titles: Vec<Value> = titles.iter().filter(|t| t.is_string()).cloned().collect();
        out.insert("toc_family_titles".into(), Value::Array(titles));
    }
    Ok(Value::Object(out))
}

// ---- calibre's table

fn calibre_read(conn: &Connection, book: i64) -> Result<Vec<Value>, String> {
    if !has_annotations(conn) {
        return Ok(Vec::new());
    }
    let mut stmt = conn
        .prepare(
            "SELECT annot_data FROM annotations WHERE book = ?1 AND format = 'EPUB' AND user_type = ?2 AND user = ?3 AND annot_type = 'highlight'",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(rusqlite::params![book, USER_TYPE, USER], |r| r.get::<_, String>(0))
        .map_err(|e| e.to_string())?;
    Ok(rows.filter_map(Result::ok).filter_map(|data| serde_json::from_str(&data).ok()).collect())
}

fn calibre_write(conn: &Connection, book: i64, hl: &Value, seconds: f64) -> Result<(), String> {
    let uuid = uuid_of(hl).ok_or("A highlight needs a uuid")?;
    let data = serde_json::to_string(hl).map_err(|e| e.to_string())?;
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    // Calibre copies a book's annotations into its metadata backup when it is marked here.
    tx.execute("INSERT OR IGNORE INTO annotations_dirtied (book) VALUES (?1)", [book]).map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT INTO annotations (book, format, user_type, user, timestamp, annot_id, annot_type, annot_data, searchable_text)
         VALUES (?1, 'EPUB', ?2, ?3, ?4, ?5, 'highlight', ?6, ?7)
         ON CONFLICT(book, user_type, user, format, annot_type, annot_id) DO UPDATE SET
             timestamp = excluded.timestamp, annot_data = excluded.annot_data, searchable_text = excluded.searchable_text",
        rusqlite::params![book, USER_TYPE, USER, seconds, uuid, data, if is_removed(hl) { String::new() } else { searchable(hl) }],
    )
    .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())
}

// ---- Pandora's file

fn file_read(app: &AppHandle) -> Result<HashMap<String, Vec<Value>>, String> {
    crate::reader::read_json(app, FILE)
}

fn file_write(app: &AppHandle, all: &HashMap<String, Vec<Value>>) -> Result<(), String> {
    crate::reader::write_json(app, FILE, all)
}

/// Puts `hl` in the file under `key`, over any entry with its uuid.
fn file_put(app: &AppHandle, key: &str, hl: Value) -> Result<(), String> {
    let mut all = file_read(app)?;
    let list = all.entry(key.to_string()).or_default();
    let uuid = uuid_of(&hl).map(str::to_string);
    list.retain(|old| uuid_of(old).map(str::to_string) != uuid);
    list.push(hl);
    file_write(app, &all)
}

/// Takes the entry with this uuid out of the file, if it is there.
fn file_drop(app: &AppHandle, key: &str, uuid: &str) -> Result<(), String> {
    let mut all = file_read(app)?;
    let Some(list) = all.get_mut(key) else { return Ok(()) };
    let before = list.len();
    list.retain(|old| uuid_of(old) != Some(uuid));
    if list.len() == before {
        return Ok(());
    }
    if list.is_empty() {
        all.remove(key);
    }
    file_write(app, &all)
}

// ---- What the reader asks for

/// Where this window's book keeps its highlights: the calibre book, if it is one, and whether new
/// highlights may be written there.
fn place_of(app: &AppHandle, label: &str) -> Result<(Option<CalibreBook>, bool), String> {
    let (path, uuid) = crate::reader::current(app, label).ok_or("No book for this window")?;
    if !is_epub(&path) {
        return Ok((None, false));
    }
    let Some(book) = calibre_book(&path, uuid.as_deref()) else { return Ok((None, false)) };
    let writable = crate::library::open_library_rw(&book.library.to_string_lossy())
        .map_err(|e| e.to_string())
        .and_then(|conn| check_writable(&conn))
        .is_ok();
    Ok((Some(book), writable))
}

/// Every highlight of the window's book that is not deleted, calibre's and Pandora's together.
pub fn list(app: &AppHandle, label: &str, key: &str) -> Result<Loaded, String> {
    let _guard = LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let (calibre, writable) = place_of(app, label)?;
    let mut lists = Vec::new();
    if let Some(book) = &calibre {
        let conn = crate::library::open_library(&book.library.to_string_lossy()).map_err(|e| e.to_string())?;
        lists.push(calibre_read(&conn, book.book)?);
    }
    lists.push(file_read(app)?.remove(key).unwrap_or_default());
    let highlights = merge(lists).into_iter().filter(|hl| !is_removed(hl)).collect();
    Ok(Loaded { highlights, place: if writable { "calibre" } else { "pandora" } })
}

/// Saves a new or changed highlight and gives it back as saved, with its new timestamp.
pub fn save(app: &AppHandle, label: &str, key: &str, hl: Value) -> Result<Value, String> {
    let mut hl = clean(hl)?;
    let (iso, seconds) = now();
    hl["timestamp"] = iso.into();
    let _guard = LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let uuid = uuid_of(&hl).unwrap_or_default().to_string();
    match place_of(app, label)? {
        (Some(book), true) => {
            let conn = crate::library::open_library_rw(&book.library.to_string_lossy()).map_err(|e| e.to_string())?;
            calibre_write(&conn, book.book, &hl, seconds)?;
            // It lives in the library now, so any older copy in Pandora's file goes.
            file_drop(app, key, &uuid)?;
        }
        _ => file_put(app, key, hl.clone())?,
    }
    Ok(hl)
}

/// Deletes a highlight, leaving a tombstone where it was kept.
pub fn remove(app: &AppHandle, label: &str, key: &str, uuid: &str, style: Option<Value>) -> Result<(), String> {
    let (iso, seconds) = now();
    let mut dead = tombstone(uuid, style.as_ref().filter(|s| s.is_object()));
    dead["timestamp"] = iso.into();
    let _guard = LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    match place_of(app, label)? {
        (Some(book), true) => {
            let conn = crate::library::open_library_rw(&book.library.to_string_lossy()).map_err(|e| e.to_string())?;
            calibre_write(&conn, book.book, &dead, seconds)?;
            file_drop(app, key, uuid)
        }
        // The library can't be written to, or there is none: the tombstone goes in Pandora's file,
        // where it also hides a copy in the library that can't be deleted from here.
        _ => file_put(app, key, dead),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// calibre's annotations tables and triggers, as schema upgrade 23 creates them.
    fn calibre_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            r#"
CREATE TABLE books (id INTEGER PRIMARY KEY, title TEXT, path TEXT, uuid TEXT);
INSERT INTO books (id, title, path, uuid) VALUES (7, 'Dracula', 'Bram Stoker/Dracula (7)', 'abc');
CREATE TABLE annotations_dirtied(id INTEGER PRIMARY KEY, book INTEGER NOT NULL, UNIQUE(book));
CREATE TABLE annotations ( id INTEGER PRIMARY KEY,
    book INTEGER NOT NULL,
    format TEXT NOT NULL COLLATE NOCASE,
    user_type TEXT NOT NULL,
    user TEXT NOT NULL,
    timestamp REAL NOT NULL,
    annot_id TEXT NOT NULL,
    annot_type TEXT NOT NULL,
    annot_data TEXT NOT NULL,
    searchable_text TEXT NOT NULL DEFAULT "",
    UNIQUE(book, user_type, user, format, annot_type, annot_id)
);
CREATE INDEX annot_idx ON annotations (book);
CREATE VIRTUAL TABLE annotations_fts USING fts5(searchable_text,
    content = 'annotations', content_rowid = 'id', tokenize = 'unicode61 remove_diacritics 2');
CREATE VIRTUAL TABLE annotations_fts_stemmed USING fts5(searchable_text,
    content = 'annotations', content_rowid = 'id', tokenize = 'porter unicode61 remove_diacritics 2');
CREATE TRIGGER annotations_fts_insert_trg AFTER INSERT ON annotations
BEGIN
    INSERT INTO annotations_fts(rowid, searchable_text) VALUES (NEW.id, NEW.searchable_text);
    INSERT INTO annotations_fts_stemmed(rowid, searchable_text) VALUES (NEW.id, NEW.searchable_text);
END;
CREATE TRIGGER annotations_fts_update_trg AFTER UPDATE ON annotations
BEGIN
    INSERT INTO annotations_fts(annotations_fts, rowid, searchable_text) VALUES('delete', OLD.id, OLD.searchable_text);
    INSERT INTO annotations_fts(rowid, searchable_text) VALUES (NEW.id, NEW.searchable_text);
    INSERT INTO annotations_fts_stemmed(annotations_fts_stemmed, rowid, searchable_text) VALUES('delete', OLD.id, OLD.searchable_text);
    INSERT INTO annotations_fts_stemmed(rowid, searchable_text) VALUES (NEW.id, NEW.searchable_text);
END;
CREATE TRIGGER fkc_annot_insert
        BEFORE INSERT ON annotations
        BEGIN
            SELECT CASE
                WHEN (SELECT id from books WHERE id=NEW.book) IS NULL
                THEN RAISE(ABORT, 'Foreign key violation: book not in books')
            END;
        END;
"#,
        )
        .unwrap();
        conn
    }

    fn sample() -> Value {
        json!({
            "type": "highlight", "uuid": "u1", "start_cfi": "/2/4/2/1:5", "end_cfi": "/2/4/2/1:20",
            "spine_index": 3, "spine_name": "OEBPS/ch1.xhtml", "highlighted_text": "the ﬁrst words",
            "style": {"type": "builtin", "kind": "color", "which": "yellow"}, "notes": "a note",
            "junk": 1
        })
    }

    #[test]
    fn writes_and_updates_a_calibre_row() {
        let conn = calibre_db();
        let mut hl = clean(sample()).unwrap();
        assert!(hl.get("junk").is_none());
        hl["timestamp"] = "2027-01-01T00:00:00.000Z".into();
        calibre_write(&conn, 7, &hl, 1.0).unwrap();
        hl["notes"] = "changed".into();
        calibre_write(&conn, 7, &hl, 2.0).unwrap();
        let rows: Vec<(String, f64, String)> = conn
            .prepare("SELECT annot_data, timestamp, searchable_text FROM annotations")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].1, 2.0);
        // NFKC turns the ligature into two letters, as calibre does.
        assert_eq!(rows[0].2, "the first words\n\u{1f}\nchanged");
        assert_eq!(calibre_read(&conn, 7).unwrap()[0]["notes"], "changed");
        let dirtied: i64 = conn.query_row("SELECT COUNT(*) FROM annotations_dirtied WHERE book = 7", [], |r| r.get(0)).unwrap();
        assert_eq!(dirtied, 1);
        // The search index calibre uses finds it.
        let found: i64 = conn
            .query_row("SELECT COUNT(*) FROM annotations_fts WHERE annotations_fts MATCH 'changed'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(found, 1);
    }

    #[test]
    fn a_tombstone_replaces_the_row() {
        let conn = calibre_db();
        let mut hl = clean(sample()).unwrap();
        hl["timestamp"] = "2027-01-01T00:00:00.000Z".into();
        calibre_write(&conn, 7, &hl, 1.0).unwrap();
        let mut dead = tombstone("u1", hl.get("style"));
        dead["timestamp"] = "2027-01-01T00:00:01.000Z".into();
        calibre_write(&conn, 7, &dead, 2.0).unwrap();
        let back = calibre_read(&conn, 7).unwrap();
        assert_eq!(back.len(), 1);
        assert!(is_removed(&back[0]));
        assert!(back[0].get("highlighted_text").is_none());
    }

    #[test]
    fn a_missing_book_is_refused() {
        let conn = calibre_db();
        let hl = clean(sample()).unwrap();
        assert!(calibre_write(&conn, 99, &hl, 1.0).is_err());
    }

    #[test]
    fn newest_wins_when_merging() {
        let a = vec![json!({"uuid": "x", "timestamp": "2027-01-01T00:00:00.000Z", "n": 1})];
        let b = vec![
            json!({"uuid": "x", "timestamp": "2027-01-01T00:00:00.500000+00:00", "n": 2}),
            json!({"uuid": "y", "timestamp": "2026-01-01T00:00:00Z", "n": 3}),
        ];
        let merged = merge([a, b]);
        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0]["n"], 2);
        assert_eq!(merged[1]["n"], 3);
    }

    #[test]
    fn times_read_and_write() {
        assert_eq!(iso(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(iso(1_798_788_702_637), "2027-01-01T07:31:42.637Z");
        assert_eq!(parse_iso("2027-01-01T07:31:42.637Z"), Some(1_798_788_702.637));
        assert_eq!(parse_iso("2027-01-01T13:01:42.637+05:30"), Some(1_798_788_702.637));
        assert_eq!(parse_iso("nonsense"), None);
    }

    #[test]
    fn finds_a_library_book_from_its_path() {
        let dir = std::env::temp_dir().join(format!("pandora-hl-{}", uuid::Uuid::new_v4()));
        let book_dir = dir.join("Bram Stoker").join("Dracula (7)");
        std::fs::create_dir_all(&book_dir).unwrap();
        let db = Connection::open(dir.join("metadata.db")).unwrap();
        db.execute_batch(
            "CREATE TABLE books (id INTEGER PRIMARY KEY, path TEXT, uuid TEXT);
             INSERT INTO books VALUES (7, 'Bram Stoker/Dracula (7)', 'abc');",
        )
        .unwrap();
        drop(db);
        let file = book_dir.join("Dracula - Bram Stoker.epub");
        assert_eq!(calibre_book(&file, Some("abc")), Some(CalibreBook { library: dir.clone(), book: 7 }));
        assert_eq!(calibre_book(&file, None).map(|b| b.book), Some(7));
        assert_eq!(calibre_book(&file, Some("other")), None);
        assert_eq!(calibre_book(&dir.join("loose.epub"), None), None);
        std::fs::remove_dir_all(&dir).ok();
    }
}
