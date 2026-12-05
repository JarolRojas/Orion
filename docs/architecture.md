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
*(Phase 0 foundation active. Source modules will be cataloged here starting in Phase 1.)*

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
