//! Whether Pandora may write to a library.
//!
//! Pandora's save code is written for calibre's database layout as it has been tested. Calibre
//! changes that layout from time to time and numbers each change in `PRAGMA user_version`. A library
//! from a newer calibre, or one missing something the save code needs, still opens for browsing and
//! reading, but editing and restore are switched off, so nothing is written that calibre does not
//! expect.

use rusqlite::Connection;
use serde::Serialize;

/// The newest layout Pandora has been tested against. Calibre only ever moves this number up, and
/// upgrades a library the first time a newer calibre opens it.
pub const NEWEST_VERIFIED_SCHEMA: i64 = 26;

/// Every table and column the save code reads or writes. If calibre ever renames or drops one, the
/// save code would fail or, worse, write something calibre does not expect. An empty list of columns
/// only asks for the table. A test below checks that every table the save code writes is listed.
const REQUIRED_COLUMNS: &[(&str, &[&str])] = &[
    ("books", &["id", "title", "sort", "author_sort", "path", "has_cover", "timestamp", "pubdate", "series_index", "last_modified"]),
    ("authors", &["id", "name", "sort"]),
    ("books_authors_link", &["id", "book", "author"]),
    ("tags", &["id", "name"]),
    ("books_tags_link", &["book", "tag"]),
    ("series", &["id", "name"]),
    ("books_series_link", &["book", "series"]),
    ("publishers", &["id", "name"]),
    ("books_publishers_link", &["book", "publisher"]),
    ("languages", &["id", "lang_code"]),
    ("books_languages_link", &["book", "lang_code", "item_order"]),
    ("identifiers", &["id", "book", "type", "val"]),
    ("comments", &["book", "text"]),
    ("ratings", &["id", "rating"]),
    ("books_ratings_link", &["book", "rating"]),
    ("data", &["id", "book", "format", "name"]),
    ("custom_columns", &[]),
];

/// Triggers calibre relies on when a book changes, which the save code relies on in turn.
const REQUIRED_TRIGGERS: &[&str] = &["books_update_trg"];

/// What the window needs to know about a library.
#[derive(Serialize)]
pub struct LibraryStatus {
    pub writable: bool,
    /// Why editing is off, in a sentence. Empty when it is on.
    pub reason: String,
    /// The library's layout number, or -1 if it could not be read.
    pub schema: i64,
}

fn table_columns(conn: &Connection, table: &str) -> Result<Vec<String>, String> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({})", table)).map_err(|e| e.to_string())?;
    let rows = stmt.query_map([], |r| r.get::<_, String>(1)).map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<String>, rusqlite::Error>>().map_err(|e| e.to_string())
}

fn has_trigger(conn: &Connection, name: &str) -> Result<bool, String> {
    conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'trigger' AND name = ?1",
        [name],
        |r| r.get::<_, i64>(0),
    )
    .map(|n| n > 0)
    .map_err(|e| e.to_string())
}

/// Ok if Pandora may edit this library. Otherwise the reason, as a sentence for the person.
pub fn check_write_support(conn: &Connection) -> Result<(), String> {
    let layout: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(|e| e.to_string())?;
    if layout > NEWEST_VERIFIED_SCHEMA {
        return Err(format!(
            "Editing is off: this library was made by a newer calibre than Pandora has been tested with (database layout {layout}, tested up to {NEWEST_VERIFIED_SCHEMA})."
        ));
    }
    for (table, columns) in REQUIRED_COLUMNS {
        let found = table_columns(conn, table)?;
        if found.is_empty() {
            return Err(format!("Editing is off: this library has no \"{table}\" table, which Pandora needs."));
        }
        for column in *columns {
            if !found.iter().any(|f| f.as_str() == *column) {
                return Err(format!(
                    "Editing is off: the \"{table}\" table in this library has no \"{column}\" column, which Pandora needs."
                ));
            }
        }
    }
    for trigger in REQUIRED_TRIGGERS {
        if !has_trigger(conn, trigger)? {
            return Err(format!(
                "Editing is off: this library is missing the \"{trigger}\" trigger that calibre uses when a book changes."
            ));
        }
    }
    Ok(())
}

pub fn status(conn: &Connection) -> LibraryStatus {
    let schema = conn.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0)).unwrap_or(-1);
    match check_write_support(conn) {
        Ok(()) => LibraryStatus { writable: true, reason: String::new(), schema },
        Err(reason) => LibraryStatus { writable: false, reason, schema },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A database with everything the save code needs, at the given layout number. The skips leave
    /// out one thing each, so a test can check that its absence is noticed. "" means skip nothing.
    fn build(layout: i64, skip_table: &str, skip_column: (&str, &str), with_trigger: bool) -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        for (table, columns) in REQUIRED_COLUMNS {
            if *table == skip_table {
                continue;
            }
            let mut defs: Vec<String> = columns
                .iter()
                .filter(|c| (*table, **c) != skip_column)
                .map(|c| format!("{} TEXT", c))
                .collect();
            if defs.is_empty() {
                defs.push("id INTEGER".to_string());
            }
            conn.execute(&format!("CREATE TABLE {} ({})", table, defs.join(", ")), []).unwrap();
        }
        if with_trigger {
            for trigger in REQUIRED_TRIGGERS {
                conn.execute_batch(&format!("CREATE TRIGGER {} AFTER UPDATE ON books BEGIN SELECT 1; END;", trigger)).unwrap();
            }
        }
        conn.execute_batch(&format!("PRAGMA user_version = {}", layout)).unwrap();
        conn
    }

    #[test]
    fn a_layout_with_everything_is_accepted() {
        let conn = build(NEWEST_VERIFIED_SCHEMA, "", ("", ""), true);
        assert_eq!(check_write_support(&conn), Ok(()));
    }

    #[test]
    fn an_older_layout_with_everything_is_accepted() {
        let conn = build(20, "", ("", ""), true);
        assert_eq!(check_write_support(&conn), Ok(()));
    }

    #[test]
    fn a_newer_layout_is_refused() {
        let conn = build(NEWEST_VERIFIED_SCHEMA + 1, "", ("", ""), true);
        let err = check_write_support(&conn).unwrap_err();
        assert!(err.contains("newer calibre"), "{}", err);
        assert!(err.contains(&(NEWEST_VERIFIED_SCHEMA + 1).to_string()), "{}", err);
    }

    #[test]
    fn a_missing_table_is_refused_and_named() {
        let conn = build(NEWEST_VERIFIED_SCHEMA, "books_languages_link", ("", ""), true);
        let err = check_write_support(&conn).unwrap_err();
        assert!(err.contains("books_languages_link") && err.contains("no"), "{}", err);
    }

    #[test]
    fn a_missing_column_is_refused_and_named() {
        let conn = build(NEWEST_VERIFIED_SCHEMA, "", ("books", "last_modified"), true);
        let err = check_write_support(&conn).unwrap_err();
        assert!(err.contains("books") && err.contains("last_modified"), "{}", err);
    }

    #[test]
    fn a_missing_trigger_is_refused() {
        let conn = build(NEWEST_VERIFIED_SCHEMA, "", ("", ""), false);
        let err = check_write_support(&conn).unwrap_err();
        assert!(err.contains("books_update_trg"), "{}", err);
    }

    #[test]
    fn an_empty_database_is_refused() {
        let conn = Connection::open_in_memory().unwrap();
        let err = check_write_support(&conn).unwrap_err();
        assert!(err.contains("\"books\""), "{}", err);
    }

    #[test]
    fn status_reports_the_layout_and_the_reason() {
        let good = status(&build(NEWEST_VERIFIED_SCHEMA, "", ("", ""), true));
        assert!(good.writable && good.reason.is_empty() && good.schema == NEWEST_VERIFIED_SCHEMA);
        let newer = status(&build(NEWEST_VERIFIED_SCHEMA + 1, "", ("", ""), true));
        assert!(!newer.writable && newer.schema == NEWEST_VERIFIED_SCHEMA + 1 && newer.reason.contains("newer calibre"));
    }

    /// If someone adds a write to a new table in library.rs, this fails until the table is listed
    /// above, so the list cannot quietly fall behind the code.
    #[test]
    fn every_table_the_save_code_writes_is_listed() {
        let source = include_str!("library.rs");
        let listed: Vec<&str> = REQUIRED_COLUMNS.iter().map(|(t, _)| *t).collect();
        let mut missing: Vec<String> = Vec::new();
        for keyword in ["INSERT INTO ", "UPDATE ", "DELETE FROM "] {
            for (at, _) in source.match_indices(keyword) {
                let name: String = source[at + keyword.len()..]
                    .chars()
                    .take_while(|c| c.is_ascii_lowercase() || *c == '_')
                    .collect();
                if !name.is_empty() && !listed.contains(&name.as_str()) && !missing.contains(&name) {
                    missing.push(name);
                }
            }
        }
        assert!(missing.is_empty(), "library.rs writes to tables that REQUIRED_COLUMNS does not list: {:?}", missing);
    }
}
