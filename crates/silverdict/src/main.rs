//! SilverDict — Rust port of GoldenDict.
//!
//! Load StarDict (.ifo) and Dictd (.index) dictionaries, search with
//! GoldenDict-compatible Unicode folding, read articles with basic
//! markup (bold/italic/color/links).

#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod html;

use eframe::egui;
use html::{parse_article, Seg};
use serde::{Deserialize, Serialize};
use silverdict_core::{load_dictionary, Dictionary};
use std::collections::HashSet;
use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let icon = load_app_icon();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 760.0])
            .with_icon(icon),
        ..Default::default()
    };
    eframe::run_native(
        "SilverDict",
        options,
        Box::new(|cc| {
            install_fallback_fonts(&cc.egui_ctx);
            Ok(Box::new(SilverDictApp::new(cc)))
        }),
    )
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

/// Installs Windows CJK and Thai fonts as egui fallbacks so
/// Chinese/Japanese/Korean and Thai text renders. Silently keeps
/// egui defaults if none is found.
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
    let mut installed = false;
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
    if installed {
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            let families = fonts.families.get_mut(&family).unwrap();
            if fonts.font_data.contains_key("cjk_fallback") {
                families.push("cjk_fallback".to_string());
            }
            if fonts.font_data.contains_key("thai_fallback") {
                families.push("thai_fallback".to_string());
            }
        }
        ctx.set_fonts(fonts);
    }
}

#[derive(Serialize, Deserialize, Clone)]
struct Config {
    #[serde(default = "default_font_size")]
    font_size: f32,
    #[serde(default = "default_max_results")]
    max_results: usize,
}

fn default_font_size() -> f32 {
    17.0
}
fn default_max_results() -> usize {
    150
}

impl Default for Config {
    fn default() -> Self {
        Self { font_size: 17.0, max_results: 150 }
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
    dirs::config_dir().map(|dir| dir.join("SilverDict").join("settings.json"))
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
    dict: Box<dyn Dictionary>,
    enabled: bool,
    source: PathBuf,
}

#[derive(PartialEq)]
enum LeftTab {
    Dictionaries,
    History,
    Favorites,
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
    left_tab: LeftTab,
    show_settings: bool,
    show_about: bool,
    show_find: bool,
    article_find: String,
    status: String,
    search_id: egui::Id,
    find_id: egui::Id,
    dict_folders: Vec<PathBuf>,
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
            left_tab: LeftTab::Dictionaries,
            show_settings: false,
            show_about: false,
            show_find: false,
            article_find: String::new(),
            status: "Add a folder with StarDict (.ifo) dictionaries to begin".to_string(),
            search_id: egui::Id::new("query"),
            find_id: egui::Id::new("article_find"),
            dict_folders: persisted.dict_folders.iter().map(PathBuf::from).collect(),
        };
        // Re-scan persisted folders and load all .ifo files found
        let folders = app.dict_folders.clone();
        let mut total = 0usize;
        for folder in &folders {
            for ifo in scan_ifos(folder) {
                if app.add_dictionary_from_path(&ifo) {
                    total += 1;
                }
            }
        }
        app.status = if total == 0 {
            if app.dict_folders.is_empty() {
                "Add a folder with StarDict (.ifo) dictionaries to begin".to_string()
            } else {
                "No dictionaries found in the remembered folders".to_string()
            }
        } else {
            format!("Restored {total} dictionaries from folders")
        };
        app
    }

    fn persist(&self) {
        save_persisted(&Persisted {
            config: self.config.clone(),
            history: self.history.clone(),
            favorites: self.favorites.iter().cloned().collect(),
            disabled_dicts: self.dictionaries.iter()
                .filter(|d| !d.enabled)
                .map(|d| d.dict.name().to_string())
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
        match load_dictionary(path) {
            Ok(dict) => {
                let name = dict.name().to_string();
                let count = dict.word_count();
                let disabled: HashSet<String> = persist_path()
                    .and_then(|p| std::fs::read_to_string(p).ok())
                    .and_then(|text| serde_json::from_str::<Persisted>(&text).ok())
                    .map(|p| p.disabled_dicts.into_iter().collect())
                    .unwrap_or_default();
                let enabled = !disabled.contains(&name);
                self.status = format!("Loaded '{name}' ({count} headwords)");
                self.dictionaries.push(LoadedDict { dict, enabled, source: path.to_path_buf() });
                self.refresh_results();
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
        self.status = format!("Loaded {loaded} .ifo files from {}", folder.display());
        self.persist();
    }

    fn unload_folder(&mut self, index: usize) {
        if index >= self.dict_folders.len() {
            return;
        }
        let folder = self.dict_folders.remove(index);
        self.dictionaries.retain(|loaded| !loaded.source.starts_with(&folder));
        self.refresh_results();
        self.persist();
        self.status = format!("Unloaded folder: {}", folder.display());
    }

    fn refresh_results(&mut self) {
        self.results.clear();
        let folded = silverdict_core::folding::apply(&self.query, false);
        if folded.is_empty() {
            self.selected = None;
            self.article.clear();
            return;
        }
        for (dict_idx, loaded) in self.dictionaries.iter().enumerate() {
            if !loaded.enabled || self.results.len() >= self.config.max_results {
                continue;
            }
            for headword in loaded.dict.search_prefix(&folded, self.config.max_results - self.results.len()) {
                self.results.push((dict_idx, headword));
            }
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
        for idx in loaded.dict.lookup_exact(&headword) {
            html.push_str(&loaded.dict.article(idx));
            html.push_str("\n");
        }
        if html.trim().is_empty() {
            html = "<div>(no article found)</div>".to_string();
        }
        self.article = parse_article(&html);
        self.record_history(&headword);
    }

    fn lookup_word(&mut self, word: &str) {
        self.query = word.to_string();
        self.refresh_results();
        if !self.results.is_empty() {
            self.lookup_and_show(0);
        }
    }

    fn render_article(&mut self, ui: &mut egui::Ui) -> Option<String> {
        let mut open_link: Option<String> = None;
        let mut line: Vec<Seg> = Vec::new();

        let find_query = self.article_find.clone();
        let flush = |ui: &mut egui::Ui, line: &mut Vec<Seg>, font_size: f32, open: &mut Option<String>, find_query: &str| {
            if line.is_empty() {
                return;
            }
            ui.horizontal_wrapped(|ui| {
                for seg in line.drain(..) {
                    let Seg::Text(text) = seg else { continue };
                    for piece in expand_find_match(text, &find_query) {
                        let mut rich = egui::RichText::new(&piece.seg.text).size(font_size);
                        if piece.seg.bold {
                            rich = rich.strong();
                        }
                        if piece.seg.italic {
                            rich = rich.italics();
                        }
                        if let Some(color) = piece.seg.color {
                            rich = rich.color(color);
                        } else if piece.seg.link.is_some() {
                            rich = rich.color(ui.visuals().hyperlink_color);
                        }
                        if piece.highlight {
                            rich = rich.background_color(egui::Color32::from_rgb(255, 227, 86));
                        }
                        if let Some(href) = &piece.seg.link {
                            rich = rich.underline();
                            let response = ui.add(egui::Label::new(rich).sense(egui::Sense::click()));
                            if response.clicked() {
                                *open = Some(href.clone());
                            }
                        } else {
                            ui.label(rich);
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
                    self.render_image(ui, src);
                    ui.add_space(4.0);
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
                .or_else(|| name.rsplit('/').next().and_then(|base| loaded.dict.resource(base)))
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
        let scale = (420.0 / size.x).min(300.0 / size.y).min(1.0);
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
                            .or_else(|| name.rsplit('/').next().and_then(|base| loaded.dict.resource(base)))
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
        let scale = (420.0 / size.x).min(300.0 / size.y).min(1.0);
        ui.image((texture.id(), size * scale));
    }
}

impl eframe::App for SilverDictApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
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
        if ui_wants_escape_clear(ctx, self.show_find) {
            self.show_find = false;
            self.article_find.clear();
        }

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Add folder…").clicked() {
                    if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                        self.add_folder(folder);
                    }
                }
                if ui.button("⚙").on_hover_text("Settings").clicked() {
                    self.show_settings = !self.show_settings;
                }
                if ui.button("?").on_hover_text("About SilverDict").clicked() {
                    self.show_about = !self.show_about;
                }
                ui.separator();
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .id(self.search_id)
                        .desired_width(420.0)
                        .hint_text("Type to search… (Ctrl+L)"),
                );
                if response.changed() {
                    self.refresh_results();
                }
                if response.lost_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                    && !self.results.is_empty()
                {
                    self.lookup_and_show(0);
                }
                if ui.button("🔍").on_hover_text("Find in article (Ctrl+F)").clicked() {
                    self.show_find = !self.show_find;
                    if self.show_find {
                        ctx.memory_mut(|m| m.request_focus(self.find_id));
                    }
                }
                if self.show_find {
                    ui.separator();
                    let matches = count_article_matches(&self.article, &self.article_find);
                    let find_response = ui.add(
                        egui::TextEdit::singleline(&mut self.article_find)
                            .id(self.find_id)
                            .desired_width(140.0)
                            .hint_text("Find…"),
                    );
                    if !self.article_find.is_empty() {
                        ui.label(if matches == 0 {
                            "no matches".to_string()
                        } else {
                            format!("{matches} matches")
                        });
                    }
                    if ui.button("✕").on_hover_text("Close find (Esc)").clicked() {
                        self.show_find = false;
                        self.article_find.clear();
                    }
                    let _ = find_response;
                }
            });
        });

        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            let enabled = self.dictionaries.iter().filter(|d| d.enabled).count();
            let total_words: usize = self.dictionaries.iter().map(|d| d.dict.word_count()).sum();
            ui.horizontal(|ui| {
                ui.label(&self.status);
                ui.separator();
                ui.label(format!("{}/{} dictionaries, {} headwords", enabled, self.dictionaries.len(), total_words));
            });
        });

        egui::SidePanel::left("left_panel")
            .resizable(true)
            .default_width(260.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.left_tab, LeftTab::Dictionaries, "Dictionaries");
                    ui.selectable_value(&mut self.left_tab, LeftTab::History, "History");
                    ui.selectable_value(&mut self.left_tab, LeftTab::Favorites, "★");
                });
                ui.separator();
                match self.left_tab {
                    LeftTab::Dictionaries => {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            let mut toggle: Option<usize> = None;
                            let mut remove: Option<usize> = None;
                            let mut remove_folder: Option<usize> = None;
                            if !self.dict_folders.is_empty() {
                                ui.label(egui::RichText::new("Remembered folders").small().weak());
                                for (idx, folder) in self.dict_folders.iter().enumerate() {
                                    ui.horizontal(|ui| {
                                        let label = folder
                                            .file_name()
                                            .map(|n| n.to_string_lossy().into_owned())
                                            .unwrap_or_else(|| folder.display().to_string());
                                        ui.label(label).on_hover_text(folder.display().to_string());
                                        if ui.button("✕").on_hover_text("Unload this folder").clicked() {
                                            remove_folder = Some(idx);
                                        }
                                    });
                                }
                                ui.separator();
                            }
                            for (idx, loaded) in self.dictionaries.iter_mut().enumerate() {
                                ui.horizontal(|ui| {
                                    if ui.checkbox(&mut loaded.enabled, "").changed() {
                                        toggle = Some(idx);
                                    }
                                    ui.vertical(|ui| {
                                        ui.label(egui::RichText::new(loaded.dict.name()).strong());
                                        ui.label(
                                            egui::RichText::new(format!("{} headwords", loaded.dict.word_count()))
                                                .small()
                                                .weak(),
                                        );
                                    });
                                    if ui.button("✕").clicked() {
                                        remove = Some(idx);
                                    }
                                });
                            }
                            if toggle.is_some() {
                                self.refresh_results();
                                self.persist();
                            }
                            if let Some(idx) = remove {
                                self.dictionaries.remove(idx);
                                self.refresh_results();
                            }
                            if let Some(idx) = remove_folder {
                                self.unload_folder(idx);
                            }
                        });
                    }
                    LeftTab::History => {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            let entries: Vec<String> = self.history.clone();
                            for entry in entries {
                                if ui.selectable_label(false, entry.as_str()).clicked() {
                                    self.lookup_word(&entry);
                                }
                            }
                        });
                    }
                    LeftTab::Favorites => {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            let entries: Vec<String> = self.favorites.iter().cloned().collect();
                            let mut sorted = entries;
                            sorted.sort();
                            for entry in sorted {
                                if ui.selectable_label(false, entry.as_str()).clicked() {
                                    self.lookup_word(&entry);
                                }
                            }
                        });
                    }
                }
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::SidePanel::left("results_column")
                .resizable(true)
                .default_width(280.0)
                .min_width(200.0)
                .max_width(480.0)
                .show_inside(ui, |ui| {
                    ui.heading("Results");
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for i in 0..self.results.len() {
                            let (dict_idx, headword) = self.results[i].clone();
                            let label = format!(
                                "{}: {}",
                                self.dictionaries[dict_idx].dict.name(),
                                headword
                            );
                            let selected = self.selected == Some(i);
                            if ui.selectable_label(selected, label).clicked() {
                                self.lookup_and_show(i);
                            }
                        }
                    });
                });

            ui.horizontal(|ui| {
                ui.heading("Article");
                if let Some(&(_, ref headword)) = self.selected.and_then(|i| self.results.get(i)) {
                    let is_fav = self.favorites.contains(headword);
                    if ui.button(if is_fav { "★" } else { "☆" }).clicked() {
                        let key = headword.clone();
                        if is_fav {
                            self.favorites.remove(&key);
                        } else {
                            self.favorites.insert(key);
                        }
                        self.persist();
                    }
                }
            });
            let article_id = self.selected.map(|i| i.to_string()).unwrap_or_default();
            egui::ScrollArea::vertical().id_salt(format!("article_{article_id}")).show(ui, |ui| {
                    if self.article.is_empty() {
                        ui.add_space(40.0);
                        ui.vertical_centered(|ui| {
                            ui.heading("SilverDict");
                            ui.label("Add a StarDict (.ifo), Dictd (.index) or Aard2 (.aar) dictionary,");
                            ui.label("then type in the search box.");
                            ui.add_space(8.0);
                            ui.label(egui::RichText::new("Ctrl+L: search  ·  Ctrl+F: find in article").weak());
                        });
                    }
                    if let Some(link) = self.render_article(ui) {
                        if link.starts_with("gdau://") {
                            self.play_audio(&link["gdau://".len()..]);
                        } else if link.starts_with("bword:")
                            || link.starts_with("gdlookup://localhost/")
                        {
                            // Internal word references; strip optional anchor/query
                            let target = link
                                .strip_prefix("bword:")
                                .or_else(|| link.strip_prefix("gdlookup://localhost/"))
                                .unwrap_or("");
                            let word = target.split(['#', '?']).next().unwrap_or("");
                            let decoded = url_decode(word);
                            if !decoded.is_empty() {
                                self.lookup_word(&decoded);
                            }
                        } else if link.starts_with("http://") || link.starts_with("https://") {
                            let _ = webbrowser::open(&link);
                        }
                    }
            });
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
                    ui.label("Dictionary formats: StarDict, Dictd, Aard2");
                    ui.label("Source: github.com/goldendict/goldendict");
                    if ui.button("Close").clicked() {
                        self.show_about = false;
                    }
                });
        }

        if self.show_settings {
            egui::Window::new("Settings")
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.add(egui::Slider::new(&mut self.config.font_size, 10.0..=32.0).text("Article font size"));
                    ui.add(egui::Slider::new(&mut self.config.max_results, 20..=1000).text("Max results"));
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

/// Recursively finds all *.ifo files under `dir`. Unreadable directories
/// and non-dictionary files are silently skipped.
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
                let is_ifo = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("ifo"))
                    .unwrap_or(false);
                if is_ifo {
                    out.push(path);
                }
            }
            _ => {} // symlinks, fifos, unreadable entries: skip
        }
    }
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
