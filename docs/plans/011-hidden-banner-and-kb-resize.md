# Plan 011 — Hidden Drawer Subtle Text Banner & Keyboard Window Resize

## Goal
Show a subtle bilingual (`en`/`es`) native Hyprland text indicator while the `special:hidden` drawer is open (dismissed automatically when closed), and add `Super + Shift + Arrows` keyboard window resizing.

## Exact Files
- `hypr/orion_vars.lua` — add `language = "en"` default.
- `install.sh` — write `language = "$LANGUAGE"` into `~/.config/orion/hypr_vars.lua`.
- `hypr/hyprland.lua` — add subtle `hl.notification.create` / `:dismiss()` banner for `special:hidden` toggle, and add `SUPER + SHIFT + Left/Right/Up/Down` repeating resize binds.

## Contracts & Behavior
- `hypr/orion_vars.lua`: add `language = "en"` to `vars`.
- `install.sh`: in `write_preferences()`, write `language = "$LANGUAGE"` alongside `terminal` and `kb_layout` in `$HYPR_VARS_FILE`.
- `hypr/hyprland.lua`:
  - Keep a local `hidden_notice = nil`.
  - Replace `hl.bind(mainMod .. " + SHIFT + H", hl.dsp.workspace.toggle_special("hidden"))` with a Lua callback:
    - Check `local mon = hl.get_active_monitor()` and `local was_open = mon and mon.active_special_workspace and mon.active_special_workspace.name == "special:hidden"`.
    - Run `hl.dispatch(hl.dsp.workspace.toggle_special("hidden"))`.
    - If `hidden_notice and hidden_notice:is_alive()` then `hidden_notice:dismiss()` and `hidden_notice = nil`.
    - If `not was_open`: pick bilingual text (`vars.language == "es"` -> `"Ventanas ocultas  |  Super+H: restaurar  |  Super+Shift+H: cerrar"`, else `"Hidden windows  |  Super+H: restore  |  Super+Shift+H: close"`) and call `hidden_notice = hl.notification.create({ text = notice_text, timeout = 60000, color = "rgba(242832dd)", icon = -1, font_size = 13 })`.
  - Add repeating keyboard resize binds (`{ repeating = true }`):
    - `SUPER + SHIFT + Left` -> `hl.dsp.window.resize({ x = -40, y = 0, relative = true })`
    - `SUPER + SHIFT + Right` -> `hl.dsp.window.resize({ x = 40, y = 0, relative = true })`
    - `SUPER + SHIFT + Up` -> `hl.dsp.window.resize({ x = 0, y = -40, relative = true })`
    - `SUPER + SHIFT + Down` -> `hl.dsp.window.resize({ x = 0, y = 40, relative = true })`

## Constraints
- Native Hyprland 0.57.2 Lua API only; zero emojis; bilingual `en` (default) / `es`.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, commit with `feat(hyprland): add hidden drawer banner and Super+Shift+Arrows resize`, never amend or push.
