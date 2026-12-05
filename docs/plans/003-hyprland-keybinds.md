# Plan 003 — Update Hyprland Close & Terminal Keybinds

## Goal
Update `hypr/hyprland.lua` keybinds so `SUPER + Q` closes the active window and `SUPER + T` (plus `SUPER + Return`) opens the terminal.

## Exact Files
- `hypr/hyprland.lua` — edit keybind lines 116–118.

## Contracts & Behavior
- Replace:
  - `hl.bind(mainMod .. " + Q", hl.dsp.exec_cmd(terminal_launcher()))`
  - `hl.bind(mainMod .. " + Return", hl.dsp.exec_cmd(terminal_launcher()))`
  - `hl.bind(mainMod .. " + C", hl.dsp.window.close())`
- With:
  - `hl.bind(mainMod .. " + T", hl.dsp.exec_cmd(terminal_launcher()))`
  - `hl.bind(mainMod .. " + Return", hl.dsp.exec_cmd(terminal_launcher()))`
  - `hl.bind(mainMod .. " + Q", hl.dsp.window.close())`

## Constraints
- Keep native Hyprland Lua API and all other bindings untouched.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, create a new Conventional Commit (`chore(hyprland): bind Super+Q to close window and Super+T to terminal`), never amend or push.
