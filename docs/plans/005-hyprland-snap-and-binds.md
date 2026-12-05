# Plan 005 — Floating Window Snap Chords & Updated Keybinds

## Goal
Add native Hyprland Lua floating window snapping with simultaneous 3-key corner chords (`Super+Arrows` in `hypr/orion_snap.lua`), add `Super+Ctrl+Left/Right` (+ `Shift`) unlimited workspace navigation, and update Orion shortcuts (`Super+C` island, `Super+I` settings).

## Exact Files
- `hypr/orion_snap.lua` — create native Lua floating snap module with held-arrow chord tracking and per-window saved geometry.
- `hypr/hyprland.lua` — wire `orion_snap.setup(mainMod, vars)`, add `Super+Ctrl+Left/Right` (+ `Shift`) workspace binds, and update Orion binds (`Super+C`, `Super+I`).

## Contracts & Behavior
- `hypr/orion_snap.lua`:
  - Export `M.setup(mainMod, vars)` registering press + `{ release = true, ignore_mods = true }` binds for `Left`, `Right`, `Up`, `Down`.
  - Track `held = { left = false, right = false, up = false, down = false }` and `saved = {}` (by `win.address`).
  - On press: set `held[dir] = true`; get `win = hl.get_active_window()`. If `not win`, return. If `not win.floating`, run `hl.dispatch(hl.dsp.window.move({ direction = dir }))` and return.
  - Usable area from `win.monitor or hl.get_active_monitor()`: handle `mon.scale`, `mon.transform` (swap w/h if 1,3,5,7), `mon.reserved` (`[1..4]` or `.left/.top/.right/.bottom`), `vars.gaps_out`, `vars.gaps_in`.
  - Simultaneous 3-key chords (any order): `left+up` -> top-left quarter, `right+up` -> top-right quarter, `left+down` -> bottom-left quarter, `right+down` -> bottom-right quarter.
  - Single-key floating actions: `up` -> maximize usable area; `left` -> left 50% full height; `right` -> right 50% full height; `down` -> if `saved[win.address]` exists, restore saved `{ x, y, w, h }` and clear `saved[win.address]`, else `hl.dispatch(hl.dsp.window.center())`.
  - Before snapping, if `not saved[win.address]`, store `{ x, y, w, h }` from `win.at` and `win.size` (supporting `[1]/[2]` or `.x/.y`). Apply geometry with `hl.dispatch(hl.dsp.window.resize({ x = w, y = h, relative = false }))` and `hl.dispatch(hl.dsp.window.move({ x = px, y = py, relative = false }))`.
  - On release: set `held[dir] = false`.
- `hypr/hyprland.lua`:
  - Replace the 4 `Super+Left/Right/Up/Down` binds with `require("orion_snap").setup(mainMod, vars)`.
  - Add `SUPER+CTRL+Left` (`hl.dsp.focus({ workspace = "r-1" })`), `SUPER+CTRL+Right` (`hl.dsp.focus({ workspace = "r+1" })`), `SUPER+CTRL+SHIFT+Left` (`hl.dsp.window.move({ workspace = "r-1" })`), `SUPER+CTRL+SHIFT+Right` (`hl.dsp.window.move({ workspace = "r+1" })`). Do NOT add mouse wheel workspace binds.
  - Change Orion binds: keep `SUPER + Space` (`orion launcher`), change `SUPER + D` -> `SUPER + C` (`orion toggle`), change `SUPER + comma` -> `SUPER + I` (`orion settings`).

## Constraints
- Native Hyprland Lua API only; zero legacy `.conf` syntax; no `hyprctl` shelling out.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, commit with `feat(hyprland): add floating snap chords and updated keybinds`, never amend or push.
