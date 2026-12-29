# Third-party notices

Pandora is released under the MIT licence (see `LICENSE`). It includes and depends on the software and fonts below. Each is used under its own licence, and the full texts are at the end of this file.

Where a package offers a choice of licences (written "A OR B"), Pandora uses the permissive option (MIT or Apache-2.0).

## Bundled code

### foliate-js

The book reader is built on [foliate-js](https://github.com/johnfactotum/foliate-js) by John Factotum, licensed under the MIT licence. It is included in `src/lib/foliate` in a modified form. The original copyright notice and licence follow.

```
MIT License

Copyright (c) 2022 John Factotum

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

### ebook-rs

AZW3 and MOBI (Kindle) books are read with [ebook-rs](https://github.com/SV-stark/ebook-rs) by SV-Stark, licensed under the MIT licence. It is included in `crates/ebook-rs` in a modified form: its KF8 (AZW3) and old-style MOBI readers were rewritten for Pandora, porting the approach of foliate-js's `mobi.js` (MIT, above).

```
MIT License

Copyright (c) 2026 SV-Stark

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

### Fonts

**Fraunces**, Copyright 2018 The Fraunces Project Authors (https://github.com/undercasetype/Fraunces), and **Public Sans**, Copyright 2015 The Public Sans Project Authors (https://github.com/uswds/public-sans), are licensed under the SIL Open Font License, Version 1.1. The licence text is at the end of this file.

### Icon

The application icon is original artwork by the author of Pandora.

## JavaScript packages

| Package | Version | Licence |
|---|---|---|
| [@tauri-apps/api](https://github.com/tauri-apps/tauri) | 2.11.1 | Apache-2.0 OR MIT |
| [@tauri-apps/plugin-dialog](https://github.com/tauri-apps/plugins-workspace) | 2.7.3 | MIT OR Apache-2.0 |
| [@tauri-apps/plugin-opener](https://github.com/tauri-apps/plugins-workspace) | 2.5.5 | MIT OR Apache-2.0 |
| [@types/trusted-types](https://github.com/DefinitelyTyped/DefinitelyTyped) | 2.0.7 | MIT |
| [dompurify](https://github.com/cure53/DOMPurify) | 3.4.16 | MPL-2.0 OR Apache-2.0 (used under Apache-2.0) |
| [codemirror](https://github.com/codemirror/basic-setup) | 6.0.2 | MIT |
| [@codemirror/autocomplete](https://github.com/codemirror/autocomplete) | 6.20.4 | MIT |
| [@codemirror/commands](https://github.com/codemirror/commands) | 6.11.2 | MIT |
| [@codemirror/lang-css](https://github.com/codemirror/lang-css) | 6.3.1 | MIT |
| [@codemirror/lang-html](https://github.com/codemirror/lang-html) | 6.4.12 | MIT |
| [@codemirror/lang-javascript](https://github.com/codemirror/lang-javascript) | 6.2.5 | MIT |
| [@codemirror/lang-xml](https://github.com/codemirror/lang-xml) | 6.1.0 | MIT |
| [@codemirror/language](https://github.com/codemirror/language) | 6.13.1 | MIT |
| [@codemirror/lint](https://github.com/codemirror/lint) | 6.9.8 | MIT |
| [@codemirror/search](https://github.com/codemirror/search) | 6.7.3 | MIT |
| [@codemirror/state](https://github.com/codemirror/state) | 6.7.6 | MIT |
| [@codemirror/streamparser](https://github.com/codemirror/streamparser) | 6.0.0 | MIT |
| [@codemirror/view](https://github.com/codemirror/view) | 6.44.5 | MIT |
| [@lezer/common](https://github.com/lezer-parser/common) | 1.5.7 | MIT |
| [@lezer/css](https://github.com/lezer-parser/css) | 1.3.9 | MIT |
| [@lezer/highlight](https://github.com/lezer-parser/highlight) | 1.2.5 | MIT |
| [@lezer/html](https://github.com/lezer-parser/html) | 1.3.14 | MIT |
| [@lezer/javascript](https://github.com/lezer-parser/javascript) | 1.5.8 | MIT |
| [@lezer/lr](https://github.com/lezer-parser/lr) | 1.4.14 | MIT |
| [@lezer/xml](https://github.com/lezer-parser/xml) | 1.0.7 | MIT |
| [@marijn/find-cluster-break](https://github.com/marijnh/find-cluster-break) | 1.0.4 | MIT |
| [crelt](https://github.com/marijnh/crelt) | 1.0.7 | MIT |
| [style-mod](https://github.com/marijnh/style-mod) | 4.1.5 | MIT |
| [w3c-keyname](https://github.com/marijnh/w3c-keyname) | 2.2.8 | MIT |
| [svelte](https://github.com/sveltejs/svelte) | (see package.json) | MIT |
| [@sveltejs/kit](https://github.com/sveltejs/kit) | (see package.json) | MIT |
| [@fontsource-variable/fraunces](https://github.com/fontsource/font-files) | (see package.json) | OFL-1.1 (the font files) |
| [@fontsource-variable/public-sans](https://github.com/fontsource/font-files) | (see package.json) | OFL-1.1 (the font files) |

Svelte and SvelteKit are build tools whose small runtime is compiled into the app. The CodeMirror, Lezer and related packages (the book editor's code editor) are copyright Marijn Haverbeke and others.

## Rust crates

Pandora is built on [Tauri](https://tauri.app) and the crates below. Five of them (cssparser, cssparser-macros, dtoa-short, option-ext, selectors) are under the Mozilla Public Licence 2.0. They are used unmodified, and their source is available at the repositories linked here.

| Crate | Version | Licence | Authors |
|---|---|---|---|
| [adler2](https://github.com/oyvindln/adler2) | 2.0.1 | 0BSD OR Apache-2.0 OR MIT | Jonas Schievink; oyvindln |
| [aes](https://github.com/RustCrypto/block-ciphers) | 0.9.4 | MIT OR Apache-2.0 | RustCrypto Developers |
| [ahash](https://github.com/tkaitchuck/ahash) | 0.8.17 | MIT OR Apache-2.0 | Tom Kaitchuck |
| [aho-corasick](https://github.com/BurntSushi/aho-corasick) | 1.1.5 | MIT OR Unlicense | Andrew Gallant |
| [alloc-no-stdlib](https://github.com/dropbox/rust-alloc-no-stdlib) | 2.0.4 | BSD-3-Clause | Daniel Reiter Horn |
| [alloc-stdlib](https://github.com/dropbox/rust-alloc-no-stdlib) | 0.2.4 | BSD-3-Clause | Daniel Reiter Horn |
| [allocator-api2](https://github.com/zakarumych/allocator-api2) | 0.2.22 | MIT OR Apache-2.0 | Zakarum |
| [android_system_properties](https://github.com/nical/android_system_properties) | 0.1.6 | Apache-2.0 OR MIT | Nicolas Silva |
| [anyhow](https://github.com/dtolnay/anyhow) | 1.0.104 | Apache-2.0 OR MIT | David Tolnay |
| [async-broadcast](https://github.com/smol-rs/async-broadcast) | 0.7.2 | Apache-2.0 OR MIT | Stjepan Glavina; Yoshua Wuyts; Zeeshan Ali Khan |
| [async-channel](https://github.com/smol-rs/async-channel) | 2.5.0 | Apache-2.0 OR MIT | Stjepan Glavina |
| [async-executor](https://github.com/smol-rs/async-executor) | 1.14.0 | Apache-2.0 OR MIT | Stjepan Glavina; John Nunley |
| [async-io](https://github.com/smol-rs/async-io) | 2.6.0 | Apache-2.0 OR MIT | Stjepan Glavina |
| [async-lock](https://github.com/smol-rs/async-lock) | 3.4.2 | Apache-2.0 OR MIT | Stjepan Glavina |
| [async-process](https://github.com/smol-rs/async-process) | 2.5.0 | Apache-2.0 OR MIT | Stjepan Glavina |
| [async-recursion](https://github.com/dcchut/async-recursion) | 1.1.1 | Apache-2.0 OR MIT | Robert Usher |
| [async-signal](https://github.com/smol-rs/async-signal) | 0.2.14 | Apache-2.0 OR MIT | John Nunley |
| [async-task](https://github.com/smol-rs/async-task) | 4.7.1 | Apache-2.0 OR MIT | Stjepan Glavina |
| [async-trait](https://github.com/dtolnay/async-trait) | 0.1.92 | Apache-2.0 OR MIT | David Tolnay |
| [atk](https://github.com/gtk-rs/gtk3-rs) | 0.18.2 | MIT | The gtk-rs Project Developers |
| [atk-sys](https://github.com/gtk-rs/gtk3-rs) | 0.18.2 | MIT | The gtk-rs Project Developers |
| [atomic-waker](https://github.com/smol-rs/atomic-waker) | 1.1.2 | Apache-2.0 OR MIT | Stjepan Glavina; Contributors to futures-rs |
| [base64](https://github.com/marshallpierce/rust-base64) | 0.21.7 | Apache-2.0 OR MIT | Alice Maz; Marshall Pierce |
| [base64](https://github.com/marshallpierce/rust-base64) | 0.22.1 | Apache-2.0 OR MIT | Marshall Pierce |
| [base64](https://github.com/marshallpierce/rust-base64) | 0.23.1 | Apache-2.0 OR MIT | Marshall Pierce |
| [bit-set](https://github.com/contain-rs/bit-set) | 0.8.0 | Apache-2.0 OR MIT | Alexis Beingessner |
| [bit-vec](https://github.com/contain-rs/bit-vec) | 0.8.0 | Apache-2.0 OR MIT | Alexis Beingessner |
| [bitflags](https://github.com/bitflags/bitflags) | 1.3.2 | Apache-2.0 OR MIT | The Rust Project Developers |
| [bitflags](https://github.com/bitflags/bitflags) | 2.13.2 | Apache-2.0 OR MIT | The Rust Project Developers |
| [block-buffer](https://github.com/RustCrypto/utils) | 0.10.4 | Apache-2.0 OR MIT | RustCrypto Developers |
| [block-padding](https://github.com/RustCrypto/utils) | 0.4.2 | MIT OR Apache-2.0 | RustCrypto Developers |
| [block2](https://github.com/madsmtm/objc2) | 0.6.2 | MIT | Mads Marquart |
| [blocking](https://github.com/smol-rs/blocking) | 1.7.0 | Apache-2.0 OR MIT |  |
| [brotli](https://github.com/dropbox/rust-brotli) | 8.0.4 | BSD-3-Clause AND MIT | Daniel Reiter Horn; The Brotli Authors |
| [brotli-decompressor](https://github.com/dropbox/rust-brotli-decompressor) | 5.0.3 | BSD-3-Clause OR MIT | Daniel Reiter Horn; The Brotli Authors |
| [bs58](https://github.com/Nullus157/bs58-rs) | 0.5.1 | Apache-2.0 OR MIT |  |
| [bumpalo](https://github.com/fitzgen/bumpalo) | 3.20.3 | Apache-2.0 OR MIT | Nick Fitzgerald |
| [bytemuck](https://github.com/Lokathor/bytemuck) | 1.25.2 | Apache-2.0 OR MIT OR Zlib | Lokathor |
| [byteorder](https://github.com/BurntSushi/byteorder) | 1.5.0 | MIT OR Unlicense | Andrew Gallant |
| [byteorder-lite](https://github.com/image-rs/byteorder-lite) | 0.1.0 | MIT OR Unlicense |  |
| [bytes](https://github.com/tokio-rs/bytes) | 1.12.1 | MIT | Carl Lerche; Sean McArthur |
| [cairo-rs](https://github.com/gtk-rs/gtk-rs-core) | 0.18.5 | MIT | The gtk-rs Project Developers |
| [cairo-sys-rs](https://github.com/gtk-rs/gtk-rs-core) | 0.18.2 | MIT | The gtk-rs Project Developers |
| [camino](https://github.com/camino-rs/camino) | 1.2.6 | Apache-2.0 OR MIT | Without Boats; Ashley Williams; Steve Klabnik; Rain |
| [cargo-platform](https://github.com/rust-lang/cargo) | 0.1.9 | Apache-2.0 OR MIT |  |
| [cargo_metadata](https://github.com/oli-obk/cargo_metadata) | 0.19.2 | MIT | Oliver Schneider |
| [castaway](https://github.com/sagebind/castaway) | 0.2.4 | MIT | Stephen M. Coakley |
| [cbc](https://github.com/RustCrypto/block-modes) | 0.2.1 | MIT OR Apache-2.0 | RustCrypto Developers |
| [cesu8](https://github.com/emk/cesu8-rs) | 1.1.0 | Apache-2.0 OR MIT | Eric Kidd |
| [cfb](https://github.com/mdsteele/rust-cfb) | 0.7.3 | MIT | Matthew D. Steele |
| [cfg-if](https://github.com/rust-lang/cfg-if) | 1.0.5 | Apache-2.0 OR MIT | Alex Crichton |
| [chrono](https://github.com/chronotope/chrono) | 0.4.45 | Apache-2.0 OR MIT |  |
| [cipher](https://github.com/RustCrypto/traits) | 0.5.2 | MIT OR Apache-2.0 | RustCrypto Developers |
| [color_quant](https://github.com/image-rs/color_quant.git) | 1.1.0 | MIT | nwin |
| [combine](https://github.com/Marwes/combine) | 4.6.8 | MIT | Markus Westerlind |
| [compact_str](https://github.com/ParkMyCar/compact_str) | 0.10.0 | MIT | Parker Timmerman |
| [concurrent-queue](https://github.com/smol-rs/concurrent-queue) | 2.5.0 | Apache-2.0 OR MIT | Stjepan Glavina; Taiki Endo; John Nunley |
| [constant_time_eq](https://codeberg.org/cesarb/constant_time_eq) | 0.6.2 | CC0-1.0 OR MIT-0 OR Apache-2.0 | Cesar Eduardo Barros |
| [cookie](https://github.com/SergioBenitez/cookie-rs) | 0.18.2 | Apache-2.0 OR MIT | Sergio Benitez; Alex Crichton |
| [core-foundation](https://github.com/servo/core-foundation-rs) | 0.10.1 | Apache-2.0 OR MIT | The Servo Project Developers |
| [core-foundation-sys](https://github.com/servo/core-foundation-rs) | 0.8.7 | Apache-2.0 OR MIT | The Servo Project Developers |
| [core-graphics](https://github.com/servo/core-foundation-rs) | 0.25.0 | Apache-2.0 OR MIT | The Servo Project Developers |
| [core-graphics-types](https://github.com/servo/core-foundation-rs) | 0.2.0 | Apache-2.0 OR MIT | The Servo Project Developers |
| [core_detect](https://github.com/thomcc/core_detect) | 1.0.0 | MIT OR Apache-2.0 | Thom Chiovoloni |
| [cpubits](https://github.com/RustCrypto/utils) | 0.1.1 | MIT OR Apache-2.0 | RustCrypto Developers |
| [cpufeatures](https://github.com/RustCrypto/utils) | 0.2.17 | Apache-2.0 OR MIT | RustCrypto Developers |
| [cpufeatures](https://github.com/RustCrypto/utils) | 0.3.2 | MIT OR Apache-2.0 | RustCrypto Developers |
| [crc32fast](https://github.com/srijs/rust-crc32fast) | 1.5.2 | Apache-2.0 OR MIT | Sam Rijs; Alex Crichton |
| [crossbeam-channel](https://github.com/crossbeam-rs/crossbeam) | 0.5.17 | Apache-2.0 OR MIT |  |
| [crossbeam-utils](https://github.com/crossbeam-rs/crossbeam) | 0.8.23 | Apache-2.0 OR MIT |  |
| [crypto-common](https://github.com/RustCrypto/traits) | 0.1.7 | Apache-2.0 OR MIT | RustCrypto Developers |
| [crypto-common](https://github.com/RustCrypto/traits) | 0.2.2 | MIT OR Apache-2.0 | RustCrypto Developers |
| [cssparser](https://github.com/servo/rust-cssparser) | 0.36.0 | MPL-2.0 | Simon Sapin |
| [cssparser-macros](https://github.com/servo/rust-cssparser) | 0.6.1 | MPL-2.0 | Simon Sapin |
| [ctor](https://github.com/mmastrac/rust-ctor) | 0.8.0 | Apache-2.0 OR MIT | Matt Mastracci |
| [ctor-proc-macro](https://github.com/mmastrac/rust-ctor) | 0.0.7 | Apache-2.0 OR MIT | Matt Mastracci |
| [darling](https://github.com/TedDriggs/darling) | 0.24.1 | MIT | Ted Driggs |
| [darling_core](https://github.com/TedDriggs/darling) | 0.24.1 | MIT | Ted Driggs |
| [darling_macro](https://github.com/TedDriggs/darling) | 0.24.1 | MIT | Ted Driggs |
| [dbus](https://github.com/diwic/dbus-rs) | 0.9.12 | Apache-2.0 OR MIT | David Henningsson |
| [defmt](https://github.com/knurling-rs/defmt) | 1.1.1 | Apache-2.0 OR MIT | The Knurling-rs developers |
| [defmt-macros](https://github.com/knurling-rs/defmt) | 1.1.1 | Apache-2.0 OR MIT | The Knurling-rs developers |
| [defmt-parser](https://github.com/knurling-rs/defmt) | 1.0.0 | Apache-2.0 OR MIT | The Knurling-rs developers |
| [deranged](https://github.com/jhpratt/deranged) | 0.5.8 | Apache-2.0 OR MIT | Jacob Pratt |
| [derive_more](https://github.com/JelteF/derive_more) | 2.1.1 | MIT | Jelte Fennema |
| [derive_more-impl](https://github.com/JelteF/derive_more) | 2.1.1 | MIT | Jelte Fennema |
| [deunicode](https://github.com/kornelski/deunicode/) | 1.6.2 | BSD-3-Clause | Kornel Lesinski; Amit Chowdhury |
| [digest](https://github.com/RustCrypto/traits) | 0.10.7 | Apache-2.0 OR MIT | RustCrypto Developers |
| [dirs](https://github.com/soc/dirs-rs) | 6.0.0 | Apache-2.0 OR MIT | Simon Ochsenreither |
| [dirs](https://codeberg.org/dirs/dirs-rs) | 7.0.0 | Apache-2.0 OR MIT | Simon Ochsenreither |
| [dirs-sys](https://github.com/dirs-dev/dirs-sys-rs) | 0.5.0 | Apache-2.0 OR MIT | Simon Ochsenreither |
| [dispatch2](https://github.com/madsmtm/objc2) | 0.3.1 | Apache-2.0 OR MIT OR Zlib | Mads Marquart; Mary |
| [displaydoc](https://github.com/yaahc/displaydoc) | 0.2.7 | Apache-2.0 OR MIT | Jane Lusby |
| [dlopen2](https://github.com/OpenByteDev/dlopen2) | 0.8.2 | MIT | Szymon Wieloch; Ahmed Masud; OpenByte |
| [dlopen2_derive](https://github.com/OpenByteDev/dlopen2) | 0.4.3 | MIT | Szymon Wieloch; OpenByte |
| [dom_query](https://github.com/niklak/dom_query) | 0.27.0 | MIT | niklak; importcjj |
| [dpi](https://github.com/rust-windowing/winit) | 0.1.2 | Apache-2.0 AND MIT |  |
| [dtoa](https://github.com/dtolnay/dtoa) | 1.0.11 | Apache-2.0 OR MIT | David Tolnay |
| [dtoa-short](https://github.com/upsuper/dtoa-short) | 0.3.5 | MPL-2.0 | Xidorn Quan |
| [dtor](https://github.com/mmastrac/rust-ctor) | 0.3.0 | Apache-2.0 OR MIT | Matt Mastracci |
| [dtor-proc-macro](https://github.com/mmastrac/rust-ctor) | 0.0.6 | Apache-2.0 OR MIT | Matt Mastracci |
| [dunce](https://gitlab.com/kornelski/dunce) | 1.0.5 | Apache-2.0 OR CC0-1.0 OR MIT-0 | Kornel |
| [dyn-clone](https://github.com/dtolnay/dyn-clone) | 1.0.20 | Apache-2.0 OR MIT | David Tolnay |
| [ebook-rs](https://github.com/SV-stark/ebook-rs) | 0.21.2 | MIT | SV-Stark |
| [embed_plist](https://github.com/nvzqz/embed-plist-rs) | 1.2.2 | Apache-2.0 OR MIT | Nikolai Vazquez |
| [encoding_rs](https://github.com/hsivonen/encoding_rs) | 0.8.44 | (Apache-2.0 OR MIT) AND BSD-3-Clause | Henri Sivonen |
| [endi](https://github.com/zeenix/endi) | 1.1.1 | MIT | Zeeshan Ali Khan |
| [enumflags2](https://github.com/meithecatte/enumflags2) | 0.7.12 | Apache-2.0 OR MIT | maik klein; Maja Kądziołka |
| [enumflags2_derive](https://github.com/meithecatte/enumflags2) | 0.7.12 | Apache-2.0 OR MIT | maik klein; Maja Kądziołka |
| [equivalent](https://github.com/indexmap-rs/equivalent) | 1.0.2 | Apache-2.0 OR MIT |  |
| [erased-serde](https://github.com/dtolnay/erased-serde) | 0.4.10 | Apache-2.0 OR MIT | David Tolnay |
| [errno](https://github.com/lambda-fairy/rust-errno) | 0.3.14 | Apache-2.0 OR MIT | Chris Wong; Dan Gohman |
| [event-listener](https://github.com/smol-rs/event-listener) | 5.4.2 | Apache-2.0 OR MIT | Stjepan Glavina; John Nunley |
| [event-listener-strategy](https://github.com/smol-rs/event-listener-strategy) | 0.5.4 | Apache-2.0 OR MIT | John Nunley |
| [fallible-iterator](https://github.com/sfackler/rust-fallible-iterator) | 0.3.0 | Apache-2.0 OR MIT | Steven Fackler |
| [fallible-streaming-iterator](https://github.com/sfackler/fallible-streaming-iterator) | 0.1.9 | Apache-2.0 OR MIT | Steven Fackler |
| [fastrand](https://github.com/smol-rs/fastrand) | 2.5.0 | Apache-2.0 OR MIT | Stjepan Glavina |
| [fdeflate](https://github.com/image-rs/fdeflate) | 0.3.7 | Apache-2.0 OR MIT | The image-rs Developers |
| [field-offset](https://github.com/Diggsey/rust-field-offset) | 0.3.6 | Apache-2.0 OR MIT | Diggory Blake |
| [flate2](https://github.com/rust-lang/flate2-rs) | 1.1.10 | Apache-2.0 OR MIT | Alex Crichton; Josh Triplett |
| [fnv](https://github.com/servo/rust-fnv) | 1.0.7 | Apache-2.0 OR MIT | Alex Crichton |
| [foldhash](https://github.com/orlp/foldhash) | 0.1.5 | Zlib | Orson Peters |
| [foldhash](https://github.com/orlp/foldhash) | 0.2.0 | Zlib | Orson Peters |
| [foreign-types](https://github.com/sfackler/foreign-types) | 0.5.0 | Apache-2.0 OR MIT | Steven Fackler |
| [foreign-types-macros](https://github.com/sfackler/foreign-types) | 0.2.4 | Apache-2.0 OR MIT | Steven Fackler |
| [foreign-types-shared](https://github.com/sfackler/foreign-types) | 0.3.1 | Apache-2.0 OR MIT | Steven Fackler |
| [form_urlencoded](https://github.com/servo/rust-url) | 1.2.2 | Apache-2.0 OR MIT | The rust-url developers |
| [futures-channel](https://github.com/rust-lang/futures-rs) | 0.3.34 | Apache-2.0 OR MIT |  |
| [futures-core](https://github.com/rust-lang/futures-rs) | 0.3.34 | Apache-2.0 OR MIT |  |
| [futures-executor](https://github.com/rust-lang/futures-rs) | 0.3.34 | Apache-2.0 OR MIT |  |
| [futures-io](https://github.com/rust-lang/futures-rs) | 0.3.34 | Apache-2.0 OR MIT |  |
| [futures-lite](https://github.com/smol-rs/futures-lite) | 2.6.1 | Apache-2.0 OR MIT | Stjepan Glavina; Contributors to futures-rs |
| [futures-macro](https://github.com/rust-lang/futures-rs) | 0.3.34 | Apache-2.0 OR MIT |  |
| [futures-sink](https://github.com/rust-lang/futures-rs) | 0.3.34 | Apache-2.0 OR MIT |  |
| [futures-task](https://github.com/rust-lang/futures-rs) | 0.3.34 | Apache-2.0 OR MIT |  |
| [futures-util](https://github.com/rust-lang/futures-rs) | 0.3.34 | Apache-2.0 OR MIT |  |
| [gdk](https://github.com/gtk-rs/gtk3-rs) | 0.18.2 | MIT | The gtk-rs Project Developers |
| [gdk-pixbuf](https://github.com/gtk-rs/gtk-rs-core) | 0.18.5 | MIT | The gtk-rs Project Developers |
| [gdk-pixbuf-sys](https://github.com/gtk-rs/gtk-rs-core) | 0.18.0 | MIT | The gtk-rs Project Developers |
| [gdk-sys](https://github.com/gtk-rs/gtk3-rs) | 0.18.2 | MIT | The gtk-rs Project Developers |
| [gdkwayland-sys](https://github.com/gtk-rs/gtk3-rs) | 0.18.2 | MIT | The gtk-rs Project Developers |
| [gdkx11](https://github.com/gtk-rs/gtk3-rs) | 0.18.2 | MIT | The gtk-rs Project Developers |
| [gdkx11-sys](https://github.com/gtk-rs/gtk3-rs) | 0.18.2 | MIT | The gtk-rs Project Developers |
| [generic-array](https://github.com/fizyk20/generic-array.git) | 0.14.7 | MIT | Bartłomiej Kamiński; Aaron Trent |
| [getrandom](https://github.com/rust-random/getrandom) | 0.3.4 | Apache-2.0 OR MIT | The Rand Project Developers |
| [getrandom](https://github.com/rust-random/getrandom) | 0.4.3 | Apache-2.0 OR MIT | The Rand Project Developers |
| [gif](https://github.com/image-rs/image-gif) | 0.14.2 | Apache-2.0 OR MIT | The image-rs Developers |
| [gio](https://github.com/gtk-rs/gtk-rs-core) | 0.18.4 | MIT | The gtk-rs Project Developers |
| [gio-sys](https://github.com/gtk-rs/gtk-rs-core) | 0.18.1 | MIT | The gtk-rs Project Developers |
| [glib](https://github.com/gtk-rs/gtk-rs-core) | 0.18.5 | MIT | The gtk-rs Project Developers |
| [glib-macros](https://github.com/gtk-rs/gtk-rs-core) | 0.18.5 | MIT | The gtk-rs Project Developers |
| [glib-sys](https://github.com/gtk-rs/gtk-rs-core) | 0.18.1 | MIT | The gtk-rs Project Developers |
| [glob](https://github.com/rust-lang/glob) | 0.3.4 | Apache-2.0 OR MIT | The Rust Project Developers |
| [gobject-sys](https://github.com/gtk-rs/gtk-rs-core) | 0.18.0 | MIT | The gtk-rs Project Developers |
| [gtk](https://github.com/gtk-rs/gtk3-rs) | 0.18.2 | MIT | The gtk-rs Project Developers |
| [gtk-sys](https://github.com/gtk-rs/gtk3-rs) | 0.18.2 | MIT | The gtk-rs Project Developers |
| [gtk3-macros](https://github.com/gtk-rs/gtk3-rs) | 0.18.2 | MIT | The gtk-rs Project Developers |
| [hashbrown](https://github.com/rust-lang/hashbrown) | 0.12.3 | Apache-2.0 OR MIT | Amanieu d'Antras |
| [hashbrown](https://github.com/rust-lang/hashbrown) | 0.15.5 | MIT OR Apache-2.0 | Amanieu d'Antras |
| [hashbrown](https://github.com/rust-lang/hashbrown) | 0.16.1 | Apache-2.0 OR MIT | Amanieu d'Antras |
| [hashbrown](https://github.com/rust-lang/hashbrown) | 0.17.1 | Apache-2.0 OR MIT |  |
| [hashlink](https://github.com/djc/hashlink) | 0.12.2 | Apache-2.0 OR MIT |  |
| [heck](https://github.com/withoutboats/heck) | 0.4.1 | Apache-2.0 OR MIT | Without Boats |
| [heck](https://github.com/withoutboats/heck) | 0.5.0 | Apache-2.0 OR MIT |  |
| [hermit-abi](https://github.com/hermit-os/hermit-rs) | 0.5.3 | Apache-2.0 OR MIT |  |
| [hex](https://github.com/KokaKiwi/rust-hex) | 0.4.3 | Apache-2.0 OR MIT | KokaKiwi |
| [html5ever](https://github.com/servo/html5ever) | 0.38.0 | Apache-2.0 OR MIT | The html5ever Project Developers |
| [http](https://github.com/hyperium/http) | 1.5.0 | Apache-2.0 OR MIT | Alex Crichton; Carl Lerche; Sean McArthur |
| [http-body](https://github.com/hyperium/http-body) | 1.1.0 | MIT | Carl Lerche; Lucio Franco; Sean McArthur |
| [http-body-util](https://github.com/hyperium/http-body) | 0.1.5 | MIT | Carl Lerche; Lucio Franco; Sean McArthur |
| [http-range](https://github.com/bancek/rust-http-range.git) | 0.1.5 | MIT | Luka Zakrajšek |
| [httparse](https://github.com/seanmonstar/httparse) | 1.10.1 | Apache-2.0 OR MIT | Sean McArthur |
| [hybrid-array](https://github.com/RustCrypto/hybrid-array) | 0.4.16 | MIT OR Apache-2.0 | RustCrypto Developers |
| [hyper](https://github.com/hyperium/hyper) | 1.11.1 | MIT | Sean McArthur |
| [hyper-util](https://github.com/hyperium/hyper-util) | 0.1.20 | MIT | Sean McArthur |
| [iana-time-zone](https://github.com/strawlab/iana-time-zone) | 0.1.65 | Apache-2.0 OR MIT | Andrew Straw; René Kijewski; Ryan Lopopolo |
| [iana-time-zone-haiku](https://github.com/strawlab/iana-time-zone) | 0.1.2 | Apache-2.0 OR MIT | René Kijewski |
| [ico](https://github.com/mdsteele/rust-ico) | 0.5.0 | MIT | Matthew D. Steele |
| [icu_collections](https://github.com/unicode-org/icu4x) | 2.3.0 | Unicode-3.0 | The ICU4X Project Developers |
| [icu_locale_core](https://github.com/unicode-org/icu4x) | 2.3.0 | Unicode-3.0 | The ICU4X Project Developers |
| [icu_normalizer](https://github.com/unicode-org/icu4x) | 2.3.0 | Unicode-3.0 | The ICU4X Project Developers |
| [icu_normalizer_data](https://github.com/unicode-org/icu4x) | 2.3.0 | Unicode-3.0 | The ICU4X Project Developers |
| [icu_properties](https://github.com/unicode-org/icu4x) | 2.3.0 | Unicode-3.0 | The ICU4X Project Developers |
| [icu_properties_data](https://github.com/unicode-org/icu4x) | 2.3.0 | Unicode-3.0 | The ICU4X Project Developers |
| [icu_provider](https://github.com/unicode-org/icu4x) | 2.3.1 | Unicode-3.0 | The ICU4X Project Developers |
| [ident_case](https://github.com/TedDriggs/ident_case) | 1.0.1 | Apache-2.0 OR MIT | Ted Driggs |
| [idna](https://github.com/servo/rust-url/) | 1.1.0 | Apache-2.0 OR MIT | The rust-url developers |
| [idna_adapter](https://github.com/hsivonen/idna_adapter) | 1.2.2 | Apache-2.0 OR MIT | The rust-url developers |
| [image](https://github.com/image-rs/image) | 0.25.10 | Apache-2.0 OR MIT | The image-rs Developers |
| [image-webp](https://github.com/image-rs/image-webp) | 0.2.4 | Apache-2.0 OR MIT |  |
| [indexmap](https://github.com/bluss/indexmap) | 1.9.3 | Apache-2.0 OR MIT |  |
| [indexmap](https://github.com/indexmap-rs/indexmap) | 2.14.2 | Apache-2.0 OR MIT |  |
| [infer](https://github.com/bojand/infer) | 0.19.0 | MIT | Bojan |
| [inout](https://github.com/RustCrypto/utils) | 0.2.6 | MIT OR Apache-2.0 | RustCrypto Developers |
| [ipnet](https://github.com/krisprice/ipnet) | 2.12.2 | Apache-2.0 OR MIT | Kris Price |
| [is-docker](https://github.com/TheLarkInn/is-docker) | 0.2.0 | MIT | Sean Larkin |
| [is-wsl](https://github.com/TheLarkInn/is-wsl) | 0.4.0 | MIT | Sean Larkin |
| [isolang](https://github.com/humenda/isolang-rs) | 2.4.0 | Apache-2.0 | Sebastian Humenda |
| [itoa](https://github.com/dtolnay/itoa) | 1.0.18 | Apache-2.0 OR MIT | David Tolnay |
| [javascriptcore-rs](https://github.com/tauri-apps/javascriptcore-rs) | 1.1.2 | MIT |  |
| [javascriptcore-rs-sys](https://github.com/tauri-apps/javascriptcore-rs) | 1.1.1 | MIT | The Gtk-rs Project Developers |
| [jiff](https://github.com/BurntSushi/jiff) | 0.2.37 | MIT OR Unlicense | Andrew Gallant |
| [jiff-core](https://github.com/BurntSushi/jiff) | 0.1.1 | MIT OR Unlicense | Andrew Gallant |
| [jiff-static](https://github.com/BurntSushi/jiff) | 0.2.37 | MIT OR Unlicense | Andrew Gallant |
| [jiff-tzdb](https://github.com/BurntSushi/jiff) | 0.1.8 | MIT OR Unlicense | Andrew Gallant |
| [jiff-tzdb-platform](https://github.com/BurntSushi/jiff) | 0.1.3 | MIT OR Unlicense | Andrew Gallant |
| [jni](https://github.com/jni-rs/jni-rs) | 0.21.1 | Apache-2.0 OR MIT | Josh Chase |
| [jni-sys](https://github.com/jni-rs/jni-sys) | 0.3.1 | Apache-2.0 OR MIT | Steven Fackler |
| [jni-sys](https://github.com/jni-rs/jni-sys) | 0.4.1 | Apache-2.0 OR MIT | Steven Fackler; Robert Bragg |
| [jni-sys-macros](https://github.com/jni-rs/jni-sys) | 0.4.1 | Apache-2.0 OR MIT | Robert Bragg |
| [js-sys](https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/js-sys) | 0.3.105 | Apache-2.0 OR MIT | The wasm-bindgen Developers |
| [json-patch](https://github.com/idubrov/json-patch) | 3.0.1 | Apache-2.0 OR MIT | Ivan Dubrov |
| [jsonptr](https://github.com/chanced/jsonptr) | 0.6.3 | Apache-2.0 OR MIT | chance dinkins; André Sá de Mello |
| [keyboard-types](https://github.com/pyfisch/keyboard-types) | 0.7.0 | Apache-2.0 OR MIT | Pyfisch |
| libappindicator | 0.9.0 | Apache-2.0 OR MIT |  |
| libappindicator-sys | 0.9.0 | Apache-2.0 OR MIT |  |
| [libc](https://github.com/rust-lang/libc) | 0.2.189 | Apache-2.0 OR MIT |  |
| [libdbus-sys](https://github.com/diwic/dbus-rs) | 0.2.7 | Apache-2.0 OR MIT | David Henningsson |
| [libloading](https://github.com/nagisa/rust_libloading/) | 0.7.4 | ISC | Simonas Kazlauskas |
| [libredox](https://gitlab.redox-os.org/redox-os/libredox.git) | 0.1.24 | MIT | 4lDO2 |
| [libsqlite3-sys](https://github.com/rusqlite/rusqlite) | 0.38.2 | MIT | The rusqlite developers |
| [linux-raw-sys](https://github.com/sunfishcode/linux-raw-sys) | 0.12.1 | Apache-2.0 OR Apache-2.0 WITH LLVM-exception OR MIT | Dan Gohman |
| [litemap](https://github.com/unicode-org/icu4x) | 0.8.3 | Unicode-3.0 | The ICU4X Project Developers |
| [lock_api](https://github.com/Amanieu/parking_lot) | 0.4.14 | Apache-2.0 OR MIT | Amanieu d'Antras |
| [log](https://github.com/rust-lang/log) | 0.4.34 | Apache-2.0 OR MIT | The Rust Project Developers |
| [markup5ever](https://github.com/servo/html5ever) | 0.38.0 | Apache-2.0 OR MIT | The html5ever Project Developers |
| [memchr](https://github.com/BurntSushi/memchr) | 2.8.3 | MIT OR Unlicense | Andrew Gallant; bluss |
| [memoffset](https://github.com/Gilnaa/memoffset) | 0.9.1 | MIT | Gilad Naaman |
| [mime](https://github.com/hyperium/mime) | 0.3.17 | Apache-2.0 OR MIT | Sean McArthur |
| [miniz_oxide](https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide) | 0.8.9 | Apache-2.0 OR MIT OR Zlib | Frommi; oyvindln; Rich Geldreich richgel99@gmail.com |
| [miniz_oxide](https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide) | 0.9.1 | Apache-2.0 OR MIT OR Zlib | Frommi; oyvindln; Rich Geldreich richgel99@gmail.com |
| [mio](https://github.com/tokio-rs/mio) | 1.2.3 | MIT | Carl Lerche; Thomas de Zeeuw; Tokio Contributors |
| [moxcms](https://github.com/awxkee/moxcms.git) | 0.8.1 | Apache-2.0 OR BSD-3-Clause | Radzivon Bartoshyk |
| [muda](https://github.com/tauri-apps/muda) | 0.19.3 | Apache-2.0 OR MIT |  |
| [multiversion_no_op](https://github.com/hsivonen/multiversion_no_op) | 1.0.0 | Apache-2.0 OR MIT | Henri Sivonen |
| [ndk](https://github.com/rust-mobile/ndk) | 0.9.0 | Apache-2.0 OR MIT | The Rust Mobile contributors |
| [ndk-sys](https://github.com/rust-mobile/ndk) | 0.6.0+11769913 | Apache-2.0 OR MIT | The Rust Windowing contributors |
| [new_debug_unreachable](https://github.com/mbrubeck/rust-debug-unreachable) | 1.0.6 | MIT | Matt Brubeck; Jonathan Reem |
| [nix](https://github.com/nix-rust/nix) | 0.31.3 | MIT |  |
| [num-conv](https://github.com/jhpratt/num-conv) | 0.2.2 | Apache-2.0 OR MIT | Jacob Pratt |
| [num-traits](https://github.com/rust-num/num-traits) | 0.2.19 | Apache-2.0 OR MIT | The Rust Project Developers |
| [num_enum](https://github.com/illicitonion/num_enum) | 0.7.6 | Apache-2.0 OR BSD-3-Clause OR MIT | Daniel Wagner-Hall; Daniel Henry-Mantilla; Vincent Esche |
| [num_enum_derive](https://github.com/illicitonion/num_enum) | 0.7.6 | Apache-2.0 OR BSD-3-Clause OR MIT | Daniel Wagner-Hall; Daniel Henry-Mantilla; Vincent Esche |
| [objc2](https://github.com/madsmtm/objc2) | 0.6.4 | MIT | Mads Marquart |
| [objc2-app-kit](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib |  |
| [objc2-cloud-kit](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib |  |
| [objc2-core-data](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib |  |
| [objc2-core-foundation](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib |  |
| [objc2-core-graphics](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib |  |
| [objc2-core-image](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib |  |
| [objc2-core-location](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib |  |
| [objc2-core-text](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib |  |
| [objc2-encode](https://github.com/madsmtm/objc2) | 4.1.0 | MIT | Mads Marquart |
| [objc2-exception-helper](https://github.com/madsmtm/objc2) | 0.1.1 | Apache-2.0 OR MIT OR Zlib | Mads Marquart |
| [objc2-foundation](https://github.com/madsmtm/objc2) | 0.3.2 | MIT |  |
| [objc2-io-surface](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib |  |
| [objc2-quartz-core](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib |  |
| [objc2-ui-kit](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib |  |
| [objc2-user-notifications](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib |  |
| [objc2-web-kit](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib |  |
| [once_cell](https://github.com/matklad/once_cell) | 1.21.4 | Apache-2.0 OR MIT | Aleksey Kladov |
| [open](https://github.com/Byron/open-rs) | 5.4.4 | MIT | Sebastian Thiel |
| [option-ext](https://github.com/soc/option-ext.git) | 0.2.0 | MPL-2.0 | Simon Ochsenreither |
| [ordered-stream](https://github.com/danieldg/ordered-stream) | 0.2.0 | Apache-2.0 OR MIT | Daniel De Graaf; Zeeshan Ali Khan |
| [pango](https://github.com/gtk-rs/gtk-rs-core) | 0.18.3 | MIT | The gtk-rs Project Developers |
| [pango-sys](https://github.com/gtk-rs/gtk-rs-core) | 0.18.0 | MIT | The gtk-rs Project Developers |
| [parking](https://github.com/smol-rs/parking) | 2.2.1 | Apache-2.0 OR MIT | Stjepan Glavina; The Rust Project Developers |
| [parking_lot](https://github.com/Amanieu/parking_lot) | 0.12.5 | Apache-2.0 OR MIT | Amanieu d'Antras |
| [parking_lot_core](https://github.com/Amanieu/parking_lot) | 0.9.12 | Apache-2.0 OR MIT | Amanieu d'Antras |
| [percent-encoding](https://github.com/servo/rust-url/) | 2.3.2 | Apache-2.0 OR MIT | The rust-url developers |
| [phf](https://github.com/rust-phf/rust-phf) | 0.11.3 | MIT | Steven Fackler |
| [phf](https://github.com/rust-phf/rust-phf) | 0.13.1 | MIT | Steven Fackler |
| [phf_generator](https://github.com/rust-phf/rust-phf) | 0.13.1 | MIT | Steven Fackler |
| [phf_macros](https://github.com/rust-phf/rust-phf) | 0.13.1 | MIT | Steven Fackler |
| [phf_shared](https://github.com/rust-phf/rust-phf) | 0.11.3 | MIT | Steven Fackler |
| [phf_shared](https://github.com/rust-phf/rust-phf) | 0.13.1 | MIT | Steven Fackler |
| [pin-project-lite](https://github.com/taiki-e/pin-project-lite) | 0.2.17 | Apache-2.0 OR MIT |  |
| [piper](https://github.com/smol-rs/piper) | 0.2.5 | Apache-2.0 OR MIT | Stjepan Glavina; John Nunley |
| [plist](https://github.com/ebarnard/rust-plist/) | 1.10.1 | MIT | Ed Barnard |
| [png](https://github.com/image-rs/image-png) | 0.17.16 | Apache-2.0 OR MIT | The image-rs Developers |
| [png](https://github.com/image-rs/image-png) | 0.18.1 | Apache-2.0 OR MIT | The image-rs Developers |
| [polling](https://github.com/smol-rs/polling) | 3.11.0 | Apache-2.0 OR MIT | Stjepan Glavina; John Nunley |
| [portable-atomic](https://github.com/taiki-e/portable-atomic) | 1.15.0 | Apache-2.0 OR MIT |  |
| [portable-atomic-util](https://github.com/taiki-e/portable-atomic-util) | 0.2.8 | Apache-2.0 OR MIT |  |
| [potential_utf](https://github.com/unicode-org/icu4x) | 0.1.6 | Unicode-3.0 | The ICU4X Project Developers |
| [powerfmt](https://github.com/jhpratt/powerfmt) | 0.2.0 | Apache-2.0 OR MIT | Jacob Pratt |
| [precomputed-hash](https://github.com/emilio/precomputed-hash) | 0.1.1 | MIT | Emilio Cobos Álvarez |
| [proc-macro-crate](https://github.com/bkchr/proc-macro-crate) | 1.3.1 | Apache-2.0 OR MIT | Bastian Köcher |
| [proc-macro-crate](https://github.com/bkchr/proc-macro-crate) | 2.0.2 | Apache-2.0 OR MIT | Bastian Köcher |
| [proc-macro-crate](https://github.com/bkchr/proc-macro-crate) | 3.5.0 | Apache-2.0 OR MIT | Bastian Köcher |
| [proc-macro-error](https://gitlab.com/CreepySkeleton/proc-macro-error) | 1.0.4 | Apache-2.0 OR MIT | CreepySkeleton |
| [proc-macro-error-attr](https://gitlab.com/CreepySkeleton/proc-macro-error) | 1.0.4 | Apache-2.0 OR MIT | CreepySkeleton |
| [proc-macro2](https://github.com/dtolnay/proc-macro2) | 1.0.107 | Apache-2.0 OR MIT | David Tolnay; Alex Crichton |
| [pxfm](https://github.com/awxkee/pxfm) | 0.1.30 | Apache-2.0 OR BSD-3-Clause | Radzivon Bartoshyk |
| [quick-error](http://github.com/tailhook/quick-error) | 2.0.1 | Apache-2.0 OR MIT | Paul Colomiets; Colin Kiegel |
| [quick-xml](https://github.com/tafia/quick-xml) | 0.42.0 | MIT |  |
| [quote](https://github.com/dtolnay/quote) | 1.0.47 | Apache-2.0 OR MIT | David Tolnay |
| [r-efi](https://github.com/r-efi/r-efi) | 5.3.0 | Apache-2.0 OR LGPL-2.1-or-later OR MIT |  |
| [r-efi](https://github.com/r-efi/r-efi) | 6.0.0 | Apache-2.0 OR LGPL-2.1-or-later OR MIT |  |
| [raw-window-handle](https://github.com/rust-windowing/raw-window-handle) | 0.6.2 | Apache-2.0 OR MIT OR Zlib | Osspial |
| [redox_syscall](https://gitlab.redox-os.org/redox-os/syscall) | 0.5.18 | MIT | Jeremy Soller |
| [redox_users](https://gitlab.redox-os.org/redox-os/users) | 0.5.3 | MIT | Jose Narvaez; Wesley Hershberger |
| [ref-cast](https://github.com/dtolnay/ref-cast) | 1.0.27 | Apache-2.0 OR MIT | David Tolnay |
| [ref-cast-impl](https://github.com/dtolnay/ref-cast) | 1.0.27 | Apache-2.0 OR MIT | David Tolnay |
| [regex](https://github.com/rust-lang/regex) | 1.13.1 | Apache-2.0 OR MIT | The Rust Project Developers; Andrew Gallant |
| [regex-automata](https://github.com/rust-lang/regex) | 0.4.18 | Apache-2.0 OR MIT | The Rust Project Developers; Andrew Gallant |
| [regex-syntax](https://github.com/rust-lang/regex) | 0.8.11 | Apache-2.0 OR MIT | The Rust Project Developers; Andrew Gallant |
| [reqwest](https://github.com/seanmonstar/reqwest) | 0.13.5 | Apache-2.0 OR MIT | Sean McArthur |
| [rfd](https://github.com/PolyMeilex/rfd) | 0.16.0 | MIT | Poly |
| [roxmltree](https://github.com/RazrFalcon/roxmltree) | 0.21.3 | MIT OR Apache-2.0 | Yevhenii Reizner |
| rsqlite-vfs | 0.1.1 | MIT |  |
| [rusqlite](https://github.com/rusqlite/rusqlite) | 0.40.2 | MIT | The rusqlite developers |
| [rustc-hash](https://github.com/rust-lang/rustc-hash) | 2.1.3 | Apache-2.0 OR MIT | The Rust Project Developers |
| [rustix](https://github.com/bytecodealliance/rustix) | 1.1.5 | Apache-2.0 OR Apache-2.0 WITH LLVM-exception OR MIT | Dan Gohman; Jakub Konka |
| [rustversion](https://github.com/dtolnay/rustversion) | 1.0.23 | Apache-2.0 OR MIT | David Tolnay |
| [same-file](https://github.com/BurntSushi/same-file) | 1.0.6 | MIT OR Unlicense | Andrew Gallant |
| [schemars](https://github.com/GREsau/schemars) | 0.8.22 | MIT | Graham Esau |
| [schemars](https://github.com/GREsau/schemars) | 0.9.0 | MIT | Graham Esau |
| [schemars](https://github.com/GREsau/schemars) | 1.2.2 | MIT | Graham Esau |
| [schemars_derive](https://github.com/GREsau/schemars) | 0.8.22 | MIT | Graham Esau |
| [scopeguard](https://github.com/bluss/scopeguard) | 1.2.0 | Apache-2.0 OR MIT | bluss |
| [selectors](https://github.com/servo/stylo) | 0.36.1 | MPL-2.0 | The Servo Project Developers |
| [semver](https://github.com/dtolnay/semver) | 1.0.28 | Apache-2.0 OR MIT | David Tolnay |
| [serde](https://github.com/serde-rs/serde) | 1.0.229 | Apache-2.0 OR MIT | Erick Tryzelaar; David Tolnay |
| [serde-untagged](https://github.com/dtolnay/serde-untagged) | 0.1.9 | Apache-2.0 OR MIT | David Tolnay |
| [serde_core](https://github.com/serde-rs/serde) | 1.0.229 | Apache-2.0 OR MIT | Erick Tryzelaar; David Tolnay |
| [serde_derive](https://github.com/serde-rs/serde) | 1.0.229 | Apache-2.0 OR MIT | Erick Tryzelaar; David Tolnay |
| [serde_derive_internals](https://github.com/serde-rs/serde) | 0.29.1 | Apache-2.0 OR MIT | Erick Tryzelaar; David Tolnay |
| [serde_json](https://github.com/serde-rs/json) | 1.0.151 | Apache-2.0 OR MIT | Erick Tryzelaar; David Tolnay |
| [serde_repr](https://github.com/dtolnay/serde-repr) | 0.1.21 | Apache-2.0 OR MIT | David Tolnay |
| [serde_spanned](https://github.com/toml-rs/toml) | 0.6.9 | Apache-2.0 OR MIT |  |
| [serde_spanned](https://github.com/toml-rs/toml) | 1.1.1 | Apache-2.0 OR MIT |  |
| [serde_with](https://github.com/jonasbb/serde_with/) | 3.23.0 | Apache-2.0 OR MIT | Jonas Bushart; Marcin Kaźmierczak |
| [serde_with_macros](https://github.com/jonasbb/serde_with/) | 3.23.0 | Apache-2.0 OR MIT | Jonas Bushart |
| [serialize-to-javascript](https://github.com/chippers/serialize-to-javascript) | 0.1.2 | Apache-2.0 OR MIT | Chip Reed |
| [serialize-to-javascript-impl](https://github.com/chippers/serialize-to-javascript) | 0.1.2 | Apache-2.0 OR MIT | Chip Reed |
| [servo_arc](https://github.com/servo/stylo) | 0.4.3 | Apache-2.0 OR MIT | The Servo Project Developers |
| [sha1_smol](https://github.com/mitsuhiko/sha1-smol) | 1.0.1 | BSD-3-Clause | Armin Ronacher |
| [sha2](https://github.com/RustCrypto/hashes) | 0.10.9 | Apache-2.0 OR MIT | RustCrypto Developers |
| [signal-hook-registry](https://github.com/vorner/signal-hook) | 1.4.8 | Apache-2.0 OR MIT | Michal 'vorner' Vaner; Masaki Hara |
| [simd-adler32](https://github.com/mcountryman/simd-adler32) | 0.3.10 | MIT | Marvin Countryman |
| [simdutf8](https://github.com/rusticstuff/simdutf8) | 0.1.5 | MIT OR Apache-2.0 | Hans Kratz |
| [siphasher](https://github.com/jedisct1/rust-siphash) | 1.0.3 | Apache-2.0 OR MIT | Frank Denis |
| [slab](https://github.com/tokio-rs/slab) | 0.4.12 | MIT | Carl Lerche |
| [smallvec](https://github.com/servo/rust-smallvec) | 1.16.1 | Apache-2.0 OR MIT | The Servo Project Developers |
| [socket2](https://github.com/rust-lang/socket2) | 0.6.5 | Apache-2.0 OR MIT | Alex Crichton; Thomas de Zeeuw |
| [softbuffer](https://github.com/rust-windowing/softbuffer) | 0.4.8 | Apache-2.0 OR MIT |  |
| [soup3](https://gitlab.gnome.org/World/Rust/soup3-rs) | 0.5.0 | MIT |  |
| [soup3-sys](https://gitlab.gnome.org/World/Rust/soup3-rs) | 0.5.0 | MIT | The Gtk-rs Project Developers |
| [sqlite-wasm-rs](https://github.com/Spxg/sqlite-wasm-rs) | 0.5.5 | MIT | Spxg |
| [stable_deref_trait](https://github.com/storyyeller/stable_deref_trait) | 1.2.1 | Apache-2.0 OR MIT | Robert Grosse |
| [static_assertions](https://github.com/nvzqz/static-assertions-rs) | 1.1.0 | MIT OR Apache-2.0 | Nikolai Vazquez |
| [string_cache](https://github.com/servo/string-cache) | 0.9.0 | Apache-2.0 OR MIT | The Servo Project Developers |
| [strsim](https://github.com/rapidfuzz/strsim-rs) | 0.11.1 | MIT | Danny Guo; maxbachmann |
| [swift-rs](https://github.com/Brendonovich/swift-rs) | 1.0.8 | Apache-2.0 OR MIT | The swift-rs contributors |
| [syn](https://github.com/dtolnay/syn) | 1.0.109 | Apache-2.0 OR MIT | David Tolnay |
| [syn](https://github.com/dtolnay/syn) | 2.0.119 | Apache-2.0 OR MIT | David Tolnay |
| [syn](https://github.com/dtolnay/syn) | 3.0.6 | Apache-2.0 OR MIT | David Tolnay |
| [sync_wrapper](https://github.com/Actyx/sync_wrapper) | 1.0.2 | Apache-2.0 | Actyx AG |
| [synstructure](https://github.com/mystor/synstructure) | 0.14.0 | MIT | Nika Layzell |
| [tao](https://github.com/tauri-apps/tao) | 0.35.3 | Apache-2.0 | Tauri Programme within The Commons Conservancy; The winit contributors |
| [tao-macros](https://github.com/tauri-apps/tao) | 0.1.4 | Apache-2.0 OR MIT | Tauri Programme within The Commons Conservancy |
| [tauri](https://github.com/tauri-apps/tauri) | 2.11.5 | Apache-2.0 OR MIT | Tauri Programme within The Commons Conservancy |
| [tauri-codegen](https://github.com/tauri-apps/tauri) | 2.6.3 | Apache-2.0 OR MIT | Tauri Programme within The Commons Conservancy |
| [tauri-macros](https://github.com/tauri-apps/tauri) | 2.6.3 | Apache-2.0 OR MIT | Tauri Programme within The Commons Conservancy |
| [tauri-plugin-dialog](https://github.com/tauri-apps/plugins-workspace) | 2.7.3 | Apache-2.0 OR MIT | Tauri Programme within The Commons Conservancy |
| [tauri-plugin-fs](https://github.com/tauri-apps/plugins-workspace) | 2.5.2 | Apache-2.0 OR MIT | Tauri Programme within The Commons Conservancy |
| [tauri-plugin-opener](https://github.com/tauri-apps/plugins-workspace) | 2.5.5 | Apache-2.0 OR MIT | Tauri Programme within The Commons Conservancy |
| [tauri-plugin-single-instance](https://github.com/tauri-apps/plugins-workspace) | 2.4.5 | Apache-2.0 OR MIT | Tauri Programme within The Commons Conservancy |
| [tauri-runtime](https://github.com/tauri-apps/tauri) | 2.11.3 | Apache-2.0 OR MIT | Tauri Programme within The Commons Conservancy |
| [tauri-runtime-wry](https://github.com/tauri-apps/tauri) | 2.11.4 | Apache-2.0 OR MIT | Tauri Programme within The Commons Conservancy |
| [tauri-utils](https://github.com/tauri-apps/tauri) | 2.9.3 | Apache-2.0 OR MIT | Tauri Programme within The Commons Conservancy |
| [tempfile](https://github.com/Stebalien/tempfile) | 3.27.0 | Apache-2.0 OR MIT | Steven Allen; The Rust Project Developers; Ashley Mannix; Jason White |
| [tendril](https://github.com/servo/html5ever) | 0.5.1 | Apache-2.0 OR MIT | Keegan McAllister; Simon Sapin; Chris Morgan |
| [thiserror](https://github.com/dtolnay/thiserror) | 1.0.69 | Apache-2.0 OR MIT | David Tolnay |
| [thiserror](https://github.com/dtolnay/thiserror) | 2.0.20 | Apache-2.0 OR MIT | David Tolnay |
| [thiserror-impl](https://github.com/dtolnay/thiserror) | 1.0.69 | Apache-2.0 OR MIT | David Tolnay |
| [thiserror-impl](https://github.com/dtolnay/thiserror) | 2.0.20 | Apache-2.0 OR MIT | David Tolnay |
| [time](https://github.com/time-rs/time) | 0.3.55 | Apache-2.0 OR MIT | Jacob Pratt; Time contributors |
| [time-core](https://github.com/time-rs/time) | 0.1.9 | Apache-2.0 OR MIT | Jacob Pratt; Time contributors |
| [time-macros](https://github.com/time-rs/time) | 0.2.32 | Apache-2.0 OR MIT | Jacob Pratt; Time contributors |
| [tinystr](https://github.com/unicode-org/icu4x) | 0.8.4 | Unicode-3.0 | The ICU4X Project Developers |
| [tinyvec](https://github.com/Lokathor/tinyvec) | 1.13.3 | Apache-2.0 OR MIT OR Zlib | Lokathor |
| [tokio](https://github.com/tokio-rs/tokio) | 1.53.1 | MIT | Tokio Contributors |
| [tokio-util](https://github.com/tokio-rs/tokio) | 0.7.19 | MIT | Tokio Contributors |
| [toml](https://github.com/toml-rs/toml) | 1.1.6+spec-1.1.0 | Apache-2.0 OR MIT |  |
| [toml_datetime](https://github.com/toml-rs/toml) | 0.6.3 | Apache-2.0 OR MIT | Alex Crichton |
| [toml_datetime](https://github.com/toml-rs/toml) | 1.1.1+spec-1.1.0 | Apache-2.0 OR MIT |  |
| [toml_edit](https://github.com/toml-rs/toml) | 0.19.15 | Apache-2.0 OR MIT | Andronik Ordian; Ed Page |
| [toml_edit](https://github.com/toml-rs/toml) | 0.20.2 | Apache-2.0 OR MIT | Andronik Ordian; Ed Page |
| [toml_edit](https://github.com/toml-rs/toml) | 0.25.15+spec-1.1.0 | Apache-2.0 OR MIT |  |
| [toml_parser](https://github.com/toml-rs/toml) | 1.1.3+spec-1.1.0 | Apache-2.0 OR MIT |  |
| [toml_writer](https://github.com/toml-rs/toml) | 1.1.2+spec-1.1.0 | Apache-2.0 OR MIT |  |
| [tower](https://github.com/tower-rs/tower) | 0.5.3 | MIT | Tower Maintainers |
| [tower-http](https://github.com/tower-rs/tower-http) | 0.6.11 | MIT | Tower Maintainers |
| [tower-layer](https://github.com/tower-rs/tower) | 0.3.3 | MIT | Tower Maintainers |
| [tower-service](https://github.com/tower-rs/tower) | 0.3.3 | MIT | Tower Maintainers |
| [tracing](https://github.com/tokio-rs/tracing) | 0.1.44 | MIT | Eliza Weisman; Tokio Contributors |
| [tracing-attributes](https://github.com/tokio-rs/tracing) | 0.1.31 | MIT | Tokio Contributors; Eliza Weisman; David Barsky |
| [tracing-core](https://github.com/tokio-rs/tracing) | 0.1.36 | MIT | Tokio Contributors |
| [tray-icon](https://github.com/tauri-apps/tray-icon) | 0.24.2 | Apache-2.0 OR MIT |  |
| [try-lock](https://github.com/seanmonstar/try-lock) | 0.2.5 | MIT | Sean McArthur |
| [typed-path](https://github.com/chipsenkbeil/typed-path) | 0.13.0 | MIT OR Apache-2.0 | Chip Senkbeil |
| [typeid](https://github.com/dtolnay/typeid) | 1.0.3 | Apache-2.0 OR MIT | David Tolnay |
| [typenum](https://github.com/paholg/typenum) | 1.20.1 | Apache-2.0 OR MIT |  |
| [uds_windows](https://github.com/haraldh/rust_uds_windows) | 1.2.1 | MIT | Azure IoT Edge Devs; Harald Hoyer |
| [unic-char-property](https://github.com/open-i18n/rust-unic/) | 0.9.0 | Apache-2.0 OR MIT | The UNIC Project Developers |
| [unic-char-range](https://github.com/open-i18n/rust-unic/) | 0.9.0 | Apache-2.0 OR MIT | The UNIC Project Developers |
| [unic-common](https://github.com/open-i18n/rust-unic/) | 0.9.0 | Apache-2.0 OR MIT | The UNIC Project Developers |
| [unic-ucd-ident](https://github.com/open-i18n/rust-unic/) | 0.9.0 | Apache-2.0 OR MIT | The UNIC Project Developers |
| [unic-ucd-version](https://github.com/open-i18n/rust-unic/) | 0.9.0 | Apache-2.0 OR MIT | The UNIC Project Developers |
| [unicode-ident](https://github.com/dtolnay/unicode-ident) | 1.0.26 | (Apache-2.0 OR MIT) AND Unicode-3.0 | David Tolnay |
| [unicode-segmentation](https://github.com/unicode-rs/unicode-segmentation) | 1.13.3 | Apache-2.0 OR MIT | kwantam; Manish Goregaokar |
| [url](https://github.com/servo/rust-url) | 2.5.8 | Apache-2.0 OR MIT | The rust-url developers |
| [urlpattern](https://github.com/denoland/rust-urlpattern) | 0.3.0 | MIT | the Deno authors; crowlKats |
| [utf8_iter](https://github.com/hsivonen/utf8_iter) | 1.0.4 | Apache-2.0 OR MIT | Henri Sivonen |
| [uuid](https://github.com/uuid-rs/uuid) | 1.26.1 | Apache-2.0 OR MIT | Ashley Mannix; Dylan DPC; Hunar Roop Kahlon |
| [walkdir](https://github.com/BurntSushi/walkdir) | 2.5.0 | MIT OR Unlicense | Andrew Gallant |
| [want](https://github.com/seanmonstar/want) | 0.3.1 | MIT | Sean McArthur |
| [wasi](https://github.com/bytecodealliance/wasi) | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 OR Apache-2.0 WITH LLVM-exception OR MIT | The Cranelift Project Developers |
| [wasip2](https://github.com/bytecodealliance/wasi-rs) | 1.0.4+wasi-0.2.12 | Apache-2.0 OR Apache-2.0 WITH LLVM-exception OR MIT |  |
| [wasm-bindgen](https://github.com/wasm-bindgen/wasm-bindgen) | 0.2.128 | Apache-2.0 OR MIT | The wasm-bindgen Developers |
| [wasm-bindgen-futures](https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/futures) | 0.4.78 | Apache-2.0 OR MIT | The wasm-bindgen Developers |
| [wasm-bindgen-macro](https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/macro) | 0.2.128 | Apache-2.0 OR MIT | The wasm-bindgen Developers |
| [wasm-bindgen-macro-support](https://github.com/wasm-bindgen/wasm-bindgen/tree/main/crates/macro-support) | 0.2.128 | Apache-2.0 OR MIT | The wasm-bindgen Developers |
| [wasm-bindgen-shared](https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/shared) | 0.2.128 | Apache-2.0 OR MIT | The wasm-bindgen Developers |
| [wasm-streams](https://github.com/MattiasBuelens/wasm-streams/) | 0.5.0 | Apache-2.0 OR MIT | Mattias Buelens |
| [web-sys](https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/web-sys) | 0.3.105 | Apache-2.0 OR MIT | The wasm-bindgen Developers |
| [web_atoms](https://github.com/servo/html5ever) | 0.2.6 | Apache-2.0 OR MIT | The html5ever Project Developers |
| [webkit2gtk](https://github.com/tauri-apps/webkit2gtk-rs) | 2.0.2 | MIT |  |
| [webkit2gtk-sys](https://github.com/tauri-apps/webkit2gtk-rs) | 2.0.2 | MIT |  |
| [webview2-com](https://github.com/wravery/webview2-rs) | 0.38.2 | MIT |  |
| [webview2-com-macros](https://github.com/wravery/webview2-rs) | 0.8.1 | MIT |  |
| [webview2-com-sys](https://github.com/wravery/webview2-rs) | 0.38.2 | MIT |  |
| [weezl](https://github.com/image-rs/weezl) | 0.1.12 | Apache-2.0 OR MIT | The image-rs Developers |
| [whatlang](https://github.com/greyblake/whatlang-rs) | 0.18.0 | MIT | Serhii Potapov |
| [winapi](https://github.com/retep998/winapi-rs) | 0.3.9 | Apache-2.0 OR MIT | Peter Atashian |
| [winapi-i686-pc-windows-gnu](https://github.com/retep998/winapi-rs) | 0.4.0 | Apache-2.0 OR MIT | Peter Atashian |
| [winapi-util](https://github.com/BurntSushi/winapi-util) | 0.1.11 | MIT OR Unlicense | Andrew Gallant |
| [winapi-x86_64-pc-windows-gnu](https://github.com/retep998/winapi-rs) | 0.4.0 | Apache-2.0 OR MIT | Peter Atashian |
| [window-vibrancy](https://github.com/tauri-apps/tauri-plugin-vibrancy) | 0.6.0 | Apache-2.0 OR MIT | Tauri Programme within The Commons Conservancy |
| [windows](https://github.com/microsoft/windows-rs) | 0.61.3 | Apache-2.0 OR MIT | Microsoft |
| [windows-collections](https://github.com/microsoft/windows-rs) | 0.2.0 | Apache-2.0 OR MIT |  |
| [windows-core](https://github.com/microsoft/windows-rs) | 0.61.2 | Apache-2.0 OR MIT | Microsoft |
| [windows-core](https://github.com/microsoft/windows-rs) | 0.62.2 | Apache-2.0 OR MIT |  |
| [windows-future](https://github.com/microsoft/windows-rs) | 0.2.1 | Apache-2.0 OR MIT |  |
| [windows-implement](https://github.com/microsoft/windows-rs) | 0.60.2 | Apache-2.0 OR MIT |  |
| [windows-interface](https://github.com/microsoft/windows-rs) | 0.59.3 | Apache-2.0 OR MIT |  |
| [windows-link](https://github.com/microsoft/windows-rs) | 0.1.3 | Apache-2.0 OR MIT | Microsoft |
| [windows-link](https://github.com/microsoft/windows-rs) | 0.2.1 | Apache-2.0 OR MIT |  |
| [windows-numerics](https://github.com/microsoft/windows-rs) | 0.2.0 | Apache-2.0 OR MIT |  |
| [windows-result](https://github.com/microsoft/windows-rs) | 0.3.4 | Apache-2.0 OR MIT | Microsoft |
| [windows-result](https://github.com/microsoft/windows-rs) | 0.4.1 | Apache-2.0 OR MIT |  |
| [windows-strings](https://github.com/microsoft/windows-rs) | 0.4.2 | Apache-2.0 OR MIT | Microsoft |
| [windows-strings](https://github.com/microsoft/windows-rs) | 0.5.1 | Apache-2.0 OR MIT |  |
| [windows-sys](https://github.com/microsoft/windows-rs) | 0.45.0 | Apache-2.0 OR MIT | Microsoft |
| [windows-sys](https://github.com/microsoft/windows-rs) | 0.59.0 | Apache-2.0 OR MIT | Microsoft |
| [windows-sys](https://github.com/microsoft/windows-rs) | 0.60.2 | Apache-2.0 OR MIT | Microsoft |
| [windows-sys](https://github.com/microsoft/windows-rs) | 0.61.2 | Apache-2.0 OR MIT |  |
| [windows-targets](https://github.com/microsoft/windows-rs) | 0.42.2 | Apache-2.0 OR MIT | Microsoft |
| [windows-targets](https://github.com/microsoft/windows-rs) | 0.52.6 | Apache-2.0 OR MIT | Microsoft |
| [windows-targets](https://github.com/microsoft/windows-rs) | 0.53.5 | Apache-2.0 OR MIT |  |
| [windows-threading](https://github.com/microsoft/windows-rs) | 0.1.0 | Apache-2.0 OR MIT | Microsoft |
| [windows-version](https://github.com/microsoft/windows-rs) | 0.1.7 | Apache-2.0 OR MIT |  |
| [windows_aarch64_gnullvm](https://github.com/microsoft/windows-rs) | 0.42.2 | Apache-2.0 OR MIT | Microsoft |
| [windows_aarch64_gnullvm](https://github.com/microsoft/windows-rs) | 0.52.6 | Apache-2.0 OR MIT | Microsoft |
| [windows_aarch64_gnullvm](https://github.com/microsoft/windows-rs) | 0.53.1 | Apache-2.0 OR MIT |  |
| [windows_aarch64_msvc](https://github.com/microsoft/windows-rs) | 0.42.2 | Apache-2.0 OR MIT | Microsoft |
| [windows_aarch64_msvc](https://github.com/microsoft/windows-rs) | 0.52.6 | Apache-2.0 OR MIT | Microsoft |
| [windows_aarch64_msvc](https://github.com/microsoft/windows-rs) | 0.53.1 | Apache-2.0 OR MIT |  |
| [windows_i686_gnu](https://github.com/microsoft/windows-rs) | 0.42.2 | Apache-2.0 OR MIT | Microsoft |
| [windows_i686_gnu](https://github.com/microsoft/windows-rs) | 0.52.6 | Apache-2.0 OR MIT | Microsoft |
| [windows_i686_gnu](https://github.com/microsoft/windows-rs) | 0.53.1 | Apache-2.0 OR MIT |  |
| [windows_i686_gnullvm](https://github.com/microsoft/windows-rs) | 0.52.6 | Apache-2.0 OR MIT | Microsoft |
| [windows_i686_gnullvm](https://github.com/microsoft/windows-rs) | 0.53.1 | Apache-2.0 OR MIT |  |
| [windows_i686_msvc](https://github.com/microsoft/windows-rs) | 0.42.2 | Apache-2.0 OR MIT | Microsoft |
| [windows_i686_msvc](https://github.com/microsoft/windows-rs) | 0.52.6 | Apache-2.0 OR MIT | Microsoft |
| [windows_i686_msvc](https://github.com/microsoft/windows-rs) | 0.53.1 | Apache-2.0 OR MIT |  |
| [windows_x86_64_gnu](https://github.com/microsoft/windows-rs) | 0.42.2 | Apache-2.0 OR MIT | Microsoft |
| [windows_x86_64_gnu](https://github.com/microsoft/windows-rs) | 0.52.6 | Apache-2.0 OR MIT | Microsoft |
| [windows_x86_64_gnu](https://github.com/microsoft/windows-rs) | 0.53.1 | Apache-2.0 OR MIT |  |
| [windows_x86_64_gnullvm](https://github.com/microsoft/windows-rs) | 0.42.2 | Apache-2.0 OR MIT | Microsoft |
| [windows_x86_64_gnullvm](https://github.com/microsoft/windows-rs) | 0.52.6 | Apache-2.0 OR MIT | Microsoft |
| [windows_x86_64_gnullvm](https://github.com/microsoft/windows-rs) | 0.53.1 | Apache-2.0 OR MIT |  |
| [windows_x86_64_msvc](https://github.com/microsoft/windows-rs) | 0.42.2 | Apache-2.0 OR MIT | Microsoft |
| [windows_x86_64_msvc](https://github.com/microsoft/windows-rs) | 0.52.6 | Apache-2.0 OR MIT | Microsoft |
| [windows_x86_64_msvc](https://github.com/microsoft/windows-rs) | 0.53.1 | Apache-2.0 OR MIT |  |
| [winnow](https://github.com/winnow-rs/winnow) | 0.5.40 | MIT |  |
| [winnow](https://github.com/winnow-rs/winnow) | 1.0.4 | MIT |  |
| [wit-bindgen](https://github.com/bytecodealliance/wit-bindgen) | 0.57.1 | Apache-2.0 OR Apache-2.0 WITH LLVM-exception OR MIT | Alex Crichton |
| [writeable](https://github.com/unicode-org/icu4x) | 0.6.4 | Unicode-3.0 | The ICU4X Project Developers |
| [wry](https://github.com/tauri-apps/wry) | 0.55.1 | Apache-2.0 OR MIT | Tauri Programme within The Commons Conservancy |
| [x11](https://github.com/AltF02/x11-rs.git) | 2.21.0 | MIT | daggerbot; Erle Pereira; AltF02 |
| [x11-dl](https://github.com/AltF02/x11-rs.git) | 2.21.0 | MIT | daggerbot; Erle Pereira; AltF02 |
| [yoke](https://github.com/unicode-org/icu4x) | 0.8.3 | Unicode-3.0 | Manish Goregaokar |
| [yoke-derive](https://github.com/unicode-org/icu4x) | 0.8.3 | Unicode-3.0 | Manish Goregaokar |
| [zbus](https://github.com/z-galaxy/zbus/) | 5.19.0 | MIT | Zeeshan Ali Khan |
| [zbus_macros](https://github.com/z-galaxy/zbus/) | 5.19.0 | MIT | Marc-André Lureau; Zeeshan Ali Khan |
| [zbus_names](https://github.com/z-galaxy/zbus/) | 4.3.4 | MIT | Zeeshan Ali Khan |
| [zcheapstr](https://github.com/z-galaxy/zcheapstr/) | 1.1.0 | MIT | Zeeshan Ali Khan |
| [zerocopy](https://github.com/google/zerocopy) | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |  |
| [zerocopy-derive](https://github.com/google/zerocopy) | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |  |
| [zerofrom](https://github.com/unicode-org/icu4x) | 0.1.8 | Unicode-3.0 | The ICU4X Project Developers |
| [zerofrom-derive](https://github.com/unicode-org/icu4x) | 0.1.8 | Unicode-3.0 | Manish Goregaokar |
| [zeroize](https://github.com/RustCrypto/utils) | 1.9.2 | Apache-2.0 OR MIT | The RustCrypto Project Developers |
| [zeroize_derive](https://github.com/RustCrypto/utils) | 1.5.0 | Apache-2.0 OR MIT | The RustCrypto Project Developers |
| [zerotrie](https://github.com/unicode-org/icu4x) | 0.2.5 | Unicode-3.0 | The ICU4X Project Developers |
| [zerovec](https://github.com/unicode-org/icu4x) | 0.11.8 | Unicode-3.0 | The ICU4X Project Developers |
| [zerovec-derive](https://github.com/unicode-org/icu4x) | 0.11.6 | Unicode-3.0 | Manish Goregaokar |
| [zip](https://github.com/zip-rs/zip2) | 9.9.0 | MIT | Mathijs van de Nes; Marli Frost; Ryan Levick; Chris Hennick |
| [zlib-rs](https://github.com/trifectatechfoundation/zlib-rs) | 0.6.8 | Zlib |  |
| [zmij](https://github.com/dtolnay/zmij) | 1.0.23 | MIT | David Tolnay |
| [zune-core](https://github.com/etemesi254/zune-image) | 0.5.3 | Apache-2.0 OR MIT OR Zlib |  |
| [zune-jpeg](https://github.com/etemesi254/zune-image/tree/dev/crates/zune-jpeg) | 0.5.15 | Apache-2.0 OR MIT OR Zlib | caleb |
| [zvariant](https://github.com/z-galaxy/zbus/) | 5.15.0 | MIT | Zeeshan Ali Khan |
| [zvariant_derive](https://github.com/z-galaxy/zbus/) | 5.15.0 | MIT | Zeeshan Ali Khan |
| [zvariant_utils](https://github.com/z-galaxy/zbus/) | 4.2.0 | MIT | Zeeshan Ali Khan; turbocooler |

## Licence texts

### MIT

The copyright holders are those named in the lists above.

```
MIT License

Copyright (c) <year> <copyright holders>

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and
associated documentation files (the "Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the
following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial
portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT
LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO
EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER
IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE
USE OR OTHER DEALINGS IN THE SOFTWARE.
```

### Apache-2.0

```
Apache License
Version 2.0, January 2004
http://www.apache.org/licenses/

TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

1. Definitions.

"License" shall mean the terms and conditions for use, reproduction, and distribution as defined by Sections 1 through 9 of this document.

"Licensor" shall mean the copyright owner or entity authorized by the copyright owner that is granting the License.

"Legal Entity" shall mean the union of the acting entity and all other entities that control, are controlled by, or are under common control with that entity. For the purposes of this definition, "control" means (i) the power, direct or indirect, to cause the direction or management of such entity, whether by contract or otherwise, or (ii) ownership of fifty percent (50%) or more of the outstanding shares, or (iii) beneficial ownership of such entity.

"You" (or "Your") shall mean an individual or Legal Entity exercising permissions granted by this License.

"Source" form shall mean the preferred form for making modifications, including but not limited to software source code, documentation source, and configuration files.

"Object" form shall mean any form resulting from mechanical transformation or translation of a Source form, including but not limited to compiled object code, generated documentation, and conversions to other media types.

"Work" shall mean the work of authorship, whether in Source or Object form, made available under the License, as indicated by a copyright notice that is included in or attached to the work (an example is provided in the Appendix below).

"Derivative Works" shall mean any work, whether in Source or Object form, that is based on (or derived from) the Work and for which the editorial revisions, annotations, elaborations, or other modifications represent, as a whole, an original work of authorship. For the purposes of this License, Derivative Works shall not include works that remain separable from, or merely link (or bind by name) to the interfaces of, the Work and Derivative Works thereof.

"Contribution" shall mean any work of authorship, including the original version of the Work and any modifications or additions to that Work or Derivative Works thereof, that is intentionally submitted to Licensor for inclusion in the Work by the copyright owner or by an individual or Legal Entity authorized to submit on behalf of the copyright owner. For the purposes of this definition, "submitted" means any form of electronic, verbal, or written communication sent to the Licensor or its representatives, including but not limited to communication on electronic mailing lists, source code control systems, and issue tracking systems that are managed by, or on behalf of, the Licensor for the purpose of discussing and improving the Work, but excluding communication that is conspicuously marked or otherwise designated in writing by the copyright owner as "Not a Contribution."

"Contributor" shall mean Licensor and any individual or Legal Entity on behalf of whom a Contribution has been received by Licensor and subsequently incorporated within the Work.

2. Grant of Copyright License. Subject to the terms and conditions of this License, each Contributor hereby grants to You a perpetual, worldwide, non-exclusive, no-charge, royalty-free, irrevocable copyright license to reproduce, prepare Derivative Works of, publicly display, publicly perform, sublicense, and distribute the Work and such Derivative Works in Source or Object form.

3. Grant of Patent License. Subject to the terms and conditions of this License, each Contributor hereby grants to You a perpetual, worldwide, non-exclusive, no-charge, royalty-free, irrevocable (except as stated in this section) patent license to make, have made, use, offer to sell, sell, import, and otherwise transfer the Work, where such license applies only to those patent claims licensable by such Contributor that are necessarily infringed by their Contribution(s) alone or by combination of their Contribution(s) with the Work to which such Contribution(s) was submitted. If You institute patent litigation against any entity (including a cross-claim or counterclaim in a lawsuit) alleging that the Work or a Contribution incorporated within the Work constitutes direct or contributory patent infringement, then any patent licenses granted to You under this License for that Work shall terminate as of the date such litigation is filed.

4. Redistribution. You may reproduce and distribute copies of the Work or Derivative Works thereof in any medium, with or without modifications, and in Source or Object form, provided that You meet the following conditions:

     (a) You must give any other recipients of the Work or Derivative Works a copy of this License; and

     (b) You must cause any modified files to carry prominent notices stating that You changed the files; and

     (c) You must retain, in the Source form of any Derivative Works that You distribute, all copyright, patent, trademark, and attribution notices from the Source form of the Work, excluding those notices that do not pertain to any part of the Derivative Works; and

     (d) If the Work includes a "NOTICE" text file as part of its distribution, then any Derivative Works that You distribute must include a readable copy of the attribution notices contained within such NOTICE file, excluding those notices that do not pertain to any part of the Derivative Works, in at least one of the following places: within a NOTICE text file distributed as part of the Derivative Works; within the Source form or documentation, if provided along with the Derivative Works; or, within a display generated by the Derivative Works, if and wherever such third-party notices normally appear. The contents of the NOTICE file are for informational purposes only and do not modify the License. You may add Your own attribution notices within Derivative Works that You distribute, alongside or as an addendum to the NOTICE text from the Work, provided that such additional attribution notices cannot be construed as modifying the License.

     You may add Your own copyright statement to Your modifications and may provide additional or different license terms and conditions for use, reproduction, or distribution of Your modifications, or for any such Derivative Works as a whole, provided Your use, reproduction, and distribution of the Work otherwise complies with the conditions stated in this License.

5. Submission of Contributions. Unless You explicitly state otherwise, any Contribution intentionally submitted for inclusion in the Work by You to the Licensor shall be under the terms and conditions of this License, without any additional terms or conditions. Notwithstanding the above, nothing herein shall supersede or modify the terms of any separate license agreement you may have executed with Licensor regarding such Contributions.

6. Trademarks. This License does not grant permission to use the trade names, trademarks, service marks, or product names of the Licensor, except as required for reasonable and customary use in describing the origin of the Work and reproducing the content of the NOTICE file.

7. Disclaimer of Warranty. Unless required by applicable law or agreed to in writing, Licensor provides the Work (and each Contributor provides its Contributions) on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied, including, without limitation, any warranties or conditions of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A PARTICULAR PURPOSE. You are solely responsible for determining the appropriateness of using or redistributing the Work and assume any risks associated with Your exercise of permissions under this License.

8. Limitation of Liability. In no event and under no legal theory, whether in tort (including negligence), contract, or otherwise, unless required by applicable law (such as deliberate and grossly negligent acts) or agreed to in writing, shall any Contributor be liable to You for damages, including any direct, indirect, special, incidental, or consequential damages of any character arising as a result of this License or out of the use or inability to use the Work (including but not limited to damages for loss of goodwill, work stoppage, computer failure or malfunction, or any and all other commercial damages or losses), even if such Contributor has been advised of the possibility of such damages.

9. Accepting Warranty or Additional Liability. While redistributing the Work or Derivative Works thereof, You may choose to offer, and charge a fee for, acceptance of support, warranty, indemnity, or other liability obligations and/or rights consistent with this License. However, in accepting such obligations, You may act only on Your own behalf and on Your sole responsibility, not on behalf of any other Contributor, and only if You agree to indemnify, defend, and hold each Contributor harmless for any liability incurred by, or claims asserted against, such Contributor by reason of your accepting any such warranty or additional liability.

END OF TERMS AND CONDITIONS

APPENDIX: How to apply the Apache License to your work.

To apply the Apache License to your work, attach the following boilerplate notice, with the fields enclosed by brackets "[]" replaced with your own identifying information. (Don't include the brackets!)  The text should be enclosed in the appropriate comment syntax for the file format. We also recommend that a file or class name and description of purpose be included on the same "printed page" as the copyright notice for easier identification within third-party archives.

Copyright [yyyy] [name of copyright owner]

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
```

### BSD-3-Clause

The copyright holders are those named in the lists above.

```
Copyright (c) <year> <owner>. 

Redistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following disclaimer in the documentation and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its contributors may be used to endorse or promote products derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

### ISC

The copyright holders are those named in the lists above.

```
ISC License

Copyright <year> <owner> 

Permission to use, copy, modify, and/or distribute this software for any purpose with or without fee is hereby granted, provided that the above copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
```

### Zlib

The copyright holders are those named in the lists above.

```
zlib License

This software is provided 'as-is', without any express or implied warranty.  In no event will the authors be held liable for any damages arising from the use of this software.

Permission is granted to anyone to use this software for any purpose, including commercial applications, and to alter it and redistribute it freely, subject to the following restrictions:

     1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.

     2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.

     3. This notice may not be removed or altered from any source distribution.
```

### Unicode-3.0

```
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

Copyright © 1991-2023 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.
```

### 0BSD

The copyright holders are those named in the lists above.

```
Copyright (C) YEAR by AUTHOR EMAIL

Permission to use, copy, modify, and/or distribute this software for any purpose with or without fee is hereby granted.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
```

### Unlicense

```
This is free and unencumbered software released into the public domain.

Anyone is free to copy, modify, publish, use, compile, sell, or distribute this software, either in source code form or as a compiled binary, for any purpose, commercial or non-commercial, and by any means.

In jurisdictions that recognize copyright laws, the author or authors of this software dedicate any and all copyright interest in the software to the public domain. We make this dedication for the benefit of the public at large and to the detriment of our heirs and
successors. We intend this dedication to be an overt act of relinquishment in perpetuity of all present and future rights to this software under copyright law.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

For more information, please refer to <http://unlicense.org/>
```

### MPL-2.0

```
Mozilla Public License Version 2.0
==================================

1. Definitions
--------------

1.1. "Contributor"
    means each individual or legal entity that creates, contributes to
    the creation of, or owns Covered Software.

1.2. "Contributor Version"
    means the combination of the Contributions of others (if any) used
    by a Contributor and that particular Contributor's Contribution.

1.3. "Contribution"
    means Covered Software of a particular Contributor.

1.4. "Covered Software"
    means Source Code Form to which the initial Contributor has attached
    the notice in Exhibit A, the Executable Form of such Source Code
    Form, and Modifications of such Source Code Form, in each case
    including portions thereof.

1.5. "Incompatible With Secondary Licenses"
    means

    (a) that the initial Contributor has attached the notice described
        in Exhibit B to the Covered Software; or

    (b) that the Covered Software was made available under the terms of
        version 1.1 or earlier of the License, but not also under the
        terms of a Secondary License.

1.6. "Executable Form"
    means any form of the work other than Source Code Form.

1.7. "Larger Work"
    means a work that combines Covered Software with other material, in 
    a separate file or files, that is not Covered Software.

1.8. "License"
    means this document.

1.9. "Licensable"
    means having the right to grant, to the maximum extent possible,
    whether at the time of the initial grant or subsequently, any and
    all of the rights conveyed by this License.

1.10. "Modifications"
    means any of the following:

    (a) any file in Source Code Form that results from an addition to,
        deletion from, or modification of the contents of Covered
        Software; or

    (b) any new file in Source Code Form that contains any Covered
        Software.

1.11. "Patent Claims" of a Contributor
    means any patent claim(s), including without limitation, method,
    process, and apparatus claims, in any patent Licensable by such
    Contributor that would be infringed, but for the grant of the
    License, by the making, using, selling, offering for sale, having
    made, import, or transfer of either its Contributions or its
    Contributor Version.

1.12. "Secondary License"
    means either the GNU General Public License, Version 2.0, the GNU
    Lesser General Public License, Version 2.1, the GNU Affero General
    Public License, Version 3.0, or any later versions of those
    licenses.

1.13. "Source Code Form"
    means the form of the work preferred for making modifications.

1.14. "You" (or "Your")
    means an individual or a legal entity exercising rights under this
    License. For legal entities, "You" includes any entity that
    controls, is controlled by, or is under common control with You. For
    purposes of this definition, "control" means (a) the power, direct
    or indirect, to cause the direction or management of such entity,
    whether by contract or otherwise, or (b) ownership of more than
    fifty percent (50%) of the outstanding shares or beneficial
    ownership of such entity.

2. License Grants and Conditions
--------------------------------

2.1. Grants

Each Contributor hereby grants You a world-wide, royalty-free,
non-exclusive license:

(a) under intellectual property rights (other than patent or trademark)
    Licensable by such Contributor to use, reproduce, make available,
    modify, display, perform, distribute, and otherwise exploit its
    Contributions, either on an unmodified basis, with Modifications, or
    as part of a Larger Work; and

(b) under Patent Claims of such Contributor to make, use, sell, offer
    for sale, have made, import, and otherwise transfer either its
    Contributions or its Contributor Version.

2.2. Effective Date

The licenses granted in Section 2.1 with respect to any Contribution
become effective for each Contribution on the date the Contributor first
distributes such Contribution.

2.3. Limitations on Grant Scope

The licenses granted in this Section 2 are the only rights granted under
this License. No additional rights or licenses will be implied from the
distribution or licensing of Covered Software under this License.
Notwithstanding Section 2.1(b) above, no patent license is granted by a
Contributor:

(a) for any code that a Contributor has removed from Covered Software;
    or

(b) for infringements caused by: (i) Your and any other third party's
    modifications of Covered Software, or (ii) the combination of its
    Contributions with other software (except as part of its Contributor
    Version); or

(c) under Patent Claims infringed by Covered Software in the absence of
    its Contributions.

This License does not grant any rights in the trademarks, service marks,
or logos of any Contributor (except as may be necessary to comply with
the notice requirements in Section 3.4).

2.4. Subsequent Licenses

No Contributor makes additional grants as a result of Your choice to
distribute the Covered Software under a subsequent version of this
License (see Section 10.2) or under the terms of a Secondary License (if
permitted under the terms of Section 3.3).

2.5. Representation

Each Contributor represents that the Contributor believes its
Contributions are its original creation(s) or it has sufficient rights
to grant the rights to its Contributions conveyed by this License.

2.6. Fair Use

This License is not intended to limit any rights You have under
applicable copyright doctrines of fair use, fair dealing, or other
equivalents.

2.7. Conditions

Sections 3.1, 3.2, 3.3, and 3.4 are conditions of the licenses granted
in Section 2.1.

3. Responsibilities
-------------------

3.1. Distribution of Source Form

All distribution of Covered Software in Source Code Form, including any
Modifications that You create or to which You contribute, must be under
the terms of this License. You must inform recipients that the Source
Code Form of the Covered Software is governed by the terms of this
License, and how they can obtain a copy of this License. You may not
attempt to alter or restrict the recipients' rights in the Source Code
Form.

3.2. Distribution of Executable Form

If You distribute Covered Software in Executable Form then:

(a) such Covered Software must also be made available in Source Code
    Form, as described in Section 3.1, and You must inform recipients of
    the Executable Form how they can obtain a copy of such Source Code
    Form by reasonable means in a timely manner, at a charge no more
    than the cost of distribution to the recipient; and

(b) You may distribute such Executable Form under the terms of this
    License, or sublicense it under different terms, provided that the
    license for the Executable Form does not attempt to limit or alter
    the recipients' rights in the Source Code Form under this License.

3.3. Distribution of a Larger Work

You may create and distribute a Larger Work under terms of Your choice,
provided that You also comply with the requirements of this License for
the Covered Software. If the Larger Work is a combination of Covered
Software with a work governed by one or more Secondary Licenses, and the
Covered Software is not Incompatible With Secondary Licenses, this
License permits You to additionally distribute such Covered Software
under the terms of such Secondary License(s), so that the recipient of
the Larger Work may, at their option, further distribute the Covered
Software under the terms of either this License or such Secondary
License(s).

3.4. Notices

You may not remove or alter the substance of any license notices
(including copyright notices, patent notices, disclaimers of warranty,
or limitations of liability) contained within the Source Code Form of
the Covered Software, except that You may alter any license notices to
the extent required to remedy known factual inaccuracies.

3.5. Application of Additional Terms

You may choose to offer, and to charge a fee for, warranty, support,
indemnity or liability obligations to one or more recipients of Covered
Software. However, You may do so only on Your own behalf, and not on
behalf of any Contributor. You must make it absolutely clear that any
such warranty, support, indemnity, or liability obligation is offered by
You alone, and You hereby agree to indemnify every Contributor for any
liability incurred by such Contributor as a result of warranty, support,
indemnity or liability terms You offer. You may include additional
disclaimers of warranty and limitations of liability specific to any
jurisdiction.

4. Inability to Comply Due to Statute or Regulation
---------------------------------------------------

If it is impossible for You to comply with any of the terms of this
License with respect to some or all of the Covered Software due to
statute, judicial order, or regulation then You must: (a) comply with
the terms of this License to the maximum extent possible; and (b)
describe the limitations and the code they affect. Such description must
be placed in a text file included with all distributions of the Covered
Software under this License. Except to the extent prohibited by statute
or regulation, such description must be sufficiently detailed for a
recipient of ordinary skill to be able to understand it.

5. Termination
--------------

5.1. The rights granted under this License will terminate automatically
if You fail to comply with any of its terms. However, if You become
compliant, then the rights granted under this License from a particular
Contributor are reinstated (a) provisionally, unless and until such
Contributor explicitly and finally terminates Your grants, and (b) on an
ongoing basis, if such Contributor fails to notify You of the
non-compliance by some reasonable means prior to 60 days after You have
come back into compliance. Moreover, Your grants from a particular
Contributor are reinstated on an ongoing basis if such Contributor
notifies You of the non-compliance by some reasonable means, this is the
first time You have received notice of non-compliance with this License
from such Contributor, and You become compliant prior to 30 days after
Your receipt of the notice.

5.2. If You initiate litigation against any entity by asserting a patent
infringement claim (excluding declaratory judgment actions,
counter-claims, and cross-claims) alleging that a Contributor Version
directly or indirectly infringes any patent, then the rights granted to
You by any and all Contributors for the Covered Software under Section
2.1 of this License shall terminate.

5.3. In the event of termination under Sections 5.1 or 5.2 above, all
end user license agreements (excluding distributors and resellers) which
have been validly granted by You or Your distributors under this License
prior to termination shall survive termination.

************************************************************************
*                                                                      *
*  6. Disclaimer of Warranty                                           *
*  -------------------------                                           *
*                                                                      *
*  Covered Software is provided under this License on an "as is"       *
*  basis, without warranty of any kind, either expressed, implied, or  *
*  statutory, including, without limitation, warranties that the       *
*  Covered Software is free of defects, merchantable, fit for a        *
*  particular purpose or non-infringing. The entire risk as to the     *
*  quality and performance of the Covered Software is with You.        *
*  Should any Covered Software prove defective in any respect, You     *
*  (not any Contributor) assume the cost of any necessary servicing,   *
*  repair, or correction. This disclaimer of warranty constitutes an   *
*  essential part of this License. No use of any Covered Software is   *
*  authorized under this License except under this disclaimer.         *
*                                                                      *
************************************************************************

************************************************************************
*                                                                      *
*  7. Limitation of Liability                                          *
*  --------------------------                                          *
*                                                                      *
*  Under no circumstances and under no legal theory, whether tort      *
*  (including negligence), contract, or otherwise, shall any           *
*  Contributor, or anyone who distributes Covered Software as          *
*  permitted above, be liable to You for any direct, indirect,         *
*  special, incidental, or consequential damages of any character      *
*  including, without limitation, damages for lost profits, loss of    *
*  goodwill, work stoppage, computer failure or malfunction, or any    *
*  and all other commercial damages or losses, even if such party      *
*  shall have been informed of the possibility of such damages. This   *
*  limitation of liability shall not apply to liability for death or   *
*  personal injury resulting from such party's negligence to the       *
*  extent applicable law prohibits such limitation. Some               *
*  jurisdictions do not allow the exclusion or limitation of           *
*  incidental or consequential damages, so this exclusion and          *
*  limitation may not apply to You.                                    *
*                                                                      *
************************************************************************

8. Litigation
-------------

Any litigation relating to this License may be brought only in the
courts of a jurisdiction where the defendant maintains its principal
place of business and such litigation shall be governed by laws of that
jurisdiction, without reference to its conflict-of-law provisions.
Nothing in this Section shall prevent a party's ability to bring
cross-claims or counter-claims.

9. Miscellaneous
----------------

This License represents the complete agreement concerning the subject
matter hereof. If any provision of this License is held to be
unenforceable, such provision shall be reformed only to the extent
necessary to make it enforceable. Any law or regulation which provides
that the language of a contract shall be construed against the drafter
shall not be used to construe this License against a Contributor.

10. Versions of the License
---------------------------

10.1. New Versions

Mozilla Foundation is the license steward. Except as provided in Section
10.3, no one other than the license steward has the right to modify or
publish new versions of this License. Each version will be given a
distinguishing version number.

10.2. Effect of New Versions

You may distribute the Covered Software under the terms of the version
of the License under which You originally received the Covered Software,
or under the terms of any subsequent version published by the license
steward.

10.3. Modified Versions

If you create software not governed by this License, and you want to
create a new license for such software, you may create and use a
modified version of this License if you rename the license and remove
any references to the name of the license steward (except to note that
such modified license differs from this License).

10.4. Distributing Source Code Form that is Incompatible With Secondary
Licenses

If You choose to distribute Source Code Form that is Incompatible With
Secondary Licenses under the terms of this version of the License, the
notice described in Exhibit B of this License must be attached.

Exhibit A - Source Code Form License Notice
-------------------------------------------

  This Source Code Form is subject to the terms of the Mozilla Public
  License, v. 2.0. If a copy of the MPL was not distributed with this
  file, You can obtain one at https://mozilla.org/MPL/2.0/.

If it is not possible or desirable to put the notice in a particular
file, then You may include the notice in a location (such as a LICENSE
file in a relevant directory) where a recipient would be likely to look
for such a notice.

You may add additional accurate notices of copyright ownership.

Exhibit B - "Incompatible With Secondary Licenses" Notice
---------------------------------------------------------

  This Source Code Form is "Incompatible With Secondary Licenses", as
  defined by the Mozilla Public License, v. 2.0.
```

### SIL Open Font License 1.1, Fraunces

```
Copyright 2018 The Fraunces Project Authors (https://github.com/undercasetype/Fraunces)

This Font Software is licensed under the SIL Open Font License, Version 1.1.
This license is copied below, and is also available with a FAQ at:
http://scripts.sil.org/OFL


-----------------------------------------------------------
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded, 
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.
```

### SIL Open Font License 1.1, Public Sans

```
Copyright 2015 The Public Sans Project Authors (https://github.com/uswds/public-sans)

This Font Software is licensed under the SIL Open Font License, Version 1.1.
This license is copied below, and is also available with a FAQ at:
https://scripts.sil.org/OFL


-----------------------------------------------------------
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded, 
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.
```
