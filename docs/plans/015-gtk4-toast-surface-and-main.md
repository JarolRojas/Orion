# Plan 015 — Glassmorphism CSS, GTK4 Toast Overlay (`orion-osd`) & `main.rs`

## Goal
Build Orion's macOS glassmorphism CSS (`tokens.css`, `osd.css`), the GTK4 + `gtk4-layer-shell` unified Toast overlay (`orion-osd`) with coalescing and auto-dismiss, and the single binary `src/main.rs` daemon + CLI (`orion`, `orion ping`, `orion toast <msg>`, `orion reload-css`, `orion quit`, `--windowed`).

## Exact Files
- `assets/styles/tokens.css` — create Dark `@define-color @orion_*` semantic tokens (`@orion_bg`, `@orion_surface`, `@orion_surface_elevated`, `@orion_border`, `@orion_text_primary`, `@orion_text_secondary`, `@orion_text_muted`, `@orion_accent`, `@orion_accent_soft`, `@orion_success`, `@orion_warning`, `@orion_danger`).
- `assets/styles/osd.css` — create toast pill styles using `@orion_*` tokens ONLY (zero `#hex`/`rgb`/`rgba`): `"Inter", sans-serif`, `.orion-osd-window` (transparent), `.orion-osd-pill` (`border-radius: 18px`, `padding: 12px 20px`), `.orion-osd-icon`, `.orion-osd-label`.
- `src/lib.rs` — expose `pub mod ui;`.
- `src/ui/theme_loader.rs` — `ThemeLoader` loading `tokens.css` + `osd.css` (from `~/.local/share/orion/assets/styles/` with `./assets/styles/` fallback) into a `gtk4::CssProvider` with `reload()`.
- `src/ui/osd/mod.rs` — `OsdWindow` using `gtk4::ApplicationWindow` + `gtk4_layer_shell::LayerShell`: namespace `"orion-osd"`, `Layer::Overlay`, `KeyboardMode::None`, `Edge::Bottom` + margin `64`, `--windowed` fallback; `show_toast(&ToastMessage)` updates icon/text, cancels prior `glib::SourceId` (coalescing), presents window, and hides after `duration_ms`.
- `src/ui/mod.rs` — `pub mod osd; pub mod theme_loader;`, `pub fn run_ui(events_rx: async_channel::Receiver<ShellEvent>, windowed: bool)` holding `ApplicationHoldGuard` so hidden daemon stays alive and handling `Toast`, `ReloadCss`, `Quit` on GLib main thread.
- `src/main.rs` — parse CLI (`--windowed`, `ping`, `toast <msg>`, `toggle`, `launcher`, `settings`, `reload-css`, `quit`); client subcommands call `services::ipc::send_command` (localized error via `core::i18n`); daemon mode loads `Settings`, spawns `tokio` runtime thread (`services::ipc::run_server` + `services::hyprland::watch_workspaces` when socket exists), and runs `ui::run_ui`.

## Constraints
- Max 210 physical lines per `.rs` file; zero `.unwrap()`/`.expect()`/`panic!()` in `src/`.
- `src/ui/` must NEVER import `crate::services`; zero literal colors in `osd.css`; zero emojis; `-symbolic` icons only.
- Follow `CLAUDE.md` finish protocol: `cargo fmt`, `./tools/check-gates.sh`, commit `feat(ui): add GTK4 glassmorphism toast overlay and orion binary wiring`, never push.
