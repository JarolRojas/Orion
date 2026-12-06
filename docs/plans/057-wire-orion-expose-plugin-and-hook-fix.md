# Plan 057: Fix Exact Hook Matching in `orion-expose` & Wire `hyprland.lua` + `install.sh`

## Goal
Fix substring hook matching and minor guards in `plugins/orion-expose/`, load `orion-expose.so` in `hypr/hyprland.lua`, route `Super+Tab` to the native C++ plugin (with Lua fallback), and add automatic build/install to `install.sh`.

## Exact Files
- Edit `plugins/orion-expose/main.cpp`
- Edit `plugins/orion-expose/expose.cpp`
- Edit `hypr/hyprland.lua`
- Edit `hypr/orion_expose.lua`
- Edit `install.sh`

## Contracts & Signatures
- `plugins/orion-expose/main.cpp`:
  - In `hookRenderer(const std::string& name, bool scene, const void* callback)`: require exact function name match `match.demangled.contains(name + "(")` so `findFunctionsByName("renderWorkspaceWindows")` never accidentally hooks `renderWorkspaceWindowsFullscreen`.
- `plugins/orion-expose/expose.cpp`:
  - In `scaledBox`: call `.round()` on the returned `CBox` to avoid subpixel seams on fractional scaling.
  - In `beginClose`: call `if (m_monitor) g_pHyprRenderer->damageMonitor(m_monitor);`.
  - In `onKeyboardKey`: guard `if (m_monitor) g_pHyprRenderer->damageMonitor(m_monitor);`.
- `hypr/hyprland.lua`:
  - Right below `orion_bars_path` (lines 42–46), load `~/.local/share/orion/plugins/orion-expose.so` if readable via `pcall(hl.plugin.load, orion_expose_path)`.
  - Inside `hl.on("hyprland.start", ...)` (line 322), also fallback-load `orion-expose.so` if `not (hl.plugin and hl.plugin.orion_expose) and orion_expose_file`.
- `hypr/orion_expose.lua`:
  - In `M.setup(mainMod, vars)` line 313: bind `mainMod .. " + Tab"` to call `hl.plugin.orion_expose.toggle()` when `hl.plugin and hl.plugin.orion_expose and hl.plugin.orion_expose.toggle` is present, else fall back to `M.toggle(vars)`.
- `install.sh`:
  - Add `build_and_install_orion_expose()` mirroring `build_and_install_orion_bars()` (`make -C "$REPO_DIR/plugins/orion-expose"` -> `install -Dm755 ... "$DATA_DIR/plugins/orion-expose.so"`, bilingual `en`/`es` messages) and invoke it right after `build_and_install_orion_bars`.

## Constraints
- Verify `make -C plugins/orion-expose` (0 errors, 0 warnings), `luac -p hypr/hyprland.lua hypr/orion_expose.lua`, `bash -n install.sh`, and `./tools/check-gates.sh`.
- Do NOT commit `orion-expose.so` or `tools/run-coder.sh`. Commit cleanly on `feat/window-expose` (no amend, no push).
