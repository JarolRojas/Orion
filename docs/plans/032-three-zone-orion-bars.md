# Plan 032 — Three-Zone `orion-bars` Titlebar Plugin (`alignment = "right"`) & Menu Polish

## Goal
Patch vendored `plugins/orion-bars/` (upstream `hyprbars`) to support per-button `alignment = "left" | "right"` so floating windows have 3 clean zones (left: red/yellow/green macOS buttons | center: window title | right: subtle `···` button opening `orion window-menu`), center `WindowMenuPopup`, and build/install `orion-bars.so` in `install.sh`.

## Exact Files
- `plugins/orion-bars/globals.hpp` — add `std::string alignment = "";` to `SHyprButton`.
- `plugins/orion-bars/main.cpp` — in `newLuaButton`, read optional `alignment` string field from Lua table (`lua_getfield(L, 1, "alignment"); if (lua_isstring(L, -1)) button.alignment = lua_tostring(L, -1);`).
- `plugins/orion-bars/barDeco.cpp` — add `static bool isButtonRight(const SHyprButton& b, bool defaultRight)` (`"right"` -> true, `"left"` -> false, else `defaultRight`) and use independent `leftOffset` + `rightOffset` in `doButtonPress`, `renderBarButtons`, `renderBarButtonsText`, and `damageOnButtonHover`.
- `plugins/orion-bars/Makefile` — set `TARGET = orion-bars.so` and fix recipe `$(CXX) $(CXXFLAGS) $(LDFLAGS) $(EXTRA_FLAGS) $(INCLUDES) $^ -o $@ $(LIBS)` (remove invalid `$>`).
- `hypr/hyprland.lua` — load `~/.local/share/orion/plugins/orion-bars.so` via `pcall(hl.plugin.load, ...)` if present, remove `hyprpm reload -n` autostart (so upstream `hyprbars` doesn't collide), and add the 4th button on the right:
  `bg_color = "rgba(ffffff18)"`, `fg_color = "rgba(f5f7facc)"`, `size = 18`, `icon = "···"`, `action = "$HOME/.local/bin/orion window-menu || orion window-menu"`, `alignment = "right"`.
- `install.sh` — replace `setup_hyprbars()` (`hyprpm`) with `build_and_install_orion_bars()` compiling `make -C "$REPO_DIR/plugins/orion-bars"` (installs `orion-bars.so` -> `~/.local/share/orion/plugins/orion-bars.so` and disables upstream `hyprbars` via `hyprpm disable hyprbars 2>/dev/null || true` so there is no conflict).
- `src/ui/window_menu/mod.rs` — remove `Edge::Top`/`Edge::Left` anchors in `configure_surface` so `WindowMenuPopup` opens cleanly centered on screen, and ensure `Hide`, `MovePrevWorkspace`, `MoveNextWorkspace` have distinct `-symbolic` icons (`view-conceal-symbolic`, `go-first-symbolic`, `go-last-symbolic`).

## Constraints
- Max 210 physical lines per `.rs` file; zero `.unwrap()`/`.expect()`/`panic!()` in `src/`.
- Do NOT commit any compiled `.so` binary; keep `install.sh` `755`, bilingual `en`/`es`, zero emojis.
- Follow `CLAUDE.md` finish protocol: `cargo fmt`, `./tools/check-gates.sh`, stage `plugins/orion-bars/*` (source + Makefile only), `hypr/hyprland.lua`, `install.sh`, `src/ui/window_menu/mod.rs`, commit `feat(bars): add 3-zone orion-bars plugin with right-side window menu button`, never push.
