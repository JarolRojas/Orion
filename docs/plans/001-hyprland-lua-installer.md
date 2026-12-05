# Plan 001 — Hyprland Native Lua Base & Living Arch Installer v1

## Goal
Create Orion's Hyprland 0.57.2 native Lua configuration (`hypr/hyprland.lua`, `hypr/orion_vars.lua`) and the initial beginner-proof, idempotent Arch Linux installer (`install.sh`) with `ghostty` as swappable default terminal, bilingual (`en`/`es`) install prompts, and safe `~/.config/hypr` backup/restore.

## Exact Files
- `hypr/orion_vars.lua` — create default variables table + safe `pcall(dofile, ...)` merge of `~/.config/orion/hypr_vars.lua`.
- `hypr/hyprland.lua` — create native Hyprland Lua config matching `/usr/share/hypr/hyprland.lua` and `/usr/share/hypr/stubs/hl.meta.lua` API.
- `install.sh` — create executable (`chmod +x`) Arch installer with `--update`, `--uninstall`, `--help`, and `bash -n` cleanliness.

## Contracts & Behavior
- `hypr/orion_vars.lua`: return table with `terminal = "ghostty"`, `kb_layout = "us"`, `gaps_in = 6`, `gaps_out = 14`, `rounding = 14`, `blur_size = 6`, `blur_passes = 3`, `border_size = 1`, `active_border = "rgba(d4d8e066)"`, `inactive_border = "rgba(7a808c33)"`; safely merge overrides from `os.getenv("HOME") .. "/.config/orion/hypr_vars.lua"`.
- `hypr/hyprland.lua`:
  - `require("orion_vars")`; `hl.monitor`, `hl.env`, `hl.config` (neutral glassmorphism rounding/blur/shadow, `misc.disable_hyprland_logo = true`, `misc.force_default_wallpaper = 0`), `hl.curve`, `hl.animation`.
  - Terminal helper: try `vars.terminal`, fallback to first available in `ghostty kitty alacritty foot wezterm xdg-terminal-exec` so removing `ghostty` never breaks keybinds.
  - Rules: `hl.window_rule` `orion-float-all` (`match = { class = ".*" }, float = true`), XWayland drag fix, and `hl.layer_rule` `orion-overlay-blur` (`match = { namespace = "^orion-(island|launcher|osd|notifications|popover).*$" }, blur = true, ignore_alpha = 0.25`) — NEVER blur `orion-bar`.
  - Binds (`mainMod = "SUPER"`): `SUPER+Q` / `SUPER+Return` terminal, `SUPER+C` `hl.dsp.window.close()`, `SUPER+V` `hl.dsp.window.float({ action = "toggle" })`, `SUPER+F` `hl.dsp.window.fullscreen(1)`, `ALT+Tab` `hl.dsp.window.cycle_next()`, `SUPER+Left/Right/Up/Down` snapping/focus, `SUPER+1..0` & `SUPER+SHIFT+1..0` workspaces, `SUPER+mouse:272/273` drag/resize, `XF86*` volume/brightness/media, and Orion IPC (`SUPER+Space` `orion launcher`, `SUPER+D` `orion toggle`, `SUPER+comma` `orion settings`).
  - `hl.on("hyprland.start", ...)` starts `orion` only if `command -v orion` succeeds.
- `install.sh`:
  - `set -euo pipefail`, zero emojis, `--help`, `--update`, `--uninstall`, `--non-interactive`.
  - Prompts language (`en` default / `es`) and terminal (`ghostty` default, alternatives `kitty`/`alacritty`/`foot`/`none`), writing `~/.config/orion/settings.json` (if missing) and `~/.config/orion/hypr_vars.lua`.
  - Installs base Arch deps with `sudo pacman -S --needed` (`hyprland gtk4 gtk4-layer-shell inter-font adwaita-icon-theme pipewire wireplumber networkmanager bluez bluez-utils playerctl brightnessctl polkit-gnome xdg-desktop-portal-hyprland wl-clipboard` + chosen terminal if not `none`).
  - Enables `NetworkManager` (and `bluetooth` if `/sys/class/bluetooth` exists) cleanly.
  - Backs up existing non-symlink `~/.config/hypr` to `~/.config/hypr.orion-backup-YYYYMMDD-HHMMSS`, records path in `~/.local/state/orion/hypr-backup-path`, symlinks repo `hypr/` to `~/.config/hypr`; `--uninstall` removes symlink and restores recorded backup.

## Constraints
- Native Hyprland Lua API only (no legacy `.conf` syntax).
- Do NOT run `sudo` or modify the host system during tests/verification.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, create a new Conventional Commit, never push.

## Verification Required
- `bash -n install.sh` and `./install.sh --help` succeed cleanly.
- `lua -e` or `luac -p hypr/orion_vars.lua hypr/hyprland.lua` (if `lua`/`luac` installed) passes syntax check.
- `./tools/check-gates.sh` exits 0.
