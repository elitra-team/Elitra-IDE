use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElitraConfig {
    #[serde(default)]
    pub editor: EditorConfig,
    #[serde(default)]
    pub theme: ThemeConfig,
    #[serde(default)]
    pub keybindings: HashMap<String, String>,
    #[serde(default)]
    pub terminal: TerminalConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditorConfig {
    pub font_size: f32,
    pub tab_size: usize,
    pub show_line_numbers: bool,
    pub word_wrap: bool,
    pub line_height: f32,
    pub cursor_blink: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfig {
    pub name: String,
    #[serde(default = "default_accent")]
    pub accent: String,
    #[serde(default = "default_editor_bg")]
    pub editor_bg: String,
    #[serde(default = "default_sidebar_bg")]
    pub sidebar_bg: String,
    #[serde(default = "default_title_bar_bg")]
    pub title_bar_bg: String,
    #[serde(default = "default_tab_bar_bg")]
    pub tab_bar_bg: String,
    #[serde(default = "default_tab_active_bg")]
    pub tab_active_bg: String,
    #[serde(default = "default_status_bg")]
    pub status_bg: String,
    #[serde(default = "default_border")]
    pub border: String,
    #[serde(default = "default_text")]
    pub text: String,
    #[serde(default = "default_text_dim")]
    pub text_dim: String,
    #[serde(default = "default_text_muted")]
    pub text_muted: String,
    #[serde(default = "default_selection")]
    pub selection: String,
    #[serde(default = "default_current_line")]
    pub current_line: String,
    #[serde(default = "default_cursor")]
    pub cursor: String,
    #[serde(default = "default_matching_bracket")]
    pub matching_bracket: String,
    #[serde(default = "default_line_number")]
    pub line_number: String,
    #[serde(default = "default_button_bg")]
    pub button_bg: String,
    #[serde(default = "default_hover_bg")]
    pub hover_bg: String,
    #[serde(default = "default_input_bg")]
    pub input_bg: String,
    #[serde(default = "default_input_border")]
    pub input_border: String,
    #[serde(default = "default_scrollbar_thumb")]
    pub scrollbar_thumb: String,
    #[serde(default = "default_success")]
    pub success: String,
    #[serde(default = "default_warning")]
    pub warning: String,
    #[serde(default = "default_error")]
    pub error: String,
    #[serde(default = "default_syntax_keyword")]
    pub syntax_keyword: String,
    #[serde(default = "default_syntax_string")]
    pub syntax_string: String,
    #[serde(default = "default_syntax_comment")]
    pub syntax_comment: String,
    #[serde(default = "default_syntax_number")]
    pub syntax_number: String,
    #[serde(default = "default_syntax_type")]
    pub syntax_type: String,
    #[serde(default = "default_syntax_function")]
    pub syntax_function: String,
    #[serde(default = "default_syntax_macro")]
    pub syntax_macro: String,
    #[serde(default = "default_syntax_attribute")]
    pub syntax_attribute: String,
    #[serde(default = "default_syntax_lifetime")]
    pub syntax_lifetime: String,
    #[serde(default = "default_syntax_operator")]
    pub syntax_operator: String,
    #[serde(default = "default_syntax_punctuation")]
    pub syntax_punctuation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalConfig {
    pub font_size: f32,
    pub height: f32,
}

fn default_accent() -> String { "#89b4fa".into() }
fn default_editor_bg() -> String { "#1e1e2e".into() }
fn default_sidebar_bg() -> String { "#181825".into() }
fn default_title_bar_bg() -> String { "#181825".into() }
fn default_tab_bar_bg() -> String { "#181825".into() }
fn default_tab_active_bg() -> String { "#1e1e2e".into() }
fn default_status_bg() -> String { "#11111b".into() }
fn default_border() -> String { "#2d2d41".into() }
fn default_text() -> String { "#cdd6f4".into() }
fn default_text_dim() -> String { "#6c7086".into() }
fn default_text_muted() -> String { "#45475a".into() }
fn default_selection() -> String { "#585b70".into() }
fn default_current_line() -> String { "#313244".into() }
fn default_cursor() -> String { "#f5e0dc".into() }
fn default_matching_bracket() -> String { "#f9c74f".into() }
fn default_line_number() -> String { "#45475a".into() }
fn default_button_bg() -> String { "#313244".into() }
fn default_hover_bg() -> String { "#28283c".into() }
fn default_input_bg() -> String { "#242434".into() }
fn default_input_border() -> String { "#45475a".into() }
fn default_scrollbar_thumb() -> String { "#313244".into() }
fn default_success() -> String { "#a6e3a1".into() }
fn default_warning() -> String { "#f9e2af".into() }
fn default_error() -> String { "#f38ba8".into() }
fn default_syntax_keyword() -> String { "#b4befe".into() }
fn default_syntax_string() -> String { "#a6e3a1".into() }
fn default_syntax_comment() -> String { "#6c7086".into() }
fn default_syntax_number() -> String { "#fab387".into() }
fn default_syntax_type() -> String { "#f5c2e7".into() }
fn default_syntax_function() -> String { "#89b4fa".into() }
fn default_syntax_macro() -> String { "#f9e2af".into() }
fn default_syntax_attribute() -> String { "#f9e2af".into() }
fn default_syntax_lifetime() -> String { "#f38ba8".into() }
fn default_syntax_operator() -> String { "#cba6f7".into() }
fn default_syntax_punctuation() -> String { "#9399b2".into() }

impl Default for EditorConfig {
    fn default() -> Self {
        Self {
            font_size: 14.0,
            tab_size: 4,
            show_line_numbers: true,
            word_wrap: false,
            line_height: 20.0,
            cursor_blink: true,
        }
    }
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            name: "dark".into(),
            accent: default_accent(),
            editor_bg: default_editor_bg(),
            sidebar_bg: default_sidebar_bg(),
            title_bar_bg: default_title_bar_bg(),
            tab_bar_bg: default_tab_bar_bg(),
            tab_active_bg: default_tab_active_bg(),
            status_bg: default_status_bg(),
            border: default_border(),
            text: default_text(),
            text_dim: default_text_dim(),
            text_muted: default_text_muted(),
            selection: default_selection(),
            current_line: default_current_line(),
            cursor: default_cursor(),
            matching_bracket: default_matching_bracket(),
            line_number: default_line_number(),
            button_bg: default_button_bg(),
            hover_bg: default_hover_bg(),
            input_bg: default_input_bg(),
            input_border: default_input_border(),
            scrollbar_thumb: default_scrollbar_thumb(),
            success: default_success(),
            warning: default_warning(),
            error: default_error(),
            syntax_keyword: default_syntax_keyword(),
            syntax_string: default_syntax_string(),
            syntax_comment: default_syntax_comment(),
            syntax_number: default_syntax_number(),
            syntax_type: default_syntax_type(),
            syntax_function: default_syntax_function(),
            syntax_macro: default_syntax_macro(),
            syntax_attribute: default_syntax_attribute(),
            syntax_lifetime: default_syntax_lifetime(),
            syntax_operator: default_syntax_operator(),
            syntax_punctuation: default_syntax_punctuation(),
        }
    }
}

impl Default for TerminalConfig {
    fn default() -> Self {
        Self {
            font_size: 13.0,
            height: 200.0,
        }
    }
}

impl Default for ElitraConfig {
    fn default() -> Self {
        Self {
            editor: EditorConfig::default(),
            theme: ThemeConfig::default(),
            keybindings: HashMap::new(),
            terminal: TerminalConfig::default(),
        }
    }
}

impl ElitraConfig {
    pub fn load_from_lua(path: &std::path::Path) -> Self {
        let mut config = Self::default();
        if !path.exists() {
            return config;
        }
        if let Ok(content) = std::fs::read_to_string(path) {
            let lua = mlua::Lua::new();
            let globals = lua.globals().clone();
            let config_table = lua.create_table().unwrap();

            let editor_table = lua.create_table().unwrap();
            editor_table.set("font_size", config.editor.font_size).unwrap();
            editor_table.set("tab_size", config.editor.tab_size).unwrap();
            editor_table.set("show_line_numbers", config.editor.show_line_numbers).unwrap();
            editor_table.set("word_wrap", config.editor.word_wrap).unwrap();
            editor_table.set("line_height", config.editor.line_height).unwrap();
            editor_table.set("cursor_blink", config.editor.cursor_blink).unwrap();
            config_table.set("editor", editor_table).unwrap();

            let theme_table = lua.create_table().unwrap();
            let tc = &config.theme;
            theme_table.set("name", tc.name.clone()).unwrap();
            theme_table.set("accent", tc.accent.clone()).unwrap();
            theme_table.set("editor_bg", tc.editor_bg.clone()).unwrap();
            theme_table.set("sidebar_bg", tc.sidebar_bg.clone()).unwrap();
            theme_table.set("title_bar_bg", tc.title_bar_bg.clone()).unwrap();
            theme_table.set("tab_bar_bg", tc.tab_bar_bg.clone()).unwrap();
            theme_table.set("tab_active_bg", tc.tab_active_bg.clone()).unwrap();
            theme_table.set("status_bg", tc.status_bg.clone()).unwrap();
            theme_table.set("border", tc.border.clone()).unwrap();
            theme_table.set("text", tc.text.clone()).unwrap();
            theme_table.set("text_dim", tc.text_dim.clone()).unwrap();
            theme_table.set("text_muted", tc.text_muted.clone()).unwrap();
            theme_table.set("selection", tc.selection.clone()).unwrap();
            theme_table.set("current_line", tc.current_line.clone()).unwrap();
            theme_table.set("cursor", tc.cursor.clone()).unwrap();
            theme_table.set("matching_bracket", tc.matching_bracket.clone()).unwrap();
            theme_table.set("line_number", tc.line_number.clone()).unwrap();
            theme_table.set("button_bg", tc.button_bg.clone()).unwrap();
            theme_table.set("hover_bg", tc.hover_bg.clone()).unwrap();
            theme_table.set("input_bg", tc.input_bg.clone()).unwrap();
            theme_table.set("input_border", tc.input_border.clone()).unwrap();
            theme_table.set("scrollbar_thumb", tc.scrollbar_thumb.clone()).unwrap();
            theme_table.set("success", tc.success.clone()).unwrap();
            theme_table.set("warning", tc.warning.clone()).unwrap();
            theme_table.set("error", tc.error.clone()).unwrap();
            theme_table.set("syntax_keyword", tc.syntax_keyword.clone()).unwrap();
            theme_table.set("syntax_string", tc.syntax_string.clone()).unwrap();
            theme_table.set("syntax_comment", tc.syntax_comment.clone()).unwrap();
            theme_table.set("syntax_number", tc.syntax_number.clone()).unwrap();
            theme_table.set("syntax_type", tc.syntax_type.clone()).unwrap();
            theme_table.set("syntax_function", tc.syntax_function.clone()).unwrap();
            theme_table.set("syntax_macro", tc.syntax_macro.clone()).unwrap();
            theme_table.set("syntax_attribute", tc.syntax_attribute.clone()).unwrap();
            theme_table.set("syntax_lifetime", tc.syntax_lifetime.clone()).unwrap();
            theme_table.set("syntax_operator", tc.syntax_operator.clone()).unwrap();
            theme_table.set("syntax_punctuation", tc.syntax_punctuation.clone()).unwrap();
            config_table.set("theme", theme_table).unwrap();

            let terminal_table = lua.create_table().unwrap();
            terminal_table.set("font_size", config.terminal.font_size).unwrap();
            terminal_table.set("height", config.terminal.height).unwrap();
            config_table.set("terminal", terminal_table).unwrap();

            globals.set("config", &config_table).unwrap();

            let _ = lua.load(&content).exec();

            let editor_table = config_table.get::<mlua::Table>("editor").unwrap();
            config.editor.font_size = editor_table.get::<f32>("font_size").unwrap_or(config.editor.font_size);
            config.editor.tab_size = editor_table.get::<usize>("tab_size").unwrap_or(config.editor.tab_size);
            config.editor.show_line_numbers = editor_table.get::<bool>("show_line_numbers").unwrap_or(config.editor.show_line_numbers);
            config.editor.word_wrap = editor_table.get::<bool>("word_wrap").unwrap_or(config.editor.word_wrap);
            config.editor.line_height = editor_table.get::<f32>("line_height").unwrap_or(config.editor.line_height);
            config.editor.cursor_blink = editor_table.get::<bool>("cursor_blink").unwrap_or(config.editor.cursor_blink);

            let theme_table = config_table.get::<mlua::Table>("theme").unwrap();
            config.theme.name = theme_table.get::<String>("name").unwrap_or(config.theme.name);
            config.theme.accent = theme_table.get::<String>("accent").unwrap_or(config.theme.accent);
            config.theme.editor_bg = theme_table.get::<String>("editor_bg").unwrap_or(config.theme.editor_bg);
            config.theme.sidebar_bg = theme_table.get::<String>("sidebar_bg").unwrap_or(config.theme.sidebar_bg);
            config.theme.title_bar_bg = theme_table.get::<String>("title_bar_bg").unwrap_or(config.theme.title_bar_bg);
            config.theme.tab_bar_bg = theme_table.get::<String>("tab_bar_bg").unwrap_or(config.theme.tab_bar_bg);
            config.theme.tab_active_bg = theme_table.get::<String>("tab_active_bg").unwrap_or(config.theme.tab_active_bg);
            config.theme.status_bg = theme_table.get::<String>("status_bg").unwrap_or(config.theme.status_bg);
            config.theme.border = theme_table.get::<String>("border").unwrap_or(config.theme.border);
            config.theme.text = theme_table.get::<String>("text").unwrap_or(config.theme.text);
            config.theme.text_dim = theme_table.get::<String>("text_dim").unwrap_or(config.theme.text_dim);
            config.theme.text_muted = theme_table.get::<String>("text_muted").unwrap_or(config.theme.text_muted);
            config.theme.selection = theme_table.get::<String>("selection").unwrap_or(config.theme.selection);
            config.theme.current_line = theme_table.get::<String>("current_line").unwrap_or(config.theme.current_line);
            config.theme.cursor = theme_table.get::<String>("cursor").unwrap_or(config.theme.cursor);
            config.theme.matching_bracket = theme_table.get::<String>("matching_bracket").unwrap_or(config.theme.matching_bracket);
            config.theme.line_number = theme_table.get::<String>("line_number").unwrap_or(config.theme.line_number);
            config.theme.button_bg = theme_table.get::<String>("button_bg").unwrap_or(config.theme.button_bg);
            config.theme.hover_bg = theme_table.get::<String>("hover_bg").unwrap_or(config.theme.hover_bg);
            config.theme.input_bg = theme_table.get::<String>("input_bg").unwrap_or(config.theme.input_bg);
            config.theme.input_border = theme_table.get::<String>("input_border").unwrap_or(config.theme.input_border);
            config.theme.scrollbar_thumb = theme_table.get::<String>("scrollbar_thumb").unwrap_or(config.theme.scrollbar_thumb);
            config.theme.success = theme_table.get::<String>("success").unwrap_or(config.theme.success);
            config.theme.warning = theme_table.get::<String>("warning").unwrap_or(config.theme.warning);
            config.theme.error = theme_table.get::<String>("error").unwrap_or(config.theme.error);
            config.theme.syntax_keyword = theme_table.get::<String>("syntax_keyword").unwrap_or(config.theme.syntax_keyword);
            config.theme.syntax_string = theme_table.get::<String>("syntax_string").unwrap_or(config.theme.syntax_string);
            config.theme.syntax_comment = theme_table.get::<String>("syntax_comment").unwrap_or(config.theme.syntax_comment);
            config.theme.syntax_number = theme_table.get::<String>("syntax_number").unwrap_or(config.theme.syntax_number);
            config.theme.syntax_type = theme_table.get::<String>("syntax_type").unwrap_or(config.theme.syntax_type);
            config.theme.syntax_function = theme_table.get::<String>("syntax_function").unwrap_or(config.theme.syntax_function);
            config.theme.syntax_macro = theme_table.get::<String>("syntax_macro").unwrap_or(config.theme.syntax_macro);
            config.theme.syntax_attribute = theme_table.get::<String>("syntax_attribute").unwrap_or(config.theme.syntax_attribute);
            config.theme.syntax_lifetime = theme_table.get::<String>("syntax_lifetime").unwrap_or(config.theme.syntax_lifetime);
            config.theme.syntax_operator = theme_table.get::<String>("syntax_operator").unwrap_or(config.theme.syntax_operator);
            config.theme.syntax_punctuation = theme_table.get::<String>("syntax_punctuation").unwrap_or(config.theme.syntax_punctuation);

            let terminal_table = config_table.get::<mlua::Table>("terminal").unwrap();
            config.terminal.font_size = terminal_table.get::<f32>("font_size").unwrap_or(config.terminal.font_size);
            config.terminal.height = terminal_table.get::<f32>("height").unwrap_or(config.terminal.height);
        }
        config
    }

    pub fn config_paths() -> Vec<std::path::PathBuf> {
        let mut paths = Vec::new();

        if let Some(home) = dirs::home_dir() {
            paths.push(home.join(".config/elitra/init.lua"));
        }

        if let Ok(cwd) = std::env::current_dir() {
            paths.push(cwd.join(".elitra/init.lua"));
        }

        paths
    }
}
