# Plan 016 — Build & Install Orion Rust Binary and Styles in `install.sh`

## Goal
Extend `install.sh` to install Rust (`rustup` if `cargo` is missing, configuring `rustup default stable` if needed), build `target/release/orion`, install `~/.local/bin/orion` and `~/.local/share/orion/assets/styles/*.css`, and remove them cleanly on `--uninstall`.

## Exact Files
- `install.sh` — add `build_and_install_orion()` and clean removal in `uninstall()`.

## Contracts & Behavior
- Add paths at top of `install.sh`:
  - `BIN_DIR="$HOME/.local/bin"`
  - `ORION_BIN="$BIN_DIR/orion"`
  - `DATA_DIR="$HOME/.local/share/orion"`
  - `STYLES_DEST="$DATA_DIR/assets/styles"`
- In `install_dependencies()`:
  - Add `pkgconf` (if not present) and `rustup` only when `cargo` is not already in `PATH` (or add `rustup` to `packages` only if `! command -v cargo >/dev/null 2>&1`).
- Add `build_and_install_orion()` called after `link_configuration`:
  - If `[[ ! -f "$REPO_DIR/Cargo.toml" ]]`, return cleanly.
  - If `command -v rustup >/dev/null 2>&1` and `! cargo --version >/dev/null 2>&1`: run `rustup default stable`.
  - Run `(cd "$REPO_DIR" && cargo build --release)` with a bilingual `msg_info` before and `msg_ok` after.
  - `install -Dm755 "$REPO_DIR/target/release/orion" "$ORION_BIN"`.
  - Copy `$REPO_DIR/assets/styles/*.css` into `$STYLES_DEST` (`mkdir -p -- "$STYLES_DEST"` + `cp -f -- "$REPO_DIR"/assets/styles/*.css "$STYLES_DEST/"`).
  - If `$BIN_DIR` is not in `:$PATH:`, print a friendly bilingual `msg_warn` reminding the user to add `~/.local/bin` to `PATH`.
- In `uninstall()`:
  - Remove `$ORION_BIN` (`rm -f -- "$ORION_BIN"`) and `$STYLES_DEST` (`rm -rf -- "$DATA_DIR"`) cleanly if they exist.

## Constraints
- `set -euo pipefail`, zero emojis, bilingual `en` (default) / `es`, keep `755` permissions.
- Do NOT run `sudo` or `cargo build --release` against host `$HOME` during verification.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, commit `feat(installer): build and install orion binary and CSS styles`, never push.
