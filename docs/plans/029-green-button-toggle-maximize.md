# Plan 029 — Green Button & Titlebar Double-Click Toggle Floating Maximize

## Goal
Make the green `hyprbars` button and titlebar double-click maximize/restore floating windows using Orion's own `orion_snap` logic (keeping the titlebar and macOS buttons visible, identical to `Super+Up` / `Super+Down` toggle) instead of entering fullscreen.

## Exact Files
- `hypr/orion_snap.lua` — export `M.toggle_maximize(vars)` that toggles between full usable area (respecting `bar_height` and `gaps_out`) and saved pre-maximize geometry for floating windows (falling back to `fullscreen(1)` if tiled).
- `hypr/hyprland.lua` — expose global `_G.orion_toggle_maximize` calling `orion_snap.toggle_maximize(vars)`, and point `plugin.hyprbars.on_double_click` and the green `add_button` `action` to `"hyprctl dispatch 'orion_toggle_maximize'"`.

## Contracts & Behavior
- `hypr/orion_snap.lua`:
  - Add `function M.toggle_maximize(vars)`:
    - `local win = hl.get_active_window(); if not win then return end`
    - If `not win.floating`, run `hl.dispatch(hl.dsp.window.fullscreen(1))` and return.
    - If `saved[win.address]` exists: restore `{ previous.x, previous.y, previous.w, previous.h }` via `apply_geometry` and set `saved[win.address] = nil`.
    - Otherwise: compute `usable_area(mon, vars.gaps_out or 0, bar_h)`, call `save_geometry(win)`, and call `apply_geometry(area.x, area.y, area.w, area.h)`.
- `hypr/hyprland.lua`:
  - Require `local snap = require("orion_snap")` near the top, define `_G.orion_toggle_maximize = function() snap.toggle_maximize(vars) end`, and reuse `snap.setup(mainMod, vars)`.
  - Update `on_double_click = "hyprctl dispatch 'orion_toggle_maximize'"`.
  - Update the green button `action = "hyprctl dispatch 'orion_toggle_maximize'"`. (Pass the Lua function name without `()` because `hyprctl dispatch` evaluates `return hl.dispatch(<expr>)` which expects a dispatcher or Lua function.)

## Constraints
- Native Hyprland 0.57.2 Lua API only; preserve all other buttons and keybinds.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, commit `feat(hyprland): toggle floating maximize on green button and double-click`, never push.
