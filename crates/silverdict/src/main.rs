//! SilverDict — Rust port of GoldenDict.
//!
//! Early milestone: load StarDict dictionaries, search headwords with
//! full GoldenDict Unicode folding, display articles as plain text.

use eframe::egui;
use silverdict_core::folding;
use silverdict_core::htmlescape;
use silverdict_core::{load_dictionary, Dictionary, DICTIONARY_FILTERS};
use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1100.0, 720.0]),
        ..Default::default()
    };
    eframe::run_native(
        "SilverDict",
        options,
        Box::new(|_cc| Ok(Box::new(SilverDictApp::default()))),
    )
}

struct SilverDictApp {
    dictionaries: Vec<Box<dyn Dictionary>>,
    query: String,
    /// (dictionary index, headword)
    results: Vec<(usize, String)>,
    selected: Option<usize>,
    article_text: String,
    status: String,
}

impl Default for SilverDictApp {
    fn default() -> Self {
        Self {
            dictionaries: Vec::new(),
            query: String::new(),
            results: Vec::new(),
            selected: None,
            article_text: String::new(),
            status: "Add a StarDict (.ifo) dictionary to begin".to_string(),
        }
    }
}

impl SilverDictApp {
    fn add_dictionary(&mut self, path: PathBuf) {
        match load_dictionary(&path) {
            Ok(dict) => {
                self.status = format!(
                    "Loaded '{}' ({} headwords)",
                    dict.name(),
                    dict.word_count()
                );
                self.dictionaries.push(dict);
                self.refresh_results();
            }
            Err(err) => {
                self.status = format!("Failed to load {}: {err}", path.display());
            }
        }
    }

    fn refresh_results(&mut self) {
        const MAX_RESULTS: usize = 300;
        self.results.clear();
        let folded = folding::apply(&self.query, false);
        if folded.is_empty() {
            self.selected = None;
            return;
        }
        for (dict_idx, dict) in self.dictionaries.iter().enumerate() {
            if self.results.len() >= MAX_RESULTS {
                break;
            }
            for headword in dict.search_prefix(&folded, MAX_RESULTS - self.results.len()) {
                self.results.push((dict_idx, headword));
            }
        }
    }

    fn show_article(&mut self, result_index: usize) {
        self.selected = Some(result_index);
        let Some(&(dict_idx, _)) = self.results.get(result_index) else {
            return;
        };
        let query_headword = self.results[result_index].1.clone();
        let Some(dict) = self.dictionaries.get(dict_idx) else {
            return;
        };
        let indices = dict.lookup_exact(&query_headword);
        let mut text = String::new();
        for idx in indices {
            let html = dict.article(idx);
            text.push_str(&htmlescape::unescape(&html));
            text.push_str("\n\n");
        }
        self.article_text = text;
    }
}

impl eframe::App for SilverDictApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Add dictionary…").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter(DICTIONARY_FILTERS[0].0, DICTIONARY_FILTERS[0].1)
                        .pick_file()
                    {
                        self.add_dictionary(path);
                    }
                }
                ui.separator();
                let response = ui.text_edit_singleline(&mut self.query);
                if response.changed() {
                    self.refresh_results();
                }
                if response.lost_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                    && !self.results.is_empty()
                {
                    self.show_article(0);
                }
            });
        });

        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.label(&self.status);
        });

        egui::SidePanel::left("dicts_panel")
            .resizable(true)
            .default_width(180.0)
            .show(ctx, |ui| {
                ui.heading("Dictionaries");
                for dict in &self.dictionaries {
                    ui.label(format!("{} ({})", dict.name(), dict.word_count()));
                }
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.columns(2, |columns| {
                columns[0].heading("Results");
                egui::ScrollArea::vertical().show(&mut columns[0], |ui| {
                    for i in 0..self.results.len() {
                        let (dict_idx, headword) = self.results[i].clone();
                        let label = format!("{}: {}", self.dictionaries[dict_idx].name(), headword);
                        let selected = self.selected == Some(i);
                        if ui.selectable_label(selected, label).clicked() {
                            self.show_article(i);
                        }
                    }
                });

                columns[1].heading("Article");
                egui::ScrollArea::vertical().show(&mut columns[1], |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.article_text.as_str())
                            .desired_width(f32::INFINITY)
                            .desired_rows(30),
                    );
                });
            });
        });
    }
}
