# Plan 019 (Claude Escalation) — Authentic macOS Frosted Glassmorphism for Toast & Hyprland Blur

## Original Task & Goal
Make Orion's Toast (`orion-osd`) unmistakably feel like authentic macOS frosted glassmorphism (crystal translucency, specular sheen, luminous rim, rich background blur, and crisp text legibility without looking like a flat dark pill).

## What Kimi Already Tried (Commits + Gaps)
- Commit `9f2f8d6` (`[T-016]`): Increased `blur_size = 10`, `blur_passes = 4`, and raised `@orion_surface_elevated` alpha to `0.62`, which made the pill look too opaque/flat instead of translucent frosted glass.

## User's Latest Explanation
- "bien, siento que no es tan glassmorphism, quiero sentirlo mas"

## Exact Files & Design Spec
1. `hypr/orion_vars.lua`:
   - Set `blur_size = 12` and `blur_passes = 4`.
2. `hypr/hyprland.lua`:
   - In `decoration.blur`: add macOS frosted glass optical parameters (all verified in `/usr/share/hypr/stubs/hl.meta.lua`):
     - `size = vars.blur_size`
     - `passes = vars.blur_passes`
     - `vibrancy = 0.35`
     - `vibrancy_darkness = 0.2`
     - `contrast = 1.12`
     - `brightness = 1.08`
     - `noise = 0.018`
     - `new_optimizations = true`
     - keep `popups = false`, `special = true`.
   - In `hl.layer_rule` `orion-overlay-blur`: lower `ignore_alpha = 0.15` so translucent glass pixels (`0.26–0.38` alpha) always receive full GPU blur while `0.0` transparent rounded corners stay razor sharp.
3. `assets/styles/tokens.css`:
   - Add dedicated glass tokens alongside existing `@orion_*` tokens:
     - `@define-color orion_surface rgba(255, 255, 255, 0.10);`
     - `@define-color orion_surface_elevated rgba(22, 26, 36, 0.34);`
     - `@define-color orion_glass_top rgba(255, 255, 255, 0.22);`
     - `@define-color orion_glass_bottom rgba(20, 24, 34, 0.32);`
     - `@define-color orion_glass_rim rgba(255, 255, 255, 0.34);`
     - `@define-color orion_border rgba(255, 255, 255, 0.26);`
     - `@define-color orion_text_shadow rgba(0, 0, 0, 0.55);`
4. `assets/styles/osd.css` (ZERO literal colors — `@orion_*` tokens only):
   - Keep `window.orion-osd-window, window.orion-osd-window.background` fully transparent (`background-color: transparent; background-image: none; box-shadow: none;`).
   - Style `.orion-osd-pill` with authentic frosted glass layering:
     - `background-color: @orion_surface_elevated;`
     - `background-image: linear-gradient(180deg, @orion_glass_top, @orion_glass_bottom);`
     - `border: 1px solid @orion_border;`
     - `box-shadow: inset 0 1px 0 @orion_glass_rim;` (stays strictly inside the pill — never clips as a dark box!)
     - `border-radius: 999px; padding: 10px 20px;`
   - Style `.orion-osd-label` with `color: @orion_text_primary; font-weight: 600; text-shadow: 0 1px 3px @orion_text_shadow;` so text pops crisply over any light or dark blurred window.
   - Style `.orion-osd-icon` with `color: @orion_text_primary;` (clean monochrome Apple glass look, or `@orion_accent` with subtle contrast).

## Constraints
- Zero literal colors (`#hex`, `rgb()`, `rgba()`) in `assets/styles/osd.css`.
- Native Hyprland 0.57.2 Lua API only.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, commit `style(osd): authentic macOS frosted glassmorphism with specular highlight and vibrant blur`, never push.
