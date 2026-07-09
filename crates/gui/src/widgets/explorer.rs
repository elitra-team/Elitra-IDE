use egui::Ui;

use crate::app::ElitraApp;

pub struct ExplorerWidget;

impl ExplorerWidget {
    pub fn show(ui: &mut Ui, app: &mut ElitraApp) {
        ui.heading("Explorer");
        ui.separator();

        for (i, buffer) in app.buffers.iter().enumerate() {
            let label = buffer
                .path
                .as_ref()
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                .unwrap_or("[untitled]");

            let selected = i == app.active_buffer;
            let response = ui.selectable_label(selected, label);
            if response.clicked() {
                app.active_buffer = i;
            }
        }
    }
}
