use egui::{Key, Ui};

use crate::theme::Theme;

#[derive(Debug, Clone)]
pub struct Command {
    pub name: String,
    pub description: String,
    pub shortcut: Option<String>,
    pub category: String,
}

impl Command {
    pub fn new(name: &str, description: &str, shortcut: Option<&str>, category: &str) -> Self {
        Self {
            name: name.to_string(),
            description: description.to_string(),
            shortcut: shortcut.map(String::from),
            category: category.to_string(),
        }
    }
}

pub struct CommandPalette {
    pub open: bool,
    pub query: String,
    pub selected_index: usize,
    pub commands: Vec<Command>,
}

impl Default for CommandPalette {
    fn default() -> Self {
        let commands = vec![
            Command::new("New File", "Create a new empty file", Some("Ctrl+N"), "File"),
            Command::new("Open File", "Open a file from disk", Some("Ctrl+O"), "File"),
            Command::new("Save", "Save the current file", Some("Ctrl+S"), "File"),
            Command::new("Save As", "Save file with a new name", Some("Ctrl+Shift+S"), "File"),
            Command::new("Close Tab", "Close the current tab", Some("Ctrl+W"), "File"),
            Command::new("Toggle Explorer", "Show/hide file explorer", Some("Ctrl+B"), "View"),
            Command::new("Find & Replace", "Search and replace text", Some("Ctrl+H"), "Edit"),
            Command::new("Toggle Theme", "Switch between dark/light theme", None, "View"),
            Command::new("Undo", "Undo last action", Some("Ctrl+Z"), "Edit"),
            Command::new("Redo", "Redo last action", Some("Ctrl+Shift+Z"), "Edit"),
            Command::new("Select All", "Select all text", Some("Ctrl+A"), "Edit"),
            Command::new("About", "About Elitra IDE", None, "Help"),
        ];

        Self {
            open: false,
            query: String::new(),
            selected_index: 0,
            commands,
        }
    }
}

impl CommandPalette {
    pub fn show(&mut self, ui: &mut Ui, theme: &Theme) -> Option<String> {
        if !self.open {
            return None;
        }

        let mut selected_command = None;

        let _resp = egui::Window::new("##command_palette")
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, -100.0))
            .show(ui.ctx(), |ui| {
                ui.set_min_width(400.0);

                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .desired_width(380.0)
                        .hint_text("Type a command..."),
                );

                if response.lost_focus()
                    && ui.input(|i| i.key_pressed(Key::Escape))
                {
                    self.open = false;
                    return;
                }

                ui.separator();

                let filtered: Vec<(usize, &Command)> = self
                    .commands
                    .iter()
                    .enumerate()
                    .filter(|(_, cmd)| {
                        if self.query.is_empty() {
                            return true;
                        }
                        let q = self.query.to_lowercase();
                        cmd.name.to_lowercase().contains(&q)
                            || cmd.description.to_lowercase().contains(&q)
                            || cmd.category.to_lowercase().contains(&q)
                    })
                    .collect();

                self.selected_index = self.selected_index.min(filtered.len().saturating_sub(1));

                let (up, down, enter, escape) = ui.input(|i| {
                    let up = i.key_pressed(Key::ArrowUp);
                    let down = i.key_pressed(Key::ArrowDown);
                    let enter = i.key_pressed(Key::Enter);
                    let escape = i.key_pressed(Key::Escape);
                    (up, down, enter, escape)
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

                egui::ScrollArea::vertical()
                    .max_height(300.0)
                    .show(ui, |ui| {
                        for (idx, (_, cmd)) in filtered.iter().enumerate() {
                            let selected = idx == self.selected_index;

                            let bg = if selected {
                                theme.accent
                            } else {
                                egui::Color32::TRANSPARENT
                            };

                            let frame_response = egui::Frame::NONE
                                .fill(bg)
                                .inner_margin(egui::Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            egui::RichText::new(&cmd.name)
                                                .color(theme.text)
                                                .strong()
                                                .monospace(),
                                        );
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if let Some(ref shortcut) = cmd.shortcut {
                                                    ui.label(
                                                        egui::RichText::new(shortcut)
                                                            .color(theme.text_dim)
                                                            .small()
                                                            .monospace(),
                                                    );
                                                }
                                            },
                                        );
                                    });
                                    ui.label(
                                        egui::RichText::new(&cmd.description)
                                            .color(theme.text_dim)
                                            .small(),
                                    );
                                });

                            let resp = frame_response.response;

                            if resp.interact(egui::Sense::click()).clicked() || (selected && enter) {
                                selected_command = Some(cmd.name.clone());
                                self.open = false;
                            }
                        }
                    });
            });

        selected_command
    }

    pub fn toggle(&mut self) {
        self.open = !self.open;
        if self.open {
            self.query.clear();
            self.selected_index = 0;
        }
    }

    pub fn execute(&self, command_name: &str) -> Option<CommandAction> {
        match command_name {
            "New File" => Some(CommandAction::NewFile),
            "Open File" => Some(CommandAction::OpenFile),
            "Save" => Some(CommandAction::SaveFile),
            "Save As" => Some(CommandAction::SaveAs),
            "Close Tab" => Some(CommandAction::CloseTab),
            "Toggle Explorer" => Some(CommandAction::ToggleExplorer),
            "Find & Replace" => Some(CommandAction::ToggleFindReplace),
            "Toggle Theme" => Some(CommandAction::ToggleTheme),
            "Undo" => Some(CommandAction::Undo),
            "Redo" => Some(CommandAction::Redo),
            "Select All" => Some(CommandAction::SelectAll),
            "About" => Some(CommandAction::About),
            _ => None,
        }
    }
}

pub enum CommandAction {
    NewFile,
    OpenFile,
    SaveFile,
    SaveAs,
    CloseTab,
    ToggleExplorer,
    ToggleFindReplace,
    ToggleTheme,
    Undo,
    Redo,
    SelectAll,
    About,
}
