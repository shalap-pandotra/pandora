//! The book editor's cover tool: gives a book a proper cover image and cover page.
//!
//! The cover image is listed in the OPF the way both EPUB 2 readers (`<meta name="cover">`) and
//! EPUB 3 readers (`properties="cover-image"`) look for it. The cover page is a simple page that
//! shows that image filling the screen, first in the reading order and never skipped. An old
//! cover page is rewritten rather than patched, which also clears out an `ops:switch` with an old
//! picture in it, and a `linear="no"` that made readers skip it.

use std::collections::HashSet;
use std::io::Cursor;

use serde::Serialize;

use crate::epub_meta::attr;

/// One tag in the OPF: where it is, and its attribute text.
struct Tag<'a> {
    start: usize,
    end: usize,
    attrs: &'a str,
}

/// Every opening tag with the local name `name`, with where it sits.
fn tags<'a>(xml: &'a str, name: &str) -> Vec<Tag<'a>> {
    let mut out = Vec::new();
    for (at, _) in xml.match_indices('<') {
        let rest = &xml[at + 1..];
        let Some(close) = rest.find('>') else { break };
        let tag = &rest[..close];
        let (tag_name, attrs) = tag.split_once(|c: char| c.is_whitespace()).unwrap_or((tag.trim_end_matches('/'), ""));
        if tag_name.rsplit(':').next() == Some(name) {
            out.push(Tag { start: at, end: at + 1 + close + 1, attrs });
        }
    }
    out
}

fn dir_of(path: &str) -> &str {
    path.rsplit_once('/').map(|(d, _)| d).unwrap_or("")
}

fn join(dir: &str, name: &str) -> String {
    if dir.is_empty() { name.to_string() } else { format!("{dir}/{name}") }
}

/// A book path from an href in a file in `base_dir`.
fn resolve(base_dir: &str, href: &str) -> String {
    let href = href.split('#').next().unwrap_or("");
    let href = percent_encoding::percent_decode_str(href).decode_utf8_lossy();
    let mut parts: Vec<&str> = if base_dir.is_empty() { vec![] } else { base_dir.split('/').collect() };
    for part in href.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    parts.join("/")
}

/// Characters an href may hold as they are; everything else in a path is percent-encoded.
const HREF: &percent_encoding::AsciiSet = &percent_encoding::NON_ALPHANUMERIC.remove(b'-').remove(b'_').remove(b'.').remove(b'~');

/// The href from a file at `from` to the book path `target`.
fn href_to(from: &str, target: &str) -> String {
    let base: Vec<&str> = if dir_of(from).is_empty() { vec![] } else { dir_of(from).split('/').collect() };
    let parts: Vec<&str> = target.split('/').collect();
    let (dirs, name) = parts.split_at(parts.len() - 1);
    let common = base.iter().zip(dirs).take_while(|(a, b)| a == b).count();
    let mut out: Vec<String> = vec!["..".to_string(); base.len() - common];
    out.extend(dirs[common..].iter().chain(name).map(|p| percent_encoding::utf8_percent_encode(p, HREF).to_string()));
    out.join("/")
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

struct Item {
    id: String,
    path: String,
    media: String,
    props: String,
    tag_start: usize,
    tag_end: usize,
}

fn items(opf_path: &str, opf: &str) -> Vec<Item> {
    let dir = dir_of(opf_path);
    tags(opf, "item")
        .into_iter()
        .filter_map(|t| {
            Some(Item {
                id: attr(t.attrs, "id")?,
                path: resolve(dir, &attr(t.attrs, "href")?),
                media: attr(t.attrs, "media-type").unwrap_or_default(),
                props: attr(t.attrs, "properties").unwrap_or_default(),
                tag_start: t.start,
                tag_end: t.end,
            })
        })
        .collect()
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Info {
    /// The cover image's path in the book.
    pub image: Option<String>,
    /// The cover page's path in the book.
    pub page: Option<String>,
}

/// The book's cover image: the item marked cover-image, or the one `<meta name="cover">` names.
fn cover_image<'a>(opf: &str, all: &'a [Item]) -> Option<&'a Item> {
    all.iter().find(|i| i.props.split_whitespace().any(|p| p == "cover-image")).or_else(|| {
        let id = tags(opf, "meta").into_iter().find(|t| attr(t.attrs, "name").as_deref() == Some("cover")).and_then(|t| attr(t.attrs, "content"))?;
        all.iter().find(|i| i.id == id && i.media.starts_with("image/"))
    })
}

/// The book's cover page: the one its guide names, or else a first page that only shows a picture.
fn cover_page<'a>(opf_path: &str, opf: &str, all: &'a [Item], text_of: &dyn Fn(&str) -> Option<String>) -> Option<&'a Item> {
    let dir = dir_of(opf_path);
    let from_guide = tags(opf, "reference")
        .into_iter()
        .find(|t| attr(t.attrs, "type").is_some_and(|ty| ty.eq_ignore_ascii_case("cover")))
        .and_then(|t| attr(t.attrs, "href"))
        .map(|href| resolve(dir, &href));
    // Some guides point their cover at the picture itself, which is no page to rewrite.
    if let Some(path) = from_guide {
        if let Some(item) = all.iter().find(|i| i.path == path && i.media.contains("html")) {
            return Some(item);
        }
    }
    let first = tags(opf, "itemref").into_iter().next().and_then(|t| attr(t.attrs, "idref"))?;
    let item = all.iter().find(|i| i.id == first && i.media.contains("html"))?;
    let text = text_of(&item.path)?;
    let body = text.split_once("<body").map(|(_, b)| b).unwrap_or(&text);
    let words = body.split('<').filter_map(|part| part.split_once('>').map(|(_, t)| t.trim())).any(|t| !t.is_empty());
    let picture = body.contains("<img") || body.contains("<image") || body.contains(":image");
    (picture && !words).then_some(item)
}

/// Where the book's cover is now.
pub fn info(opf_path: &str, opf: &str, text_of: &dyn Fn(&str) -> Option<String>) -> Info {
    let all = items(opf_path, opf);
    Info {
        image: cover_image(opf, &all).map(|i| i.path.clone()),
        page: cover_page(opf_path, opf, &all, text_of).map(|i| i.path.clone()),
    }
}

/// What the cover tool changes in the book.
#[derive(Debug)]
pub struct Plan {
    /// Text files with their new text, new files among them.
    pub texts: Vec<(String, String)>,
    /// Pictures with their new bytes, new files among them.
    pub pictures: Vec<(String, Vec<u8>)>,
    /// Files that are not in the book yet.
    pub new_files: Vec<String>,
}

fn page_text(image_href: &str, width: u32, height: u32) -> String {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">
<head>
  <title>Cover</title>
  <style type="text/css">
    @page {{ margin: 0; padding: 0; }}
    html, body {{ margin: 0; padding: 0; height: 100%; text-align: center; }}
    svg {{ display: block; width: 100%; height: 100%; }}
  </style>
</head>
<body epub:type="cover">
  <svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" version="1.1" width="100%" height="100%" viewBox="0 0 {width} {height}" preserveAspectRatio="xMidYMid meet">
    <image width="{width}" height="{height}" xlink:href="{href}"/>
  </svg>
</body>
</html>
"#,
        href = escape(image_href)
    )
}

/// A name for a new file in `dir`, starting from `wanted`, that no file in the book has.
fn free_name(dir: &str, wanted: &str, taken: &HashSet<String>) -> String {
    let (stem, ext) = wanted.rsplit_once('.').unwrap_or((wanted, ""));
    let mut n = 1;
    loop {
        let name = if n == 1 { wanted.to_string() } else { format!("{stem}-{n}.{ext}") };
        let path = join(dir, &name);
        if !taken.contains(&path) {
            return path;
        }
        n += 1;
    }
}

fn free_id(wanted: &str, all: &[Item]) -> String {
    let mut n = 1;
    loop {
        let id = if n == 1 { wanted.to_string() } else { format!("{wanted}-{n}") };
        if !all.iter().any(|i| i.id == id) {
            return id;
        }
        n += 1;
    }
}

/// Replaces `range` of `text` with `with`, given ranges are worked from the end backwards.
struct Edits(Vec<(usize, usize, String)>);

impl Edits {
    fn apply(mut self, text: &str) -> String {
        self.0.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)));
        let mut out = text.to_string();
        for (from, to, with) in self.0 {
            out.replace_range(from..to, &with);
        }
        out
    }
}

/// Sets or adds an attribute in a tag's text, which runs from `<` to `>`.
fn set_attr(tag: &str, name: &str, value: &str) -> String {
    let pattern = format!(" {name}=\"");
    if let Some(at) = tag.find(&pattern) {
        let v = at + pattern.len();
        if let Some(len) = tag[v..].find('"') {
            return format!("{}{}{}", &tag[..v], escape(value), &tag[v + len..]);
        }
    }
    let (body, close) = if tag.ends_with("/>") { (&tag[..tag.len() - 2], "/>") } else { (&tag[..tag.len() - 1], ">") };
    format!("{} {name}=\"{}\"{close}", body.trim_end(), escape(value))
}

/// Removes an attribute from a tag's text.
fn drop_attr(tag: &str, name: &str) -> String {
    for quote in ['"', '\''] {
        let pattern = format!(" {name}={quote}");
        if let Some(at) = tag.find(&pattern) {
            if let Some(len) = tag[at + pattern.len()..].find(quote) {
                return format!("{}{}", &tag[..at], &tag[at + pattern.len() + len + 1..]);
            }
        }
    }
    tag.to_string()
}

/// Gives the book `image` as its cover (or keeps its current cover image when `image` is
/// nothing) and a cover page showing it. `text_of` and `bytes_of` read the book's files as the
/// editor has them; `paths` is every file in the book.
pub fn plan(
    opf_path: &str,
    opf: &str,
    paths: &HashSet<String>,
    text_of: &dyn Fn(&str) -> Option<String>,
    bytes_of: &dyn Fn(&str) -> Option<Vec<u8>>,
    image: Option<Vec<u8>>,
) -> Result<Plan, String> {
    let all = items(opf_path, opf);
    let opf_dir = dir_of(opf_path);
    let epub3 = tags(opf, "package").first().and_then(|t| attr(t.attrs, "version")).is_some_and(|v| v.starts_with('3'));
    let current = cover_image(opf, &all);
    let mut taken = paths.clone();
    let mut plan = Plan { texts: Vec::new(), pictures: Vec::new(), new_files: Vec::new() };
    let mut edits = Edits(Vec::new());
    let mut added_items: Vec<String> = Vec::new();

    // ---- The picture
    let (image_path, image_id, bytes) = match (image, current) {
        (None, Some(item)) => (item.path.clone(), item.id.clone(), bytes_of(&item.path).ok_or("The cover image could not be read")?),
        (None, None) => return Err("This book has no cover image yet. Choose one first.".to_string()),
        // A JPEG cover is replaced in place, so everything pointing at it stays right.
        (Some(bytes), Some(item)) if item.media == "image/jpeg" => {
            plan.pictures.push((item.path.clone(), bytes.clone()));
            (item.path.clone(), item.id.clone(), bytes)
        }
        (Some(bytes), old) => {
            let dir = old
                .map(|i| dir_of(&i.path).to_string())
                .or_else(|| all.iter().find(|i| i.media.starts_with("image/")).map(|i| dir_of(&i.path).to_string()))
                .unwrap_or_else(|| opf_dir.to_string());
            let path = free_name(&dir, "cover.jpg", &taken);
            taken.insert(path.clone());
            let id = free_id("cover-image", &all);
            if let Some(old) = old {
                // The old picture stays in the book but is no longer the cover.
                if old.props.split_whitespace().any(|p| p == "cover-image") {
                    let tag = &opf[old.tag_start..old.tag_end];
                    let props: Vec<&str> = old.props.split_whitespace().filter(|p| *p != "cover-image").collect();
                    let new_tag = if props.is_empty() { drop_attr(tag, "properties") } else { set_attr(tag, "properties", &props.join(" ")) };
                    edits.0.push((old.tag_start, old.tag_end, new_tag));
                }
            }
            let props = if epub3 { " properties=\"cover-image\"" } else { "" };
            added_items.push(format!("<item id=\"{id}\" href=\"{}\" media-type=\"image/jpeg\"{props}/>", escape(&href_to(opf_path, &path))));
            plan.pictures.push((path.clone(), bytes.clone()));
            plan.new_files.push(path.clone());
            (path, id, bytes)
        }
    };
    let (width, height) = image::ImageReader::new(Cursor::new(&bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?
        .into_dimensions()
        .map_err(|_| "The cover image is not a picture Pandora can read".to_string())?;

    // An EPUB 3 cover image already in the book gets marked as one.
    if epub3 {
        if let Some(item) = all.iter().find(|i| i.path == image_path) {
            if !item.props.split_whitespace().any(|p| p == "cover-image") {
                let props = format!("{} cover-image", item.props).trim().to_string();
                edits.0.push((item.tag_start, item.tag_end, set_attr(&opf[item.tag_start..item.tag_end], "properties", &props)));
            }
        }
    }

    // ---- The page
    let old_page = cover_page(opf_path, opf, &all, text_of);
    let (page_path, page_id) = match old_page {
        Some(item) => (item.path.clone(), item.id.clone()),
        None => {
            let first_page = tags(opf, "itemref")
                .into_iter()
                .filter_map(|t| attr(t.attrs, "idref"))
                .find_map(|id| all.iter().find(|i| i.id == id))
                .map(|i| dir_of(&i.path).to_string())
                .unwrap_or_else(|| opf_dir.to_string());
            let path = free_name(&first_page, "cover.xhtml", &taken);
            taken.insert(path.clone());
            let id = free_id("cover-page", &all);
            let props = if epub3 { " properties=\"svg\"" } else { "" };
            added_items.push(format!("<item id=\"{id}\" href=\"{}\" media-type=\"application/xhtml+xml\"{props}/>", escape(&href_to(opf_path, &path))));
            plan.new_files.push(path.clone());
            (path, id)
        }
    };
    plan.texts.push((page_path.clone(), page_text(&href_to(&page_path, &image_path), width, height)));
    // An EPUB 3 page with SVG in it must say so in the manifest.
    if epub3 {
        if let Some(item) = old_page {
            if !item.props.split_whitespace().any(|p| p == "svg") {
                let props = format!("{} svg", item.props).trim().to_string();
                edits.0.push((item.tag_start, item.tag_end, set_attr(&opf[item.tag_start..item.tag_end], "properties", &props)));
            }
        }
    }

    // ---- The OPF
    if !added_items.is_empty() {
        let at = opf.find("</manifest>").or_else(|| opf.find("</opf:manifest>")).ok_or("The OPF has no manifest")?;
        let pad = line_pad(opf, at) + "  ";
        let lines: String = added_items.iter().map(|i| format!("{pad}{i}\n")).collect();
        edits.0.push((at, at, format!("{}{}", lines.trim_start(), line_pad(opf, at))));
    }

    // <meta name="cover"> names the cover image, for EPUB 2 readers.
    let meta = tags(opf, "meta").into_iter().find(|t| attr(t.attrs, "name").as_deref() == Some("cover"));
    match meta {
        Some(t) => {
            let tag = &opf[t.start..t.end];
            if attr(t.attrs, "content").as_deref() != Some(image_id.as_str()) {
                edits.0.push((t.start, t.end, set_attr(tag, "content", &image_id)));
            }
        }
        None => {
            let at = opf.find("</metadata>").or_else(|| opf.find("</opf:metadata>")).ok_or("The OPF has no metadata")?;
            edits.0.push((at, at, format!("  <meta name=\"cover\" content=\"{image_id}\"/>\n{}", line_pad(opf, at))));
        }
    }

    // The cover page goes first in the reading order, and is never skipped.
    let refs = tags(opf, "itemref");
    let spine_open = tags(opf, "spine").into_iter().next().ok_or("The OPF has no spine")?;
    let existing = refs.iter().find(|t| attr(t.attrs, "idref").as_deref() == Some(page_id.as_str()));
    let first_ref = refs.first();
    let new_ref = |tag: &str| drop_attr(tag, "linear");
    match existing {
        Some(t) if first_ref.is_some_and(|f| f.start == t.start) => {
            let tag = &opf[t.start..t.end];
            let fixed = new_ref(tag);
            if fixed != tag {
                edits.0.push((t.start, t.end, fixed));
            }
        }
        Some(t) => {
            let tag = new_ref(&opf[t.start..t.end]);
            // Taken out where it is, with its line, and put in first.
            let line_start = opf[..t.start].rfind('\n').map(|i| i + 1).filter(|&i| opf[i..t.start].trim().is_empty()).unwrap_or(t.start);
            let line_end = if line_start < t.start { opf[t.end..].find('\n').map(|i| t.end + i + 1).unwrap_or(t.end) } else { t.end };
            edits.0.push((line_start, line_end, String::new()));
            let pad = line_pad(opf, first_ref.map(|f| f.start).unwrap_or(spine_open.end));
            let at = first_ref.map(|f| f.start).unwrap_or(spine_open.end);
            edits.0.push((at, at, format!("{tag}\n{pad}")));
        }
        None => {
            let at = first_ref.map(|f| f.start).unwrap_or(spine_open.end);
            let pad = line_pad(opf, at);
            edits.0.push((at, at, format!("<itemref idref=\"{page_id}\"/>\n{pad}")));
        }
    }

    // The guide, when the book has one, points at the cover page.
    if let Some(guide_end) = opf.find("</guide>") {
        let href = escape(&href_to(opf_path, &page_path));
        let reference = tags(opf, "reference").into_iter().find(|t| attr(t.attrs, "type").is_some_and(|ty| ty.eq_ignore_ascii_case("cover")));
        match reference {
            Some(t) => edits.0.push((t.start, t.end, set_attr(&opf[t.start..t.end], "href", &href_to(opf_path, &page_path)))),
            None => edits.0.push((guide_end, guide_end, format!("  <reference type=\"cover\" title=\"Cover\" href=\"{href}\"/>\n{}", line_pad(opf, guide_end)))),
        }
    }

    plan.texts.push((opf_path.to_string(), edits.apply(opf)));
    Ok(plan)
}

/// The whitespace a line starts with, for the line `at` is on.
fn line_pad(text: &str, at: usize) -> String {
    let start = text[..at].rfind('\n').map(|i| i + 1).unwrap_or(0);
    text[start..at].chars().take_while(|c| c.is_whitespace()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn jpeg(w: u32, h: u32) -> Vec<u8> {
        let img = image::DynamicImage::new_rgb8(w, h);
        let mut out = Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Jpeg).unwrap();
        out.into_inner()
    }

    fn run(opf: &str, files: &HashMap<&str, String>, image: Option<Vec<u8>>, old: &HashMap<&str, Vec<u8>>) -> Plan {
        let paths: HashSet<String> = files.keys().chain(old.keys()).map(|s| s.to_string()).chain(["OEBPS/content.opf".to_string()]).collect();
        plan("OEBPS/content.opf", opf, &paths, &|p| files.get(p).cloned(), &|p| old.get(p).cloned(), image).unwrap()
    }

    /// The Dracula case: an EPUB 2 book whose cover page uses ops:switch with an old picture
    /// and is marked linear="no", and whose cover image is a JPEG.
    #[test]
    fn an_old_cover_page_is_rewritten_and_shown_first() {
        let opf = r#"<package version="2.0"><metadata><meta name="cover" content="img"/></metadata>
<manifest>
  <item id="img" href="images/c.jpg" media-type="image/jpeg"/>
  <item id="cover" href="xhtml/cover.html" media-type="application/xhtml+xml"/>
  <item id="ch1" href="xhtml/ch1.html" media-type="application/xhtml+xml"/>
</manifest>
<spine toc="ncx">
  <itemref idref="ch1"/>
  <itemref idref="cover" linear="no"/>
</spine>
<guide><reference type="cover" title="Cover" href="xhtml/cover.html"/></guide></package>"#;
        let files = HashMap::from([
            ("OEBPS/xhtml/cover.html", "<html><body><ops:switch><ops:case><svg><image xlink:href=\"../images/c.jpg\"/></svg></ops:case><ops:default><img src=\"old.jpeg\"/></ops:default></ops:switch></body></html>".to_string()),
            ("OEBPS/xhtml/ch1.html", "<html><body><p>Text</p></body></html>".to_string()),
        ]);
        let p = run(opf, &files, Some(jpeg(600, 900)), &HashMap::new());
        let texts: HashMap<_, _> = p.texts.into_iter().collect();
        let page = &texts["OEBPS/xhtml/cover.html"];
        assert!(!page.contains("ops:switch") && !page.contains("old.jpeg"));
        assert!(page.contains("viewBox=\"0 0 600 900\"") && page.contains("xlink:href=\"../images/c.jpg\""));
        let new_opf = &texts["OEBPS/content.opf"];
        assert!(new_opf.contains("<spine toc=\"ncx\">\n  <itemref idref=\"cover\"/>\n  <itemref idref=\"ch1\"/>\n</spine>"), "{new_opf}");
        // The JPEG is replaced where it is, and nothing new is added.
        assert_eq!(p.pictures.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["OEBPS/images/c.jpg"]);
        assert!(p.new_files.is_empty());
    }

    /// A book with no cover at all, EPUB 3: a new picture and page are added and listed.
    #[test]
    fn a_book_without_a_cover_gets_one() {
        let opf = r#"<package version="3.0">
  <metadata>
    <dc:title>T</dc:title>
  </metadata>
  <manifest>
    <item id="ch1" href="Text/ch1.xhtml" media-type="application/xhtml+xml"/>
    <item id="pic" href="Images/a.png" media-type="image/png"/>
  </manifest>
  <spine>
    <itemref idref="ch1"/>
  </spine>
</package>"#;
        let files = HashMap::from([("OEBPS/Text/ch1.xhtml", "<html><body><p>Text</p></body></html>".to_string())]);
        let p = run(opf, &files, Some(jpeg(10, 20)), &HashMap::from([("OEBPS/Images/a.png", vec![1u8])]));
        assert_eq!(p.new_files, ["OEBPS/Images/cover.jpg", "OEBPS/Text/cover.xhtml"]);
        let texts: HashMap<_, _> = p.texts.into_iter().collect();
        let new_opf = &texts["OEBPS/content.opf"];
        assert!(new_opf.contains("<item id=\"cover-image\" href=\"Images/cover.jpg\" media-type=\"image/jpeg\" properties=\"cover-image\"/>"), "{new_opf}");
        assert!(new_opf.contains("<item id=\"cover-page\" href=\"Text/cover.xhtml\" media-type=\"application/xhtml+xml\" properties=\"svg\"/>"));
        assert!(new_opf.contains("<meta name=\"cover\" content=\"cover-image\"/>"));
        assert!(new_opf.contains("<spine>\n    <itemref idref=\"cover-page\"/>\n    <itemref idref=\"ch1\"/>"), "{new_opf}");
        assert!(texts["OEBPS/Text/cover.xhtml"].contains("xlink:href=\"../Images/cover.jpg\""));
    }

    /// Rebuilding the page from the picture the book already has changes no picture.
    #[test]
    fn the_current_picture_can_be_kept() {
        let opf = r#"<package version="2.0"><metadata><meta name="cover" content="img"/></metadata><manifest><item id="img" href="c.jpg" media-type="image/jpeg"/><item id="ch1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="ch1"/></spine></package>"#;
        let files = HashMap::from([("OEBPS/ch1.xhtml", "<html><body><p>Text</p></body></html>".to_string())]);
        let p = run(opf, &files, None, &HashMap::from([("OEBPS/c.jpg", jpeg(4, 6))]));
        assert!(p.pictures.is_empty());
        assert_eq!(p.new_files, ["OEBPS/cover.xhtml"]);
        assert_eq!(
            info("OEBPS/content.opf", &p.texts.iter().find(|(n, _)| n.ends_with(".opf")).unwrap().1, &|n| p.texts.iter().find(|(m, _)| m == n).map(|(_, t)| t.clone())),
            Info { image: Some("OEBPS/c.jpg".into()), page: Some("OEBPS/cover.xhtml".into()) }
        );
    }
}
