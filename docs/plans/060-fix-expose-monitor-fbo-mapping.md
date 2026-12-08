# Plan 060: Fix Full-Monitor `makeSnapshotFB` Coordinate Mapping in `plugins/orion-expose/`

## Goal
Fix the root cause of windows appearing shrunken inside a much larger hover box: `g_pHyprRenderer->makeSnapshotFB(window)` renders the window at its original screen position inside a **full-monitor-sized** (`monitor->m_pixelSize`) transparent framebuffer, not a tightly cropped window FBO. Transform the drawn `CTexPassElement` box so the window sub-rect `(origBox.x, origBox.y, origBox.width, origBox.height)` maps 1:1 onto `current` (`lerpBox(origBox, targetBox, m_progress)`), and throttle live FBO refreshes to ~30 FPS (`33ms`) for silky-smooth animations.

## Exact Files
- Edit `plugins/orion-expose/expose.hpp`
- Edit `plugins/orion-expose/expose.cpp`

## Contracts & Signatures
- `plugins/orion-expose/expose.hpp`:
  - Add `decltype(Time::steadyNow()) m_lastSnapshot = Time::steadyNow() - std::chrono::seconds(1);` to `COrionExpose`.
- `plugins/orion-expose/expose.cpp`:
  - Add `constexpr double SNAPSHOT_INTERVAL_MS = 33.0;`.
  - In `beginOpen()`: reset `m_lastSnapshot = Time::steadyNow() - std::chrono::seconds(1);` so frame 0 captures immediately.
  - In `onRenderPre()`: refresh `makeSnapshotFB(window)` for items when any alive item has `!item.fb` OR `elapsedMs(m_lastSnapshot) >= SNAPSHOT_INTERVAL_MS` (updating `m_lastSnapshot = Time::steadyNow();`).
  - In `renderOverride()`:
    - Compute `const Vector2D texLogical = tex->m_size / scale;`.
    - Compute `const double sx = current.width / std::max(1.0, item.origBox.width);` and `const double sy = current.height / std::max(1.0, item.origBox.height);`.
    - Check `const bool isMonitorSized = std::abs(texLogical.x - monitor->m_size.x) <= 8.0 && std::abs(texLogical.y - monitor->m_size.y) <= 8.0;`.
    - If `isMonitorSized`:
      - `const CBox drawBox = { current.x - item.origBox.x * sx, current.y - item.origBox.y * sy, texLogical.x * sx, texLogical.y * sy };`
      - `textureData.box = scaledBox(drawBox, scale);`
    - Else if `std::abs(texLogical.x - item.fullSize.x) <= 6.0 && std::abs(texLogical.y - item.fullSize.y) <= 6.0`:
      - keep the existing `padLeft`/`padTop`/`padRight`/`padBottom` expanded `drawBox`.
    - Else:
      - `textureData.box = box;`
    - Keep `textureData.round = 0;`, hover `CBorderPassElement` tightly on `box = scaledBox(current, scale)`, and hover `×` close button on `scaledBox(closeButtonBox(current), scale)`.
  - Ensure `collectWindows()` uses `mainBox + getFullWindowReservedArea()` (monitor-local) as `item.origBox` so `(item.origBox.x, item.origBox.y)` matches the exact position where Hyprland renders the window (and `orion-bars` titlebar) inside the full-monitor FBO.

## Constraints
- Verify `make -C plugins/orion-expose clean && make -C plugins/orion-expose` compiles with 0 errors and 0 warnings (`-Wall -Wextra -Wpedantic`), and `./tools/check-gates.sh` passes.
- Do NOT commit `orion-expose.so`. Commit cleanly on `feat/window-expose` (no amend, no push).
