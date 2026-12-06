# Plan 055: Fix Invalid `workspace.focused` Event Name in `hypr/orion_expose.lua`

## Goal
Fix Hyprland 0.57.2 config load error on `hypr/orion_expose.lua:308` by replacing invalid event `"workspace.focused"` with the real Hyprland Lua event `"workspace.active"`.

## Exact Files
- Edit `hypr/orion_expose.lua` (line 308)

## Contracts & Signatures
- Change `hl.on("workspace.focused", function()` to `hl.on("workspace.active", function()` (verified in `/usr/share/hypr/stubs/hl.meta.lua` line 36).

## Constraints
- Run `luac -p hypr/orion_expose.lua hypr/hyprland.lua` and `./tools/check-gates.sh`.
- Commit cleanly on `feat/window-expose` (Conventional Commit, no amend, no push).
