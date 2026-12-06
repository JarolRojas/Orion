# Plan 024 — Floating-Only macOS `hyprbars` Titlebars, Terminal Glass & Left-Side GTK Buttons

## Goal
Add macOS-style left-aligned traffic-light titlebars (`hyprbars`) ONLY on floating windows (hidden on tiled windows), restore translucent glass opacity specifically for terminals (Ghostty, Kitty, Alacritty, Foot, WezTerm), and configure GTK left-side buttons + `hyprbars` plugin setup in `install.sh`.

## Exact Files
- `hypr/hyprland.lua` — add `orion-terminal-glass`, `orion-no-bar-tiled`, `plugin.hyprbars` config, guarded macOS traffic-light buttons, and `hyprpm reload -n` autostart.
- `install.sh` — add `cmake meson cpio` build deps, `configure_gtk_buttons()` for GTK3/GTK4 left-side macOS buttons, and guarded `setup_hyprbars()` via `hyprpm`.

## Contracts & Behavior
- `hypr/hyprland.lua`:
  - Add `orion-terminal-glass` window rule: `match = { class = "^(com\\.mitchellh\\.ghostty|kitty|Alacritty|foot|org\\.wezfurlong\\.wezterm)$" }`, `opacity = "0.86 override 0.80 override 1.0 override"`.
  - Add `orion-no-bar-tiled` window rule: `match = { float = false }`, `["hyprbars:no_bar"] = true`.
  - Inside `hl.config({ ... })`: add `plugin = { hyprbars = { bar_height = 28, bar_color = "rgba(181c26dd)", col = { text = "rgba(f5f7faff)" }, bar_text_size = 11, bar_text_font = "Inter", bar_text_align = "center", bar_buttons_alignment = "left", bar_button_padding = 8, bar_padding = 12, bar_precedence_over_border = true, bar_part_of_window = true, on_double_click = "hyprctl dispatch fullscreen 1" } }`.
  - Add guarded macOS traffic-light buttons (red close, yellow minimize to `special:hidden`, green maximize):
    ```lua
    if hl.plugin and hl.plugin.hyprbars and hl.plugin.hyprbars.add_button then
        pcall(hl.plugin.hyprbars.add_button, "rgb(ff5f57)", 12, "", "hyprctl dispatch killactive")
        pcall(hl.plugin.hyprbars.add_button, "rgb(febc2e)", 12, "", "hyprctl dispatch movetoworkspacesilent special:hidden")
        pcall(hl.plugin.hyprbars.add_button, "rgb(28c840)", 12, "", "hyprctl dispatch fullscreen 1")
    end
    ```
  - Inside `hl.on("hyprland.start", ...)`: add `hl.exec_cmd("command -v hyprpm >/dev/null 2>&1 && hyprpm reload -n")`.
- `install.sh`:
  - Add `cmake meson cpio` to `packages` in `install_dependencies()`.
  - Add `configure_gtk_buttons()`: for `~/.config/gtk-3.0/settings.ini` and `~/.config/gtk-4.0/settings.ini`, ensure `[Settings]` contains `gtk-decoration-layout=close,minimize,maximize:` without clobbering existing keys; also run `gsettings set org.gnome.desktop.wm.preferences button-layout 'close,minimize,maximize:' 2>/dev/null || true` if `gsettings` exists.
  - Add `setup_hyprbars()`: if `command -v hyprpm >/dev/null 2>&1`, run `hyprpm update`, add `https://github.com/hyprwm/hyprland-plugins` if `hyprbars` is not already in `hyprpm list`, run `hyprpm enable hyprbars`, and `hyprpm reload -n || true` — wrap safely so failures emit a bilingual `msg_warn` instead of aborting `install.sh`. Call both helpers during install/update.

## Constraints
- Native Hyprland 0.57.2 Lua API only; zero emojis; `set -euo pipefail`, bilingual `en`/`es`.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, stage `hypr/hyprland.lua` and `install.sh`, commit `feat(hyprland): add floating-only macOS hyprbars and terminal glass opacity`, never push.
