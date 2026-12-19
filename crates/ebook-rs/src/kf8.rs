//! KF8 (AZW3, and the KF8 half of joint MOBI files) reader.
//!
//! KF8 does not store the book's XHTML files whole. Each file is split into a "skeleton" (the
//! outer `<html>`, `<head>` and empty `<body>`) and a set of "fragments" (the actual content),
//! and two index tables say where each fragment has to be inserted back into its skeleton.
//! Stylesheets and SVGs live in separate "flows", and images and fonts in resource records.
//! Links between all of these use internal `kindle:` URIs.
//!
//! This module rebuilds the original files from those tables and rewrites every `kindle:` link
//! into a normal relative path, so the rest of the crate sees an ordinary set of XHTML files,
//! stylesheets, images and fonts.
//!
//! The reassembly and index parsing follow foliate-js's `mobi.js` (MIT licence,
//! https://github.com/johnfactotum/foliate-js), ported to Rust.

use crate::archive::EpubArchive;
use crate::nav::NavPoint;
use ahash::{AHashMap, AHashSet};
use regex::Regex;
use std::sync::LazyLock;

/// Result of reading a KF8 book.
mod mobi6;
pub(crate) use mobi6::read_mobi6;

pub(crate) struct Kf8Content {
    /// `(full_path, xhtml, linear)` for each rebuilt file, in reading order.
    pub sections: Vec<(String, String, bool)>,
    /// Table of contents from the book's NCX index (empty if it has none).
    pub toc: Vec<NavPoint>,
    /// Images, fonts and stylesheets, at their `OEBPS/...` paths.
    pub archive: EpubArchive,
    /// Archive path of the cover image, if the book names one.
    pub cover_href: Option<String>,
}

/// Where everything lives once rebuilt. Every folder is one level under `OEBPS/`, so a file in
/// any of them reaches the others with `../<folder>/<name>`.
const TEXT_DIR: &str = "OEBPS/text";

fn section_name(i: usize) -> String {
    format!("part{i:04}.xhtml")
}

fn section_path(i: usize) -> String {
    format!("{TEXT_DIR}/{}", section_name(i))
}

// ---- Byte helpers -----------------------------------------------------------------------------

fn be32(b: &[u8], o: usize) -> Option<u32> {
    b.get(o..o.checked_add(4)?)
        .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

fn be16(b: &[u8], o: usize) -> Option<u16> {
    b.get(o..o.checked_add(2)?)
        .map(|s| u16::from_be_bytes([s[0], s[1]]))
}

/// Forward variable-length integer as used in INDX and CNCX records: big-endian 7-bit groups,
/// the last byte marked by its high bit. Returns `(value, bytes_read)`; always reads at least
/// one byte so callers cannot loop forever.
fn varlen(data: &[u8], i: usize) -> (u32, usize) {
    let mut value: u32 = 0;
    let mut len = 0;
    for &b in data.iter().skip(i).take(4) {
        value = (value << 7) | u32::from(b & 0x7F);
        len += 1;
        if b & 0x80 != 0 {
            break;
        }
    }
    (value, len.max(1))
}

fn decode(bytes: &[u8], encoding: u32) -> String {
    if encoding == 1252 {
        encoding_rs::WINDOWS_1252.decode(bytes).0.into_owned()
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

// ---- PDB records ------------------------------------------------------------------------------

struct Records<'a> {
    bytes: &'a [u8],
    offsets: &'a [usize],
    /// Index of the KF8 record 0 (0 for a plain AZW3, the boundary for a joint MOBI).
    start: usize,
}

impl<'a> Records<'a> {
    /// Record by absolute index.
    fn abs(&self, i: usize) -> Option<&'a [u8]> {
        let s = *self.offsets.get(i)?;
        let e = self.offsets.get(i + 1).copied().unwrap_or(self.bytes.len());
        if s <= e && e <= self.bytes.len() {
            Some(&self.bytes[s..e])
        } else {
            None
        }
    }

    /// Record by index relative to the KF8 record 0.
    fn rel(&self, i: usize) -> Option<&'a [u8]> {
        self.abs(self.start.checked_add(i)?)
    }
}

// ---- INDX tables ------------------------------------------------------------------------------

struct IndexEntry {
    name: Vec<u8>,
    tags: AHashMap<u8, Vec<u32>>,
}

impl IndexEntry {
    fn tag(&self, tag: u8, i: usize) -> Option<u32> {
        self.tags.get(&tag).and_then(|v| v.get(i)).copied()
    }
}

struct IndexData {
    table: Vec<IndexEntry>,
    cncx: AHashMap<u32, String>,
}

/// Read an INDX index (skeleton, fragment, NCX or guide table) starting at relative record
/// `idx`. Port of foliate-js `getIndexData`.
fn read_index(recs: &Records, idx: usize) -> Result<IndexData, String> {
    let indx = recs.rel(idx).ok_or("INDX record missing")?;
    if indx.get(0..4) != Some(b"INDX") {
        return Err("invalid INDX record".into());
    }
    let header_len = be32(indx, 4).ok_or("short INDX")? as usize;
    let num_records = be32(indx, 24).ok_or("short INDX")? as usize;
    let encoding = be32(indx, 28).ok_or("short INDX")?;
    let num_cncx = be32(indx, 52).ok_or("short INDX")? as usize;

    let tagx = indx.get(header_len..).ok_or("TAGX missing")?;
    if tagx.get(0..4) != Some(b"TAGX") {
        return Err("invalid TAGX section".into());
    }
    let tagx_len = be32(tagx, 4).ok_or("short TAGX")? as usize;
    let num_control_bytes = be32(tagx, 8).ok_or("short TAGX")? as usize;
    let num_tags = tagx_len.saturating_sub(12) / 4;
    let mut tag_table = Vec::with_capacity(num_tags);
    for i in 0..num_tags {
        let t = tagx.get(12 + i * 4..16 + i * 4).ok_or("short TAGX")?;
        tag_table.push((t[0], t[1] as usize, t[2], t[3]));
    }

    let mut cncx = AHashMap::new();
    let mut cncx_base: u32 = 0;
    for i in 0..num_cncx {
        let rec = recs
            .rel(idx + num_records + i + 1)
            .ok_or("CNCX record missing")?;
        let mut pos = 0;
        while pos < rec.len() {
            let at = pos;
            let (len, n) = varlen(rec, pos);
            pos += n;
            let end = (pos + len as usize).min(rec.len());
            cncx.insert(cncx_base + at as u32, decode(&rec[pos..end], encoding));
            pos = end;
        }
        cncx_base += 0x10000;
    }

    let mut table = Vec::new();
    for i in 0..num_records {
        let rec = recs.rel(idx + 1 + i).ok_or("INDX data record missing")?;
        if rec.get(0..4) != Some(b"INDX") {
            return Err("invalid INDX data record".into());
        }
        let idxt = be32(rec, 20).ok_or("short INDX")? as usize;
        let count = be32(rec, 24).ok_or("short INDX")? as usize;
        for j in 0..count {
            let offset = be16(rec, idxt + 4 + 2 * j).ok_or("short IDXT")? as usize;
            let name_len = *rec.get(offset).ok_or("bad IDXT offset")? as usize;
            let name = rec
                .get(offset + 1..offset + 1 + name_len)
                .ok_or("bad entry name")?
                .to_vec();
            let start = offset + 1 + name_len;
            let mut control_index = 0;
            let mut pos = start + num_control_bytes;

            // (tag, value_count, value_bytes, values_per_entry)
            let mut found: Vec<(u8, Option<u32>, Option<u32>, usize)> = Vec::new();
            for &(tag, per, mask, end) in &tag_table {
                if end & 1 != 0 {
                    control_index += 1;
                    continue;
                }
                let control = *rec.get(start + control_index).ok_or("short entry")?;
                let value = control & mask;
                if value == mask {
                    if mask.count_ones() > 1 {
                        let (v, n) = varlen(rec, pos);
                        found.push((tag, None, Some(v), per));
                        pos += n;
                    } else {
                        found.push((tag, Some(1), None, per));
                    }
                } else if mask != 0 {
                    found.push((
                        tag,
                        Some(u32::from(value >> mask.trailing_zeros())),
                        None,
                        per,
                    ));
                }
            }

            let mut tags = AHashMap::new();
            for (tag, count, bytes, per) in found {
                let mut values = Vec::new();
                if let Some(count) = count {
                    for _ in 0..(count as usize).saturating_mul(per).min(4096) {
                        let (v, n) = varlen(rec, pos);
                        values.push(v);
                        pos += n;
                    }
                } else if let Some(bytes) = bytes {
                    let mut read = 0u32;
                    while read < bytes && pos < rec.len() {
                        let (v, n) = varlen(rec, pos);
                        values.push(v);
                        pos += n;
                        read += n as u32;
                    }
                }
                tags.insert(tag, values);
            }
            table.push(IndexEntry { name, tags });
        }
    }
    Ok(IndexData { table, cncx })
}

/// All of a book's text records, decompressed and joined. Amazon's own tools compress with
/// HUFF/CDIC; calibre and most others with PalmDOC.
fn decompress_text(
    recs: &Records,
    rec0: &[u8],
    compression: u16,
    num_text: usize,
    trailing_flags: u32,
) -> Result<Vec<u8>, String> {
    let mut huff = if compression == 17480 {
        let first = be32(rec0, 112).ok_or("short header")? as usize;
        let count = be32(rec0, 116).ok_or("short header")? as usize;
        Some(HuffCdic::read(recs, first, count)?)
    } else {
        None
    };
    let mut text = Vec::new();
    for i in 1..=num_text {
        let rec = recs.rel(i).ok_or("text record missing")?;
        let trim = if trailing_flags != 0 {
            crate::mobi::trailing_data_size(rec, trailing_flags)
        } else {
            0
        };
        let payload = &rec[..rec.len().saturating_sub(trim)];
        match compression {
            1 => text.extend_from_slice(payload),
            2 => text.extend_from_slice(&crate::mobi::decompress_palmdoc(payload)),
            17480 => match huff.as_mut() {
                Some(h) => text.extend_from_slice(&h.decompress(payload, 0)?),
                None => return Err("HUFF/CDIC tables missing".into()),
            },
            _ => return Err("unknown compression".into()),
        }
    }
    Ok(text)
}

/// Amazon's books keep the cover out of the pages (a Kindle shows it on its own), so a reader
/// that shows only the pages never shows it. As calibre's viewer does, a book whose cover no
/// page shows gets a cover page first.
fn add_cover_page(sections: &mut Vec<(String, String, bool)>, cover: &str) {
    let file = cover.rsplit('/').next().unwrap_or(cover);
    if !sections.iter().any(|(_, html, _)| html.contains(file)) {
        sections.insert(
            0,
            (format!("{TEXT_DIR}/cover.xhtml"), cover_page(cover), true),
        );
    }
}

// ---- HUFF/CDIC ------------------------------------------------------------------------------

/// The Huffman decoder Amazon's tools use for book text: a HUFF record with two code tables and
/// CDIC records holding the dictionary of phrases the codes stand for. A phrase can itself be
/// compressed; it is decompressed the first time it is used and kept that way. Port of foliate-js
/// `huffcdic`.
struct HuffCdic {
    /// By the first byte of the bits: (whole code found, code length, value).
    table1: Vec<(bool, u32, u32)>,
    /// By code length (1 to 32): (lowest code of that length, value).
    table2: Vec<(u32, u32)>,
    /// Each phrase, and whether it is plain already.
    dictionary: Vec<(Vec<u8>, bool)>,
}

impl HuffCdic {
    fn read(recs: &Records, first: usize, count: usize) -> Result<Self, String> {
        let huff = recs.rel(first).ok_or("HUFF record missing")?;
        if huff.get(0..4) != Some(b"HUFF") {
            return Err("invalid HUFF record".into());
        }
        let offset1 = be32(huff, 8).ok_or("short HUFF record")? as usize;
        let offset2 = be32(huff, 12).ok_or("short HUFF record")? as usize;
        let mut table1 = Vec::with_capacity(256);
        for i in 0..256 {
            let x = be32(huff, offset1 + i * 4).ok_or("short HUFF table")?;
            table1.push((x & 0x80 != 0, x & 0x1f, x >> 8));
        }
        let mut table2 = vec![(0, 0)];
        for i in 0..32 {
            let at = offset2 + i * 8;
            table2.push((
                be32(huff, at).ok_or("short HUFF table")?,
                be32(huff, at + 4).ok_or("short HUFF table")?,
            ));
        }

        let mut dictionary: Vec<(Vec<u8>, bool)> = Vec::new();
        for i in 1..count {
            let rec = recs.rel(first + i).ok_or("CDIC record missing")?;
            if rec.get(0..4) != Some(b"CDIC") {
                return Err("invalid CDIC record".into());
            }
            let header_len = be32(rec, 4).ok_or("short CDIC record")? as usize;
            let total = be32(rec, 8).ok_or("short CDIC record")? as usize;
            let code_len = be32(rec, 12).ok_or("short CDIC record")?;
            // `total` counts entries across all CDIC records; this one holds at most 2^code_len.
            let n = (1usize << code_len.min(20)).min(total.saturating_sub(dictionary.len()));
            let buf = rec.get(header_len..).ok_or("short CDIC record")?;
            for j in 0..n {
                let off = be16(buf, j * 2).ok_or("short CDIC index")? as usize;
                let x = be16(buf, off).ok_or("bad CDIC entry")?;
                let len = (x & 0x7fff) as usize;
                let phrase = buf.get(off + 2..off + 2 + len).ok_or("bad CDIC entry")?;
                dictionary.push((phrase.to_vec(), x & 0x8000 != 0));
            }
        }
        Ok(Self {
            table1,
            table2,
            dictionary,
        })
    }

    /// 32 bits starting `from` bits into `data`, reading zeros past its end.
    fn bits32(data: &[u8], from: usize) -> u32 {
        let mut v: u64 = 0;
        for i in (from >> 3)..=((from + 32) >> 3) {
            v = (v << 8) | u64::from(data.get(i).copied().unwrap_or(0));
        }
        ((v >> (8 - ((from + 32) & 7))) & 0xffff_ffff) as u32
    }

    fn decompress(&mut self, data: &[u8], depth: u32) -> Result<Vec<u8>, String> {
        if depth > 32 {
            return Err("HUFF/CDIC phrases nested too deeply".into());
        }
        let mut out = Vec::with_capacity(data.len() * 3);
        let bit_len = data.len() * 8;
        let mut i = 0;
        while i < bit_len {
            let bits = Self::bits32(data, i);
            let (found, mut code_len, mut value) = self.table1[(bits >> 24) as usize];
            if !found {
                while code_len < 32
                    && ((u64::from(bits) >> (32 - code_len)) as u32)
                        < self.table2[code_len as usize].0
                {
                    code_len += 1;
                }
                value = self.table2[code_len as usize].1;
            }
            if code_len == 0 || code_len > 32 {
                return Err("bad HUFF code".into());
            }
            i += code_len as usize;
            if i > bit_len {
                break;
            }
            let code = value.wrapping_sub((u64::from(bits) >> (32 - code_len)) as u32) as usize;
            let (phrase, plain) = self
                .dictionary
                .get(code)
                .cloned()
                .ok_or("HUFF code outside the dictionary")?;
            if plain {
                out.extend_from_slice(&phrase);
            } else {
                let phrase = self.decompress(&phrase, depth + 1)?;
                out.extend_from_slice(&phrase);
                self.dictionary[code] = (phrase, true);
            }
        }
        Ok(out)
    }
}

// ---- kindle: URIs -----------------------------------------------------------------------------

static RESOURCE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"kindle:(flow|embed):([0-9A-Va-v]+)(?:\?mime=([\w/+.\-]+))?").unwrap()
});
static POS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"kindle:pos:fid:([0-9A-Va-v]+):off:([0-9A-Va-v]+)").unwrap());
static SVG_IMG_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"<img\b[^>]*?\bsrc\s*=\s*["']kindle:flow:([0-9A-Va-v]+)\?mime=image/svg\+xml["'][^>]*>"#,
    )
    .unwrap()
});
static TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[A-Za-z][^<>]*>").unwrap());
static AID_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"\s+aid\s*=\s*["']([^"']*)["']"#).unwrap());
static ID_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"\sid\s*=\s*["']([^"']*)["']"#).unwrap());
static SRCSET_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"\s+srcset\s*=\s*("[^"]*"|'[^']*')"#).unwrap());
static ANCHOR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)\s(id|name|aid)\s*=\s*["']([^"']*)["']"#).unwrap());
static XML_DECL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)^\s*<\?xml[^>]*\?>\s*(<!DOCTYPE[^>]*>\s*)?").unwrap());

fn base32(s: &str) -> Option<u32> {
    u32::from_str_radix(s, 32).ok()
}

/// What a `kindle:pos` link points at inside its target file.
#[derive(Clone)]
enum Anchor {
    Id(String),
    Name(String),
    Aid(String),
}

// ---- The reader -------------------------------------------------------------------------------

struct Skel {
    num_frag: usize,
    offset: usize,
    length: usize,
}

struct Frag {
    insert_offset: usize,
    fid: u32,
    offset: usize,
    length: usize,
}

struct Reader<'a> {
    recs: Records<'a>,
    /// The whole decompressed text: every file, then the CSS/SVG flows.
    text: Vec<u8>,
    encoding: u32,
    /// `(start, end)` of each flow in `text`; flow 0 is the XHTML.
    fdst: Vec<(usize, usize)>,
    /// Absolute record index of resource 0 (`kindle:embed:0001` is resource 0).
    resource_start: usize,
    /// fid -> (section index, absolute start of that fragment's bytes in `text`, length)
    frag_at: AHashMap<u32, (usize, usize, usize)>,
    archive: EpubArchive,
    /// Resource numbers (1-based, as in `kindle:embed`) already written, with their paths.
    written: AHashMap<u32, String>,
    written_flows: AHashMap<u32, String>,
}

/// Inputs from the MOBI container parser.
pub(crate) struct Kf8Input<'a> {
    pub bytes: &'a [u8],
    pub record_offsets: &'a [usize],
    /// Absolute index of the KF8 record 0.
    pub start: usize,
    /// Absolute index of the first resource record.
    pub resource_start: usize,
    /// EXTH 201: cover, as a 0-based resource index.
    pub cover_offset: Option<u32>,
}

pub(crate) fn read(input: Kf8Input) -> Result<Kf8Content, String> {
    let recs = Records {
        bytes: input.bytes,
        offsets: input.record_offsets,
        start: input.start,
    };
    let rec0 = recs.rel(0).ok_or("KF8 record 0 missing")?;
    if rec0.get(16..20) != Some(b"MOBI") {
        return Err("missing KF8 MOBI header".into());
    }
    let compression = be16(rec0, 0).ok_or("short header")?;
    let num_text = be16(rec0, 8).ok_or("short header")? as usize;
    let encoding = be32(rec0, 28).ok_or("short header")?;
    let version = be32(rec0, 36).ok_or("short header")?;
    if version < 8 {
        return Err("not a KF8 header".into());
    }
    let header_len = be32(rec0, 20).ok_or("short header")? as usize;
    let trailing_flags = if header_len >= 228 {
        be32(rec0, 240).unwrap_or(0)
    } else {
        0
    };
    let fdst_idx = be32(rec0, 192).ok_or("short header")?;
    let ncx_idx = be32(rec0, 244).unwrap_or(u32::MAX);
    let frag_idx = be32(rec0, 248).ok_or("short header")?;
    let skel_idx = be32(rec0, 252).ok_or("short header")?;
    if frag_idx == u32::MAX || skel_idx == u32::MAX {
        return Err("KF8 book has no skeleton/fragment index".into());
    }

    let text = decompress_text(&recs, rec0, compression, num_text, trailing_flags)?;

    // Flow table. Without one, the whole text is flow 0.
    let mut fdst = Vec::new();
    if fdst_idx != u32::MAX
        && let Some(rec) = recs.rel(fdst_idx as usize)
        && rec.get(0..4) == Some(b"FDST")
    {
        let n = be32(rec, 8).unwrap_or(0) as usize;
        for i in 0..n {
            if let (Some(s), Some(e)) = (be32(rec, 12 + i * 8), be32(rec, 16 + i * 8)) {
                fdst.push((s as usize, e as usize));
            }
        }
    }
    if fdst.is_empty() {
        fdst.push((0, text.len()));
    }

    let mut reader = Reader {
        recs,
        text,
        encoding,
        fdst,
        resource_start: input.resource_start,
        frag_at: AHashMap::new(),
        archive: EpubArchive::empty(),
        written: AHashMap::new(),
        written_flows: AHashMap::new(),
    };

    let raw_sections = reader.reassemble(skel_idx as usize, frag_idx as usize)?;

    // Every kindle:pos target, from the files and the TOC, resolved to (file, anchor).
    let ncx = if ncx_idx != u32::MAX {
        read_index(&reader.recs, ncx_idx as usize).ok()
    } else {
        None
    };
    let mut targets: AHashMap<(u32, u32), (usize, Option<Anchor>)> = AHashMap::new();
    let mut want = |fid: u32, off: u32, reader: &Reader| {
        targets
            .entry((fid, off))
            .or_insert_with(|| reader.resolve(fid, off).unwrap_or((0, None)));
    };
    for (html, _) in &raw_sections {
        for c in POS_RE.captures_iter(html) {
            if let (Some(fid), Some(off)) = (base32(&c[1]), base32(&c[2])) {
                want(fid, off, &reader);
            }
        }
    }
    if let Some(ncx) = &ncx {
        for e in &ncx.table {
            if let (Some(fid), Some(off)) = (e.tag(6, 0), e.tag(6, 1)) {
                want(fid, off, &reader);
            }
        }
    }

    // Kindle's `aid` attributes are dropped, except where a link targets one: those become ids.
    let promote: AHashSet<String> = targets
        .values()
        .filter_map(|(_, a)| match a {
            Some(Anchor::Aid(v)) => Some(v.clone()),
            _ => None,
        })
        .collect();
    // aid -> the id that the element ends up with
    let mut aid_ids: AHashMap<String, String> = AHashMap::new();

    let mut cleaned = Vec::with_capacity(raw_sections.len());
    for (html, linear) in raw_sections {
        let html = clean_tags(&html, &promote, &mut aid_ids);
        cleaned.push((html, linear));
    }

    let href_for = |(sec, anchor): &(usize, Option<Anchor>)| -> String {
        let file = section_name(*sec);
        match anchor {
            Some(Anchor::Id(v)) | Some(Anchor::Name(v)) => format!("{file}#{v}"),
            Some(Anchor::Aid(v)) => match aid_ids.get(v) {
                Some(id) => format!("{file}#{id}"),
                None => file,
            },
            None => file,
        }
    };

    let mut sections = Vec::with_capacity(cleaned.len());
    for (i, (html, linear)) in cleaned.into_iter().enumerate() {
        let html = POS_RE
            .replace_all(&html, |c: &regex::Captures| {
                match (base32(&c[1]), base32(&c[2])) {
                    (Some(fid), Some(off)) => targets
                        .get(&(fid, off))
                        .map(&href_for)
                        .unwrap_or_else(|| c[0].to_string()),
                    _ => c[0].to_string(),
                }
            })
            .into_owned();
        let html = reader.inline_svg_flows(&html);
        let html = reader.replace_resources(&html);
        sections.push((section_path(i), html, linear));
    }

    let toc = match &ncx {
        Some(ncx) => build_toc(ncx, &targets, &href_for),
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

impl Reader<'_> {
    /// Rebuild each file from its skeleton and fragments. Returns `(xhtml, linear)` per file.
    fn reassemble(
        &mut self,
        skel_idx: usize,
        frag_idx: usize,
    ) -> Result<Vec<(String, bool)>, String> {
        let skel_data = read_index(&self.recs, skel_idx)?;
        let frag_data = read_index(&self.recs, frag_idx)?;

        let skels: Vec<Skel> = skel_data
            .table
            .iter()
            .map(|e| Skel {
                num_frag: e.tag(1, 0).unwrap_or(0) as usize,
                offset: e.tag(6, 0).unwrap_or(0) as usize,
                length: e.tag(6, 1).unwrap_or(0) as usize,
            })
            .collect();
        let frags: Vec<Frag> = frag_data
            .table
            .iter()
            .map(|e| Frag {
                insert_offset: std::str::from_utf8(&e.name)
                    .ok()
                    .and_then(|s| s.trim().parse().ok())
                    .unwrap_or(0),
                fid: e.tag(4, 0).unwrap_or(0),
                offset: e.tag(6, 0).unwrap_or(0) as usize,
                length: e.tag(6, 1).unwrap_or(0) as usize,
            })
            .collect();

        let mut out = Vec::with_capacity(skels.len());
        let mut next_frag = 0;
        for (si, skel) in skels.iter().enumerate() {
            let my_frags = frags
                .get(next_frag..next_frag + skel.num_frag)
                .ok_or("fragment table shorter than the skeleton table says")?;
            next_frag += skel.num_frag;

            let skel_end = skel.offset + skel.length;
            let mut doc = self
                .text
                .get(skel.offset..skel_end)
                .ok_or("skeleton outside the text")?
                .to_vec();
            // Fragments for this skeleton follow it directly in the text.
            for frag in my_frags {
                let start = skel_end + frag.offset;
                let bytes = self
                    .text
                    .get(start..start + frag.length)
                    .ok_or("fragment outside the text")?;
                let at = frag
                    .insert_offset
                    .checked_sub(skel.offset)
                    .filter(|at| *at <= doc.len())
                    .ok_or("fragment insert position outside its file")?;
                doc.splice(at..at, bytes.iter().copied());
                self.frag_at.insert(frag.fid, (si, start, frag.length));
            }
            out.push((decode(&doc, self.encoding), !my_frags.is_empty()));
        }
        Ok(out)
    }

    /// Find the element a `kindle:pos:fid:off` link points at: the first id/name/aid attribute
    /// at or after `off` bytes into fragment `fid`. Prefers attributes on the first tag there.
    fn resolve(&self, fid: u32, off: u32) -> Option<(usize, Option<Anchor>)> {
        let &(sec, start, len) = self.frag_at.get(&fid)?;
        let from = start + (off as usize).min(len);
        let rest = decode(self.text.get(from..start + len)?, self.encoding);

        let pick = |attr: &str, value: &str| match attr.to_ascii_lowercase().as_str() {
            "id" => Anchor::Id(value.to_string()),
            "name" => Anchor::Name(value.to_string()),
            _ => Anchor::Aid(value.to_string()),
        };

        // The tag the offset lands on (or the next one).
        if let Some(lt) = rest.find('<')
            && let Some(gt) = rest[lt..].find('>')
        {
            let tag = &rest[lt..lt + gt + 1];
            for want in ["id", "name", "aid"] {
                if let Some(c) = ANCHOR_RE
                    .captures_iter(tag)
                    .find(|c| c[1].eq_ignore_ascii_case(want))
                {
                    return Some((sec, Some(pick(&c[1], &c[2]))));
                }
            }
        }
        let anchor = ANCHOR_RE.captures(&rest).map(|c| pick(&c[1], &c[2]));
        Some((sec, anchor))
    }

    /// Write resource `n` (1-based, as in `kindle:embed:XXXX`) into the archive and return its
    /// archive path.
    fn resource(&mut self, n: u32) -> Option<String> {
        if let Some(p) = self.written.get(&n) {
            return Some(p.clone());
        }
        let idx = self
            .resource_start
            .checked_add((n as usize).checked_sub(1)?)?;
        let rec = self.recs.abs(idx)?;
        let (path, data) = match rec.get(0..4) {
            Some(b"FONT") => {
                let data = decode_font(rec)?;
                let ext = match data.get(0..4) {
                    Some(b"OTTO") => "otf",
                    Some(b"wOFF") => "woff",
                    Some(b"wOF2") => "woff2",
                    _ => "ttf",
                };
                (format!("OEBPS/fonts/font_{n:04}.{ext}"), data)
            }
            _ => {
                let ext = match rec {
                    r if r.starts_with(b"\xFF\xD8\xFF") => "jpg",
                    r if r.starts_with(b"\x89PNG") => "png",
                    r if r.starts_with(b"GIF8") => "gif",
                    r if r.len() >= 12 && r.starts_with(b"RIFF") && &r[8..12] == b"WEBP" => "webp",
                    r if r.starts_with(b"BM") => "bmp",
                    r if r.starts_with(b"<svg") || r.starts_with(b"<?xml") => "svg",
                    _ => return None,
                };
                (format!("OEBPS/images/img_{n:04}.{ext}"), rec.to_vec())
            }
        };
        self.archive.insert(&path, data);
        self.written.insert(n, path.clone());
        Some(path)
    }

    /// Write flow `n` as a stylesheet or SVG file and return its archive path.
    fn flow(&mut self, n: u32, mime: &str) -> Option<String> {
        if let Some(p) = self.written_flows.get(&n) {
            return Some(p.clone());
        }
        let &(s, e) = self.fdst.get(n as usize)?;
        let raw = decode(self.text.get(s..e)?, self.encoding);
        let (path, body) = match mime {
            "image/svg+xml" => (format!("OEBPS/images/flow_{n:04}.svg"), raw),
            _ => (format!("OEBPS/styles/flow_{n:04}.css"), raw),
        };
        // Mark it before recursing so a flow referring to itself cannot loop.
        self.written_flows.insert(n, path.clone());
        let body = self.replace_resources(&body);
        self.archive.insert(&path, body.into_bytes());
        Some(path)
    }

    /// Raw text of an SVG flow with its own links rewritten, ready to inline in a page.
    fn svg_markup(&mut self, n: u32) -> Option<String> {
        let &(s, e) = self.fdst.get(n as usize)?;
        let raw = decode(self.text.get(s..e)?, self.encoding);
        let raw = XML_DECL_RE.replace(&raw, "").into_owned();
        Some(self.replace_resources(&raw))
    }

    /// `<img src="kindle:flow:...?mime=image/svg+xml">` cannot show images the SVG refers to
    /// (browsers block external resources in SVG loaded as an image), so put the SVG inline.
    fn inline_svg_flows(&mut self, html: &str) -> String {
        let mut out = String::with_capacity(html.len());
        let mut last = 0;
        let caps: Vec<_> = SVG_IMG_RE
            .captures_iter(html)
            .map(|c| (c.get(0).unwrap().range(), c[1].to_string()))
            .collect();
        for (range, id) in caps {
            let Some(n) = base32(&id) else { continue };
            let Some(svg) = self.svg_markup(n) else {
                continue;
            };
            if !svg.contains("<image") {
                continue;
            }
            out.push_str(&html[last..range.start]);
            out.push_str(svg.trim());
            last = range.end;
        }
        out.push_str(&html[last..]);
        out
    }

    /// Rewrite `kindle:embed` and `kindle:flow` links (in a file one folder under `OEBPS/`).
    fn replace_resources(&mut self, s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        let mut last = 0;
        let caps: Vec<_> = RESOURCE_RE
            .captures_iter(s)
            .map(|c| {
                (
                    c.get(0).unwrap().range(),
                    c[1].to_string(),
                    c[2].to_string(),
                    c.get(3).map(|m| m.as_str().to_string()),
                )
            })
            .collect();
        for (range, kind, id, mime) in caps {
            let path = base32(&id).and_then(|n| {
                if kind == "flow" {
                    self.flow(n, mime.as_deref().unwrap_or("text/css"))
                } else {
                    self.resource(n)
                }
            });
            out.push_str(&s[last..range.start]);
            match path {
                Some(p) => {
                    out.push_str("../");
                    out.push_str(p.strip_prefix("OEBPS/").unwrap_or(&p));
                }
                None => out.push_str(&s[range.clone()]),
            }
            last = range.end;
        }
        out.push_str(&s[last..]);
        out
    }
}

/// A page that shows only the cover, fitted to the page.
fn cover_page(cover: &str) -> String {
    let src = format!("../{}", cover.strip_prefix("OEBPS/").unwrap_or(cover));
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
         <html xmlns=\"http://www.w3.org/1999/xhtml\">\n\
         <head><title>Cover</title>\n\
         <style>html, body {{ margin: 0; padding: 0; height: 100%; text-align: center; }} \
         img {{ max-width: 100%; max-height: 100vh; height: auto; object-fit: contain; }}</style></head>\n\
         <body><img src=\"{src}\" alt=\"Cover\"/></body>\n\
         </html>\n"
    )
}

/// Drop Kindle's `aid` attributes and dead `srcset`s. An `aid` that a link targets becomes the
/// element's id (or, if it already has one, is recorded as an alias for it).
fn clean_tags(
    html: &str,
    promote: &AHashSet<String>,
    aid_ids: &mut AHashMap<String, String>,
) -> String {
    TAG_RE
        .replace_all(html, |c: &regex::Captures| {
            let tag = &c[0];
            if !tag.contains("aid") && !tag.contains("srcset") {
                return tag.to_string();
            }
            let tag = SRCSET_RE.replace_all(tag, "");
            let Some(aid) = AID_RE.captures(&tag).map(|a| a[1].to_string()) else {
                return tag.into_owned();
            };
            if promote.contains(&aid) {
                if let Some(id) = ID_RE.captures(&tag).map(|i| i[1].to_string()) {
                    aid_ids.insert(aid, id);
                    AID_RE.replace_all(&tag, "").into_owned()
                } else {
                    let id = format!("aid-{aid}");
                    aid_ids.insert(aid, id.clone());
                    AID_RE
                        .replace(&tag, format!(" id=\"{id}\"").as_str())
                        .into_owned()
                }
            } else {
                AID_RE.replace_all(&tag, "").into_owned()
            }
        })
        .into_owned()
}

/// Build the table of contents from the NCX index. Port of foliate-js `getNCX`.
fn build_toc(
    ncx: &IndexData,
    targets: &AHashMap<(u32, u32), (usize, Option<Anchor>)>,
    href_for: &dyn Fn(&(usize, Option<Anchor>)) -> String,
) -> Vec<NavPoint> {
    struct Item {
        label: String,
        href: String,
        level: Option<u32>,
        parent: Option<u32>,
    }
    let items: Vec<Item> = ncx
        .table
        .iter()
        .map(|e| {
            let label = e
                .tag(3, 0)
                .and_then(|o| ncx.cncx.get(&o))
                .map(|s| unescape(s))
                .unwrap_or_default();
            let href = match (e.tag(6, 0), e.tag(6, 1)) {
                (Some(fid), Some(off)) => targets
                    .get(&(fid, off))
                    .map(|t| format!("{TEXT_DIR}/{}", href_for(t)))
                    .unwrap_or_default(),
                _ => String::new(),
            };
            Item {
                label,
                href,
                level: e.tag(4, 0),
                parent: e.tag(21, 0),
            }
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
        let full_path = it.href.split('#').next().unwrap_or("").to_string();
        NavPoint {
            id: format!("toc_{i}"),
            label: it.label.clone(),
            href: it.href.clone(),
            full_path,
            subitems,
        }
    }

    items
        .iter()
        .enumerate()
        .filter(|(_, it)| it.level == Some(0) || (it.level.is_none() && it.parent.is_none()))
        .map(|(i, _)| build(&items, i, 0))
        .collect()
}

/// Kindle fonts: optionally XOR-obfuscated, optionally zlib-compressed. Port of foliate-js
/// `getFont`.
fn decode_font(rec: &[u8]) -> Option<Vec<u8>> {
    let flags = be32(rec, 8)?;
    let data_start = be32(rec, 12)? as usize;
    let key_len = be32(rec, 16)? as usize;
    let key_start = be32(rec, 20)? as usize;
    let mut data = rec.get(data_start..)?.to_vec();
    if flags & 0b10 != 0 {
        let key = rec.get(key_start..key_start + key_len)?;
        if !key.is_empty() {
            let n = if key_len == 16 { 1024 } else { 1040 }.min(data.len());
            for (i, b) in data.iter_mut().take(n).enumerate() {
                *b ^= key[i % key.len()];
            }
        }
    }
    if flags & 1 != 0 {
        use std::io::Read;
        let mut out = Vec::new();
        if flate2::read::ZlibDecoder::new(&data[..])
            .read_to_end(&mut out)
            .is_ok()
        {
            return Some(out);
        }
    }
    Some(data)
}

fn unescape(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let Some(end) = rest.find(';').filter(|e| *e <= 10) else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let ent = &rest[1..end];
        let ch = match ent {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some('\u{a0}'),
            _ => ent
                .strip_prefix("#x")
                .or_else(|| ent.strip_prefix("#X"))
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| ent.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match ch {
            Some(c) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varlen_reads_forward_groups() {
        assert_eq!(varlen(&[0x81], 0), (1, 1));
        assert_eq!(varlen(&[0x01, 0x80], 0), (128, 2));
        // empty input still advances
        assert_eq!(varlen(&[], 0), (0, 1));
    }

    #[test]
    fn aid_targets_become_ids_and_the_rest_are_dropped() {
        let mut promote = AHashSet::new();
        promote.insert("B".to_string());
        let mut map = AHashMap::new();
        let out = clean_tags(
            r#"<p aid="A">x</p><h2 class="c" aid="B">y</h2><img src="a.png" srcset="b.png 2x"/>"#,
            &promote,
            &mut map,
        );
        assert_eq!(
            out,
            r#"<p>x</p><h2 class="c" id="aid-B">y</h2><img src="a.png"/>"#
        );
        assert_eq!(map.get("B").map(String::as_str), Some("aid-B"));
    }

    #[test]
    fn aid_on_an_element_with_an_id_maps_to_that_id() {
        let mut promote = AHashSet::new();
        promote.insert("7".to_string());
        let mut map = AHashMap::new();
        let out = clean_tags(r#"<section id="ch1" aid="7">"#, &promote, &mut map);
        assert_eq!(out, r#"<section id="ch1">"#);
        assert_eq!(map.get("7").map(String::as_str), Some("ch1"));
    }

    #[test]
    fn the_cover_page_points_at_the_cover() {
        let page = cover_page("OEBPS/images/img_0006.jpg");
        assert!(page.contains(r#"<img src="../images/img_0006.jpg" alt="Cover"/>"#));
        assert!(roxmltree::Document::parse(&page).is_ok());
    }

    #[test]
    fn entities_in_toc_labels_are_decoded() {
        assert_eq!(
            unescape("Tom &amp; Jerry &#8217;s &#x2014;"),
            "Tom & Jerry ’s —"
        );
        assert_eq!(unescape("a & b"), "a & b");
    }
}
