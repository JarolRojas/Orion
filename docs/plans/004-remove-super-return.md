# Plan 004 — Remove Super+Return Terminal Keybind

## Goal
Remove the `SUPER + Return` terminal keybind from `hypr/hyprland.lua` so only `SUPER + T` launches the terminal.

## Exact Files
- `hypr/hyprland.lua` — delete line 117 (`hl.bind(mainMod .. " + Return", hl.dsp.exec_cmd(terminal_launcher()))`).

## Constraints
- Leave all other keybinds and native Lua API calls untouched.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, create a new Conventional Commit (`chore(hyprland): remove Super+Return terminal binding`), never amend or push.
