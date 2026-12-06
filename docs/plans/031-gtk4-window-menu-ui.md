# Plan 031 — GTK4 Glassmorphism Window Menu Popover (`orion window-menu`) & Wiring

## Goal
Build the GTK4 + `gtk4-layer-shell` crystal-glass Window Menu popover (`src/ui/window_menu/mod.rs`, `assets/styles/window_menu.css`), register it in `ThemeLoader` and `src/ui/mod.rs`, wire `ShellAction::Window` and `orion window-menu` in `src/main.rs`, and bind `Super + .` in `hypr/hyprland.lua`.

## Exact Files
- `assets/styles/window_menu.css` — create crystal-glass menu styles using `@orion_*` tokens ONLY (zero `#hex`/`rgb`/`rgba`): transparent `window.orion-window-menu-window.background`, frosted `.orion-window-menu-card` (`border-radius: 18px`, `linear-gradient(180deg, @orion_glass_top, @orion_glass_bottom)`, `inset 0 1px 1px @orion_glass_rim`), `.orion-menu-item` (`border-radius: 10px`, `160ms ease` hover), `.orion-menu-sep`, `.orion-menu-item-danger` (`@orion_danger`).
- `src/ui/theme_loader.rs` — load `window_menu.css` alongside `tokens.css` and `osd.css`.
- `src/ui/window_menu/mod.rs` — create `WindowMenuPopup` (`namespace = "orion-popover-window-menu"`, `Layer::Overlay`, `KeyboardMode::Exclusive`, `--windowed` fallback):
  - All 10 `WindowAction` buttons using `window_action_label(language, action)` and native `-symbolic` icons, with a `Separator` before `Close` (`.orion-menu-item-danger`).
  - `Esc` key (`EventControllerKey`) and losing focus (`connect_is_active_notify`) hide the menu.
  - Clicking any button hides the menu first, then sends `ShellAction::Window(action)` after a `45ms` `glib::timeout_add_local_once` so Hyprland focuses the underlying window before dispatching.
  - `toggle(&self)` hides if visible, otherwise calls `present()`.
- `src/ui/mod.rs` — expose `pub mod window_menu;`, update `run_ui(events_rx, actions_tx, language, windowed)`, wire `ShellEvent::ToggleWindowMenu => menu.toggle()`.
- `src/main.rs` — add `"window-menu" => IpcCommand::WindowMenu` CLI arg, create `ShellAction` channel, spawn `tokio` consumer calling `services::window_actions::execute_window_action(action).await`.
- `hypr/hyprland.lua` — bind `SUPER + period` to `$HOME/.local/bin/orion window-menu || orion window-menu`.

## Constraints
- Max 210 physical lines per `.rs` file; zero `.unwrap()`/`.expect()`/`panic!()` in `src/`; `src/ui/` never imports `crate::services`.
- Zero literal colors in `window_menu.css`; zero emojis; `-symbolic` icons only; `"Inter", sans-serif`.
- Follow `CLAUDE.md` finish protocol: `cargo fmt`, `./tools/check-gates.sh`, commit `feat(ui): add GTK4 glassmorphism window menu popover and wiring`, never push.
