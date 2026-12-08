# Plan 061: Deterministic Spatial Window Order & Non-Desyncing Modifier Handling in `plugins/orion-expose/`

## Goal
Fix two remaining runtime defects in `plugins/orion-expose/expose.cpp`:
1. Window order in Exposé changed depending on cursor position because `Desktop::windowState()->windows()` is ordered by Z-order/focus (`follow_mouse = 1`). Sort `m_items` deterministically by spatial position (with pointer-address tie-breaker) so the order is 100% independent of cursor/focus.
2. `Super + Tab` required two presses after the first use because `onKeyboardKey` set `info.cancelled = true` on `KEY_LEFTMETA` (`Super`) release and key releases, preventing Hyprland's XKB state machine from clearing the `Super` modifier. Clear seat focus on open and never cancel modifier keys or key releases.

## Exact Files
- Edit `plugins/orion-expose/expose.cpp`

## Contracts & Signatures
- Include `<hyprland/src/managers/SeatManager.hpp>` and `<cstdint>`.
- Add helper `bool isModifierKey(uint32_t keycode)` returning true for `KEY_LEFTMETA`, `KEY_RIGHTMETA`, `KEY_LEFTSHIFT`, `KEY_RIGHTSHIFT`, `KEY_LEFTCTRL`, `KEY_RIGHTCTRL`, `KEY_LEFTALT`, `KEY_RIGHTALT`, `KEY_CAPSLOCK`.
- In `COrionExpose::beginOpen()`:
  - Call `g_pSeatManager->setKeyboardFocus(nullptr);` and `g_pSeatManager->setPointerFocus(nullptr, {});` so no app receives stray keystrokes or clicks while Exposé is active.
- In `COrionExpose::finishClose()`:
  - After restoring focus/raise, call `g_pInputManager->simulateMouseMovement();` so pointer focus immediately returns to the window under the cursor.
- In `COrionExpose::collectWindows()`:
  - Before calling `relayout()`, sort `m_items` deterministically (independent of Z-order/cursor):
    - Group by coarse vertical row band `static_cast<int>(std::floor((box.y + box.height * 0.5) / 200.0))`, then by horizontal center `(box.x + box.width * 0.5)`, tie-breaking by `reinterpret_cast<uintptr_t>(item.window.get())`.
- In `COrionExpose::onKeyboardKey(const IKeyboard::SKeyEvent& event, Event::SCallbackInfo& info)`:
  - If `m_state == EExposeState::CLOSED`, return.
  - **CRITICAL:** If `event.state == WL_KEYBOARD_KEY_STATE_RELEASED || isModifierKey(event.keycode)`, return WITHOUT setting `info.cancelled = true` so Hyprland ALWAYS updates its XKB modifier state and never gets `Super` stuck!
  - Otherwise (non-modifier `WL_KEYBOARD_KEY_STATE_PRESSED`): set `info.cancelled = true;` and keep existing `KEY_ESC`, debounced `KEY_TAB + HL_MODIFIER_META`, arrows, `KEY_ENTER`/`KEY_KPENTER`, and `KEY_Q` handling.

## Constraints
- Verify `make -C plugins/orion-expose clean && make -C plugins/orion-expose` builds with 0 errors and 0 warnings (`-Wall -Wextra -Wpedantic`), and `./tools/check-gates.sh` passes.
- Do NOT commit `orion-expose.so`. Commit cleanly on `feat/window-expose` (no amend, no push).
