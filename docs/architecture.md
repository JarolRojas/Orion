# Orion Architecture

Living blueprint and catalog of Orion's layers, modules, typed channels, and IPC protocol.

## 1. System Overview
Orion is a modular Wayland desktop shell built in **Rust + GTK4 + `gtk4-layer-shell`** for **Hyprland** (native Lua). A single binary (`orion`) acts as both the shell daemon and a lightweight CLI client over `$XDG_RUNTIME_DIR/orion/orion.sock`.

## 2. Layer Architecture
- **`src/core/`** — Pure domain types, XDG path resolution, versioned JSON settings, operational error codes, channel messages, and pure parsers/generators (zero GTK4).
- **`src/services/`** — Async background services on `tokio` (IPC server/client, rotating logger, Hyprland IPC, indicators, MPRIS, AI, notifications, brightness). Emits `ShellEvent` over `async-channel` (zero GTK4, no direct cross-service coupling).
- **`src/ui/`** — GTK4 + `gtk4-layer-shell` surfaces (`components/`, `bar/`, `island/`, `launcher/`, `osd/`, `notifications/`, `settings/`, `dock/`) strictly on GLib main thread (`glib::MainContext::spawn_local`), emitting `ShellAction` back over `async-channel`.
- **`src/main.rs` & `src/lib.rs`** — Composition root wiring CLI, settings, logging, services, action router, and UI surfaces.
- **`hypr/`** — Versioned native Lua Hyprland config (`hyprland.lua`, `orion_vars.lua`) symlinked into `~/.config/hypr/`.
- **`assets/`** — Modular CSS (`styles/tokens.css` + one file per surface/component), symbolic assets, wallpapers, and optional sounds.

## 3. Module Catalog
- `src/core/i18n.rs` — Bilingual `Language` (`En` default / `Es`), `I18nKey`, `tr()`, `workspace_toast_label()`.
- `src/core/settings.rs` — `ThemeMode`, `Settings` JSON load/save with corrupt-file recovery.
- `src/core/events.rs` — `ToastMessage`, `ShellEvent`, `ShellAction`.
- `src/core/ipc.rs` — `IpcCommand` (`Ping`, `Toast`, `Toggle`, `Launcher`, `Settings`, `ReloadCss`, `Quit`), `IpcResponse`, socket path.
- `src/core/hyprland.rs` — Pure `parse_workspace_event()` parser (`workspace>>` / `workspacev2>>`).
- `src/services/ipc.rs` — Async `tokio` Unix socket server (`run_server`) and client (`send_command`).
- `src/services/hyprland.rs` — Async Hyprland `.socket2.sock` workspace watcher with consecutive deduplication.
- `src/services/window_actions.rs` — Async Hyprland Lua dispatcher executor (`execute_window_action`, 2s timeout).
- `src/ui/theme_loader.rs` — Hot-reloadable `CssProvider` loading `tokens.css`, `osd.css`, and `window_menu.css`.
- `src/ui/osd/mod.rs` — `OsdWindow` (`orion-osd`, `Layer::Overlay`, `KeyboardMode::None`, coalescing auto-dismiss).
- `src/ui/window_menu/mod.rs` — `WindowMenuPopup` (`orion-popover-window-menu`, centered crystal-glass window actions popover).
- `src/ui/mod.rs` — GLib main loop UI runner with `ApplicationHoldGuard`.
- `src/main.rs` — Single binary entrypoint (daemon + CLI IPC client + `tokio`/GLib wiring).
- `plugins/orion-bars/` — Vendored Hyprland C++ titlebar plugin with per-button `alignment = "left" | "right"` support (`orion-bars.so`).

## 4. Planned IPC Contract (`$XDG_RUNTIME_DIR/orion/orion.sock`)
- `orion ping` — Daemon health check.
- `orion toggle` — Toggle floating Dynamic Island.
- `orion launcher` — Toggle application launcher.
- `orion settings` — Open live-preview Settings window.
- `orion reload-css` — Hot-reload `tokens.css` and component stylesheets.
- `orion quit` — Cleanly shut down the daemon.

## 5. Planned Channel Contracts
- `ShellEvent` (`services` -> `ui` via `async-channel`): IPC commands, settings updates, Hyprland state, system indicators, operational notices.
- `ShellAction` (`ui` -> `services` via `async-channel`): user interactions (toggles, volume/brightness changes, workspace actions, surface triggers).
