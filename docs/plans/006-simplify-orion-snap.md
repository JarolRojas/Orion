# Plan 006 — Simplify Floating Snap (Remove Combined Arrow Chords)

## Goal
Remove simultaneous two-arrow corner chord tracking from `hypr/orion_snap.lua`, keeping clean single-arrow floating snapping (`Up` maximize, `Left`/`Right` 50% full height, `Down` restore or center) and fixing integer rounding + `mon.reserved` index order.

## Exact Files
- `hypr/orion_snap.lua` — simplify to single-arrow press binds only.

## Contracts & Behavior
- Remove `held` table, `{ release = true, ignore_mods = true }` binds, and the 4 corner-quarter branches.
- In `usable_area(mon, gaps_out)`: map `mon.reserved` using Hyprland's `[left, top, right, bottom]` order (`left = reserved.left or reserved[1] or 0`, `top = reserved.top or reserved[2] or 0`, `right = reserved.right or reserved[3] or 0`, `bottom = reserved.bottom or reserved[4] or 0`).
- In `apply_geometry(x, y, w, h)`: pass `math.floor(...)` integers to `hl.dsp.window.resize({ x = ..., y = ..., relative = false })` and `hl.dsp.window.move({ x = ..., y = ..., relative = false })`.
- Keep exact behavior on press:
  - Tiled (`not win.floating`): `hl.dispatch(hl.dsp.window.move({ direction = dir }))`.
  - Floating: `up` -> full usable area; `left` -> left half full height; `right` -> right half full height; `down` -> restore `saved[win.address]` if present and clear it, else `hl.dispatch(hl.dsp.window.center())`.

## Constraints
- Native Hyprland Lua API only; do not modify `hypr/hyprland.lua`.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, commit with `refactor(hyprland): simplify floating snap to single-arrow actions`, never amend or push.
