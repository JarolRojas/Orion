# Plan 008 — Fix Blurry App Popups & Forced Window Opacity

## Goal
Fix the blurry light backdrop behind application menus (such as Spotify's File/Edit/Playback popups) by disabling `decoration.blur.popups` and setting normal window opacity to `1.0` in `hypr/hyprland.lua`.

## Exact Files
- `hypr/hyprland.lua` — update `decoration` block (lines 28–42).

## Contracts & Behavior
- In `hl.config({ decoration = { ... } })`:
  - Change `active_opacity = 0.97` -> `active_opacity = 1.0`.
  - Change `inactive_opacity = 0.94` -> `inactive_opacity = 1.0`.
  - Change `blur.popups = true` -> `blur.popups = false`.
- Keep `decoration.blur.enabled = true` and `hl.layer_rule` `orion-overlay-blur` intact so Orion's own floating overlays and translucent terminals still get Kawase blur.

## Constraints
- Native Hyprland Lua API only; do not change any other bindings or rules.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, commit with `fix(hyprland): disable popup blur and forced window opacity`, never amend or push.
