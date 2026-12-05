# Plan 002 — Installer Terminal Colors & SDDM Display Manager

## Goal
Add clean TTY-aware ANSI colors to `install.sh` and automatically install/enable `sddm` when no other display manager is enabled on the system.

## Exact Files
- `install.sh` — edit to add colorized bilingual output helpers and safe `sddm` setup.

## Contracts & Behavior
- **TTY-aware colors:** Enable ANSI escape codes only when `[[ -t 1 && -z "${NO_COLOR:-}" ]]` (empty strings otherwise so piped/non-TTY output stays clean). Use clean palette: `C_RESET`, `C_BOLD`, `C_ACCENT` (`\033[1;36m`), `C_OK` (`\033[1;32m`), `C_WARN` (`\033[1;33m`), `C_ERR` (`\033[1;31m`), `C_DIM` (`\033[2m`).
- **Formatted bilingual helpers (zero emojis):**
  - `print_banner()` — clean ASCII/text header (`Orion Installer`) shown on install/update/uninstall.
  - `msg_info`, `msg_ok`, `msg_warn`, `msg_err` — prefix with `[orion]`, `[ok]`, `[warn]`, `[error]` in their respective colors, printing `$2` when `LANGUAGE == "es"` and `$1` otherwise.
  - Keep `die()` writing to stderr via `msg_err` and exiting 1.
- **Display Manager (`sddm`) setup:**
  - Add `has_active_display_manager()` checking `systemctl is-enabled --quiet "$svc" 2>/dev/null` for `display-manager.service`, `sddm.service`, `gdm.service`, `lightdm.service`, `greetd.service`, and `ly.service`.
  - In `install_dependencies()`: if `has_active_display_manager` returns false, add `sddm` to `packages`, then run `"${sudo_command[@]}" systemctl enable sddm.service` and log via `msg_ok` that SDDM is enabled for graphical login on next reboot.
  - If another display manager is already enabled, do NOT install or overwrite it; log via `msg_info` that the existing display manager was preserved.
- Preserve existing `--update`, `--uninstall`, `--non-interactive`, `--help`, backup/restore logic, and `755` permissions.

## Constraints
- Keep `set -euo pipefail`, zero emojis, and full bilingual `en` (default) / `es` output.
- Do NOT run `sudo` during verification.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, create a new Conventional Commit (`feat(installer): add ANSI colors and SDDM display manager setup`), never amend or push.

## Verification Required
- `bash -n install.sh` and `./install.sh --help` succeed cleanly.
- `./tools/check-gates.sh` exits 0.
