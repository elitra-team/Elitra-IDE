use std::path::{Path, PathBuf};

use mlua::Result;

use crate::state::LuaState;

pub struct ScriptLoader {
    paths: Vec<PathBuf>,
}

impl ScriptLoader {
    pub fn new() -> Self {
        Self { paths: Vec::new() }
    }

    pub fn add_path(&mut self, path: PathBuf) {
        self.paths.push(path);
    }

    pub fn load_all(&self, state: &LuaState) -> Result<()> {
        for dir in &self.paths {
            if !dir.exists() {
                continue;
            }
            self.load_dir(state, dir)?;
        }
        Ok(())
    }

    pub fn load_dir(&self, state: &LuaState, dir: &Path) -> Result<()> {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().is_some_and(|e| e == "lua") {
                    state.exec_file(&path)?;
                }
            }
        }
        Ok(())
    }
}
