# Plan 034 — Zero-Background `···` Hover & Authentic macOS Glass Window Menu

## Goal
Make the right-side `···` titlebar button have zero background with muted translucent dots that turn pure white on hover (`hover_fg_color` in `orion-bars`), and redesign `window_menu.css` + `src/ui/window_menu/mod.rs` into a sleek, compact macOS frosted-glass context menu (removing default GTK4 button boxes/borders and grouping items cleanly with subtle separators).

## Exact Files
- `plugins/orion-bars/globals.hpp` — add `bool hasHoverFg = false; CHyprColor hoverFgCol; SP<Render::ITexture> hoverIconTex;` to `SHyprButton`.
- `plugins/orion-bars/main.cpp` — in `newLuaButton`, parse optional `hover_fg_color` using `CLuaConfigColor` (if non-nil, set `button.hasHoverFg = true` and `button.hoverFgCol = parser.parsed()`).
- `plugins/orion-bars/barDeco.cpp` — in `renderBarButtonsText`: when `button.hasHoverFg && hovering`, lazily render `button.hoverIconTex` in `button.hoverFgCol` (same size/scale/font as `iconTex`) and draw `hoverIconTex` instead of `iconTex`; in `renderBarButtons`, skip `renderRect` if `color.a <= 0.001F`.
- `hypr/hyprland.lua` — update the right `···` button to `bg_color = "rgba(00000000)"`, `fg_color = "rgba(f5f7fa80)"`, `hover_fg_color = "rgb(ffffff)"`, `size = 18`, `icon = "···"`, `alignment = "right"`.
- `assets/styles/tokens.css` — add `@define-color orion_menu_bg rgba(18, 22, 32, 0.62);` and `@define-color orion_menu_hover rgba(255, 255, 255, 0.14);`.
- `assets/styles/window_menu.css` — ZERO literal colors (`@orion_*` only):
  - `window.orion-window-menu-window, window.orion-window-menu-window.background { background-color: transparent; background-image: none; box-shadow: none; }`
  - `.orion-window-menu-card`: sleek macOS popover (`padding: 6px; border-radius: 14px; background-color: @orion_menu_bg; background-image: linear-gradient(180deg, alpha(@orion_glass_top, 0.55), alpha(@orion_glass_bottom, 0.35)); border: 1px solid @orion_border; box-shadow: inset 0 1px 0 @orion_glass_rim; min-width: 210px;`).
  - `button.orion-menu-item`: strip ALL default GTK4 button chrome (`background-color: transparent; background-image: none; border: none; outline: none; box-shadow: none; border-radius: 8px; padding: 6px 10px; min-height: 0; color: @orion_text_primary; font-family: "Inter", sans-serif; font-size: 13px; font-weight: 500; transition: background-color 140ms ease;`).
  - `button.orion-menu-item:hover, button.orion-menu-item:focus`: `background-color: @orion_menu_hover;`.
  - `.orion-menu-icon`: `color: @orion_text_secondary; -gtk-icon-size: 14px;`.
  - `.orion-menu-sep`: `background-color: alpha(@orion_border, 0.45); min-height: 1px; margin: 4px 6px;`.
  - `button.orion-menu-item-danger` & `.orion-menu-item-danger .orion-menu-icon`: `color: @orion_danger;`, hover `background-color: alpha(@orion_danger, 0.18);`.
- `src/ui/window_menu/mod.rs` — add `.orion-menu-icon` class + `set_pixel_size(14)` to item icons, set compact `Box` spacing (`2px` vertical in card, `10px` horizontal in item), and insert subtle `.orion-menu-sep` separators between logical groups: `[ToggleFloat, SnapLeft, SnapRight, Center]` | `[Fullscreen, TogglePin, Hide]` | `[MovePrevWorkspace, MoveNextWorkspace]` | `[Close]`.

## Constraints
- Max 210 physical lines per `.rs` file; zero `.unwrap()`/`.expect()`/`panic!()` in `src/`; zero literal colors in `window_menu.css`.
- Follow `CLAUDE.md` finish protocol: `cargo fmt`, `./tools/check-gates.sh`, commit `style(window-menu): transparent hover dots and sleek macOS glass menu`, never push.
