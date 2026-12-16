
use crate::export::{esc, float_text, opf_date, Meta};
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use zip::{ZipArchive, ZipWriter};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Open,
    Close,
    Empty,
}

#[derive(Debug)]
struct Tag<'a> {
    start: usize,
    end: usize,
    kind: Kind,
    name: &'a str,
    attrs: &'a str,
}

/// The next element tag at or after `from`. Comments, CDATA, processing instructions and the
/// doctype are skipped.
fn next_tag(s: &str, from: usize) -> Option<Tag<'_>> {
    let bytes = s.as_bytes();
    let mut i = from;
    loop {
        let lt = i + s.get(i..)?.find('<')?;
        let rest = &s[lt..];
        let skip = if rest.starts_with("<!--") {
            Some(("-->", 3))
        } else if rest.starts_with("<![CDATA[") {
            Some(("]]>", 3))
        } else if rest.starts_with("<?") {
            Some(("?>", 2))
        } else {
            None
        };
        if let Some((close, len)) = skip {
            i = lt + rest.find(close)? + len;
            continue;
        }
        if rest.starts_with("<!") {
            i = lt + rest.find('>')? + 1;
            continue;
        }
        let mut j = lt + 1;
        let mut quote: Option<u8> = None;
        while j < bytes.len() {
            let c = bytes[j];
            match quote {
                Some(q) => {
                    if c == q {
                        quote = None;
                    }
                }
                None => {
                    if c == b'"' || c == b'\'' {
                        quote = Some(c);
                    } else if c == b'>' {
                        break;
                    }
                }
            }
            j += 1;
        }
        if j >= bytes.len() {
            return None;
        }
        let inner = &s[lt + 1..j];
        let (kind, body) = if let Some(r) = inner.strip_prefix('/') {
            (Kind::Close, r)
        } else if let Some(r) = inner.strip_suffix('/') {
            (Kind::Empty, r)
        } else {
            (Kind::Open, inner)
        };
        let body = body.trim_start();
        let name_end = body.find(char::is_whitespace).unwrap_or(body.len());
        return Some(Tag { start: lt, end: j + 1, kind, name: &body[..name_end], attrs: &body[name_end..] });
    }
}

fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

fn prefix(name: &str) -> &str {
    name.rfind(':').map(|i| &name[..i]).unwrap_or("")
}

pub(crate) fn unescape(s: &str) -> String {
    s.replace("&quot;", "\"").replace("&apos;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}

/// The value of an attribute in the text after a tag's name.
pub(crate) fn attr(attrs: &str, name: &str) -> Option<String> {
    let mut from = 0;
    while let Some(p) = attrs[from..].find(name) {
        let at = from + p;
        from = at + name.len();
        if at > 0 && !attrs[..at].ends_with(char::is_whitespace) {
            continue;
        }
        let rest = attrs[at + name.len()..].trim_start();
        let Some(rest) = rest.strip_prefix('=') else { continue };
        let rest = rest.trim_start();
        let q = rest.chars().next()?;
        if q != '"' && q != '\'' {
            continue;
        }
        let end = rest[1..].find(q)?;
        return Some(unescape(&rest[1..1 + end]));
    }
    None
}

pub(crate) struct Child {
    pub start: usize,
    pub end: usize,
    pub name: String,
    pub prefix: String,
    pub attrs: String,
}

/// Where the metadata block's contents begin and end, and its direct children.
pub(crate) fn metadata_section(s: &str) -> Option<(usize, usize, Vec<Child>)> {
    let mut i = 0;
    let open_end = loop {
        let t = next_tag(s, i)?;
        if t.kind == Kind::Open && local(t.name) == "metadata" {
            break t.end;
        }
        i = t.end;
    };
    let mut children = vec![];
    let mut depth = 0usize;
    let mut cur: Option<(usize, String, String, String)> = None;
    let mut i = open_end;
    loop {
        let t = next_tag(s, i)?;
        i = t.end;
        match t.kind {
            Kind::Empty => {
                if depth == 0 {
                    children.push(Child {
                        start: t.start,
                        end: t.end,
                        name: local(t.name).to_string(),
                        prefix: prefix(t.name).to_string(),
                        attrs: t.attrs.to_string(),
                    });
                }
            }
            Kind::Open => {
                if depth == 0 {
                    cur = Some((t.start, local(t.name).to_string(), prefix(t.name).to_string(), t.attrs.to_string()));
                }
                depth += 1;
            }
            Kind::Close => {
                if depth == 0 {
                    return Some((open_end, t.start, children));
                }
                depth -= 1;
                if depth == 0 {
                    if let Some((start, name, pre, attrs)) = cur.take() {
                        children.push(Child { start, end: t.end, name, prefix: pre, attrs });
                    }
                }
            }
        }
    }
}

/// Whether every tag is closed in order. Used to refuse an edit that left the file broken.
fn balanced(s: &str) -> bool {
    let mut stack: Vec<&str> = vec![];
    let mut i = 0;
    while let Some(t) = next_tag(s, i) {
        i = t.end;
        match t.kind {
            Kind::Open => stack.push(t.name),
            Kind::Close => {
                if stack.pop() != Some(t.name) {
                    return false;
                }
            }
            Kind::Empty => {}
        }
    }
    stack.is_empty()
}

/// The text inside one metadata element. Markup inside it is dropped unless `keep_markup` is set,
/// which a description wants because calibre stores descriptions as HTML.
pub(crate) fn inner_text(s: &str, c: &Child, keep_markup: bool) -> String {
    let Some(open) = next_tag(s, c.start) else { return String::new() };
    if open.kind != Kind::Open {
        return String::new();
    }
    let Some(close) = s[open.end..c.end].rfind("</") else { return String::new() };
    let raw = &s[open.end..open.end + close];
    let raw = raw.replace("<![CDATA[", "").replace("]]>", "");
    if keep_markup && raw.contains('<') {
        return raw.trim().to_string();
    }
    let mut text = String::new();
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => text.push(ch),
            _ => {}
        }
    }
    unescape(&text).trim().to_string()
}

const CALIBRE_METAS: [&str; 5] =
    ["calibre:series", "calibre:series_index", "calibre:title_sort", "calibre:timestamp", "calibre:rating"];

pub(crate) struct Patched {
    pub opf: String,
    /// The cover image's path as the OPF writes it, and its media type.
    pub cover: Option<(String, String)>,
}

pub(crate) fn find_cover(s: &str, children: &[Child]) -> Option<(String, String)> {
    let cover_id = children
        .iter()
        .find(|c| c.name == "meta" && attr(&c.attrs, "name").as_deref() == Some("cover"))
        .and_then(|c| attr(&c.attrs, "content"));
    let mut by_property: Option<(String, String)> = None;
    let mut i = 0;
    while let Some(t) = next_tag(s, i) {
        i = t.end;
        if t.kind == Kind::Close || local(t.name) != "item" {
            continue;
        }
        let Some(href) = attr(t.attrs, "href") else { continue };
        let media = attr(t.attrs, "media-type").unwrap_or_default();
        if let (Some(want), Some(id)) = (&cover_id, attr(t.attrs, "id")) {
            if *want == id {
                return Some((href, media));
            }
        }
        if by_property.is_none() && attr(t.attrs, "properties").is_some_and(|p| p.split_whitespace().any(|x| x == "cover-image")) {
            by_property = Some((href, media));
        }
    }
    by_property
}

fn new_elements(meta: &Meta, dc: &str, opf_attrs: bool) -> String {
    let p = if dc.is_empty() { String::new() } else { format!("{}:", dc) };
    let mut x = String::new();
    x.push_str(&format!("    <{p}title>{}</{p}title>\n", esc(&meta.title)));
    for (name, sort) in &meta.authors {
        if opf_attrs {
            x.push_str(&format!(
                "    <{p}creator opf:file-as=\"{}\" opf:role=\"aut\">{}</{p}creator>\n",
                esc(sort),
                esc(name)
            ));
        } else {
            x.push_str(&format!("    <{p}creator>{}</{p}creator>\n", esc(name)));
        }
    }
    if let Some(d) = meta.pubdate.as_deref().and_then(opf_date) {
        x.push_str(&format!("    <{p}date>{}</{p}date>\n", esc(&d)));
    }
    if let Some(c) = meta.comments.as_deref().filter(|c| !c.trim().is_empty()) {
        x.push_str(&format!("    <{p}description>{}</{p}description>\n", esc(c)));
    }
    if let Some(v) = &meta.publisher {
        x.push_str(&format!("    <{p}publisher>{}</{p}publisher>\n", esc(v)));
    }
    for l in &meta.languages {
        x.push_str(&format!("    <{p}language>{}</{p}language>\n", esc(l)));
    }
    for t in &meta.tags {
        x.push_str(&format!("    <{p}subject>{}</{p}subject>\n", esc(t)));
    }
    if let Some((name, index)) = &meta.series {
        x.push_str(&format!("    <meta name=\"calibre:series\" content=\"{}\"/>\n", esc(name)));
        x.push_str(&format!("    <meta name=\"calibre:series_index\" content=\"{}\"/>\n", float_text(*index)));
    }
    if let Some(t) = meta.timestamp.as_deref().and_then(opf_date) {
        x.push_str(&format!("    <meta name=\"calibre:timestamp\" content=\"{}\"/>\n", esc(&t)));
    }
    x.push_str(&format!("    <meta name=\"calibre:title_sort\" content=\"{}\"/>\n", esc(&meta.title_sort)));
    if let Some(r) = meta.rating.filter(|r| *r > 0) {
        x.push_str(&format!("    <meta name=\"calibre:rating\" content=\"{}\"/>\n", float_text(r as f64)));
    }
    x
}

/// Returns the OPF with the library's metadata in place of the file's own.
pub(crate) fn patch_opf(s: &str, meta: &Meta) -> Result<Patched, String> {
    let (_, inner_end, children) = metadata_section(s).ok_or("the OPF has no metadata block")?;
    let dc = children
        .iter()
        .find(|c| c.name == "title")
        .map(|c| c.prefix.clone())
        .ok_or("the OPF has no title to replace")?;
    let opf_attrs = s.contains("xmlns:opf=");

    // Only a field the library has is replaced, so a book is never left with less than it had.
    let has_authors = !meta.authors.is_empty();
    let has_date = meta.pubdate.as_deref().and_then(opf_date).is_some();
    let has_description = meta.comments.as_deref().is_some_and(|c| !c.trim().is_empty());

    let managed = |c: &Child| -> bool {
        match c.name.as_str() {
            "title" => true,
            "creator" => {
                has_authors && matches!(attr(&c.attrs, "opf:role").as_deref(), None | Some("aut"))
            }
            "publisher" => meta.publisher.is_some(),
            "date" => {
                has_date && matches!(attr(&c.attrs, "opf:event").as_deref(), None | Some("publication"))
            }
            "description" => has_description,
            "language" => !meta.languages.is_empty(),
            "subject" => !meta.tags.is_empty(),
            "meta" => attr(&c.attrs, "name").is_some_and(|n| CALIBRE_METAS.contains(&n.as_str())),
            _ => false,
        }
    };
    let is_dc = |c: &Child| c.name == "meta" || c.prefix == dc;

    let mut removed_ids: Vec<String> = vec![];
    let mut drop = vec![false; children.len()];
    for (k, c) in children.iter().enumerate() {
        if is_dc(c) && managed(c) {
            drop[k] = true;
            if let Some(id) = attr(&c.attrs, "id") {
                removed_ids.push(id);
            }
        }
    }
    // A refinement of something that is gone would point at nothing.
    for (k, c) in children.iter().enumerate() {
        if c.name == "meta" {
            if let Some(r) = attr(&c.attrs, "refines") {
                if removed_ids.iter().any(|id| r == format!("#{}", id)) {
                    drop[k] = true;
                }
            }
        }
    }

    let mut out = String::with_capacity(s.len() + 1024);
    let mut at = 0;
    for (k, c) in children.iter().enumerate() {
        if drop[k] {
            out.push_str(&s[at..c.start]);
            at = c.end;
        }
    }
    out.push_str(&s[at..inner_end]);
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&new_elements(meta, &dc, opf_attrs));
    out.push_str("  ");
    out.push_str(&s[inner_end..]);
    if !balanced(&out) {
        return Err("the edited OPF would not be valid".to_string());
    }
    Ok(Patched { opf: out, cover: find_cover(s, &children) })
}

/// A path written in an OPF, made into the entry name it has in the zip.
pub(crate) fn resolve(opf_path: &str, href: &str) -> String {
    let mut parts: Vec<&str> = vec![];
    let dir = opf_path.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    if !href.starts_with('/') {
        parts.extend(dir.split('/').filter(|p| !p.is_empty()));
    }
    for seg in href.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

pub(crate) fn read_entry(zin: &mut ZipArchive<File>, name: &str) -> Result<Vec<u8>, String> {
    let mut f = zin.by_name(name).map_err(|e| format!("{}: {}", name, e))?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf).map_err(|e| e.to_string())?;
    Ok(buf)
}

pub(crate) fn opf_path_of(container: &str) -> Option<String> {
    let mut i = 0;
    while let Some(t) = next_tag(container, i) {
        i = t.end;
        if t.kind != Kind::Close && local(t.name) == "rootfile" {
            if let Some(p) = attr(t.attrs, "full-path") {
                return Some(p);
            }
        }
    }
    None
}

/// Copies `src` to `dst` with the metadata of `meta` written into it. Gives back notes about
/// anything that could not be done (a cover that could not be replaced, for example).
pub fn patch_epub(src: &Path, dst: &Path, meta: &Meta, cover: Option<&Path>) -> Result<Vec<String>, String> {
    let mut notes: Vec<String> = vec![];
    let file = File::open(src).map_err(|e| e.to_string())?;
    let mut zin = ZipArchive::new(file).map_err(|e| e.to_string())?;

    let container = String::from_utf8(read_entry(&mut zin, "META-INF/container.xml")?).map_err(|_| "container.xml is not UTF-8")?;
    let opf_path = opf_path_of(&container).ok_or("the EPUB does not say where its OPF is")?;
    let raw = read_entry(&mut zin, &opf_path)?;
    let text = String::from_utf8(raw).map_err(|_| "the OPF is not UTF-8".to_string())?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text).to_string();
    let patched = patch_opf(&text, meta)?;

    let mut cover_entry: Option<(String, Vec<u8>)> = None;
    // Size of the new cover, for cover pages that draw it in an SVG sized to the old one.
    let mut cover_size: Option<(u32, u32)> = None;
    if let Some(cover_file) = cover {
        match &patched.cover {
            Some((href, media)) => {
                let decoded = percent_encoding::percent_decode_str(href).decode_utf8_lossy().to_string();
                let entry = resolve(&opf_path, &decoded);
                if zin.by_name(&entry).is_err() {
                    notes.push("the cover was not replaced: the book's cover image is missing from the file".to_string());
                } else {
                    match cover_bytes(cover_file, media) {
                        Ok((bytes, size)) => {
                            cover_size = size;
                            cover_entry = Some((entry, bytes));
                        }
                        Err(e) => notes.push(format!("the cover was not replaced: {}", e)),
                    }
                }
            }
            None => notes.push("the cover was not replaced: the book has no cover image to replace".to_string()),
        }
    }

    let out = File::create(dst).map_err(|e| e.to_string())?;
    let mut zout = ZipWriter::new(out);
    let deflate = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for i in 0..zin.len() {
        let name = zin
            .by_index_raw(i)
            .map_err(|e| e.to_string())?
            .name()
            .map_err(|e| e.to_string())?
            .to_string();
        if name == opf_path {
            zout.start_file(name.as_str(), deflate).map_err(|e| e.to_string())?;
            zout.write_all(patched.opf.as_bytes()).map_err(|e| e.to_string())?;
        } else if cover_entry.as_ref().is_some_and(|(n, _)| *n == name) {
            let bytes: &[u8] = cover_entry.as_ref().map(|(_, b)| b.as_slice()).unwrap_or(&[]);
            zout.start_file(name.as_str(), stored).map_err(|e| e.to_string())?;
            zout.write_all(bytes).map_err(|e| e.to_string())?;
        } else if let Some(page) =
            resized_cover_page(&mut zin, i, &name, cover_entry.as_ref().map(|(n, _)| n.as_str()), cover_size)?
        {
            zout.start_file(name.as_str(), deflate).map_err(|e| e.to_string())?;
            zout.write_all(page.as_bytes()).map_err(|e| e.to_string())?;
        } else {
            let entry = zin.by_index_raw(i).map_err(|e| e.to_string())?;
            zout.raw_copy_file(entry).map_err(|e| e.to_string())?;
        }
    }
    zout.finish().map_err(|e| e.to_string())?;
    Ok(notes)
}

pub fn update_in_place(epub: &Path, meta: &Meta, cover: &Path) -> Result<(Vec<String>, u64), String> {
    let mut tmp = epub.as_os_str().to_owned();
    tmp.push(".pandora-tmp");
    let tmp = std::path::PathBuf::from(tmp);
    let result = (|| -> Result<(Vec<String>, u64), String> {
        let notes = patch_epub(epub, &tmp, meta, Some(cover))?;
        // The new file has to open as an EPUB before it replaces the book.
        let check = File::open(&tmp).map_err(|e| e.to_string())?;
        let mut z = ZipArchive::new(check).map_err(|e| e.to_string())?;
        read_entry(&mut z, "META-INF/container.xml")?;
        drop(z);
        let size = std::fs::metadata(&tmp).map_err(|e| e.to_string())?.len();
        std::fs::rename(&tmp, epub).map_err(|e| format!("could not replace the book file: {}", e))?;
        Ok((notes, size))
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

fn cover_bytes(cover_file: &Path, media: &str) -> Result<(Vec<u8>, Option<(u32, u32)>), String> {
    let bytes = std::fs::read(cover_file).map_err(|e| e.to_string())?;
    let size = image::ImageReader::new(std::io::Cursor::new(&bytes))
        .with_guessed_format()
        .ok()
        .and_then(|r| r.into_dimensions().ok());
    let media = media.to_ascii_lowercase();
    if media == "image/jpeg" || media == "image/jpg" {
        return Ok((bytes, size));
    }
    let format = image::ImageFormat::from_mime_type(&media)
        .filter(|f| {
            matches!(
                f,
                image::ImageFormat::Png | image::ImageFormat::Gif | image::ImageFormat::WebP | image::ImageFormat::Bmp
            )
        })
        .ok_or_else(|| format!("the book's own cover is a {} image, which Pandora cannot write", media))?;
    let img = image::load_from_memory(&bytes).map_err(|_| "the new cover is not a valid picture".to_string())?;
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, format).map_err(|e| format!("could not convert the cover: {}", e))?;
    Ok((out.into_inner(), size))
}

fn resized_cover_page(
    zin: &mut ZipArchive<File>,
    i: usize,
    name: &str,
    cover: Option<&str>,
    size: Option<(u32, u32)>,
) -> Result<Option<String>, String> {
    let (Some(cover), Some((w, h))) = (cover, size) else { return Ok(None) };
    let lower = name.to_ascii_lowercase();
    if ![".xhtml", ".html", ".htm", ".svg"].iter().any(|ext| lower.ends_with(ext)) {
        return Ok(None);
    }
    let file_name = cover.rsplit('/').next().unwrap_or(cover);
    let mut raw = Vec::new();
    zin.by_index(i).map_err(|e| e.to_string())?.read_to_end(&mut raw).map_err(|e| e.to_string())?;
    let Ok(doc) = String::from_utf8(raw) else { return Ok(None) };
    if !doc.contains("<svg") || !doc.contains(file_name) {
        return Ok(None);
    }
    Ok(resize_svg_cover(&doc, file_name, w, h))
}

fn resize_svg_cover(doc: &str, file_name: &str, w: u32, h: u32) -> Option<String> {
    let mut edits: Vec<(usize, usize, String)> = vec![];
    let mut svg: Option<(usize, usize)> = None;
    let mut i = 0;
    while let Some(t) = next_tag(doc, i) {
        i = t.end;
        if t.kind == Kind::Close {
            continue;
        }
        match local(t.name) {
            "svg" => svg = Some((t.start, t.end)),
            "image" => {
                let href = attr(t.attrs, "xlink:href").or_else(|| attr(t.attrs, "href")).unwrap_or_default();
                let href = percent_encoding::percent_decode_str(&href).decode_utf8_lossy().to_string();
                if href.rsplit('/').next() != Some(file_name) {
                    continue;
                }
                let mut tag = doc[t.start..t.end].to_string();
                for (n, v) in [("width", w), ("height", h)] {
                    if attr(t.attrs, n).is_some() {
                        tag = set_attr(&tag, n, &v.to_string());
                    }
                }
                edits.push((t.start, t.end, tag));
                if let Some((s, e)) = svg.take() {
                    let svg_tag = &doc[s..e];
                    if attr(svg_tag, "viewBox").is_some() {
                        edits.push((s, e, set_attr(svg_tag, "viewBox", &format!("0 0 {} {}", w, h))));
                    }
                }
            }
            _ => {}
        }
    }
    if edits.is_empty() {
        return None;
    }
    edits.sort_by_key(|e| e.0);
    let mut out = String::with_capacity(doc.len());
    let mut last = 0;
    for (s, e, text) in edits {
        if s < last {
            continue;
        }
        out.push_str(&doc[last..s]);
        out.push_str(&text);
        last = e;
    }
    out.push_str(&doc[last..]);
    (out != doc).then_some(out)
}

/// `tag` (a whole tag, `<` to `>`) with attribute `name` set to `value`, added if missing.
fn set_attr(tag: &str, name: &str, value: &str) -> String {
    let mut from = 0;
    while let Some(p) = tag[from..].find(name) {
        let at = from + p;
        from = at + name.len();
        if at == 0 || !tag[..at].ends_with(char::is_whitespace) {
            continue;
        }
        let after = &tag[at + name.len()..];
        let t1 = after.len() - after.trim_start().len();
        let Some(rest) = after.trim_start().strip_prefix('=') else { continue };
        let t2 = rest.len() - rest.trim_start().len();
        let Some(q) = rest.trim_start().chars().next().filter(|c| *c == '"' || *c == '\'') else { continue };
        let start = at + name.len() + t1 + 1 + t2 + 1;
        let Some(len) = tag[start..].find(q) else { return tag.to_string() };
        return format!("{}{}{}", &tag[..start], value, &tag[start + len..]);
    }
    let at = if tag.ends_with("/>") { tag.len() - 2 } else { tag.len() - 1 };
    format!("{} {}=\"{}\"{}", tag[..at].trim_end(), name, value, &tag[at..])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta() -> Meta {
        Meta {
            id: 1,
            title: "New Title".to_string(),
            title_sort: "New Title".to_string(),
            uuid: None,
            pubdate: Some("2008-05-01 00:00:00+00:00".to_string()),
            timestamp: None,
            series: Some(("New Series".to_string(), 3.0)),
            authors: vec![("New Author".to_string(), "Author, New".to_string())],
            publisher: Some("New Pub".to_string()),
            comments: None,
            languages: vec!["eng".to_string()],
            tags: vec!["Fantasy".to_string()],
            identifiers: vec![],
            rating: None,
        }
    }

    const OPF2: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" unique-identifier="id" version="2.0">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:opf="http://www.idpf.org/2007/opf">
    <dc:identifier id="id">urn:uuid:1</dc:identifier>
    <dc:title>Old Title</dc:title>
    <dc:creator opf:role="aut" opf:file-as="Old, Author">Author Old</dc:creator>
    <dc:publisher>Old Pub</dc:publisher>
    <meta name="cover" content="cover-img"/>
    <meta name="calibre:series" content="Old Series"/>
  </metadata>
  <manifest>
    <item id="cover-img" href="images/cover.jpg" media-type="image/jpeg"/>
  </manifest>
</package>"#;

    const OPF3: &str = r##"<package version="3.0" unique-identifier="id" xmlns="http://www.idpf.org/2007/opf">
<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
  <dc:identifier id="id">x</dc:identifier>
  <dc:title id="t1">Old</dc:title>
  <meta refines="#t1" property="title-type">main</meta>
  <dc:creator id="c1">Old Author</dc:creator>
  <meta refines="#c1" property="role" scheme="marc:relators">aut</meta>
</metadata>
<manifest><item id="ci" href="c.jpg" properties="cover-image" media-type="image/jpeg"/></manifest>
</package>"##;

    #[test]
    fn epub2_metadata_is_replaced_and_the_rest_is_kept() {
        let p = patch_opf(OPF2, &meta()).unwrap();
        assert!(p.opf.contains("<dc:title>New Title</dc:title>"));
        assert!(!p.opf.contains("Old Title"));
        assert!(!p.opf.contains("Old Pub"));
        assert!(!p.opf.contains("Old Series"));
        assert!(p.opf.contains("<dc:creator opf:file-as=\"Author, New\" opf:role=\"aut\">New Author</dc:creator>"));
        assert!(p.opf.contains("urn:uuid:1"));
        assert!(p.opf.contains("name=\"cover\""));
        assert!(p.opf.contains("calibre:series\" content=\"New Series\""));
        assert!(p.opf.contains("calibre:series_index\" content=\"3.0\""));
        assert_eq!(p.cover, Some(("images/cover.jpg".to_string(), "image/jpeg".to_string())));
        assert!(balanced(&p.opf));
    }

    #[test]
    fn epub3_refinements_of_removed_elements_go_too() {
        let p = patch_opf(OPF3, &meta()).unwrap();
        assert!(!p.opf.contains("refines"));
        assert!(!p.opf.contains("opf:role"));
        assert!(p.opf.contains("<dc:creator>New Author</dc:creator>"));
        assert_eq!(p.cover, Some(("c.jpg".to_string(), "image/jpeg".to_string())));
        assert!(balanced(&p.opf));
    }

    #[test]
    fn a_field_the_library_lacks_is_left_as_the_file_has_it() {
        let mut m = meta();
        m.publisher = None;
        let p = patch_opf(OPF2, &m).unwrap();
        assert!(p.opf.contains("Old Pub"));
    }

    #[test]
    fn paths_in_an_opf_resolve_against_its_folder() {
        assert_eq!(resolve("OEBPS/content.opf", "images/c.jpg"), "OEBPS/images/c.jpg");
        assert_eq!(resolve("OEBPS/content.opf", "../img/c.jpg"), "img/c.jpg");
        assert_eq!(resolve("content.opf", "c.jpg"), "c.jpg");
        assert_eq!(resolve("OEBPS/content.opf", "/c.jpg"), "c.jpg");
    }

    #[test]
    fn a_broken_file_is_noticed() {
        assert!(balanced("<a><b></b></a>"));
        assert!(!balanced("<a><b></a>"));
        assert!(patch_opf("<package></package>", &meta()).is_err());
    }

    #[test]
    fn a_whole_epub_is_rewritten_with_the_cover_swapped() {
        let dir = std::env::temp_dir().join(format!("pandora-epub-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("in.epub");
        let dst = dir.join("out.epub");
        let cover = dir.join("cover.jpg");
        std::fs::write(&cover, b"NEWCOVER").unwrap();
        {
            let mut z = ZipWriter::new(File::create(&src).unwrap());
            let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
            let deflate = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
            z.start_file("mimetype", stored).unwrap();
            z.write_all(b"application/epub+zip").unwrap();
            z.start_file("META-INF/container.xml", deflate).unwrap();
            z.write_all(
                br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
            )
            .unwrap();
            z.start_file("OEBPS/content.opf", deflate).unwrap();
            z.write_all(OPF2.as_bytes()).unwrap();
            z.start_file("OEBPS/images/cover.jpg", deflate).unwrap();
            z.write_all(b"OLDCOVER").unwrap();
            z.start_file("OEBPS/text.xhtml", deflate).unwrap();
            z.write_all(b"<html/>").unwrap();
            z.finish().unwrap();
        }
        let notes = patch_epub(&src, &dst, &meta(), Some(&cover)).unwrap();
        assert!(notes.is_empty(), "{:?}", notes);
        let mut out = ZipArchive::new(File::open(&dst).unwrap()).unwrap();
        assert_eq!(out.by_index(0).unwrap().name().unwrap(), "mimetype");
        let mut opf = String::new();
        out.by_name("OEBPS/content.opf").unwrap().read_to_string(&mut opf).unwrap();
        assert!(opf.contains("New Title") && !opf.contains("Old Title"));
        let mut cov = Vec::new();
        out.by_name("OEBPS/images/cover.jpg").unwrap().read_to_end(&mut cov).unwrap();
        assert_eq!(cov, b"NEWCOVER");
        let mut text = String::new();
        out.by_name("OEBPS/text.xhtml").unwrap().read_to_string(&mut text).unwrap();
        assert_eq!(text, "<html/>");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_svg_cover_page_is_resized_to_the_new_cover() {
        let page = r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="100%" height="100%" viewBox="0 0 600 800" preserveAspectRatio="none"><image width="600" height="800" xlink:href="cover.jpeg"/></svg>"#;
        let out = resize_svg_cover(page, "cover.jpeg", 1000, 1500).unwrap();
        assert_eq!(
            out,
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="100%" height="100%" viewBox="0 0 1000 1500" preserveAspectRatio="none"><image width="1000" height="1500" xlink:href="cover.jpeg"/></svg>"#
        );
        // A page with some other picture is left alone.
        assert!(resize_svg_cover(page, "other.jpg", 1000, 1500).is_none());
    }

    #[test]
    fn a_png_cover_gets_a_png_replacement() {
        let dir = std::env::temp_dir().join(format!("pandora-cover-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let jpg = dir.join("cover.jpg");
        image::DynamicImage::ImageRgb8(image::RgbImage::new(4, 6))
            .save_with_format(&jpg, image::ImageFormat::Jpeg)
            .unwrap();
        let (bytes, size) = cover_bytes(&jpg, "image/png").unwrap();
        assert!(bytes.starts_with(b"\x89PNG"));
        assert_eq!(size, Some((4, 6)));
        assert!(cover_bytes(&jpg, "image/tiff").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
