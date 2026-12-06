# Plan 056: Native Hyprland 0.57.2 C++ GPU-Scaled Live Exposé Plugin (`plugins/orion-expose/`)

## Goal
Build a native Hyprland 0.57.2 C++ plugin (`plugins/orion-expose/orion-expose.so`) delivering true macOS Mission Control / GNOME Overview: live GPU-scaled windows (zero app resizing, zero duplicate windows behind), smooth 200ms open/close zoom animation, full input interception (no typing/clicking into apps), `pointer` cursor on hover, and a hover-revealed circular `×` close button top-right of each window.

## Exact Files
- Create `plugins/orion-expose/Makefile` (same structure as `plugins/orion-bars/Makefile`, adding `cairo` to `pkg-config --cflags` and targeting `orion-expose.so`)
- Create `plugins/orion-expose/layout.hpp` & `plugins/orion-expose/layout.cpp`
- Create `plugins/orion-expose/expose.hpp` & `plugins/orion-expose/expose.cpp`
- Create `plugins/orion-expose/main.cpp`

## Contracts & Hyprland 0.57.2 Verified APIs
- `layout.{hpp,cpp}`:
  - `computeLayout(const std::vector<Vector2D>& sizes, double monW, double monH) -> std::vector<CBox>`: usable area (`marginX=56, marginTop=48, marginBottom=48, gap=24`), 1..=4 width-balanced contiguous rows, max uniform scale `<= 0.85`, rows centered horizontally & vertically.
  - `nextSlotIndex(const std::vector<CBox>& slots, int current, int dx, int dy) -> int`: 2D spatial neighbor selection.
  - `closeButtonBox(const CBox& tileBox) -> CBox`: `28x28` logical circle inset `10px` from top-right of `tileBox`.
- `expose.{hpp,cpp}` (`COrionExpose` singleton):
  - States `CLOSED | OPENING | OPEN | CLOSING`, 200ms `easeOutCubic` animation progress `t` via `Time::steadyNow()`, 150ms toggle debounce.
  - Each `SExposeItem`: `PHLWINDOWREF window`, `CBox origBox` (monitor-local logical from `win->getFullWindowBoundingBox()` translated by `-mon->m_position`), `CBox targetBox`, `SP<Render::IFramebuffer> fb`.
  - `onRenderPre(PHLMONITOR)`: if active on `pMonitor`, guard `m_inSnapshot = true`, advance animation (finishing close resets state, clears FBOs, resets cursor `"left_ptr"`, calls `Config::Actions::focus(w)` + `Desktop::windowState()->raise(w)`), and refresh live `item.fb = g_pHyprRenderer->makeSnapshotFB(w)` for every alive window (NEVER resizing any window!).
  - `renderOverride(Render::CRenderContext& ctx, PHLMONITOR pMonitor)`: draw subtle dim rect (`CHyprColor(0.05, 0.06, 0.09, 0.38f * t)`) over native wallpaper; draw each window (hovered/selected last) at `lerp(origBox, targetBox, t) * mon->m_scale`: soft shadow rect, live `fb->getTexture()` via `CTexPassElement` (`round = 12 * scale`), `2px` `#8aa2ff` `CBorderPassElement` on hover/selected, and cached Cairo `28x28` circular `×` button (`rgba(18,22,32,0.88)` normal, `#e06c75` danger red when hovering `×`) on hovered tile; call `g_pHyprRenderer->damageMonitor(pMonitor)` so windows animate & update live.
  - Input interception (`Event::bus()->m_events.input.*`, ALWAYS set `info.cancelled = true` when active so ZERO clicks/scroll/keystrokes leak into apps):
    - `mouse.move`: hit-test `closeButtonBox` & tiles via `g_pInputManager->getMouseCoordsInternal() - mon->m_position`, update `m_hoveredIdx`/`m_hoveredClose`, call `g_pHyprRenderer->setCursorFromName(m_hoveredIdx >= 0 ? "pointer" : "left_ptr", true)`.
    - `mouse.button` (`BTN_LEFT = 0x110`, `WL_POINTER_BUTTON_STATE_PRESSED`): on `×` -> `Config::Actions::closeWindow(w)` + remove & re-layout; on tile -> `beginClose(item.window)`; on empty space -> `beginClose(m_prevActive)`.
    - `mouse.axis`: cancel only.
    - `keyboard.key` (`WL_KEYBOARD_KEY_STATE_PRESSED`): `KEY_ESC` or (`KEY_TAB` with `g_pInputManager->getModsFromAllKBs() & Input::HL_MODIFIER_META`) -> `beginClose(m_prevActive)`; `KEY_LEFT`/`RIGHT`/`UP`/`DOWN` -> `nextSlotIndex`; `KEY_ENTER`/`KEY_KPENTER` -> `beginClose(selected)`; `KEY_Q` -> close hovered (or selected) & re-layout.
- `main.cpp`:
  - Hook both overloads of `Render::IHyprRenderer::renderWorkspaceWindows` AND `renderWorkspaceWindowsFullscreen` via `HyprlandAPI::findFunctionsByName` + `createFunctionHook` (pass through when `m_inSnapshot || !shouldOverride(pMonitor)`, else call `renderOverride`).
  - Register `HyprlandAPI::addLuaFunction(PHANDLE, "orion_expose", "toggle", ...)` and `HyprlandAPI::addDispatcherV2(PHANDLE, "orion:expose", ...)`.
  - Listen to `render.pre`, `input.mouse.{move,button,axis}`, `input.keyboard.key`, `window.{close,destroy}`, `workspace.active`. Cleanly unhook & release resources in `PLUGIN_EXIT()`.

## Constraints
- Verify `make -C plugins/orion-expose` builds `orion-expose.so` with 0 errors and 0 warnings, and `./tools/check-gates.sh` passes.
- Commit cleanly on `feat/window-expose` (do NOT commit `orion-expose.so` binary, already gitignored by `plugins/**/*.so`).
