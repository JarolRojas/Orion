# Plan 044 — Raise Floating Windows to Front on `Alt+Tab` / `Alt+Shift+Tab`

## Goal
Ensure cycling windows with `Alt + Tab` (and `Alt + Shift + Tab` backwards) raises the newly focused floating window to the top of the z-order stack instead of leaving it behind overlapping windows.

## Exact Files
- `hypr/hyprland.lua` — update the `ALT + Tab` binding (around line 273) to dispatch `hl.dsp.window.cycle_next()` followed by `hl.dsp.window.bring_to_top()`, and add `ALT + SHIFT + Tab` dispatching `hl.dsp.window.cycle_next("prev")` followed by `hl.dsp.window.bring_to_top()`.

## Contracts & Behavior
- Replace:
  ```lua
  hl.bind("ALT + Tab", hl.dsp.window.cycle_next())
  ```
  with:
  ```lua
  hl.bind("ALT + Tab", function()
      hl.dispatch(hl.dsp.window.cycle_next())
      hl.dispatch(hl.dsp.window.bring_to_top())
  end)
  hl.bind("ALT + SHIFT + Tab", function()
      hl.dispatch(hl.dsp.window.cycle_next("prev"))
      hl.dispatch(hl.dsp.window.bring_to_top())
  end)
  ```
- Leave all other bindings and rules in `hypr/hyprland.lua` untouched.

## Constraints
- Verify Lua syntax (`luac -p hypr/hyprland.lua` if permitted in shell; architect will also verify).
- Follow `CLAUDE.md` finish protocol: `./tools/check-gates.sh`, commit `fix(hyprland): raise floating window to top on Alt+Tab`, never push.
