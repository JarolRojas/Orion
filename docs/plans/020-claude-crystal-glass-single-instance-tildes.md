# Plan 020 (Claude Escalation) — Pure Crystal Glass Toast, Single-Instance Orion Daemon, & Ghostty Dead-Keys (Tildes) Fix

## Original Task & Goal
1. Make the Orion Toast (`orion-osd`) genuinely clear frosted crystal glass (ZERO dark opaque background).
2. Prevent duplicate `orion` daemons from running simultaneously (root cause of old opaque toasts stacking on top of new ones).
3. Fix dead keys / Spanish accents (`á, é, í, ó, ú`) in Ghostty on Hyprland.

## Root Causes Diagnosed Live on Arch
1. **Duplicate `orion` daemons (`pgrep -af orion` showed PID `15730` + `17022`):** Starting a new `orion` overwrote `orion.sock` without stopping the previous daemon, leaving old instances alive on `.socket2.sock` drawing stale opaque toasts.
2. **Dark stacked glass CSS (`c660753`):** `osd.css` stacked `background-color: rgba(22,26,36,0.34)` AND `background-image: linear-gradient(..., rgba(20,24,34,0.32))` (= ~55% dark gray), `ui/mod.rs` used `STYLE_PROVIDER_PRIORITY_APPLICATION` instead of `STYLE_PROVIDER_PRIORITY_USER`, and `ignore_alpha = 0.15` exceeded light crystal alpha (`0.08`).
3. **Ghostty dead keys (`á, é, í, ó, ú`) on Hyprland:** GTK4 apps on standalone Hyprland without `ibus`/`fcitx5` drop dead keys unless `GTK_IM_MODULE=simple` is set.

## Exact Files & Required Fixes
1. `src/main.rs`:
   - At the start of `run_daemon(windowed)`: if `default_socket_path().exists()`, spawn a tiny short-lived current-thread tokio runtime to send `IpcCommand::Quit` to the existing daemon (ignoring errors if stale) and sleep `120ms` so the previous instance exits cleanly before starting the new daemon.
2. `src/ui/mod.rs`:
   - Replace `STYLE_PROVIDER_PRIORITY_APPLICATION` with `STYLE_PROVIDER_PRIORITY_USER` so Orion's transparent window CSS always overrides any system GTK theme.
3. `assets/styles/tokens.css` & `assets/styles/osd.css`:
   - In `tokens.css`: update crystal glass tokens to pure luminous frosted glass (zero dark mud):
     - `@define-color orion_glass_top rgba(255, 255, 255, 0.24);`
     - `@define-color orion_glass_bottom rgba(255, 255, 255, 0.08);`
     - `@define-color orion_border rgba(255, 255, 255, 0.36);`
     - `@define-color orion_glass_rim rgba(255, 255, 255, 0.50);`
     - `@define-color orion_text_shadow rgba(0, 0, 0, 0.65);`
   - In `osd.css` (ZERO literal colors — `@orion_*` tokens only):
     - In `.orion-osd-pill`: set `background-color: transparent;` (NO dark `@orion_surface_elevated` underneath!) and keep `background-image: linear-gradient(180deg, @orion_glass_top, @orion_glass_bottom);`, `border: 1px solid @orion_border;`, `box-shadow: inset 0 1px 1px @orion_glass_rim;`, `border-radius: 999px;`, `padding: 10px 22px;`.
4. `hypr/hyprland.lua`:
   - Add `hl.env("GTK_IM_MODULE", "simple")` alongside `XCURSOR_SIZE` / `HYPRCURSOR_SIZE`.
   - In `terminal_launcher()`: export `GTK_IM_MODULE="${GTK_IM_MODULE:-simple}"` before `exec "$terminal"` so newly opened Ghostty windows get working tildes immediately after `hyprctl reload` (without needing a full Hyprland restart).
   - In `hl.layer_rule` `orion-overlay-blur`: lower `ignore_alpha = 0.04` so all `0.08–0.24` crystal glass pixels receive full GPU blur while `0.0` transparent corners remain crisp.

## Constraints
- Max 210 lines per `.rs` file; zero `.unwrap()`/`.expect()`/`panic!()` in `src/`; zero literal colors in `osd.css`.
- Follow `CLAUDE.md` finish protocol: `cargo fmt`, `./tools/check-gates.sh`, commit `fix(osd): pure crystal glass toast, single-instance daemon, and Ghostty dead keys`, never push.
