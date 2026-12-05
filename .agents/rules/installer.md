# Installer, Packaging & User-Friendly Distribution

## 1. Beginner-Proof & Idempotent `install.sh`
- Assume the target user may start from a **completely blank Arch Linux system** or a partially configured one.
- Install all required packages with `pacman -S --needed` so already-installed software is untouched and missing dependencies are installed cleanly.
- Enable and start required base services (e.g., NetworkManager, PipeWire, Bluetooth when hardware exists, polkit) if not already active.
- Keep the user's system **clean and efficient**: install only what Orion actually needs, avoid unnecessary bloat, and remove Orion artifacts cleanly on `--uninstall`.

## 2. Continuous Dependency Sync (Living Installer)
- `install.sh` is maintained **incrementally across all development**, never postponed until the end of the project.
- Whenever any task introduces a new Arch package, font, icon theme, CLI tool, or service dependency, `install.sh` (and `PKGBUILD` once present) must be updated to include it.

## 3. Safe Backup & Restore (`~/.config/hypr/`)
- Before applying Orion's Hyprland configuration, if `~/.config/hypr` already exists and is not Orion's symlink, create a timestamped backup (e.g., `~/.config/hypr.orion-backup-YYYYMMDD-HHMMSS`) and record its location.
- `./install.sh --uninstall` must cleanly remove Orion's installed files/symlinks and restore the user's previous `~/.config/hypr` backup.

## 4. Language & Swappable Defaults
- During installation, prompt the user to select their preferred UI language: **English (`en`, default)** or **Spanish (`es`)**, writing the choice to `~/.config/orion/settings.json`.
- Default terminal is **`ghostty`**, while the installer may offer alternatives.
- Users must be able to uninstall or replace Ghostty (or any other default app) without breaking Orion; keep app commands configurable with safe fallback detection.

## 5. Distribution Modes
- **GitHub direct:** `git clone` + `./install.sh` (supporting `--update` and `--uninstall`).
- **Arch native packaging:** Maintain an AUR-ready `PKGBUILD` so users can install and update Orion via `yay` / `pacman` just like any other system package.
