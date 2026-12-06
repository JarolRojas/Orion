# Plan 033 — Fix `orion-bars` `barDeco.cpp` Rounding for Hyprland 0.57.2 Headers

## Goal
Fix the 4 lines in `plugins/orion-bars/barDeco.cpp` where upstream `hyprland-plugins` main used Hyprland 0.58's `Math::SCornerRadii`, adapting it to Hyprland 0.57.2's `float` `presentation().rounding()` API.

## Exact Files
- `plugins/orion-bars/barDeco.cpp` — update lines 587–656 (`ROUNDING` and `scaledRounding` as `float`/`int` instead of `Math::SCornerRadii`).
- `plugins/orion-bars/Makefile` — remove `-Wno-c++11-narrowing` flag (unrecognized warning note on g++).

## Contracts & Behavior
In `plugins/orion-bars/barDeco.cpp`:
- Replace lines 587–592 with:
  ```cpp
  const auto RAWROUND       = PWINDOW->presentation().rounding();
  const auto ROUNDING       = RAWROUND == 0 ? 0.F : RAWROUND + (PRECEDENCE ? 0 : PWINDOW->presentation().borderSize());
  const int  scaledRounding = ROUNDING > 0 ? sc<int>(std::round(ROUNDING * pMonitor->m_scale)) - 2 : 0;
  ```
- Line 600: change `ROUNDING.max() * 3` -> `ROUNDING * 3`.
- Line 609 & line 656: change `if (ROUNDING.isRounded())` -> `if (ROUNDING > 0)`.

## Constraints
- Keep all per-button `alignment` logic untouched.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, commit `fix(bars): match Hyprland 0.57.2 float rounding API in orion-bars`, never push.
