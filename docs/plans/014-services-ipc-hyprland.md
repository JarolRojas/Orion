# Plan 014 — Async IPC Server/Client & Hyprland Workspace Event Service

## Goal
Implement Orion's async `tokio` IPC Unix socket server/client (`src/services/ipc.rs`) and Hyprland `.socket2.sock` workspace listener (`src/services/hyprland.rs`) that deduplicates `workspace>>` / `workspacev2>>` events and emits localized `ShellEvent::Toast` messages, plus isolated integration tests.

## Exact Files
- `src/lib.rs` — expose `pub mod services;`.
- `src/services/mod.rs` — expose `pub mod hyprland; pub mod ipc;`.
- `src/services/ipc.rs` — `send_command(&Path, &IpcCommand) -> Result<IpcResponse, String>` (2s timeout) and `run_server(PathBuf, async_channel::Sender<ShellEvent>) -> Result<(), String>`.
- `src/services/hyprland.rs` — `default_event_socket_path() -> Option<PathBuf>` and `watch_workspaces(PathBuf, Language, async_channel::Sender<ShellEvent>)`.
- `tests/services_tests.rs` — real Unix socket tests in unique temp dirs (cleaned on `Drop`) for IPC (`Ping`, `Toast`, malformed JSON error, `Quit`) and mock `.socket2.sock` workspace deduplication (`workspace>>4` + `workspacev2>>4,4` -> single `"Escritorio 4"` / `"Desktop 4"` toast).

## Contracts & Behavior
- `src/services/ipc.rs`:
  - `run_server`: create parent dir, remove stale socket if present, bind `UnixListener`; on each connection read one line, decode with `core::ipc::decode_command`:
    - `Ping` -> `IpcResponse::Ok { message: Some("pong".into()) }`.
    - `Toast { message, icon, duration_ms }` -> send `ShellEvent::Toast(ToastMessage { title: message, icon, duration_ms: duration_ms.unwrap_or(1800) })`, reply `Ok { message: None }`.
    - `ReloadCss` -> send `ShellEvent::ReloadCss`, reply `Ok { message: None }`.
    - `Quit` -> send `ShellEvent::Quit`, reply `Ok { message: None }`, break loop and remove socket.
    - `Toggle | Launcher | Settings` -> reply `Ok { message: None }`.
    - Decode error -> reply `IpcResponse::Err { message: "invalid command".into() }` without exiting.
- `src/services/hyprland.rs`:
  - `default_event_socket_path()`: check `$XDG_RUNTIME_DIR/hypr/$HYPRLAND_INSTANCE_SIGNATURE/.socket2.sock`, fallback `/tmp/hypr/$HYPRLAND_INSTANCE_SIGNATURE/.socket2.sock` if `HYPRLAND_INSTANCE_SIGNATURE` is set.
  - `watch_workspaces`: connect to `socket_path`, read lines with `BufReader`, parse with `core::hyprland::parse_workspace_event`, track `last_workspace: Option<String>` to deduplicate consecutive identical workspace IDs, emit `ShellEvent::Toast(ToastMessage { title: workspace_toast_label(language, &ws), icon: Some("view-grid-symbolic".into()), duration_ms: 1400 })`. On connect/read failure, log with `tracing::warn!` and return cleanly.

## Constraints
- Max 210 physical lines per `.rs` file; zero `.unwrap()`/`.expect()`/`panic!()` in `src/`.
- `src/services/` must NEVER import `gtk4`, `gtk4-layer-shell`, or `crate::ui`.
- Follow `CLAUDE.md` finish protocol: `cargo fmt`, `./tools/check-gates.sh`, commit `feat(services): add async Unix IPC and Hyprland workspace toast listener`, never push.
