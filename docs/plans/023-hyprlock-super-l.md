# Plan 023 — Minimalist Lock Screen (`hyprlock`) & `Super + L` Keybind

## Goal
Add a clean macOS-inspired `hyprlock` lock screen (`hypr/hyprlock.conf`) using Orion's default wallpaper and `Inter` font, bind `SUPER + L` to lock the session in `hypr/hyprland.lua`, and include `hyprlock` in `install.sh`.

## Exact Files
- `hypr/hyprlock.conf` — create minimalist glassmorphism `hyprlock` config (`general`, `background`, `label` for `$TIME`, `input-field` pill).
- `hypr/hyprland.lua` — bind `SUPER + L` to run `hyprlock` (guarded against double launch via `! pgrep -x hyprlock && hyprlock`).
- `install.sh` — add `hyprlock` to `packages` array in `install_dependencies()`.

## Contracts & Behavior
- `hypr/hyprlock.conf`:
  - `general { hide_cursor = true; ignore_empty_input = true }`
  - `background`: `monitor =`, `path = ~/.local/share/orion/assets/wallpapers/orion-default.jpg`, `blur_passes = 3`, `blur_size = 8`, `brightness = 0.72`.
  - `label` (clock): `monitor =`, `text = $TIME`, `font_size = 76`, `font_family = Inter`, `color = rgba(245, 247, 250, 0.95)`, `position = 0, 140`, `halign = center`, `valign = center`.
  - `input-field`: `monitor =`, `size = 260, 44`, `outline_thickness = 1`, `dots_size = 0.26`, `dots_spacing = 0.25`, `dots_center = true`, `outer_color = rgba(255, 255, 255, 0.28)`, `inner_color = rgba(20, 24, 34, 0.50)`, `font_color = rgb(245, 247, 250)`, `fade_on_empty = false`, `placeholder_text = `, `rounding = 22`, `check_color = rgba(138, 162, 255, 0.85)`, `fail_color = rgba(224, 108, 117, 0.85)`, `position = 0, -40`, `halign = center`, `valign = center`.
- `hypr/hyprland.lua`:
  - Add `hl.bind(mainMod .. " + L", hl.dsp.exec_cmd("command -v hyprlock >/dev/null 2>&1 && ! pgrep -x hyprlock >/dev/null 2>&1 && hyprlock"))`.
- `install.sh`:
  - Add `hyprlock` right after `hyprpaper` in `packages`.

## Constraints
- Native Hyprland 0.57.2 Lua API only; zero emojis; `set -euo pipefail`.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, stage `hypr/hyprlock.conf`, `hypr/hyprland.lua`, `install.sh`, commit `feat(lock): add minimalist hyprlock config and Super+L keybind`, never push.
