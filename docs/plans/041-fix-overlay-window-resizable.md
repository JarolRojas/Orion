# Plan 041 — Fix `WindowMenuPopup` Not Mapping (`resizable(true)` for 4-Edge Layer-Shell)

## Goal
Fix `WindowMenuPopup` failing to map on Hyprland/Wayland when triggered via `···` or `Super+.` because `.resizable(false)` combined with a 0×0 empty `backdrop` inside `gtk4::Overlay` prevented GTK4 from accepting the 4-edge layer-shell monitor size.

## Exact Files
- `src/ui/window_menu/mod.rs` — change `.resizable(false)` to `.resizable(true)` on `Window::builder()` (line 31) and add `backdrop.set_size_request(1, 1);` (right after `backdrop.set_vexpand(true);`).

## Contracts & Behavior
- In `WindowMenuPopup::new` (`src/ui/window_menu/mod.rs`):
  - `.resizable(true)` so `gtk4-layer-shell` 4-edge anchors (`Top`, `Bottom`, `Left`, `Right`) receive and commit the monitor's full `1920x1080` configure size.
  - `backdrop.set_size_request(1, 1);` so the `Overlay` base child always has a non-zero initial size request before compositor configure.
- Leave all `Overlay` card layout, `Align::Start`, `GestureClick` outside-dismiss, and submenu logic untouched.

## Constraints
- Max 210 physical lines; zero `.unwrap()`/`.expect()`/`panic!()` in `src/`.
- Follow `CLAUDE.md` finish protocol: `cargo fmt`, `./tools/check-gates.sh`, commit `fix(window-menu): enable resizable window so 4-edge layer-shell maps on Wayland`, never push.
