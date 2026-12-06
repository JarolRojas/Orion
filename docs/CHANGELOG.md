# Changelog

All notable user-facing changes to Orion are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added
- Three-zone floating window titlebar plugin (`plugins/orion-bars/`, compiled automatically in `install.sh` against `/usr/include/hyprland`): left macOS traffic lights | centered title | right subtle `···` button.
- Bilingual (`en` default / `es`) GTK4 crystal-glass Window Menu popover (`orion window-menu`, `Super+.`, or right `···` titlebar button) with Toggle Floating/Tiled, Snap Left/Right, Fullscreen, Pin, Center, Hide to `special:hidden`, Move workspace, and Close.
- Minimalist `hyprlock` lock screen (`hypr/hyprlock.conf`, `Super+L`) with blurred default wallpaper and `Inter` clock.
- Floating-only macOS-style window titlebars via `hyprbars` (left-side traffic lights: close, minimize to `special:hidden`, maximize; hidden on tiled windows), GTK3/GTK4 left-side button layout, and terminal-scoped translucent glass rule (`orion-terminal-glass`).
- Minimalist default Orion wallpaper (`assets/wallpapers/orion-default.jpg`) managed via `hyprpaper` 0.8 (`hypr/hyprpaper.conf`, autostart in `hypr/hyprland.lua`, automatic install & cleanup in `install.sh`).
- Orion Rust binary (`orion`) with unified GTK4 + `gtk4-layer-shell` macOS-glassmorphism Toast overlay (`orion-osd`), Unix socket IPC (`orion ping`, `orion toast <msg>`, `orion reload-css`, `orion quit`), bilingual `en`/`es` i18n, JSON settings with corrupt-file recovery, and live Hyprland workspace change toasts (`Desktop N` / `Escritorio N`).
- Automatic release build and installation of `~/.local/bin/orion` and `~/.local/share/orion/assets/styles/*.css` in `install.sh` (with clean removal on `--uninstall`).
- Native Hyprland 0.57.2 Lua configuration (`hypr/hyprland.lua`, `hypr/orion_vars.lua`, `hypr/orion_snap.lua`) with floating-first behavior, smart single-arrow floating snapping (`Super+Arrows`), keyboard window resizing (`Super+Shift+Arrows`), `special:hidden` drawer (`Super+H` / `Super+Shift+H`) with dimmed/blurred backdrop and subtle bilingual notice, unlimited workspace navigation (`Super+Ctrl+Left/Right`), XWayland popup anti-blur rules, Kawase overlay blur rules, swappable `ghostty` terminal fallback, and Orion IPC keybinds (`Super+Space`, `Super+C`, `Super+I`).
- Beginner-proof, bilingual (`en` default / `es`) Arch Linux installer (`install.sh`) with TTY-aware ANSI colors, `pacman -S --needed`, automatic `sddm` setup when no display manager is enabled, terminal picker (`ghostty` default), keyboard layout detection/picker (`kb_layout`), safe `~/.config/hypr` backup/restore, `--update`, and `--uninstall`.
- Installer & packaging rules (`.agents/rules/installer.md`): beginner-proof idempotent `install.sh` maintained continuously, safe `~/.config/hypr` backup/restore, swappable `ghostty` default terminal, and dual GitHub + AUR `PKGBUILD` distribution.
- Clean Phase 0 project foundation: Git workflow, `.gitignore`, `.claudeignore`, 3-tier AI rules and roles (`GEMINI.md`, `CLAUDE.md`, `.agents/rules/`, `.claude/rules/`), Antigravity skills (`.agents/skills/`, including `/claude`), 0-token gate scripts (`tools/check-lines.sh`, `tools/check-gates.sh`), automated 3-attempt `Kimi (kimi-k3.1-pro[1m]) -> Claude` coder router (`tools/run-coder.sh`), and living `docs/` (`DEVLOG.md`, `ai-trace.md`, `ROADMAP.md`, `architecture.md`, `plans/`).

### Changed
- Updated UI language rules across `.agents/rules/`, `CLAUDE.md`, and `.claude/rules/` to require bilingual English (`en`, default) and Spanish (`es`) translations for all visible UI text.
- Updated `docs/ROADMAP.md` to reflect a flexible, non-rigid capability tracker with continuous `install.sh` maintenance.
