# Plan 066: Walk Ancestor Dirs for Icon Resolution & Use WORKSPACE_WINDOWS Scene Mode

## Goal
Fix two small details spotted during audit of `3aaee2d`:
1. In `plugins/orion-expose/icons.cpp`, `iconResolution()` only checked `path.parent_path().filename()` (which is `"apps"` in `/usr/share/icons/hicolor/256x256/apps/com.mitchellh.ghostty.png`), returning `0` and leaving blurry `16x16` PNGs selected.
2. In `plugins/orion-expose/expose.cpp`, off-workspace snapshots should also call `g_pHyprRenderer->makeSnapshotFB(window, Render::eSceneMode::WORKSPACE_WINDOWS)` so Hyprland's `resolveWindowPresentation` ignores `workspaceVisible == false` on inactive workspaces.

## Files to Edit
1. `plugins/orion-expose/icons.cpp`
   - Update `iconResolution(const fs::path& path)` to walk ancestor directories (`for (auto current = path.parent_path(); !current.empty() && current != current.root_path(); current = current.parent_path())`), returning the first parsed `NxN` (doubled if `@2` is present) so `.../256x256/apps/com.mitchellh.ghostty.png` resolves to `256`.
2. `plugins/orion-expose/expose.cpp`
   - Include `<hyprland/src/render/scene/SceneSelection.hpp>`.
   - In `COrionExpose::onRenderPre`, when `offWorkspace` is true, call `g_pHyprRenderer->makeSnapshotFB(window, Render::eSceneMode::WORKSPACE_WINDOWS)` (still keeping the temporary `m_forceRendering`, `m_alpha`, and `m_renderOffset` save/restore around it), and `g_pHyprRenderer->makeSnapshotFB(window)` when on the active workspace.

## Verification & Commit
- Run `make -C plugins/orion-expose clean && make -C plugins/orion-expose` (0 errors, 0 warnings under `-Wall -Wextra -Wpedantic`).
- Run `./tools/check-gates.sh` (must exit 0).
- Stage ONLY `plugins/orion-expose/icons.cpp` and `plugins/orion-expose/expose.cpp` (never `.so` or `docs/`).
- Commit with `fix(expose): use WORKSPACE_WINDOWS snapshot mode and full icon resolution`.
