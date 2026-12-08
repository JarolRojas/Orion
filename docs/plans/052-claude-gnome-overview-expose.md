# Plan 052 (Claude Master): Redesign Exposé to True GNOME Overview Layout

## Original Task & Goal
`Super + Tab` (`orion expose`) must behave like **GNOME Activities / Overview**: show all open windows of the active desktop in full across the entire screen, keeping each window's **real aspect ratio**, scaling them down smoothly just enough so every window fits without overlapping (no modal boxes, no dark card frames, no letterboxed thumbnail rectangles), with a subtle floating top `Windows` / `Hidden` pill switcher, hover close `×`, click/keyboard activation, and `Escape` / `Super + Tab` / backdrop dismissal.

## What Kimi & DeepSeek Already Built (Preserve Commits)
- Branch `feat/window-expose` (`[T-038]`): `f46d440` (`core/expose.rs`), `fee6948` (`services/expose*.rs`), `0510b90` (IPC/main wiring), `823380b` & `506fed2` (`ui/expose/*`, `assets/styles/expose.css`, `hypr/hyprland.lua`).
- **Why the user rejected it:** `ui/expose/{mod,card,render}.rs` rendered cramped uniform `280x168` dark framed cards with visible titles inside a `920x520` `ScrolledWindow` and low-res `640px` captures, feeling like a boxed thumbnail popup instead of GNOME spreading the real windows across the desktop.

## User's Latest Explanation (with GNOME Overview Screenshot)
"NO no, no me gusta ese diseño, yo quiero que sea como gnome al presionar 'super' que coge todas las ventanas y simplemente las muestra por completo, no crea nada nuevo, solo las coge y las mueve para mostrarlas, haciendolo un poco más pequeño para que quepa todo"
(Reference screenshot shows GNOME Overview: full-screen dimmed desktop, large borderless floating windows in their true proportions arranged in balanced centered rows — e.g. 2 windows on top row + 1 centered on bottom — floating circular app icon badge at bottom-center of each window, subtle `×` close on hover, tiny unobtrusive pill at top center.)

## Exact Files & Architecture Diagnosis
- Create `src/core/expose_layout.rs` (<= 210 lines, pure Rust, NO gtk4):
  - `pub struct ExposeSlot { pub address: String, pub x: i32, pub y: i32, pub width: i32, pub height: i32 }`
  - `pub fn parse_monitor_logical_size(monitors_json: &str) -> (i32, i32)`: parse focused monitor (fallback first, else `(1920, 1080)`), divide by `scale`, swap for vertical `transform` `1|3|5|7`.
  - `pub fn compute_gnome_layout(windows: &[ExposeWindow], mon_w: i32, mon_h: i32) -> Vec<ExposeSlot>`: usable area (`margin_x = 56`, `top = 74`, `bottom = 44`, `gap = 24`); try row counts `1..=windows.len().min(4)` partitioning windows into balanced rows by width; compute uniform scale `s <= 0.85` (using each window's real `width`/`height`, fallback `960x640` if `<=0`) that fits all rows inside usable area; pick row count maximizing `s`; center each row horizontally and center the full row stack vertically!
  - `pub fn slot_next_index(slots: &[ExposeSlot], current: usize, dx: i32, dy: i32) -> usize`: 2D spatial neighbor navigation using slot centers so arrows work intuitively across uneven centered rows (e.g. 2 top + 1 bottom).
- Edit `src/core/mod.rs` (`pub mod expose_layout;`) & `src/core/expose.rs` (add `pub monitor_width: i32, pub monitor_height: i32` with default `1920`/`1080` to `ExposeContext`; keep `parse_expose_context` signature & all existing tests passing!).
- Edit `src/services/expose.rs` & `src/services/expose_capture.rs`:
  - Populate `monitor_width`/`monitor_height` from `j/monitors` (socket or `hyprctl -j monitors`) in `query_expose_context*`.
  - Raise capture `max_width` from `640` to `1440` for crisp full-window scaling; log `tracing::debug!` if capture fails; ensure `capture_window_thumbnails` works reliably on Hyprland 0.57.2.
- Redesign `src/ui/expose/{mod,card,render,input}.rs` & `assets/styles/expose.css` (all `.rs` <= 210 lines, ZERO literal colors in CSS):
  - Replace `ScrolledWindow` + `Grid` with a full-screen `gtk4::Fixed` canvas over the clickable `backdrop` (using `compute_gnome_layout(windows, mon_w, mon_h)`).
  - Floating top-center minimal glass pill for `Windows (N)` / `Hidden (M)` (`margin_top = 16`).
  - **Borderless window tiles (`card.rs`):** NO outer card box, NO background fill, NO permanent bottom title bar! Render the window `Picture` (`ContentFit::Contain`, transparent bg, exact `slot.width x slot.height`, `Overflow::Hidden`, `border-radius: 12px`, soft GNOME drop shadow) directly as the clickable tile; show sleek glass fallback with icon+title only while loading or for uncapturable hidden windows; overlay a subtle circular app-icon badge at bottom-center (`valign = End, halign = Center`), hover-reveal title pill above badge, hover-reveal circular `×` close button (`@orion_danger` on hover) at top-right, and crisp `2px` `@orion_accent` highlight border on hover/selection.
  - Clicking empty space around/between windows hits `backdrop` and hides Exposé cleanly; never claim `pressed` on ancestors of buttons.
  - Update `input.rs` to use `slot_next_index` for arrow keys (store computed `slots` in `Inner`).

## Required Verification & Tests
- Add unit tests in `tests/expose_layout_tests.rs` (<= 210 lines): `parse_monitor_logical_size` (HiDPI + rotated + fallback), `compute_gnome_layout` (0, 1, 2, 3 uneven-aspect windows, 6 windows: non-overlapping, inside monitor bounds, aspect ratio preserved, centered rows), and `slot_next_index` across uneven rows.
- Keep ALL 36 existing tests passing unmodified; verify every `@orion_*` token in `expose.css` exists in `tokens.css`; run `./tools/check-gates.sh` and commit cleanly on `feat/window-expose` (no amend, no push).
