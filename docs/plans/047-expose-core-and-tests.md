# Plan 047: Exposé Core Domain, Pixel Normalizer, i18n & Tests

## Goal
Add pure Rust domain types, Hyprland clients parser, `wl_shm` thumbnail normalizer/downscaler, keyboard grid navigation, safe Lua dispatcher builders, bilingual i18n labels, and isolated unit tests for Orion Exposé (`Super+Tab`).

## Exact Files
- Create `src/core/expose.rs` (<= 210 lines)
- Edit `src/core/mod.rs` (add `pub mod expose;`)
- Edit `src/core/i18n.rs` (add `ExposeKey` and `expose_label`)
- Create `tests/expose_tests.rs` (<= 210 lines)

## Contracts & Signatures
- In `src/core/expose.rs` (NO gtk4/tokio):
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)] pub enum ExposeTab { Windows, Hidden }`
  - `#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)] pub struct ExposeWindow { pub address: String, pub title: String, pub class: String, pub workspace_id: i32, pub hidden: bool, pub width: i32, pub height: i32, pub focus_history_id: i32, pub focused: bool }`
  - `#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)] pub struct ExposeThumbnail { pub address: String, pub width: u32, pub height: u32, pub stride: u32, pub pixels: Vec<u8> }`
  - `#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)] pub struct ExposeContext { pub windows: Vec<ExposeWindow>, pub hidden: Vec<ExposeWindow>, pub active_workspace_id: i32 }`
  - `pub fn parse_expose_context(clients_json: &str, active_workspace_json: &str) -> ExposeContext`: parse Hyprland `j/clients` + `j/activeworkspace`. Skip `mapped == false`, `class == "com.orion.Shell"`, or entries where both `title` and `class` are empty or `address` is invalid. Put `workspace.name == "special:hidden"` in `hidden`, and `workspace.id == active_workspace_id` (non-special) in `windows`. Set `focused = focus_history_id == 0 && !hidden`. Sort both vecs by `focus_history_id` ascending.
  - `pub fn is_valid_window_address(address: &str) -> bool`: starts with `"0x"` followed by 1..=16 ASCII hex digits.
  - `pub fn parse_window_handle(address: &str) -> Option<u32>`: validate address, parse hex `u64`, return `Some(val as u32)` (low 32 bits for `hyprland-toplevel-export-v1`).
  - `pub fn normalize_shm_pixels(address: String, raw: &[u8], width: u32, height: u32, stride: u32, is_abgr: bool, opaque: bool, y_invert: bool, max_width: u32) -> Option<ExposeThumbnail>`: validate non-zero dims, `stride >= width * 4`, `raw.len() >= stride * height`. Output tightly packed BGRA8888 (`out_stride = out_w * 4`), swapping R/B when `is_abgr`, forcing alpha `255` when `opaque`, flipping Y when `y_invert`, and aspect-preserving downscaling when `max_width > 0 && width > max_width` (nearest or box sample, `out_h >= 1`).
  - `pub fn grid_columns(count: usize) -> usize`: `0..=1 => 1`, `2..=4 => 2`, `5..=9 => 3`, `_ => 4`.
  - `pub fn grid_next_index(current: usize, count: usize, cols: usize, dx: i32, dy: i32) -> usize`: clamp safely when `count == 0` -> `0`; move within grid rows/cols clamping to `0..count`.
  - `pub fn expose_focus_dispatcher(address: &str) -> Option<String>`: `hl.dsp.focus({ window = "address:<addr>" })` (only if `is_valid_window_address`).
  - `pub fn expose_unhide_dispatcher(address: &str, workspace_id: i32) -> Option<String>`: `hl.dsp.window.move({ workspace = <ws>, window = "address:<addr>", follow = false })`.
  - `pub fn expose_close_dispatcher(address: &str) -> Option<String>`: `hl.dsp.window.close({ window = "address:<addr>" })`.
- In `src/core/i18n.rs`:
  - `pub enum ExposeKey { TabWindows, TabHidden, EmptyWindows, EmptyHidden, CloseWindow }`
  - `pub fn expose_label(language: Language, key: ExposeKey) -> &'static str` with `En`/`Es`: `"Windows"`/`"Ventanas"`, `"Hidden"`/`"Ocultas"`, `"No open windows on this desktop"`/`"No hay ventanas abiertas en este escritorio"`, `"No hidden windows"`/`"No hay ventanas ocultas"`, `"Close window"`/`"Cerrar ventana"`.

## Constraints
- All `.rs` files <= 210 lines. Zero `.unwrap()`/`.expect()`/`panic!` in `src/`.
- `src/core/` must never import `gtk4`, `services`, or `ui`.
- Run `./tools/check-gates.sh` and commit cleanly on `feat/window-expose` with Conventional Commit.

## Tests Required
- `tests/expose_tests.rs`:
  - `parse_expose_context` splits active workspace vs `special:hidden`, filters unmapped / `com.orion.Shell` / empty, sorts by `focusHistoryID`, handles corrupt JSON gracefully.
  - `parse_window_handle` parses 64-bit hex to low 32-bit `u32` and rejects malformed addresses.
  - `normalize_shm_pixels` verifies ABGR->BGRA swap, opaque alpha=255, `y_invert`, aspect-preserving downscale, and rejects truncated buffers / invalid strides.
  - `grid_columns`, `grid_next_index` (edges + empty), dispatcher builders (valid + injection rejected), and `expose_label` in `En` & `Es`.
