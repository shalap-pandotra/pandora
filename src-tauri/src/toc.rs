//! Reading, generating and writing a book's table of contents for the editor.
//!
//! A TOC is handled as a flat list of entries, each with a nesting level, which is easy to edit
//! (indent, outdent, move). It is read from the book's EPUB 3 nav document if it has one, or its
//! NCX, and written back into both, so EPUB 2 and EPUB 3 readers see the same TOC.
//!
//! Generating looks at the book's pages in reading order, in one of three ways: their headings,
//! lines that read like "Chapter 12" or "Part Two", or simply one entry per page. A heading or
//! line that has no id to link to gets one when the TOC is applied, and only then, so a TOC that
//! is generated and thrown away changes nothing.

use std::collections::{HashMap, HashSet};

use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use serde::{Deserialize, Serialize};

use crate::beautify::{tokens, Tok};
use crate::epub_meta::attr;

/// The files of a book the TOC needs, with changes not yet saved.
pub struct Book {
    /// Every text file by its path in the book.
    pub files: HashMap<String, String>,
    /// The pages in reading order.
    pub spine: Vec<String>,
    pub ncx: Option<String>,
    pub nav: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Entry {
    pub title: String,
    /// The page's path in the book, with `#id` for a place inside it.
    pub target: String,
    /// 0 for a top level entry, 1 for one inside it, and so on.
    pub level: u32,
    /// An id to give the target element when the TOC is applied, for one that has none yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub add_id: Option<AddId>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AddId {
    pub file: String,
    /// Where the element's start tag begins in the page.
    pub offset: usize,
    /// The start of the tag found there when the TOC was generated, such as `<h2`, to check the
    /// page has not changed since.
    pub tag: String,
    pub id: String,
}

#[derive(Serialize)]
pub struct Read {
    pub entries: Vec<Entry>,
    /// nav, ncx or none: where the entries came from.
    pub source: &'static str,
}

// ---- Paths

fn dir_of(path: &str) -> &str {
    path.rsplit_once('/').map(|(d, _)| d).unwrap_or("")
}

/// A book path from an href in a file at `base_dir`, keeping any `#fragment`.
fn resolve(base_dir: &str, href: &str) -> String {
    let (path, fragment) = match href.split_once('#') {
        Some((p, f)) => (p, Some(f)),
        None => (href, None),
    };
    let path = percent_encoding::percent_decode_str(path).decode_utf8_lossy();
    let mut parts: Vec<&str> = if base_dir.is_empty() { vec![] } else { base_dir.split('/').collect() };
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    let joined = parts.join("/");
    match fragment {
        Some(f) if !f.is_empty() => format!("{joined}#{f}"),
        _ => joined,
    }
}

/// Characters an href may hold as they are; everything else in a path is percent-encoded.
const HREF: &AsciiSet = &NON_ALPHANUMERIC.remove(b'-').remove(b'_').remove(b'.').remove(b'~');

/// The href for a book path, from a file at `from`.
fn href_to(from: &str, target: &str) -> String {
    let (path, fragment) = match target.split_once('#') {
        Some((p, f)) => (p, Some(f)),
        None => (target, None),
    };
    let base: Vec<&str> = if dir_of(from).is_empty() { vec![] } else { dir_of(from).split('/').collect() };
    let parts: Vec<&str> = path.split('/').collect();
    let (dirs, name) = parts.split_at(parts.len().saturating_sub(1));
    let common = base.iter().zip(dirs).take_while(|(a, b)| a == b).count();
    let mut out: Vec<String> = vec!["..".to_string(); base.len() - common];
    out.extend(dirs[common..].iter().chain(name).map(|p| utf8_percent_encode(p, HREF).to_string()));
    let href = out.join("/");
    match fragment {
        Some(f) => format!("{href}#{f}"),
        None => href,
    }
}

// ---- Text

fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0C')
}

/// Text with its entities read and its whitespace made single spaces.
fn clean(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let end = rest.as_bytes().iter().take(12).position(|&b| b == b';');
        match end.and_then(|e| entity(&rest[1..e]).map(|c| (c, e))) {
            Some((c, e)) => {
                out.push(c);
                rest = &rest[e + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out.split(|c: char| is_space(c) || c == '\u{a0}').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

fn entity(name: &str) -> Option<char> {
    if let Some(num) = name.strip_prefix('#') {
        let code = match num.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16).ok()?,
            None => num.parse().ok()?,
        };
        return char::from_u32(code);
    }
    Some(match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => ' ',
        "rsquo" => '\u{2019}',
        "lsquo" => '\u{2018}',
        "rdquo" => '\u{201d}',
        "ldquo" => '\u{201c}',
        "mdash" => '\u{2014}',
        "ndash" => '\u{2013}',
        "hellip" => '\u{2026}',
        _ => return None,
    })
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn local(name: &str) -> String {
    name.rsplit(':').next().unwrap_or(name).to_ascii_lowercase()
}

/// Where a slice of `whole` starts in it.
fn offset_in(whole: &str, part: &str) -> usize {
    part.as_ptr() as usize - whole.as_ptr() as usize
}

// ---- Reading

/// The book's TOC as it is now: from its nav document if it has one, otherwise its NCX.
pub fn read(book: &Book) -> Read {
    if let Some(nav) = &book.nav {
        if let Some(text) = book.files.get(nav) {
            let entries = read_nav(nav, text);
            if !entries.is_empty() || book.ncx.is_none() {
                return Read { entries, source: "nav" };
            }
        }
    }
    if let Some(ncx) = &book.ncx {
        if let Some(text) = book.files.get(ncx) {
            return Read { entries: read_ncx(ncx, text), source: "ncx" };
        }
    }
    Read { entries: Vec::new(), source: "none" }
}

fn read_ncx(path: &str, text: &str) -> Vec<Entry> {
    let Some(toks) = tokens(text, false) else { return Vec::new() };
    let dir = dir_of(path);
    let mut out: Vec<Entry> = Vec::new();
    // Each open navPoint's place in `out`, so its label and link land on it.
    let mut open: Vec<usize> = Vec::new();
    let mut in_text = false;
    for tok in toks {
        match tok {
            Tok::Start { name, raw, closed } => match local(name).as_str() {
                "navpoint" if !closed => {
                    open.push(out.len());
                    out.push(Entry { title: String::new(), target: String::new(), level: open.len() as u32 - 1, add_id: None });
                }
                "text" if !closed => in_text = open.last().is_some_and(|&i| out[i].title.is_empty()),
                "content" => {
                    if let (Some(&i), Some(src)) = (open.last(), attr(raw, "src")) {
                        if out[i].target.is_empty() {
                            out[i].target = resolve(dir, &src);
                        }
                    }
                }
                _ => {}
            },
            Tok::Text(t) if in_text => {
                if let Some(&i) = open.last() {
                    out[i].title.push_str(t);
                }
            }
            Tok::End { name, .. } => match local(name).as_str() {
                "navpoint" => {
                    open.pop();
                }
                "text" => in_text = false,
                _ => {}
            },
            _ => {}
        }
    }
    for e in &mut out {
        e.title = clean(&e.title);
    }
    out
}

fn read_nav(path: &str, text: &str) -> Vec<Entry> {
    let Some(toks) = tokens(text, true) else { return Vec::new() };
    let dir = dir_of(path);
    let mut out: Vec<Entry> = Vec::new();
    let mut nav_depth = 0usize; // nested elements inside the toc nav, 0 when outside it
    let mut lists = 0u32; // how many ol are open inside it
    let mut open: Vec<usize> = Vec::new(); // the entries of open li
    let mut in_label = false;
    for tok in toks {
        match tok {
            Tok::Start { name, raw, closed } => {
                let lname = local(name);
                if nav_depth == 0 {
                    if lname == "nav" && !closed && attr(raw, "epub:type").is_some_and(|t| t.split_whitespace().any(|w| w == "toc")) {
                        nav_depth = 1;
                    }
                    continue;
                }
                if !closed {
                    nav_depth += 1;
                }
                match lname.as_str() {
                    "ol" if !closed => lists += 1,
                    "li" if !closed => {
                        open.push(out.len());
                        out.push(Entry { title: String::new(), target: String::new(), level: lists.saturating_sub(1), add_id: None });
                    }
                    "a" | "span" if !closed => {
                        if let Some(&i) = open.last() {
                            if out[i].title.is_empty() && out[i].target.is_empty() {
                                in_label = true;
                                if let Some(href) = attr(raw, "href") {
                                    out[i].target = resolve(dir, &href);
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            Tok::Text(t) if in_label => {
                if let Some(&i) = open.last() {
                    out[i].title.push_str(t);
                }
            }
            Tok::End { name, .. } if nav_depth > 0 => {
                nav_depth -= 1;
                match local(name).as_str() {
                    "ol" => lists = lists.saturating_sub(1),
                    "li" => {
                        open.pop();
                    }
                    "a" | "span" => in_label = false,
                    _ => {}
                }
                if nav_depth == 0 {
                    break;
                }
            }
            _ => {}
        }
    }
    for e in &mut out {
        e.title = clean(&e.title);
    }
    out.retain(|e| !e.title.is_empty() || !e.target.is_empty());
    out
}

// ---- Generating

/// One element of a page found while generating: where its start tag is, its id and its text.
struct Found {
    file: String,
    offset: usize,
    tag: String,
    id: Option<String>,
    level: u32,
    text: String,
    /// Whether all its text is inside links, as on a page that is itself a table of contents.
    linked: bool,
}

/// Tags that sit inside a line of text. Any other tag separates words.
const INLINE: [&str; 18] = ["a", "abbr", "b", "big", "cite", "code", "em", "font", "i", "q", "s", "small", "span", "strong", "sub", "sup", "u", "tt"];

const BLOCKS: [&str; 10] = ["p", "div", "h1", "h2", "h3", "h4", "h5", "h6", "center", "section"];

/// The elements of a page that `wanted` picks, by their local name, with the text inside each.
fn find_elements(file: &str, text: &str, wanted: &dyn Fn(&str) -> bool) -> Vec<Found> {
    let Some(toks) = tokens(text, true) else { return Vec::new() };
    let mut out = Vec::new();
    // The element being read: its name, where it starts, its id and its text so far.
    let mut current: Option<(String, usize, String, Option<String>, String)> = None;
    let mut depth = 0usize;
    // Open links inside it, and whether any text has been outside a link.
    let mut links: Vec<usize> = Vec::new();
    let mut unlinked = false;
    for tok in toks {
        match (&mut current, tok) {
            (None, Tok::Start { name, raw, closed: false }) => {
                let lname = local(name);
                if wanted(&lname) {
                    let tag = raw[..raw.find(|c: char| is_space(c) || c == '>' || c == '/').unwrap_or(raw.len())].to_string();
                    current = Some((lname, offset_in(text, raw), tag, attr(raw, "id"), String::new()));
                    depth = 1;
                    links.clear();
                    unlinked = false;
                }
            }
            (Some(c), Tok::Start { name, raw, closed }) => {
                let lname = local(name);
                if !closed {
                    depth += 1;
                    if lname == "a" && attr(raw, "href").is_some() {
                        links.push(depth);
                    }
                }
                if !INLINE.contains(&lname.as_str()) {
                    c.4.push(' ');
                }
            }
            (Some(c), Tok::Text(t)) => {
                if links.is_empty() && !t.trim_matches(is_space).is_empty() {
                    unlinked = true;
                }
                c.4.push_str(t);
            }
            (Some(c), Tok::End { name, .. }) => {
                if links.last() == Some(&depth) {
                    links.pop();
                }
                depth -= 1;
                if depth == 0 {
                    let (lname, offset, tag, id, inner) = current.take().unwrap();
                    let level = lname.strip_prefix('h').and_then(|n| n.parse::<u32>().ok()).unwrap_or(0);
                    let text = clean(&inner);
                    let linked = !unlinked && !text.is_empty();
                    out.push(Found { file: file.to_string(), offset, tag, id, level, text, linked });
                } else if !INLINE.contains(&local(name).as_str()) {
                    c.4.push(' ');
                }
            }
            _ => {}
        }
    }
    out
}

/// Turns what was found into entries, giving anything without an id one to be added on apply.
fn to_entries(found: Vec<Found>, levels: &dyn Fn(&Found) -> u32, taken: &mut HashSet<String>) -> Vec<Entry> {
    let mut n = 0;
    found
        .into_iter()
        .filter(|f| !f.text.is_empty())
        .map(|f| {
            let level = levels(&f);
            let (target, add_id) = match &f.id {
                Some(id) => (format!("{}#{}", f.file, id), None),
                None => {
                    let id = loop {
                        n += 1;
                        let id = format!("toc-{n}");
                        if taken.insert(id.clone()) {
                            break id;
                        }
                    };
                    (
                        format!("{}#{}", f.file, id),
                        Some(AddId { file: f.file.clone(), offset: f.offset, tag: f.tag.clone(), id }),
                    )
                }
            };
            Entry { title: shorten(&f.text, 120), target, level, add_id }
        })
        .collect()
}

fn shorten(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let cut: String = text.chars().take(max).collect();
    let cut = cut.rsplit_once(' ').map(|(a, _)| a).unwrap_or(&cut);
    format!("{}…", cut.trim_end_matches([',', ';', ':', '.']))
}

/// Every id already used in the book's pages, so new ones never clash.
fn ids_in(book: &Book) -> HashSet<String> {
    let mut out = HashSet::new();
    for page in &book.spine {
        if let Some(text) = book.files.get(page) {
            let mut rest = text.as_str();
            while let Some(at) = rest.find(" id=\"") {
                rest = &rest[at + 5..];
                if let Some(end) = rest.find('"') {
                    out.insert(rest[..end].to_string());
                }
            }
        }
    }
    out
}

fn pages<'a>(book: &'a Book) -> impl Iterator<Item = (&'a String, &'a String)> + 'a {
    book.spine.iter().filter(move |p| Some(*p) != book.nav.as_ref()).filter_map(move |p| book.files.get(p).map(|t| (p, t)))
}

/// A TOC from the book's headings, nested by their level.
fn from_headings(book: &Book) -> Vec<Entry> {
    let mut found = Vec::new();
    for (page, text) in pages(book) {
        found.extend(find_elements(page, text, &|n| matches!(n, "h1" | "h2" | "h3" | "h4" | "h5" | "h6")).into_iter().filter(|f| !f.linked));
    }
    // The highest heading level used becomes the top of the TOC, and no entry is ever more than
    // one level deeper than the one before it.
    let top = found.iter().map(|f| f.level).min().unwrap_or(1);
    let mut taken = ids_in(book);
    let mut entries = to_entries(found, &|f| f.level - top, &mut taken);
    settle_levels(&mut entries);
    entries
}

const PART_WORDS: [&str; 3] = ["part", "book", "volume"];
const CHAPTER_WORDS: [&str; 12] = [
    "chapter", "prologue", "epilogue", "introduction", "preface", "foreword", "afterword", "appendix", "interlude",
    "letter", "section", "act",
];

/// Whether a text is only a chapter number, like "XV", "12" or "IV.".
fn is_number(text: &str) -> bool {
    let t = text.trim_end_matches('.');
    !t.is_empty()
        && t.len() <= 8
        && (t.chars().all(|c| "IVXLCDM".contains(c)) || (t.len() <= 3 && t.chars().all(|c| c.is_ascii_digit())))
}

/// What kind of line a short text is: 1 for a part, 2 for a chapter, 3 for a bare chapter
/// number, 0 for none of these.
fn line_kind(text: &str) -> u32 {
    if text.is_empty() || text.chars().count() > 80 {
        return 0;
    }
    if is_number(text) {
        return 3;
    }
    let first = text.split(|c: char| c.is_whitespace() || c == '.' || c == ':').next().unwrap_or("").to_lowercase();
    if PART_WORDS.contains(&first.as_str()) {
        1
    } else if CHAPTER_WORDS.contains(&first.as_str()) {
        2
    } else {
        0
    }
}

/// A TOC from lines that read like "Chapter 12" or "Part Two", with parts above chapters.
fn from_lines(book: &Book) -> Vec<Entry> {
    let mut found = Vec::new();
    for (page, text) in pages(book) {
        found.extend(find_elements(page, text, &|n| BLOCKS.contains(&n)).into_iter().filter(|f| !f.linked && line_kind(&f.text) > 0));
    }
    // A bare number only counts as a chapter in a book that numbers several chapters that way.
    if found.iter().filter(|f| line_kind(&f.text) == 3).count() < 3 {
        found.retain(|f| line_kind(&f.text) != 3);
    }
    // Parts above chapters, and bare numbers below chapters when a book has both: then they
    // number sections inside chapters.
    let has_parts = found.iter().any(|f| line_kind(&f.text) == 1);
    let has_chapters = found.iter().any(|f| f.text.to_lowercase().starts_with("chapter"));
    let chapter = if has_parts { 1 } else { 0 };
    let mut taken = ids_in(book);
    let mut entries = to_entries(
        found,
        &|f| match line_kind(&f.text) {
            1 => 0,
            3 if has_chapters => chapter + 1,
            _ => chapter,
        },
        &mut taken,
    );
    settle_levels(&mut entries);
    entries
}

/// Makes levels sound: the first entry is at the top, and none is more than one level below
/// the entry before it.
fn settle_levels(entries: &mut [Entry]) {
    let mut last: Option<u32> = None;
    for e in entries {
        e.level = match last {
            Some(l) => e.level.min(l + 1),
            None => 0,
        };
        last = Some(e.level);
    }
}

/// Names for front matter, known from words in a page's file name.
const FRONT: [(&str, &str); 9] = [
    ("cover", "Cover"),
    ("titlepage", "Title Page"),
    ("title", "Title Page"),
    ("copyright", "Copyright"),
    ("dedication", "Dedication"),
    ("epigraph", "Epigraph"),
    ("contents", "Contents"),
    ("acknowledg", "Acknowledgements"),
    ("about", "About the Author"),
];

/// Words a page of front or back matter starts with, and the name it gets.
const MATTER: [(&str, &str); 19] = [
    ("table of contents", "Contents"),
    ("contents", "Contents"),
    ("books by", "Also By"),
    ("also by", "Also By"),
    ("other books by", "Also By"),
    ("by the same author", "Also By"),
    ("praise for", "Praise"),
    ("about the author", "About the Author"),
    ("acknowledg", "Acknowledgements"),
    ("introduction", "Introduction"),
    ("preface", "Preface"),
    ("foreword", "Foreword"),
    ("prologue", "Prologue"),
    ("epilogue", "Epilogue"),
    ("afterword", "Afterword"),
    ("glossary", "Glossary"),
    ("appendix", "Appendix"),
    ("dramatis personae", "Dramatis Personae"),
    ("list of characters", "List of Characters"),
];

/// A name for a page of front or back matter, from what it says: how it starts, a copyright
/// notice, a short dedication, or, before the story has begun, a page of a few words, which is
/// a title page. Nothing for a page of the book itself.
fn matter_name(body: &str, before_story: bool) -> Option<String> {
    let lower = body.to_lowercase();
    if let Some((_, name)) = MATTER.iter().find(|(start, _)| lower.starts_with(start)) {
        return Some(name.to_string());
    }
    let len = body.chars().count();
    if len < 6000 && (lower.contains("isbn") || lower.contains("all rights reserved") || body.contains('\u{a9}')) {
        return Some("Copyright".to_string());
    }
    if len < 500 && (lower.starts_with("for ") || lower.starts_with("to ") || lower.starts_with("in memory")) {
        return Some("Dedication".to_string());
    }
    if before_story && len < 300 {
        return Some("Title Page".to_string());
    }
    None
}

/// A TOC with one entry per page. A page is named by its first heading, by what its file name
/// says (cover, copyright and so on), by what it starts with (contents, dedication, introduction
/// and so on), or by its first few words, or, with `number`, as the next chapter. Front and back
/// matter is never numbered, so Chapter 1 is where the book itself begins.
fn from_pages(book: &Book, number: bool) -> Vec<Entry> {
    let mut out = Vec::new();
    let mut chapter = 0;
    // A page's <title> names it only when the pages have different ones. Often every page just
    // repeats the book's title.
    let titles: Vec<String> = pages(book)
        .map(|(page, text)| find_elements(page, text, &|n| n == "title").into_iter().next().map(|f| f.text).unwrap_or_default())
        .collect();
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for t in &titles {
        *counts.entry(t.as_str()).or_default() += 1;
    }
    let mut story_started = false;
    for (i, (page, text)) in pages(book).enumerate() {
        let file = page.rsplit('/').next().unwrap_or(page).to_lowercase();
        let heading = find_elements(page, text, &|n| matches!(n, "h1" | "h2" | "h3")).into_iter().find(|f| !f.text.is_empty() && !f.linked);
        let own_title = Some(&titles[i]).filter(|t| !t.is_empty() && t.chars().count() <= 60 && counts[t.as_str()] == 1);
        let front = FRONT.iter().find(|(word, _)| file.contains(word)).map(|(_, name)| name.to_string());
        let body = find_elements(page, text, &|n| n == "body").into_iter().next().map(|f| f.text).unwrap_or_default();
        let body_linked = find_elements(page, text, &|n| n == "body").into_iter().next().is_some_and(|f| f.linked);
        let picture_only = body.is_empty() && (text.contains("<img") || text.contains("<image") || text.contains("<svg"));
        let matter = matter_name(&body, !story_started);
        if matter.is_none() && body.chars().count() >= 1000 {
            story_started = true;
        }
        let title = if let Some(h) = heading {
            shorten(&h.text, 120)
        } else if let Some(t) = own_title {
            t.clone()
        } else if picture_only && out.is_empty() {
            "Cover".to_string()
        } else if let Some(front) = front {
            front
        } else if body_linked {
            "Contents".to_string()
        } else if let Some(matter) = matter {
            matter
        } else if number {
            chapter += 1;
            format!("Chapter {chapter}")
        } else if !body.is_empty() {
            let words: Vec<&str> = body.split(' ').collect();
            let first = shorten(&words[..words.len().min(8)].join(" "), 80);
            if words.len() > 8 && !first.ends_with('…') { format!("{}…", first.trim_end_matches([',', ';', ':', '.'])) } else { first }
        } else {
            format!("Section {}", out.len() + 1)
        };
        out.push(Entry { title, target: page.clone(), level: 0, add_id: None });
    }
    out
}

/// Whether a generated TOC reaches most of the book: at least half its pages of real text. A
/// book whose headings are only on its front matter fails this, for one.
fn covers_book(book: &Book, entries: &[Entry]) -> bool {
    let files: HashSet<&str> = entries.iter().map(|e| e.target.split('#').next().unwrap_or("")).collect();
    let text_pages = pages(book)
        .filter(|(page, text)| find_elements(page, text, &|n| n == "body").into_iter().next().is_some_and(|f| f.text.len() >= 200))
        .count();
    files.len() >= 2 && files.len() * 2 >= text_pages
}

/// Adds an entry for each page before the first one a TOC reaches and after the last, named the
/// way One per page names them. Headings and chapter lines rarely reach the front matter (cover,
/// title page, dedication, contents) or the back matter, but a reader still wants to find them.
fn with_matter(book: &Book, mut entries: Vec<Entry>) -> Vec<Entry> {
    if entries.is_empty() {
        return entries;
    }
    let all: Vec<&String> = pages(book).map(|(page, _)| page).collect();
    let reached: HashSet<&str> = entries.iter().map(|e| e.target.split('#').next().unwrap_or("")).collect();
    let Some(first) = all.iter().position(|p| reached.contains(p.as_str())) else { return entries };
    let last = all.iter().rposition(|p| reached.contains(p.as_str())).unwrap_or(first);
    let named: HashMap<String, String> = from_pages(book, false).into_iter().map(|e| (e.target, e.title)).collect();
    let entry = |page: &String| Entry { title: named.get(page).cloned().unwrap_or_default(), target: page.clone(), level: 0, add_id: None };
    let mut out: Vec<Entry> = all[..first].iter().map(|p| entry(p)).collect();
    out.append(&mut entries);
    out.extend(all[last + 1..].iter().map(|p| entry(p)));
    out
}

/// A TOC generated by `mode`: headings, lines, pages, or auto, which takes headings or else
/// lines when they reach most of the book, and one entry per page otherwise. Headings and lines
/// also get entries for the pages before and after what they reach.
pub fn generate(book: &Book, mode: &str, number: bool) -> Vec<Entry> {
    match mode {
        "headings" => with_matter(book, from_headings(book)),
        "lines" => with_matter(book, from_lines(book)),
        "pages" => from_pages(book, number),
        _ => {
            let headings = from_headings(book);
            if covers_book(book, &headings) {
                return with_matter(book, headings);
            }
            let lines = from_lines(book);
            if covers_book(book, &lines) {
                return with_matter(book, lines);
            }
            from_pages(book, number)
        }
    }
}

// ---- Writing

/// The book's files as they must change for `entries` to be its TOC: its nav and NCX, and any
/// page that has to give an element an id. Gives back each changed file's new text.
pub fn apply(book: &Book, entries: &[Entry]) -> Result<Vec<(String, String)>, String> {
    if book.nav.is_none() && book.ncx.is_none() {
        return Err("This book has no NCX or nav file to hold a TOC".to_string());
    }
    // Levels are made sound first: no entry more than one level below the one before it.
    let mut entries = entries.to_vec();
    settle_levels(&mut entries);
    for e in &mut entries {
        e.title = e.title.trim().to_string();
    }
    let mut out = Vec::new();

    // Ids go in from the end of each page backwards, so earlier places stay where they were.
    let mut by_file: HashMap<&str, Vec<&AddId>> = HashMap::new();
    for add in entries.iter().filter_map(|e| e.add_id.as_ref()) {
        by_file.entry(add.file.as_str()).or_default().push(add);
    }
    for (file, mut adds) in by_file {
        let mut text = book.files.get(file).ok_or_else(|| format!("{file} is not in the book"))?.clone();
        adds.sort_by(|a, b| b.offset.cmp(&a.offset));
        for add in adds {
            if !text.get(add.offset..).is_some_and(|t| t.starts_with(&add.tag)) {
                return Err(format!("{file} has changed since the TOC was generated. Generate it again."));
            }
            text.insert_str(add.offset + add.tag.len(), &format!(" id=\"{}\"", add.id));
        }
        out.push((file.to_string(), text));
    }

    if let Some(ncx) = &book.ncx {
        let text = book.files.get(ncx).ok_or("The NCX file is missing")?;
        out.push((ncx.clone(), write_ncx(ncx, text, &entries)?));
    }
    if let Some(nav) = &book.nav {
        let text = book.files.get(nav).ok_or("The nav file is missing")?;
        out.push((nav.clone(), write_nav(nav, text, &entries)?));
    }
    Ok(out)
}

/// The navPoints for `entries`, each holding its children.
fn nav_points(path: &str, entries: &[Entry]) -> String {
    let mut out = String::new();
    // The levels of the navPoints still open.
    let mut open: Vec<u32> = Vec::new();
    let pad = |depth: usize| format!("    {}", "  ".repeat(depth));
    for (i, e) in entries.iter().enumerate() {
        while open.last().is_some_and(|&l| l >= e.level) {
            open.pop();
            out.push_str(&format!("{}</navPoint>\n", pad(open.len())));
        }
        let p = pad(open.len());
        let order = i + 1;
        out.push_str(&format!(
            "{p}<navPoint id=\"navPoint-{order}\" playOrder=\"{order}\">\n{p}  <navLabel>\n{p}    <text>{}</text>\n{p}  </navLabel>\n{p}  <content src=\"{}\"/>\n",
            escape(&e.title),
            escape(&href_to(path, &e.target))
        ));
        open.push(e.level);
    }
    while open.pop().is_some() {
        out.push_str(&format!("{}</navPoint>\n", pad(open.len())));
    }
    out
}

fn write_ncx(path: &str, text: &str, entries: &[Entry]) -> Result<String, String> {
    let start = text.find("<navMap").ok_or("The NCX has no navMap")?;
    let open_end = start + text[start..].find('>').ok_or("The NCX is broken")? + 1;
    let close = text.rfind("</navMap>").ok_or("The NCX's navMap never ends")?;
    if close < open_end {
        return Err("The NCX is broken".to_string());
    }
    let points = nav_points(path, entries);
    let mut out = format!("{}\n{}  </navMap>", &text[..open_end], points);
    out.push_str(&text[close + "</navMap>".len()..]);
    // The depth the NCX says its TOC goes to.
    let depth = entries.iter().map(|e| e.level + 1).max().unwrap_or(1);
    if let Some(at) = out.find("name=\"dtb:depth\"") {
        let tag_start = out[..at].rfind('<').unwrap_or(at);
        let tag_end = at + out[at..].find('>').unwrap_or(0);
        if let Some(c) = out[tag_start..tag_end].find("content=\"") {
            let v = tag_start + c + 9;
            if let Some(len) = out[v..].find('"') {
                out.replace_range(v..v + len, &depth.to_string());
            }
        }
    }
    Ok(out)
}

/// The nav's toc list for `entries`: an `ol` of `li`, with an `ol` inside an entry for its children.
fn nav_list(path: &str, entries: &[Entry], pad: &str) -> String {
    let mut out = format!("{pad}<ol>\n");
    let mut depth = 0u32; // how many lists are open inside the top one
    for (i, e) in entries.iter().enumerate() {
        let indent = format!("{pad}{}", "    ".repeat(depth as usize));
        out.push_str(&format!("{indent}  <li><a href=\"{}\">{}</a>", escape(&href_to(path, &e.target)), escape(&e.title)));
        let next = entries.get(i + 1).map(|n| n.level).unwrap_or(0);
        if next > e.level {
            out.push_str(&format!("\n{indent}    <ol>\n"));
            depth += 1;
            continue;
        }
        out.push_str("</li>\n");
        let mut level = e.level;
        while level > next {
            depth -= 1;
            let indent = format!("{pad}{}", "    ".repeat(depth as usize));
            out.push_str(&format!("{indent}    </ol>\n{indent}  </li>\n"));
            level -= 1;
        }
    }
    out.push_str(&format!("{pad}</ol>"));
    out
}

fn write_nav(path: &str, text: &str, entries: &[Entry]) -> Result<String, String> {
    // The toc nav: the nav element whose epub:type includes toc.
    let mut search = 0;
    let (nav_start, nav_open_end) = loop {
        let at = search + text[search..].find("<nav").ok_or("The nav file has no toc nav")?;
        let end = at + text[at..].find('>').ok_or("The nav file is broken")? + 1;
        let tag = &text[at..end];
        if attr(tag, "epub:type").is_some_and(|t| t.split_whitespace().any(|w| w == "toc")) {
            break (at, end);
        }
        search = end;
    };
    let nav_close = nav_open_end + text[nav_open_end..].find("</nav>").ok_or("The toc nav never ends")?;
    let inside = &text[nav_open_end..nav_close];
    let line_start = text[..nav_start].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let pad: String = text[line_start..nav_start].chars().take_while(|c| is_space(*c)).collect();
    let list = nav_list(path, entries, &format!("{pad}  "));
    // What sits before the list (usually a heading) is kept; the list itself is replaced.
    let kept = match inside.find("<ol") {
        Some(at) => inside[..at].trim_end_matches(is_space).to_string(),
        None => inside.trim_end_matches(is_space).to_string(),
    };
    let mut out = String::with_capacity(text.len());
    out.push_str(&text[..nav_open_end]);
    out.push_str(&kept);
    out.push('\n');
    out.push_str(&list);
    out.push('\n');
    out.push_str(&pad);
    out.push_str(&text[nav_close..]);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book(files: &[(&str, &str)], spine: &[&str], ncx: Option<&str>, nav: Option<&str>) -> Book {
        Book {
            files: files.iter().map(|(n, t)| (n.to_string(), t.to_string())).collect(),
            spine: spine.iter().map(|s| s.to_string()).collect(),
            ncx: ncx.map(str::to_string),
            nav: nav.map(str::to_string),
        }
    }

    const NCX: &str = r#"<?xml version="1.0"?>
<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1"><head><meta name="dtb:depth" content="1"/></head><docTitle><text>B</text></docTitle>
<navMap><navPoint id="a" playOrder="1"><navLabel><text>One &amp; Only</text></navLabel><content src="Text/ch%201.xhtml"/>
<navPoint id="b" playOrder="2"><navLabel><text>Inner</text></navLabel><content src="Text/ch2.xhtml#x"/></navPoint></navPoint></navMap></ncx>"#;

    #[test]
    fn hrefs_go_both_ways() {
        assert_eq!(resolve("OEBPS", "Text/ch%201.xhtml#a"), "OEBPS/Text/ch 1.xhtml#a");
        assert_eq!(href_to("OEBPS/toc.ncx", "OEBPS/Text/ch 1.xhtml#a"), "Text/ch%201.xhtml#a");
        assert_eq!(href_to("OEBPS/Text/nav.xhtml", "OEBPS/ch2.xhtml"), "../ch2.xhtml");
        assert_eq!(href_to("toc.ncx", "a.xhtml"), "a.xhtml");
    }

    #[test]
    fn an_ncx_is_read_with_its_nesting() {
        let b = book(&[("OEBPS/toc.ncx", NCX)], &[], Some("OEBPS/toc.ncx"), None);
        let r = read(&b);
        assert_eq!(r.source, "ncx");
        assert_eq!(r.entries.len(), 2);
        assert_eq!(r.entries[0].title, "One & Only");
        assert_eq!(r.entries[0].target, "OEBPS/Text/ch 1.xhtml");
        assert_eq!((r.entries[1].level, r.entries[1].target.as_str()), (1, "OEBPS/Text/ch2.xhtml#x"));
    }

    #[test]
    fn a_nav_is_read_and_preferred() {
        let nav = r#"<html xmlns:epub="http://www.idpf.org/2007/ops"><body><nav epub:type="landmarks"><ol><li><a href="x.xhtml">No</a></li></ol></nav>
<nav epub:type="toc"><h1>Contents</h1><ol><li><a href="a.xhtml">A</a><ol><li><a href="b.xhtml#y">B</a></li></ol></li><li><span>C</span></li></ol></nav></body></html>"#;
        let b = book(&[("nav.xhtml", nav), ("toc.ncx", NCX)], &[], Some("toc.ncx"), Some("nav.xhtml"));
        let r = read(&b);
        assert_eq!(r.source, "nav");
        let got: Vec<_> = r.entries.iter().map(|e| (e.title.as_str(), e.target.as_str(), e.level)).collect();
        assert_eq!(got, [("A", "a.xhtml", 0), ("B", "b.xhtml#y", 1), ("C", "", 0)]);
    }

    #[test]
    fn headings_become_entries_and_get_ids_only_on_apply() {
        let ch1 = "<html><body><h1 id=\"top\">Part One</h1><h2>The <i>Start</i></h2><p>x</p></body></html>";
        let ch2 = "<html><body><h2 class=\"c\">Next</h2></body></html>";
        let b = book(&[("t/ch1.xhtml", ch1), ("t/ch2.xhtml", ch2), ("toc.ncx", NCX)], &["t/ch1.xhtml", "t/ch2.xhtml"], Some("toc.ncx"), None);
        let entries = generate(&b, "headings", false);
        let got: Vec<_> = entries.iter().map(|e| (e.title.as_str(), e.target.as_str(), e.level)).collect();
        assert_eq!(got, [("Part One", "t/ch1.xhtml#top", 0), ("The Start", "t/ch1.xhtml#toc-1", 1), ("Next", "t/ch2.xhtml#toc-2", 1)]);
        let changed: HashMap<String, String> = apply(&b, &entries).unwrap().into_iter().collect();
        assert!(changed["t/ch1.xhtml"].contains("<h2 id=\"toc-1\">The <i>Start</i></h2>"));
        assert!(changed["t/ch2.xhtml"].contains("<h2 id=\"toc-2\" class=\"c\">Next</h2>"));
        let ncx = &changed["toc.ncx"];
        assert!(ncx.contains("<content src=\"t/ch1.xhtml#toc-1\"/>"));
        assert!(ncx.contains("<meta name=\"dtb:depth\" content=\"2\"/>"));
        // The written NCX reads back as the same TOC.
        let back = read(&book(&[("toc.ncx", ncx)], &[], Some("toc.ncx"), None)).entries;
        let back: Vec<_> = back.iter().map(|e| (e.title.as_str(), e.target.as_str(), e.level)).collect();
        assert_eq!(back, [("Part One", "t/ch1.xhtml#top", 0), ("The Start", "t/ch1.xhtml#toc-1", 1), ("Next", "t/ch2.xhtml#toc-2", 1)]);
    }

    #[test]
    fn a_page_changed_after_generating_is_not_written_into() {
        let ch = "<html><body><h1>A</h1></body></html>";
        let mut b = book(&[("c.xhtml", ch), ("toc.ncx", NCX)], &["c.xhtml"], Some("toc.ncx"), None);
        let entries = generate(&b, "headings", false);
        b.files.insert("c.xhtml".into(), format!("<!-- new -->{ch}"));
        assert!(apply(&b, &entries).is_err());
    }

    #[test]
    fn chapter_lines_are_found_under_parts() {
        let ch = "<html><body><p class=\"c\">PART ONE</p><p>CHAPTER I</p><p>It was a long sentence about chapter things.</p><div>Chapter 2: The End</div></body></html>";
        let b = book(&[("c.xhtml", ch), ("toc.ncx", NCX)], &["c.xhtml"], Some("toc.ncx"), None);
        let got: Vec<_> = generate(&b, "lines", false).into_iter().map(|e| (e.title, e.level)).collect();
        assert_eq!(got, [("PART ONE".to_string(), 0), ("CHAPTER I".to_string(), 1), ("Chapter 2: The End".to_string(), 1)]);
    }

    #[test]
    fn pages_are_named_by_heading_front_matter_or_first_words() {
        let files = [
            ("cover.xhtml", "<html><body><img src=\"c.jpg\"/></body></html>"),
            ("split_001.xhtml", "<html><body><p>Muad&#8217;Dib&#8217;s teachings have become the playground of scholastics, of the superstitious and corrupt. He taught a balanced way of life, a philosophy with which a human can meet the problems arising from an ever-changing universe. He said humankind is still evolving, with the process never to end. He said this evolution moves on changing principles which are known only to eternity.</p></body></html>"),
            ("split_002.xhtml", "<html><body><h2>Two</h2></body></html>"),
            ("toc.ncx", NCX),
        ];
        let b = book(&files, &["cover.xhtml", "split_001.xhtml", "split_002.xhtml"], Some("toc.ncx"), None);
        let titles: Vec<_> = generate(&b, "pages", false).into_iter().map(|e| e.title).collect();
        assert_eq!(titles, ["Cover", "Muad\u{2019}Dib\u{2019}s teachings have become the playground of scholastics\u{2026}", "Two"]);
        let numbered: Vec<_> = generate(&b, "pages", true).into_iter().map(|e| e.title).collect();
        assert_eq!(numbered, ["Cover", "Chapter 1", "Two"]);
    }

    #[test]
    fn the_nav_list_is_replaced_and_its_heading_kept() {
        let nav = "<html xmlns:epub=\"http://www.idpf.org/2007/ops\"><body>\n  <nav epub:type=\"toc\" id=\"toc\">\n    <h1>Contents</h1>\n    <ol><li><a href=\"old.xhtml\">Old</a></li></ol>\n  </nav>\n</body></html>";
        let b = book(&[("OEBPS/nav.xhtml", nav)], &[], None, Some("OEBPS/nav.xhtml"));
        let entries = vec![
            Entry { title: "A & B".into(), target: "OEBPS/Text/a.xhtml".into(), level: 0, add_id: None },
            Entry { title: "Inner".into(), target: "OEBPS/Text/a.xhtml#i".into(), level: 1, add_id: None },
            Entry { title: "C".into(), target: "OEBPS/c.xhtml".into(), level: 0, add_id: None },
        ];
        let out = apply(&b, &entries).unwrap().remove(0).1;
        assert!(out.contains("<h1>Contents</h1>"));
        assert!(!out.contains("old.xhtml"));
        let back: Vec<_> = read_nav("OEBPS/nav.xhtml", &out).into_iter().map(|e| (e.title, e.target, e.level)).collect();
        assert_eq!(
            back,
            [
                ("A & B".to_string(), "OEBPS/Text/a.xhtml".to_string(), 0),
                ("Inner".to_string(), "OEBPS/Text/a.xhtml#i".to_string(), 1),
                ("C".to_string(), "OEBPS/c.xhtml".to_string(), 0),
            ]
        );
    }
}

#[cfg(test)]
mod matter_tests {
    use super::*;

    #[test]
    fn front_matter_is_named_and_never_numbered() {
        let page = |body: &str| format!("<html><body><p>{body}</p></body></html>");
        let story = "Muad'Dib's teachings have become the playground of scholastics. ".repeat(30);
        let files = [
            ("a.xhtml".to_string(), page("CHILDREN OF DUNE FRANK HERBERT")),
            ("b.xhtml".to_string(), page("Table of Contents Title Page Copyright Page")),
            ("c.xhtml".to_string(), page("Books by Frank Herbert THE BOOK OF FRANK HERBERT")),
            ("d.xhtml".to_string(), page("THE BERKLEY PUBLISHING GROUP Copyright © 1976 ISBN 0-441-10402-6")),
            ("e.xhtml".to_string(), page("FOR BEV: Out of the wonderful commitment of our love")),
            ("f.xhtml".to_string(), page(&format!("INTRODUCTION by Brian Herbert {story}"))),
            ("g.xhtml".to_string(), page(&story)),
            ("h.xhtml".to_string(), page(&format!("CHALLENGE: Have you seen The Preacher? {story}"))),
        ];
        let b = Book {
            spine: files.iter().map(|(n, _)| n.clone()).collect(),
            files: files.into_iter().collect(),
            ncx: None,
            nav: None,
        };
        let titles: Vec<_> = generate(&b, "pages", true).into_iter().map(|e| e.title).collect();
        assert_eq!(titles, ["Title Page", "Contents", "Also By", "Copyright", "Dedication", "Introduction", "Chapter 1", "Chapter 2"]);
    }

    #[test]
    fn chapter_lines_keep_the_pages_before_and_after_them() {
        let page = |body: &str| format!("<html><body>{body}</body></html>");
        let files = [
            ("cover.xhtml".to_string(), page("<img src=\"c.jpg\"/>")),
            ("title.xhtml".to_string(), page("<p>EAST OF EDEN JOHN STEINBECK</p>")),
            ("one.xhtml".to_string(), page("<p>Chapter 1</p><p>The Salinas Valley is in Northern California.</p>")),
            ("two.xhtml".to_string(), page("<p>Chapter 2</p><p>I have spoken of the rich years.</p>")),
            ("about.xhtml".to_string(), page("<p>About the Author</p><p>Steinbeck was born in Salinas.</p>")),
        ];
        let b = Book { spine: files.iter().map(|(n, _)| n.clone()).collect(), files: files.into_iter().collect(), ncx: None, nav: None };
        let got: Vec<_> = generate(&b, "lines", false).into_iter().map(|e| (e.title, e.target)).collect();
        let want = [("Cover", "cover.xhtml"), ("Title Page", "title.xhtml"), ("Chapter 1", "one.xhtml#toc-1"), ("Chapter 2", "two.xhtml#toc-2"), ("About the Author", "about.xhtml")];
        assert_eq!(got, want.map(|(t, p)| (t.to_string(), p.to_string())));
    }
}
