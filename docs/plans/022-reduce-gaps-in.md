# Plan 022 — Reduce Tiled Window Inner Gap by 1px

## Goal
Reduce `gaps_in` by 1px (from `6` to `5`) in `hypr/orion_vars.lua`.

## Exact Files
- `hypr/orion_vars.lua` — change `gaps_in = 6` to `gaps_in = 5`.

## Constraints
- Leave all other variables untouched.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, commit `style(hyprland): reduce gaps_in from 6 to 5`, never push.
