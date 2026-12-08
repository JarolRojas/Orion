# Plan 068: Per-Desktop Hidden Window Drawers (`special:hidden-<id>`)

## Goal
Make hidden windows scoped per desktop (`special:hidden-<ws_id>`, e.g., `special:hidden-1`, `special:hidden-3`) across Hyprland Lua (`Super+H`, `Super+Shift+H`, titlebar minimize), Window Menu (`orion window-menu`), and Exposé (`Super+Tab` and `Super+Shift+Tab`).

## Files to Edit / Create
1. `hypr/hyprland.lua`
   - Add `local function is_hidden_workspace(name)` matching `name == "special:hidden" or name:sub(1, 15) == "special:hidden-"`.
   - Add `_G.orion_hide_window = function()`: gets active `win`, active `mon`, and `ws = mon and mon.active_workspace`; if `win` exists, `ws and ws.id`, and `not (win.workspace and is_hidden_workspace(win.workspace.name))`, dispatch `hl.dsp.window.move({ workspace = "special:hidden-" .. tostring(ws.id), follow = false })`.
   - Update `_G.orion_unhide_window` to check `is_hidden_workspace(win.workspace.name)`.
   - Update the yellow `hyprbars` minimize button action to `"hyprctl dispatch 'orion_hide_window'"`.
   - Update `mainMod + H` to call `_G.orion_unhide_window()` when `is_hidden_workspace(win.workspace.name)`, else `_G.orion_hide_window()`.
   - Update `mainMod + SHIFT + H` to toggle `drawer = "hidden-" .. tostring(ws.id)` (`"special:" .. drawer`) and show the localized toast when opening.
   - Add `hl.on("workspace.active", ...)` that closes any open `special:hidden*` drawer on the active monitor if it does not match `"special:hidden-" .. tostring(ws.id)`.
2. `plugins/orion-expose/expose.cpp`
   - Add helpers `isHiddenWorkspace(name)`, `hiddenWorkspaceOwner(name)` (substring after `"special:hidden-"`), and `parsePositiveInt(str)`.
   - In `collectWindows()`: compute `activeHiddenName = "special:hidden-" + std::to_string(*activeWs->numberedID())` (when numbered). In `CURRENT_WORKSPACE` mode, `hidden = (wsAddr == activeHiddenName)`. In `ALL_WORKSPACES` mode, `hidden = isHiddenWorkspace(wsAddr)`, setting `item.workspaceName = hiddenWorkspaceOwner(wsAddr)` and `item.workspaceSortKey = parsePositiveInt(item.workspaceName)`.
   - In `renderOverride()`: show `wsBadgeTex` in `ALL_WORKSPACES` mode for both `MAIN` and `HIDDEN` tabs when `!item.workspaceName.empty()`.
   - In `activateWindow()`: when `isHiddenWorkspace(wsAddr)`, if `m_mode == EExposeMode::ALL_WORKSPACES` and `!owner.empty()`, call `Config::Actions::moveToWorkspace(owner, false, window)` (moving + switching to owner desktop), else move to `m_monitor->m_activeWorkspace`; then focus and raise.
3. `src/core/hyprland.rs`
   - Update `parse_active_window_state`: `state.hidden` is true when `/workspace/name` is `"special:hidden"` or starts with `"special:hidden-"`.
   - Update `window_action_dispatcher(WindowAction::Hide)` to return `"orion_hide_window"`.
4. `tests/window_menu_tests.rs`
   - Update `WindowAction::Hide` expected dispatcher to `"orion_hide_window"` (requirement explicitly changed by user; keep file <= 210 lines).
5. `tests/hyprland_tests.rs` (new, <= 60 lines)
   - Unit tests for `parse_active_window_state` covering `special:hidden-1`, `special:hidden-3`, legacy `special:hidden`, normal `"2"`, and malformed JSON.

## Verification & Commit
- Run `make -C plugins/orion-expose clean && make -C plugins/orion-expose` (0 errors, 0 warnings).
- Run `luac -p hypr/hyprland.lua` and `./tools/check-gates.sh` (exit 0, all `.rs` <= 210 lines).
- Stage ONLY the 5 files above (never `.so` or `docs/`).
- Commit with `feat(hidden): scope hidden window drawers per desktop`.
