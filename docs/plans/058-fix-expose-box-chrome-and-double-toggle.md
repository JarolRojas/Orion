# Plan 058: Remove Fake Box Chrome, Align Visible Window Bounds & Fix Double `Super+Tab`

## Goal
Fix three runtime defects in `plugins/orion-expose/`:
1. Remove the flat opaque `CRectPassElement` dark box behind every window and `textureData.round` clipping so only the real live window (with its native Hyprland rounded corners, titlebar, and soft shadow) floats cleanly over the desktop.
2. Compute layout, hover hit-testing, hover border, and top-right `×` close button against each window's real visible rect (`mainBox` + `getFullWindowReservedArea()`), expanding the `CTexPassElement` draw box only when the FBO texture includes outer shadow extents (`getFullWindowBoundingBox()`).
3. Fix needing two `Super+Tab` presses to open caused by `onKeyboardKey` closing Exposé on the very same `Super+Tab` keystroke that just opened it.

## Exact Files
- Edit `plugins/orion-expose/expose.hpp`
- Edit `plugins/orion-expose/expose.cpp`

## Contracts & Signatures
- `plugins/orion-expose/expose.hpp`:
  - In `SExposeItem`, store `Vector2D fullSize`, `double padLeft = 0`, `double padTop = 0`, `double padRight = 0`, `double padBottom = 0`, and `double origRounding = 12.0` alongside `origBox` (now the **visible** monitor-local box), `targetBox`, and `fb`.
  - Initialize `m_lastToggle` in `COrionExpose` to an epoch far enough in the past (e.g. `Time::steadyNow() - std::chrono::seconds(1)`) so the very first `Super+Tab` after plugin load is never debounced.
- `plugins/orion-expose/expose.cpp`:
  - Raise `DEBOUNCE_MS = 220.0`.
  - In `toggle()`: check `if (elapsedMs(m_lastToggle) < DEBOUNCE_MS) return;` BEFORE branching on `m_state`.
  - In `beginOpen()`: set `m_lastToggle = Time::steadyNow();`, set `m_selectedIdx = -1;` (no idle blue border until hovered or arrow-key navigated; pressing an arrow key when `m_selectedIdx < 0` selects `0` first!).
  - In `beginClose()`: set `m_lastToggle = Time::steadyNow();`.
  - In `onKeyboardKey()`: only close on `KEY_TAB && (mods & Input::HL_MODIFIER_META)` when `elapsedMs(m_lastToggle) >= DEBOUNCE_MS` (still set `info.cancelled = true` on all keys while active so zero keystrokes leak into apps).
  - In `collectWindows()`:
    - Compute `fullBox = window->getFullWindowBoundingBox()`, `mainBox = window->getWindowMainSurfaceBox()`, `reserved = window->getFullWindowReservedArea()`.
    - Build `visibleBox = { mainBox.x - reserved.topLeft.x - mon->m_position.x, mainBox.y - reserved.topLeft.y - mon->m_position.y, mainBox.width + reserved.topLeft.x + reserved.bottomRight.x, mainBox.height + reserved.topLeft.y + reserved.bottomRight.y }`.
    - Compute `padLeft = std::max(0.0, (mainBox.x - reserved.topLeft.x) - fullBox.x)`, `padTop = std::max(0.0, (mainBox.y - reserved.topLeft.y) - fullBox.y)`, `padRight = std::max(0.0, (fullBox.x + fullBox.width) - (mainBox.x + mainBox.width + reserved.bottomRight.x))`, `padBottom = std::max(0.0, (fullBox.y + fullBox.height) - (mainBox.y + mainBox.height + reserved.bottomRight.y))`, `fullSize = { fullBox.width, fullBox.height }`, `origRounding = std::max(0.0, static_cast<double>(window->presentation().rounding()))`.
  - In `renderOverride()`:
    - Remove the flat dark `CRectPassElement` (`shadowData`) completely!
    - For each item: compute `current = lerpBox(item.origBox, item.targetBox, m_progress)`, `ratioX = current.width / std::max(1.0, item.origBox.width)`, `ratioY = current.height / std::max(1.0, item.origBox.height)`.
    - Check `texSize = tex->m_size / scale`; if `std::abs(texSize.x - item.fullSize.x) <= 6.0 && std::abs(texSize.y - item.fullSize.y) <= 6.0`, draw `CTexPassElement` at expanded `drawBox = { current.x - item.padLeft * ratioX, current.y - item.padTop * ratioY, current.width + (item.padLeft + item.padRight) * ratioX, current.height + (item.padTop + item.padBottom) * ratioY }` scaled & rounded; else draw at `scaledBox(current, scale)`. Set `textureData.round = 0;` so native window rounding & shadow are untouched!
    - Draw subtle `CBorderPassElement` ONLY when `index == m_hoveredIdx || index == m_selectedIdx` tightly around `scaledBox(current, scale)` with `round = static_cast<int>(std::round(item.origRounding * ratioX * scale))` and `borderSize = std::max(2, static_cast<int>(std::round(2.0 * scale)))`.
    - Draw hover close `×` at `scaledBox(closeButtonBox(current), scale)` when `index == m_hoveredIdx && m_progress > 0.7`.

## Constraints
- Run `make -C plugins/orion-expose clean && make -C plugins/orion-expose` (0 errors, 0 warnings) and `./tools/check-gates.sh`.
- Do NOT commit `orion-expose.so`. Commit cleanly on `feat/window-expose` (no amend, no push).
