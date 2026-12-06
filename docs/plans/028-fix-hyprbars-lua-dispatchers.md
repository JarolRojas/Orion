# Plan 028 — Fix `hyprbars` Button & Double-Click Actions to Use Hyprland Lua Dispatchers

## Goal
Fix `hyprbars` button clicks and double-click in `hypr/hyprland.lua` by passing Hyprland 0.57.2 Lua dispatcher expressions to `hyprctl dispatch` instead of legacy `.conf` dispatcher names (`killactive`, `fullscreen 1`, `movetoworkspacesilent`).

## Exact Files
- `hypr/hyprland.lua` — update `plugin.hyprbars.on_double_click` and the 3 `add_button` `action` strings.

## Contracts & Behavior
- `on_double_click = "hyprctl dispatch 'hl.dsp.window.fullscreen(1)'"`
- Red close button:
  - `action = "hyprctl dispatch 'hl.dsp.window.close()'"`
- Yellow minimize button (`special:hidden`):
  - `action = "hyprctl dispatch 'hl.dsp.window.move({ workspace = \"special:hidden\", follow = false })'"`
- Green maximize button:
  - `action = "hyprctl dispatch 'hl.dsp.window.fullscreen(1)'"`

## Constraints
- Keep all other config, colors, sizes, and keybinds untouched.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, commit `fix(hyprland): use Lua dispatchers in hyprbars button actions`, never push.
