# Plan 018 — Stronger Frosted Glass Blur & Text Legibility on Toast

## Goal
Increase Hyprland Kawase blur strength and refine frosted glass opacity/font weight so toast letters are super crisp and readable over any background.

## Exact Files
- `hypr/orion_vars.lua` — increase `blur_size = 10` and `blur_passes = 4`.
- `assets/styles/tokens.css` — tune `@orion_surface_elevated` to `rgba(18, 21, 30, 0.62)` and `@orion_border` to `rgba(255, 255, 255, 0.20)`.
- `assets/styles/osd.css` — set `.orion-osd-label` `font-weight: 600` (keep zero literal colors).

## Constraints
- Zero literal colors (`#hex`, `rgb()`, `rgba()`) in `assets/styles/osd.css`.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, commit `style(osd): increase frosted glass blur and text contrast`, never push.
