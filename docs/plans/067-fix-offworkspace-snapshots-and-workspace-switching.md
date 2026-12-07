# Plan 067: Fix Off-Workspace Live Snapshots & Allow Workspace Switching in Exposé

## Goal
1. Fix off-workspace and `special:hidden` live previews in `plugins/orion-expose/` so `makeSnapshotFB(window)` renders the real window content (not fallback text cards or transparent frames) by temporarily swapping the monitor's active workspace and `workspace->setVisible(true)` around `makeSnapshotFB(window)`.
2. Allow switching workspaces while Exposé is open using `Super + Ctrl + Left/Right` (`r-1`/`r+1`) and `Super + 1..0` (`1`..`10`), staying in Exposé and showing the active desktop name in the main tab (`Escritorio N (K)` / `Desktop N (K)`).

## Files to Edit
1. `plugins/orion-expose/expose.hpp`
   - Add private helper `void switchWorkspace(const std::string& selector);` and member `bool m_switchingWorkspace = false;`.
2. `plugins/orion-expose/ui.hpp` & `plugins/orion-expose/ui.cpp`
   - Add `const std::string& workspaceName` parameter to `makeTabBarTexture(...)`:
     - When `allMode` is true: `"Todos los escritorios (N)"` (`es`) / `"All desktops (N)"` (`en`).
     - When `allMode` is false and `!workspaceName.empty()`: `"Escritorio " + workspaceName + " (N)"` (`es`) / `"Desktop " + workspaceName + " (N)"` (`en`), else fallback to `"Ventanas (N)"` / `"Windows (N)"`.
3. `plugins/orion-expose/expose.cpp`
   - Remove the unused `<hyprland/src/render/scene/SceneSelection.hpp>` include.
   - In `onRenderPre`: for each item, resolve `windowMonitor = window->m_monitor.lock()` (fallback `m_monitor`), check `isSpecial = workspace && workspace->type() == Workspace::eWorkspaceType::SPECIAL`, and `offWorkspace = workspace && (isSpecial ? windowMonitor->m_activeSpecialWorkspace != workspace : windowMonitor->m_activeWorkspace != workspace)`.
     - When `offWorkspace`: save `prevActive = windowMonitor->m_activeWorkspace`, `prevSpecial = windowMonitor->m_activeSpecialWorkspace`, `prevVisible = workspace->visible()`, `prevForce = workspace->m_forceRendering`, `prevAlpha = workspace->m_alpha ? workspace->m_alpha->value() : 1.0F`, `prevOffset = workspace->m_renderOffset ? workspace->m_renderOffset->value() : Vector2D{}`.
     - Temporarily set `windowMonitor->m_activeSpecialWorkspace = workspace` (if `isSpecial`) else `windowMonitor->m_activeWorkspace = workspace`, `workspace->setVisible(true)`, `workspace->m_forceRendering = true`, `workspace->m_alpha->value() = 1.0F`, `workspace->m_renderOffset->value() = {0.0, 0.0}`.
     - Always call `const auto snapshot = g_pHyprRenderer->makeSnapshotFB(window);` (default overload).
     - Immediately restore all 6 saved values after `makeSnapshotFB(window)`.
   - In `renderOverride`: pass `const std::string activeWsName = (m_monitor && m_monitor->m_activeWorkspace) ? m_monitor->m_activeWorkspace->displayName() : "";` into `tabKey` and `makeTabBarTexture(...)`.
   - Implement `switchWorkspace(const std::string& selector)`: set `m_switchingWorkspace = true`, call `Config::Actions::changeWorkspace(selector)`, set `m_switchingWorkspace = false`, clear `g_pSeatManager` keyboard & pointer focus, set `m_mode = EExposeMode::CURRENT_WORKSPACE`, `m_tab = EExposeTab::MAIN`, update `m_prevActive` to `m_monitor->m_activeWorkspace->getLastFocusedWindow()` (or reset), reset hover/selection/snapshot timer, call `collectWindows()`, and damage `m_monitor`.
   - In `onWorkspaceActive()`: return early if `m_inSnapshot || m_switchingWorkspace`.
   - In `onKeyboardKey()`: BEFORE plain arrow-key navigation:
     - If `(mods & Input::HL_MODIFIER_META) && (mods & Input::HL_MODIFIER_CTRL)` and `KEY_LEFT`/`KEY_RIGHT`: call `switchWorkspace(event.keycode == KEY_LEFT ? "r-1" : "r+1")`.
     - If `(mods & Input::HL_MODIFIER_META) && !(mods & Input::HL_MODIFIER_CTRL) && !(mods & Input::HL_MODIFIER_SHIFT)` and `KEY_1`..`KEY_9` or `KEY_0`: call `switchWorkspace("1".."10")`.
   - In `reset()`: reset `m_switchingWorkspace = false`.

## Verification & Commit
- Run `make -C plugins/orion-expose clean && make -C plugins/orion-expose` (0 errors, 0 warnings under `-Wall -Wextra -Wpedantic`).
- Run `./tools/check-gates.sh` (exit 0).
- Stage ONLY `plugins/orion-expose/{expose.hpp,expose.cpp,ui.hpp,ui.cpp}` (never `.so` or `docs/`).
- Commit with `fix(expose): capture off-workspace live snapshots and allow workspace switching`.
