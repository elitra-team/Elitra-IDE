use egui::{Color32, Rect, Ui, Vec2};

use elitra_core::Buffer;

use crate::theme::Theme;

pub struct TabBar;

impl TabBar {
    pub fn show(ui: &mut Ui, buffers: &mut Vec<Buffer>, active_buffer: &mut usize, theme: &Theme) {
        let tab_height = 36.0;
        let close_size = 14.0;

        ui.horizontal(|ui| {
            ui.style_mut().spacing.item_spacing.x = 0.0;

            let mut close_index = None;
            let mut new_buffer = false;

            for i in 0..buffers.len() {
                let buffer = &buffers[i];
                let name = buffer
                    .path
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "untitled".into());

                let modified = buffer.is_modified;
                let selected = i == *active_buffer;

                let icon = file_icon_from_path(&buffer.path);
                let text_color = if selected { theme.text } else { theme.text_dim };

                let tab_text = if modified {
                    format!("{} {}", icon, name)
                } else {
                    format!("{} {}", icon, name)
                };

                let galley = ui.painter().layout_no_wrap(
                    tab_text.clone(),
                    egui::FontId::proportional(12.0),
                    text_color,
                );

                let tab_width = galley.size().x + 32.0;
                let desired_size = Vec2::new(tab_width, tab_height);

                let (rect, response) = ui.allocate_at_least(desired_size, egui::Sense::click());

                if selected {
                    ui.painter().rect_filled(rect, 0.0, theme.tab_active_bg);
                } else if response.hovered() {
                    ui.painter().rect_filled(rect, 0.0, theme.tab_hover_bg);
                } else {
                    ui.painter().rect_filled(rect, 0.0, theme.tab_bar_bg);
                }

                if selected {
                    let accent_rect = Rect::from_min_size(
                        egui::pos2(rect.left(), rect.bottom() - 3.0),
                        Vec2::new(rect.width(), 3.0),
                    );
                    ui.painter().rect_filled(accent_rect, 2.0, theme.accent);
                }

                let text_y = if modified {
                    format!("{} \u{25cf}", tab_text)
                } else {
                    tab_text
                };

                ui.painter().text(
                    egui::pos2(rect.left() + 12.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    &text_y,
                    egui::FontId::proportional(12.0),
                    if modified && !selected { theme.warning } else { text_color },
                );

                if response.hovered() {
                    let close_resp = ui.allocate_response(
                        Vec2::splat(close_size),
                        egui::Sense::click(),
                    );

                    let close_center = close_resp.rect.center();
                    let half = 3.0;

                    let close_color = if close_resp.hovered() {
                        theme.text
                    } else {
                        theme.text_muted
                    };

                    ui.painter().line_segment(
                        [
                            egui::pos2(close_center.x - half, close_center.y - half),
                            egui::pos2(close_center.x + half, close_center.y + half),
                        ],
                        egui::Stroke::new(1.5_f32, close_color),
                    );
                    ui.painter().line_segment(
                        [
                            egui::pos2(close_center.x + half, close_center.y - half),
                            egui::pos2(close_center.x - half, close_center.y + half),
                        ],
                        egui::Stroke::new(1.5_f32, close_color),
                    );

                    if close_resp.clicked() {
                        close_index = Some(i);
                    }
                }

                if response.clicked() {
                    *active_buffer = i;
                }
            }

            let add_resp = ui.add(
                egui::Button::new(
                    egui::RichText::new("\u{2795}").color(theme.text_dim).size(12.0),
                )
                .fill(Color32::TRANSPARENT)
                .corner_radius(egui::CornerRadius::same(6)),
            );

            if add_resp.hovered() {
                ui.painter().rect_filled(add_resp.rect, 6.0, theme.hover_bg);
            }

            if add_resp.clicked() {
                new_buffer = true;
            }

            ui.add_space(4.0);

            if let Some(idx) = close_index {
                buffers.remove(idx);
                if *active_buffer >= buffers.len() && *active_buffer > 0 {
                    *active_buffer -= 1;
                }
                if buffers.is_empty() {
                    buffers.push(Buffer::new());
                    *active_buffer = 0;
                }
            }

            if new_buffer {
                buffers.push(Buffer::new());
                *active_buffer = buffers.len() - 1;
            }
        });
    }
}

fn file_icon_from_path(path: &Option<std::path::PathBuf>) -> &'static str {
    path.as_ref()
        .and_then(|p| p.extension())
        .and_then(|e| e.to_str())
        .map(file_icon)
        .unwrap_or("\u{1f4c4}")
}

fn file_icon(ext: &str) -> &'static str {
    match ext {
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
