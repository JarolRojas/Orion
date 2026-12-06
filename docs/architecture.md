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
- `src/core/i18n.rs` — Bilingual `Language` (`En` default / `Es`), `I18nKey`, `WindowSubmenu`, `ExposeKey`, `tr()`, `window_action_label()`, `window_submenu_label()`, `expose_label()`, `workspace_toast_label()`.
- `src/core/settings.rs` — `ThemeMode`, `Settings` JSON load/save with corrupt-file recovery (`~/.config/orion/settings.json`).
- `src/core/expose.rs`, `src/core/expose_grid.rs`, & `src/core/expose_layout.rs` — `ExposeTab`, `ExposeWindow`, `ExposeThumbnail`, `ExposeContext`, `ExposeSlot`, `parse_expose_context()`, `parse_monitor_logical_size()`, GNOME row-packing `compute_gnome_layout()`, 2D spatial `slot_next_index()`, `normalize_shm_pixels()`, and safe Lua dispatcher builders.
- `src/core/events.rs` — `ToastMessage`, `WindowAction`, `ActiveWindowState`, `WindowMenuPosition`, `WindowMenuContext`, `ShellEvent`, `ShellAction`.
- `src/core/ipc.rs` — `IpcCommand` (`Ping`, `Toast`, `WindowMenu`, `Expose`, `Toggle`, `Launcher`, `Settings`, `ReloadCss`, `Quit`), `IpcResponse`, socket path.
- `src/core/hyprland.rs` — Pure `parse_workspace_event()`, `parse_active_window_state()`, `ActiveWindowSnapshot` + `parse_active_window_snapshot()`, `compute_window_menu_position()`, and `window_action_dispatcher()`.
- `src/services/ipc.rs` — Async `tokio` Unix socket server (`run_server`), client (`send_command`), and live Hyprland context queries for `WindowMenu` and `Expose`.
- `src/services/expose.rs` & `src/services/expose_capture{,.rs,/protocol.rs}` — Async Exposé Hyprland queries/actions (`activate_window`, `close_window`, `stream_thumbnails`) and zero-`unsafe` `hyprland-toplevel-export-v1` + `wl_shm` window thumbnail capture.
- `src/services/hyprland.rs` — Async Hyprland `.socket2.sock` workspace watcher (deduplicated) + direct `.socket.sock` `query_socket_json()` and on-demand `wait_for_window_change()` watcher.
- `src/services/window_actions.rs` — Async Hyprland Lua dispatcher executor (`execute_window_action`, 2s timeout).
- `src/ui/theme_loader.rs` — Hot-reloadable `CssProvider` loading `tokens.css`, `osd.css`, `window_menu.css`, and `expose.css`.
- `src/ui/osd/mod.rs` — `OsdWindow` (`orion-osd`, `Layer::Overlay`, `KeyboardMode::None`, frosted glass + diffused shadow + coalescing auto-dismiss).
- `src/ui/window_menu/{mod,items}.rs` — `WindowMenuPopup` (`orion-popover-window-menu`, 4-edge `gtk4::Overlay` with transparent click-outside `backdrop`, anchored `main_card`, independent `snap_card` and `workspace_card` side submenus, dynamic Adwaita icons, and `WatchWindowMenu` auto-dismiss).
- `src/ui/expose/{mod,card,input,render}.rs` — `ExposeOverlay` (`orion-expose`, fullscreen `gtk4::Fixed` canvas over clickable `backdrop`, minimal floating top `Windows`/`Hidden` pill, borderless proportional `gdk::MemoryTexture` window tiles with circular app-icon badge, hover title pill & close button, and 2D spatial arrow navigation).
- `src/ui/mod.rs` — GLib main loop UI runner with `ApplicationHoldGuard` and `STYLE_PROVIDER_PRIORITY_USER`.
- `src/main.rs` — Single binary entrypoint (single-instance guard, daemon + CLI IPC client + `tokio`/GLib wiring + on-demand window-menu watcher).
- `plugins/orion-bars/` — Vendored Hyprland 0.57.2 C++ titlebar plugin with per-button `alignment = "left" | "right"` and `hover_fg_color` support (`orion-bars.so`).

## 4. Planned IPC Contract (`$XDG_RUNTIME_DIR/orion/orion.sock`)
- `orion ping` — Daemon health check.
- `orion toast <msg>` — Show transient frosted-glass OSD toast.
- `orion window-menu` — Toggle dynamic window action menu anchored to active window's top-right corner.
- `orion expose` — Toggle macOS-glassmorphism Window Exposé overlay (`Windows` / `Hidden` tabs + live thumbnails).
- `orion toggle` — Toggle floating Dynamic Island.
- `orion launcher` — Toggle application launcher.
- `orion settings` — Open live-preview Settings window.
- `orion reload-css` — Hot-reload `tokens.css` and component stylesheets.
- `orion quit` — Cleanly shut down the daemon.

## 5. Planned Channel Contracts
- `ShellEvent` (`services` -> `ui` via `async-channel`): IPC commands, settings updates, Hyprland state, system indicators, operational notices.
- `ShellAction` (`ui` -> `services` via `async-channel`): user interactions (toggles, volume/brightness changes, workspace actions, surface triggers).
