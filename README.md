## Introduction

<b>GoldenDict</b> is a feature-rich dictionary lookup program, supporting multiple dictionary formats (StarDict/Babylon/Lingvo/Dictd/AARD/MDict/SDict) and online dictionaries, featuring perfect article rendering with the complete markup, illustrations and other content retained, and allowing you to type in words without any accents or correct case.

This repository is the <b>SilverDict</b> port: the same functionality reimplemented in Rust with an egui GUI. See the feature matrix below for current porting status.

## Requirements

Rust (stable toolchain, 1.85+). The original C++/Qt sources are kept in `backup/` for reference while the port is in progress.

## Try it

A small sample StarDict is included at `examples/mindict/`. After building, launch SilverDict, click
**Add folder…** and pick the `examples` folder. SilverDict scans it recursively, finds
`mindict.ifo`, loads it and remembers the folder — on the next launch the dictionaries are
loaded automatically without browsing again. Use the ✕ next to a remembered folder to unload it.
Type `he` to see it search; click a result to read the article (a star image and a beep-audio
link are embedded in the sample).

## Feature matrix

| Feature                        | C++/Qt (`backup/`) | Rust port |
|--------------------------------|--------------------|-----------|
| StarDict (.ifo/.idx/.syn/.dict; .dict.dz) | ✓ | ✓ (in-memory idx, full .dz decompress) |
| Dictd (.index/.dict[.dz])      | ✓ | ✓ |
| Aard2 (.aar)                   | ✓ | ✓ |
| XDXF→HTML for StarDict 'x'     | ✓ | ✓ (partial: no Lingvo logical-def numbering) |
| Images in articles (res.zip)   | ✓ | ✓ |
| Audio in articles (gdau://)    | ✓ | ✓ (rodio) |
| Babylon BGL/GLS                | ✓ | ✗ |
| DSL (ABBYY Lingvo)             | ✓ | ✗ |
| MDict (.mdx/.mdd)              | ✓ | ✗ |
| Slob/Zim/Sdict                 | ✓ | ✗ |
| Online dictionaries / Forvo    | ✓ | ✗ |
| Full-text search               | ✓ | ✗ |
| Scan popup / hotkeys           | ✓ | ✗ |
| History / Favorites            | ✓ | ✓ |
| Chinese/Japanese text          | ✓ | ✓ (Windows CJK font fallback) |
| Print article                  | ✓ | ✗ |

## How to build

First, clone this repository, e.g.:

    git clone https://github.com/goldendict/goldendict.git

And then:

    cd silverdict && cargo build --release

The binary is produced as `target/release/goldendict`.

### Workspace layout

* `crates/silverdict-core` — the dictionary engine as a library: Unicode folding,
  HTML escaping, wildcard handling and the StarDict (.ifo/.idx/.syn/.dict) reader.
* `crates/silverdict` — the egui/eframe desktop application (starter skeleton;
  only StarDict dictionaries and plain-text article display are implemented so far).
* `tools/generate_folding_tables.py` — regenerates `folding_tables.rs` from the
  original C++ Unicode tables kept in `backup/`.

### Progress vs. the original (C++) tree

The full feature set (all dictionary formats, online dictionaries, audio, history,
favorites, full-text search, scan popup, Qt-style WebKit article rendering) is **not**
ported yet. Most of the original code was moved to `backup/`; it will be ported
incrementally, module by module. See git history for the original files.

## Installation

Installation is an optional step since the built binary can be used as-is without installation. You can install via:

    cargo install --path crates/silverdict

## License

This project is licensed under the <b>GNU GPLv3+</b> license, a copy of which can be found in the `LICENSE.txt` file.

## Support

Users looking for support should file an issue in the official [GoldenDict issue tracker](https://github.com/goldendict/goldendict/issues),
or even better: submit a [pull request](https://github.com/goldendict/goldendict/pulls) if you have a fix available.
General questions should be asked on the [official GoldenDict forum](http://goldendict.org/forum/).
