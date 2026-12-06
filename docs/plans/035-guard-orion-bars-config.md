# Plan 035 — Guard `plugin.hyprbars` Config & Auto-Load `orion-bars.so` Safely

## Goal
Prevent `unknown config key plugin.hyprbars.*` errors when `orion-bars.so` is not yet loaded (e.g. fresh boot or after `hyprctl plugin unload`), while automatically loading `orion-bars.so` on startup and reloading once.

## Exact Files
- `hypr/hyprland.lua` — guard `plugin.hyprbars` config + `orion-no-bar-tiled` rule behind `if hl.plugin and hl.plugin.hyprbars then`, and auto-load `orion-bars.so` in `hl.on("hyprland.start", ...)` if not yet loaded.

## Contracts & Behavior
- Keep the `orion_bars_path` check + `pcall(hl.plugin.load, orion_bars_path)` near top.
- Move the `plugin = { hyprbars = { ... } }` block out of the main `hl.config({...})` into its own guarded `if hl.plugin and hl.plugin.hyprbars then hl.config({ plugin = { hyprbars = { ... } } }) ... end` block (together with the 4 `add_button` calls and the `orion-no-bar-tiled` `hl.window_rule`).
- Inside `hl.on("hyprland.start", function() ... end)`:
  - If `not (hl.plugin and hl.plugin.hyprbars)` and `orion_bars_path` exists, run:
    `hl.exec_cmd("hyprctl plugin load \"$HOME/.local/share/orion/plugins/orion-bars.so\" >/dev/null 2>&1 && hyprctl reload")`
    so on fresh boot `orion-bars.so` loads cleanly and applies all options + buttons with zero config errors.

## Constraints
- Native Hyprland 0.57.2 Lua API only; keep all buttons, hover colors, and keybinds identical.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, commit `fix(hyprland): guard hyprbars config until orion-bars plugin is loaded`, never push.
