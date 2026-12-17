<p align="center">
  <img src="src-tauri/icons/icon.png" width="192" alt="Pandora icon">
</p>

<h1 align="center">Pandora</h1>

A fast, quiet library browser and ebook reader for your calibre library. Pandora opens the library you already have, reads and writes calibre's own `metadata.db`, and keeps the same folders and files, so calibre and Pandora can share one library.

Windows 10 and 11 only, for now.

![Grid View](screenshots/grid-view.png)

![List view](screenshots/list-view.png)

![Reader](screenshots/reader.png)

## What it does

- **Browse** your library as a cover grid or as a sortable table. Pick, resize and reorder the table's columns, including your own custom columns.
- **Read** EPUB and AZW3 (Kindle) books in a built-in reader, with four themes: light, sepia light, sepia dark and dark. 
- **Open a book straight from File Explorer** without adding it to your library.
- **Edit metadata**: title, authors, series, tags, publisher, languages, identifiers, rating, comments, dates, cover, and custom text columns.
- **Add books** (EPUB and AZW3). Title, authors, tags, series, publisher, language, description and cover are read from the file, and duplicates are skipped.
- **Export books** (EPUB only) to a folder in calibre's layout, with the cover and a `metadata.opf`.
- **Restore** the database from the backups Pandora makes before it writes.

## Install

Download the zip from the [Releases](https://github.com/shalap-pandotra/pandora/releases) page, unzip it anywhere, and run `Pandora.exe`. It needs the Microsoft Edge WebView2 runtime, which is already part of current Windows 10 and 11.

Or with [Scoop](https://scoop.sh):

```
scoop bucket add pandora https://github.com/shalap-pandotra/scoop-pandora
scoop install pandora
```

## Before you edit anything

**Back up your library folder.** Pandora keeps a copy of `metadata.db` before the first change in each session (the newest ten are kept, and Restore from backup puts one back), but that is the database only, not your book files or covers. A copy of the whole library folder is the only real safety net, and it takes a minute.

Close calibre while you use Pandora's editing, adding and restoring. Both programs write to the same database, and whoever saves last wins.

## Known limits

- Pandora reads and adds EPUB and AZW3 books, and exports EPUB only. Other formats in a library, including old-style MOBI, are left alone.
- Books with DRM can't be opened or added.
- Metadata edits are written into EPUB files, but not into AZW3 files. An AZW3 book's details change in the library only.
- Pandora writes only to libraries with the database layout it has been tested on (layout 26, as used by calibre 8.16.2). On a library with a different layout it opens read-only: browsing, reading and exporting still work, and editing and adding are switched off.
- Custom columns can be shown and sorted, but only text columns that hold many values (like a genre list) can be edited. Columns built from a template (composite columns) can't be shown.
- Edits show up in calibre after calibre is restarted.
- When you edit a book in Pandora, its `metadata.opf` in the library folder is not rewritten. Calibre rewrites it the next time it changes that book. Until then, calibre's "Restore database from metadata" would read the older file.
- A replaced cover can't be brought back by Restore from backup, because backups hold the database and not the images.
- Exporting never overwrites: if a file with the same name is already in the destination, that book is skipped and listed.
- Adding a book copies the file into your library. It does not remove the original.

## Keyboard

In the library:

| Key | Does |
|---|---|
| Arrow keys | Move through the books |
| Page Up/Down, Home, End | Move through the books in the list view |
| Enter | Open the selected book |
| Space | Select or deselect the book in the list view |
| Shift + arrows | Select a range in the list view |
| Ctrl + A | Select all in the list view |
| Ctrl + O | Open a library |
| E | Edit metadata |
| V | Switch between grid and list |
| / | Search |

In the reader:

| Key | Does |
|---|---|
| Right / Left, Page Down / Page Up | Next or previous page |
| Down / Up | Scroll a line, in one column |
| T | Table of contents |
| C | Go back after following a link |
| Ctrl + O | Open another book |
| Alt + S or Ctrl + , | Settings |
| Ctrl + plus / Ctrl + minus / Ctrl + 0 | Text size bigger, smaller, back to normal |
| F11 | Full screen |
| Esc | Close a popup |

## Tested with

Calibre 8.16.2 libraries (database layout 26) on Windows 11.

## Credits

The reader is built on [foliate-js](https://github.com/johnfactotum/foliate-js). Fonts are Fraunces and Public Sans. See [NOTICES.md](NOTICES.md) for every third-party licence.

Pandora is not made by or affiliated with calibre or its author.

## Licence

MIT. See [LICENSE](LICENSE).
