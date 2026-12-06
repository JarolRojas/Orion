# Plan 012 (Claude Escalation) — Fix Invalid Notification Icon in hyprland.lua

## Original Task & Goal
Fix the runtime error at `hypr/hyprland.lua:169` when toggling `special:hidden` with `Super+Shift+H` so the subtle bilingual drawer notice renders cleanly without errors.

## What Kimi Already Tried (Commits + Gaps)
- Commit `c34ad7b` (`[T-012]`): Kimi passed `icon = -1` inside `hl.notification.create({ ... })` on line 169 of `hypr/hyprland.lua`.
- Gap: At runtime on Hyprland `0.57.2-2`, `hl.notification.create` rejects `icon = -1` as an invalid icon.

## User's Latest Explanation
- "sale un error en .config/hypr/hyprland.lua:169, comenta algo sobre que el icono es invalido o algo asi"

## Exact Files & Root Cause Diagnosis
- `hypr/hyprland.lua` — line 169–175 (`hl.notification.create(...)`).
- In `/usr/share/hypr/stubs/hl.meta.lua`, `HL.NotificationOptions.icon` is optional (`---@field icon? integer|string`); passing `-1` fails Hyprland's icon validation (Hyprland's Lua API expects either omitted `icon` or a non-negative/named icon like `"none"`/`"info"`). Omitting `icon` completely (and optionally wrapping `hl.notification.create` safely with `pcall` so a notification failure never breaks toggling `special:hidden`) solves it cleanly.

## Required Fix
- In `hypr/hyprland.lua` (`SUPER + SHIFT + H` callback):
  - Remove `icon = -1` from `hl.notification.create({ ... })` (keeping `text`, `timeout = 60000`, `color = "rgba(242832dd)"`, `font_size = 13`).
  - Wrap `hl.notification.create(...)` in `pcall` so `hidden_notice` is only stored when creation succeeds.

## Constraints
- Preserve all previous commits; follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, create a new Conventional Commit (`fix(hyprland): remove invalid icon=-1 from hidden drawer notification`), never amend or push.
