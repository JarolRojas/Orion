# Plan 050: GTK4 Exposé Overlay UI, Glassmorphism CSS & `Super+Tab`

## Goal
Build Orion's macOS-glassmorphism GTK4 + `gtk4-layer-shell` Exposé overlay with `Windows` / `Hidden` segmented tabs, live thumbnails, hover close button, full keyboard/mouse navigation, CSS theme registration, and Hyprland `Super+Tab` binding.

## Exact Files
- Create `src/ui/expose/card.rs` (<= 210 lines)
- Create `src/ui/expose/mod.rs` (<= 210 lines)
- Create `assets/styles/expose.css` (zero literal colors; `@orion_*` tokens only)
- Edit `src/ui/theme_loader.rs` (register `expose.css` in `reload()` and `styles_directory()`)
- Edit `src/ui/mod.rs` (add `pub mod expose;`, instantiate `ExposeOverlay`, wire `ToggleExpose`/`ExposeThumbnailReady`/`CloseExpose`, mutually hide with `WindowMenuPopup`)
- Edit `hypr/hyprland.lua` (add `expose` to `orion-overlay-blur` regex and bind `SUPER + Tab` to `$HOME/.local/bin/orion expose || orion expose`)

## Contracts & Signatures
- `src/ui/expose/card.rs`:
  - `pub struct CardWidget { pub root: gtk4::Overlay, pub button: gtk4::Button, picture: gtk4::Picture, fallback: gtk4::Box }`
  - `pub fn build_card(win: &ExposeWindow, selected: bool, language: Language, on_activate: impl Fn() + 'static, on_close: impl Fn() + 'static) -> CardWidget`:
    - `Overlay` (`.orion-expose-card-wrap`, plus `.orion-expose-card-selected` when `selected`) wrapping main `Button` (`.orion-expose-card`, `connect_clicked` -> `on_activate`) containing preview `Box` (`.orion-expose-preview`, `set_size_request(280, 168)`, `set_overflow(Overflow::Hidden)`) with `Picture` (`ContentFit::Contain`, hidden until thumbnail arrives) + fallback icon/class `Box` (`Image::from_icon_name`, fallback `"application-x-executable-symbolic"`), and ellipsized title `Label` (`.orion-expose-title`, tooltip = full title).
    - Top-right overlay close `Button` (`.orion-expose-close`, `window-close-symbolic`, tooltip = `expose_label(language, ExposeKey::CloseWindow)`, `connect_clicked` -> `on_close`).
  - `impl CardWidget { pub fn apply_thumbnail(&self, thumb: &ExposeThumbnail) }`: build `gdk::MemoryTexture::new(w, h, gdk::MemoryFormat::B8g8r8a8Premultiplied, &glib::Bytes::from_owned(thumb.pixels.clone()), thumb.stride as usize)`, set on `picture`, show `picture`, hide `fallback`.
- `src/ui/expose/mod.rs`:
  - `pub struct ExposeOverlay { ... }` with `pub fn new(application: &Application, actions: Sender<ShellAction>, language: Language, windowed: bool) -> Self`, `pub fn toggle(&self, context: ExposeContext)`, `pub fn apply_thumbnail(&self, thumb: ExposeThumbnail)`, `pub fn hide(&self)`.
  - Layer-shell: namespace `"orion-expose"`, `Layer::Overlay`, `KeyboardMode::Exclusive`, all 4 edges anchored (`--windowed` sets default size `1080x680`).
  - Layout: `Overlay` with full-screen `backdrop` (`GestureClick` -> `hide()`) + centered vertical `Box` containing:
    - Segmented pill switcher (`.orion-expose-tabs`) with `Windows (N)` / `Ventanas (N)` and `Hidden (M)` / `Ocultas (M)` buttons (`.orion-numeric`).
    - `ScrolledWindow` containing `gtk4::Grid` using `grid_columns(len)` (or centered `.orion-expose-empty` label when empty).
  - Never put a `Claimed`-on-`pressed` `GestureClick` on any ancestor of buttons.
  - On open: pick `Hidden` tab only if `windows.is_empty() && !hidden.is_empty()`, else `Windows`; present window; send `ShellAction::ExposeCapture(all_addresses)` (windows + hidden). Cache received `ExposeThumbnail`s by address across tab switches; on `hide()`, send `ShellAction::ExposeCapture(Vec::new())`.
  - Clicking close `×` sends `ShellAction::ExposeClose { address }`, removes item from local context, updates counts & grid without closing Exposé.
  - Keys (`EventControllerKey`): `Escape` or `Super+Tab` -> `hide()`; `Tab`/`ISO_Left_Tab` -> switch tab; Arrows -> `grid_next_index`; `Return`/`KP_Enter`/`space` -> activate selected (`hide()` + `ShellAction::ExposeActivate`).

## Constraints
- All `.rs` files <= 210 lines. Zero `.unwrap()`/`.expect()`/`panic!` in `src/`.
- `assets/styles/expose.css`: zero `#hex`/`rgb`/`rgba`; `@orion_*` tokens + `"Inter"` + `tabular-nums` + hover reveal on `.orion-expose-close`.
- Run `luac -p hypr/hyprland.lua` and `./tools/check-gates.sh`, then commit cleanly on `feat/window-expose`.
