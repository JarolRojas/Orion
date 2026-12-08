# Plan 059: Activate Initial Selection on First Arrow Key & Enter Hover Fallback

## Goal
When Exposé opens with `m_selectedIdx = -1` (no idle border box), pressing any arrow key should select `m_hoveredIdx` (if >= 0) or `0` instead of staying at `-1`, and pressing `Enter` with `m_selectedIdx == -1` should activate `m_hoveredIdx` (or `m_prevActive`).

## Exact Files
- Edit `plugins/orion-expose/expose.cpp`

## Contracts & Signatures
- In `COrionExpose::onKeyboardKey`:
  - On `KEY_LEFT`/`KEY_RIGHT`/`KEY_UP`/`KEY_DOWN`:
    - If `m_selectedIdx < 0`: set `m_selectedIdx = (m_hoveredIdx >= 0 && m_hoveredIdx < static_cast<int>(m_items.size())) ? m_hoveredIdx : (m_items.empty() ? -1 : 0);`
    - Else: compute `m_selectedIdx = nextSlotIndex(slots, m_selectedIdx, dx, dy);`
  - On `KEY_ENTER`/`KEY_KPENTER`:
    - If `selectedWindow()` is non-null, `beginClose(selectedWindow())`; else if `m_hoveredIdx >= 0 && m_hoveredIdx < static_cast<int>(m_items.size())`, `beginClose(m_items[m_hoveredIdx].window)`; else `beginClose(m_prevActive)`.

## Constraints
- Run `make -C plugins/orion-expose` (0 errors, 0 warnings) and `./tools/check-gates.sh`.
- Do NOT commit `orion-expose.so`. Commit cleanly on `feat/window-expose` (no amend, no push).
