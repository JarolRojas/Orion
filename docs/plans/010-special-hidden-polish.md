# Plan 010 — Subtle Visual Cue for Hidden Drawer & Stay-in-Drawer Unhide

## Goal
Add a subtle macOS-style backdrop dim/blur when viewing the `special:hidden` drawer so the user always knows they are inside it, and keep focus inside `special:hidden` when unhiding a window with `Super+H`.

## Exact Files
- `hypr/hyprland.lua` — edit `decoration` block and `SUPER + H` callback.

## Contracts & Behavior
- In `hl.config({ decoration = { ... } })`:
  - Add `dim_special = 0.35` (subtly dims the underlying desktop while `special:hidden` is open).
  - Inside `blur = { ... }`, add `special = true` (softly blurs the backdrop behind `special:hidden`).
- In the `SUPER + H` callback (unhide branch):
  - Change `hl.dispatch(hl.dsp.window.move({ workspace = ws.id }))`
  - To `hl.dispatch(hl.dsp.window.move({ workspace = ws.id, follow = false }))` so unhiding a window sends it back to the active workspace without closing/leaving the hidden drawer until the user presses `Super+Shift+H`.

## Constraints
- Native Hyprland 0.57.2 Lua API only; leave all other rules and keybinds untouched.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, commit with `feat(hyprland): dim special workspace backdrop and keep focus on unhide`, never amend or push.
