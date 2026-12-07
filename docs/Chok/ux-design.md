# SilverDict — UX Design

- Date: 2026-11-29
- Scope: desktop UI (Windows), egui/eframe current stack; article pane target = WebView2 (see `dictionary-architecture-gui-design.md`)
- Status: proposed

## 1. What is wrong today [verified from `crates/silverdict/src/main.rs`]

| # | Problem | Evidence |
|---|---|---|
| 1 | **Search is not the center of gravity.** It is a 420dp `TextEdit` in a toolbar with Add folder / ⚙ / ? / 🔍 around it. | `TopBottomPanel::top` block |
| 2 | **Three competing left columns.** Left panel 260dp (dicts/history/★) + results column 280dp (max 480) + article. Result list is nested inside CentralPanel as a second SidePanel. | `SidePanel::left("left_panel")`, `SidePanel::left("results_column").show_inside` |
| 3 | **Result rows are text blobs** `"<dict name>: <headword>"`, no dict icon, no highlight of matched prefix, no grouping by dictionary. | result loop |
| 4 | **Article header is a placeholder** — a plain `heading("Article")` + ★. No headword, no pronunciation, no dict identity, no next/prev. | article block |
| 5 | **No explicit states**: loading dictionaries, searching, zero results all look the same (empty list). | no spinner/empty-state branches |
| 6 | **Dictionary manager doubles as a tab** among History/★, so managing dicts competes with lookup. | `LeftTab::Dictionaries` |
| 7 | **No keyboard navigation of results** (only Enter = first result). | `lost_focus && Enter -> lookup_and_show(0)` |
| 8 | **No dictionary groups / language filter**, which is the core GoldenDict workflow. | absent from code |
| 9 | **Status bar carries all feedback** (load errors, cache info), far from the action. | `TopBottomPanel::bottom` |
| 10 | **Icons are emoji** (⚙ ? 🔍 ✕ ★), inconsistent weight and DPI. | toolbar/left panel |

## 2. Principles

1. **Search-first.** One dominant field; everything else recedes until a word is being read.
2. **Two panes, not three.** Word list ↔ article. Dictionary management is a rare, separate flow.
3. **Density over chrome.** Dictionary users scan long lists; rows must be compact and keyboard-reachable.
4. **Never a blank screen.** Every state names what is happening and offers the next action.
5. **Keyboard complete.** Any mouse action has a key path.
6. **The article is the product.** Optimize reading: type scale, measure, images, tables, audio.

## 3. Target layout

```
┌──────────────────────────────────────────────────────────────────────────────┐
│  [🔎 word or phrase…            ]  [All dictionaries ▾]   ⟨ ⟩   ⌕   ⋯        │  52
├───────────────────┬──────────────────────────────────────────────────────────┤
│ RESULTS      12   │  serendipity                                             │
│                   │  /ˌserənˈdipɪti/  · noun    [🔊] [★] [⧉] [↗]              │
│ ▸ serendipity     │  ─────────────────────────────────────────────────────    │
│   serendipitous   │  OED (Oxford English Dictionary)                          │
│   serendipitously │   1. The occurrence of events by chance in a happy way.   │
│                   │   ...                                                     │
│ History           │  ─────────────────────────────────────────────────────    │
│   ephemeral       │  WordNet 2.0                                              │
│   ubiquitous      │   n. good luck in making unexpected discoveries           │
│                   │                                                           │
├───────────────────┴──────────────────────────────────────────────────────────┤
│ 8/14 dictionaries · 1,204,331 headwords · ready                              │  24
└──────────────────────────────────────────────────────────────────────────────┘
   240dp                           flexible
```

Region spec:

| Region | Height/Width | Content |
|---|---|---|
| Search bar | 52dp | 24sp input (dominant), group selector, back/forward, find-in-article, overflow menu |
| Word list | 240dp, resizable 200–400 | Compact rows: headword (bold), dict icon dot, match highlight; section header `Results 12` / `History` |
| Article | flexible | Header block (headword, phonetic, POS, actions) then stacked per-dictionary sections |
| Status bar | 24dp | `ready` / `searching…` / `indexing X% · n/m dicts` / error text; no interactive controls |

## 4. Interaction model

### 4.1 Search

- Debounce 120–180ms; search runs off-thread (already implemented: `refresh_results(Some(ctx))` + `poll_search`).
- **Type-ahead list** shows prefix matches; the article is not loaded until the user commits.
- Commit = `Enter` (only when the typed word exactly matches a headword), `Tab`, `↓`, or double-click. `Enter` on a partial query selects the first result **and** keeps the list.
- `Ctrl+L` focus search, `Esc` clears and returns focus to list.

### 4.2 Word list keyboard

| Key | Action |
|---|---|
| `↑` / `↓` | Move selection, load article (debounced 80ms) |
| `PgUp`/`PgDn` | Page |
| `Home`/`End` | First/last |
| `Enter` | Keep article, move focus into article |
| `Ctrl+Enter` | Open in new "compare" view |

List selection must be an index into a single model (`selected: Option<usize>` already exists) — one source of truth.

### 4.3 Article

- Sticky article header (headword, phonetic, POS, actions: audio, favorite, copy, open-external).
- Sections stacked per dictionary in group order; **dict name header is a jump target**; an icon strip above the article scrolls to a section (GoldenDict's key affordance).
- `j`/`k` next/prev dictionary section; `Ctrl+C` copies selection; `Ctrl+F` find-in-article (exists).
- Links: `gdlookup://`/`bword://` → in-app lookup (exists), `sound://` → audio, `http(s)` → external browser.

### 4.4 Dictionary management (separate flow)

- `Ctrl+D` or `⋯ → Dictionaries` opens a **modal window** (not a left tab):
  - Tree: Groups → Dictionaries; checkbox enable, drag to reorder, icon, word count, languages.
  - Buttons: Add folder…, Rescan, Remove, New group.
  - Inline row state: `loading…`, `error: <reason>` (click for details).
- Main window keeps a compact `[All dictionaries ▾]` selector that lists groups + quick enable/disable, so power users do not leave the lookup flow.

## 5. States

| State | Word list | Article | Status bar |
|---|---|---|---|
| No dictionaries | centered CTA: “Add a folder of dictionaries” + button | same CTA | `no dictionaries loaded` |
| Loading dicts | row per dict with spinner + name | placeholder | `loading X/Y · name` |
| Empty query | History section + Favorites | welcome card (shortcuts) | `ready` |
| Searching | “searching… 3/8” skeleton rows | previous article retained, dimmed | `searching…` |
| No matches | “No word matches ‘xyz’” + suggestions (best prefix) + “search full text” (when available) | empty | `0 results` |
| Article error | row marked ⚠ | error card with dict name + reason + retry | error text |
| Missing resource | — | inline placeholder `[image: name.png]` | — |

## 6. Visual system

- **Density:** row 22dp; base font 14sp; article body 15sp/1.5; headword 26sp semibold; phonetic 15sp italic muted.
- **Spacing scale:** 4 / 8 / 12 / 16 / 24 / 32.
- **Light theme default** (`#FAFAFA` bg, `#1A1A1A` text, `#8A8A8A` muted, one accent `#2F6FEB`); dark theme optional. No dark-only.
- **Icons:** replace emoji with one icon set (16/20/24px) — search, folder, settings, star, speaker, copy, external, chevron.
- **Highlight:** matched prefix in results uses a tinted background, not bold-only.
- **Focus ring** visible on all interactive elements; never rely on color alone.

## 7. Accessibility

- Full keyboard path (above); visible focus.
- Min contrast 4.5:1 for text.
- Respect system font scaling; article zoom `Ctrl +/-`.
- Screen-reader labels for icon-only buttons (`on_hover_text` is not enough; set `accesskit` labels).
- CJK/Thai fallback fonts already installed — keep.

## 8. Mapping to current code (concrete)

| Change | Where |
|---|---|
| Move search to dominant top bar; add group selector | `TopBottomPanel::top` block |
| Collapse left panel + results column into one word-list panel | remove `SidePanel::left("left_panel")` tab shell; rename `results_column` → `word_list` |
| Result row component: headword + dict dot + prefix highlight | result loop (~790) |
| Article header block (headword/phonetic/actions) | article block (~810) |
| Sticky section headers + icon strip | article scroller |
| Dict manager as window: `egui::Window` opened from `⋯` | new `show_dict_manager` bool |
| State machine (enum) driving list/article/status | new `UiState` in `SilverDictApp` |
| Keyboard nav for list | `update` input handling |
| Replace emoji with icon set | toolbar/left panel |
| Status bar text-only, driven by state | `TopBottomPanel::bottom` |

## 9. Phased rollout

1. **P1 (small, high value):** search-first top bar, single word-list pane, result rows with dict dot + prefix highlight, article header block, explicit empty/loading/error states. Keep `html.rs` for now.
2. **P2:** keyboard navigation + dict manager window + `[All dictionaries ▾]` selector.
3. **P3:** WebView2 article pane (per architecture doc), section headers, icon strip, article zoom/actions.
4. **P4:** groups + language filters, scan popup + global hotkey, icon set polish.

## 10. Open questions

- Should `Enter` always open the top hit, or only on exact match? (proposed: exact-match opens, otherwise select first)
- Default group model: all-dicts-on vs per-group on?
- Dark theme priority?
