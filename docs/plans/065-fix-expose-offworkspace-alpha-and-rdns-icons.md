# Plan 065: Fix Off-Workspace Snapshot Alpha and Reverse-DNS App Icons

## Goal
Fix two bugs reported on Arch + Hyprland in `plugins/orion-expose/`:
1. Windows on inactive workspaces (and `special:hidden`) render transparent in `Super + Shift + Tab` because Hyprland's `workspaces` `fade` animation sets `workspace->m_alpha->value() = 0.0f` (and slide animations can set `workspace->m_renderOffset`).
2. Reverse-DNS app icons like Ghostty (`Icon=com.mitchellh.ghostty`) fall back to `"C"` because `fs::path(name).stem()` strips `.ghostty`, and PNG lookup previously took the first (often `16x16`) PNG found.

## Files to Edit
1. `plugins/orion-expose/expose.cpp`
   - In `COrionExpose::onRenderPre(PHLMONITOR monitor)`, when `workspace && workspace != m_monitor->m_activeWorkspace`:
     - Save `prevForce = workspace->m_forceRendering`, `prevAlpha = workspace->m_alpha ? workspace->m_alpha->value() : 1.0F`, and `prevOffset = workspace->m_renderOffset ? workspace->m_renderOffset->value() : Vector2D{}`.
     - Set `workspace->m_forceRendering = true`, and if non-null set `workspace->m_alpha->value() = 1.0F` and `workspace->m_renderOffset->value() = {0.0, 0.0}` right before `g_pHyprRenderer->makeSnapshotFB(window)`.
     - Immediately restore `workspace->m_forceRendering`, `workspace->m_alpha->value()`, and `workspace->m_renderOffset->value()` right after `makeSnapshotFB(window)`.
2. `plugins/orion-expose/icons.cpp`
   - Add a helper `stripImageExt(const std::string& value)` that strips ONLY `.svg`, `.png`, or `.xpm` (case-insensitive) from the end — never call `.stem()` on reverse-DNS icon names like `com.mitchellh.ghostty`.
   - In `findIcon(const std::string& name)`, compute `const std::string targetName = stripImageExt(direct.filename().string());` instead of `direct.stem().string()`.
   - In `findInDirectory(const fs::path& dir, const std::string& name)`, keep preferring `.svg` first, and among matching `.png` files (`lower(it->path().stem().string()) == lower(name)`), parse the `NxN` icon directory resolution (multiplying by `@2` if present, fallback `0`) and pick the highest-resolution `.png` so apps like Ghostty use `256x256`/`512x512` instead of `16x16`.

## Verification & Commit
- Run `make -C plugins/orion-expose clean && make -C plugins/orion-expose` (0 errors, 0 warnings under `-Wall -Wextra -Wpedantic`).
- Run `./tools/check-gates.sh` (must exit 0).
- Stage ONLY `plugins/orion-expose/expose.cpp` and `plugins/orion-expose/icons.cpp` (never `.so` or `docs/`).
- Commit with `fix(expose): render off-workspace alpha and reverse-DNS icons`.
