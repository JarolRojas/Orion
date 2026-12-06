# Plan 037 — Dynamic Window Menu State, Extra Actions (`SnapUp`/`SnapDown`/`Unhide`) & Bilingual Labels

## Goal
Query live `ActiveWindowState` (`floating`, `fullscreen`, `pinned`, `hidden`) when opening the window menu, add `SnapUp`/`SnapDown`/`Unhide` actions, and provide state-aware bilingual (`en` default / `es`) labels and submenu titles + unit tests.

## Exact Files
- `src/core/events.rs` — add `SnapUp`, `SnapDown`, `Unhide` to `WindowAction`; add `ActiveWindowState { pub floating: bool, pub fullscreen: bool, pub pinned: bool, pub hidden: bool }` (`Default` has `floating = true`, others `false`); add `WindowMenuContext { pub position: Option<WindowMenuPosition>, pub state: ActiveWindowState }`; change `ShellEvent::ToggleWindowMenu(WindowMenuContext)`.
- `src/core/i18n.rs` — add `WindowSubmenu` (`Snap`, `MoveWorkspace`), `window_submenu_label(Language, WindowSubmenu) -> &'static str` (`"Snap window"` / `"Ajustar ventana"`, `"Move to desktop"` / `"Mover de escritorio"`), and update `window_action_label(Language, WindowAction, ActiveWindowState) -> &'static str`:
  - `ToggleFloat`: `floating` -> `"Switch to tiled"` / `"Pasar a mosaico"`, else `"Switch to floating"` / `"Hacer flotante"`.
  - `SnapUp`/`SnapDown`/`SnapLeft`/`SnapRight`: `"Up"`/`"Arriba"`, `"Down"`/`"Abajo"`, `"Left"`/`"Izquierda"`, `"Right"`/`"Derecha"`.
  - `Center`: `"Center on screen"` / `"Centrar en pantalla"`.
  - `Fullscreen`: `fullscreen` -> `"Exit fullscreen"` / `"Restaurar tamaño"`, else `"Fullscreen"` / `"Pantalla completa"`.
  - `TogglePin`: `pinned` -> `"Unpin window"` / `"Desfijar ventana"`, else `"Pin window"` / `"Fijar ventana"`.
  - `Hide`/`Unhide`: `hidden` -> `"Show"` / `"Mostrar"`, else `"Hide"` / `"Ocultar"`.
  - `MovePrevWorkspace`/`MoveNextWorkspace`: `"Left"` / `"Izquierda"`, `"Right"` / `"Derecha"`.
  - `Close`: `"Close"` / `"Cerrar"`.
- `src/core/hyprland.rs` — add `parse_active_window_state(active_window_json: &str) -> ActiveWindowState` (parses `"floating"` bool, `"fullscreen"` integer != 0 or bool true, `"pinned"` bool, `"workspace": { "name": "special:hidden" }`); update `window_action_dispatcher`: `SnapUp` -> `"orion_snap_up"`, `SnapDown` -> `"orion_snap_down"`, `Unhide` -> `"orion_unhide_window"`.
- `hypr/hyprland.lua` — expose `_G.orion_snap_up`, `_G.orion_snap_down`, and `_G.orion_unhide_window` (moving active window from `special:hidden` to active monitor's regular workspace with `follow = false`).
- `src/services/ipc.rs` — on `IpcCommand::WindowMenu`, reuse `activewindow` JSON for both `compute_window_menu_position` and `parse_active_window_state`, emitting `ShellEvent::ToggleWindowMenu(WindowMenuContext { position, state })`.
- `src/ui/mod.rs` & `src/ui/window_menu/mod.rs` — adapt signature temporarily to `WindowMenuContext` so `cargo test`/`clippy` pass cleanly (full submenu UI comes in Plan 038).
- `tests/window_menu_tests.rs` & `tests/services_tests.rs` — test `parse_active_window_state` (floating/tiled, fullscreen, pinned, `special:hidden`, invalid JSON fallback) and all dynamic `en`/`es` labels.

## Constraints
- Max 210 physical lines per `.rs` file; zero `.unwrap()`/`.expect()`/`panic!()` in `src/`.
- Follow `CLAUDE.md` finish protocol: `cargo fmt`, `./tools/check-gates.sh`, commit `feat(window-menu): add live window state, snap/unhide actions, and dynamic i18n`, never push.
