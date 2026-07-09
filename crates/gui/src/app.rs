use std::path::PathBuf;

use egui::{CentralPanel, Context, Key, SidePanel, TopBottomPanel};

use elitra_core::{Buffer, ElitraConfig};
use elitra_lua::LuaState;
use elitra_plugin::PluginManager;

use crate::theme::Theme;
use crate::widgets::command_palette::{CommandAction, CommandPalette};
use crate::widgets::editor::{EditorState, EditorWidget};
use crate::widgets::file_tree::FileTree;
use crate::widgets::find_replace::FindReplace;
use crate::widgets::global_search::GlobalSearch;
use crate::widgets::goto_line::GoToLine;
use crate::widgets::menu::{MenuActionKind, MenuBar};
use crate::widgets::quick_open::QuickOpen;
use crate::widgets::settings::SettingsPanel;
use crate::widgets::status::StatusBar;
use crate::widgets::tabs::TabBar;
use crate::widgets::terminal::TerminalWidget;

pub struct ElitraApp {
    pub config: ElitraConfig,
    pub theme: Theme,
    pub buffers: Vec<Buffer>,
    pub active_buffer: usize,
    pub lua: Option<LuaState>,
    pub plugins: Option<PluginManager>,
    pub show_explorer: bool,
    pub show_options: bool,
    pub show_settings: bool,
    pub show_save_dialog: bool,
    pub font_size: f32,
    pub tab_size: usize,
    pub show_line_numbers: bool,
    pub editor_state: EditorState,
    pub file_tree: FileTree,
    pub find_replace: FindReplace,
    pub command_palette: CommandPalette,
    pub goto_line: GoToLine,
    pub quick_open: QuickOpen,
    pub global_search: GlobalSearch,
    pub terminal: TerminalWidget,
    pub workspace: Option<PathBuf>,
}

impl Default for ElitraApp {
    fn default() -> Self {
        let config = Self::load_config();
        let theme = Theme::from_config(&config);

        let mut editor_state = EditorState::default();
        editor_state.font_size = config.editor.font_size;
        editor_state.line_height = config.editor.line_height;

        Self {
            config,
            theme,
            buffers: vec![Buffer::new()],
            active_buffer: 0,
            lua: None,
            plugins: None,
            show_explorer: true,
            show_options: false,
            show_settings: false,
            show_save_dialog: false,
            font_size: 14.0,
            tab_size: 4,
            show_line_numbers: true,
            editor_state,
            file_tree: FileTree::default(),
            find_replace: FindReplace::default(),
            command_palette: CommandPalette::default(),
            goto_line: GoToLine::default(),
            quick_open: QuickOpen::default(),
            global_search: GlobalSearch::default(),
            terminal: TerminalWidget::new(std::env::current_dir().unwrap_or_default()),
            workspace: None,
        }
    }
}

impl ElitraApp {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_config(config: ElitraConfig) -> Self {
        let theme = Theme::from_config(&config);
        let mut editor_state = EditorState::default();
        editor_state.font_size = config.editor.font_size;
        editor_state.line_height = config.editor.line_height;

        Self {
            config,
            theme,
            buffers: vec![Buffer::new()],
            active_buffer: 0,
            lua: None,
            plugins: None,
            show_explorer: true,
            show_options: false,
            show_settings: false,
            show_save_dialog: false,
            font_size: 14.0,
            tab_size: 4,
            show_line_numbers: true,
            editor_state,
            file_tree: FileTree::default(),
            find_replace: FindReplace::default(),
            command_palette: CommandPalette::default(),
            goto_line: GoToLine::default(),
            quick_open: QuickOpen::default(),
            global_search: GlobalSearch::default(),
            terminal: TerminalWidget::new(std::env::current_dir().unwrap_or_default()),
            workspace: None,
        }
    }

    fn load_config() -> ElitraConfig {
        for path in ElitraConfig::config_paths() {
            if path.exists() {
                return ElitraConfig::load_from_lua(&path);
            }
        }
        ElitraConfig::default()
    }

    pub fn reload_config(&mut self) {
        self.config = Self::load_config();
        self.theme = Theme::from_config(&self.config);
        self.editor_state.font_size = self.config.editor.font_size;
        self.editor_state.line_height = self.config.editor.line_height;

        if let Some(plugins) = &mut self.plugins {
            plugins.lua.set_config(self.config.clone());
        }
    }

    pub fn render(&mut self, ctx: &Context) {
        self.handle_close_request(ctx);
        self.handle_global_shortcuts(ctx);

        TopBottomPanel::top("top_panel")
            .resizable(false)
            .frame(egui::Frame::NONE
                .fill(self.theme.title_bar_bg)
                .inner_margin(egui::Margin::symmetric(8, 4))
                .stroke(egui::Stroke::new(1.0_f32, self.theme.border)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("\u{25c6} Elitra")
                            .color(self.theme.accent)
                            .size(14.0)
                            .strong(),
                    );
                    ui.add_space(12.0);

                    if let Some(action) = MenuBar::show(ui, &self.theme) {
                        self.handle_menu_action(action.kind);
                    }
                });
            });

        if self.show_explorer {
            SidePanel::left("explorer")
                .resizable(true)
                .default_width(230.0)
                .min_width(160.0)
                .max_width(400.0)
                .frame(egui::Frame::NONE
                    .fill(self.theme.sidebar_bg)
                    .inner_margin(egui::Margin::same(4))
                    .stroke(egui::Stroke::new(1.0_f32, self.theme.border)))
                .show(ctx, |ui| {
                    self.file_tree.show(ui, &mut self.buffers, &mut self.active_buffer, &self.theme);
                });
        }

        TopBottomPanel::top("tab_bar")
            .resizable(false)
            .frame(egui::Frame::NONE
                .fill(self.theme.tab_bar_bg)
                .inner_margin(egui::Margin::symmetric(4, 2))
                .stroke(egui::Stroke::new(1.0_f32, self.theme.border)))
            .show(ctx, |ui| {
                TabBar::show(
                    ui,
                    &mut self.buffers,
                    &mut self.active_buffer,
                    &self.theme,
                );
            });

        if self.terminal.visible {
            TopBottomPanel::bottom("terminal_panel")
                .resizable(true)
                .default_height(220.0)
                .min_height(80.0)
                .frame(egui::Frame::NONE
                    .fill(self.theme.editor_bg)
                    .inner_margin(egui::Margin::symmetric(8, 4))
                    .stroke(egui::Stroke::new(1.0_f32, self.theme.border)))
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_space(4.0);
                        ui.label(
                            egui::RichText::new("\u{25b6} TERMINAL")
                                .color(self.theme.text_dim)
                                .size(10.5)
                                .strong(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let close_btn = egui::Button::new(
                                egui::RichText::new("\u{2715}").color(self.theme.text_dim).size(10.0),
                            )
                            .fill(egui::Color32::TRANSPARENT);

                            let resp = ui.add(close_btn);
                            if resp.hovered() {
                                ui.painter().rect_filled(resp.rect, 4.0, self.theme.hover_bg);
                            }
                            if resp.clicked() {
                                self.terminal.visible = false;
                            }
                        });
                    });
                    self.terminal.show(ui, &self.theme);
                });
        }

        TopBottomPanel::bottom("status_bar")
            .resizable(false)
            .min_height(24.0)
            .frame(egui::Frame::NONE
                .fill(self.theme.status_bg)
                .inner_margin(egui::Margin::symmetric(12, 3))
                .stroke(egui::Stroke::new(1.0_f32, self.theme.border)))
            .show(ctx, |ui| {
                StatusBar::show(ui, self);
            });

        CentralPanel::default()
            .frame(egui::Frame::NONE.fill(self.theme.editor_bg))
            .show(ctx, |ui| {
                if let Some(buffer) = self.buffers.get_mut(self.active_buffer) {
                    EditorWidget::show(ui, buffer, &self.theme, &mut self.editor_state);
                }

                if self.find_replace.open {
                    if let Some(buffer) = self.buffers.get_mut(self.active_buffer) {
                        self.find_replace.show(ui, buffer, &self.theme);
                    }
                }

                if self.command_palette.open {
                    if let Some(cmd_name) = self.command_palette.show(ui, &self.theme) {
                        if let Some(action) = self.command_palette.execute(&cmd_name) {
                            self.execute_command(action);
                        }
                    }
                }

                if let Some(line) = self.goto_line.show(ui, self.buffers.get(self.active_buffer).map(|b| b.document.line_count()).unwrap_or(0), &self.theme) {
                    if let Some(buffer) = self.buffers.get_mut(self.active_buffer) {
                        let last_col = buffer.document.lines.get(line).map(|l| l.len()).unwrap_or(0);
                        buffer.cursor.line = line;
                        buffer.cursor.column = last_col;
                    }
                }

                if let Some(path) = self.quick_open.show(ui, &self.workspace, &self.theme) {
                    self.open_file(path);
                }

                if let Some(path) = self.global_search.show(ui, &self.workspace, &self.theme) {
                    self.open_file(path);
                }

                if self.show_settings {
                    SettingsPanel::show(
                        ui,
                        &mut self.font_size,
                        &mut self.tab_size,
                        &mut self.show_line_numbers,
                        &mut self.theme,
                    );
                }
            });
    }

    fn handle_global_shortcuts(&mut self, ctx: &Context) {
        self.apply_lua_config_changes();

        ctx.input(|i| {
            for event in &i.events {
                if let egui::Event::Key { key, pressed, modifiers, .. } = event {
                    if !*pressed {
                        continue;
                    }

                    if modifiers.command && *key == Key::N {
                        self.handle_menu_action(MenuActionKind::NewFile);
                    } else if modifiers.command && *key == Key::O {
                        self.handle_menu_action(MenuActionKind::OpenFile);
                    } else if modifiers.command && !modifiers.shift && *key == Key::S {
                        self.handle_menu_action(MenuActionKind::SaveFile);
                    } else if modifiers.command && modifiers.shift && *key == Key::S {
                        self.handle_menu_action(MenuActionKind::SaveAs);
                    } else if modifiers.command && *key == Key::W {
                        self.handle_menu_action(MenuActionKind::CloseTab);
                    } else if modifiers.command && *key == Key::B {
                        self.show_explorer = !self.show_explorer;
                    } else if modifiers.command && modifiers.shift && *key == Key::P {
                        self.command_palette.toggle();
                    } else if modifiers.command && *key == Key::H {
                        self.find_replace.toggle();
                    } else if modifiers.command && *key == Key::G {
                        self.goto_line.toggle();
                    } else if modifiers.command && *key == Key::P {
                        self.quick_open.toggle();
                    } else if modifiers.command && modifiers.shift && *key == Key::G {
                        self.global_search.toggle();
                    } else if modifiers.command && modifiers.shift && *key == Key::R {
                        self.reload_config();
                    } else if modifiers.command && *key == Key::Backtick {
                        self.terminal.toggle();
                    } else if modifiers.command && *key == Key::Z && !modifiers.shift {
                        if let Some(buffer) = self.buffers.get_mut(self.active_buffer) {
                            let current = buffer.document.clone();
                            if let Some(snapshot) = buffer.history.undo(&current) {
                                buffer.document = snapshot;
                                buffer.is_modified = true;
                            }
                        }
                    } else if (modifiers.command && modifiers.shift && *key == Key::Z)
                        || (modifiers.command && *key == Key::Y)
                    {
                        if let Some(buffer) = self.buffers.get_mut(self.active_buffer) {
                            let current = buffer.document.clone();
                            if let Some(snapshot) = buffer.history.redo(&current) {
                                buffer.document = snapshot;
                                buffer.is_modified = true;
                            }
                        }
                    }
                }
            }
        });
    }

    fn apply_lua_config_changes(&mut self) {
        if let Some(plugins) = &self.plugins {
            if plugins.lua.is_config_dirty() {
                plugins.lua.clear_config_dirty();
                self.config = plugins.lua.config();
                self.theme = Theme::from_config(&self.config);
                self.editor_state.font_size = self.config.editor.font_size;
                self.editor_state.line_height = self.config.editor.line_height;
            }
        }
    }

    fn handle_close_request(&mut self, ctx: &Context) {
        let close_requested = ctx.input(|i| i.viewport().close_requested());
        if close_requested {
            let has_modified = self.buffers.iter().any(|b| b.is_modified);
            if has_modified {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.show_save_dialog = true;
            }
        }

        if self.show_save_dialog {
            egui::Window::new("Unsaved Changes")
                .resizable(false)
                .collapsible(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .frame(egui::Frame::NONE
                    .fill(self.theme.sidebar_bg)
                    .corner_radius(egui::CornerRadius::same(12))
                    .inner_margin(egui::Margin::same(20))
                    .stroke(egui::Stroke::new(1.0_f32, self.theme.border)))
                .show(ctx, |ui| {
                    ui.label(
                        egui::RichText::new("Unsaved Changes")
                            .color(self.theme.text)
                            .size(15.0)
                            .strong(),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("You have unsaved changes. Do you want to save before closing?")
                            .color(self.theme.text_dim)
                            .size(12.0),
                    );
                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        let save_btn = egui::Button::new(
                            egui::RichText::new("Save All").color(self.theme.button_text).size(12.0),
                        )
                        .fill(self.theme.accent)
                        .corner_radius(egui::CornerRadius::same(8));
                        if ui.add(save_btn).clicked() {
                            for buffer in &mut self.buffers {
                                if buffer.is_modified {
                                    let _ = buffer.save();
                                }
                            }
                            self.show_save_dialog = false;
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }

                        let discard_btn = egui::Button::new(
                            egui::RichText::new("Discard").color(self.theme.text).size(12.0),
                        )
                        .fill(self.theme.error)
                        .corner_radius(egui::CornerRadius::same(8));
                        if ui.add(discard_btn).clicked() {
                            self.show_save_dialog = false;
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }

                        let cancel_btn = egui::Button::new(
                            egui::RichText::new("Cancel").color(self.theme.text_dim).size(12.0),
                        )
                        .fill(self.theme.button_bg)
                        .corner_radius(egui::CornerRadius::same(8));
                        if ui.add(cancel_btn).clicked() {
                            self.show_save_dialog = false;
                        }
                    });
                });
        }
    }

    fn open_file(&mut self, path: PathBuf) {
        let already_open = self
            .buffers
            .iter()
            .position(|b| b.path.as_ref() == Some(&path));

        if let Some(idx) = already_open {
            self.active_buffer = idx;
        } else {
            match Buffer::from_path(path) {
                Ok(buffer) => {
                    self.buffers.push(buffer);
                    self.active_buffer = self.buffers.len() - 1;
                }
                Err(e) => {
                    eprintln!("Failed to open: {}", e);
                }
            }
        }
    }

    fn handle_menu_action(&mut self, kind: MenuActionKind) {
        match kind {
            MenuActionKind::NewFile => {
                self.buffers.push(Buffer::new());
                self.active_buffer = self.buffers.len() - 1;
            }
            MenuActionKind::OpenFile => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter(
                        "All Files",
                        &["rs", "lua", "toml", "json", "md", "txt", "py", "js", "ts", "html", "css"],
                    )
                    .add_filter("Rust", &["rs"])
                    .add_filter("Lua", &["lua"])
                    .add_filter("Text", &["txt", "md"])
                    .pick_file()
                {
                    let parent = path.parent().map(|p| p.to_path_buf());
                    if self.workspace.is_none() {
                        self.workspace = parent;
                    }
                    self.open_file(path);
                }
            }
            MenuActionKind::SaveFile => {
                if let Some(buffer) = self.buffers.get_mut(self.active_buffer) {
                    if buffer.path.is_some() {
                        let _ = buffer.save();
                    } else if let Some(path) = rfd::FileDialog::new()
                        .add_filter("All Files", &["*"])
                        .save_file()
                    {
                        buffer.path = Some(path);
                        let _ = buffer.save();
                    }
                }
            }
            MenuActionKind::SaveAs => {
                if let Some(buffer) = self.buffers.get_mut(self.active_buffer) {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("All Files", &["*"])
                        .save_file()
                    {
                        buffer.path = Some(path);
                        let _ = buffer.save();
                    }
                }
            }
            MenuActionKind::CloseTab => {
                if self.buffers.len() > 1 {
                    self.buffers.remove(self.active_buffer);
                    if self.active_buffer >= self.buffers.len() {
                        self.active_buffer = self.buffers.len() - 1;
                    }
                } else {
                    self.buffers[0] = Buffer::new();
                }
            }
            MenuActionKind::Undo => {
                if let Some(buffer) = self.buffers.get_mut(self.active_buffer) {
                    let current = buffer.document.clone();
                    if let Some(snapshot) = buffer.history.undo(&current) {
                        buffer.document = snapshot;
                        buffer.is_modified = true;
                    }
                }
            }
            MenuActionKind::Redo => {
                if let Some(buffer) = self.buffers.get_mut(self.active_buffer) {
                    let current = buffer.document.clone();
                    if let Some(snapshot) = buffer.history.redo(&current) {
                        buffer.document = snapshot;
                        buffer.is_modified = true;
                    }
                }
            }
            MenuActionKind::SelectAll => {
                if let Some(buffer) = self.buffers.get_mut(self.active_buffer) {
                    let last_line = buffer.document.line_count().saturating_sub(1);
                    buffer.cursor.line = last_line;
                    buffer.cursor.column = buffer.document.lines
                        .get(last_line)
                        .map(|l| l.len())
                        .unwrap_or(0);
                }
            }
            MenuActionKind::ToggleExplorer => {
                self.show_explorer = !self.show_explorer;
            }
            MenuActionKind::ToggleFindReplace => {
                self.find_replace.toggle();
            }
            MenuActionKind::ToggleTerminal => {
                self.terminal.toggle();
            }
            MenuActionKind::OpenCommandPalette => {
                self.command_palette.toggle();
            }
            MenuActionKind::ToggleTheme => {
                if self.theme.name == "Dark" {
                    self.theme = Theme::light();
                } else {
                    self.theme = Theme::dark();
                }
            }
            MenuActionKind::GoToLine => {
                self.goto_line.toggle();
            }
            MenuActionKind::QuickOpen => {
                self.quick_open.toggle();
            }
            MenuActionKind::GlobalSearch => {
                self.global_search.toggle();
            }
            MenuActionKind::OpenSettings => {
                self.show_settings = !self.show_settings;
            }
            MenuActionKind::About => {}
        }
    }

    fn execute_command(&mut self, action: CommandAction) {
        match action {
            CommandAction::NewFile => self.handle_menu_action(MenuActionKind::NewFile),
            CommandAction::OpenFile => self.handle_menu_action(MenuActionKind::OpenFile),
            CommandAction::SaveFile => self.handle_menu_action(MenuActionKind::SaveFile),
            CommandAction::SaveAs => self.handle_menu_action(MenuActionKind::SaveAs),
            CommandAction::CloseTab => self.handle_menu_action(MenuActionKind::CloseTab),
            CommandAction::ToggleExplorer => {
                self.show_explorer = !self.show_explorer;
            }
            CommandAction::ToggleFindReplace => {
                self.find_replace.toggle();
            }
            CommandAction::ToggleTheme => {
                self.handle_menu_action(MenuActionKind::ToggleTheme);
            }
            CommandAction::Undo => self.handle_menu_action(MenuActionKind::Undo),
            CommandAction::Redo => self.handle_menu_action(MenuActionKind::Redo),
            CommandAction::SelectAll => self.handle_menu_action(MenuActionKind::SelectAll),
            CommandAction::About => {}
        }
    }

    pub fn open_workspace(&mut self, path: PathBuf) {
        self.workspace = Some(path.clone());
        self.file_tree.set_root(path);
    }
}

impl eframe::App for ElitraApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.render(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let has_modified = self.buffers.iter().any(|b| b.is_modified);
        if has_modified {
            for buffer in &mut self.buffers {
                if buffer.is_modified {
                    let _ = buffer.save();
                }
            }
        }
    }
}
