mod config;
mod plugins;

use std::path::Path;

use elitra_core::ElitraConfig;
use elitra_gui::ElitraApp;
use elitra_lua::api::create_editor_api;
use elitra_lua::{LuaState, ScriptLoader};
use elitra_plugin::PluginManager;

fn main() -> eframe::Result<()> {
    let mut lua = LuaState::new().expect("Failed to initialize Lua runtime");

    let app_config = ElitraConfig::load_from_lua(
        &ElitraConfig::config_paths().into_iter().find(|p| p.exists()).unwrap_or_default()
    );
    lua.set_config(app_config.clone());

    if let Ok(api) = create_editor_api(lua.lua()) {
        lua.lua().globals().set("elitra", api).ok();
    }

    lua.inject_config_api().ok();

    let mut loader = ScriptLoader::new();
    loader.add_path(Path::new("lua").to_path_buf());
    loader.add_path(Path::new("config").to_path_buf());
    loader.load_all(&lua).ok();

    let plugin_manager = PluginManager::new(lua);

    let mut app = ElitraApp::from_config(app_config);
    app.plugins = Some(plugin_manager);

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Elitra IDE")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([640.0, 400.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Elitra IDE",
        options,
        Box::new(|_cc| Ok(Box::new(app))),
    )
}
