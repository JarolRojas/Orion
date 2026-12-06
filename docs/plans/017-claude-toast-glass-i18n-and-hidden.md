# Plan 017 (Claude Escalation) — Fix Toast Glassmorphism, Spanish Settings Path, Remove `thiserror`, & Hidden Drawer Orion Toast

## Original Task & Goal
1. Remove unused `thiserror` from `Cargo.toml` so `cargo build --release` compiles with 0 warnings.
2. Fix `orion` showing English `"Desktop 4"` instead of Spanish `"Escritorio 4"` when installed in Spanish.
3. Make the GTK4 Toast (`orion-osd`) genuinely macOS glassmorphism with NO opaque rectangular window backdrop behind it.
4. Replace the native Hyprland notification on `Super+Shift+H` (`special:hidden`) with an Orion Toast (`orion toast ...`).

## What Kimi Already Tried (Commits + Gaps)
- Commit `83bfb9c` (`[T-014]`): Kimi wrote `default_config_path()` returning `config.json` instead of `settings.json` (while `install.sh` writes `~/.config/orion/settings.json`), and left `thiserror = "2"` unused in `Cargo.toml`.
- Commit `d619da6` (`[T-014]`): Kimi styled `.orion-osd-window { background-color: transparent; }` without overriding GTK4's `window.background` specificity, used opaque `0.86` alpha for `@orion_surface_elevated`, and added a clipped `box-shadow` on `.orion-osd-pill`.
- Commit `51744e6` (`[T-013]`): Used `hl.notification.create` for `special:hidden` before `orion toast` existed.

## User's Latest Explanation
- "mejor quitalo [thiserror] y ya se añadira en un futuro"
- "ya probe el toast y se ve bien en funcionamiento pero el diseño no me convence, quiero que sea mas glassmorphism, sin ese fondo que tiene"
- "se supone que lo tengo instalado en español y aparece Desktop y no escritorio"
- "cambia ese mensaje que pusiste para el cajon oculto y ponlo como toast"

## Exact Files & Required Fixes
1. `Cargo.toml`: remove `thiserror = "2"`.
2. `src/core/settings.rs` (and `tests/core_tests.rs` if it checks filename):
   - Change `default_config_path()` line 68 from `.join("config.json")` to `.join("settings.json")`.
   - Change default `terminal` from `"foot"` to `"ghostty"`.
   - Add a test in `tests/core_tests.rs` confirming `default_config_path()` ends with `orion/settings.json`.
3. `assets/styles/tokens.css` & `assets/styles/osd.css`:
   - In `tokens.css`: make glass tokens genuinely translucent for Hyprland Kawase blur (`@orion_surface rgba(20, 23, 31, 0.44);`, `@orion_surface_elevated rgba(24, 28, 38, 0.48);`, `@orion_border rgba(255, 255, 255, 0.16);`).
   - In `osd.css` (ZERO literal colors — `@orion_*` tokens only):
     - Override GTK4 default window background cleanly: `window.orion-osd-window, window.orion-osd-window.background { background-color: transparent; background-image: none; box-shadow: none; }`.
     - Style `.orion-osd-pill` as a sleek frosted macOS glass pill (`background-color: @orion_surface_elevated; border: 1px solid @orion_border; border-radius: 999px; padding: 10px 18px; box-shadow: none;`).
     - Keep `.orion-osd-icon` and `.orion-osd-label` clean with `"Inter", sans-serif`.
4. `hypr/hyprland.lua`:
   - In `SUPER + SHIFT + H`: remove `hidden_notice` and `hl.notification.create(...)`; when opening `special:hidden` (`not was_open`), invoke Orion Toast via `hl.exec_cmd(...)` using `orion` or `$HOME/.local/bin/orion` (bilingual: `"Ventanas ocultas"` / `"Hidden windows"`).

## Constraints
- Max 210 lines per `.rs` file; zero `.unwrap()`/`.expect()`/`panic!()` in `src/`; zero literal colors in `osd.css`; zero emojis.
- Follow `CLAUDE.md` finish protocol: `cargo fmt`, `./tools/check-gates.sh`, commit `fix(osd): true glassmorphism toast, settings.json path, and hidden drawer toast`, never push.
