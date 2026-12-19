
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Manager};

const VERSION: u32 = 2;

const KEEP_FOR: Duration = Duration::from_secs(30 * 24 * 60 * 60);

const STALE_TEMP: Duration = Duration::from_secs(24 * 60 * 60);

const MAX_BOOK: u64 = 512 * 1024 * 1024;

pub fn is_kindle(path: &Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("azw3") || e.eq_ignore_ascii_case("mobi"))
}

fn cache_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_cache_dir().map_err(|e| e.to_string())?;
    Ok(dir.join("book-cache"))
}

pub fn readable(app: &AppHandle, path: &Path) -> Result<PathBuf, String> {
    if !is_kindle(path) {
        return Ok(path.to_path_buf());
    }
    readable_in(&cache_dir(app)?, path)
}

/// Removes old copies, in the background, so startup does not wait for it.
pub fn prune_later(app: &AppHandle) {
    let Ok(dir) = cache_dir(app) else { return };
    std::thread::spawn(move || prune(&dir, SystemTime::now()));
}

fn readable_in(dir: &Path, path: &Path) -> Result<PathBuf, String> {
    let meta = std::fs::metadata(path).map_err(|_| "That file is missing".to_string())?;
    if meta.len() > MAX_BOOK {
        return Err("That book is too large to open".to_string());
    }
    let name = key(path, &meta);
    let copy = dir.join(format!("{name}.epub"));
    if copy.is_file() {
        // Its modified time marks when it was last opened, for pruning.
        let _ = std::fs::File::options().write(true).open(&copy).and_then(|f| f.set_modified(SystemTime::now()));
        return Ok(copy);
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let epub = ebook_rs::mobi::MobiBook::to_epub(&bytes).map_err(|e| match e {
        ebook_rs::EbookError::DrmProtected(_) => "Book is DRM protected.".to_string(),
        other => format!("That book could not be opened ({})", other.message()),
    })?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    // Written under another name first, so a copy that is there is always whole.
    let temp = dir.join(format!("{name}.tmp-{}", std::process::id()));
    std::fs::write(&temp, &epub).map_err(|e| e.to_string())?;
    if let Err(e) = std::fs::rename(&temp, &copy) {
        let _ = std::fs::remove_file(&temp);
        // Another window may have made the same copy at the same moment.
        if !copy.is_file() {
            return Err(e.to_string());
        }
    }
    Ok(copy)
}

/// Names a copy by everything that makes it out of date: the conversion version and the book's
/// path, size and modified time.
fn key(path: &Path, meta: &std::fs::Metadata) -> String {
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos());
    let text = format!("{VERSION}\n{}\n{}\n{modified}", path.to_string_lossy(), meta.len());
    format!("{:016x}", fnv1a(text.as_bytes()))
}

/// FNV-1a, a hash that stays the same across Rust versions (the standard library's does not
/// promise that), so copies keep their names after Pandora is rebuilt.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3))
}

fn prune(dir: &Path, now: SystemTime) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let limit = if name.contains(".tmp-") {
            STALE_TEMP
        } else if name.ends_with(".epub") {
            KEEP_FOR
        } else {
            continue;
        };
        let age = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| now.duration_since(t).ok());
        if age.is_some_and(|age| age > limit) {
            let _ = std::fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pandora-cache-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_hash_is_fnv1a() {
        assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
    }

    #[test]
    fn only_kindle_books_go_through_the_cache() {
        assert!(is_kindle(Path::new("C:/books/a.AZW3")));
        assert!(is_kindle(Path::new("C:/books/a.mobi")));
        assert!(!is_kindle(Path::new("C:/books/a.epub")));
    }

    #[test]
    fn a_changed_book_gets_a_new_copy_name() {
        let dir = temp_dir("key");
        let book = dir.join("book.azw3");
        std::fs::write(&book, b"one").unwrap();
        let first = key(&book, &std::fs::metadata(&book).unwrap());
        assert_eq!(first, key(&book, &std::fs::metadata(&book).unwrap()));
        std::fs::write(&book, b"longer").unwrap();
        assert_ne!(first, key(&book, &std::fs::metadata(&book).unwrap()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_that_is_not_kf8_is_refused_and_leaves_nothing() {
        let dir = temp_dir("refuse");
        let cache = dir.join("cache");
        let book = dir.join("fake.azw3");
        std::fs::write(&book, b"this is not a kindle book at all").unwrap();
        assert!(readable_in(&cache, &book).is_err());
        assert!(!cache.exists() || std::fs::read_dir(&cache).unwrap().next().is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn old_copies_and_stale_temps_are_pruned() {
        let dir = temp_dir("prune");
        for name in ["old.epub", "new.epub", "x.tmp-1", "notes.txt"] {
            std::fs::write(dir.join(name), b"x").unwrap();
        }
        let now = SystemTime::now();
        let set = |name: &str, ago: Duration| {
            let f = std::fs::File::options().write(true).open(dir.join(name)).unwrap();
            f.set_modified(now - ago).unwrap();
        };
        set("old.epub", KEEP_FOR + Duration::from_secs(60));
        set("x.tmp-1", STALE_TEMP + Duration::from_secs(60));
        set("notes.txt", KEEP_FOR * 2);
        prune(&dir, now);
        assert!(!dir.join("old.epub").exists());
        assert!(dir.join("new.epub").exists());
        assert!(!dir.join("x.tmp-1").exists());
        assert!(dir.join("notes.txt").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
