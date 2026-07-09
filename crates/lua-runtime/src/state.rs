use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use mlua::{Lua, Result};
use elitra_core::ElitraConfig;

pub struct LuaState {
    lua: Lua,
    config: Arc<Mutex<ElitraConfig>>,
    config_dirty: Arc<AtomicBool>,
}

impl LuaState {
    pub fn new() -> Result<Self> {
        let lua = Lua::new();
        Ok(Self {
            lua,
            config: Arc::new(Mutex::new(ElitraConfig::default())),
            config_dirty: Arc::new(AtomicBool::new(false)),
        })
    }

    pub fn exec(&self, code: &str) -> Result<mlua::Value> {
        self.lua.load(code).eval()
    }

    pub fn exec_file(&self, path: &Path) -> Result<mlua::Value> {
        self.lua.load(path).eval()
    }

    pub fn lua(&self) -> &Lua {
        &self.lua
    }

    pub fn lua_mut(&mut self) -> &mut Lua {
        &mut self.lua
    }

    pub fn config(&self) -> ElitraConfig {
        self.config.lock().unwrap().clone()
    }

    pub fn set_config(&mut self, config: ElitraConfig) {
        *self.config.lock().unwrap() = config;
    }

    pub fn is_config_dirty(&self) -> bool {
        self.config_dirty.load(Ordering::Relaxed)
    }

    pub fn clear_config_dirty(&self) {
        self.config_dirty.store(false, Ordering::Relaxed);
    }

    pub fn inject_config_api(&self) -> Result<()> {
        let config_ref = self.config.clone();
        let config_dirty = self.config_dirty.clone();
        let globals = self.lua.globals();

        let config_get = self.lua.create_function({
            let config_ref = config_ref.clone();
            move |lua, key: String| {
                let config = config_ref.lock().unwrap();
                let s = |v: &str| -> Result<mlua::Value> {
                    Ok(mlua::Value::String(lua.create_string(v)?))
                };
                match key.as_str() {
                    "editor.font_size" => Ok(mlua::Value::Number(config.editor.font_size as f64)),
                    "editor.tab_size" => Ok(mlua::Value::Number(config.editor.tab_size as f64)),
                    "editor.show_line_numbers" => Ok(mlua::Value::Boolean(config.editor.show_line_numbers)),
                    "editor.word_wrap" => Ok(mlua::Value::Boolean(config.editor.word_wrap)),
                    "editor.line_height" => Ok(mlua::Value::Number(config.editor.line_height as f64)),
                    "editor.cursor_blink" => Ok(mlua::Value::Boolean(config.editor.cursor_blink)),
                    "terminal.font_size" => Ok(mlua::Value::Number(config.terminal.font_size as f64)),
                    "terminal.height" => Ok(mlua::Value::Number(config.terminal.height as f64)),
                    "theme.name" => s(&config.theme.name),
                    "theme.accent" => s(&config.theme.accent),
                    "theme.editor_bg" => s(&config.theme.editor_bg),
                    "theme.sidebar_bg" => s(&config.theme.sidebar_bg),
                    "theme.title_bar_bg" => s(&config.theme.title_bar_bg),
                    "theme.tab_bar_bg" => s(&config.theme.tab_bar_bg),
                    "theme.tab_active_bg" => s(&config.theme.tab_active_bg),
                    "theme.status_bg" => s(&config.theme.status_bg),
                    "theme.border" => s(&config.theme.border),
                    "theme.text" => s(&config.theme.text),
                    "theme.text_dim" => s(&config.theme.text_dim),
                    "theme.text_muted" => s(&config.theme.text_muted),
                    "theme.selection" => s(&config.theme.selection),
                    "theme.current_line" => s(&config.theme.current_line),
                    "theme.cursor" => s(&config.theme.cursor),
                    "theme.matching_bracket" => s(&config.theme.matching_bracket),
                    "theme.line_number" => s(&config.theme.line_number),
                    "theme.button_bg" => s(&config.theme.button_bg),
                    "theme.hover_bg" => s(&config.theme.hover_bg),
                    "theme.input_bg" => s(&config.theme.input_bg),
                    "theme.input_border" => s(&config.theme.input_border),
                    "theme.scrollbar_thumb" => s(&config.theme.scrollbar_thumb),
                    "theme.success" => s(&config.theme.success),
                    "theme.warning" => s(&config.theme.warning),
                    "theme.error" => s(&config.theme.error),
                    "theme.syntax_keyword" => s(&config.theme.syntax_keyword),
                    "theme.syntax_string" => s(&config.theme.syntax_string),
                    "theme.syntax_comment" => s(&config.theme.syntax_comment),
                    "theme.syntax_number" => s(&config.theme.syntax_number),
                    "theme.syntax_type" => s(&config.theme.syntax_type),
                    "theme.syntax_function" => s(&config.theme.syntax_function),
                    "theme.syntax_macro" => s(&config.theme.syntax_macro),
                    "theme.syntax_attribute" => s(&config.theme.syntax_attribute),
                    "theme.syntax_lifetime" => s(&config.theme.syntax_lifetime),
                    "theme.syntax_operator" => s(&config.theme.syntax_operator),
                    "theme.syntax_punctuation" => s(&config.theme.syntax_punctuation),
                    _ => Ok(mlua::Value::Nil),
                }
            }
        })?;

        let config_set = self.lua.create_function({
            let config_ref = config_ref.clone();
            let config_dirty = config_dirty.clone();
            move |_lua, (key, value): (String, mlua::Value)| {
                let mut config = config_ref.lock().unwrap();
                let set_str = |target: &mut String, value: mlua::Value| -> Result<()> {
                    if let mlua::Value::String(s) = value {
                        *target = s.to_str()?.to_string();
                    }
                    Ok(())
                };
                match key.as_str() {
                    "editor.font_size" => {
                        if let mlua::Value::Number(v) = value { config.editor.font_size = v as f32; }
                    }
                    "editor.tab_size" => {
                        if let mlua::Value::Number(v) = value { config.editor.tab_size = v as usize; }
                    }
                    "editor.show_line_numbers" => {
                        if let mlua::Value::Boolean(v) = value { config.editor.show_line_numbers = v; }
                    }
                    "editor.word_wrap" => {
                        if let mlua::Value::Boolean(v) = value { config.editor.word_wrap = v; }
                    }
                    "editor.line_height" => {
                        if let mlua::Value::Number(v) = value { config.editor.line_height = v as f32; }
                    }
                    "editor.cursor_blink" => {
                        if let mlua::Value::Boolean(v) = value { config.editor.cursor_blink = v; }
                    }
                    "terminal.font_size" => {
                        if let mlua::Value::Number(v) = value { config.terminal.font_size = v as f32; }
                    }
                    "terminal.height" => {
                        if let mlua::Value::Number(v) = value { config.terminal.height = v as f32; }
                    }
                    "theme.name" => set_str(&mut config.theme.name, value)?,
                    "theme.accent" => set_str(&mut config.theme.accent, value)?,
                    "theme.editor_bg" => set_str(&mut config.theme.editor_bg, value)?,
                    "theme.sidebar_bg" => set_str(&mut config.theme.sidebar_bg, value)?,
                    "theme.title_bar_bg" => set_str(&mut config.theme.title_bar_bg, value)?,
                    "theme.tab_bar_bg" => set_str(&mut config.theme.tab_bar_bg, value)?,
                    "theme.tab_active_bg" => set_str(&mut config.theme.tab_active_bg, value)?,
                    "theme.status_bg" => set_str(&mut config.theme.status_bg, value)?,
                    "theme.border" => set_str(&mut config.theme.border, value)?,
                    "theme.text" => set_str(&mut config.theme.text, value)?,
                    "theme.text_dim" => set_str(&mut config.theme.text_dim, value)?,
                    "theme.text_muted" => set_str(&mut config.theme.text_muted, value)?,
                    "theme.selection" => set_str(&mut config.theme.selection, value)?,
                    "theme.current_line" => set_str(&mut config.theme.current_line, value)?,
                    "theme.cursor" => set_str(&mut config.theme.cursor, value)?,
                    "theme.matching_bracket" => set_str(&mut config.theme.matching_bracket, value)?,
                    "theme.line_number" => set_str(&mut config.theme.line_number, value)?,
                    "theme.button_bg" => set_str(&mut config.theme.button_bg, value)?,
                    "theme.hover_bg" => set_str(&mut config.theme.hover_bg, value)?,
                    "theme.input_bg" => set_str(&mut config.theme.input_bg, value)?,
                    "theme.input_border" => set_str(&mut config.theme.input_border, value)?,
                    "theme.scrollbar_thumb" => set_str(&mut config.theme.scrollbar_thumb, value)?,
                    "theme.success" => set_str(&mut config.theme.success, value)?,
                    "theme.warning" => set_str(&mut config.theme.warning, value)?,
                    "theme.error" => set_str(&mut config.theme.error, value)?,
                    "theme.syntax_keyword" => set_str(&mut config.theme.syntax_keyword, value)?,
                    "theme.syntax_string" => set_str(&mut config.theme.syntax_string, value)?,
                    "theme.syntax_comment" => set_str(&mut config.theme.syntax_comment, value)?,
                    "theme.syntax_number" => set_str(&mut config.theme.syntax_number, value)?,
                    "theme.syntax_type" => set_str(&mut config.theme.syntax_type, value)?,
                    "theme.syntax_function" => set_str(&mut config.theme.syntax_function, value)?,
                    "theme.syntax_macro" => set_str(&mut config.theme.syntax_macro, value)?,
                    "theme.syntax_attribute" => set_str(&mut config.theme.syntax_attribute, value)?,
                    "theme.syntax_lifetime" => set_str(&mut config.theme.syntax_lifetime, value)?,
                    "theme.syntax_operator" => set_str(&mut config.theme.syntax_operator, value)?,
                    "theme.syntax_punctuation" => set_str(&mut config.theme.syntax_punctuation, value)?,
                    _ => {}
                }
                drop(config);
                config_dirty.store(true, Ordering::Relaxed);
                Ok(())
            }
        })?;

        let config_api = self.lua.create_table()?;
        config_api.set("get", config_get)?;
        config_api.set("set", config_set)?;

        globals.set("config_api", config_api)?;

        Ok(())
    }
}
