use std::path::{Path, PathBuf};

use egui::{CollapsingHeader, Ui, Vec2};

use elitra_core::Buffer;
use crate::theme::Theme;

#[derive(Debug, Clone)]
pub struct FileTree {
    pub root: Option<PathBuf>,
    pub entries: Vec<FileEntry>,
}

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub expanded: bool,
    pub children: Vec<FileEntry>,
}

impl Default for FileTree {
    fn default() -> Self {
        Self {
            root: None,
            entries: Vec::new(),
        }
    }
}

impl FileTree {
    pub fn set_root(&mut self, root: PathBuf) {
        self.root = Some(root.clone());
        self.entries = Self::read_dir(&root);
    }

    fn read_dir(dir: &Path) -> Vec<FileEntry> {
        let mut entries = Vec::new();

        if let Ok(read_dir) = std::fs::read_dir(dir) {
            let mut items: Vec<_> = read_dir
                .filter_map(|e| e.ok())
                .filter(|e| {
                    !e.file_name()
                        .to_str()
                        .map(|s| s.starts_with('.'))
                        .unwrap_or(false)
                })
                .collect();

            items.sort_by(|a, b| {
                let a_dir = a.path().is_dir();
                let b_dir = b.path().is_dir();
                b_dir.cmp(&a_dir).then_with(|| a.file_name().cmp(&b.file_name()))
            });

            for item in items {
                let path = item.path();
                let name = item.file_name().to_string_lossy().to_string();
                let is_dir = path.is_dir();

                let children = if is_dir {
                    Self::read_dir(&path)
                } else {
                    Vec::new()
                };

                entries.push(FileEntry {
                    path,
                    name,
                    is_dir,
                    expanded: false,
                    children,
                });
            }
        }

        entries
    }

    pub fn show(&mut self, ui: &mut Ui, buffers: &mut Vec<Buffer>, active_buffer: &mut usize, theme: &Theme) {
        ui.vertical(|ui| {
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new("EXPLORER")
                        .color(theme.text_dim)
                        .size(10.0)
                        .strong(),
                );
            });

            ui.add_space(6.0);

            ui.horizontal(|ui| {
                ui.add_space(8.0);
                let btn = egui::Button::new(
                    egui::RichText::new("\u{1f4c2} Open Folder")
                        .color(theme.accent)
                        .size(11.5),
                )
                .fill(theme.button_bg)
                .corner_radius(egui::CornerRadius::same(6));

                let resp = ui.add(btn);
                if resp.hovered() {
                    ui.painter().rect_filled(resp.rect, 6.0, theme.button_hover);
                }
                if resp.clicked() {
                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                        self.set_root(dir);
                    }
                }
            });

            ui.add_space(6.0);

            if self.entries.is_empty() {
                ui.add_space(30.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new("\u{1f4c2}")
                            .color(theme.text_muted)
                            .size(28.0),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new("No folder opened")
                            .color(theme.text_dim)
                            .size(12.0),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("Click 'Open Folder' to start")
                            .color(theme.text_muted)
                            .size(10.5),
                    );
                });
                return;
            }

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let entries = self.entries.clone();
                    self.render_entries(ui, &entries, buffers, active_buffer, theme, 0);
                });
        });
    }

    fn render_entries(
        &mut self,
        ui: &mut Ui,
        entries: &[FileEntry],
        buffers: &mut Vec<Buffer>,
        active_buffer: &mut usize,
        theme: &Theme,
        depth: usize,
    ) {
        for entry in entries {
            let indent = depth as f32 * 14.0 + 10.0;

            if entry.is_dir {
                let icon = if entry.expanded { "\u{1f5c2}" } else { "\u{1f4c1}" };
                let header = CollapsingHeader::new(
                    egui::RichText::new(format!("{} {}", icon, entry.name))
                        .color(theme.text)
                        .size(12.0)
                )
                .default_open(false);

                let resp = header.show(ui, |ui| {
                    self.render_entries(ui, &entry.children, buffers, active_buffer, theme, depth + 1);
                });

                let idx = entries.iter().position(|e| e.path == entry.path);
                if let Some(idx) = idx {
                    self.entries[idx].expanded = resp.body_response.is_some();
                }
            } else {
                let icon = Self::file_icon(&entry.name);
                let label = format!("{}  {}", icon, entry.name);

                let desired_width = ui.available_width();
                let desired_size = Vec2::new(desired_width, 24.0);

                let (rect, response) = ui.allocate_at_least(desired_size, egui::Sense::click());

                if response.hovered() {
                    ui.painter().rect_filled(
                        egui::Rect::from_min_size(
                            egui::pos2(rect.left() - 4.0, rect.top()),
                            Vec2::new(rect.width() + 8.0, rect.height()),
                        ),
                        4.0,
                        theme.hover_bg,
                    );
                }

                ui.painter().text(
                    egui::pos2(rect.left() + indent, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    &label,
                    egui::FontId::proportional(11.5),
                    theme.text,
                );

                if response.double_clicked() {
                    let path = entry.path.clone();
                    if path
                        .extension()
                        .and_then(|e| e.to_str())
                        .map(|e| !Self::is_binary_ext(e))
                        .unwrap_or(true)
                    {
                        match elitra_core::Buffer::from_path(path.clone()) {
                            Ok(buffer) => {
                                let already_open = buffers
                                    .iter()
                                    .position(|b| b.path.as_ref() == Some(&path));

                                if let Some(idx) = already_open {
                                    *active_buffer = idx;
                                } else {
                                    buffers.push(buffer);
                                    *active_buffer = buffers.len() - 1;
                                }
                            }
                            Err(e) => {
                                eprintln!("Failed to open {}: {}", path.display(), e);
                            }
                        }
                    }
                }
            }
        }
    }

    fn file_icon(name: &str) -> &'static str {
        match name.split('.').last().unwrap_or("") {
            "rs" => "\u{1f7e4}",
            "lua" => "\u{1f535}",
            "toml" | "json" | "yaml" | "yml" => "\u{1f4ca}",
            "md" | "txt" => "\u{1f4dd}",
            "py" => "\u{1f40d}",
            "js" | "ts" | "jsx" | "tsx" => "\u{26a1}",
            "html" | "css" | "scss" => "\u{1f3a8}",
            "sh" | "bash" => "\u{1f4bb}",
            "png" | "jpg" | "gif" | "svg" => "\u{1f5bc}",
            "gitignore" | "git" => "\u{1f500}",
            _ => "\u{1f4c4}",
        }
    }

    fn is_binary_ext(ext: &str) -> bool {
        matches!(
            ext,
            "png" | "jpg" | "jpeg" | "gif" | "bmp" | "ico" | "svg" | "pdf" | "zip"
                | "tar" | "gz" | "exe" | "dll" | "so" | "dylib" | "bin"
        )
    }
}
