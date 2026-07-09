use std::collections::HashMap;

use crate::manifest::PluginManifest;

pub struct PluginRegistry {
    plugins: HashMap<String, PluginManifest>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        Self {
            plugins: HashMap::new(),
        }
    }

    pub fn register(&mut self, manifest: PluginManifest) {
        self.plugins.insert(manifest.name.clone(), manifest);
    }

    pub fn get(&self, name: &str) -> Option<&PluginManifest> {
        self.plugins.get(name)
    }

    pub fn all(&self) -> Vec<&PluginManifest> {
        self.plugins.values().collect()
    }

    pub fn remove(&mut self, name: &str) {
        self.plugins.remove(name);
    }
}
