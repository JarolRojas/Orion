# Plan 045 — Rename Close Action Label & Add Active-Window Change Watcher

## Goal
Rename `WindowAction::Close` to `"Close window"` / `"Cerrar ventana"` and add pure active-window snapshot parsing + a lightweight Unix-socket watcher (`wait_for_window_change`) so Orion can auto-dismiss `WindowMenuPopup` whenever the window moves, resizes, closes, or changes focus/workspace.

## Exact Files
- `src/core/i18n.rs` — update `WindowAction::Close` labels to `"Close window"` (`en`) and `"Cerrar ventana"` (`es`).
- `src/core/hyprland.rs` — add `ActiveWindowSnapshot` and `parse_active_window_snapshot(active_window_json: &str) -> Option<ActiveWindowSnapshot>`.
- `src/services/hyprland.rs` — add `default_control_socket_path()`, `query_socket_json()`, and `wait_for_window_change(socket_path: PathBuf) -> bool`.
- `tests/window_menu_tests.rs` — update `WindowAction::Close` label assertion and add valid/malformed/empty-object unit tests for `parse_active_window_snapshot`.
- `tests/services_tests.rs` — add isolated temp-socket test verifying `wait_for_window_change` ignores identical geometry and returns `true` as soon as `size`/`at` changes (leaving all existing tests untouched).

## Contracts & Behavior
- `src/core/hyprland.rs`:
  - `#[derive(Debug, Clone, PartialEq, Eq)] pub struct ActiveWindowSnapshot { pub address: String, pub at: [i32; 2], pub size: [i32; 2], pub workspace_id: i32, pub floating: bool, pub fullscreen: bool, pub pinned: bool }`
  - `parse_active_window_snapshot(json: &str) -> Option<ActiveWindowSnapshot>`: requires non-empty `address`, `[i32; 2]` `at`, `[i32; 2]` `size`, and `/workspace/id` as `i32`; parses `floating` (`bool`), `fullscreen` (`i64 != 0` or `bool`), and `pinned` (`bool`). Returns `None` on `{}` or invalid JSON.
- `src/services/hyprland.rs`:
  - `pub fn default_control_socket_path() -> Option<PathBuf>`: same directory as `default_event_socket_path()`, ending in `.socket.sock`.
  - `pub async fn query_socket_json(socket_path: &Path, command: &str) -> Option<String>`: connects via `UnixStream::connect` inside `timeout(Duration::from_millis(500), ...)`, writes `command.as_bytes()`, reads response to EOF (`AsyncReadExt::read_to_string`).
  - `pub async fn wait_for_window_change(socket_path: PathBuf) -> bool`: fetches initial `j/activewindow` snapshot (returns `false` if `None`), then every `50ms` queries `j/activewindow`: if `query_socket_json` returns `None`, returns `false`; if `parse_active_window_snapshot(&json).as_ref() != Some(&initial)`, returns `true`.

## Constraints
- Max 210 physical lines per `.rs` file; zero `.unwrap()`/`.expect()`/`panic!()` in `src/`.
- Do NOT weaken or alter any existing passing tests (only update the `WindowAction::Close` label expectation explicitly changed by user).
- Follow `CLAUDE.md` finish protocol: `cargo fmt`, `./tools/check-gates.sh`, commit `feat(window-menu): rename close window label and add active window change watcher`, never push.
