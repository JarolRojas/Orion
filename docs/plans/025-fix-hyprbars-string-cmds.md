# Plan 025 — Use String Commands for `hyprbars` C++ Plugin Callbacks

## Goal
Fix `on_double_click` and `hl.plugin.hyprbars.add_button` in `hypr/hyprland.lua` to pass string commands instead of Lua closures, since the `hyprbars` C++ plugin expects string commands.

## Exact Files
- `hypr/hyprland.lua` — update `plugin.hyprbars.on_double_click` and the 3 `hl.plugin.hyprbars.add_button` calls.

## Contracts & Behavior
- `on_double_click = "hyprctl dispatch fullscreen 1"`
- Buttons:
  - `pcall(hl.plugin.hyprbars.add_button, "rgb(ff5f57)", 12, "", "hyprctl dispatch killactive")`
  - `pcall(hl.plugin.hyprbars.add_button, "rgb(febc2e)", 12, "", "hyprctl dispatch movetoworkspacesilent special:hidden")`
  - `pcall(hl.plugin.hyprbars.add_button, "rgb(28c840)", 12, "", "hyprctl dispatch fullscreen 1")`

## Constraints
- Keep all other native Lua `hl.bind`/`hl.dsp.*` calls untouched; only the `hyprbars` plugin options/button actions use strings (required by the C++ plugin).
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, commit `fix(hyprland): pass command strings to hyprbars plugin actions`, never push.
