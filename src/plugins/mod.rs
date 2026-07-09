use std::collections::HashMap;

pub struct PluginHost {
    pub enabled: HashMap<String, bool>,
}

impl PluginHost {
    pub fn new() -> Self {
        Self {
            enabled: HashMap::new(),
        }
    }

    pub fn is_enabled(&self, name: &str) -> bool {
        self.enabled.get(name).copied().unwrap_or(true)
    }

    pub fn enable(&mut self, name: &str) {
        self.enabled.insert(name.to_string(), true);
    }

    pub fn disable(&mut self, name: &str) {
        self.enabled.insert(name.to_string(), false);
    }
}
