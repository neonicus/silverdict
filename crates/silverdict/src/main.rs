//! SilverDict — Rust port of GoldenDict.
//!
//! Load StarDict (.ifo), Dictd (.index), Aard2 (.aar) and Babylon (.bgl)
//! dictionaries, search with GoldenDict-compatible Unicode folding, read
//! articles with basic markup (bold/italic/color/links).

#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod html;
#[cfg(target_os = "windows")]
mod tray_win;

use eframe::egui;
use html::{parse_article, Seg};
use serde::{Deserialize, Serialize};
use silverdict_core::{load_dictionary, CancelFlag, DictInfo, Dictionary, LookupMode, Query};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc;

// Palette (Claude UI spec, 2026-11-30).
const C_BG: egui::Color32 = egui::Color32::from_rgb(0xEF, 0xF1, 0xF6);
/// Soft raised surface used by cards (search box, result rows).
const C_CARD: egui::Color32 = egui::Color32::from_rgb(0xFF, 0xFF, 0xFF);
const C_RADIUS: u8 = 14;
const C_SIDE: egui::Color32 = egui::Color32::from_rgb(0xF7, 0xF8, 0xFA);
const C_PANEL: egui::Color32 = egui::Color32::from_rgb(0xF1, 0xF3, 0xF6);
const C_LINE: egui::Color32 = egui::Color32::from_rgb(0xE3, 0xE5, 0xE8);
const C_T1: egui::Color32 = egui::Color32::from_rgb(0x1C, 0x1F, 0x24);
const C_T2: egui::Color32 = egui::Color32::from_rgb(0x5A, 0x62, 0x70);
const C_T3: egui::Color32 = egui::Color32::from_rgb(0x8A, 0x91, 0x9C);
const C_ACCENT: egui::Color32 = egui::Color32::from_rgb(0x2F, 0x6F, 0xDE);
const C_STAR: egui::Color32 = egui::Color32::from_rgb(0xE0, 0xA1, 0x00);

/// Dictionary identity hue (non-blue so the accent stays UI-only).
fn dict_hue(name: &str) -> egui::Color32 {
    const HUES: [(u8, u8, u8); 6] = [
        (0xB4, 0x54, 0x1A), (0x2E, 0x8B, 0x57), (0x7B, 0x4F, 0xC4),
        (0xC2, 0x41, 0x7A), (0x3E, 0x7C, 0x8C), (0x8A, 0x6D, 0x1F),
    ];
    let mut h: u64 = 1469598103934665603;
    for b in name.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(1099511628211);
    }
    let (r, g, b) = HUES[(h as usize) % HUES.len()];
    egui::Color32::from_rgb(r, g, b)
}

/// Primary monitor DPI scale (1.0 at 96 DPI).
#[cfg(target_os = "windows")]
fn dpi_scale() -> f32 {
    extern "system" {
        fn GetDpiForSystem() -> u32;
    }
    // SAFETY: plain query, no pointers.
    let dpi = unsafe { GetDpiForSystem() };
    if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 }
}

#[cfg(not(target_os = "windows"))]
fn dpi_scale() -> f32 {
    1.0
}

fn main() -> eframe::Result<()> {
    let icon = load_app_icon();

    // Compute 75% of the work area up front (physical → points) so the window
    // is created at the right size; runtime SetWindowPos fights the WM.
    let (size, pos) = match work_area() {
        Some((wl, wt, wr, wb)) => {
            let ppp = dpi_scale() as f32;
            let w = (wr - wl) as f32 * 0.75 / ppp;
            let h = (wb - wt) as f32 * 0.75 / ppp;
            let x = (wl as f32 + ((wr - wl) as f32 - w * ppp) * 0.5) / ppp;
            let y = (wt as f32 + ((wb - wt) as f32 - h * ppp) * 0.5) / ppp;
            (egui::vec2(w, h), Some(egui::pos2(x, y)))
        }
        None => (egui::vec2(1200.0, 800.0), None),
    };

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size(size)
        .with_min_inner_size([640.0_f32, 480.0])
        .with_icon(icon);
    if let Some(p) = pos {
        viewport = viewport.with_position(p);
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        "SilverDict",
        options,
        Box::new(|cc| {
            install_fallback_fonts(&cc.egui_ctx);
            apply_theme(&cc.egui_ctx);
            // Record the HWND so `update()` can size/position the window.
            #[cfg(target_os = "windows")]
            {
                use raw_window_handle::{HasWindowHandle, RawWindowHandle};
                if let Ok(handle) = cc.window_handle() {
                    if let RawWindowHandle::Win32(w) = handle.as_raw() {
                        tray_win::set_app_window(w.hwnd.get());
                    }
                }
            }
            Ok(Box::new(SilverDictApp::new(cc)))
        }),
    )
}

/// Primary monitor work area in physical pixels (excludes the taskbar).
#[cfg(target_os = "windows")]
fn work_area() -> Option<(f32, f32, f32, f32)> {
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Rect { left: i32, top: i32, right: i32, bottom: i32 }
    extern "system" {
        fn SystemParametersInfoW(action: u32, param: u32, pv: *mut Rect, win_ini: u32) -> i32;
    }
    const SPI_GETWORKAREA: u32 = 0x0030;
    let mut work = Rect { left: 0, top: 0, right: 0, bottom: 0 };
    // SAFETY: SPI_GETWORKAREA fills a caller-owned RECT.
    let ok = unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut work, 0) };
    if ok == 0 || work.right <= work.left || work.bottom <= work.top {
        return None;
    }
    Some((work.left as f32, work.top as f32, work.right as f32, work.bottom as f32))
}

#[cfg(not(target_os = "windows"))]
fn work_area() -> Option<(f32, f32, f32, f32)> {
    None
}

/// Applies a light, dense, search-first visual theme.
fn apply_theme(ctx: &egui::Context) {
    use egui::{Color32, FontFamily, FontId, Stroke, TextStyle};

    const BG: Color32 = Color32::from_rgb(0xF4, 0xF5, 0xF7);
    const PANEL: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
    const SIDE: Color32 = Color32::from_rgb(0xF7, 0xF8, 0xFA);
    const INK: Color32 = Color32::from_rgb(0x1C, 0x1F, 0x24);
    const LINE: Color32 = Color32::from_rgb(0xE3, 0xE5, 0xE8);
    const ACCENT: Color32 = Color32::from_rgb(0x2F, 0x6F, 0xDE);
    const ACCENT_SOFT: Color32 = Color32::from_rgb(0xE6, 0xEE, 0xFB);

    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::light();
    style.visuals.panel_fill = PANEL;
    style.visuals.window_fill = PANEL;
    style.visuals.extreme_bg_color = BG;
    style.visuals.faint_bg_color = SIDE;
    style.visuals.override_text_color = Some(INK);
    style.visuals.window_stroke = Stroke::new(1.0_f32, LINE);
    style.visuals.window_corner_radius = egui::CornerRadius::same(10);
    style.visuals.menu_corner_radius = egui::CornerRadius::same(8);
    style.visuals.selection.bg_fill = ACCENT_SOFT;
    style.visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    style.visuals.hyperlink_color = ACCENT;
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE);
    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, INK);
    style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(0xF1, 0xF3, 0xF6);
    style.visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(0xF1, 0xF3, 0xF6);
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, INK);
    style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(7);
    style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(0xED, 0xEF, 0xF3);
    style.visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(0xED, 0xEF, 0xF3);
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.5_f32, INK);
    style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(7);
    style.visuals.widgets.active.bg_fill = ACCENT_SOFT;
    style.visuals.widgets.active.weak_bg_fill = ACCENT_SOFT;
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.5_f32, ACCENT);
    style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(7);
    style.visuals.widgets.open.bg_fill = Color32::from_rgb(0xEA, 0xEE, 0xF4);

    // Visible scrollbar: egui's light defaults are almost invisible.
    // The handle colour comes from `widgets.inactive.bg_fill`; give it a
    // readable grey so the bar is always obvious.
    // Scrollbar: `extreme_bg_color` paints the TRACK and
    // `widgets.*.fg_stroke` paints the HANDLE (when foreground_color = true).
    // Both must contrast with the panel fill or the bar is invisible.
    style.visuals.extreme_bg_color = Color32::from_rgb(0xEC, 0xEE, 0xF2);
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(0xC4, 0xC9, 0xD1));
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(0x9A, 0xA1, 0xAC));
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(0x6F, 0x77, 0x84));

    let mut scroll = style.spacing.scroll;
    scroll.bar_width = 10.0;
    scroll.floating = false;
    scroll.bar_inner_margin = 3.0;
    scroll.bar_outer_margin = 2.0;
    scroll.handle_min_length = 32.0;
    scroll.foreground_color = true;
    style.spacing.scroll = scroll;

    style.spacing.indent = 14.0;

    style.text_styles = [
        (TextStyle::Heading, FontId::new(26.0, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(16.0, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(14.0, FontFamily::Proportional)),
        (TextStyle::Small, FontId::new(12.0, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(12.0, FontFamily::Monospace)),
    ]
    .into();

    ctx.set_style(style);
}

/// One row per distinct headword (case/diacritic-insensitive). When several
/// dictionaries match, the Picture Dictionary's row wins so its image leads.
fn dedupe_results(items: Vec<(usize, String)>, dicts: &[LoadedDict]) -> Vec<(usize, String)> {
    let mut best: std::collections::HashMap<String, (usize, String)> = std::collections::HashMap::new();
    for (dict_idx, word) in items {
        let key = silverdict_core::folding::apply(&word, false);
        let better = match best.get(&key) {
            None => true,
            Some((cur, _)) => is_picture_dict(dicts, dict_idx) && !is_picture_dict(dicts, *cur),
        };
        if better {
            best.insert(key, (dict_idx, word));
        }
    }
    let mut out: Vec<(usize, String)> = best.into_values().collect();
    out.sort_by(|a, b| a.1.cmp(&b.1));
    out
}

/// True when the dictionary at `idx` is the Picture Dictionary.
fn is_picture_dict(dicts: &[LoadedDict], idx: usize) -> bool {
    dicts.get(idx)
        .map(|d| d.dict.info().name.contains("Picture"))
        .unwrap_or(false)
}

/// Compact "1.2M" / "18.7k" formatting for counts.
fn human_count(n: usize) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 10_000 {
        format!("{:.0}k", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

/// Shortens a long dictionary name for the result row gutter.
fn short_dict_name(name: &str) -> String {
    let trimmed = name.trim();
    let words: Vec<&str> = trimmed.split_whitespace().collect();
    if trimmed.chars().count() <= 14 {
        return trimmed.to_string();
    }
    let abbr: String = words.iter().take(4).filter_map(|w| w.chars().next()).collect();
    let abbr = abbr.to_uppercase();
    if abbr.len() >= 2 {
        abbr
    } else {
        trimmed.chars().take(12).collect()
    }
}

/// Decodes the embedded app icon for the window title bar and taskbar.
fn load_app_icon() -> egui::IconData {
    const PNG: &[u8] = include_bytes!("../../../icons/programicon.png");
    let image = image::load_from_memory(PNG)
        .expect("embedded icon must decode")
        .into_rgba8();
    let (width, height) = image.dimensions();
    egui::IconData { rgba: image.into_raw(), width, height }
}

/// Installs the Sarabun UI font (user or system font dirs) as the primary
/// proportional font, plus Windows CJK/Thai fallbacks. Silently keeps egui
/// defaults for any file that is missing.
fn install_fallback_fonts(ctx: &egui::Context) {
    const CJK: &[&str] = &[
        "msyh.ttc", "msyhbd.ttc", "simsun.ttc", "mingliub.ttc", "msgothic.ttc",
        "meiryo.ttc", "simhei.ttf", "malgun.ttf",
    ];
    const THAI: &[&str] = &[
        "leelaui.ttf", "leelauib.ttf", "leelawi.ttf", "leelawad.ttf", "leelawadb.ttf",
        "tahoma.ttf", "cordia.ttc", "cordia.ttf", "browia.ttf", "browiah.ttf",
    ];
    let mut fonts = egui::FontDefinitions::default();

    // Sarabun weights, in the order egui will pick them for `Proportional`.
    const SARABUN: [&str; 4] = [
        "Sarabun-Regular.ttf",
        "Sarabun-Medium.ttf",
        "Sarabun-SemiBold.ttf",
        "Sarabun-Bold.ttf",
    ];
    let font_dirs: Vec<std::path::PathBuf> = {
        let mut dirs = Vec::new();
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            dirs.push(std::path::PathBuf::from(local).join("Microsoft/Windows/Fonts"));
        }
        dirs.push(std::path::PathBuf::from(r"C:\Windows\Fonts"));
        dirs
    };

    let mut sarabun_loaded = false;
    for (i, weight) in SARABUN.iter().enumerate() {
        for dir in &font_dirs {
            let path = dir.join(weight);
            let Ok(bytes) = std::fs::read(&path) else { continue };
            let key = format!("sarabun_{i}");
            fonts.font_data.insert(key, egui::FontData::from_owned(bytes).into());
            sarabun_loaded = true;
            break;
        }
    }

    // IPA / phonetic glyphs are missing from Sarabun; Segoe UI covers them.
    for (key, name) in [("ipa_fallback", "segoeui.ttf"), ("ipa_fallback2", "arial.ttf")] {
        let path = std::path::Path::new(r"C:\Windows\Fonts").join(name);
        if let Ok(bytes) = std::fs::read(&path) {
            fonts.font_data.insert(key.to_string(), egui::FontData::from_owned(bytes).into());
            break;
        }
    }

    let mut installed = sarabun_loaded;
    for (key, candidates) in [("cjk_fallback", CJK), ("thai_fallback", THAI)] {
        for candidate in candidates {
            let path = std::path::Path::new(r"C:\Windows\Fonts").join(candidate);
            let Ok(bytes) = std::fs::read(&path) else { continue };
            fonts
                .font_data
                .insert(key.to_string(), egui::FontData::from_owned(bytes).into());
            installed = true;
            break;
        }
    }

    if !installed {
        return;
    }

    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        let families = fonts.families.get_mut(&family).unwrap();
        if sarabun_loaded {
            // Prepend so Sarabun is the face egui uses first.
            for i in (0..SARABUN.len()).rev() {
                let key = format!("sarabun_{i}");
                if fonts.font_data.contains_key(&key) {
                    families.insert(0, key);
                }
            }
        }
        if fonts.font_data.contains_key("ipa_fallback") {
            families.push("ipa_fallback".to_string());
        }
        if fonts.font_data.contains_key("ipa_fallback2") {
            families.push("ipa_fallback2".to_string());
        }
        if fonts.font_data.contains_key("cjk_fallback") {
            families.push("cjk_fallback".to_string());
        }
        if fonts.font_data.contains_key("thai_fallback") {
            families.push("thai_fallback".to_string());
        }
    }
    ctx.set_fonts(fonts);
}

#[derive(Serialize, Deserialize, Clone)]
struct Config {
    #[serde(default = "default_font_size")]
    font_size: f32,
    #[serde(default = "default_max_results")]
    max_results: usize,
    /// Order of dictionary sections in the article pane.
    #[serde(default)]
    article_order: ArticleOrder,
    /// Explicit dictionary order for `ArticleOrder::Custom` (dictionary names).
    #[serde(default)]
    dict_order: Vec<String>,
}

/// How the article pane orders per-dictionary sections.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default)]
enum ArticleOrder {
    /// Same order as the dictionary list (as loaded).
    #[default]
    Loaded,
    /// Alphabetical by dictionary name.
    Name,
    /// Most words first.
    Largest,
    /// User-defined order set in Settings.
    Custom,
}

impl ArticleOrder {
    fn label(self) -> &'static str {
        match self {
            ArticleOrder::Loaded => "As loaded",
            ArticleOrder::Name => "Name (A–Z)",
            ArticleOrder::Largest => "Largest first",
            ArticleOrder::Custom => "Custom",
        }
    }
}

fn default_font_size() -> f32 {
    17.0
}
fn default_max_results() -> usize {
    150
}

impl Default for Config {
    fn default() -> Self {
        Self { font_size: 17.0, max_results: 150, article_order: ArticleOrder::Loaded, dict_order: Vec::new() }
    }
}

#[derive(Serialize, Deserialize, Default)]
struct Persisted {
    #[serde(default)]
    config: Config,
    #[serde(default)]
    history: Vec<String>,
    #[serde(default)]
    favorites: Vec<String>,
    #[serde(default)]
    disabled_dicts: Vec<String>,
    #[serde(default)]
    dict_folders: Vec<String>,
}

fn persist_path() -> Option<PathBuf> {
    // %APPDATA% (Roaming) without the `dirs` crate.
    std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(std::path::PathBuf::from)
        .map(|dir| dir.join("SilverDict").join("settings.json"))
}

fn load_persisted() -> Persisted {
    persist_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save_persisted(state: &Persisted) {
    if let Some(path) = persist_path() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(text) = serde_json::to_string_pretty(state) {
            let _ = std::fs::write(path, text);
        }
    }
}

struct LoadedDict {
    dict: std::sync::Arc<dyn Dictionary>,
    enabled: bool,
    source: PathBuf,
}

struct SilverDictApp {
    dictionaries: Vec<LoadedDict>,
    query: String,
    results: Vec<(usize, String)>,
    selected: Option<usize>,
    article: Vec<Seg>,
    history: Vec<String>,
    favorites: HashSet<String>,
    textures: std::collections::HashMap<String, egui::TextureHandle>,
    audio_stream: Option<rodio::OutputStream>,
    config: Config,
    show_settings: bool,
    show_about: bool,
    show_find: bool,
    article_find: String,
    status: String,
    search_id: egui::Id,
    find_id: egui::Id,
    dict_folders: Vec<PathBuf>,
    search_rx: Option<mpsc::Receiver<(u64, Vec<(usize, String)>)>>,
    search_gen: u64,
    show_dicts: bool,
    /// Deferred dictionary loading (must not run inside the app creator).
    load_pending: bool,
    /// Set when the window was closed to the tray; the app stays alive.
    hidden_to_tray: bool,
    /// True once the tray icon exists (creation is attempted lazily).
    tray_ready: bool,
    tray_ok: bool,
    quit_requested: bool,
}

impl SilverDictApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let persisted = load_persisted();
        let mut app = Self {
            dictionaries: Vec::new(),
            query: String::new(),
            results: Vec::new(),
            selected: None,
            article: Vec::new(),
            history: persisted.history,
            favorites: persisted.favorites.into_iter().collect(),
            textures: std::collections::HashMap::new(),
            audio_stream: None,
            config: persisted.config,

            show_settings: false,
            show_about: false,
            show_find: false,
            article_find: String::new(),
            status: "Add a folder with dictionaries (.ifo, .index, .aar, .bgl) to begin".to_string(),
            search_id: egui::Id::new("query"),
            find_id: egui::Id::new("article_find"),
            dict_folders: persisted.dict_folders.iter().map(PathBuf::from).collect(),
            search_rx: None,
            search_gen: 0,
            show_dicts: false,
            load_pending: false,
            hidden_to_tray: false,
            tray_ready: false,
            tray_ok: false,
            quit_requested: false,
        };
        // NOTE: dictionaries are NOT loaded here. Loading 14 dictionaries
        // (incl. a 73 MB BGL) synchronously inside the app-creator blocks
        // eframe's first frame, so the window never appears. Loading is
        // deferred to the first `update()` instead (see `load_pending`).
        app.status = "Loading dictionaries…".to_string();
        app.load_pending = true;
        app
    }

    fn persist(&self) {
        save_persisted(&Persisted {
            config: self.config.clone(),
            history: self.history.clone(),
            favorites: self.favorites.iter().cloned().collect(),
            disabled_dicts: self.dictionaries.iter()
                .filter(|d| !d.enabled)
                .map(|d| d.dict.info().name)
                .collect(),
            dict_folders: self.dict_folders.iter().map(|f| f.to_string_lossy().into_owned()).collect(),
        });
    }

    fn record_history(&mut self, headword: &str) {
        if headword.is_empty() {
            return;
        }
        self.history.retain(|h| h != headword);
        self.history.insert(0, headword.to_string());
        if self.history.len() > 200 {
            self.history.truncate(200);
        }
        self.persist();
    }

    fn add_dictionary_from_path(&mut self, path: &std::path::Path) -> bool {
        // Already loaded (same descriptor path)? Skip — prevents duplicates
        // when a folder is scanned more than once.
        if self.dictionaries.iter().any(|d| d.source == path) {
            return true;
        }
        match load_dictionary(path) {
            Ok(dict) => {
                let dict: std::sync::Arc<dyn Dictionary> = std::sync::Arc::from(dict);
                let info = dict.info();
                let name = info.name.clone();
                let count = info.word_count;
                let disabled: HashSet<String> = persist_path()
                    .and_then(|p| std::fs::read_to_string(p).ok())
                    .and_then(|text| serde_json::from_str::<Persisted>(&text).ok())
                    .map(|p| p.disabled_dicts.into_iter().collect())
                    .unwrap_or_default();
                let enabled = !disabled.contains(&name);
                self.status = format!("Loaded '{name}' ({count} headwords)");
                self.dictionaries.push(LoadedDict { dict, enabled, source: path.to_path_buf() });
                self.refresh_results(None);
                true
            }
            Err(err) => {
                self.status = format!("Failed to load {}: {err}", path.display());
                false
            }
        }
    }

    fn add_folder(&mut self, folder: PathBuf) {
        if self.dict_folders.iter().any(|f| f == &folder) {
            self.status = format!("Folder already remembered: {}", folder.display());
            return;
        }
        self.dict_folders.push(folder.clone());
        let found = scan_ifos(&folder);
        let mut loaded = 0usize;
        for ifo in found {
            if self.add_dictionary_from_path(&ifo) {
                loaded += 1;
            }
        }
        self.status = format!("Loaded {loaded} dictionary files from {}", folder.display());
        self.persist();
    }

    /// Show the "browse for folder" affordance only when nothing is loaded.
    /// A remembered folder that yielded no dictionaries is surfaced in the
    /// dictionary manager instead, not as a page-level prompt.
    fn needs_folder_prompt(&self) -> bool {
        self.dictionaries.is_empty()
    }

    fn unload_folder(&mut self, index: usize) {
        if index >= self.dict_folders.len() {
            return;
        }
        let folder = self.dict_folders.remove(index);
        self.dictionaries.retain(|loaded| !loaded.source.starts_with(&folder));
        self.refresh_results(None);
        self.persist();
        self.status = format!("Unloaded folder: {}", folder.display());
    }

    fn refresh_results(&mut self, ctx: Option<&egui::Context>) {
        self.search_gen = self.search_gen.wrapping_add(1);
        let gen = self.search_gen;
        let folded = silverdict_core::folding::apply(&self.query, false);
        if folded.is_empty() {
            self.results.clear();
            self.selected = None;
            self.article.clear();
            self.search_rx = None;
            return;
        }
        let query = self.query.clone();
        let max = self.config.max_results;
        let dicts: Vec<(usize, std::sync::Arc<dyn Dictionary>)> = self
            .dictionaries
            .iter()
            .enumerate()
            .filter(|(_, d)| d.enabled)
            .map(|(i, d)| (i, d.dict.clone()))
            .collect();
        if let Some(ctx) = ctx {
            let (tx, rx) = mpsc::channel();
            self.search_rx = Some(rx);
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let cancel = CancelFlag::new();
                let mut out = Vec::new();
                for (dict_idx, dict) in dicts {
                    if out.len() >= max { break; }
                    let q = Query { text: query.clone(), folded: folded.clone(), mode: LookupMode::Prefix, max: max - out.len() };
                    if let Ok(hits) = dict.lookup(&q, &cancel) {
                        for hit in hits { out.push((dict_idx, hit.headword)); }
                    }
                }
                let _ = tx.send((gen, out));
                ctx.request_repaint();
            });
        } else {
            let cancel = CancelFlag::new();
            let mut out = Vec::new();
            for (dict_idx, dict) in dicts {
                if out.len() >= max { break; }
                let q = Query { text: query.clone(), folded: folded.clone(), mode: LookupMode::Prefix, max: max - out.len() };
                if let Ok(hits) = dict.lookup(&q, &cancel) {
                    for hit in hits { out.push((dict_idx, hit.headword)); }
                }
            }
            self.results = dedupe_results(out, &self.dictionaries);
            self.search_rx = None;
        }
    }

    /// Creates the tray icon once, with an Open/Quit context menu.
    /// Creates the Win32 tray icon once. Returns whether it is available.
    fn ensure_tray(&mut self, _ctx: &egui::Context) {
        if self.tray_ready {
            return;
        }
        self.tray_ready = true;
        #[cfg(target_os = "windows")]
        {
            self.tray_ok = tray_win::init();
            if !self.tray_ok {
                self.status = "System tray unavailable".to_string();
            }
        }
    }

    /// Applies a tray menu action (Open / Quit).
    fn poll_tray(&mut self, ctx: &egui::Context) {
        #[cfg(target_os = "windows")]
        {
            match tray_win::take_action() {
                tray_win::ACTION_OPEN => {
                    // The tray already called ShowWindow; egui only needs to
                    // know the window is visible again.
                    self.hidden_to_tray = false;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                tray_win::ACTION_QUIT => {
                    self.quit_requested = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                _ => {}
            }
        }
    }

    /// Loads every dictionary in the remembered folders. Called once from
    /// `update()` (never from the app creator, which would block frame one).
    fn load_dictionaries(&mut self) {
        let folders = self.dict_folders.clone();
        let mut total = 0usize;
        for folder in &folders {
            for file in scan_ifos(folder) {
                if self.add_dictionary_from_path(&file) {
                    total += 1;
                }
            }
        }
        self.status = if total == 0 {
            if self.dict_folders.is_empty() {
                "Add a folder with dictionaries (.ifo, .index, .aar, .bgl) to begin".to_string()
            } else {
                "No dictionaries found in the remembered folders".to_string()
            }
        } else {
            format!("Restored {total} dictionaries from folders")
        };
    }

    fn poll_search(&mut self) {
        let Some(rx) = &self.search_rx else { return };
        match rx.try_recv() {
            Ok((gen, results)) if gen == self.search_gen => {
                self.results = dedupe_results(results, &self.dictionaries);
                self.search_rx = None;
            }
            Ok(_) => {} // stale
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => { self.search_rx = None; }
        }
    }

    fn lookup_and_show(&mut self, index: usize) {
        self.selected = Some(index);
        let Some(&(dict_idx, _)) = self.results.get(index) else {
            return;
        };
        let headword = self.results[index].1.clone();
        let Some(loaded) = self.dictionaries.get(dict_idx) else {
            return;
        };
        let mut html = String::new();
        let cancel = CancelFlag::new();
        if let Ok(hits) = loaded.dict.lookup(&Query::exact(&headword), &cancel) {
            for hit in hits {
                if let Ok(article) = loaded.dict.article(hit.entry) {
                    html.push_str(&article.html);
                    html.push_str("\n");
                }
            }
        }
        if html.trim().is_empty() {
            html = "<div>(no article found)</div>".to_string();
        }
        self.article = parse_article(&html);
        self.record_history(&headword);
    }

    /// Routes a link/action emitted by the article renderer.
    fn dispatch_article_link(&mut self, link: &str, ctx: &egui::Context) {
        if link.starts_with("gdau://") {
            self.play_audio(&link["gdau://".len()..]);
        } else if let Some(word) = link.strip_prefix("lookup:") {
            let word = word.to_string();
            self.lookup_word(&word, ctx);
        } else if link.starts_with("bword:") || link.starts_with("gdlookup://localhost/") {
            let target = link
                .strip_prefix("bword:")
                .or_else(|| link.strip_prefix("gdlookup://localhost/"))
                .unwrap_or("");
            let word = target.split(['#', '?']).next().unwrap_or("");
            let decoded = url_decode(word);
            if !decoded.is_empty() {
                self.lookup_word(&decoded, ctx);
            }
        } else if link.starts_with("http://") || link.starts_with("https://") {
            let _ = webbrowser::open(link);
        }
    }

    fn lookup_word(&mut self, word: &str, ctx: &egui::Context) {
        self.query = word.to_string();
        self.refresh_results(Some(ctx));
    }

    fn render_article(&mut self, ui: &mut egui::Ui, wrap_width: f32) -> Option<String> {
        let mut open_link: Option<String> = None;
        let mut line: Vec<Seg> = Vec::new();

        let find_query = self.article_find.clone();
        // Word-level wrapping: each word is its own Label inside a wrapped
        // row, so lines break at spaces regardless of egui layout quirks.
        let flush = |ui: &mut egui::Ui, line: &mut Vec<Seg>, font_size: f32, open: &mut Option<String>, find_query: &str| {
            if line.is_empty() {
                return;
            }
            let wrap = if wrap_width > 0.0 { wrap_width } else { ui.available_width() };
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.set_max_width(wrap);
                for seg in line.drain(..) {
                    let Seg::Text(text) = seg else { continue };
                    for piece in expand_find_match(text, &find_query) {
                        let base_color = piece
                            .seg
                            .color
                            .unwrap_or_else(|| if piece.seg.link.is_some() { ui.visuals().hyperlink_color } else { ui.visuals().text_color() });
                        let link = piece.seg.link.clone();
                        let mut rest = piece.seg.text.as_str();
                        loop {
                            if rest.is_empty() {
                                break;
                            }
                            let (word, tail) = match rest.find(' ') {
                                Some(i) => (&rest[..i], &rest[i + 1..]),
                                None => (rest, ""),
                            };
                            let mut rt = egui::RichText::new(format!("{word} ")).size(font_size).color(base_color);
                            if piece.seg.bold { rt = rt.strong(); }
                            if piece.seg.italic { rt = rt.italics(); }
                            if piece.highlight {
                                rt = rt.background_color(egui::Color32::from_rgb(255, 227, 86));
                            }
                            let lbl = egui::Label::new(rt);
                            // Every word is interactive so Ctrl+double-click can
                            // look it up; real links keep their own click.
                            let resp = ui.add(lbl.sense(egui::Sense::click()));
                            let ctrl = ui.input(|i| i.modifiers.command);
                            if ctrl && resp.double_clicked() {
                                let word = clean_word(word);
                                if word.chars().any(|c| c.is_alphanumeric()) {
                                    *open = Some(format!("lookup:{word}"));
                                }
                            } else if let Some(href) = &link {
                                if resp.clicked() {
                                    *open = Some(href.clone());
                                }
                            }
                            rest = tail;
                        }
                    }
                }
            });
        };

        let article = std::mem::take(&mut self.article);
        for seg in &article {
            match seg {
                Seg::Break => {
                    flush(ui, &mut line, self.config.font_size, &mut open_link, &find_query);
                    ui.add_space(4.0);
                }
                Seg::Image(src) => {
                    flush(ui, &mut line, self.config.font_size, &mut open_link, &find_query);
                    // Images get their own full-width row: inside the wrapped
                    // text flow they can collapse to zero width.
                    ui.vertical(|ui| {
                        ui.set_max_width(ui.available_width());
                        self.render_image(ui, src);
                    });
                    ui.add_space(6.0);
                }
                Seg::Text(t) => {
                    if t.text.contains('\n') {
                        for part in t.text.split('\n') {
                            if !part.is_empty() {
                                let mut part_seg = t.clone();
                                part_seg.text = part.to_string();
                                line.push(Seg::Text(part_seg));
                            }
                            flush(ui, &mut line, self.config.font_size, &mut open_link, &find_query);
                        }
                    } else {
                        line.push(seg.clone());
                    }
                }
            }
        }
        flush(ui, &mut line, self.config.font_size, &mut open_link, &find_query);
        self.article = article;
        open_link
    }

    fn play_audio(&mut self, name: &str) {
        let name = url_decode(name);
        let bytes = self.dictionaries.iter().find_map(|loaded| {
            loaded
                .dict
                .resource(&name)
                .ok()
                .flatten()
                .or_else(|| {
                    name.rsplit('/')
                        .next()
                        .and_then(|base| loaded.dict.resource(base).ok().flatten())
                })
                .map(|b| b.to_vec())
        });
        let Some(bytes) = bytes else {
            self.status = format!("Audio resource not found: {name}");
            return;
        };
        if self.audio_stream.is_none() {
            self.audio_stream = rodio::OutputStreamBuilder::open_default_stream().ok();
        }
        let Some(stream) = &self.audio_stream else {
            self.status = "No audio output device available".to_string();
            return;
        };
        match rodio::Decoder::new(std::io::Cursor::new(bytes)) {
            Ok(source) => {
                let sink = rodio::Sink::connect_new(stream.mixer());
                sink.append(source);
                sink.detach();
                self.status = format!("Playing {name}");
            }
            Err(err) => {
                self.status = format!("Cannot decode audio {name}: {err}");
            }
        }
    }

    fn render_data_image(&mut self, ui: &mut egui::Ui, _src: &str, rest: &str) {
        let Some((meta, payload)) = rest.split_once(',') else {
            ui.label(egui::RichText::new("[malformed data: URI]").weak());
            return;
        };
        if !meta.contains(";base64") {
            ui.label(egui::RichText::new("[unsupported non-base64 data: URI]").weak());
            return;
        }
        use base64::Engine;
        let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(payload) else {
            ui.label(egui::RichText::new("[invalid base64 image]").weak());
            return;
        };
        // Cache key: hash of the URI (data URIs can be large)
        let mut hash: u64 = 0xcbf29ce484222325;
        for byte in bytes.iter().step_by(97).chain(bytes.iter().rev().step_by(211)) {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        let key = format!("data:{hash:016x}:{}", bytes.len());
        let texture = match self.textures.get(&key) {
            Some(texture) => texture.clone(),
            None => match decode_image(&bytes)
                .map(|image| ui.ctx().load_texture(&key, image, egui::TextureOptions::LINEAR))
            {
                Some(texture) => {
                    self.textures.insert(key, texture.clone());
                    texture
                }
                None => {
                    ui.label(egui::RichText::new("[undecodable image]").weak());
                    return;
                }
            },
        };
        let size = texture.size_vec2();
        // 1.5x the previous display size, still capped to the pane.
        let scale = ((630.0 / size.x).min(450.0 / size.y) * 1.5).min(1.5);
        ui.image((texture.id(), size * scale));
    }

    fn render_image(&mut self, ui: &mut egui::Ui, src: &str) {
        if let Some(rest) = src.strip_prefix("data:") {
            self.render_data_image(ui, src, rest);
            return;
        }
        let name = src.strip_prefix("bres://").unwrap_or(src).to_string();
        let key = name.to_ascii_lowercase();
        let texture = match self.textures.get(&key) {
            Some(texture) => texture.clone(),
            None => {
                let bytes = self
                    .dictionaries
                    .iter()
                    .find_map(|loaded| {
                        loaded
                            .dict
                            .resource(&name)
                            .ok()
                            .flatten()
                            .or_else(|| {
                                name.rsplit('/')
                                    .next()
                                    .and_then(|base| loaded.dict.resource(base).ok().flatten())
                            })
                    });
                let texture = bytes
                    .and_then(|bytes| decode_image(&bytes))
                    .map(|image| ui.ctx().load_texture(&name, image, egui::TextureOptions::LINEAR));
                match texture {
                    Some(texture) => {
                        self.textures.insert(key.clone(), texture.clone());
                        texture
                    }
                    None => {
                        ui.label(egui::RichText::new(format!("[image: {name}]")).weak());
                        return;
                    }
                }
            }
        };
        let size = texture.size_vec2();
        // 1.5x the previous display size, still capped to the pane.
        let scale = ((630.0 / size.x).min(450.0 / size.y) * 1.5).min(1.5);
        ui.image((texture.id(), size * scale));
    }

    /// Result row as a rounded card with a subtle selected tint, mobile-app style.
    fn word_row(&self, ui: &mut egui::Ui, headword: &str, selected: bool) -> egui::Response {
        let full_w = ui.available_width();
        let (outer, response) =
            ui.allocate_exact_size(egui::vec2(full_w, 56.0), egui::Sense::click());

        // Card inset so cards read as separate tiles.
        let card = outer.shrink2(egui::vec2(4.0, 4.0));
        if !ui.is_rect_visible(card) {
            return response;
        }
        let fill = if selected {
            C_ACCENT
        } else if response.hovered() {
            egui::Color32::from_rgb(0xF7, 0xF9, 0xFC)
        } else {
            C_CARD
        };
        ui.painter().rect_filled(card, egui::CornerRadius::same(C_RADIUS), fill);
        if !selected {
            ui.painter().rect_stroke(
                card,
                egui::CornerRadius::same(C_RADIUS),
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0xE8, 0xEB, 0xF1)),
                egui::StrokeKind::Inside,
            );
        }

        // Highlight the typed prefix. `typed.len()` is a byte count, so it can
        // land inside a multi-byte char (Thai, CJK, accents); shrink to a valid
        // boundary instead of panicking on split_at.
        let typed = self.query.trim();
        let typed_lower = typed.to_lowercase();
        let (prefix, rest) = match headword.to_lowercase().starts_with(&typed_lower) {
            true if !typed.is_empty() => {
                let mut cut = typed.len().min(headword.len());
                while cut > 0 && !headword.is_char_boundary(cut) {
                    cut -= 1;
                }
                headword.split_at(cut)
            }
            _ => ("", headword),
        };

        let ink = if selected { egui::Color32::WHITE } else { C_T1 };
        let accent = if selected {
            egui::Color32::from_rgb(0xC7, 0xDD, 0xFF)
        } else {
            C_ACCENT
        };

        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = card.width() - 32.0;
        job.wrap.max_rows = 1;
        job.wrap.break_anywhere = true;
        let font = egui::FontId::proportional(16.0);
        if !prefix.is_empty() {
            job.append(prefix, 0.0, egui::TextFormat {
                font_id: font.clone(),
                color: accent,
                ..Default::default()
            });
        }
        job.append(rest, 0.0, egui::TextFormat { font_id: font, color: ink, ..Default::default() });
        let galley = ui.fonts(|f| f.layout_job(job));
        ui.painter().galley(
            egui::pos2(card.left() + 16.0, card.center().y - galley.size().y * 0.5),
            galley,
            ink,
        );
        response
    }

    /// Right pane: article header then the rendered article body.
    fn article_pane_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, wrap_width: f32) {
        // Centre the reading column: 24px top, 64px bottom padding per spec.
        let avail = ui.available_width();
        let col = wrap_width.min((avail - 96.0).max(320.0));
        let inset = ((avail - col) * 0.5).max(48.0);

        let Some(headword) = self.selected.and_then(|i| self.results.get(i)).map(|(_, h)| h.clone()) else {
            // Empty state: tile + heading + hint, vertically near 40%.
            ui.add_space(120.0);
            ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(64.0, 64.0), egui::Sense::hover());
                ui.painter().rect_filled(rect, egui::CornerRadius::same(12), C_PANEL);
                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "Aa", egui::FontId::proportional(28.0), C_T3);
                ui.add_space(12.0);
                let total: usize = self.dictionaries.iter().map(|d| d.dict.info().word_count).sum();
                ui.label(egui::RichText::new(format!("Search {} headwords", human_count(total))).size(18.0).strong().color(C_T1));
                ui.add_space(6.0);
                ui.label(egui::RichText::new("Type a word, or press Ctrl+L").size(14.0).color(C_T3));
                if self.needs_folder_prompt() {
                    ui.add_space(16.0);
                    if ui.button(egui::RichText::new("Choose dictionary folder\u{2026}").size(14.0)).clicked() {
                        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                            self.add_folder(folder);
                        }
                    }
                }
            });
            return;
        };

        let scroll_id = format!("article_scroll_{}", headword);
        egui::ScrollArea::vertical()
            .id_salt(scroll_id)
            .auto_shrink([false, false])
            .show(ui, |ui| {
        ui.horizontal_top(|ui| {
            ui.add_space(inset);
            ui.allocate_ui_with_layout(
                egui::vec2(col, 0.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_max_width(col);
                    ui.add_space(12.0);

                    // Headword 34 Bold.
                    ui.label(egui::RichText::new(&headword).size(34.0).strong().color(C_T1));
                    ui.add_space(6.0);

                    // Dictionary jump chips (one per dictionary holding the word).
                    // `info()` clones the descriptor, so fetch it once per
                    // dictionary instead of once per comparison inside the sorts.
                    let infos: Vec<DictInfo> = self
                        .dictionaries
                        .iter()
                        .map(|d| d.dict.info())
                        .collect();
                    let mut hits: Vec<(usize, String)> = infos
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| {
                            self.dictionaries[*i].enabled
                                && self.results.iter().any(|(di, h)| di == i && h == &headword)
                        })
                        .map(|(i, info)| (i, info.name.clone()))
                        .collect();
                    // Picture Dictionary first: its images are the point of the
                    // entry, so it leads the article; others append after.
                    hits.sort_by_key(|(i, _)| {
                        if infos[*i].name.contains("Picture") { 0 } else { 1 }
                    });
                    // Apply the user's article section ordering.
                    let order = self.config.article_order;
                    match order {
                        ArticleOrder::Loaded => {}
                        ArticleOrder::Name => {
                            hits.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()));
                        }
                        ArticleOrder::Largest => {
                            hits.sort_by_key(|(i, _)| {
                                std::cmp::Reverse(infos[*i].word_count)
                            });
                        }
                        ArticleOrder::Custom => {
                            let ranks: std::collections::HashMap<&str, usize> = self
                                .config
                                .dict_order
                                .iter()
                                .enumerate()
                                .map(|(n, name)| (name.as_str(), n))
                                .collect();
                            hits.sort_by_key(|(_, name)| {
                                ranks.get(name.as_str()).copied().unwrap_or(usize::MAX)
                            });
                        }
                    }
                    if hits.len() > 1 {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(6.0, 4.0);
                            for (_, name) in &hits {
                                let hue = dict_hue(name);
                                let label = short_dict_name(name);
                                let (r, resp) = ui.allocate_exact_size(
                                    egui::vec2(ui.fonts(|f| f.layout_no_wrap(label.clone(), egui::FontId::proportional(11.0), hue).size().x) + 16.0, 22.0),
                                    egui::Sense::click(),
                                );
                                let tint = egui::Color32::from_rgba_unmultiplied(hue.r(), hue.g(), hue.b(), 26);
                                ui.painter().rect_filled(r, egui::CornerRadius::same(4), if resp.hovered() { tint.gamma_multiply(1.6) } else { tint });
                                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(11.0), hue);
                            }
                        });
                        ui.add_space(10.0);
                    }

                    // Divider.
                    let w = ui.available_width();
                    let (dr, _) = ui.allocate_exact_size(egui::vec2(w, 1.0), egui::Sense::hover());
                    ui.painter().hline(dr.x_range(), dr.center().y, egui::Stroke::new(1.0_f32, C_LINE));
                    ui.add_space(16.0);

                    // Entries from each matching dictionary, section by section.
                    for (dict_idx, dict_name) in std::mem::take(&mut hits) {
                        let hue = dict_hue(&dict_name);

                        // Section header: 32px, panel fill, 3px hue spine.
                        let (hr, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), egui::Sense::hover());
                        ui.painter().rect_filled(hr, egui::CornerRadius::ZERO, C_PANEL);
                        ui.painter().rect_filled(
                            egui::Rect::from_min_size(hr.min, egui::vec2(3.0, 32.0)),
                            egui::CornerRadius::ZERO,
                            hue,
                        );
                        ui.painter().text(
                            egui::pos2(hr.left() + 14.0, hr.center().y),
                            egui::Align2::LEFT_CENTER,
                            &dict_name,
                            egui::FontId::proportional(13.0),
                            C_T1,
                        );
                        ui.add_space(12.0);

                        // Body: render this dictionary's article segments.
                        let mut html = String::new();
                        let cancel = CancelFlag::new();
                        if let Some(loaded) = self.dictionaries.get(dict_idx) {
                            if let Ok(found) = loaded.dict.lookup(&Query::exact(&headword), &cancel) {
                                for hit in found {
                                    if let Ok(a) = loaded.dict.article(hit.entry) {
                                        html.push_str(&a.html);
                                    }
                                }
                            }
                        }
                        if html.trim().is_empty() {
                            ui.label(egui::RichText::new("No entry in this dictionary.").size(13.0).color(C_T3));
                        } else {
                            self.article = parse_article(&html);
                            if let Some(link) = self.render_article(ui, col - 4.0) {
                                self.dispatch_article_link(&link, ctx);
                            }
                        }
                        ui.add_space(20.0);
                    }
                    ui.add_space(40.0);
                },
            );
        });
            });
    }

    /// Dictionary manager modal body.
    fn dict_manager_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            if ui.button("Add folder…").clicked() {
                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                    self.add_folder(folder);
                }
            }
            ui.label(egui::RichText::new(format!(
                "{} loaded · {} enabled",
                self.dictionaries.len(),
                self.dictionaries.iter().filter(|d| d.enabled).count()
            )).small().weak());
        });
        ui.separator();

        let mut toggle: Option<usize> = None;
        let mut remove: Option<usize> = None;
        let mut remove_folder: Option<usize> = None;
        egui::ScrollArea::vertical().max_height(320.0).auto_shrink([false, true]).show(ui, |ui| {
            if !self.dict_folders.is_empty() {
                ui.label(egui::RichText::new("REMEMBERED FOLDERS").small().weak());
                for (idx, folder) in self.dict_folders.iter().enumerate() {
                    ui.horizontal(|ui| {
                        let label = folder.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| folder.display().to_string());
                        ui.label(label).on_hover_text(folder.display().to_string());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(egui::Button::new("Unload").frame(false)).clicked() {
                                remove_folder = Some(idx);
                            }
                        });
                    });
                }
                ui.add_space(6.0);
                ui.separator();
            }
            ui.label(egui::RichText::new("DICTIONARIES").small().weak());
            for (idx, loaded) in self.dictionaries.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    if ui.checkbox(&mut loaded.enabled, "").changed() {
                        toggle = Some(idx);
                    }
                    let info = loaded.dict.info();
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new(&info.name).strong());
                        ui.label(egui::RichText::new(format!("{} headwords", info.word_count)).small().weak());
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new("Remove").frame(false)).clicked() {
                            remove = Some(idx);
                        }
                    });
                });
            }
        });

        if toggle.is_some() {
            self.refresh_results(Some(ctx));
            self.persist();
        }
        if let Some(idx) = remove {
            self.dictionaries.remove(idx);
            self.refresh_results(Some(ctx));
        }
        if let Some(idx) = remove_folder {
            self.unload_folder(idx);
        }
    }
}

impl eframe::App for SilverDictApp {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        #[cfg(target_os = "windows")]
        tray_win::shutdown();
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Tray icon (created once) and its menu actions — first, so it exists
        // even while dictionaries are still loading.
        self.ensure_tray(ctx);
        self.poll_tray(ctx);
        if self.load_pending {
            self.load_pending = false;
            self.load_dictionaries();
        }
        egui::TopBottomPanel::bottom("status_bar")
            .exact_height(28.0)
            .frame(egui::Frame::new().fill(egui::Color32::from_rgb(0xDD, 0xE2, 0xEA)).inner_margin(egui::Margin::symmetric(12, 4)).stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0xC9, 0xCF, 0xD8))))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let txt = if self.status.is_empty() { "Ready".to_string() } else { self.status.clone() };
                    ui.label(egui::RichText::new(txt).size(12.0).color(C_T2));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(egui::RichText::new("\u{2699}").size(14.0).color(C_T2)).frame(false)).on_hover_text("Settings").clicked() {
                            self.show_settings = !self.show_settings;
                        }
                        if ui.add(egui::Button::new(egui::RichText::new("\u{2630}").size(14.0).color(C_T2)).frame(false)).on_hover_text("Dictionaries (Ctrl+D)").clicked() {
                            self.show_dicts = !self.show_dicts;
                        }
                        if ui.add(egui::Button::new(egui::RichText::new("\u{24D8}").size(14.0).color(C_T2)).frame(false)).on_hover_text("About SilverDict").clicked() {
                            self.show_about = true;
                        }
                        let enabled = self.dictionaries.iter().filter(|d| d.enabled).count();
                        ui.label(egui::RichText::new(format!("{enabled}/{} dictionaries", self.dictionaries.len())).size(12.0).color(C_T2));
                        if self.tray_ok {
                            ui.label(egui::RichText::new("• tray").size(12.0).color(C_T3));
                        }
                    });
                });
            });

        self.poll_search();
        // Global shortcuts: Ctrl+L focuses search, Ctrl+F opens article find
        let ctrl_l = egui::KeyboardShortcut::new(egui::Modifiers::CTRL, egui::Key::L);
        if ctx.input_mut(|i| i.consume_shortcut(&ctrl_l)) {
            ctx.memory_mut(|m| m.request_focus(self.search_id));
        }
        let ctrl_f = egui::KeyboardShortcut::new(egui::Modifiers::CTRL, egui::Key::F);
        if ctx.input_mut(|i| i.consume_shortcut(&ctrl_f)) {
            self.show_find = true;
            ctx.memory_mut(|m| m.request_focus(self.find_id));
        }
        let ctrl_d = egui::KeyboardShortcut::new(egui::Modifiers::CTRL, egui::Key::D);
        if ctx.input_mut(|i| i.consume_shortcut(&ctrl_d)) {
            self.show_dicts = !self.show_dicts;
        }
        if ui_wants_escape_clear(ctx, self.show_find) {
            self.show_find = false;
            self.article_find.clear();
        }

        // Hide to the tray on close only. Minimise-to-tray is intentionally not
        // done here: `viewport().minimized` can read true during window
        // creation, which made the app hide itself on launch.
        if self.tray_ok && !self.quit_requested {
            if ctx.input(|i| i.viewport().close_requested()) {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                self.hidden_to_tray = true;
            }
        }

        // Status bar (bottom) — plain information only.
        // Sidebar: search + results (no separate top bar).
        egui::SidePanel::left("sidebar")
            .resizable(true)
            .default_width(348.0)
            .min_width(300.0)
            .max_width(460.0)
            .frame(egui::Frame::new().fill(C_BG).inner_margin(egui::Margin { left: 10, right: 10, top: 10, bottom: 10 }))
            .show(ctx, |ui| {
                egui::Frame::new()
                    .inner_margin(egui::Margin { left: 12, right: 12, top: 10, bottom: 10 })
                    .show(ui, |ui| {
                        let w = ui.available_width();
                        egui::Frame::new()
                            .fill(C_CARD)
                            .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0xE8, 0xEB, 0xF1)))
                            .corner_radius(egui::CornerRadius::same(C_RADIUS))
                            .inner_margin(egui::Margin::symmetric(14, 12))
                            .shadow(egui::epaint::Shadow {
                                offset: [0, 2],
                                blur: 10,
                                spread: 0,
                                color: egui::Color32::from_black_alpha(14),
                            })
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new("\u{1F50D}").size(15.0).color(C_T3));
                                    let resp = ui.add(
                                        egui::TextEdit::singleline(&mut self.query)
                                            .id(self.search_id)
                                            .frame(false)
                                            .desired_width(w - 60.0)
                                            .font(egui::FontId::proportional(18.0))
                                            .hint_text(egui::RichText::new("ค้นหาคำ / Search").color(C_T3)),
                                    );
                                    if resp.changed() {
                                        self.refresh_results(Some(ctx));
                                    }
                                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !self.results.is_empty() {
                                        self.lookup_and_show(0);
                                    }
                                });
                            });
                    });

                let hdr_rect = ui.available_rect_before_wrap();
                let (hd, hd_resp) = ui.allocate_exact_size(egui::vec2(hdr_rect.width(), 32.0), egui::Sense::click());
                ui.painter().hline(hd.x_range(), hd.bottom() - 0.5, egui::Stroke::new(1.0_f32, C_LINE));
                let count = self.results.len();
                let label = if self.query.trim().is_empty() {
                    "RECENT".to_string()
                } else {
                    format!("{count} RESULT{}", if count == 1 { "" } else { "S" })
                };
                ui.painter().text(
                    egui::pos2(hd.left() + 16.0, hd.center().y),
                    egui::Align2::LEFT_CENTER,
                    label,
                    egui::FontId::proportional(11.0),
                    C_T3,
                );
                let scope = format!("{} dicts \u{25BE}", self.dictionaries.iter().filter(|d| d.enabled).count());
                ui.painter().text(
                    egui::pos2(hd.right() - 12.0, hd.center().y),
                    egui::Align2::RIGHT_CENTER,
                    scope,
                    egui::FontId::proportional(11.0),
                    C_T3,
                );
                if hd_resp.clicked() {
                    self.show_dicts = true;
                }

                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    if self.query.trim().is_empty() {
                        if self.history.is_empty() {
                            ui.add_space(24.0);
                            ui.vertical_centered(|ui| {
                                ui.label(egui::RichText::new("Type a word to look it up").size(13.0).color(C_T3));
                            });
                            return;
                        }
                        let entries: Vec<String> = self.history.iter().take(40).cloned().collect();
                        for entry in entries {
                            if self.word_row(ui, &entry, false).clicked() {
                                self.lookup_word(&entry, ctx);
                            }
                        }
                        return;
                    }
                    if self.results.is_empty() {
                        ui.add_space(24.0);
                        if self.search_rx.is_some() {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(egui::RichText::new("Searching\u{2026}").size(13.0).color(C_T3));
                            });
                        } else {
                            ui.vertical_centered(|ui| {
                                ui.add_space(96.0);
                                ui.label(egui::RichText::new(format!("No match for \u{201C}{}\u{201D}", self.query)).size(15.0).strong().color(C_T1));
                                ui.add_space(6.0);
                                ui.label(egui::RichText::new("Try fewer letters or enable more dictionaries").size(13.0).color(C_T3));
                                if self.dictionaries.iter().any(|d| !d.enabled) {
                                    ui.add_space(12.0);
                                    if ui.button(egui::RichText::new("Enable all dictionaries").size(13.0)).clicked() {
                                        for d in self.dictionaries.iter_mut() { d.enabled = true; }
                                        self.refresh_results(Some(ctx));
                                        self.persist();
                                    }
                                }
                            });
                        }
                        return;
                    }
                    for i in 0..self.results.len() {
                        let headword = self.results[i].1.clone();
                        let selected = self.selected == Some(i);
                        if self.word_row(ui, &headword, selected).clicked() {
                            self.lookup_and_show(i);
                        }
                    }
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(egui::Color32::WHITE).inner_margin(egui::Margin::ZERO))
            .show(ctx, |ui| {
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let enabled = self.dictionaries.iter().filter(|d| d.enabled).count();
                            ui.label(egui::RichText::new(format!("{enabled} of {} dictionaries searchable", self.dictionaries.len())).size(12.0).color(C_T3));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let headword = self.selected.and_then(|i| self.results.get(i)).map(|(_, h)| h.clone());
                                if let Some(hw) = &headword {
                                    let is_fav = self.favorites.contains(hw);
                                    if ui.add(egui::Button::new(egui::RichText::new(if is_fav { "\u{2605}" } else { "\u{2606}" }).size(15.0).color(if is_fav { C_STAR } else { C_T2 })).frame(false)).on_hover_text("Favourite").clicked() {
                                        if is_fav { self.favorites.remove(hw); } else { self.favorites.insert(hw.clone()); }
                                        self.persist();
                                    }
                                    if ui.add(egui::Button::new(egui::RichText::new("\u{29C9}").size(15.0).color(C_T2)).frame(false)).on_hover_text("Copy article").clicked() {
                                        let text: String = self.article.iter().filter_map(|s| match s { Seg::Text(t) => Some(t.text.as_str()), _ => None }).collect();
                                        ctx.copy_text(text);
                                        self.status = "Article copied".to_string();
                                    }
                                }
                                if ui.add(egui::Button::new(egui::RichText::new("\u{2315}").size(15.0).color(if self.show_find { C_ACCENT } else { C_T2 })).frame(false)).on_hover_text("Find in article (Ctrl+F)").clicked() {
                                    self.show_find = !self.show_find;
                                    if self.show_find { ctx.memory_mut(|m| m.request_focus(self.find_id)); }
                                }
                            });
                        });
                    });
                let r = ui.available_rect_before_wrap();
                ui.painter().hline(r.x_range(), r.top(), egui::Stroke::new(1.0_f32, C_LINE));

                if self.show_find {
                    egui::Frame::new().fill(C_SIDE).inner_margin(egui::Margin::symmetric(12, 6)).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut self.article_find).id(self.find_id).desired_width(220.0).hint_text("Find in article\u{2026}"));
                            let m = count_article_matches(&self.article, &self.article_find);
                            if !self.article_find.is_empty() {
                                ui.label(egui::RichText::new(format!("{m} matches")).size(12.0).color(C_T3));
                            }
                            if ui.add(egui::Button::new(egui::RichText::new("\u{2715}").size(12.0)).frame(false)).clicked() {
                                self.show_find = false;
                                self.article_find.clear();
                            }
                        });
                    });
                }

                ui.add_space(6.0);
                self.article_pane_ui(ui, ctx, 740.0);
            });

        if self.show_about {
            egui::Window::new("About SilverDict")
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .collapsible(false)
                .resizable(false)
                .fixed_size([360.0, 220.0])
                .show(ctx, |ui| {
                    ui.heading("SilverDict");
                    ui.label(format!("Version {}", env!("CARGO_PKG_VERSION")));
                    ui.label("A Rust reimplementation of GoldenDict.");
                    ui.label("Licensed under GNU GPLv3 or later.");
                    ui.separator();
                    ui.label("Dictionary formats: StarDict, Dictd, Aard2, Babylon BGL");
                    ui.label("Source: github.com/goldendict/goldendict");
                    if ui.button("Close").clicked() {
                        self.show_about = false;
                    }
                });
        }

        if self.show_dicts {
            let mut open = self.show_dicts;
            egui::Window::new("Dictionaries")
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .collapsible(false)
                .resizable(true)
                .default_width(460.0)
                .open(&mut open)
                .show(ctx, |ui| self.dict_manager_ui(ui, ctx));
            self.show_dicts = open;
        }

        if self.show_settings {
            egui::Window::new("Settings")
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.add(egui::Slider::new(&mut self.config.font_size, 10.0..=32.0).text("Article font size"));
                    ui.add(egui::Slider::new(&mut self.config.max_results, 20..=1000).text("Max results"));
                    ui.separator();
                    ui.label(egui::RichText::new("Article dictionary order").size(13.0).color(C_T2));
                    egui::ComboBox::from_id_salt("article_order")
                        .width(190.0)
                        .selected_text(self.config.article_order.label())
                        .show_ui(ui, |ui| {
                            for mode in [
                                ArticleOrder::Loaded,
                                ArticleOrder::Name,
                                ArticleOrder::Largest,
                                ArticleOrder::Custom,
                            ] {
                                ui.selectable_value(&mut self.config.article_order, mode, mode.label());
                            }
                        });
                    if self.config.article_order == ArticleOrder::Custom {
                        ui.label(egui::RichText::new("Order (top first) — use ▲▼ to reorder").size(11.0).color(C_T3));
                        let mut move_up: Option<usize> = None;
                        let mut move_down: Option<usize> = None;
                        let names: Vec<String> = self.dictionaries.iter().map(|d| d.dict.info().name).collect();
                        // Start from the saved order, then append any new dicts.
                        if self.config.dict_order.is_empty() {
                            self.config.dict_order = names.clone();
                        }
                        for name in names.iter() {
                            if !self.config.dict_order.contains(name) {
                                self.config.dict_order.push(name.clone());
                            }
                        }
                        self.config.dict_order.retain(|n| names.contains(n));
                        egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                            for i in 0..self.config.dict_order.len() {
                                ui.horizontal(|ui| {
                                    if ui.small_button("\u{25B2}").clicked() && i > 0 {
                                        move_up = Some(i);
                                    }
                                    if ui.small_button("\u{25BC}").clicked()
                                        && i + 1 < self.config.dict_order.len()
                                    {
                                        move_down = Some(i);
                                    }
                                    ui.label(
                                        egui::RichText::new(&self.config.dict_order[i]).size(12.5),
                                    );
                                });
                            }
                        });
                        if let Some(i) = move_up {
                            self.config.dict_order.swap(i, i - 1);
                        }
                        if let Some(i) = move_down {
                            self.config.dict_order.swap(i, i + 1);
                        }
                    }
                    if ui.button("Reset to defaults").clicked() {
                        self.config = Config::default();
                    }
                    if ui.button("Close").clicked() {
                        self.show_settings = false;
                    }
                });
            self.persist();
        }
    }
}

/// Decode image bytes to an egui ColorImage.
fn decode_image(bytes: &[u8]) -> Option<egui::ColorImage> {
    let image = image::load_from_memory(bytes).ok()?;
    let rgba = image.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Some(egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()))
}

/// True when Esc was pressed while find is open.
fn ui_wants_escape_clear(ctx: &egui::Context, show_find: bool) -> bool {
    show_find && ctx.input(|i| i.key_pressed(egui::Key::Escape))
}

struct FindPiece {
    seg: html::RichSeg,
    highlight: bool,
}

/// Splits a rich segment into pieces at (case-insensitive) query
/// boundaries, marking matched parts. Handles Unicode case folding
/// (e.g. ß expands to ss) by lowering each original char and mapping
/// back to original byte offsets.
fn expand_find_match(seg: html::RichSeg, query: &str) -> Vec<FindPiece> {
    let query_chars: Vec<char> = query.to_lowercase().chars().collect();
    if query_chars.is_empty() {
        return vec![FindPiece { seg, highlight: false }];
    }
    let mut lowered: Vec<char> = Vec::with_capacity(seg.text.len());
    let mut offsets: Vec<usize> = Vec::with_capacity(seg.text.len());
    for (byte, c) in seg.text.char_indices() {
        for lc in c.to_lowercase() {
            lowered.push(lc);
            offsets.push(byte);
        }
    }
    let byte_after = |lowered_index: usize| -> usize {
        if lowered_index < offsets.len() {
            offsets[lowered_index]
        } else {
            seg.text.len()
        }
    };

    let mut pieces = Vec::new();
    let mut src_byte = 0usize;
    let mut i = 0;
    while i + query_chars.len() <= lowered.len() {
        if lowered[i..i + query_chars.len()] == query_chars[..] {
            let match_start = offsets[i];
            let match_end = byte_after(i + query_chars.len());
            let prefix = &seg.text[src_byte..match_start];
            if !prefix.is_empty() {
                let mut prefix_seg = seg.clone();
                prefix_seg.text = prefix.to_string();
                pieces.push(FindPiece { seg: prefix_seg, highlight: false });
            }
            let mut match_seg = seg.clone();
            match_seg.text = seg.text[match_start..match_end].to_string();
            pieces.push(FindPiece { seg: match_seg, highlight: true });
            src_byte = match_end;
            i += query_chars.len();
        } else {
            i += 1;
        }
    }
    let tail = &seg.text[src_byte..];
    if !tail.is_empty() {
        let mut tail_seg = seg.clone();
        tail_seg.text = tail.to_string();
        pieces.push(FindPiece { seg: tail_seg, highlight: false });
    }
    pieces
}

fn count_article_matches(article: &[Seg], query: &str) -> usize {
    let query_chars: Vec<char> = query.to_lowercase().chars().collect();
    if query_chars.is_empty() {
        return 0;
    }
    article
        .iter()
        .filter_map(|s| match s {
            Seg::Text(text) => Some(text.text.clone()),
            _ => None,
        })
        .map(|text| {
            let chars: Vec<char> = text.to_lowercase().chars().collect();
            if chars.len() < query_chars.len() {
                return 0;
            }
            let mut count = 0;
            let mut i = 0;
            while i + query_chars.len() <= chars.len() {
                if chars[i..i + query_chars.len()] == query_chars[..] {
                    count += 1;
                    i += query_chars.len();
                } else {
                    i += 1;
                }
            }
            count
        })
        .sum()
}

/// Recursively finds dictionary descriptor files (*.ifo, *.index, *.aar,
/// *.bgl) under `dir`. Unreadable directories and non-dictionary files are
/// silently skipped.
fn scan_ifos(dir: &std::path::Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    scan_ifos_inner(dir, &mut out);
    out
}

fn scan_ifos_inner(dir: &std::path::Path, out: &mut Vec<PathBuf>) {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return, // permission denied etc.: silently skip
    };
    for entry in entries.flatten() {
        let path = entry.path();
        match entry.file_type() {
            Ok(file_type) if file_type.is_dir() => scan_ifos_inner(&path, out),
            Ok(file_type) if file_type.is_file() => {
                let is_dict = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| {
                        ["ifo", "index", "aar", "bgl"]
                            .iter()
                            .any(|ext| e.eq_ignore_ascii_case(ext))
                    })
                    .unwrap_or(false);
                if is_dict {
                    out.push(path);
                }
            }
            _ => {} // symlinks, fifos, unreadable entries: skip
        }
    }
}

/// Strips surrounding punctuation from a clicked word so lookups succeed
/// (e.g. `"(hello),"` becomes `"hello"`).
fn clean_word(w: &str) -> String {
    let trimmed: String = w
        .trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != '\'')
        .to_string();
    if trimmed.is_empty() { w.trim().to_string() } else { trimmed }
}

/// Percent-decode a gdlookup link target (+ means space).
fn url_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 3 <= bytes.len() {
            if let Ok(byte) = u8::from_str_radix(&input[i + 1..i + 3], 16) {
                out.push(byte);
                i += 3;
                continue;
            }
        }
        if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
