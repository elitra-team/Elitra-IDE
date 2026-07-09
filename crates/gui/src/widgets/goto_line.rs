use egui::{Key, Ui};

use crate::theme::Theme;

#[derive(Default)]
pub struct GoToLine {
    pub open: bool,
    pub input: String,
}

impl GoToLine {
    pub fn show(&mut self, ui: &mut Ui, line_count: usize, theme: &Theme) -> Option<usize> {
        if !self.open {
            return None;
        }

        let mut goto_line = None;

        let _resp = egui::Window::new("Go to Line")
            .resizable(false)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label("Line:");
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut self.input)
                            .desired_width(120.0)
                            .hint_text(format!("1-{}", line_count)),
                    );

                    if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        if let Ok(num) = self.input.parse::<usize>() {
                            if num >= 1 && num <= line_count {
                                goto_line = Some(num - 1);
                            }
                        }
                        self.open = false;
                    }

                    if ui.input(|i| i.key_pressed(Key::Escape)) {
                        self.open = false;
                    }
                });

                if line_count > 0 {
                    ui.label(
                        egui::RichText::new(format!("{} lines", line_count))
                            .color(theme.text_dim)
                            .small(),
                    );
                }
            });

        goto_line
    }

    pub fn toggle(&mut self) {
        self.open = !self.open;
        if self.open {
            self.input.clear();
        }
    }
}
