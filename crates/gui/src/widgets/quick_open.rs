use std::path::{Path, PathBuf};

use egui::{Key, Ui};

use crate::theme::Theme;

#[derive(Default)]
pub struct QuickOpen {
    pub open: bool,
    pub query: String,
    pub selected_index: usize,
    pub files: Vec<PathBuf>,
}

impl QuickOpen {
    pub fn show(&mut self, ui: &mut Ui, workspace: &Option<PathBuf>, theme: &Theme) -> Option<PathBuf> {
        if !self.open {
            return None;
        }

        let mut selected_file = None;

        if self.files.is_empty() {
            if let Some(root) = workspace {
                self.files = Self::scan_files(root);
            }
        }

        let filtered: Vec<(usize, &PathBuf)> = self.files
            .iter()
            .enumerate()
            .filter(|(_, path)| {
                if self.query.is_empty() {
                    return true;
                }
                let q = self.query.to_lowercase();
                let name = path.file_name()
                    .map(|n| n.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                let full = path.to_string_lossy().to_lowercase();
                name.contains(&q) || full.contains(&q)
            })
            .collect();

        self.selected_index = self.selected_index.min(filtered.len().saturating_sub(1));

        egui::Window::new("##quick_open")
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, -80.0))
            .show(ui.ctx(), |ui| {
                ui.set_min_width(450.0);

                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .desired_width(430.0)
                        .hint_text("Search files..."),
                );

                if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Escape)) {
                    self.open = false;
                    return;
                }

                let (up, down, enter, escape) = ui.input(|i| {
                    (
                        i.key_pressed(Key::ArrowUp),
                        i.key_pressed(Key::ArrowDown),
                        i.key_pressed(Key::Enter),
                        i.key_pressed(Key::Escape),
                    )
                });

                if escape {
                    self.open = false;
                    return;
                }

                if up && self.selected_index > 0 {
                    self.selected_index -= 1;
                }
                if down && self.selected_index + 1 < filtered.len() {
                    self.selected_index += 1;
                }

                ui.separator();

                egui::ScrollArea::vertical()
                    .max_height(300.0)
                    .show(ui, |ui| {
                        for (idx, (_, path)) in filtered.iter().enumerate() {
                            let selected = idx == self.selected_index;
                            let name = path.file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_default();

                            let relative = path.strip_prefix(workspace.as_ref().unwrap_or(&PathBuf::new()))
                                .unwrap_or(path)
                                .to_string_lossy();

                            let bg = if selected { theme.accent } else { egui::Color32::TRANSPARENT };

                            let frame_resp = egui::Frame::NONE
                                .fill(bg)
                                .inner_margin(egui::Margin::symmetric(8, 3))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            egui::RichText::new(&name)
                                                .color(theme.text)
                                                .monospace()
                                                .strong(),
                                        );
                                    });
                                    ui.label(
                                        egui::RichText::new(relative.as_ref())
                                            .color(theme.text_dim)
                                            .small()
                                            .monospace(),
                                    );
                                });

                            if frame_resp.response.interact(egui::Sense::click()).clicked()
                                || (selected && enter)
                            {
                                selected_file = Some((*path).clone());
                                self.open = false;
                            }
                        }

                        if filtered.is_empty() && !self.query.is_empty() {
                            ui.label(
                                egui::RichText::new("No files found")
                                    .color(theme.text_dim),
                            );
                        }
                    });
            });

        selected_file
    }

    pub fn toggle(&mut self) {
        self.open = !self.open;
        if self.open {
            self.query.clear();
            self.selected_index = 0;
        }
    }

    fn scan_files(root: &Path) -> Vec<PathBuf> {
        let mut files = Vec::new();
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
            .collect::<Vec<_>>()
            .into_iter()
            .try_fold(Vec::new(), |mut acc, entry| {
                acc.push(entry.path().to_path_buf());
                Ok::<_, std::io::Error>(acc)
            })
        {
            files = walk;
        }
        files.sort();
        files
    }
}
