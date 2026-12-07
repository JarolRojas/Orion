# Plan 064: Wire Super+Shift+Tab, Language Sync, librsvg, and Layout Polish

## Goal
Wire `Super + Shift + Tab` (`toggle_all`) and `set_language(vars.language)` in Hyprland Lua, add `librsvg` to `install.sh`, and polish 3 small C++ layout/counter details found during audit so the tab bar clears Orion's 32px top bar and row spacing clears floating icons/close buttons.

## Files to Edit
1. `hypr/hyprland.lua`
   - Right after loading `orion-expose.so` (around line 54), sync Orion's language into the plugin:
     ```lua
     if hl.plugin and hl.plugin.orion_expose and hl.plugin.orion_expose.set_language then
         pcall(hl.plugin.orion_expose.set_language, vars.language)
     end
     ```
2. `hypr/orion_expose.lua`
   - In `M.setup(mainMod, vars)` right after the `mainMod .. " + Tab"` binding, bind `mainMod .. " + SHIFT + Tab"` to call `hl.plugin.orion_expose.toggle_all()` if available, falling back to `M.toggle(vars)`.
3. `install.sh`
   - In `install_dependencies()`, add `librsvg` to the `packages=(...)` array (right next to `gtk4-layer-shell`).
4. `plugins/orion-expose/ui.cpp`
   - In `computeTabBarRects(double monW)`, move the tab bar `y` from `18.0` to `44.0` so it clears Orion's 32px top bar clock cleanly.
5. `plugins/orion-expose/layout.cpp`
   - Increase `MARGIN_TOP` from `76.0` to `98.0` (clearance below the `y=44..82` tab bar + top-right close button).
   - Increase `GAP` from `24.0` to `36.0` so row-1's bottom-center floating app icon never overlaps row-2 tiles or close buttons.
6. `plugins/orion-expose/expose.cpp`
   - In `renderOverride`, set `tabData.a = static_cast<float>(m_progress);` so the top tab bar fades smoothly during open/close animations.
   - In `removeWindow`, decrement `m_mainCount` (if `m_tab == EExposeTab::MAIN`) or `m_hiddenCount` (if `m_tab == EExposeTab::HIDDEN`) clamped at `>= 0` before checking `m_items.empty()`, so the tab counter updates immediately when closing a tile.

## Verification & Commit
- Run `make -C plugins/orion-expose clean && make -C plugins/orion-expose` (0 errors, 0 warnings).
- Run `luac -p hypr/hyprland.lua hypr/orion_expose.lua` and `bash -n install.sh`.
- Run `./tools/check-gates.sh` (must exit 0).
- Stage ONLY the 6 edited files above (never `.so` or `docs/`).
- Commit with `feat(expose): wire Super+Shift+Tab, language sync, and layout polish`.
