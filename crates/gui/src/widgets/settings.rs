use egui::Ui;

use crate::theme::Theme;

pub struct SettingsPanel;

impl SettingsPanel {
    pub fn show(ui: &mut Ui, font_size: &mut f32, tab_size: &mut usize, show_line_numbers: &mut bool, theme: &mut Theme) {
        egui::Window::new("Settings")
            .resizable(false)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ui.ctx(), |ui| {
                ui.heading("Editor Settings");
                ui.separator();

                ui.horizontal(|ui| {
                    ui.label("Font size:");
                    ui.add(egui::Slider::new(font_size, 8.0..=32.0).step_by(1.0));
                });

                ui.horizontal(|ui| {
                    ui.label("Tab size:");
                    let mut tab_f = *tab_size as f32;
                    if ui.add(egui::Slider::new(&mut tab_f, 2.0..=8.0).step_by(1.0)).changed() {
                        *tab_size = tab_f as usize;
                    }
                });

                ui.checkbox(show_line_numbers, "Show line numbers");

                ui.separator();
                ui.heading("Theme");
                ui.horizontal(|ui| {
                    let is_dark = theme.name == "Dark";
                    if ui.selectable_label(is_dark, "Dark").clicked() {
                        *theme = Theme::dark();
                    }
                    if ui.selectable_label(!is_dark, "Light").clicked() {
                        *theme = Theme::light();
                    }
                });
            });
    }
}
