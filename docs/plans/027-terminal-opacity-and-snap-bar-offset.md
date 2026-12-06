# Plan 027 — Slightly Higher Terminal Opacity & `hyprbars` Titlebar Offset in Floating Snap

## Goal
Make terminals slightly more opaque (`0.93` active / `0.89` inactive) for better readability, and account for `hyprbars` `bar_height` (`28px`) in `hypr/orion_snap.lua` so snapped/maximized floating windows never cut off the titlebar at the top edge.

## Exact Files
- `hypr/orion_vars.lua` — add `bar_height = 28`.
- `hypr/hyprland.lua` — use `bar_height = vars.bar_height` in `plugin.hyprbars` and raise `orion-terminal-glass` opacity to `"0.93 override 0.89 override 1.0 override"`.
- `hypr/orion_snap.lua` — offset floating snap `y` down by `bar_h` and shrink `h` by `bar_h` when `hl.plugin and hl.plugin.hyprbars` is active.

## Contracts & Behavior
- `hypr/orion_vars.lua`: add `bar_height = 28` to `vars`.
- `hypr/hyprland.lua`:
  - `plugin.hyprbars.bar_height = vars.bar_height`.
  - `orion-terminal-glass`: `opacity = "0.93 override 0.89 override 1.0 override"`.
- `hypr/orion_snap.lua`:
  - Compute `local bar_h = (hl.plugin and hl.plugin.hyprbars) and (vars.bar_height or 28) or 0` (pass `bar_h` into `usable_area(mon, gaps_out, bar_h)`).
  - In `usable_area(mon, gaps_out, bar_h)`:
    - `y = (mon.y or 0) + top + gaps_out + bar_h`
    - `h = height - top - bottom - (2 * gaps_out) - bar_h`
  - Keep `x`, `w`, tiled mode, and `Super+Down` restore/center untouched.

## Constraints
- Native Hyprland 0.57.2 Lua API only.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, commit `fix(hyprland): raise terminal opacity and offset floating snap for hyprbars`, never push.
