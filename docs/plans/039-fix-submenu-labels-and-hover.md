# Plan 039 — Fix Submenu Trigger Labels & Prevent Submenu Self-Hiding on Hover

## Goal
Fix two bugs spotted during UI diff audit in `src/ui/window_menu/items.rs`:
1. Use `window_submenu_label` (`"Ajustar ventana"` / `"Snap window"` and `"Mover de escritorio"` / `"Move to desktop"`) on the two submenu trigger buttons instead of `window_action_label(..., SnapRight/MoveNextWorkspace)`.
2. Only hide `sub_card` on `EventControllerMotion::connect_enter` for main-menu buttons, NOT for buttons inside `sub_card` itself (otherwise hovering a submenu item hides the submenu immediately!).

## Exact Files
- `src/ui/window_menu/items.rs` — fix lines 2, 16–40, 65–111.
- `src/ui/window_menu/mod.rs` — pass `hide_sub_on_enter = true` (or `Option<&Box>`) when building main-card action buttons.

## Contracts & Behavior
- In `src/ui/window_menu/items.rs`:
  - Import `window_submenu_label, WindowSubmenu` from `crate::core::i18n`.
  - In `submenu_button`:
    - When `options.workspace`: label = `window_submenu_label(options.language, WindowSubmenu::MoveWorkspace)`.
    - Otherwise: label = `window_submenu_label(options.language, WindowSubmenu::Snap)`.
  - In `action_button`: take `hide_sub_on_enter: bool` (pass `true` from `WindowMenuPopup::append_action` in `mod.rs`, and `false` inside `submenu_button` when building submenu child buttons!). Attach the `EventControllerMotion` hiding `sub_card` ONLY when `hide_sub_on_enter` is `true`.

## Constraints
- Max 210 physical lines per `.rs` file; zero `.unwrap()`/`.expect()`/`panic!()` in `src/`.
- Follow `CLAUDE.md` finish protocol: `cargo fmt`, `./tools/check-gates.sh`, commit `fix(window-menu): use submenu labels and keep submenu open on item hover`, never push.
