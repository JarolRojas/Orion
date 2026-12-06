# Plan 051: Fix Exposé CSS Tokens, Transparent Window Class, Grid Spacing & Windowed Guard

## Goal
Fix 5 visual/runtime defects caught in the Plan 050 audit: invalid CSS tokens (`@orion_fg`/`@orion_muted`), missing `orion-expose` window class & `--windowed` guard, invalid CSS `row-spacing`/`column-spacing`, close-button danger hover, and preview centering.

## Exact Files
- Edit `assets/styles/expose.css`
- Edit `src/ui/expose/mod.rs` (<= 210 lines)
- Edit `src/ui/expose/card.rs` (<= 210 lines)

## Contracts & Signatures
- `assets/styles/expose.css` (ZERO literal colors; ONLY tokens from `assets/styles/tokens.css`):
  - Replace EVERY `@orion_fg` with `@orion_text_primary` and EVERY `@orion_muted` with `@orion_text_muted`.
  - Match `window.orion-expose, window.orion-expose.background, scrolledwindow.orion-expose-scroll, scrolledwindow.orion-expose-scroll > viewport { background-color: transparent; background-image: none; border: none; box-shadow: none; }`.
  - Backdrop: `.orion-expose-backdrop { background-color: alpha(@orion_bg, 0.56); }`.
  - Tabs container `.orion-expose-tabs`: `background-color: @orion_menu_bg; border: 1px solid @orion_border; box-shadow: inset 0 1px 0 @orion_glass_rim;`.
  - Tabs buttons `.orion-expose-tabs button`: clear `background-image: none; box-shadow: none; outline: none;`, hover `background-color: @orion_menu_hover;`, `.selected` `background-color: alpha(@orion_accent, 0.30); color: @orion_text_primary;`.
  - Remove invalid CSS properties `column-spacing` and `row-spacing` from `.orion-expose-grid`.
  - Card `.orion-expose-card`: `background-color: @orion_menu_bg; background-image: linear-gradient(180deg, alpha(@orion_glass_top, 0.35), alpha(@orion_glass_bottom, 0.18)); border: 1px solid alpha(@orion_border, 0.65); box-shadow: inset 0 1px 0 @orion_glass_rim; outline: none;`.
  - Close button `.orion-expose-close`: clear `background-image: none; box-shadow: none;`, and on `.orion-expose-close:hover` use `background-color: alpha(@orion_danger, 0.82); border-color: @orion_danger; color: @orion_text_primary;`.
- `src/ui/expose/mod.rs`:
  - Add `window.add_css_class("orion-expose");` and `window.add_css_class("background");`.
  - Guard layer-shell setup with `if !windowed { ... } else { window.set_default_size(1080, 680); }`.
  - Set `scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);` and `scroll.set_propagate_natural_width(true); scroll.set_propagate_natural_height(true); scroll.set_max_content_height(720);`.
  - Set `grid.set_column_spacing(18); grid.set_row_spacing(18);`.
- `src/ui/expose/card.rs`:
  - Set `picture.set_hexpand(true); picture.set_vexpand(true);` and `fallback.set_hexpand(true); fallback.set_vexpand(true);`.
  - In fallback icon: resolve icon name from `win.class.to_lowercase()` via `gtk4::IconTheme::for_display(&display).has_icon(...)` if a default `gdk::Display` exists, else fallback to `"application-x-executable-symbolic"`.

## Constraints
- All `.rs` files <= 210 lines. Zero `.unwrap()`/`.expect()`/`panic!` in `src/`.
- Verify every `@orion_*` token used in `assets/styles/expose.css` exists in `assets/styles/tokens.css`.
- Run `./tools/check-gates.sh` and commit cleanly on `feat/window-expose`.
