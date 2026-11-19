## Introduction

<b>GoldenDict</b> is a feature-rich dictionary lookup program, supporting multiple dictionary formats (StarDict/Babylon/Lingvo/Dictd/AARD/MDict/SDict) and online dictionaries, featuring perfect article rendering with the complete markup, illustrations and other content retained, and allowing you to type in words without any accents or correct case.

## Requirements

Rust (stable toolchain, 1.85+). The original C++/Qt sources are kept in `backup/` for reference while the port is in progress.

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
