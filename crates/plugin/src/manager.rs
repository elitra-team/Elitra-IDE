use std::path::Path;

use elitra_core::Buffer;
use elitra_lua::LuaState;

use crate::PluginManifest;

use crate::registry::PluginRegistry;

pub struct PluginManager {
    pub registry: PluginRegistry,
    pub lua: LuaState,
}

impl PluginManager {
    pub fn new(lua: LuaState) -> Self {
        Self {
            registry: PluginRegistry::new(),
            lua,
        }
    }

    pub fn load_plugin(&mut self, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let manifest_path = path.join("plugin.toml");
        let manifest_content = std::fs::read_to_string(manifest_path)?;
        let manifest: PluginManifest = toml::from_str(&manifest_content)?;

        let entry_path = path.join(&manifest.entry);
        self.lua.exec_file(&entry_path)?;

        self.registry.register(manifest);
        Ok(())
    }

    pub fn load_plugins(&mut self, dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
        if !dir.exists() {
            return Ok(());
        }
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            if entry.path().is_dir() {
                self.load_plugin(&entry.path())?;
            }
        }
        Ok(())
    }

    pub fn buffer_open(&self, buffer: &Buffer) {
        // Notify plugins that a buffer was opened
        let _ = self.lua.exec(&format!(
            "if plugin_on_buffer_open then plugin_on_buffer_open({:?}) end",
            buffer.path.as_ref().map(|p| p.to_string_lossy())
        ));
    }
}
