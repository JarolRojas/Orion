# Plan 042 — Toast Frosted Glass Blur, Smooth Fade & Soft Outer Shadow

## Goal
Upgrade Orion's `orion-osd` toasts with all three requested diffusion effects: stronger creamy frosted-glass blur, smooth fade-in/fade-out layer animations, and a soft diffused outer drop shadow without clipping or Hyprland blur-ring artifacts.

## Exact Files
- `hypr/orion_vars.lua` — raise `blur_size` from `12` to `14` (keep `blur_passes = 4`).
- `hypr/hyprland.lua` — add smooth `fade` animations for layers (`layers`, `layersIn`, `layersOut`, `fadeLayersIn`, `fadeLayersOut`) and update `orion-overlay-blur` layer rule (`ignore_alpha = 0.28`, `animation = "fade"`).
- `assets/styles/tokens.css` — add `@define-color orion_osd_bg rgba(18, 22, 32, 0.40);` right after `orion_menu_bg`.
- `assets/styles/osd.css` — apply frosted `@orion_osd_bg` + glass sheen gradient, soft outer drop shadow + inset specular rim, and outer CSS `margin` so the drop shadow never clips.
- `src/ui/osd/mod.rs` — change `window.set_margin(Edge::Bottom, 64)` to `40` to compensate for the `24px` bottom shadow margin (keeping the pill at exact `64px` from monitor bottom).

## Contracts & Behavior
- `hypr/hyprland.lua`:
  - Replace the single `layers` animation line with:
    - `layers`: `speed = 3.81`, `bezier = "easeOutQuint"`, `style = "fade"`
    - `layersIn`: `speed = 3.0`, `bezier = "easeOutQuint"`, `style = "fade"`
    - `layersOut`: `speed = 2.4`, `bezier = "almostLinear"`, `style = "fade"`
    - `fadeLayersIn`: `speed = 2.8`, `bezier = "easeOutQuint"`
    - `fadeLayersOut`: `speed = 2.4`, `bezier = "almostLinear"`
  - In `orion-overlay-blur` `hl.layer_rule`: set `ignore_alpha = 0.28` and `animation = "fade"` (pill interior alpha is `0.42–0.50 > 0.28`; outer drop shadow peaks `<= 0.14 < 0.28`, avoiding blur cutoff halos; `.orion-window-menu-card` is `0.62 > 0.28`).
- `assets/styles/osd.css` (`.orion-osd-pill`):
  - `background-color: @orion_osd_bg;`
  - `background-image: linear-gradient(180deg, alpha(@orion_glass_top, 0.72), alpha(@orion_glass_bottom, 0.45));`
  - `box-shadow: inset 0 1px 1px @orion_glass_rim, 0 8px 22px 0 alpha(@orion_text_shadow, 0.42);`
  - `margin: 16px 24px 24px 24px;`
  - Keep existing `border`, `border-radius: 999px`, `color`, `font-family`, `padding`.
- Zero literal colors (`#hex`, `rgb(...)`, `rgba(...)`) in `assets/styles/osd.css`.

## Constraints
- Verify Lua syntax with `luac -p hypr/hyprland.lua hypr/orion_vars.lua`.
- Max 210 physical lines per `.rs` file; zero `.unwrap()`/`.expect()`/`panic!()` in `src/`.
- Follow `CLAUDE.md` finish protocol: `cargo fmt`, `./tools/check-gates.sh`, commit `style(osd): add frosted glass tint, smooth fade animations, and diffused shadow`, never push.
