# Plan 054: Remove Unused GTK4 Exposé Overlay & Polish Lua Exposé

## Goal
Remove the superseded GTK4 Exposé overlay and Wayland capture dependencies so Orion stays lean with zero dead code now that `Super + Tab` runs natively in `hypr/orion_expose.lua`, and apply two small geometry polishes in `hypr/orion_expose.lua`.

## Exact Files
- Delete `src/core/expose.rs`, `src/core/expose_grid.rs`, `src/core/expose_layout.rs`
- Delete `src/services/expose.rs`, `src/services/expose_capture.rs`, `src/services/expose_capture/protocol.rs` (and empty directory `src/services/expose_capture/`)
- Delete `src/ui/expose/` (`mod.rs`, `card.rs`, `input.rs`, `render.rs`)
- Delete `assets/styles/expose.css`
- Delete `tests/expose_tests.rs`, `tests/expose_service_tests.rs`, `tests/expose_layout_tests.rs`
- Edit `Cargo.toml` (remove `wayland-client` and `wayland-protocols-hyprland`)
- Edit `src/core/mod.rs` (remove `expose`, `expose_grid`, `expose_layout`)
- Edit `src/core/ipc.rs` (remove `IpcCommand::Expose`)
- Edit `src/core/events.rs` (remove `ExposeContext`/`ExposeThumbnail` import, `ToggleExpose`/`ExposeThumbnailReady`/`CloseExpose`, `ExposeCapture`/`ExposeActivate`/`ExposeClose`; restore `Copy` on `ShellAction`)
- Edit `src/core/i18n.rs` (remove `ExposeKey` and `expose_label`)
- Edit `src/services/mod.rs` (remove `expose` and `expose_capture`)
- Edit `src/services/ipc.rs` (remove `IpcCommand::Expose` arm)
- Edit `src/ui/theme_loader.rs` (remove `expose.css` loading and check)
- Edit `src/ui/mod.rs` (remove `expose` module, `ExposeOverlay`, and `ShellEvent::*Expose*` arms)
- Edit `src/main.rs` (remove `"expose"` CLI arm, `expose_capture` handle, and `ShellAction::Expose*` arms)
- Edit `hypr/orion_expose.lua`:
  - Read `reserved.left or reserved[1] or 0` (and `top`/`right`/`bottom`) to match `hypr/orion_snap.lua`.
  - Center each window vertically within its row (`y = math.floor(top + (row.scaled_height - (item.slot_h + bar_h)) / 2 + bar_h)`).

## Constraints
- Keep all remaining 23 tests (`core_tests`, `services_tests`, `window_menu_tests`) passing unmodified.
- All `.rs` files <= 210 lines. Zero `.unwrap()`/`.expect()`/`panic!` in `src/`.
- Run `./tools/check-gates.sh` (which also updates `Cargo.lock` if needed) and commit cleanly on `feat/window-expose` (no amend, no push).
