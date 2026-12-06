# Plan 021 — Default Orion Wallpaper via `hyprpaper` 0.8

## Goal
Wire Orion's newly added minimalist default wallpaper (`assets/wallpapers/orion-default.jpg`) using `hyprpaper` 0.8 block syntax (`hypr/hyprpaper.conf`), autostart it cleanly in `hypr/hyprland.lua`, and install `hyprpaper` + wallpapers in `install.sh`.

## Exact Files
- `assets/wallpapers/orion-default.jpg` — already present; include in commit.
- `hypr/hyprpaper.conf` — create `hyprpaper` 0.8 config using `wallpaper { ... }` block syntax (NO legacy `preload =` syntax).
- `hypr/hyprland.lua` — start `hyprpaper` (if installed) and `$HOME/.local/bin/orion || orion` inside `hl.on("hyprland.start", ...)`.
- `install.sh` — add `hyprpaper` to `packages` in `install_dependencies()`, copy `assets/wallpapers/*` to `~/.local/share/orion/assets/wallpapers/` in `build_and_install_orion()` (or dedicated `install_assets()`).

## Contracts & Behavior
- `hypr/hyprpaper.conf`:
  ```ini
  splash = false

  wallpaper {
      monitor =
      path = ~/.local/share/orion/assets/wallpapers/orion-default.jpg
      fit_mode = cover
  }
  ```
- `hypr/hyprland.lua` (`hl.on("hyprland.start", ...)`):
  - Launch `hyprpaper` guarded: `hl.exec_cmd("command -v hyprpaper >/dev/null 2>&1 && ! pgrep -x hyprpaper >/dev/null 2>&1 && hyprpaper")`.
  - Keep `orion` autostart also checking `$HOME/.local/bin/orion` if not yet in Hyprland's `PATH`: `hl.exec_cmd("if [ -x \"$HOME/.local/bin/orion\" ]; then \"$HOME/.local/bin/orion\"; elif command -v orion >/dev/null 2>&1; then orion; fi")`.
- `install.sh`:
  - Add `WALLPAPERS_DEST="$DATA_DIR/assets/wallpapers"`.
  - Add `hyprpaper` to `packages` array in `install_dependencies()`.
  - Install wallpapers (`mkdir -p -- "$WALLPAPERS_DEST"` + `cp -f -- "$REPO_DIR"/assets/wallpapers/* "$WALLPAPERS_DEST/"` when directory exists) alongside styles (`DATA_DIR` is already cleaned on `--uninstall`).

## Constraints
- Native Hyprland 0.57.2 Lua API and `hyprpaper` 0.8 block syntax only; `set -euo pipefail`, zero emojis, bilingual `en`/`es`.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, stage `assets/wallpapers/orion-default.jpg`, `hypr/hyprpaper.conf`, `hypr/hyprland.lua`, `install.sh`, commit `feat(wallpaper): add minimalist default Orion wallpaper with hyprpaper`, never push.
