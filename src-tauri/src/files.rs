//! The book editor's file management: adding, renaming and deleting files in a book.
//!
//! A book's files point at each other everywhere: the OPF lists every file, pages link to each
//! other and to pictures and stylesheets, stylesheets point at fonts and pictures, and the TOC
//! points at pages. Renaming a file rewrites every one of those links; deleting one takes it out
//! of the OPF (its manifest, reading order, guide and cover) and out of the TOC, and says which
//! other files still link to it, since those links would break.
//!
//! Nothing here touches the book itself. Each operation works out what changes, and the editor
//! keeps those changes until the book is saved.

use std::collections::{HashMap, HashSet};

use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};

use crate::epub_meta::attr;

/// The book as the editor has it now.
pub struct Book {
    pub opf_path: String,
    /// Every file in the book.
    pub paths: HashSet<String>,
    /// Every text file that can hold links (pages, stylesheets, the OPF, NCX and SVG), by path.
    pub texts: HashMap<String, String>,
}

/// What an operation changes.
#[derive(Debug, Default)]
pub struct Plan {
    /// Text files with their new text, new files among them.
    pub texts: Vec<(String, String)>,
    /// Binary files with their bytes, all of them new.
    pub binary: Vec<(String, Vec<u8>)>,
    /// Files that are not in the book yet.
    pub added: Vec<String>,
    /// Files taken out of the book.
    pub removed: Vec<String>,
    /// The file the operation is about, at its new place for a rename or an added file.
    pub path: String,
}

// ---- Paths and links

fn dir_of(path: &str) -> &str {
    path.rsplit_once('/').map(|(d, _)| d).unwrap_or("")
}

fn join(dir: &str, name: &str) -> String {
    if dir.is_empty() { name.to_string() } else { format!("{dir}/{name}") }
}

const HREF: &AsciiSet = &NON_ALPHANUMERIC.remove(b'-').remove(b'_').remove(b'.').remove(b'~');

/// The book path a link in a file at `from` points to, or nothing for a link out of the book
/// (with a scheme, like `http:` or `data:`) or to a place in the same file.
fn target_of(from: &str, href: &str) -> Option<String> {
    let path = href.split(['#', '?']).next().unwrap_or("").trim();
    if path.is_empty() || path.split('/').next().is_some_and(|first| first.contains(':')) {
        return None;
    }
    let path = path.replace("&amp;", "&");
    let path = percent_encoding::percent_decode_str(&path).decode_utf8_lossy();
    let mut parts: Vec<&str> = if dir_of(from).is_empty() { vec![] } else { dir_of(from).split('/').collect() };
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    Some(parts.join("/"))
}

/// The link from a file at `from` to the book path `target`.
fn href_to(from: &str, target: &str) -> String {
    let base: Vec<&str> = if dir_of(from).is_empty() { vec![] } else { dir_of(from).split('/').collect() };
    let parts: Vec<&str> = target.split('/').collect();
    let (dirs, name) = parts.split_at(parts.len() - 1);
    let common = base.iter().zip(dirs).take_while(|(a, b)| a == b).count();
    let mut out: Vec<String> = vec!["..".to_string(); base.len() - common];
    out.extend(dirs[common..].iter().chain(name).map(|p| utf8_percent_encode(p, HREF).to_string()));
    out.join("/")
}

/// Where each link sits in a text file: the byte range of its value. Links are the values of
/// href, src, xlink:href and poster attributes, CSS `url(...)`, and CSS `@import "..."`.
fn links(text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    for name in ["href", "src", "xlink:href", "poster"] {
        for (at, _) in text.match_indices(name) {
            // The name has to start after whitespace and end in =" or ='.
            if at == 0 || !bytes[at - 1].is_ascii_whitespace() {
                continue;
            }
            let rest = &text[at + name.len()..];
            let Some(eq) = rest.find(|c: char| !c.is_ascii_whitespace()) else { continue };
            if !rest[eq..].starts_with('=') {
                continue;
            }
            let after = &rest[eq + 1..];
            let Some(q) = after.find(|c: char| !c.is_ascii_whitespace()) else { continue };
            let quote = after.as_bytes()[q];
            if quote != b'"' && quote != b'\'' {
                continue;
            }
            let start = at + name.len() + eq + 1 + q + 1;
            if let Some(len) = text[start..].find(quote as char) {
                out.push((start, start + len));
            }
        }
    }
    for (at, _) in text.match_indices("url(") {
        let mut start = at + 4;
        let rest = &text[start..];
        let lead = rest.len() - rest.trim_start().len();
        start += lead;
        let quote = text.as_bytes().get(start).copied().filter(|b| *b == b'"' || *b == b'\'');
        if quote.is_some() {
            start += 1;
        }
        let end = match quote {
            Some(q) => text[start..].find(q as char).map(|l| start + l),
            None => text[start..].find(')').map(|l| start + text[start..start + l].trim_end().len()),
        };
        if let Some(end) = end {
            out.push((start, end));
        }
    }
    for (at, _) in text.match_indices("@import") {
        let rest = &text[at + 7..];
        let Some(q) = rest.find(|c: char| !c.is_ascii_whitespace()) else { continue };
        let quote = rest.as_bytes()[q];
        if quote == b'"' || quote == b'\'' {
            let start = at + 7 + q + 1;
            if let Some(len) = text[start..].find(quote as char) {
                out.push((start, start + len));
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// The links in a file that point at `target`.
fn links_to(from: &str, text: &str, target: &str) -> Vec<(usize, usize)> {
    links(text).into_iter().filter(|&(s, e)| target_of(from, &text[s..e]).as_deref() == Some(target)).collect()
}

/// Every file that links to `target`, the OPF left out.
pub fn linked_from(book: &Book, target: &str) -> Vec<String> {
    let mut out: Vec<String> = book
        .texts
        .iter()
        .filter(|(path, text)| *path != &book.opf_path && *path != target && !links_to(path, text, target).is_empty())
        .map(|(path, _)| path.clone())
        .collect();
    out.sort();
    out
}

/// A file's text with every link to `old` pointing at `new` instead, keeping any `#place`.
fn relink(from: &str, text: &str, old: &str, new: &str) -> Option<String> {
    let found = links_to(from, text, old);
    if found.is_empty() {
        return None;
    }
    let mut out = text.to_string();
    for (s, e) in found.into_iter().rev() {
        let value = &text[s..e];
        let tail = value.find(['#', '?']).map(|i| &value[i..]).unwrap_or("");
        out.replace_range(s..e, &format!("{}{}", href_to(from, new), tail));
    }
    Some(out)
}

// ---- The OPF

struct Tag {
    start: usize,
    end: usize,
    attrs: String,
}

fn tags(xml: &str, name: &str) -> Vec<Tag> {
    let mut out = Vec::new();
    for (at, _) in xml.match_indices('<') {
        let rest = &xml[at + 1..];
        let Some(close) = rest.find('>') else { break };
        let tag = &rest[..close];
        let (tag_name, attrs) = tag.split_once(|c: char| c.is_whitespace()).unwrap_or((tag.trim_end_matches('/'), ""));
        if tag_name.rsplit(':').next() == Some(name) {
            out.push(Tag { start: at, end: at + 1 + close + 1, attrs: attrs.to_string() });
        }
    }
    out
}

/// The range to take out for a tag alone on its line, with its line, or just the tag.
fn tag_line(text: &str, start: usize, end: usize) -> (usize, usize) {
    let line_start = text[..start].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let line_end = text[end..].find('\n').map(|i| end + i + 1).unwrap_or(text.len());
    if text[line_start..start].trim().is_empty() && text[end..line_end].trim().is_empty() {
        (line_start, line_end)
    } else {
        (start, end)
    }
}

fn line_pad(text: &str, at: usize) -> String {
    let start = text[..at].rfind('\n').map(|i| i + 1).unwrap_or(0);
    text[start..at].chars().take_while(|c| c.is_whitespace()).collect()
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn media_type(name: &str) -> &'static str {
    match name.to_ascii_lowercase().rsplit('.').next().unwrap_or("") {
        "xhtml" | "html" | "htm" => "application/xhtml+xml",
        "css" => "text/css",
        "svg" => "image/svg+xml",
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "js" => "application/javascript",
        "ncx" => "application/x-dtbncx+xml",
        "xml" => "application/xml",
        "txt" => "text/plain",
        _ => "application/octet-stream",
    }
}

fn is_page(name: &str) -> bool {
    matches!(name.to_ascii_lowercase().rsplit('.').next().unwrap_or(""), "xhtml" | "html" | "htm")
}

/// A manifest id for a new file, from its name, that no item has yet.
fn free_id(opf: &str, name: &str) -> String {
    let stem = name.rsplit('/').next().unwrap_or(name);
    let mut base: String = stem.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' { c } else { '_' }).collect();
    if !base.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') {
        base = format!("f{base}");
    }
    let used: HashSet<String> = tags(opf, "item").iter().filter_map(|t| attr(&t.attrs, "id")).collect();
    let mut n = 1;
    loop {
        let id = if n == 1 { base.clone() } else { format!("{base}-{n}") };
        if !used.contains(&id) {
            return id;
        }
        n += 1;
    }
}

/// A path in `dir` for `name` that no file in the book has.
fn free_path(book: &Book, dir: &str, name: &str) -> String {
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) => (s, format!(".{e}")),
        None => (name, String::new()),
    };
    let mut n = 1;
    loop {
        let candidate = if n == 1 { name.to_string() } else { format!("{stem}-{n}{ext}") };
        let path = join(dir, &candidate);
        if !book.paths.iter().any(|p| p.eq_ignore_ascii_case(&path)) {
            return path;
        }
        n += 1;
    }
}

/// The folder new files of a kind go in: the one most files of that kind already use, or the
/// OPF's folder.
fn folder_for(book: &Book, is_kind: &dyn Fn(&str) -> bool) -> String {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for p in book.paths.iter().filter(|p| is_kind(p)) {
        *counts.entry(dir_of(p)).or_default() += 1;
    }
    counts.into_iter().max_by_key(|(d, n)| (*n, std::cmp::Reverse(d.len()))).map(|(d, _)| d.to_string()).unwrap_or_else(|| dir_of(&book.opf_path).to_string())
}

/// Files that hold the book together and can't be renamed or deleted from the editor.
fn protected(book: &Book, path: &str) -> bool {
    path == "mimetype" || path.starts_with("META-INF/") || path == book.opf_path
}

// ---- Operations

/// Renames a file in its folder, and points every link to it at its new name.
pub fn rename(book: &Book, path: &str, new_name: &str) -> Result<Plan, String> {
    if protected(book, path) {
        return Err(format!("{path} holds the book together and can't be renamed"));
    }
    let new_name = new_name.trim();
    if new_name.is_empty() || new_name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|', '#', '%']) || new_name.starts_with('.') {
        return Err("A file name can't be empty, start with a dot, or hold any of / \\ : * ? \" < > | # %".to_string());
    }
    let old_ext = path.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
    let new_ext = new_name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
    if old_ext != new_ext {
        return Err("Keep the file's extension, so readers still know what kind of file it is".to_string());
    }
    let new_path = join(dir_of(path), new_name);
    if new_path == path {
        return Ok(Plan { path: new_path, ..Plan::default() });
    }
    if book.paths.iter().any(|p| p.eq_ignore_ascii_case(&new_path) && p != path) {
        return Err(format!("There is already a file called {new_name} there"));
    }
    let mut plan = Plan { path: new_path.clone(), added: vec![new_path.clone()], removed: vec![path.to_string()], ..Plan::default() };
    for (file, text) in &book.texts {
        if file == path {
            continue;
        }
        if let Some(text) = relink(file, text, path, &new_path) {
            plan.texts.push((file.clone(), text));
        }
    }
    // The renamed file keeps its text, with its own links fixed for where it now is. It stays
    // in the same folder, so only links to itself can need changing.
    if let Some(text) = book.texts.get(path) {
        let text = relink(path, text, path, &new_path).unwrap_or_else(|| text.clone());
        plan.texts.push((new_path.clone(), text));
    }
    plan.texts.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(plan)
}

/// Deletes a file: out of the OPF (its manifest item, reading order, guide and cover entries) and
/// out of the TOC. Links to it in other files are left, and `linked_from` says which those are.
pub fn delete(book: &Book, path: &str, toc: Option<&crate::toc::Book>) -> Result<Plan, String> {
    if protected(book, path) {
        return Err(format!("{path} holds the book together and can't be deleted"));
    }
    let mut plan = Plan { path: path.to_string(), removed: vec![path.to_string()], ..Plan::default() };
    let opf = &book.opf_path;
    let text = book.texts.get(opf).ok_or("The OPF could not be read")?;
    let mut cuts: Vec<(usize, usize)> = Vec::new();
    let mut ids: Vec<String> = Vec::new();
    for t in tags(text, "item") {
        if attr(&t.attrs, "href").and_then(|h| target_of(opf, &h)).as_deref() == Some(path) {
            if let Some(id) = attr(&t.attrs, "id") {
                ids.push(id);
            }
            cuts.push(tag_line(text, t.start, t.end));
        }
    }
    for t in tags(text, "itemref") {
        if attr(&t.attrs, "idref").is_some_and(|id| ids.contains(&id)) {
            cuts.push(tag_line(text, t.start, t.end));
        }
    }
    for t in tags(text, "reference") {
        if attr(&t.attrs, "href").and_then(|h| target_of(opf, &h)).as_deref() == Some(path) {
            cuts.push(tag_line(text, t.start, t.end));
        }
    }
    for t in tags(text, "meta") {
        if attr(&t.attrs, "name").as_deref() == Some("cover") && attr(&t.attrs, "content").is_some_and(|c| ids.contains(&c)) {
            cuts.push(tag_line(text, t.start, t.end));
        }
    }
    cuts.sort();
    cuts.dedup();
    let mut new_opf = text.clone();
    for (s, e) in cuts.into_iter().rev() {
        new_opf.replace_range(s..e, "");
    }
    if new_opf != *text {
        plan.texts.push((opf.clone(), new_opf));
    }

    // TOC entries for the deleted file go, and the TOC is written again without them.
    if let Some(toc) = toc {
        if toc.ncx.as_deref() != Some(path) && toc.nav.as_deref() != Some(path) {
            let read = crate::toc::read(toc).entries;
            let kept: Vec<_> = read.iter().filter(|e| e.target.split('#').next() != Some(path)).cloned().collect();
            if kept.len() != read.len() {
                for (file, text) in crate::toc::apply(toc, &kept)? {
                    plan.texts.push((file, text));
                }
            }
        }
    }
    Ok(plan)
}

/// What kind of new file to add.
pub enum New {
    /// A blank page, placed after `after` in the reading order, or at the end.
    Page { after: Option<String> },
    /// An empty stylesheet.
    Stylesheet,
    /// A file from disk, by its name and contents.
    File { name: String, bytes: Vec<u8> },
}

const BLANK_PAGE: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">
<head>
  <title></title>
</head>
<body>
  <p></p>
</body>
</html>
"#;

/// Adds a file to the book, listed in the OPF, and for a page, in the reading order.
pub fn add(book: &Book, new: New) -> Result<Plan, String> {
    let opf = &book.opf_path;
    let text = book.texts.get(opf).ok_or("The OPF could not be read")?;
    let (name, content): (String, Result<String, Vec<u8>>) = match new {
        New::Page { .. } => ("untitled.xhtml".to_string(), Ok(BLANK_PAGE.to_string())),
        New::Stylesheet => ("style.css".to_string(), Ok(String::new())),
        New::File { ref name, ref bytes } => {
            let text_kind = matches!(name.to_ascii_lowercase().rsplit('.').next().unwrap_or(""), "xhtml" | "html" | "htm" | "css" | "svg" | "txt" | "xml");
            match (text_kind, String::from_utf8(bytes.clone())) {
                (true, Ok(t)) => (name.clone(), Ok(t.strip_prefix('\u{feff}').map(str::to_string).unwrap_or(t))),
                _ => (name.clone(), Err(bytes.clone())),
            }
        }
    };
    let clean: String = name.chars().map(|c| if c.is_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' }).collect();
    let ext = clean.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    let same_kind = |p: &str| p.to_ascii_lowercase().rsplit_once('.').map(|(_, e)| e.to_string()).is_some_and(|e| {
        let group = |x: &str| match x {
            "xhtml" | "html" | "htm" => 0,
            "css" => 1,
            "jpg" | "jpeg" | "png" | "gif" | "webp" | "svg" | "bmp" => 2,
            "ttf" | "otf" | "woff" | "woff2" => 3,
            _ => 4,
        };
        group(&e) == group(&ext)
    });
    let path = free_path(book, &folder_for(book, &same_kind), &clean);
    let id = free_id(text, &path);
    let mut new_opf = text.clone();

    // The reading order first: it comes after the manifest in the OPF, so its places found in
    // the old text still hold.
    if is_page(&path) {
        let after_id = match &new {
            New::Page { after: Some(after) } => tags(text, "item")
                .iter()
                .find(|t| attr(&t.attrs, "href").and_then(|h| target_of(opf, &h)).as_deref() == Some(after.as_str()))
                .and_then(|t| attr(&t.attrs, "id")),
            _ => None,
        };
        let refs = tags(text, "itemref");
        let after = after_id.and_then(|id| refs.iter().find(|t| attr(&t.attrs, "idref").as_deref() == Some(id.as_str()))).or(refs.last());
        let line = format!("<itemref idref=\"{id}\"/>");
        match after {
            Some(t) => new_opf.insert_str(t.end, &format!("\n{}{line}", line_pad(text, t.start))),
            None => {
                let end = text.find("</spine>").or_else(|| text.find("</opf:spine>")).ok_or("The OPF has no spine")?;
                new_opf.insert_str(end, &format!("{line}\n"));
            }
        }
    }
    // The manifest comes before the spine, so it is changed after it, to keep the spine's places right.
    let item = format!("<item id=\"{id}\" href=\"{}\" media-type=\"{}\"/>", escape(&href_to(opf, &path)), media_type(&path));
    match tags(&new_opf, "item").last() {
        Some(t) => {
            let pad = line_pad(&new_opf, t.start);
            new_opf.insert_str(t.end, &format!("\n{pad}{item}"));
        }
        None => {
            let end = new_opf.find("</manifest>").or_else(|| new_opf.find("</opf:manifest>")).ok_or("The OPF has no manifest")?;
            new_opf.insert_str(end, &format!("{item}\n"));
        }
    }

    let mut plan = Plan { path: path.clone(), added: vec![path.clone()], ..Plan::default() };
    match content {
        Ok(t) => plan.texts.push((path, t)),
        Err(bytes) => plan.binary.push((path, bytes)),
    }
    plan.texts.push((opf.clone(), new_opf));
    Ok(plan)
}

#[cfg(test)]
mod tests {
    use super::*;

    const OPF: &str = r#"<package version="2.0">
  <metadata>
    <meta name="cover" content="img"/>
  </metadata>
  <manifest>
    <item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>
    <item id="css" href="Styles/main.css" media-type="text/css"/>
    <item id="img" href="Images/c.jpg" media-type="image/jpeg"/>
    <item id="ch1" href="Text/ch%201.xhtml" media-type="application/xhtml+xml"/>
    <item id="ch2" href="Text/ch2.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine toc="ncx">
    <itemref idref="ch1"/>
    <itemref idref="ch2"/>
  </spine>
  <guide>
    <reference type="text" title="Start" href="Text/ch%201.xhtml"/>
  </guide>
</package>"#;

    const NCX: &str = r#"<ncx><navMap>
<navPoint id="a" playOrder="1"><navLabel><text>One</text></navLabel><content src="Text/ch%201.xhtml"/></navPoint>
<navPoint id="b" playOrder="2"><navLabel><text>Two</text></navLabel><content src="Text/ch2.xhtml#x"/></navPoint>
</navMap></ncx>"#;

    fn book() -> Book {
        let texts: HashMap<String, String> = [
            ("OEBPS/content.opf", OPF),
            ("OEBPS/toc.ncx", NCX),
            ("OEBPS/Styles/main.css", "body { background: url('../Images/c.jpg'); }\n@import \"../Styles/main.css\";"),
            ("OEBPS/Text/ch 1.xhtml", "<html><head><link href=\"../Styles/main.css\" rel=\"stylesheet\"/></head><body><a href=\"ch2.xhtml#x\">next</a> <img src='../Images/c.jpg'/> <a href=\"http://x.org/ch2.xhtml\">out</a></body></html>"),
            ("OEBPS/Text/ch2.xhtml", "<html><body><p id=\"x\">Two</p><a href=\"#x\">here</a> <a href=\"ch%201.xhtml\">back</a></body></html>"),
        ]
        .into_iter()
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect();
        let mut paths: HashSet<String> = texts.keys().cloned().collect();
        paths.insert("OEBPS/Images/c.jpg".into());
        paths.insert("mimetype".into());
        Book { opf_path: "OEBPS/content.opf".into(), paths, texts }
    }

    #[test]
    fn links_are_found_in_pages_and_stylesheets() {
        let b = book();
        let mut from = linked_from(&b, "OEBPS/Images/c.jpg");
        from.sort();
        assert_eq!(from, ["OEBPS/Styles/main.css", "OEBPS/Text/ch 1.xhtml"]);
        assert_eq!(linked_from(&b, "OEBPS/Text/ch2.xhtml"), ["OEBPS/Text/ch 1.xhtml", "OEBPS/toc.ncx"]);
    }

    #[test]
    fn a_rename_relinks_everything_and_nothing_else() {
        let b = book();
        let p = rename(&b, "OEBPS/Text/ch2.xhtml", "chapter two.xhtml").unwrap();
        assert_eq!(p.path, "OEBPS/Text/chapter two.xhtml");
        let t: HashMap<_, _> = p.texts.into_iter().collect();
        assert!(t["OEBPS/content.opf"].contains("href=\"Text/chapter%20two.xhtml\""));
        assert!(t["OEBPS/toc.ncx"].contains("src=\"Text/chapter%20two.xhtml#x\""));
        assert!(t["OEBPS/Text/ch 1.xhtml"].contains("href=\"chapter%20two.xhtml#x\""));
        // A link out of the book with the same name is left alone.
        assert!(t["OEBPS/Text/ch 1.xhtml"].contains("http://x.org/ch2.xhtml"));
        // The renamed file keeps its text, and its link to a place in itself.
        assert!(t["OEBPS/Text/chapter two.xhtml"].contains("href=\"#x\""));
        assert!(!t.contains_key("OEBPS/Styles/main.css"));
        assert_eq!(p.removed, ["OEBPS/Text/ch2.xhtml"]);
    }

    #[test]
    fn renaming_a_picture_reaches_stylesheets() {
        let b = book();
        let p = rename(&b, "OEBPS/Images/c.jpg", "cover.jpg").unwrap();
        let t: HashMap<_, _> = p.texts.into_iter().collect();
        assert!(t["OEBPS/Styles/main.css"].contains("url('../Images/cover.jpg')"));
        assert!(t["OEBPS/Text/ch 1.xhtml"].contains("src='../Images/cover.jpg'"));
        assert!(t["OEBPS/content.opf"].contains("href=\"Images/cover.jpg\""));
    }

    #[test]
    fn bad_renames_are_refused() {
        let b = book();
        assert!(rename(&b, "OEBPS/Text/ch2.xhtml", "ch 1.xhtml").is_err());
        assert!(rename(&b, "OEBPS/Text/ch2.xhtml", "a/b.xhtml").is_err());
        assert!(rename(&b, "OEBPS/Text/ch2.xhtml", "ch2.html").is_err());
        assert!(rename(&b, "OEBPS/content.opf", "x.opf").is_err());
    }

    #[test]
    fn a_delete_clears_the_opf_and_the_toc() {
        let b = book();
        let toc = crate::toc::Book {
            files: b.texts.clone(),
            spine: vec!["OEBPS/Text/ch 1.xhtml".into(), "OEBPS/Text/ch2.xhtml".into()],
            ncx: Some("OEBPS/toc.ncx".into()),
            nav: None,
        };
        let p = delete(&b, "OEBPS/Text/ch 1.xhtml", Some(&toc)).unwrap();
        let t: HashMap<_, _> = p.texts.into_iter().collect();
        let opf = &t["OEBPS/content.opf"];
        assert!(!opf.contains("ch%201") && !opf.contains("idref=\"ch1\""));
        assert!(opf.contains("  <spine toc=\"ncx\">\n    <itemref idref=\"ch2\"/>\n  </spine>"), "{opf}");
        let ncx = &t["OEBPS/toc.ncx"];
        assert!(!ncx.contains("ch%201") && ncx.contains("<text>Two</text>"));
        // Deleting the cover picture takes out its meta too.
        let p = delete(&b, "OEBPS/Images/c.jpg", None).unwrap();
        assert!(!p.texts[0].1.contains("name=\"cover\""));
    }

    #[test]
    fn added_files_are_listed_and_placed() {
        let b = book();
        let p = add(&b, New::Page { after: Some("OEBPS/Text/ch 1.xhtml".into()) }).unwrap();
        assert_eq!(p.path, "OEBPS/Text/untitled.xhtml");
        let t: HashMap<_, _> = p.texts.into_iter().collect();
        let opf = &t["OEBPS/content.opf"];
        assert!(opf.contains("    <itemref idref=\"ch1\"/>\n    <itemref idref=\"untitled.xhtml\"/>\n    <itemref idref=\"ch2\"/>"), "{opf}");
        assert!(opf.contains("    <item id=\"untitled.xhtml\" href=\"Text/untitled.xhtml\" media-type=\"application/xhtml+xml\"/>\n  </manifest>"), "{opf}");
        let p = add(&b, New::File { name: "My Font.ttf".into(), bytes: vec![0, 1] }).unwrap();
        assert_eq!(p.path, "OEBPS/My_Font.ttf");
        assert_eq!(p.binary.len(), 1);
        let p = add(&b, New::File { name: "c.jpg".into(), bytes: vec![0xff] }).unwrap();
        assert_eq!(p.path, "OEBPS/Images/c-2.jpg");
        let p = add(&b, New::Page { after: None }).unwrap();
        let opf = &p.texts.iter().find(|(n, _)| n.ends_with(".opf")).unwrap().1;
        assert!(opf.contains("    <itemref idref=\"ch2\"/>\n    <itemref idref=\"untitled.xhtml\"/>\n  </spine>"), "{opf}");
    }
}
