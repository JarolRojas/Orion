# Plan 030 — Window Actions Core, Bilingual Menu Catalog & Hyprland Action Service

## Goal
Add typed `WindowAction` events, `IpcCommand::WindowMenu`, bilingual (`en`/`es`) window-menu labels, pure Hyprland Lua dispatcher mapping, an async `services/window_actions.rs` executor, and `orion_snap.snap_left`/`snap_right` Lua helpers + isolated tests.

## Exact Files
- `src/core/events.rs` — add `WindowAction` enum (`ToggleFloat`, `SnapLeft`, `SnapRight`, `Fullscreen`, `TogglePin`, `Center`, `Hide`, `MovePrevWorkspace`, `MoveNextWorkspace`, `Close`), add `ShellEvent::ToggleWindowMenu`, update `ShellAction` to include `Window(WindowAction)`.
- `src/core/ipc.rs` — add `IpcCommand::WindowMenu`.
- `src/core/i18n.rs` — add `window_action_label(Language, WindowAction) -> &'static str` with both `en` (default) and `es` translations, zero emojis.
- `src/core/hyprland.rs` — add pure `window_action_dispatcher(WindowAction) -> &'static str` returning Hyprland 0.57.2 Lua dispatcher expressions (`hl.dsp.window.float({ action = "toggle" })`, `orion_snap_left`, `orion_snap_right`, `hl.dsp.window.fullscreen(1)`, `hl.dsp.window.pin()`, `hl.dsp.window.center()`, `hl.dsp.window.move({ workspace = "special:hidden", follow = false })`, `hl.dsp.window.move({ workspace = "r-1" })`, `hl.dsp.window.move({ workspace = "r+1" })`, `hl.dsp.window.close()`).
- `src/services/ipc.rs` — map `IpcCommand::WindowMenu` -> `ShellEvent::ToggleWindowMenu`.
- `src/services/mod.rs` & `src/services/window_actions.rs` — create `execute_window_action(WindowAction)` invoking `tokio::process::Command::new("hyprctl").args(["dispatch", expr])` with a 2s `tokio::time::timeout` and `tracing::warn!` on failure (never panics).
- `hypr/orion_snap.lua` & `hypr/hyprland.lua` — export `M.snap_direction(dir, vars)` in `orion_snap.lua` and expose `_G.orion_snap_left` / `_G.orion_snap_right` in `hyprland.lua`.
- `tests/core_tests.rs` & `tests/services_tests.rs` — test all 10 `window_action_label` (`en`/`es`), `window_action_dispatcher`, and `IpcCommand::WindowMenu` IPC roundtrip.

## Constraints
- Max 210 physical lines per `.rs` file (split `tests/window_menu_tests.rs` if `tests/core_tests.rs` would exceed 210 lines!).
- Zero `.unwrap()`/`.expect()`/`panic!()` in `src/`; `src/core/` never imports `gtk4`/`tokio`/`services`/`ui`; `src/services/` never imports `gtk4`/`ui`.
- Note: also update `src/ui/mod.rs` match arm for `ShellEvent::ToggleWindowMenu => {}` (stub for Plan 031) so `cargo test` & `clippy` pass cleanly.
- Follow `CLAUDE.md` finish protocol: `cargo fmt`, `./tools/check-gates.sh`, commit `feat(window-menu): add window actions core, i18n, and Hyprland executor`, never push.
