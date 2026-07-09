use mlua::{Lua, Result, Table};

use elitra_core::Buffer;

pub fn create_editor_api(lua: &Lua) -> Result<Table> {
    let api = lua.create_table()?;

    let buffer_funcs = lua.create_table()?;
    buffer_funcs.set(
        "open",
        lua.create_function(|_, path: String| {
            let path = std::path::PathBuf::from(&path);
            match Buffer::from_path(path) {
                Ok(_buf) => Ok(format!("Opened buffer")),
                Err(e) => Err(mlua::Error::runtime(format!("Failed to open: {e}"))),
            }
        })?,
    )?;

    api.set("buffer", buffer_funcs)?;

    let ui_funcs = lua.create_table()?;
    ui_funcs.set(
        "msg",
        lua.create_function(|_, msg: String| {
            println!("[Lua] {msg}");
            Ok(())
        })?,
    )?;

    api.set("ui", ui_funcs)?;

    Ok(api)
}
