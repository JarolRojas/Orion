# Plan 053: Native Hyprland Lua Physical Window Exposé (`Super+Tab`)

## Goal
Implement a zero-overlay, zero-duplicate Hyprland 0.57.2 Lua Exposé (`hypr/orion_expose.lua`) that physically shrinks and arranges all real windows of the active workspace into a balanced GNOME-style proportional grid with native spring animations, and restores every window to its exact original geometry on `Escape`, `Super+Tab`, empty click, or window selection.

## Exact Files
- Create `hypr/orion_expose.lua`
- Edit `hypr/hyprland.lua` (require `orion_expose`, call `expose.setup(mainMod, vars)`, remove `orion expose` bind and `expose` from `orion-overlay-blur`)

## Contracts & Signatures
- `hypr/orion_expose.lua` returns module `M` with `M.setup(mainMod, vars)` and `M.toggle(vars)`:
  - Helper `pair(v)` reads `(v[1] or v.x or 0, v[2] or v.y or 0)`.
  - Usable area from `hl.get_active_monitor()` (handling `scale`, `transform` `1|3|5|7`, `reserved`, `margin_x = 40`, `margin_y = 32`, `gap = 20`) and `bar_h = (hl.plugin and hl.plugin.hyprbars) and (vars.bar_height or 28) or 0`.
  - **Proportional row-packing layout (`compute_layout(entries, area, gap, bar_h)`):**
    - Try row counts `1..=math.min(#entries, 4)` partitioning entries into width-balanced contiguous rows; each entry's visual size is `(w, h + bar_h)` (fallback `960x640` if `<=0`).
    - Find max uniform scale `s <= 0.85` fitting all rows in `area.w x area.h`; pick row count maximizing `s`.
    - Center each row horizontally and center the stack vertically; for each slot set client `x`, `y = slot_top + bar_h`, `w = max(160, floor(entry.w * s))`, `h = max(120, floor((entry.h + bar_h) * s) - bar_h)` so `orion-bars` titlebars never overlap!
  - **Enter (`enter(vars)`):**
    - Guard `ws = hl.get_active_workspace()`; abort if nil or `ws.special`.
    - Collect mapped windows from `hl.get_workspace_windows(ws.id)` sorted by `focus_history_id` ascending. Abort if `#wins == 0`.
    - Save `prev_active = (hl.get_active_window() or {}).address` and per window `{ addr, x, y, w, h, was_tiled = not win.floating, was_fullscreen = win.fullscreen or 0 }`.
    - For each window: if `was_fullscreen ~= 0` dispatch `hl.dsp.window.fullscreen_state({ internal = 0, client = 0, action = "set", window = sel })`; if `was_tiled` dispatch `hl.dsp.window.float({ action = "set", window = sel })` (or toggle after focusing if needed); then `hl.dsp.window.resize({ x = slot.w, y = slot.h, relative = false, window = sel })` + `hl.dsp.window.move({ x = slot.x, y = slot.y, relative = false, window = sel })`.
    - Set `active = true` and enter submap `hl.dispatch(hl.dsp.submap("orion-expose"))`.
  - **Exit (`exit_expose(chosen_addr)`):**
    - Reset submap immediately (`hl.dispatch(hl.dsp.submap("reset"))`), clear `active`/`state`.
    - For every saved entry still alive (`hl.get_window("address:" .. entry.addr)`): restore original `resize` + `move`; if `was_tiled` un-float; if `was_fullscreen ~= 0` restore `fullscreen_state`.
    - Focus `chosen_addr or prev_active` (if alive) via `hl.dsp.focus({ window = "address:" .. target })` + `hl.dsp.window.bring_to_top()`.
  - **Submap `"orion-expose"` (`hl.define_submap("orion-expose", function() ... end)`):**
    - `Escape` and `mainMod .. " + Tab"` -> `exit_expose(nil)`.
    - `Return` -> `exit_expose((hl.get_active_window() or {}).address)`.
    - `Left`/`Right`/`Up`/`Down` -> `hl.dsp.focus({ direction = ... })`.
    - `mouse:272` (`{ mouse = true }`) -> inspect `hl.get_cursor_pos()`: if inside a slot (`[slot.x, slot.x+slot.w]` x `[slot.y-bar_h, slot.y+slot.h]`) call `exit_expose(slot.addr)`, else `exit_expose(nil)`.
    - `Q` and `mainMod .. " + Q"` -> close active window (`hl.dsp.window.close()`), remove from saved entries, re-layout remaining windows (or `exit_expose(nil)` if none left).
  - Safety hook: `hl.on("workspace.focused", function() if active then exit_expose(nil) end end)`.
  - Global bind in `M.setup(mainMod, vars)`: `hl.bind(mainMod .. " + Tab", function() M.toggle(vars) end)`.

## Constraints
- Verify `luac -p hypr/orion_expose.lua hypr/hyprland.lua` and `./tools/check-gates.sh`.
- Commit cleanly on `feat/window-expose` (no amend, no push).
