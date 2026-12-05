# Plan 007 — 100% Monitor Scale, Sharp XWayland & Keyboard Layout

## Goal
Fix 125% auto-scaling and blurry XWayland apps (Spotify) by setting default monitor scale to `1` (100%) and enabling `xwayland.force_zero_scaling = true`, and add keyboard layout detection/prompting to `install.sh` persisted in `~/.config/orion/hypr_vars.lua`.

## Exact Files
- `hypr/orion_vars.lua` — add `monitor_scale = 1` default.
- `hypr/hyprland.lua` — use `scale = vars.monitor_scale` in `hl.monitor(...)` and add `xwayland = { force_zero_scaling = true }` in `hl.config(...)`.
- `install.sh` — detect/prompt `KB_LAYOUT` and write `kb_layout` into `~/.config/orion/hypr_vars.lua` (and initial `settings.json`).

## Contracts & Behavior
- `hypr/orion_vars.lua`: add `monitor_scale = 1` to `vars` table.
- `hypr/hyprland.lua`:
  - `hl.monitor({ output = "", mode = "preferred", position = "auto", scale = vars.monitor_scale })`
  - Inside `hl.config({ ... })`: add `xwayland = { force_zero_scaling = true }`.
- `install.sh`:
  - Add `KB_LAYOUT=""`. In `load_preferences()`, read `"kb_layout"` from `$SETTINGS_FILE` or `kb_layout = "..."` from `$HYPR_VARS_FILE` if present.
  - Add `detect_kb_layout()` helper: if `KB_LAYOUT` is empty, inspect `/etc/vconsole.conf` `KEYMAP=` (e.g. `es*` -> `es`, `la-latin1`|`latam*` -> `latam`, `us*` -> `us`, `de*` -> `de`, `fr*` -> `fr`, `pt*` -> `pt`, `it*` -> `it`, `uk`|`gb*` -> `gb`); if still empty, default to `es` when `LANGUAGE == "es"` else `us`.
  - In `prompt_preferences()`, after language & terminal, call `detect_kb_layout` and prompt bilingual keyboard layout (`Keyboard layout (e.g. us, es, latam)` / `Distribución de teclado (ej. es, us, latam)`), validating `^[a-zA-Z0-9,_-]+$`.
  - For `--non-interactive`, also ensure `detect_kb_layout` runs before `write_preferences`.
  - In `write_preferences()`, include `"kb_layout": "$KB_LAYOUT"` when creating `$SETTINGS_FILE` and write both `terminal` and `kb_layout` into `$HYPR_VARS_FILE`.

## Constraints
- Native Hyprland Lua API only; `set -euo pipefail`, zero emojis, bilingual `en`/`es`.
- Do NOT run `sudo` during verification.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, commit with `fix(hyprland): set 100% scale, sharp XWayland, and kb_layout setup`, never amend or push.
