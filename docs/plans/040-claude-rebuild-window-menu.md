# Plan 040 (Claude Escalation) — Clean Rebuild of `WindowMenuPopup` (`gtk4::Overlay`, Zero Bugs)

## Original Task & Goal
Rebuild `src/ui/window_menu/` (`mod.rs`, `items.rs`) and `assets/styles/window_menu.css` cleanly from scratch to fix 4 live GTK4/Wayland bugs while preserving all dynamic bilingual labels, verified Adwaita icons, and `45ms` focus-return action dispatch.

## What Kimi Already Tried (Commits + Exact Bugs)
- Kimi commits `338ef71` & `9bc1010` (`[T-030]`) put `main_card` and a single mutated `sub_card` inside a `gtk4::Fixed` on a 4-edge anchored window.
- Observed live bugs on Arch + Hyprland:
  1. **Stretched light backdrop down & right from the menu:** `main_card` inside full-screen `Fixed` lacked `halign=Start, valign=Start, hexpand=false, vexpand=false`, stretching its background box toward screen edges.
  2. **Stale/clipped submenu height (4 items vs 2 items):** Reusing and mutating one `sub_card` inside `Fixed` kept the first allocated height so switching between 4-item Snap and 2-item Move-Desktop left dead space or clipped 2 buttons outside the card.
  3. **Submenu overlapping main menu:** Hardcoded offsets (`-168.0` / `+228.0`) ignored actual measured widget widths (`main_card` ~245px, `sub_card` ~178px).
  4. **Unreliable click-outside dismiss:** `GestureClick` on `Fixed` with manual `compute_bounds` sometimes missed clicks outside the cards.

## User's Latest Explanation (`/claude`)
- "cuando abro el emergente aparece como un fondo medio blanco que va desde el emergente hacia abajo y otro hacia la derecha; cuando abro ajustar ventana (4) y luego mover escritorio (2) se queda el fondo con el tamaño de 4, y viceversa cortado; la ventana emergente secundaria solapa con el principal; ocultarse al presionar fuera no funciona del todo. Creo que lo mejor es que lo rehaga de nuevo para evitar estos problemas."

## Required Clean Rebuild Architecture
- **Exact Files:** `src/ui/window_menu/mod.rs` (<= 200 lines), `src/ui/window_menu/items.rs` (<= 170 lines), `assets/styles/window_menu.css` (ZERO literal colors).
- **Replace `gtk4::Fixed` with `gtk4::Overlay`:**
  1. **Window:** `gtk4-layer-shell` (`namespace = "orion-popover-window-menu"`, `Layer::Overlay`, `KeyboardMode::Exclusive`, anchored `Top/Bottom/Left/Right` when `!windowed`).
  2. **Overlay Base Child (`backdrop: gtk4::Box`):** `hexpand=true, vexpand=true`, CSS class `orion-menu-backdrop` (100% transparent, `alpha = 0`). Attach `GestureClick` (`set_button(0)`) directly on `backdrop` -> hides `snap_card`, `workspace_card`, and `window` immediately! (Clicks on overlay cards hit the cards/buttons instead of `backdrop`, while ANY click outside hits `backdrop` and closes reliably 100% of the time; also keep `Esc` `EventControllerKey` on `window`.)
  3. **Three Separate Overlay Children (NEVER mutate submenu children, NEVER stretch):**
     - `main_card: Box` (`.orion-window-menu-card`)
     - `snap_card: Box` (`.orion-window-submenu-card`) — dedicated static 4-item card (`SnapUp`, `SnapDown`, `SnapLeft`, `SnapRight`), initially hidden.
     - `workspace_card: Box` (`.orion-window-submenu-card`) — dedicated static 2-item card (`MovePrevWorkspace`, `MoveNextWorkspace`), initially hidden.
     - Set on ALL THREE cards: `set_halign(Align::Start); set_valign(Align::Start); set_hexpand(false); set_vexpand(false);`.
     - Attach a consuming `GestureClick` (or `set_can_target(true)`) on each card so clicking card padding/separators does NOT fall through to `backdrop`.
  4. **Exact Zero-Overlap Submenu Positioning:**
     - Position `main_card` via `set_margin_start(pos.x)` and `set_margin_top(pos.y)` on `toggle(context)`.
     - When hovering or clicking a submenu trigger (`Snap` or `MoveWorkspace`): hide the other submenu, measure REAL widths (`let (_, main_nat) = main_card.preferred_size(); let main_w = main_card.width().max(main_nat.width()); let (_, sub_nat) = target_sub.preferred_size(); let sub_w = sub_nat.width().max(150);`), measure exact trigger Y via `trigger.compute_bounds(&main_card)` (`row_y`), and place `target_sub` with an exact `8px` gap:
       - If `main_x >= sub_w + 16`: `sub_x = main_x - sub_w - 8` (left side, zero overlap)
       - Else: `sub_x = main_x + main_w + 8` (right side, zero overlap)
       - `sub_y = (main_y + row_y).max(8)`
     - Hovering any non-submenu item in `main_card` hides both `snap_card` and `workspace_card` (hovering inside `snap_card` or `workspace_card` keeps it open!).
  5. **Preserve Dynamic State, Bilingual Labels & Verified Adwaita Icons:**
     - Group 1: `ToggleFloat` (`view-grid-symbolic` / `focus-windows-symbolic`), `Snap` trigger (`view-dual-symbolic` + `pan-end-symbolic`), `Center` (`format-justify-center-symbolic`, ONLY if `state.floating`).
     - Sep -> Group 2: `Fullscreen` (`view-fullscreen-symbolic` / `view-restore-symbolic`), `TogglePin` (`view-pin-symbolic`, `.orion-menu-item-active` if `state.pinned`), `if state.hidden { Unhide } else { Hide }` (`view-reveal-symbolic` / `view-conceal-symbolic`).
     - Sep -> Group 3: `MoveWorkspace` trigger (`user-desktop-symbolic` + `pan-end-symbolic`).
     - Sep -> Group 4: `Close` (`window-close-symbolic`, `.orion-menu-item-danger`).
     - Clicking any action hides `snap_card`, `workspace_card`, `window` immediately and dispatches `ShellAction::Window(action)` after `45ms`.
  6. **CSS (`assets/styles/window_menu.css`):** ZERO literal colors (`@orion_*` only); explicitly make `window.orion-window-menu-window`, `window.orion-window-menu-window.background`, `overlay.orion-menu-overlay`, and `.orion-menu-backdrop` 100% transparent (`background-color: transparent; background-image: none; border: none; box-shadow: none;`).

## Constraints
- Max 210 physical lines per `.rs` file; zero `.unwrap()`/`.expect()`/`panic!()` in `src/`; preserve all previous commits.
- Follow `CLAUDE.md` finish protocol: `cargo fmt`, `./tools/check-gates.sh`, commit `refactor(window-menu): rebuild popup with gtk4 Overlay, separate submenus, and exact positioning`, never push.
