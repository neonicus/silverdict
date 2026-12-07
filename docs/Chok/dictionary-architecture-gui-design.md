# SilverDict Dictionary & GUI Design

- Date: 2026-11-29
- Repo: `D:\git\personal\silverdict`
- OS: Windows only [verified: user confirmed]
- Status: proposed design; not yet implemented
- Inputs: codebase as of `baa17fe` + BGL port in working tree; external consultation with Claude (claude.ai, 2026-11-29) — https://claude.ai/chat/b477d7e9-fcb0-44ee-88a6-8647fcf081f9

## 1. Bottom line

[assumed: synthesis from code + Claude consultation; awaiting user approval]

- **Redesign the core trait and storage model before porting more formats.** Porting MDict/DSL/Slob/Zim onto the current in-memory, whole-file-decompress trait multiplies refactor cost.
- **Go hybrid for the GUI:** keep egui for chrome, replace the custom HTML-subset parser with an embedded **WebView2 (wry)** article pane. The `html.rs` parser is a dead end for real dictionary fidelity.
- Keep: Rust, one `Dictionary` implementation per format module, committed folding tables, `Box<dyn Dictionary>` dispatch (now `Send + Sync`).

## 2. Current state (verified)

[verified: crates/silverdict-core/src, crates/silverdict/src, README, tests 2026-11-29]

| Area | Current |
| --- | --- |
| Formats | StarDict `.ifo/.idx/.syn/.dict[.dz]`, Dictd `.index/.dict[.dz]`, Aard2 `.aar`, Babylon `.bgl` (partial — synthetic test only) |
| Core trait | `name`, `word_count`, `search_prefix(folded,&str,max)->Vec<String>`, `lookup_exact(&str)->Vec<usize>`, `article(usize)->String`, `resource(&str)->Option<Vec<u8>>` |
| Storage | Whole file decompressed into RAM; sorted `Vec<(folded_key, entry_index)>`, binary search |
| GUI | egui/eframe 0.31 single window: dict manager + history/favorites (left), results, article pane |
| Article render | `html.rs` hand-written subset: b/strong/i/em/u/br/div/p/span/font/a/img/table breaks |
| Tests | 30/30 pass; no real `.bgl` exercised |

## 3. Problem (fatal flaws)

1. **RAM/startup scale with total dictionary size.** [verified from code: decompress-on-load]. A 1 GB+ MDict, or several large StarDicts, means multi-GB resident memory and minutes of startup. Not acceptable.
2. **Article fidelity cannot be reached with a subset HTML parser.** [verified from code: html.rs]. Real GoldenDict/Babylon/MDict articles use nested tables, inline images, `@font-face`, per-dictionary stylesheets, JS, `<audio>`, `sound://` links. `html.rs` becomes a permanent maintenance sink and a product-level failure for the dictionaries that matter.

## 4. Core architecture (target)

### 4.1 Trait

```rust
pub trait Dictionary: Send + Sync {
    fn info(&self) -> &DictInfo;
    fn lookup(&self, q: &Query, cancel: &Cancel) -> Result<Vec<Hit>>;
    fn article(&self, id: EntryId) -> Result<Article>;
    fn resource(&self, name: &str) -> Result<Option<Bytes>>;
}
```

[assumed: Claude proposal; shape to be confirmed during implementation]

| Current | Problem | Target |
| --- | --- | --- |
| `article(usize) -> String` | infallible; hardcodes HTML; loses CSS/charset/base | `Result<Article { html, css: Option<...>, kind }>` |
| `usize` index | leaks layout; bad for lazy formats | opaque `EntryId(u64)` (offset or block+offset) |
| `search_prefix(&folded)->Vec<String>` | no handle back to article, forces second lookup | `Hit { headword, entry: EntryId }` |
| folding split caller/format | inconsistent | one shared `Normalizer` in core; `Query { text, folded, mode, limit }` |
| separate methods per mode | grows with wildcard/fuzzy/stem | `lookup(&Query, &Cancel)` with mode enum |
| `resource()->Option<Vec<u8>>` | copies bytes; no error path | `Result<Option<Bytes>>` (`Arc<[u8]>` / `Cow`) |
| no metadata | groups/lang filters/dict bar need it | `info()->&DictInfo` (stable id, name, langs, icon, description, capabilities) |

### 4.2 Storage & indexing

- **Lazy, offset/block access** instead of full decompress. [assumed]
  - StarDict `.dict.dz` / Dictd `.dz`: dictzip random access by chunk.
  - MDict/Slob/Zim/Aard: keep key index in RAM, decompress record blocks on demand, small LRU block cache.
  - `memmap2` for raw files.
  - **BGL exception:** gzip stream not seekable; decompress once into a cache file under `%LOCALAPPDATA%\SilverDict\cache\` and mmap it.
- **Persistent on-disk index** keyed by `mtime+size`, mmap on later runs. [assumed]
- **`fst::Map`** for folded keys (prefix/range/fuzzy/regex from one structure, less memory than per-key `String`). Fallback if not adopted: contiguous string arena + `u32` offsets. [assumed: needs decision]
- **Parallel, cancellable queries:** `Send + Sync`, `rayon` for cross-dictionary lookup, generation/cancel token for type-ahead, background dictionary loading with progress. [assumed]

### 4.3 Format registry

- Static `FormatDescriptor { extensions, probe(), open() }` table + capability flags (`FULL_TEXT`, `AUDIO`, `PREFIX`, `FUZZY`, ...). No dynamic plugin loading. [assumed]
- Full-text search as a **separate optional trait/index** (e.g. `tantivy`), not on `Dictionary`. [assumed]

## 5. GUI architecture (target)

### 5.1 Rendering

- **Hybrid:** egui chrome + WebView2 article pane via `wry` (`WebViewBuilder::build_as_child`, raw window handle from eframe). [assumed]
- `bres://` resources served via `with_custom_protocol` backed by `Dictionary::resource`.
- Intercept `gdlookup://` / `bword://` navigation for in-app lookup.
- Per-dictionary iframe or shadow DOM for CSS isolation (replaces GoldenDict's fragile CSS prefixing).
- Dictionary JS disabled/sandboxed by default.
- **Delete `html.rs` once webview works.** Do not keep both.

### 5.2 Airspace constraint (fatal flaw to design around)

WebView2 child HWND always draws above egui. **Rule: no egui popups, tooltips, or combo dropdowns overlapping the article rect.** Menus/dropdowns live in left/top chrome. Sync webview bounds on every resize. Fallback if airspace friction is unacceptable: full `tao + wry` (or Tauri) with UI in HTML/JS and Rust core behind IPC — core crate unaffected.

### 5.3 Layout

| Region | Content |
| --- | --- |
| Top toolbar | Search box (type-ahead), group selector, back/forward, scan-popup toggle, settings |
| Left panel (tabs) | Results list, History, Favorites |
| Center/right | WebView2: matching dictionaries stacked in group order, one section per dictionary with header |
| Slim bar above article | Dictionary icon strip scrolling to each section (GoldenDict's key feature) |
| Separate window | Dictionary manager and groups editor (not a left-panel mode) |

### 5.4 Top 3 GUI improvements (in impact order)

1. **WebView2 article pane** with stacked per-dictionary sections, `bres://`, link interception — decides usability.
2. **Scan popup + global hotkey**: tray icon, global hotkey, clipboard listening (`AddClipboardFormatListener`, Ctrl+C+C trigger), borderless topmost no-activate popup hosting a second webview. Core GoldenDict feature.
3. **Async search pipeline + dictionary groups**: debounced type-ahead, cancellable parallel lookup, incremental result streaming, group/language filters. Depends on trait redesign.

## 6. Recommended order of work

1. Redesign `Dictionary` trait (`EntryId`, `Query`, `Result`, `DictInfo`, `Send + Sync`) and port the 4 existing formats to it.
2. Add index cache (mmap + `fst` or arena) and lazy block access for dictzip formats; BGL cache-file path.
3. Embed WebView2 with `bres://` and stacked dictionary sections; delete `html.rs`.
4. Add async cancellable search and groups.
5. Port MDict (exercises lazy-block design hardest), then DSL, Slob, Zim.
6. Add scan popup and global hotkey.
7. Add online dictionaries and full-text search last.

## 7. Risks / open decisions

- [ ] `fst` vs contiguous string arena for the key index — measure on real dicts.
- [ ] Airspace friction: if egui+child-webview overlay issues block UX, fall back to full tao+wry/Tauri shell.
- [ ] BGL/GLS real-file verification — no `.bgl`/`.gls` on this machine; charset/type-11 paths unverified.
- [ ] MDict block/LZO/LZMA variants and CSS/JS expectations — need real sample files before porting.
- [ ] JS in articles: sandbox by default; decide which MDict features require opt-in JS.
- [ ] On-disk index format stability/versioning and invalidation rules.

## 8. Evidence

- Code: `crates/silverdict-core/src/{dictionary,stardict,dictd,aard,bgl,resource,folding}.rs`, `crates/silverdict/src/{main,html}.rs`
- Tests: `cargo test --workspace` → 30/30 pass (2026-11-29)
- Consultation: Claude review, 2026-11-29, https://claude.ai/chat/b477d7e9-fcb0-44ee-88a6-8647fcf081f9 (Markdown answer saved locally at `C:\Users\CHOK\tmp\opencode\ask-claude-design\answer.md`)
