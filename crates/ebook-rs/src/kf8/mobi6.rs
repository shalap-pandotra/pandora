//! Old-style MOBI (MOBI6, the format before KF8) reader. (Pandora)
//!
//! A MOBI6 book is one long run of early HTML with Mobipocket's own conventions: pages end at
//! `<mbp:pagebreak>`, links point at byte offsets (`filepos`) instead of ids, and pictures name
//! their record (`recindex`) instead of a file. This rebuilds it as ordinary XHTML pages: the text
//! is split at the page breaks, an anchor is put at every byte offset something points to, links
//! and pictures are rewritten to real paths, and the HTML is parsed (as a browser would) and
//! written out again as well-formed XHTML.
//!
//! Follows foliate-js's `MOBI6` class (MIT licence, https://github.com/johnfactotum/foliate-js).

use super::*;
use dom_query::{Document, NodeRef};
use regex::bytes::Regex as BytesRegex;

static PAGEBREAK_RE: LazyLock<BytesRegex> =
    LazyLock::new(|| BytesRegex::new(r"(?i)<\s*(?:mbp:)?pagebreak[^>]*>").unwrap());
static FILEPOS_RE: LazyLock<BytesRegex> = LazyLock::new(|| {
    BytesRegex::new(r#"(?i)<[^<>]+?\sfilepos\s*=\s*['"]?0*(\d+)[^<>]*>"#).unwrap()
});

/// The default look MOBI6 books were made for. They have no stylesheets of their own; a
/// blockquote was the only way to indent, and Kindles gave it just a small margin.
const MOBI6_STYLE: &str = "blockquote { margin: 0 0 0 1em; }";

/// Elements written as `<x/>` in XHTML.
const VOID: [&str; 14] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

pub(crate) fn read_mobi6(input: Kf8Input) -> Result<Kf8Content, String> {
    let recs = Records {
        bytes: input.bytes,
        offsets: input.record_offsets,
        start: input.start,
    };
    let rec0 = recs.rel(0).ok_or("record 0 missing")?;
    if rec0.get(16..20) != Some(b"MOBI") {
        return Err("missing MOBI header".into());
    }
    let compression = be16(rec0, 0).ok_or("short header")?;
    let num_text = be16(rec0, 8).ok_or("short header")? as usize;
    let encoding = be32(rec0, 28).ok_or("short header")?;
    let header_len = be32(rec0, 20).ok_or("short header")? as usize;
    let trailing_flags = if header_len >= 228 {
        be32(rec0, 240).unwrap_or(0)
    } else {
        0
    };
    let ncx_idx = if header_len >= 232 {
        be32(rec0, 244).unwrap_or(u32::MAX)
    } else {
        u32::MAX
    };
    let text = decompress_text(&recs, rec0, compression, num_text, trailing_flags)?;
    if text.is_empty() {
        return Err("the book has no text".into());
    }

    // Pages: the text between page breaks, with the breaks themselves left out.
    let mut pages: Vec<(usize, usize)> = Vec::new();
    let mut at = 0;
    for m in PAGEBREAK_RE.find_iter(&text) {
        pages.push((at, m.start()));
        at = m.end();
    }
    pages.push((at, text.len()));
    // A page that is only whitespace (a break right after a break) is dropped.
    let blank = |(s, e): &(usize, usize)| text[*s..*e].iter().all(u8::is_ascii_whitespace);
    if pages.iter().any(|p| !blank(p)) {
        pages.retain(|p| !blank(p));
    }
    let page_of = |pos: usize| -> usize {
        pages
            .iter()
            .position(|&(_, e)| pos < e)
            .unwrap_or(pages.len() - 1)
    };

    // Every byte offset something points at: links, the guide, and the table of contents.
    let ncx = if ncx_idx != u32::MAX {
        read_index(&recs, ncx_idx as usize).ok()
    } else {
        None
    };
    let mut targets: Vec<usize> = FILEPOS_RE
        .captures_iter(&text)
        .filter_map(|c| std::str::from_utf8(&c[1]).ok()?.parse().ok())
        .collect();
    if let Some(ncx) = &ncx {
        targets.extend(
            ncx.table
                .iter()
                .filter_map(|e| e.tag(1, 0))
                .map(|v| v as usize),
        );
    }
    targets.sort_unstable();
    targets.dedup();

    let href = |pos: usize| format!("{}#filepos{pos}", section_name(page_of(pos)));

    let mut reader = Reader {
        recs,
        text: Vec::new(),
        encoding,
        fdst: Vec::new(),
        resource_start: input.resource_start,
        frag_at: AHashMap::new(),
        archive: EpubArchive::empty(),
        written: AHashMap::new(),
        written_flows: AHashMap::new(),
    };

    let mut sections = Vec::with_capacity(pages.len());
    for (i, &(start, end)) in pages.iter().enumerate() {
        // Anchors go in as bytes, before decoding, because `filepos` counts bytes. An offset that
        // falls inside a tag gets its anchor just before that tag.
        let mut raw = Vec::with_capacity(end - start + 64);
        let mut from = start;
        let first = targets.partition_point(|&t| t < start);
        for &pos in targets[first..].iter().take_while(|&&t| t < end) {
            let at = tag_start(&text, start, pos).max(from);
            raw.extend_from_slice(&text[from..at]);
            raw.extend_from_slice(format!("<a id=\"filepos{pos}\"></a>").as_bytes());
            from = at;
        }
        // The last page also takes anchors that point past the end of the text.
        if i == pages.len() - 1 {
            for &pos in targets.iter().filter(|&&t| t >= end) {
                raw.extend_from_slice(&text[from..end]);
                raw.extend_from_slice(format!("<a id=\"filepos{pos}\"></a>").as_bytes());
                from = end;
            }
        }
        raw.extend_from_slice(&text[from..end]);
        let html = decode(&raw, encoding);
        let body = rewrite(&html, &href, &mut reader);
        sections.push((section_path(i), page(&body), true));
    }

    let toc = match &ncx {
        Some(ncx) => build_mobi6_toc(ncx, &href),
        None => Vec::new(),
    };

    let cover_href = input.cover_offset.and_then(|off| reader.resource(off + 1));
    if let Some(cover) = &cover_href {
        add_cover_page(&mut sections, cover);
    }

    Ok(Kf8Content {
        sections,
        toc,
        archive: reader.archive,
        cover_href,
    })
}

/// Where an anchor for byte `pos` can go without landing inside a tag: `pos` itself, or the start
/// of the tag `pos` is in.
fn tag_start(text: &[u8], floor: usize, pos: usize) -> usize {
    let before = &text[floor..pos];
    match (
        before.iter().rposition(|&b| b == b'<'),
        before.iter().rposition(|&b| b == b'>'),
    ) {
        (Some(lt), Some(gt)) if lt > gt => floor + lt,
        (Some(lt), None) => floor + lt,
        _ => pos,
    }
}

/// Parses one page's HTML as a browser would and gives back its body as well-formed XHTML, with
/// `filepos` links and `recindex` pictures pointed at real files.
fn rewrite(html: &str, href: &dyn Fn(usize) -> String, reader: &mut Reader) -> String {
    let doc = Document::from(html);
    // The guide (a list of landmarks) is data, not text.
    for node in doc.select("guide").nodes() {
        node.remove_from_parent();
    }
    for node in doc.select("script").nodes() {
        node.remove_from_parent();
    }

    for node in doc.select("[filepos]").nodes() {
        let pos = node.attr("filepos").and_then(|v| {
            v.trim()
                .trim_start_matches('0')
                .parse::<usize>()
                .ok()
                .or(Some(0))
        });
        node.remove_attr("filepos");
        if let (Some(pos), true) = (pos, node.node_name().as_deref() == Some("a")) {
            node.set_attr("href", &href(pos));
        }
    }

    for node in doc.select("img").nodes() {
        let rec = ["recindex", "hirecindex", "lorecindex"]
            .iter()
            .find_map(|a| node.attr(a))
            .and_then(|v| v.trim().parse::<u32>().ok());
        node.remove_attrs(&["recindex", "hirecindex", "lorecindex"]);
        match rec.and_then(|n| reader.resource(n)) {
            Some(path) => {
                let src = format!("../{}", path.strip_prefix("OEBPS/").unwrap_or(&path));
                node.set_attr("src", &src);
            }
            None if node.attr("src").is_none() => node.remove_from_parent(),
            None => {}
        }
    }

    let mut out = String::with_capacity(html.len() + html.len() / 8);
    if let Some(body) = doc.select("body").nodes().first() {
        for child in body.children_it(false) {
            write_node(&child, &mut out);
        }
    }
    out
}

/// A whole XHTML page around a rewritten body.
fn page(body: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
         <html xmlns=\"http://www.w3.org/1999/xhtml\">\n\
         <head><title></title><style>{MOBI6_STYLE}</style></head>\n\
         <body>{body}</body>\n\
         </html>\n"
    )
}

fn xml_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
}

/// Writes a node as XHTML. Elements whose names XML cannot carry (Mobipocket's `mbp:` tags among
/// them) are left out but keep their contents.
fn write_node(node: &NodeRef, out: &mut String) {
    if node.is_text() {
        escape_into(&node.text(), false, out);
        return;
    }
    if !node.is_element() {
        return;
    }
    let name = node
        .node_name()
        .map(|n| n.to_ascii_lowercase())
        .unwrap_or_default();
    if !xml_name(&name) {
        for child in node.children_it(false) {
            write_node(&child, out);
        }
        return;
    }
    out.push('<');
    out.push_str(&name);
    let mut seen: Vec<String> = Vec::new();
    for a in node.attrs() {
        let attr = a.name.local.as_ref().to_ascii_lowercase();
        if !xml_name(&attr) || attr == "xmlns" || seen.contains(&attr) {
            continue;
        }
        out.push(' ');
        out.push_str(&attr);
        out.push_str("=\"");
        escape_into(&a.value, true, out);
        out.push('"');
        seen.push(attr);
    }
    if VOID.contains(&name.as_str()) {
        out.push_str("/>");
        return;
    }
    out.push('>');
    for child in node.children_it(false) {
        write_node(&child, out);
    }
    out.push_str("</");
    out.push_str(&name);
    out.push('>');
}

fn escape_into(s: &str, attr: bool, out: &mut String) {
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' if attr => out.push_str("&quot;"),
            // Characters XML does not allow at all.
            c if (c as u32) < 0x20 && !matches!(c, '\t' | '\n' | '\r') => {}
            '\u{fffe}' | '\u{ffff}' => {}
            c => out.push(c),
        }
    }
}

/// The table of contents from a MOBI6 NCX index: each entry has its byte offset (tag 1), label
/// (tag 3), depth (tag 4) and parent (tag 21).
fn build_mobi6_toc(ncx: &IndexData, href: &dyn Fn(usize) -> String) -> Vec<NavPoint> {
    struct Item {
        label: String,
        href: String,
        level: Option<u32>,
        parent: Option<u32>,
    }
    let items: Vec<Item> = ncx
        .table
        .iter()
        .map(|e| Item {
            label: e
                .tag(3, 0)
                .and_then(|o| ncx.cncx.get(&o))
                .map(|s| unescape(s).trim().to_string())
                .unwrap_or_default(),
            href: e
                .tag(1, 0)
                .map(|pos| format!("{TEXT_DIR}/{}", href(pos as usize)))
                .unwrap_or_default(),
            level: e.tag(4, 0),
            parent: e.tag(21, 0),
        })
        .collect();

    fn build(items: &[Item], i: usize, depth: usize) -> NavPoint {
        let it = &items[i];
        let subitems = if depth < 32 {
            items
                .iter()
                .enumerate()
                .filter(|(_, c)| c.parent == Some(i as u32))
                .map(|(ci, _)| build(items, ci, depth + 1))
                .collect()
        } else {
            Vec::new()
        };
        NavPoint {
            id: format!("toc_{i}"),
            label: it.label.clone(),
            href: it.href.clone(),
            full_path: it.href.split('#').next().unwrap_or("").to_string(),
            subitems,
        }
    }

    items
        .iter()
        .enumerate()
        .filter(|(_, it)| !it.href.is_empty())
        .filter(|(_, it)| it.level.unwrap_or(0) == 0 || it.parent.is_none())
        .map(|(i, _)| build(&items, i, 0))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_reader() -> Reader<'static> {
        Reader {
            recs: Records {
                bytes: &[],
                offsets: &[],
                start: 0,
            },
            text: Vec::new(),
            encoding: 65001,
            fdst: Vec::new(),
            resource_start: 0,
            frag_at: AHashMap::new(),
            archive: EpubArchive::empty(),
            written: AHashMap::new(),
            written_flows: AHashMap::new(),
        }
    }

    #[test]
    fn mobi_html_comes_out_as_xhtml_with_real_links() {
        let html = r#"<p>One<br>two &amp; <a filepos=000123 >three</a><mbp:nu>four</mbp:nu><img recindex="00009"></p><hr>"#;
        let out = rewrite(
            html,
            &|pos| format!("part0001.xhtml#filepos{pos}"),
            &mut empty_reader(),
        );
        assert_eq!(
            out,
            r#"<p>One<br/>two &amp; <a href="part0001.xhtml#filepos123">three</a>four</p><hr/>"#
        );
        assert!(roxmltree::Document::parse(&page(&out)).is_ok());
    }

    #[test]
    fn anchors_never_land_inside_a_tag() {
        let text = b"<p>ab</p><p class=\"x\">cd</p>";
        assert_eq!(tag_start(text, 0, 3), 3);
        assert_eq!(tag_start(text, 0, 12), 9);
    }

    #[test]
    fn unclosed_and_stray_tags_are_repaired() {
        let out = rewrite(
            "<p><b>bold<i>both</b> plain</p></div><p>next",
            &|_| String::new(),
            &mut empty_reader(),
        );
        assert!(roxmltree::Document::parse(&page(&out)).is_ok(), "{out}");
        assert!(out.contains("next"));
    }
}
