// Prevents additional console window on Windows in release, DO NOT REMOVE!!

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod library;
mod reader;
mod restore;
mod compat;
mod columns;
mod epub_meta;
mod add;
mod export;
mod book_cache;
mod editor;
mod beautify;
mod toc;
mod cover;
mod files;
mod highlights;
#[cfg(windows)]
mod edge;

use std::sync::Mutex;
use tauri::State;
use tauri::Emitter;
use tauri::Manager;
use rusqlite::Connection;

struct AppState {
    library_path: Mutex<Option<String>>,
    conn: Mutex<Option<Connection>>,
    backed_up: Mutex<bool>,
}

fn config_path(app: &tauri::AppHandle) -> std::path::PathBuf {
    let dir = app.path().app_config_dir().expect("no config dir");
    std::fs::create_dir_all(&dir).ok();
    dir.join("config.json")
}

#[tauri::command]
fn save_last_library_path(app: tauri::AppHandle, path: String) -> Result<(), String> {
    let json = serde_json::json!({ "last_library_path": path });
    std::fs::write(config_path(&app), json.to_string()).map_err(|e| e.to_string())
}

#[tauri::command]
fn load_last_library_path(app: tauri::AppHandle) -> Option<String> {
    let content = std::fs::read_to_string(config_path(&app)).ok()?;
    let parsed: serde_json::Value = serde_json::from_str(&content).ok()?;
    parsed.get("last_library_path")?.as_str().map(String::from)
}

#[tauri::command]
fn set_library_path(path: String, state: State<AppState>) -> Result<(), String> {
    let conn = library::open_library(&path).map_err(|e| e.to_string())?;
    *state.conn.lock().unwrap() = Some(conn);
    *state.library_path.lock().unwrap() = Some(path);
    *state.backed_up.lock().unwrap() = false;
    Ok(())
}

fn get_path(state: &State<AppState>) -> Result<String, String> {
    state.library_path.lock().unwrap().clone().ok_or_else(|| "No library path set".to_string())
}

fn with_conn<T>(state: &State<AppState>, f: impl FnOnce(&Connection) -> Result<T, String>) -> Result<T, String> {
    let guard = state.conn.lock().unwrap();
    let conn = guard.as_ref().ok_or("No library open")?;
    f(conn)
}

#[tauri::command]
fn get_authors(state: State<AppState>) -> Result<Vec<library::FilterRow>, String> {
    with_conn(&state, |conn| library::list_authors(conn).map_err(|e| e.to_string()))
}

#[tauri::command]
fn get_series(state: State<AppState>) -> Result<Vec<library::FilterRow>, String> {
    with_conn(&state, |conn| library::list_series(conn).map_err(|e| e.to_string()))
}

#[tauri::command]
fn get_tags(state: State<AppState>) -> Result<Vec<library::FilterRow>, String> {
    with_conn(&state, |conn| library::list_tags(conn).map_err(|e| e.to_string()))
}

#[tauri::command]
fn get_multi_text_columns(state: State<AppState>) -> Result<Vec<library::MultiTextColumn>, String> {
    with_conn(&state, |conn| library::list_multi_text_columns(conn).map_err(|e| e.to_string()))
}

#[tauri::command]
fn get_custom_columns(state: State<AppState>) -> Result<Vec<columns::CustomColumnDef>, String> {
    with_conn(&state, |conn| columns::custom_columns(conn).map_err(|e| e.to_string()))
}

#[tauri::command]
fn get_column_values(key: String, state: State<AppState>) -> Result<Vec<columns::CellValue>, String> {
    with_conn(&state, |conn| columns::values(conn, &key))
}

#[tauri::command]
fn get_comments(book_id: i64, state: State<AppState>) -> Result<Option<String>, String> {
    with_conn(&state, |conn| library::get_comments(conn, book_id).map_err(|e| e.to_string()))
}

#[tauri::command]
fn get_books_filtered(filter: library::BookFilter, state: State<AppState>) -> Result<Vec<library::Book>, String> {
    let path = get_path(&state)?;
    with_conn(&state, |conn| library::list_books(conn, &path, &filter).map_err(|e| e.to_string()))
}

#[tauri::command(async)]
fn export_plan(ids: Vec<i64>, options: export::ExportOptions, state: State<AppState>) -> Result<export::PlanReport, String> {
    let library = get_path(&state)?;
    with_conn(&state, |conn| Ok(export::plan(conn, &library, &ids, &options)))
}

#[tauri::command]
async fn export_books(
    app: tauri::AppHandle,
    ids: Vec<i64>,
    options: export::ExportOptions,
    state: State<'_, AppState>,
) -> Result<export::ExportReport, String> {
    let library = get_path(&state)?;
    tauri::async_runtime::spawn_blocking(move || {
        let conn = library::open_library(&library).map_err(|e| e.to_string())?;
        export::run(&conn, &library, &ids, &options, |done, total| {
            let _ = app.emit("export-progress", serde_json::json!({ "done": done, "total": total }));
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

fn backup_once(app: &tauri::AppHandle, state: &State<AppState>) -> Result<(), String> {
    let mut done = state.backed_up.lock().unwrap();
    if *done {
        return Ok(());
    }
    let library = get_path(state)?;
    let src = std::path::Path::new(&library).join("metadata.db");
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|e| e.to_string())?
        .join("backups");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs();
    let name = std::path::Path::new(&library)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "library".into());
    let prefix = format!("{}-", name);

    // Existing backups of this library, newest first.
    let mut existing: Vec<(u64, std::path::PathBuf)> = std::fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let path = entry.path();
            let file = path.file_name()?.to_string_lossy().to_string();
            let secs = file.strip_prefix(&prefix)?.strip_suffix(".db")?.parse::<u64>().ok()?;
            Some((secs, path))
        })
        .collect();
    existing.sort_by(|a, b| b.0.cmp(&a.0));

    if let Some((_, newest)) = existing.first() {
        if files_identical(&src, newest).unwrap_or(false) {
            *done = true;
            return Ok(());
        }
    }

    let dest = dir.join(format!("{}{}.db", prefix, stamp));
    std::fs::copy(&src, &dest).map_err(|e| e.to_string())?;
    *done = true;
    eprintln!("backup written to {}", dest.display());

    // Keep only the newest few backups of this library.
    for (_, old) in existing.iter().skip(MAX_BACKUPS - 1) {
        let _ = std::fs::remove_file(old);
    }
    Ok(())
}

const MAX_BACKUPS: usize = 10;

fn files_identical(a: &std::path::Path, b: &std::path::Path) -> std::io::Result<bool> {
    use std::io::Read;
    if std::fs::metadata(a)?.len() != std::fs::metadata(b)?.len() {
        return Ok(false);
    }
    let mut fa = std::io::BufReader::new(std::fs::File::open(a)?);
    let mut fb = std::io::BufReader::new(std::fs::File::open(b)?);
    let (mut ba, mut bb) = ([0u8; 65536], [0u8; 65536]);
    loop {
        let na = fa.read(&mut ba)?;
        if na == 0 {
            return Ok(true);
        }
        fb.read_exact(&mut bb[..na])?;
        if ba[..na] != bb[..na] {
            return Ok(false);
        }
    }
}

#[tauri::command]
async fn add_books(
    app: tauri::AppHandle,
    files: Vec<String>,
    state: State<'_, AppState>,
) -> Result<add::AddReport, String> {
    with_conn(&state, |conn| compat::check_write_support(conn))?;
    backup_once(&app, &state)?;
    let path = get_path(&state)?;
    let app_for_progress = app.clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<add::AddReport, String> {
        let mut conn = library::open_library_rw(&path).map_err(|e| e.to_string())?;
        add::run(&mut conn, &path, &files, |done, total| {
            let _ = app_for_progress.emit("add-progress", serde_json::json!({ "done": done, "total": total }));
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn get_next_series_index(series: String, state: State<AppState>) -> Result<f64, String> {
    with_conn(&state, |conn| library::next_series_index(conn, &series).map_err(|e| e.to_string()))
}

fn log_renames(app: &tauri::AppHandle, library: &str, moves: &[(String, String)]) {
    if moves.is_empty() {
        return;
    }
    let Ok(base) = app.path().app_config_dir() else { return };
    let dir = base.join("backups");
    let _ = std::fs::create_dir_all(&dir);
    let name = std::path::Path::new(library)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "library".into());
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut text = String::new();
    for (from, to) in moves {
        text.push_str(&format!("{}\t{}\t{}\n", stamp, from, to));
    }
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join(format!("{}-renames.log", name)))
    {
        let _ = f.write_all(text.as_bytes());
    }
}

#[tauri::command]
fn get_custom_editor(book_id: i64, state: State<AppState>) -> Result<Vec<library::CustomEditorColumn>, String> {
    with_conn(&state, |conn| library::custom_editor_data(conn, book_id).map_err(|e| e.to_string()))
}

#[tauri::command]
fn get_edit_extras(book_id: i64, state: State<AppState>) -> Result<library::EditExtras, String> {
    with_conn(&state, |conn| library::edit_extras(conn, book_id).map_err(|e| e.to_string()))
}

#[tauri::command(async)]
fn preview_cover(path: String) -> Result<library::CoverPreview, String> {
    library::preview_cover(&path)
}

fn check_edit(edit: &library::MetadataEdit) -> Result<(), String> {
    if let Some(stars) = edit.rating {
        if !(0..=5).contains(&stars) {
            return Err("Rating must be between 0 and 5 stars".to_string());
        }
    }
    if let Some(i) = edit.series_index {
        if !i.is_finite() {
            return Err("Series number must be a number".to_string());
        }
    }
    for d in [&edit.date_added, &edit.published].into_iter().flatten() {
        if !library::valid_stored_date(d) {
            return Err("That date isn't valid".to_string());
        }
    }
    if let Some(codes) = &edit.languages {
        for c in codes {
            if !library::valid_language_code(c) {
                return Err(format!("\"{}\" isn't a known language code", c));
            }
        }
    }
    Ok(())
}

#[tauri::command]
async fn save_metadata_batch(
    app: tauri::AppHandle,
    items: Vec<library::BatchItem>,
    state: State<'_, AppState>,
) -> Result<Vec<String>, library::BatchError> {
    let plain = |message: String| library::BatchError { book_id: None, message };
    for it in &items {
        check_edit(&it.edit)
            .map_err(|message| library::BatchError { book_id: Some(it.book_id), message })?;
    }
    with_conn(&state, |conn| compat::check_write_support(conn)).map_err(plain)?;
    backup_once(&app, &state).map_err(plain)?;
    let path = get_path(&state).map_err(plain)?;
    let app_for_log = app.clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<Vec<String>, library::BatchError> {
        let mut conn = library::open_library_rw(&path)
            .map_err(|e| library::BatchError { book_id: None, message: e.to_string() })?;
        let moves = library::write_metadata_batch(&mut conn, &path, &items)?;
        log_renames(&app_for_log, &path, &moves);
        // Tell the open reader windows, so a book's title changes there at once.
        for it in &items {
            if let Ok(Some((uuid, title))) = library::book_uuid_and_title(&conn, it.book_id) {
                let _ = app_for_log.emit("book-title-changed", serde_json::json!({ "uuid": uuid, "title": title }));
            }
        }
        let mut notes = Vec::new();
        for it in &items {
            if matches!(it.edit.cover, Some(library::CoverEdit::Set { .. })) {
                if let Err(note) = library::sync_cover_into_epub(&conn, &path, it.book_id) {
                    notes.push(note);
                }
            }
        }
        Ok(notes)
    })
        .await
        .map_err(|e| library::BatchError { book_id: None, message: e.to_string() })?
}

#[tauri::command]
async fn open_book(app: tauri::AppHandle, book_id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let library = get_path(&state)?;
    let path = with_conn(&state, |conn| library::readable_path(conn, &library, book_id).map_err(|e| e.to_string()))?
        .ok_or("This book has no EPUB, AZW3 or MOBI")?;
    if !path.is_file() {
        return Err("The book's file is missing from the library folder".to_string());
    }
    let uuid = with_conn(&state, |conn| library::book_uuid(conn, book_id).map_err(|e| e.to_string()))?;
    reader::open_window(&app, path, uuid)
}

/// Opens the book editor for a library book's EPUB.
#[tauri::command]
async fn open_editor(app: tauri::AppHandle, book_id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let library = get_path(&state)?;
    let path = with_conn(&state, |conn| library::epub_path(conn, &library, book_id).map_err(|e| e.to_string()))?
        .ok_or("Only EPUB books can be edited, and this book has no EPUB")?;
    if !path.is_file() {
        return Err("The book's file is missing from the library folder".to_string());
    }
    let (title, folder): (String, String) = with_conn(&state, |conn| {
        conn.query_row("SELECT title, path FROM books WHERE id = ?1", [book_id], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(|e| e.to_string())
    })?;
    // The library's cover for the book, which the editor's cover tool can put into it.
    let cover = std::path::Path::new(&library).join(folder).join("cover.jpg");
    editor::open_window(&app, path, Some((library, book_id)), title, Some(cover))
}

#[tauri::command]
async fn editor_file_links(app: tauri::AppHandle, window: tauri::WebviewWindow, name: String) -> Result<Vec<String>, String> {
    editor::file_links(&app, window.label(), &name)
}

#[tauri::command]
async fn editor_file_rename(app: tauri::AppHandle, window: tauri::WebviewWindow, name: String, new_name: String) -> Result<editor::FileChange, String> {
    editor::file_rename(&app, window.label(), &name, &new_name)
}

#[tauri::command]
async fn editor_file_delete(app: tauri::AppHandle, window: tauri::WebviewWindow, name: String) -> Result<editor::FileChange, String> {
    editor::file_delete(&app, window.label(), &name)
}

#[tauri::command]
async fn editor_file_add(app: tauri::AppHandle, window: tauri::WebviewWindow, kind: String, path: Option<String>, after: Option<String>) -> Result<editor::FileChange, String> {
    editor::file_add(&app, window.label(), &kind, path, after)
}

#[tauri::command]
fn editor_cover(app: tauri::AppHandle, window: tauri::WebviewWindow) -> Result<editor::CoverInfo, String> {
    editor::cover_info(&app, window.label())
}

#[tauri::command]
async fn editor_cover_apply(app: tauri::AppHandle, window: tauri::WebviewWindow, source: String, path: Option<String>) -> Result<Vec<(String, String)>, String> {
    editor::cover_apply(&app, window.label(), &source, path)
}

#[tauri::command]
fn editor_load(app: tauri::AppHandle, window: tauri::WebviewWindow) -> Result<editor::EditorBook, String> {
    editor::load(&app, window.label())
}

#[tauri::command]
fn editor_read(app: tauri::AppHandle, window: tauri::WebviewWindow, name: String) -> Result<String, String> {
    editor::read(&app, window.label(), &name)
}

#[tauri::command]
fn editor_saved(app: tauri::AppHandle, window: tauri::WebviewWindow, name: String) -> Result<String, String> {
    editor::saved(&app, window.label(), &name)
}

#[tauri::command]
fn editor_stage(app: tauri::AppHandle, window: tauri::WebviewWindow, name: String, text: String) -> Result<(), String> {
    editor::stage(&app, window.label(), name, text)
}

/// One file's text tidied, or nothing when it is already tidy or could not be tidied safely.
#[tauri::command]
async fn editor_beautify(name: String, text: String) -> Option<String> {
    beautify::beautify(&name, &text)
}

/// Every page, stylesheet and XML file in the window's book, tidied.
#[tauri::command]
async fn editor_beautify_all(app: tauri::AppHandle, window: tauri::WebviewWindow) -> Result<Vec<(String, String)>, String> {
    editor::beautify_all(&app, window.label())
}

#[tauri::command]
async fn editor_toc(app: tauri::AppHandle, window: tauri::WebviewWindow) -> Result<toc::Read, String> {
    editor::toc_read(&app, window.label())
}

#[tauri::command]
async fn editor_toc_generate(app: tauri::AppHandle, window: tauri::WebviewWindow, mode: String, number: bool) -> Result<Vec<toc::Entry>, String> {
    editor::toc_generate(&app, window.label(), &mode, number)
}

#[tauri::command]
async fn editor_toc_apply(app: tauri::AppHandle, window: tauri::WebviewWindow, entries: Vec<toc::Entry>) -> Result<Vec<(String, String)>, String> {
    editor::toc_apply(&app, window.label(), &entries)
}

/// Saves the editor's changes into the book file, with a backup of the file as it was.
#[tauri::command]
async fn editor_save(app: tauri::AppHandle, window: tauri::WebviewWindow, state: State<'_, AppState>) -> Result<(), String> {
    let backups = app.path().app_local_data_dir().map_err(|e| e.to_string())?.join("book-backups");
    let label = window.label().to_string();
    let saver = app.clone();
    let (book, size) = tauri::async_runtime::spawn_blocking(move || editor::save(&saver, &label, &backups))
        .await
        .map_err(|e| e.to_string())??;
    // calibre keeps each file's size in the database. Only the library the book came from is
    // touched, and only when Pandora may write to it.
    if let Some((library, id)) = book {
        if get_path(&state).ok().as_deref() == Some(library.as_str()) {
            if let Ok(conn) = library::open_library_rw(&library) {
                if compat::check_write_support(&conn).is_ok() {
                    let _ = conn.execute(
                        "UPDATE data SET uncompressed_size = ?1 WHERE book = ?2 AND upper(format) = 'EPUB'",
                        rusqlite::params![size as i64, id],
                    );
                }
            }
        }
    }
    Ok(())
}

#[tauri::command]
fn reader_load(app: tauri::AppHandle, state: State<AppState>, window: tauri::WebviewWindow) -> Result<reader::OpenedBook, String> {
    let mut opened = reader::load(&app, window.label())?;
    // A book from a library shows the library's title, which edits in Pandora change, and not the
    // title written inside the file.
    if let Some(uuid) = opened.book_uuid().map(str::to_string) {
        let title = with_conn(&state, |conn| library::book_title_by_uuid(conn, &uuid).map_err(|e| e.to_string())).ok().flatten();
        opened.set_book_title(title);
    }
    Ok(opened)
}

/// Puts a window back on the book it had before its last swap, when the new one would not open.
#[tauri::command]
fn reader_revert(app: tauri::AppHandle, window: tauri::WebviewWindow) -> Result<(), String> {
    reader::revert(&app, window.label())
}

/// The library the reader's picker shows: the one open in Pandora, or else the last one used.
/// The reader opens it on its own, read-only, only for as long as one query takes.
fn reader_library(app: &tauri::AppHandle, state: &State<AppState>) -> Result<(String, Connection), String> {
    let path = state
        .library_path
        .lock()
        .unwrap()
        .clone()
        .or_else(|| load_last_library_path(app.clone()))
        .ok_or("No library has been opened in Pandora yet")?;
    let conn = library::open_library(&path).map_err(|e| e.to_string())?;
    Ok((path, conn))
}

#[tauri::command(async)]
fn reader_library_books(app: tauri::AppHandle, state: State<AppState>) -> Result<Vec<library::PickerBook>, String> {
    let (_, conn) = reader_library(&app, &state)?;
    library::readable_books(&conn).map_err(|e| e.to_string())
}

/// Swaps the book in this reader window for a library book (by id) or any file on disk.
#[tauri::command(async)]
fn reader_replace(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    state: State<AppState>,
    book_id: Option<i64>,
    path: Option<String>,
) -> Result<(), String> {
    let (path, uuid) = match (book_id, path) {
        (Some(id), _) => {
            let (library, conn) = reader_library(&app, &state)?;
            let path = library::readable_path(&conn, &library, id)
                .map_err(|e| e.to_string())?
                .ok_or("This book has no EPUB or AZW3")?;
            let uuid = library::book_uuid(&conn, id).map_err(|e| e.to_string())?;
            (path, uuid)
        }
        (None, Some(path)) => (std::path::PathBuf::from(path), None),
        (None, None) => return Err("No book was chosen".to_string()),
    };
    reader::replace(&app, window.label(), path, uuid)
}

/// Once the library window is gone, everything the library held is let go: the open
/// metadata.db and its path. Only the book windows remain.
fn release_library(app: &tauri::AppHandle) {
    let state = app.state::<AppState>();
    *state.conn.lock().unwrap() = None;
    *state.library_path.lock().unwrap() = None;
    *state.backed_up.lock().unwrap() = false;
}

/// Launching Pandora again brings the library back in the running process: its window is
/// shown if it is still open, or built again from the app's configuration if it was closed.
fn show_library(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.set_focus();
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let Some(config) = app.config().app.windows.first().cloned() else { return };
        match tauri::WebviewWindowBuilder::from_config(&app, &config).and_then(|b| b.build()) {
            Ok(window) => {
                let _ = window.set_focus();
            }
            Err(e) => eprintln!("could not reopen the library window: {e}"),
        }
    });
}

fn book_from_args(args: impl IntoIterator<Item = String>, cwd: &std::path::Path) -> Option<std::path::PathBuf> {
    args.into_iter()
        .filter(|a| !a.starts_with('-'))
        .map(|a| {
            let p = std::path::PathBuf::from(a);
            if p.is_absolute() { p } else { cwd.join(p) }
        })
        .find(|p| p.is_file() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("epub") || e.eq_ignore_ascii_case("azw3") || e.eq_ignore_ascii_case("mobi")))
}

fn open_handed_book(app: &tauri::AppHandle, path: std::path::PathBuf) {
    if let Err(e) = reader::open_window(app, path, None) {
        eprintln!("could not open the book Windows handed over: {e}");
        show_library(app);
    }
}

#[tauri::command]
fn reader_settings(app: tauri::AppHandle, key: Option<String>) -> reader::BookView {
    reader::book_settings(&app, key.as_deref())
}

#[tauri::command]
fn set_reader_settings(app: tauri::AppHandle, window: tauri::WebviewWindow, key: Option<String>, settings: reader::Settings) -> Result<reader::BookView, String> {
    reader::set_book_settings(&app, window.label(), key, settings)
}

#[tauri::command]
fn set_reader_default(app: tauri::AppHandle, window: tauri::WebviewWindow, key: Option<String>, settings: reader::Settings) -> Result<reader::BookView, String> {
    reader::set_default_settings(&app, window.label(), key, settings)
}

#[tauri::command]
fn reset_reader_book(app: tauri::AppHandle, window: tauri::WebviewWindow, key: String) -> Result<reader::BookView, String> {
    reader::reset_book_settings(&app, window.label(), key)
}

#[tauri::command]
fn reader_position(app: tauri::AppHandle, key: String) -> Option<reader::Position> {
    reader::position(&app, &key)
}

#[tauri::command]
fn save_reader_position(app: tauri::AppHandle, key: String, position: reader::Position) -> Result<(), String> {
    reader::set_position(&app, key, position)
}

/// The highlights of the book in this reader window.
#[tauri::command(async)]
fn reader_highlights(app: tauri::AppHandle, window: tauri::WebviewWindow, key: String) -> Result<highlights::Loaded, String> {
    highlights::list(&app, window.label(), &key)
}

#[tauri::command(async)]
fn save_highlight(app: tauri::AppHandle, window: tauri::WebviewWindow, key: String, highlight: serde_json::Value) -> Result<serde_json::Value, String> {
    highlights::save(&app, window.label(), &key, highlight)
}

#[tauri::command(async)]
fn delete_highlight(app: tauri::AppHandle, window: tauri::WebviewWindow, key: String, uuid: String, style: Option<serde_json::Value>) -> Result<(), String> {
    highlights::remove(&app, window.label(), &key, &uuid, style)
}

/// Whether this library can be edited. Pandora only writes to database layouts it has been tested
/// against. Any other library still opens, for browsing and reading.
#[tauri::command]
fn library_status(state: State<AppState>) -> Result<compat::LibraryStatus, String> {
    with_conn(&state, |conn| {
        let status = compat::status(conn);
        Ok(status)
    })
}

/// The backups of the open library that a restore can go back to.
#[tauri::command(async)]
fn list_backups(app: tauri::AppHandle, state: State<AppState>) -> Result<Vec<restore::BackupInfo>, String> {
    let library = get_path(&state)?;
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?.join("backups");
    Ok(restore::list_backups(&dir, std::path::Path::new(&library)))
}

/// Puts the open library back the way one of its backups had it. See restore.rs.
#[tauri::command]
async fn restore_backup(
    app: tauri::AppHandle,
    file: String,
    state: State<'_, AppState>,
) -> Result<restore::RestoreReport, String> {
    let library = get_path(&state)?;
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?.join("backups");
    with_conn(&state, |conn| compat::check_write_support(conn))?;
    // Windows will not replace a file that is open, so Pandora lets go of its own copy first.
    *state.conn.lock().unwrap() = None;
    let for_restore = library.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        restore::restore(&dir, std::path::Path::new(&for_restore), &file, now)
    })
        .await
        .map_err(|e| e.to_string())?;
    // Whatever happened, the library is opened again.
    match library::open_library(&library) {
        Ok(conn) => *state.conn.lock().unwrap() = Some(conn),
        Err(e) => {
            return Err(if result.is_ok() {
                format!("The library was restored but could not be opened again: {}. Close Pandora and open it again.", e)
            } else {
                    format!("The library could not be opened again: {}", e)
                })
        }
    }
    *state.backed_up.lock().unwrap() = false;
    result
}

#[tauri::command]
fn nudge_pointer() {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::Foundation::POINT;
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            SendInput, INPUT, INPUT_MOUSE, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_MOVE, MOUSEEVENTF_VIRTUALDESK,
        };
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetCursorPos, GetSystemMetrics, SetCursorPos, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
            SM_YVIRTUALSCREEN,
        };
        let mut p = POINT { x: 0, y: 0 };
        if GetCursorPos(&mut p) == 0 {
            return;
        }
        let (vx, vy) = (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN));
        let (vw, vh) = (GetSystemMetrics(SM_CXVIRTUALSCREEN), GetSystemMetrics(SM_CYVIRTUALSCREEN));
        if vw < 2 || vh < 2 {
            return;
        }
        // Absolute input runs from 0 to 65535 across the whole desktop.
        let scale = |v: i32, origin: i32, size: i32| ((v - origin) as i64 * 65535 / (size - 1) as i64) as i32;
        let mut input = INPUT::default();
        input.r#type = INPUT_MOUSE;
        input.Anonymous.mi.dx = scale(p.x + 1, vx, vw);
        input.Anonymous.mi.dy = scale(p.y, vy, vh);
        input.Anonymous.mi.dwFlags = MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK;
        SendInput(1, &input, std::mem::size_of::<INPUT>() as i32);
        let (x, y) = (p.x, p.y);
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(200));
            SetCursorPos(x, y);
        });
    }
}

fn main() {
    tauri::Builder::default()
        // Must come first, so a second launch is caught before anything else starts.
        .plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
            match book_from_args(args.into_iter().skip(1), std::path::Path::new(&cwd)) {
                Some(path) => open_handed_book(app, path),
                None => show_library(app),
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(reader::ReaderState::default())
        .manage(editor::EditorState::default())
        .register_asynchronous_uri_scheme_protocol(reader::PROTOCOL, reader::protocol)
        .register_asynchronous_uri_scheme_protocol(editor::PROTOCOL, editor::protocol)
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::Destroyed = event {
                if window.label() == "main" {
                    release_library(window.app_handle());
                } else if window.label().starts_with("editor-") {
                    editor::forget(window.app_handle(), window.label());
                } else {
                    reader::forget(window.app_handle(), window.label());
                }
            }
        })
        .manage(AppState {
            library_path: Mutex::new(None),
            conn: Mutex::new(None),
            backed_up: Mutex::new(false),
        })
        .setup(|app| {
            book_cache::prune_later(app.handle());
            let cwd = std::env::current_dir().unwrap_or_default();
            let args = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned());
            match book_from_args(args, &cwd) {
                Some(path) => open_handed_book(app.handle(), path),
                None => show_library(app.handle()),
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            set_library_path,
            get_authors,
            get_series,
            get_tags,
            get_books_filtered,
            get_multi_text_columns,
            get_comments,
            get_custom_columns,
            get_column_values,
            export_plan,
            export_books,
            get_next_series_index,
            add_books,
            save_metadata_batch,
            library_status,
            list_backups,
            restore_backup,
            get_custom_editor,
            get_edit_extras,
            preview_cover,
            save_last_library_path,
            load_last_library_path,
            open_book,
            open_editor,
            editor_load,
            editor_read,
            editor_stage,
            editor_saved,
            editor_save,
            editor_beautify,
            editor_beautify_all,
            editor_toc,
            editor_toc_generate,
            editor_toc_apply,
            editor_cover,
            editor_cover_apply,
            editor_file_links,
            editor_file_rename,
            editor_file_delete,
            editor_file_add,
            reader_load,
            reader_settings,
            set_reader_settings,
            set_reader_default,
            reset_reader_book,
            reader_position,
            save_reader_position,
            reader_highlights,
            save_highlight,
            delete_highlight,
            reader_library_books,
            reader_replace,
            reader_revert,
            nudge_pointer
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
