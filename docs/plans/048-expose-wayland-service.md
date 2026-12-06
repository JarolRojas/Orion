# Plan 048: Exposé Backend Service & `hyprland-toplevel-export-v1` Capture

## Goal
Implement the async Exposé backend service in `src/services/` for querying Hyprland windows/hidden windows, focusing/unhiding/closing by address, and capturing real window thumbnails via `hyprland-toplevel-export-v1` (`wl_shm`, zero `unsafe`, graceful fallback), plus real Unix socket service tests.

## Exact Files
- Edit `Cargo.toml` (add `wayland-client = "0.31"` and `wayland-protocols-hyprland = { version = "1.2", features = ["client"] }`)
- Create `src/services/expose_capture.rs` (<= 210 lines)
- Create `src/services/expose.rs` (<= 210 lines)
- Edit `src/services/mod.rs` (add `pub mod expose; mod expose_capture;`)
- Create `tests/expose_service_tests.rs` (<= 210 lines)

## Contracts & Signatures
- `src/services/expose_capture.rs` (ZERO `unsafe`, ZERO `gtk4`):
  - `pub fn capture_window_thumbnails(addresses: &[String], on_ready: &mut dyn FnMut(ExposeThumbnail))`:
    - Connects via `wayland_client::Connection::connect_to_env()`. On error or missing `wl_shm` / `hyprland_toplevel_export_manager_v1` global, returns cleanly.
    - For each address: `let Some(handle) = parse_window_handle(address) else { continue; };`
    - Calls `manager.capture_toplevel(0, handle, &qh, ())`, handles `Buffer` + `BufferDone`, maps `wl_shm::Format` (`Argb8888`/`Xrgb8888`/`Abgr8888`/`Xbgr8888`), creates a unique temp file in `XDG_RUNTIME_DIR` (fallback `env::temp_dir()`), unlinks it immediately, `set_len`, `shm.create_pool(file.as_fd(), size_i32)` + `pool.create_buffer(...)`, calls `frame.copy(&buffer, 1)` (`ignore_damage = 1`), handles `Flags` (`y_invert`) + `Ready` / `Failed`.
    - On `Ready`: seeks file to 0, reads bytes, calls `normalize_shm_pixels(address.clone(), &raw, w, h, stride, is_abgr, opaque, y_invert, 640)`, invokes `on_ready(thumb)`. Destroys buffer/pool/frame.
    - Guard each window dispatch loop with a bounded step/time limit (e.g., 400ms per window) so an unresponsive compositor never hangs.
- `src/services/expose.rs` (NO `gtk4`):
  - `pub async fn query_expose_context_from_socket(socket_path: &Path) -> ExposeContext`: queries `"j/clients"` and `"j/activeworkspace"` via `hyprland::query_socket_json`, parses with `parse_expose_context`.
  - `pub async fn query_expose_context() -> ExposeContext`: uses `hyprland::default_control_socket_path()` if it exists; else falls back to `hyprctl -j clients` / `hyprctl -j activeworkspace` (1s timeout).
  - `pub async fn capture_thumbnails(addresses: Vec<String>, tx: Sender<ExposeThumbnail>)`: runs `capture_window_thumbnails` in `tokio::task::spawn_blocking` inside a `tokio::time::timeout(Duration::from_secs(3), ...)`, sending each thumbnail via `tx.try_send(thumb)`.
  - `pub async fn activate_window(address: String, hidden: bool)`: sleeps 45ms; if `hidden`, queries active workspace id (`query_expose_context().await.active_workspace_id`) and dispatches `expose_unhide_dispatcher`; then dispatches `expose_focus_dispatcher` and `"hl.dsp.window.bring_to_top()"`.
  - `pub async fn close_window(address: String)`: dispatches `expose_close_dispatcher(&address)` via `hyprctl dispatch` (2s timeout).

## Constraints
- All `.rs` files <= 210 lines. Zero `.unwrap()`/`.expect()`/`panic!` in `src/`.
- `src/services/` must never import `gtk4` or `ui/`.
- Check exact `wayland_protocols_hyprland` client module path (`toplevel_export::v1::client::*`) against the resolved crate.
- Run `./tools/check-gates.sh` and commit cleanly on `feat/window-expose`.

## Tests Required
- `tests/expose_service_tests.rs`:
  - Real temp Unix socket server serving `j/clients` + `j/activeworkspace` verifies `query_expose_context_from_socket` splits active vs `special:hidden` windows and sorts by `focusHistoryID`.
  - Missing socket path returns empty `ExposeContext` gracefully without panic.
