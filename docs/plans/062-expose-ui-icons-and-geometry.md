# Plan 062: Exposé Icons, Tab Bar UI, Workspace Badge & Corner Geometry (`plugins/orion-expose/`)

## Goal
Add real app icon resolution (`icons.{hpp,cpp}`), Cairo/Inter tab bar + workspace badge + fallback card rendering (`ui.{hpp,cpp}`), and updated corner-straddling close button (1/4 inside, 3/4 outside) + half-outside bottom-center app icon geometry (`layout.{hpp,cpp}`) to `plugins/orion-expose/`.

## Exact Files
- Create `plugins/orion-expose/icons.hpp` & `plugins/orion-expose/icons.cpp`
- Create `plugins/orion-expose/ui.hpp` & `plugins/orion-expose/ui.cpp`
- Edit `plugins/orion-expose/layout.hpp` & `plugins/orion-expose/layout.cpp`
- Edit `plugins/orion-expose/Makefile`

## Contracts & Signatures
- `plugins/orion-expose/Makefile`:
  - Add `ui.cpp icons.cpp` to `SRC`.
  - Add `librsvg-2.0 gdk-pixbuf-2.0 gio-unix-2.0` to both `INCLUDES` (`pkg-config --cflags ...`) and `LIBS` (`pkg-config --libs cairo librsvg-2.0 gdk-pixbuf-2.0 gio-unix-2.0`).
- `plugins/orion-expose/layout.{hpp,cpp}`:
  - Set `MARGIN_TOP = 76.0`, `MARGIN_BOTTOM = 54.0` (keep `MARGIN_X = 56.0`, `GAP = 24.0`, `MAX_SCALE = 0.85`).
  - Update `closeButtonBox(const CBox& tileBox)` to `{ tileBox.x + tileBox.width - 14.0, tileBox.y - 14.0, 28.0, 28.0 }` (center on top-right corner: 1/4 inside, 3/4 outside).
  - Add `CBox appIconBox(const CBox& tileBox)` returning `{ tileBox.x + tileBox.width * 0.5 - 22.0, tileBox.y + tileBox.height - 22.0, 44.0, 44.0 }` (half inside, half outside at bottom-center).
- `plugins/orion-expose/icons.{hpp,cpp}`:
  - `class CExposeIconCache { public: SP<Render::ITexture> get(const std::string& appID, const std::string& initialAppID, int pxSize); void clear(); };`
  - Resolution order: match `.desktop` via `g_desktop_app_info_new` or scanning `/usr/share/applications` & `$HOME/.local/share/applications` (matching `StartupWMClass` or desktop stem case-insensitively) to get `Icon=` name (fallback to lowercase `appID`/`initialAppID`), then find `.svg` or `.png` in XDG icon dirs (`$HOME/.local/share/icons`, `/usr/share/icons/{Papirus-Dark,Papirus,Adwaita,breeze,hicolor}`, `/usr/share/pixmaps`).
  - Render into transparent `CAIRO_FORMAT_ARGB32` `pxSize x pxSize` surface with **NO background circle and NO border** (pure icon only!): SVG via `rsvg_handle_new_from_file` + `rsvg_handle_render_document`, PNG via `gdk_pixbuf_new_from_file_at_scale` copied as premultiplied BGRA. Fallback: clean minimal translucent glyph if no file found. Upload via `g_pHyprRenderer->createTexture(surface)` and cache by `(key, pxSize)`.
- `plugins/orion-expose/ui.{hpp,cpp}`:
  - `struct STabBarRects { CBox container; CBox mainTab; CBox hiddenTab; };`
  - `STabBarRects computeTabBarRects(double monW);` (centered at `y = 18.0`, `height = 38.0`, clean two-segment pill).
  - `SP<Render::ITexture> makeTabBarTexture(const STabBarRects& rects, double scale, bool spanish, bool allMode, bool hiddenActive, int mainCount, int hiddenCount, int hoveredTab);`:
    - Bilingual labels: `en` -> `"Windows (N)"` / `"All desktops (N)"` & `"Hidden (M)"`; `es` -> `"Ventanas (N)"` / `"Todos los escritorios (N)"` & `"Ocultas (M)"`.
    - Glassmorphism pill (`rgba(18,22,32,0.80)`, subtle border & top rim, active segment `rgba(138,162,255,0.32)`, text rendered cleanly via Cairo / `g_pHyprRenderer->renderText` with `"Inter"`).
  - `SP<Render::ITexture> makeWorkspaceBadgeTexture(const std::string& workspaceName, bool spanish, double scale);`: full-text pill `"Escritorio <name>"` (`es`) / `"Desktop <name>"` (`en`).
  - `SP<Render::ITexture> makeFallbackCardTexture(const std::string& title, const std::string& appID, int widthPx, int heightPx);`: clean frosted dark glass card (`rgba(18,22,32,0.82)`, `12px` rounded border) with centered title + appID.
  - `SP<Render::ITexture> makeEmptyStateTexture(bool hiddenTab, bool spanish, double scale);`: `"No hidden windows"` / `"No hay ventanas ocultas"` or `"No open windows"` / `"No hay ventanas abiertas"`.

## Constraints
- Verify `make -C plugins/orion-expose clean && make -C plugins/orion-expose` builds with 0 errors and 0 warnings (`-Wall -Wextra -Wpedantic`), and `./tools/check-gates.sh` passes.
- Do NOT commit `orion-expose.so`. Commit cleanly on `feat/window-expose` (no amend, no push).
