# Plan 038 — Click-Outside Dismiss, Floating Side Submenus & Verified Adwaita Icons

## Goal
Upgrade `WindowMenuPopup` so clicking anywhere outside closes it reliably on Wayland, menu labels/icons/visibility adapt live to `ActiveWindowState`, Snap and Move-Desktop open floating glass side submenus, and every icon uses a verified installed Adwaita `-symbolic` name.

## Exact Files
- `src/ui/window_menu/items.rs` — create helper module (<= 160 lines) with verified Adwaita icon mappings and button/submenu builders.
- `src/ui/window_menu/mod.rs` — refactor (<= 200 lines) to full-monitor transparent `Layer::Overlay` (`Edge::Top/Bottom/Left/Right`) + `gtk4::Fixed` + `GestureClick` bounds-checked outside-click dismiss + dynamic rebuild on `toggle(WindowMenuContext)` + floating side `sub_card`.
- `assets/styles/window_menu.css` — add `.orion-window-submenu-card`, `.orion-menu-chevron`, `.orion-menu-item-active`, remove `margin: 8px` from `.orion-window-menu-card` (ZERO literal colors).

## Contracts & Behavior
- **Verified Adwaita icons (`items.rs`):**
  - `ToggleFloat`: `state.floating` -> `"view-grid-symbolic"`, else `"focus-windows-symbolic"`.
  - `SnapUp`/`SnapDown`/`SnapLeft`/`SnapRight`: `"go-up-symbolic"`, `"go-down-symbolic"`, `"go-previous-symbolic"`, `"go-next-symbolic"`.
  - `Center`: `"format-justify-center-symbolic"`.
  - `Fullscreen`: `state.fullscreen` -> `"view-restore-symbolic"`, else `"view-fullscreen-symbolic"`.
  - `TogglePin`: `"view-pin-symbolic"` (add `.orion-menu-item-active` when `state.pinned`).
  - `Hide`/`Unhide`: `state.hidden` -> `"view-reveal-symbolic"`, else `"view-conceal-symbolic"`.
  - `MovePrevWorkspace`/`MoveNextWorkspace`: `"go-previous-symbolic"`, `"go-next-symbolic"`.
  - `Close`: `"window-close-symbolic"`.
  - Submenu triggers: `Snap` -> `"view-dual-symbolic"`, `MoveWorkspace` -> `"user-desktop-symbolic"`, trailing chevron `"pan-end-symbolic"` (`12px`, `.orion-menu-chevron`).
- **Menu layout rebuilt on every `toggle(context)` (`mod.rs`):**
  - Group 1: `ToggleFloat`, `Snap` submenu trigger (`[SnapUp, SnapDown, SnapLeft, SnapRight]`), and `Center` (**ONLY if `context.state.floating`**).
  - Separator -> Group 2: `Fullscreen`, `TogglePin`, `if state.hidden { Unhide } else { Hide }`.
  - Separator -> Group 3: `MoveWorkspace` submenu trigger (`[MovePrevWorkspace, MoveNextWorkspace]`).
  - Separator -> Group 4: `Close` (`.orion-menu-item-danger`).
- **Click-outside dismiss & side submenu (`mod.rs`):**
  - Anchor layer-shell window to all 4 edges (`Top`, `Bottom`, `Left`, `Right`) when `!windowed`, with `KeyboardMode::Exclusive` and `Fixed` child.
  - Attach `GestureClick` on `fixed`: on press `(x, y)`, if `(x, y)` is outside `main_card.compute_bounds(&fixed)` AND (not `sub_card.is_visible()` or outside `sub_card.compute_bounds(&fixed)`), hide `sub_card` and `window`.
  - Clicking or hovering (`EventControllerMotion::connect_enter`) a submenu trigger populates `sub_card`, positions it in `fixed` beside `main_card` (`sub_x = if pos.x > 180 { pos.x - 168 } else { pos.x + 228 }`, `sub_y = pos.y + row_offset`), and shows `sub_card`; hovering normal items hides `sub_card`.
  - `Esc` hides `sub_card` and `window`; clicking any action hides both and dispatches `ShellAction::Window(action)` after `45ms`.

## Constraints
- Max 210 physical lines per `.rs` file; zero `.unwrap()`/`.expect()`/`panic!()` in `src/`; zero literal colors in `window_menu.css`.
- Follow `CLAUDE.md` finish protocol: `cargo fmt`, `./tools/check-gates.sh`, commit `feat(window-menu): click-outside dismiss, side submenus, and dynamic icons`, never push.
