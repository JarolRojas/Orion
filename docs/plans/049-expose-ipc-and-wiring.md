# Plan 049: Wire Exposé IPC, Events, Main Actions & Fix Capture Pump

## Goal
Wire `orion expose` CLI/IPC, `ShellEvent`/`ShellAction` channels, async thumbnail streaming in `src/main.rs`, and fix `pump_until` in `src/services/expose_capture.rs` so unmapped/failed frames never block.

## Exact Files
- Edit `src/services/expose_capture.rs` (<= 210 lines)
- Edit `src/services/expose.rs` (<= 210 lines)
- Edit `src/core/ipc.rs` (<= 210 lines)
- Edit `src/core/events.rs` (<= 210 lines)
- Edit `src/services/ipc.rs` (<= 210 lines)
- Edit `src/main.rs` (<= 210 lines)
- Edit `src/ui/mod.rs` (<= 210 lines)
- Edit `tests/expose_service_tests.rs` (<= 210 lines)

## Contracts & Signatures
- `src/services/expose_capture.rs`:
  - Change line 41 condition from `|s| s.buffer_done` to `|s| s.buffer_done || s.finished` (and skip if `state.finished` before copying).
  - Replace `pump_until` body (`dispatch_pending`/`prepare_read`/`guard.read()`) with a non-blocking bounded loop calling `queue.roundtrip(state)` + `thread::sleep(Duration::from_millis(5))` until `done(state)` or `start.elapsed() >= WINDOW_TIMEOUT`.
- `src/core/ipc.rs`: add `Expose` variant to `IpcCommand`.
- `src/core/events.rs`:
  - Import `ExposeContext, ExposeThumbnail` from `crate::core::expose`.
  - Add to `ShellEvent`: `ToggleExpose(ExposeContext)`, `ExposeThumbnailReady(ExposeThumbnail)`, `CloseExpose`.
  - Remove `Copy` from `ShellAction` derive (`#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]`) and add `ExposeCapture(Vec<String>)`, `ExposeActivate { address: String, hidden: bool }`, `ExposeClose { address: String }`.
- `src/services/expose.rs`:
  - Add `pub async fn stream_thumbnails(addresses: Vec<String>, events: Sender<ShellEvent>)`: runs `capture_window_thumbnails` in `task::spawn_blocking` inside `timeout(Duration::from_secs(3), ...)`, sending each thumbnail via `let _ = events.try_send(ShellEvent::ExposeThumbnailReady(thumbnail));`.
- `src/services/ipc.rs`: handle `Ok(IpcCommand::Expose)` by calling `crate::services::expose::query_expose_context().await` and sending `ShellEvent::ToggleExpose(context)`.
- `src/main.rs`:
  - Map `"expose" => IpcCommand::Expose` in `main()`.
  - In `run_services`, track `expose_capture: Option<tokio::task::JoinHandle<()>>`:
    - `ShellAction::ExposeCapture(addresses)`: abort previous handle if any; if `!addresses.is_empty()`, spawn `orion::services::expose::stream_thumbnails(addresses, action_events.clone())`.
    - `ShellAction::ExposeActivate { address, hidden }`: `tokio::spawn(orion::services::expose::activate_window(address, hidden));`.
    - `ShellAction::ExposeClose { address }`: `tokio::spawn(orion::services::expose::close_window(address));`.
- `src/ui/mod.rs`: add temporary arm `ShellEvent::ToggleExpose(_) | ShellEvent::ExposeThumbnailReady(_) | ShellEvent::CloseExpose => {}` (wired to UI in Plan 050).

## Constraints
- All `.rs` files <= 210 lines (especially `src/main.rs` and `src/services/ipc.rs`). Zero `.unwrap()`/`.expect()`/`panic!` in `src/`.
- Run `./tools/check-gates.sh` and commit cleanly on `feat/window-expose`.

## Tests Required
- `tests/expose_service_tests.rs`:
  - Test `IpcCommand::Expose` JSON encode/decode roundtrip.
  - Test `ipc::run_server` + `ipc::send_command(..., &IpcCommand::Expose)` emits `ShellEvent::ToggleExpose(_)`.
