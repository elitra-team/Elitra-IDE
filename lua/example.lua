-- Example Elitra IDE Lua plugin
-- Loaded automatically from lua/ directory

print("Elitra IDE initialized!")

-- Read current config
local font_size = config_api.get("editor.font_size")
local accent = config_api.get("theme.accent")
print("Font size: " .. font_size)
print("Accent: " .. accent)

-- Modify config at runtime
config_api.set("editor.font_size", 16)
config_api.set("theme.accent", "#f38ba8")

-- Register a keybinding
elitra.ui.msg("Lua scripting ready")

-- You can access editor API here
-- elitra.buffer.open("path/to/file")
