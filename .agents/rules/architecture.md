---
trigger: always_on
---

# Architecture, Layer Boundaries & Code Style

## 1. Folder Layout

Orion is a modular Wayland desktop environment built in **Rust + GTK4 + gtk4-layer-shell** for **Hyprland** (native Lua).

```
Cargo.toml
install.sh                 Arch Linux installer, --update, --uninstall
tools/                     0-token gates and multi-agent coder router
src/
  main.rs                  Single binary entrypoint (`orion` daemon + IPC CLI + channel wiring)
  lib.rs                   Crate root exposing core, services, and ui
  core/                    Pure domain types, JSON settings, errors, parsers, theme generators (NO gtk4)
  services/                Background async services on tokio: Hyprland IPC, MPRIS, AI,
                           audio, brightness, D-Bus, notifications, indicators (NO gtk4)
  ui/                      GTK4 + gtk4-layer-shell surfaces
    components/            Reusable UI primitives (cards, pills, toggles, sliders, headers, Eva)
    bar/                   Minimalist top bar window and independent right-side tray icon popovers
    island/                Interactive dynamic center / control panel
    launcher/              App launcher (`orion launcher`)
    osd/                   Unified volume/brightness/toast overlay
    notifications/         D-Bus notification center
    settings/              Deep personalization window (`orion settings`)
    dock/                  Future macOS-style dock / minimized windows
hypr/                      Native Lua Hyprland config (`hyprland.lua`, `orion_vars.lua`), symlinked to ~/.config/hypr/
assets/
  styles/                  One dedicated .css file per component/surface + shared tokens.css
  icons/                   Custom symbolic assets (if needed)
  wallpapers/              Default Orion wallpapers
  sounds/                  Optional UI/avatar audio
tests/                     Real isolated integration/unit test suites
docs/                      ROADMAP.md, DEVLOG.md, CHANGELOG.md, architecture.md, plans/
```

## 2. Layer Boundaries

| Layer | May depend on | Must never depend on |
| :--- | :--- | :--- |
| `src/core/` | `std`, pure crates (`serde`, `thiserror`, `chrono`) | `gtk4`, `gtk4-layer-shell`, `services/`, `ui/` |
| `src/services/` | `core/`, `tokio`, `zbus`, `reqwest`, `async-channel`, `tracing` | `gtk4`, `gtk4-layer-shell`, `ui/`, direct cross-service coupling |
| `src/ui/` | `core/`, `gtk4`, `gtk4-layer-shell`, `async-channel`, `ui/components/` | `services/`, direct blocking I/O, direct D-Bus/HTTP, or heavy subprocesses on GTK thread |

- **Wiring & composition:** Only `src/main.rs` instantiates services and UI surfaces and connects them via typed `async-channel` channels (`ShellEvent` and `ShellAction` in `core/events.rs`).
- **Thread affinity:** All GTK4 widget access runs strictly on the GLib main thread (`glib::MainContext::spawn_local`). All network, D-Bus, subprocess, and `/proc` work runs in `src/services/` on `tokio`.
- **Single binary (`orion`) with IPC subcommands:** Running `orion` starts the shell daemon. Subcommands (`orion ping`, `toggle`, `launcher`, `settings`, `reload-css`, `quit`) message `$XDG_RUNTIME_DIR/orion/orion.sock`.
- **Reusable UI components:** Shared visual elements live in `src/ui/components/` and are reused across all surfaces.

## 3. File Size & Modularity

- **Rust (`.rs`):** Hard limit of **210 physical lines** per file (imports, blanks, and inline tests included; large suites belong in `tests/`). Split by responsibility before reaching the limit; never compress or obfuscate code to fit.
- **CSS (`.css`):** **No hard line limit**, but strictly **one `.css` file per component or surface** plus `tokens.css`. Never mix unrelated surface styles in one file.

## 4. Language & Comments

- **Conversation with user:** Spanish.
- **UI text (everything visible to user):** Bilingual **English (`en`, default)** and **Spanish (`es`)** via a typed i18n catalog in `src/core/i18n.rs`. Every user-visible string MUST provide both `en` and `es` translations, friendly, concise, and free of jargon or stack traces.
- **Code, identifiers, logs, docs, commits:** English, descriptive names (`parse_wpctl_volume`, `RotatingFileWriter`).
- **Comments:** Self-explanatory code; brief comments allowed **only** for non-obvious rationale, protocol quirks, or invariants. Forbidden: obvious comments, dead commented-out code, or `TODO` markers.

## 5. Hyprland Integration

- Native Lua config (`hypr/hyprland.lua`, `hypr/orion_vars.lua`), versioned in repo.
- Compositor effects (GPU Kawase blur on floating overlays, window rounding, animations, floating-first rules, GNOME-style snapping, keybinds) belong in `hypr/` rather than Cairo/GTK hacks.
- Support `--windowed` preview fallback alongside native `gtk4-layer-shell`.
