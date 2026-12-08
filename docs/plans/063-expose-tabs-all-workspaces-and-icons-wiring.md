# Plan 063: Wire Tabs, `Super+Shift+Tab` All-Workspaces Mode & Floating App Icons in `plugins/orion-expose/`

## Goal
Wire `icons.{hpp,cpp}` and `ui.{hpp,cpp}` into `expose.{hpp,cpp}` and `main.cpp` so `plugins/orion-expose/` supports segmented bilingual `Windows`/`Hidden` tabs, `Super + Shift + Tab` (all desktops ordered by workspace number + spatial position with full-text `"Escritorio N"`/`"Desktop N"` badges), floating pure app icons (half inside/half outside bottom-center), corner-straddling `×` close button (1/4 inside, 3/4 outside with sticky hover), and clean workspace switching / unhiding.

## Exact Files
- Edit `plugins/orion-expose/expose.hpp`
- Edit `plugins/orion-expose/expose.cpp`
- Edit `plugins/orion-expose/main.cpp`

## Contracts & Signatures
- `plugins/orion-expose/expose.hpp`:
  - `enum class EExposeMode { CURRENT_WORKSPACE, ALL_WORKSPACES };`
  - `enum class EExposeTab { MAIN, HIDDEN };`
  - Extend `SExposeItem`: `std::string title`, `std::string appID`, `std::string initialAppID`, `std::string workspaceName`, `int workspaceSortKey = 0`, `uint64_t stableID = 0`, `Vector2D sourceMonSize`, `SP<Render::ITexture> wsBadgeTex`, `SP<Render::ITexture> fallbackTex`.
  - Add `toggle(EExposeMode mode)`, `setLanguage(const std::string& lang)`, `CExposeIconCache m_icons`, tab bar cache (`m_tabBarTex` + cache key), `m_mode`, `m_tab`, `m_mainCount`, `m_hiddenCount`, `m_hoveredTab = -1`, `m_language = "en"`, `m_emptyTex`.
- `plugins/orion-expose/expose.cpp`:
  - Include `"icons.hpp"`, `"ui.hpp"`, `<hyprland/src/config/shared/actions/ConfigActions.hpp>`, `<hyprland/src/workspace/HLWorkspace.hpp>`.
  - `toggle(EExposeMode mode)`: check `DEBOUNCE_MS`; if `CLOSED` -> `beginOpen(mode)`; if `OPEN`/`OPENING` and `m_mode == mode` -> `beginClose(m_prevActive)`; if `OPEN`/`OPENING` and `m_mode != mode` -> switch `m_mode = mode`, `m_tab = EExposeTab::MAIN`, `m_lastToggle = now`, `collectWindows()`.
  - `collectWindows()`: scan `Desktop::windowState()->windows()` (skip `!w || !w->mapped() || w->isHidden() || !w->m_workspace`). Count `m_mainCount` (active workspace if `CURRENT_WORKSPACE`, else all `ws->type() == Workspace::eWorkspaceType::NORMAL`) and `m_hiddenCount` (`ws->addressableName() == "special:hidden"`). Populate `m_items` for current `m_tab`; use `winMon = w->m_monitor.lock() ?: m_monitor` for monitor-local `origBox` and `sourceMonSize = winMon->m_size`; read `w->metadata().title()`, `appID()`, `initialAppID()`, `stableID()`, and `ws->numberedID()` for `workspaceSortKey` + `ws->displayName()` for `workspaceName`. Sort by `(workspaceSortKey, floor(centerY/200), centerX, stableID)`.
  - `beginOpen(EExposeMode mode)`: open if `m_mainCount > 0 || m_hiddenCount > 0` (auto-switch to `EExposeTab::HIDDEN` if `m_mainCount == 0 && m_hiddenCount > 0`).
  - `onRenderPre()`: when refreshing `makeSnapshotFB(window)`, if `ws != m_monitor->m_activeWorkspace`, temporarily set `ws->m_forceRendering = true` and restore it right after. Only replace `item.fb` when the new snapshot has a valid texture.
  - `renderOverride()`: draw dim rect, cached top `makeTabBarTexture` at `scaledBox(tabRects.container, scale)`; if `m_items.empty()`, draw centered `makeEmptyStateTexture`; for each tile draw live mapped FBO (check `sourceMonSize` for `isMonitorSized`!) or cached `makeFallbackCardTexture`, accent border on hover/selected, full-text `makeWorkspaceBadgeTexture` at `(current.x + 10, current.y + 10)` when `m_mode == ALL_WORKSPACES && m_tab == MAIN`, pure app icon `m_icons.get(...)` at `scaledBox(appIconBox(current), scale)` (`m_progress > 0.35`), and corner `×` at `scaledBox(closeButtonBox(current), scale)` when `index == m_hoveredIdx && m_progress > 0.7`.
  - `updateHover()`: check `tabRects.mainTab`/`hiddenTab` first (`m_hoveredTab`); then keep `m_hoveredIdx` + `m_hoveredClose = true` if cursor is inside `closeButtonBox(currentOf(m_hoveredIdx))` (so outer 3/4 of `×` never drops hover!); else hit-test `tileAt(point)` & `closeButtonBox`; set cursor `"pointer"` when `m_hoveredTab >= 0 || m_hoveredIdx >= 0`.
  - `onMouseButton()`: left-click on tab switches `m_tab` + `collectWindows()`; left-click on `×` calls `window->sendClose()` + `removeWindow(window)`; left-click on tile calls `activateWindow(item.window)`; empty click calls `beginClose(m_prevActive)`.
  - `activateWindow(PHLWINDOWREF)`: if window is in `special:hidden`, call `finishCloseWithAction` -> `Config::Actions::moveToWorkspace(activeWs, false, w)` + `fullWindowFocus` + `raise`; if on another normal workspace, call `finishCloseWithAction` -> `Config::Actions::changeWorkspace(w->m_workspace)` + `fullWindowFocus` + `raise`; else `beginClose(ref)` (smooth zoom-back).
  - `onKeyboardKey()`: keep modifier/release pass-through! Plain `Tab` (no `HL_MODIFIER_META`) toggles `m_tab` + `collectWindows()`; `KEY_TAB + META + SHIFT` (debounced) calls `toggle(ALL_WORKSPACES)`; `KEY_TAB + META` (debounced) calls `toggle(CURRENT_WORKSPACE)`; `Enter` calls `activateWindow(...)`.
- `plugins/orion-expose/main.cpp`:
  - Include `<lua.h>` & `<lauxlib.h>` (`extern "C"`). Expose `hl.plugin.orion_expose.toggle`, `toggle_all`, `set_language` (reading `luaL_optstring(L, 1, "en")`), and dispatcher `orion:expose` (`arg == "all"` -> `ALL_WORKSPACES`).

## Constraints
- Verify `make -C plugins/orion-expose clean && make -C plugins/orion-expose` builds with 0 errors and 0 warnings (`-Wall -Wextra -Wpedantic`), and `./tools/check-gates.sh` passes.
- Do NOT commit `orion-expose.so`. Commit cleanly on `feat/window-expose` (no amend, no push).
