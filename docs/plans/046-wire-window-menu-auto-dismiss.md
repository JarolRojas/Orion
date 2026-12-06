# Plan 046 — Wire Active-Window Change Auto-Dismiss to `WindowMenuPopup`

## Goal
Connect `wait_for_window_change` (`src/services/hyprland.rs`) to `WindowMenuPopup` via `ShellAction::WatchWindowMenu(bool)` and `ShellEvent::CloseWindowMenu` so moving, resizing, closing, refocusing, or changing workspace on the active window automatically closes the open popup (with zero background polling while closed).

## Exact Files
- `src/core/events.rs` — add `ShellEvent::CloseWindowMenu` and `ShellAction::WatchWindowMenu(bool)`.
- `src/main.rs` — handle `ShellAction::WatchWindowMenu(active)` inside `run_services`, spawning `hyprland::wait_for_window_change` on `true` (sending `ShellEvent::CloseWindowMenu` when it returns `true`) and aborting the handle on `false` or re-trigger.
- `src/ui/mod.rs` — handle `ShellEvent::CloseWindowMenu => menu.hide()`.
- `src/ui/window_menu/mod.rs` — add `pub fn hide(&self)`, call `menu.hide_all()` on toggle-off, and send `ShellAction::WatchWindowMenu(true)` after `menu.window.present()`.
- `src/ui/window_menu/items.rs` — in `Menu::hide_all(&self)`, send `ShellAction::WatchWindowMenu(false)` when hiding a visible window.

## Contracts & Behavior
- `src/main.rs::run_services`:
  - Clone `events` into the `actions` task (`let action_events = events.clone();`) and hold `let mut menu_watch: Option<tokio::task::JoinHandle<()>> = None;`.
  - On `ShellAction::WatchWindowMenu(true)`: abort previous `menu_watch` if present; if `let Some(socket) = hyprland::default_control_socket_path().filter(|path| path.exists())`, spawn task awaiting `hyprland::wait_for_window_change(socket)` and if `true`, `let _ = close_events.send(ShellEvent::CloseWindowMenu).await;`.
  - On `ShellAction::WatchWindowMenu(false)`: if let Some(handle) = menu_watch.take() { handle.abort(); }.
- `src/ui/window_menu/mod.rs`:
  - `pub fn hide(&self) { self.menu.hide_all(); }`
  - In `toggle(&self, context: WindowMenuContext)`: when `menu.window.is_visible()` is `true`, call `menu.hide_all(); return;` (replaces `menu.window.set_visible(false)`). When presenting (`menu.window.present()`), send `let _ = menu.actions.try_send(ShellAction::WatchWindowMenu(true));`.
- `src/ui/window_menu/items.rs`:
  - In `Menu::hide_all(&self)`: capture `let was_visible = self.window.is_visible();`, call `self.hide_subs(); self.window.set_visible(false);`, and if `was_visible`, `let _ = self.actions.try_send(ShellAction::WatchWindowMenu(false));`.

## Constraints
- Max 210 physical lines per `.rs` file; zero `.unwrap()`/`.expect()`/`panic!()` in `src/`.
- Do NOT touch `tests/` or weaken existing tests.
- Follow `CLAUDE.md` finish protocol: `cargo fmt`, `./tools/check-gates.sh`, commit `feat(window-menu): auto-close popup when active window moves or resizes`, never push.
