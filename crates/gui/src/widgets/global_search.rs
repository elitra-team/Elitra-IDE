use std::path::{Path, PathBuf};

use egui::{Key, Ui};

use crate::theme::Theme;

#[derive(Clone)]
pub struct SearchHit {
    pub path: PathBuf,
    pub line: usize,
    pub text: String,
}

#[derive(Default)]
pub struct GlobalSearch {
    pub open: bool,
    pub query: String,
    pub hits: Vec<SearchHit>,
    pub searching: bool,
}

impl GlobalSearch {
    pub fn show(&mut self, ui: &mut Ui, workspace: &Option<PathBuf>, theme: &Theme) -> Option<PathBuf> {
        if !self.open {
            return None;
        }

        let mut open_file: Option<PathBuf> = None;

        egui::Window::new("Global Search")
            .resizable(true)
            .collapsible(false)
            .default_width(600.0)
            .default_height(400.0)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label("Find:");
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut self.query)
                            .desired_width(400.0)
                            .hint_text("Search pattern..."),
                    );

                    if resp.changed() && self.query.len() >= 2 {
                        if let Some(root) = workspace {
                            self.hits = Self::search(&self.query, root);
                        }
                    }

                    if ui.input(|i| i.key_pressed(Key::Escape)) {
                        self.open = false;
                    }
                });

                ui.separator();

                egui::ScrollArea::vertical()
                    .show(ui, |ui| {
                        if self.hits.is_empty() && !self.query.is_empty() {
                            ui.label(
                                egui::RichText::new("No results")
                                    .color(theme.text_dim),
                            );
                        }

                        for hit in &self.hits {
                            let relative = hit
                                .path
                                .strip_prefix(workspace.as_ref().unwrap_or(&PathBuf::new()))
                                .unwrap_or(&hit.path)
                                .to_string_lossy();

                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!("{}:{}", relative, hit.line))
                                        .color(theme.accent)
                                        .monospace()
                                        .small(),
                                );
                            });

                            let resp = ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&hit.text)
                                        .color(theme.text)
                                        .monospace()
                                        .small(),
                                )
                                .sense(egui::Sense::click()),
                            );

                            if resp.clicked() {
                                open_file = Some(hit.path.clone());
                                self.open = false;
                            }
                        }
                    });
            });

        open_file
    }

    pub fn toggle(&mut self) {
        self.open = !self.open;
        if self.open {
            self.query.clear();
            self.hits.clear();
        }
    }

    fn search(pattern: &str, root: &Path) -> Vec<SearchHit> {
        let mut hits = Vec::new();
        let lower = pattern.to_lowercase();

        if let Ok(walk) = walkdir::WalkDir::new(root)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
            .filter(|e| {
                !e.path().to_string_lossy().contains("/.git/")
                    && !e.path().to_string_lossy().contains("/target/")
                    && !e.path().to_string_lossy().contains("/node_modules/")
            })
            .collect::<Vec<_>>()
            .into_iter()
            .try_fold(Vec::new(), |mut acc, entry| {
                acc.push(entry.path().to_path_buf());
                Ok::<_, std::io::Error>(acc)
            })
        {
            for path in walk {
                if let Ok(content) = std::fs::read_to_string(&path) {
                    for (idx, line) in content.lines().enumerate() {
                        if line.to_lowercase().contains(&lower) {
                            hits.push(SearchHit {
                                path: path.clone(),
                                line: idx + 1,
                                text: line.to_string(),
                            });
                        }
                    }
                }
                if hits.len() > 200 {
                    break;
                }
            }
        }
        hits
    }
}
