use egui::Ui;

use crate::app::ElitraApp;

pub struct StatusBar;

impl StatusBar {
    pub fn show(ui: &mut Ui, app: &mut ElitraApp) {
        ui.spacing_mut().item_spacing.x = 6.0;

        if let Some(buffer) = app.buffers.get(app.active_buffer) {
            let path = buffer
                .path
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "untitled".into());

            let _full_path = buffer
                .path
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "No file".into());

            let lang = buffer
                .path
                .as_ref()
                .and_then(|p| p.extension())
                .and_then(|e| e.to_str())
                .unwrap_or("text");

            let line = buffer.cursor.line + 1;
            let col = buffer.cursor.column + 1;
            let line_count = buffer.document.line_count();
            let modified = buffer.is_modified;

            let status_dot = if modified { "\u{25cf}" } else { "\u{25cb}" };
            let dot_color = if modified { app.theme.warning } else { app.theme.text_dim };

            ui.add(egui::Label::new(
                egui::RichText::new(status_dot)
                    .color(dot_color)
                    .size(9.0),
            ));

            ui.add(egui::Label::new(
                egui::RichText::new(&path)
                    .color(app.theme.text)
                    .size(11.5)
                    .strong(),
            ));

            ui.add(egui::Label::new(
                egui::RichText::new("\u{2502}")
                    .color(app.theme.text_muted)
                    .size(11.0),
            ));

            let lang_label = lang.to_uppercase();
            let lang_color = match lang {
                "rs" => app.theme.error,
                "lua" => app.theme.accent,
                "py" => app.theme.success,
                "js" | "ts" => app.theme.warning,
                _ => app.theme.text_dim,
            };

            ui.add(egui::Label::new(
                egui::RichText::new(&lang_label)
                    .color(lang_color)
                    .size(10.0)
                    .strong(),
            ));

            ui.add(egui::Label::new(
                egui::RichText::new("UTF-8")
                    .color(app.theme.text_muted)
                    .size(10.0),
            ));

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(egui::Label::new(
                    egui::RichText::new(format!("Ln {}, Col {}", line, col))
                        .color(app.theme.text)
                        .size(10.5)
                        .monospace(),
                ));

                ui.add(egui::Label::new(
                    egui::RichText::new("\u{2502}")
                        .color(app.theme.text_muted)
                        .size(11.0),
                ));

                ui.add(egui::Label::new(
                    egui::RichText::new(format!("{} lines", line_count))
                        .color(app.theme.text_dim)
                        .size(10.5)
                        .monospace(),
                ));

                ui.add(egui::Label::new(
                    egui::RichText::new("\u{2502}")
                        .color(app.theme.text_muted)
                        .size(11.0),
                ));

                let terminal_text = if app.terminal.visible { "\u{25b6} Terminal" } else { "\u{25b7} Terminal" };
                let terminal_color = if app.terminal.visible { app.theme.success } else { app.theme.text_muted };

                ui.add(egui::Label::new(
                    egui::RichText::new(terminal_text)
                        .color(terminal_color)
                        .size(10.5),
                ));

                ui.add(egui::Label::new(
                    egui::RichText::new("\u{2502}")
                        .color(app.theme.text_muted)
                        .size(11.0),
                ));

                let explorer_text = if app.show_explorer { "\u{25b6} Explorer" } else { "\u{25b7} Explorer" };
                let explorer_color = if app.show_explorer { app.theme.accent } else { app.theme.text_muted };

                ui.add(egui::Label::new(
                    egui::RichText::new(explorer_text)
                        .color(explorer_color)
                        .size(10.5),
                ));

                ui.add(egui::Label::new(
                    egui::RichText::new("\u{2502}")
                        .color(app.theme.text_muted)
                        .size(11.0),
                ));

                ui.add(egui::Label::new(
                    egui::RichText::new("\u{25c6} Elitra")
                        .color(app.theme.accent)
                        .size(10.5)
                        .strong(),
                ));
            });
        }
    }
}
