# Plan 036 — Larger `···` Button & Anchor Window Menu at Top-Right of Active Window

## Goal
Make the right-side `···` button slightly larger (`size = 24`) and position `WindowMenuPopup` right below the top-right corner of the active window (clamped inside the monitor) instead of centered on screen.

## Exact Files
- `hypr/hyprland.lua` — raise the right `···` button `size = 18` -> `size = 24`.
- `src/core/events.rs` — add `WindowMenuPosition { pub x: i32, pub y: i32 }` and update `ShellEvent::ToggleWindowMenu(Option<WindowMenuPosition>)`.
- `src/core/hyprland.rs` — add pure `compute_window_menu_position(active_window_json: &str, monitors_json: &str, menu_w: i32, menu_h: i32) -> Option<WindowMenuPosition>` parsing Hyprland JSON (`at: [x, y]`, `size: [w, h]`, `monitor: id`; monitors `id, x, y, width, height, scale, transform`):
  - Compute monitor logical size (`width / scale`, swap if `transform` in `{1,3,5,7}`).
  - Target top-right of active window just below the titlebar: `raw_x = (win_x + win_w - menu_w - 8) - mon_x`, `raw_y = (win_y + 4) - mon_y`.
  - Clamp `x` to `[8, (mon_w - menu_w - 8).max(8)]` and `y` to `[8, (mon_h - menu_h - 8).max(8)]`.
- `src/services/window_actions.rs` — add `pub async fn query_window_menu_position(menu_w: i32, menu_h: i32) -> Option<WindowMenuPosition>` running `hyprctl -j activewindow` and `hyprctl -j monitors` (1s timeout each) and calling `compute_window_menu_position`.
- `src/services/ipc.rs` — on `IpcCommand::WindowMenu`, call `crate::core::events::ShellEvent::ToggleWindowMenu(pos)` where `pos` is fetched via a callback or `query_window_menu_position`? Remember layer boundary (`services/` must not couple directly across sibling services if avoidable — keep `query_window_menu_position` either inside `services/ipc.rs` helper or pass `None`? Wait: `services/ipc.rs` can run `hyprctl -j activewindow` + `monitors` in a small private helper OR even cleaner: `ShellEvent::ToggleWindowMenu(Option<WindowMenuPosition>)` populated by `services/hyprland.rs`? Actually `check-gates.sh` only forbids `gtk4`/`ui` in `services/`, and keeping a tiny 20-line helper in `services/ipc.rs` calling `core::hyprland::compute_window_menu_position` keeps zero cross-service imports!).
- `src/ui/window_menu/mod.rs` & `src/ui/mod.rs` — anchor `WindowMenuPopup` to `Edge::Top` + `Edge::Left`, update `toggle(&self, pos: Option<WindowMenuPosition>)` to set `Edge::Left`/`Edge::Top` margins from `pos` (fallback `x = 16, y = 48`) before `present()`.
- `tests/window_menu_tests.rs` & `tests/services_tests.rs` — test `compute_window_menu_position` (normal floating window top-right, clamping near right/bottom screen edge, malformed JSON -> `None`) and update `ToggleWindowMenu(_)` assertion if needed.

## Constraints
- Max 210 physical lines per `.rs` file; zero `.unwrap()`/`.expect()`/`panic!()` in `src/`.
- `src/core/` never imports `gtk4`/`tokio`/`services`/`ui`; `src/services/` has zero cross-service imports and never imports `gtk4`/`ui`.
- Follow `CLAUDE.md` finish protocol: `cargo fmt`, `./tools/check-gates.sh`, commit `feat(window-menu): anchor menu at active window top-right and enlarge dots`, never push.
