# Pandora's changes to ebook-rs

Based on ebook-rs 0.21.2 (MIT, SV-Stark, https://github.com/SV-stark/ebook-rs), unpublished.

## KF8 / AZW3 reading (Dec 2026)

Upstream never read KF8's skeleton and fragment indexes. It cut the text into pages by
guessing at headings, which left content outside `<body>`, lost all stylesheets and left
`kindle:` links unresolved.

- `src/kf8.rs` (new): rebuilds each file from its skeleton and fragments, writes CSS/SVG
  flows, images and fonts, rewrites `kindle:flow`, `kindle:embed` and `kindle:pos` links,
  reads the NCX table of contents, drops Kindle `aid` attributes and dead `srcset`s.
  Ported from foliate-js `mobi.js` (MIT, John Factotum).
- `src/lib.rs`: `pub(crate) mod kf8;`
- `src/mobi.rs`: reads EXTH 121 (joint MOBI boundary), uses `kf8::read` for KF8 books and
  falls back to the old flat reading if that fails; `trailing_data_size` is `pub(crate)`;
  fixed the MOBI cover lookup (`img_{:05}` vs the `img_{:04}` names actually written).

## Strict KF8 entry point (Dec 2026)

- `src/mobi.rs`: `MobiBook::parse_kf8` and `MobiBook::kf8_to_epub`. These use the KF8 reader
  only and return an error for an old-style MOBI book or a KF8 book the reader cannot rebuild,
  instead of falling back to the flat MOBI reading. `MobiBook::parse` is unchanged.

## Vendoring

- Trimmed for Pandora: tests, examples, benchmarks, docs, website, bindings packaging and the
  crates.io manifest's profiles were removed. `src/` is complete.
- Pandora depends on it with `default-features = false`, so the server, MCP, OPDS, parallel and
  mmap features are not built.

## HUFF/CDIC decompression (Dec 2026)

- `src/kf8.rs`: `HuffCdic`, the Huffman decoder Amazon's own tools (kindlegen, Kindle Previewer)
  use for book text. Upstream had none, so Amazon-made AZW3 books failed. Ported from foliate-js
  `huffcdic` (MIT).
- `src/kf8.rs`: a book whose cover image no page shows (Amazon's books, and calibre's AZW3
  output) gets a generated cover page first, as calibre's viewer does.

## Old-style MOBI (MOBI6) reading (Dec 2026)

Upstream's MOBI6 reading cut the text into pages by guessing, left every `filepos` link and
`recindex` picture unresolved and wrote invalid XHTML.

- `src/kf8/mobi6.rs` (new): splits the text at `<mbp:pagebreak>`, puts an anchor at every byte
  offset a link, the guide or the NCX points to, rewrites `filepos` links and `recindex` pictures,
  parses each page as HTML (with `dom_query`, which Pandora already ships) and writes it out as
  well-formed XHTML, and reads the NCX table of contents. Follows foliate-js's `MOBI6` class (MIT).
- `src/kf8.rs`: text decompression and the generated cover page moved into helpers shared by
  both readers.
- `src/mobi.rs`: `MobiBook::parse_strict` and `MobiBook::to_epub` read any MOBI-family book
  with these readers only (KF8 when there is a KF8 part, otherwise MOBI6), never the flat reading.
- `Cargo.toml`: `dom_query` 0.27, without default features.
