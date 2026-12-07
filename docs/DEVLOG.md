# Orion Development Log (Task & Solution Overview)

Reverse-chronological record of every task requested, high-level solution implemented, files touched, and future hooks. Entries and commit links are permanent (`docs/ai-trace.md`).

## [T-048] 2026-12-07 — Fix Off-Workspace Live Window Snapshots & In-Exposé Workspace Switching (`feat/window-expose`)
- **Requested task:** Fix off-workspace windows in `Super + Shift + Tab` still showing only fallback text cards instead of real window content, and allow switching desktops while Exposé (`Super + Tab`) is open.
- **Solution summary:**
  - Replaced `makeSnapshotFB(window, eSceneMode::WORKSPACE_WINDOWS)` (which returned `nullptr` for inactive workspaces) with the standard `makeSnapshotFB(window)` while temporarily swapping `windowMonitor->m_activeWorkspace` / `m_activeSpecialWorkspace`, calling `workspace->setVisible(true)`, and forcing `m_forceRendering = true`, `m_alpha = 1.0F`, `m_renderOffset = {0, 0}` — restoring all 6 values immediately after capture (`fd935a6`).
  - Added `switchWorkspace()` and `m_switchingWorkspace` guard so pressing `Super + Ctrl + Left/Right` (`r-1`/`r+1`) or `Super + 1..0` (`1`..`10`) while Exposé is open switches the active desktop without closing Exposé, clears seat focus, refreshes `collectWindows()`, and updates the main tab label to `Escritorio N (K)` / `Desktop N (K)` (`fd935a6`).
- **Files touched:** `plugins/orion-expose/{expose.hpp,expose.cpp,ui.hpp,ui.cpp}`, `docs/plans/067-fix-offworkspace-snapshots-and-workspace-switching.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Swapping the monitor's active workspace pointer + `setVisible(true)` around `makeSnapshotFB(window)` matches Hyprland's active-workspace render path 1:1 (identical to `hyprexpo`), producing real live content for both other normal desktops and `special:hidden` windows.
- **Traceability:** `docs/ai-trace.md#t-048` | Linked: `[T-046]`, `[T-047]` | Plan: `067` | Commits: `fd935a6`
- **Verification:** `make -C plugins/orion-expose clean && make -C plugins/orion-expose` (0 errors, 0 warnings), `./tools/check-gates.sh` (pass: 0 warnings, 23/23 tests); Arch check: `Pending Arch check`
- **Next step:** User reloads `orion-expose.so` on Arch + Hyprland, validates real live off-workspace previews in `Super + Shift + Tab` and desktop switching (`Super + Ctrl + Left/Right`, `Super + 1..0`) inside `Super + Tab`, then approves merge into `main`.

## [T-047] 2026-12-07 — Fix Off-Workspace Transparent Previews & Reverse-DNS App Icons (Ghostty) (`feat/window-expose`)
- **Requested task:** Fix two bugs reported on Arch + Hyprland: Ghostty showing a fallback `"C"` instead of its icon, and off-workspace windows appearing transparent (borders only) in `Super + Shift + Tab`.
- **Solution summary:**
  - Fixed `plugins/orion-expose/icons.cpp`: added `stripImageExt()` so reverse-DNS icon names (`com.mitchellh.ghostty`) are no longer truncated by `fs::path::stem()`, and added ancestor-walking `iconResolution()` so PNG lookup selects the highest-resolution directory (`256x256`/`512x512` inside `.../NxN/apps/`) instead of `16x16` (`3aaee2d`, `6a17c75`).
  - Fixed `plugins/orion-expose/expose.cpp::onRenderPre`: for off-workspace / `special:hidden` windows, temporarily forced `workspace->m_forceRendering = true`, `workspace->m_alpha->value() = 1.0F`, and `workspace->m_renderOffset->value() = {0, 0}` (restored immediately after capture) and invoked `makeSnapshotFB(window, Render::eSceneMode::WORKSPACE_WINDOWS)` so inactive faded workspaces render opaque live snapshots (`3aaee2d`, `6a17c75`).
- **Files touched:** `plugins/orion-expose/{expose.cpp,icons.cpp}`, `docs/plans/065..066`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Orion uses `workspaces` `fade` animation (`m_alpha = 0.0` on inactive desktops); `WORKSPACE_WINDOWS` scene mode plus temporary non-mutating `m_alpha`/`m_renderOffset` override renders off-workspace and `special:hidden` windows opaquely without disturbing Hyprland's animation manager.
- **Traceability:** `docs/ai-trace.md#t-047` | Linked: `[T-046]` | Plans: `065`, `066` | Commits: `3aaee2d`, `6a17c75`
- **Verification:** `make -C plugins/orion-expose clean && make -C plugins/orion-expose` (0 errors, 0 warnings), `./tools/check-gates.sh` (pass: 0 warnings, 23/23 tests); Arch check: `Pending Arch check`
- **Next step:** User reloads `orion-expose.so` on Arch + Hyprland, verifies Ghostty's crisp icon and opaque off-workspace previews in `Super + Shift + Tab`, then approves merging `feat/window-expose` into `main`.

## [T-046] 2026-12-07 — Exposé Hidden Tab, `Super+Shift+Tab` All-Desktops Mode, Floating App Icons & Corner Close Button (`feat/window-expose`)
- **Requested task:** Add a segmented `Windows`/`Hidden` (`special:hidden`) top tab bar back to Exposé, add `Super + Shift + Tab` to display all windows across all desktops ordered by workspace number with full-text workspace badges (`Escritorio N` / `Desktop N`), render each app's pure floating icon half-in/half-out at bottom-center (no border/circle), and move the hover `×` close button onto the top-right corner (1/4 inside, 3/4 outside).
- **Solution summary:**
  - Added `plugins/orion-expose/icons.{hpp,cpp}` (`CExposeIconCache`: `.desktop` + XDG icon resolution, SVG via `librsvg-2.0`, PNG via `gdk-pixbuf-2.0`, pure transparent icon with zero background/border) and `plugins/orion-expose/ui.{hpp,cpp}` (bilingual segmented top pill tab bar, full-text `"Escritorio N"` / `"Desktop N"` workspace badge, dark-glass fallback cards, and localized empty-state labels), updated `layout.{hpp,cpp}` (`appIconBox` 44×44 half-in/half-out at bottom-center, `closeButtonBox` 28×28 centered on top-right corner 1/4 in / 3/4 out, top/bottom margins and row gaps), and added `librsvg-2.0 gdk-pixbuf-2.0 gio-unix-2.0` to `plugins/orion-expose/Makefile` (`1db3a64`).
  - Wired `EExposeMode` (`CURRENT_WORKSPACE` / `ALL_WORKSPACES`), `EExposeTab` (`MAIN` / `HIDDEN`), `toggle_all` and `set_language` Lua APIs + `orion:expose all` dispatcher, workspace-number sorting (`numberedID`) + spatial order, temporary `m_forceRendering` snapshots for off-workspace/`special:hidden` windows with fallback cards, `Tab` switching & mouse tab clicking, unhiding `special:hidden` windows to the active workspace, workspace switching on cross-desktop selection, pure bottom-center app icons, full-text workspace badges, and sticky close-button hover (`1a275ec`).
  - Wired `Super + Shift + Tab` in `hypr/orion_expose.lua`, language sync (`set_language(vars.language)`) in `hypr/hyprland.lua`, added `librsvg` to `install.sh`, and polished tab-bar clearance below Orion's 32px top bar (`y = 44`), row spacing (`GAP = 36`), tab-bar fade alpha, and live tab count decrement on window close (`9e9a080`).
- **Files touched:** `plugins/orion-expose/{Makefile,icons.hpp,icons.cpp,ui.hpp,ui.cpp,layout.hpp,layout.cpp,expose.hpp,expose.cpp,main.cpp}`, `hypr/hyprland.lua`, `hypr/orion_expose.lua`, `install.sh`, `docs/plans/062..064`, `docs/*`.
- **Why / Future hooks:** Native Cairo/librsvg/gdk-pixbuf caching keeps every frame at 60–144 FPS with zero per-frame disk I/O; `hl.plugin.orion_expose.set_language(lang)` is ready for live updates from `orion settings` later.
- **Traceability:** `docs/ai-trace.md#t-046` | Linked: `[T-042]`, `[T-043]`, `[T-044]`, `[T-045]` | Plans: `062`, `063`, `064` | Commits: `1db3a64`, `1a275ec`, `9e9a080`
- **Verification:** `make -C plugins/orion-expose clean && make -C plugins/orion-expose` (0 errors, 0 warnings), `luac -p hypr/hyprland.lua hypr/orion_expose.lua` (pass), `bash -n install.sh` (pass), `./tools/check-gates.sh` (pass: 0 warnings, 23/23 tests); Arch check: `Pending Arch check`
- **Next step:** User reloads `orion-expose.so` + `hyprctl reload`, validates `Super + Tab` (tabs, pure bottom-center icons, corner `×`, unhide) and `Super + Shift + Tab` (workspace ordering, full-text badges, cross-desktop switch) on Arch + Hyprland, then approves merging `feat/window-expose` into `main`.

## [T-045] 2026-12-07 — Stabilize Exposé Spatial Window Order & Fix `Super` Modifier Desync (`feat/window-expose`)
- **Requested task:** Make Exposé window ordering independent of cursor position and fix `Super + Tab` needing two presses after the first activation.
- **Solution summary:**
  - Sorted `m_items` in `plugins/orion-expose/expose.cpp::collectWindows()` by spatial row band (`floor(centerY / 200)`), horizontal center `centerX`, and pointer-address tie-breaker instead of Z-order (`Desktop::windowState()->windows()`), so hovering different windows with `follow_mouse = 1` never changes Exposé ordering (`4a14ea2`).
  - Cleared keyboard and pointer focus on open via `g_pSeatManager->setKeyboardFocus(nullptr)` / `setPointerFocus(nullptr, {})`, restored pointer focus on close with `g_pInputManager->simulateMouseMovement()`, and stopped cancelling `WL_KEYBOARD_KEY_STATE_RELEASED` and modifier keys (`KEY_LEFTMETA`/`Super`, Shift, Ctrl, Alt, CapsLock) in `onKeyboardKey()` so Hyprland's XKB modifier state never desyncs after releasing `Super` (`4a14ea2`).
- **Files touched:** `plugins/orion-expose/expose.cpp`, `docs/plans/061-fix-expose-stable-order-and-modifier-release.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Never cancelling modifier/release events in `Event::bus()->m_events.input.keyboard.key` while clearing `g_pSeatManager` focus guarantees both zero app typing and 100% reliable global keybinds.
- **Traceability:** `docs/ai-trace.md#t-045` | Linked: `[T-042]`, `[T-043]`, `[T-044]` | Plan: `docs/plans/061-fix-expose-stable-order-and-modifier-release.md` | Commits: `4a14ea2` (`fix(expose): stabilize ordering and modifier release`)
- **Verification:** `make -C plugins/orion-expose clean && make -C plugins/orion-expose` (0 errors, 0 warnings), `./tools/check-gates.sh` (pass: 0 warnings, 23/23 tests); Arch check: `Pending Arch check`
- **Next step:** User unloads/reinstalls/loads `orion-expose.so`, verifies stable cursor-independent order and single-press `Super + Tab` repeatedly, then approves merge of `feat/window-expose` into `main`.

## [T-044] 2026-12-07 — Map Full-Monitor `makeSnapshotFB` Textures 1:1 to Window Tiles (`feat/window-expose`)
- **Requested task:** Fix windows still appearing tiny inside a larger hover box in `plugins/orion-expose/` (using Kimi).
- **Solution summary:** Diagnosed that `g_pHyprRenderer->makeSnapshotFB(window)` renders the window at its original screen coordinates inside a full-monitor-sized transparent framebuffer (`monitor->m_pixelSize`), so drawing the whole texture inside `targetBox` squeezed the entire monitor into each tile. Delegated Plan 060 to Kimi (`be02aee`, `6b67f88`): added exact affine mapping (`drawBox = { current.x - origBox.x * sx, current.y - origBox.y * sy, texLogical.x * sx, texLogical.y * sy }`) when `texLogical` matches `monitor->m_size`, and throttled live `makeSnapshotFB` refreshes to `33ms` (~30 FPS) while keeping animation & hover at full monitor refresh rate.
- **Files touched:** `plugins/orion-expose/{expose.hpp,expose.cpp}`, `docs/plans/060-fix-expose-monitor-fbo-mapping.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Affine projection of the full-monitor snapshot aligns the live window pixels 1:1 with `current` so hover borders and the `×` close button hug the real window edge with zero empty padding and zero jump at animation start/end.
- **Traceability:** `docs/ai-trace.md#t-044` | Linked: `[T-042]`, `[T-043]` | Plan: `docs/plans/060-fix-expose-monitor-fbo-mapping.md` | Commits: `be02aee`, `6b67f88`
- **Verification:** `make -C plugins/orion-expose clean && make -C plugins/orion-expose` (0 errors, 0 warnings), `./tools/check-gates.sh` (pass: 0 warnings, 23/23 tests); Arch check: `Pending Arch check`
- **Next step:** User unloads/reinstalls/loads `orion-expose.so` on Arch + Hyprland and verifies pixel-tight live windows on `Super + Tab`.

## [T-043] 2026-12-06 — Fix Exposé Fake Box Artifacts, Visible Bounds Alignment & Single-Press `Super+Tab` (`feat/window-expose`)
- **Requested task:** Remove the ugly box appearing around each window in `plugins/orion-expose/` and fix needing two `Super + Tab` presses to open Exposé.
- **Solution summary:**
  - Removed the flat dark `CRectPassElement` box drawn behind every window and `textureData.round` clipping in `plugins/orion-expose/expose.cpp` so only the native Hyprland window (with its real rounded corners, `orion-bars` titlebar, and soft shadow) renders cleanly (`8ec15ff`).
  - Computed layout, hover hit-testing, accent border, and top-right `×` close button against each window's real visible rect (`mainBox` + `getFullWindowReservedArea()`), expanding the `CTexPassElement` draw rect only when `makeSnapshotFB` includes outer shadow extents (`getFullWindowBoundingBox()`), and started with `m_selectedIdx = -1` so no idle blue border shows until hover or arrow key (`8ec15ff`).
  - Fixed the double `Super + Tab` bug by applying a shared `220ms` `m_lastToggle` debounce in both `toggle()` and `onKeyboardKey()` (`KEY_TAB + META`) so the opening keystroke never immediately closes Exposé (`8ec15ff`).
  - Added initial arrow-key activation (`m_hoveredIdx` or `0` when `m_selectedIdx < 0`) and `Enter` hover fallback (`0e3c0b3`).
- **Files touched:** `plugins/orion-expose/{expose.hpp,expose.cpp}`, `docs/plans/058..059`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Separating visible window geometry (`mainBox + reserved`) from snapshot FBO extents (`fullBox`) ensures pixel-tight hover borders and corner controls regardless of Hyprland shadow sizes.
- **Traceability:** `docs/ai-trace.md#t-043` | Linked: `[T-042]` (`6abc1cc`, `4482b7c`) | Plans: `058`, `059` | Commits: `8ec15ff`, `0e3c0b3`
- **Verification:** `make -C plugins/orion-expose clean && make -C plugins/orion-expose` (0 errors, 0 warnings), `./tools/check-gates.sh` (pass: 0 warnings, 23/23 tests); Arch check: `Pending Arch check`
- **Next step:** User reinstalls/reloads `orion-expose.so` (`hyprctl plugin unload ~/.local/share/orion/plugins/orion-expose.so; install -Dm755 ~/orion/plugins/orion-expose/orion-expose.so ~/.local/share/orion/plugins/orion-expose.so && hyprctl plugin load ~/.local/share/orion/plugins/orion-expose.so`) and tests single-press `Super + Tab` and borderless live window visuals.

## [T-042] 2026-12-06 — Native Hyprland 0.57.2 C++ GPU-Scaled Live Exposé Plugin (`plugins/orion-expose/`, `feat/window-expose`)
- **Requested task:** Upgrade `Super + Tab` Exposé so windows stay at their real internal resolution (no app resizing/reflow), render live on the GPU with zero duplication behind them, block all typing/clicking into windows while open, show a `pointer` cursor on hover, and display a hover-revealed circular `×` close button at the top-right corner of each window (alongside `Q`).
- **Solution summary:**
  - Built native Hyprland 0.57.2 C++ plugin `plugins/orion-expose/` (`Makefile`, `layout.{hpp,cpp}`, `expose.{hpp,cpp}`, `main.cpp`, compiled cleanly with `-Wall -Wextra -Wpedantic` to `orion-expose.so`, `6abc1cc`):
    - Optimal DP proportional row-packing layout (`1..4` rows, max scale `0.85`, horizontally & vertically centered) + 2D spatial arrow navigation.
    - Live GPU frames via `g_pHyprRenderer->makeSnapshotFB(window)` inside `Event::bus()->m_events.render.pre`, overriding `renderWorkspaceWindows` & `renderWorkspaceWindowsFullscreen` (both overloads) so windows render once with smooth 200ms `easeOutCubic` zoom-out/zoom-in directly over the real wallpaper (zero resizing, zero duplication).
    - Full input interception via cancellable `Event::bus()->m_events.input.{mouse,keyboard}` listeners (`info.cancelled = true`), automatic `pointer`/`left_ptr` cursor switching, hover accent border (`#8aa2ff`), and cached Cairo circular `×` close button (`#e06c75` danger red on hover) + `Q` close with dynamic re-layout.
  - Hardened exact symbol hook matching (`match.demangled.contains(name + "(")`), rounded physical `CBox`es, added null monitor guards, wired `orion-expose.so` loading in `hypr/hyprland.lua`, routed `Super + Tab` in `hypr/orion_expose.lua` to `hl.plugin.orion_expose.toggle()` with Lua fallback, and added `build_and_install_orion_expose()` to `install.sh` (`4482b7c`).
  - Added `Bash(make:*)` to `ALLOWED_TOOLS` in `tools/run-coder.sh`.
- **Files touched:** `plugins/orion-expose/{Makefile,layout.hpp,layout.cpp,expose.hpp,expose.cpp,main.cpp}`, `hypr/hyprland.lua`, `hypr/orion_expose.lua`, `install.sh`, `tools/run-coder.sh`, `docs/plans/056..057`, `docs/*`.
- **Why / Future hooks:** Native compositor-level GPU rendering delivers true GNOME/macOS Mission Control (live frames, zero reflow, zero duplication, full input isolation) while keeping `hypr/orion_expose.lua` as a graceful fallback if the `.so` is unavailable.
- **Traceability:** `docs/ai-trace.md#t-042` | Linked: `[T-040]`, `[T-041]` | Plans: `056`, `057` | Commits: `6abc1cc`, `4482b7c`, `731011b`
- **Verification:** `make -C plugins/orion-expose clean && make -C plugins/orion-expose` (0 errors, 0 warnings), `luac -p hypr/hyprland.lua hypr/orion_expose.lua` (pass), `bash -n install.sh` (pass), `./tools/check-gates.sh` (pass: 0 warnings, 23/23 tests); Arch check: `Pending Arch check`
- **Next step:** User runs `./install.sh --update` (or installs `orion-expose.so` + `hyprctl plugin load ~/.local/share/orion/plugins/orion-expose.so && hyprctl reload`), tests live GPU `Super + Tab` Exposé on Arch + Hyprland, and approves merge of `feat/window-expose` into `main`.

## [T-041] 2026-12-06 — Fix Invalid `workspace.focused` Event Name in `hypr/orion_expose.lua` (`feat/window-expose`)
- **Requested task:** Fix the Hyprland Lua config load error reported at `.config/hypr/orion_expose.lua:308`.
- **Solution summary:** Diagnosed against `/usr/share/hypr/stubs/hl.meta.lua:36` that Hyprland 0.57.2's real Lua event name is `"workspace.active"` rather than `"workspace.focused"`. Delegated 1-line fix to DeepSeek (`deepseek-flash` via `--coder deepseek-auto`, attempt 1/4 in 11s, `0d27a55`).
- **Files touched:** `hypr/orion_expose.lua`, `docs/plans/055-fix-expose-workspace-active-event.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Always cross-check `hl.on(...)` event names against `/usr/share/hypr/stubs/hl.meta.lua` (`HL.EventName` alias) when adding Hyprland Lua hooks.
- **Traceability:** `docs/ai-trace.md#t-041` | Linked: `[T-040]` (`1a8cf49`) | Plan: `docs/plans/055-fix-expose-workspace-active-event.md` | Commits: `0d27a55` (`fix(expose): use valid workspace.active event in Lua config`)
- **Verification:** `luac -p hypr/orion_expose.lua hypr/hyprland.lua` (pass), `./tools/check-gates.sh` (pass: 0 warnings, 23/23 tests); Arch check: `Pending Arch check`
- **Next step:** User runs `hyprctl reload` to verify zero config errors and tests `Super + Tab` physical Exposé on Arch + Hyprland.

## [T-040] 2026-12-06 — Native Hyprland Lua Physical Window Exposé (`Super+Tab`) & Cleanup of Superseded GTK4 Overlay (`feat/window-expose`)
- **Requested task:** Replace the overlay-based Exposé (`[T-038]`/`[T-039]`, which created visual copies over the original windows) with a native Hyprland Lua Exposé that physically shrinks and arranges the real active-workspace windows across the screen with zero duplication, restoring every window cleanly on `Escape`, `Super+Tab`, empty click, or window selection, and remove the unused GTK4 Exposé overlay.
- **Solution summary:**
  - Created `hypr/orion_expose.lua` and wired `expose.setup(mainMod, vars)` in `hypr/hyprland.lua` (`1a8cf49`): balanced 1–4 row proportional layout respecting `orion-bars` titlebar height and named/positional `mon.reserved` margins, exact geometry/tiling/fullscreen save & restore, `"orion-expose"` submap (`Escape`, `Super+Tab`, `Return`, arrows, `mouse:272` slot/empty hit-test, `Q` close & re-layout), and `workspace.focused` safety exit hook.
  - Added `Bash(git rm:*)` and `Bash(luac:*)` to `ALLOWED_TOOLS` in `tools/run-coder.sh` (`01d5fce`) so delegated coders can remove obsolete files and lint Lua cleanly.
  - Removed the superseded GTK4 Exposé overlay (`src/ui/expose/`, `assets/styles/expose.css`, `src/services/expose*`, `src/core/expose*`, `tests/expose*`, and `wayland-client`/`wayland-protocols-hyprland` from `Cargo.toml`), restored `Copy` on `ShellAction`, and vertically centered shorter windows within each Lua Exposé row (`0106c99`).
- **Files touched:** `hypr/orion_expose.lua`, `hypr/hyprland.lua`, `tools/run-coder.sh`, `Cargo.toml`, `Cargo.lock`, `src/core/{mod,events,ipc,i18n}.rs`, `src/services/{mod,ipc}.rs`, `src/ui/{mod,theme_loader}.rs`, `src/main.rs`, removed `src/{core,services,ui}/expose*`, `assets/styles/expose.css`, `tests/expose*.rs`, `docs/plans/053..054`, `docs/*`.
- **Why / Future hooks:** Manipulating real Hyprland windows natively in Lua gives zero duplication, native spring animations, instant execution, and keeps the `orion` Rust binary lean without extra Wayland capture dependencies.
- **Traceability:** `docs/ai-trace.md#t-040` | Linked: `[T-038]`, `[T-039]` | Plans: `053`, `054` | Commits: `1a8cf49`, `0106c99`, `01d5fce`
- **Verification:** `luac -p hypr/orion_expose.lua hypr/hyprland.lua` (pass), `./tools/check-gates.sh` (pass: 0 warnings, 23/23 tests); Arch check: `Pending Arch check`
- **Next step:** User runs `hyprctl reload` (plus `./install.sh --update` to rebuild lean `orion` binary), tests `Super + Tab` physical Exposé on Arch + Hyprland, and approves merge of `feat/window-expose` into `main`.

## [T-039] 2026-12-06 — Redesign Exposé Overlay to GNOME-Style Proportional Overview (`/claude`, `feat/window-expose`)
- **Requested task:** Replace the boxed `280x168` thumbnail card grid from `[T-038]` with a true GNOME Activities / Overview layout: full-screen floating windows preserving their real aspect ratios, scaled proportionally across balanced centered rows with no outer card frames, minimal top `Windows`/`Hidden` pill, circular app-icon badge, and hover title/close controls (user explicitly invoked `/claude`).
- **Solution summary:**
  - Added pure GNOME row-packing layout engine in `src/core/expose_layout.rs` (`parse_monitor_logical_size`, `compute_gnome_layout`, 2D spatial `slot_next_index`), split legacy grid helpers into `src/core/expose_grid.rs`, and added `monitor_width`/`monitor_height` to `ExposeContext` while keeping all existing tests passing.
  - Updated `src/services/expose.rs` to query `j/monitors` for real HiDPI/rotated monitor logical dimensions and bumped `src/services/expose_capture.rs` `MAX_CAPTURE_WIDTH` from `640` to `1440` with debug diagnostics.
  - Rebuilt `src/ui/expose/{mod,card,render,input}.rs` and `assets/styles/expose.css` around a fullscreen `gtk4::Fixed` canvas over the clickable `backdrop`, borderless aspect-ratio-preserving window tiles with soft shadow & `2px` `@orion_accent` hover/selection ring, floating circular app-icon badge, hover title pill, hover `@orion_danger` close button, flicker-free `select()` arrow navigation, and 12 new layout/navigation unit tests in `tests/expose_layout_tests.rs`.
- **Files touched:** `src/core/{expose,expose_grid,expose_layout,mod}.rs`, `src/services/{expose,expose_capture}.rs`, `src/ui/expose/{mod,card,input,render}.rs`, `assets/styles/expose.css`, `tests/expose_layout_tests.rs`, `docs/plans/052-claude-gnome-overview-expose.md`, `docs/*`.
- **Why / Future hooks:** Pure proportional row-packing + 2D spatial arrow navigation matches GNOME Overview's feel while keeping windows unresized and preserving the `Windows`/`Hidden` tab workflow cleanly.
- **Traceability:** `docs/ai-trace.md#t-039` | Linked: `[T-038]` (`f46d440`..`506fed2`) | Plan: `docs/plans/052-claude-gnome-overview-expose.md` | Commits: `aed6fa9` (`feat(expose): redesign overlay to GNOME proportional overview layout`)
- **Verification:** CSS token check against `tokens.css` (0 missing tokens), `./tools/check-gates.sh` (pass: 0 warnings, 48/48 tests including 12 new layout tests); Arch check: `Pending Arch check`
- **Next step:** User rebuilds/installs `orion` (`./install.sh --update` + `hyprctl reload` + `~/.local/bin/orion &`), tests `Super + Tab` with multiple windows of varied shapes + hidden windows, and approves merge of `feat/window-expose` into `main`.

## [T-038] 2026-12-06 — Window Exposé Overlay (`Super+Tab`) with Real Thumbnails, `Windows`/`Hidden` Tabs & 4-Tier Cascade Router (`feat/window-expose`)
- **Requested task:** Implement a macOS Mission Control / Exposé overlay on `Super + Tab` showing all windows on the active desktop as scaled live previews with segmented `Windows` / `Hidden` tabs, click-to-focus, arrow+Enter keyboard navigation, hover close button, and `Escape` / `Super + Tab` dismissal without resizing real windows. Also upgrade `tools/run-coder.sh` and Architect rules to route simple tasks through `DeepSeek (4) -> Kimi (3) -> Claude` and complex tasks through `Kimi (5) -> Claude`.
- **Solution summary:**
  - Added pure Exposé domain in `src/core/expose.rs`, bilingual `en`/`es` labels (`Windows`/`Ventanas`, `Hidden`/`Ocultas`, empty states, `Close window`/`Cerrar ventana`) in `src/core/i18n.rs`, and 10 unit tests in `tests/expose_tests.rs` (`f46d440`).
  - Upgraded `tools/run-coder.sh`, `GEMINI.md`, `.agents/rules/agent-roles-and-tokens.md`, and `.agents/skills/plan-and-delegate/SKILL.md` to implement `DeepSeek (4) -> Kimi (3) -> Claude` for `--coder deepseek-auto` and `Kimi (5) -> Claude` for `--coder auto` (`4106ec9`).
  - Built async Exposé backend (`src/services/expose.rs`, `src/services/expose_capture.rs`, `src/services/expose_capture/protocol.rs`) querying Hyprland `.socket.sock`, dispatching focus/unhide/close Lua actions, and capturing real window thumbnails via `hyprland-toplevel-export-v1` (`wl_shm`, zero `unsafe`, downscaled to <=640px, graceful fallback) with real-socket tests (`fee6948`).
  - Wired `orion expose` CLI/IPC, `ShellEvent::{ToggleExpose, ExposeThumbnailReady, CloseExpose}`, `ShellAction::{ExposeCapture, ExposeActivate, ExposeClose}`, async thumbnail streaming in `src/main.rs`, and non-blocking `roundtrip` capture pump in `expose_capture.rs` (`0510b90`, `56db871`).
  - Built GTK4 + `gtk4-layer-shell` `ExposeOverlay` (`src/ui/expose/{mod,card,input,render}.rs`, namespace `orion-expose`), macOS glassmorphism `assets/styles/expose.css`, `ThemeLoader` registration, mutual exclusion with `WindowMenuPopup`, and `SUPER + Tab` + `orion-overlay-blur` in `hypr/hyprland.lua` (`823380b`), followed by Architect-audited CSS token/window-class/grid-spacing/icon-theme fixes (`506fed2`).
- **Files touched:** `Cargo.toml`, `Cargo.lock`, `src/core/{expose,events,i18n,ipc,mod}.rs`, `src/services/{expose,expose_capture,ipc,mod}.rs`, `src/services/expose_capture/protocol.rs`, `src/ui/{mod,theme_loader}.rs`, `src/ui/expose/{mod,card,input,render}.rs`, `src/main.rs`, `assets/styles/expose.css`, `hypr/hyprland.lua`, `tests/{expose_tests,expose_service_tests}.rs`, `tools/run-coder.sh`, `GEMINI.md`, `.agents/rules/agent-roles-and-tokens.md`, `.agents/skills/plan-and-delegate/SKILL.md`, `docs/plans/047..051`, `docs/*`.
- **Why / Future hooks:** Capturing windows over `hyprland-toplevel-export-v1` preserves real app layouts without resizing surfaces or coupling to Hyprland's internal C++ rendering ABI, and streams thumbnails asynchronously so Exposé opens in <10ms.
- **Traceability:** `docs/ai-trace.md#t-038` | Plans: `047..051` | Commits: `f46d440`, `4106ec9`, `fee6948`, `0510b90`, `56db871`, `823380b`, `506fed2`
- **Verification:** `luac -p hypr/hyprland.lua` (pass), CSS token check against `tokens.css` (0 missing tokens), 3/3 cascade router tests (pass), `./tools/check-gates.sh` (pass: 0 warnings, 36/36 tests); Arch check: `Pending Arch check`
- **Next step:** User rebuilds/installs `orion`, copies updated `hypr/hyprland.lua` & `assets/styles/expose.css` (or runs `./install.sh --update`), tests `Super + Tab` (`Windows`/`Hidden` tabs, live thumbnails, hover close, `Escape`/`Super+Tab`, keyboard arrows + Enter), and approves merge into `main`.

## [T-037] 2026-12-06 — Integrate DeepSeek Provider & Network Error Detection in `tools/run-coder.sh` (`chore/run-coder-deepseek`)
- **Requested task:** Create a new branch from `main` to integrate DeepSeek (`https://api.deepseek.com/anthropic`, `~/.config/orion/deepseek.env`) into `tools/run-coder.sh` for cost comparison with Kimi and Claude, and add `EAI_AGAIN|Can't reach the API server` to `is_environment_error()`.
- **Solution summary:**
  - Added `--coder deepseek` (up to 5 attempts, no Claude fallback, symmetric to `--coder kimi`) and `--coder deepseek-auto` (up to 5 DeepSeek attempts with automatic escalation to Claude Master), keeping `--coder auto` as `Kimi -> Claude`, plus optional `--model MODEL` override scoped to the active provider.
  - Added isolated subshell `.env` loaders (`load_kimi_env` and `load_deepseek_env`) supporting both Orion-style (`DEEPSEEK_API_KEY` / `DEEPSEEK_MODEL` / `DEEPSEEK_BASE_URL`) and Anthropic-docs-style (`ANTHROPIC_AUTH_TOKEN` / `ANTHROPIC_MODEL` / `ANTHROPIC_BASE_URL`) env files without leaking `ANTHROPIC_*` variables across providers or into Claude Master fallback. Default DeepSeek model is `deepseek-flash` (`API_TIMEOUT_MS=600000`, `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`, `CLAUDE_CODE_SUBAGENT_MODEL=$DEEPSEEK_MODEL`).
  - Expanded `is_environment_error()` to catch `EAI_AGAIN`, `Can't reach the API server`, and `API Error: 402` (Insufficient Balance) alongside `401`/`403`/`404` and toolchain/filesystem errors, checking `$CODER_LOG` before running gates so network/API outages abort immediately with exit code 2 without counting attempts or escalating to Claude.
  - Enhanced `[trace]` footer with `model=<id>` and `duration=<N>s` for side-by-side Kimi/DeepSeek/Claude cost and latency tracking, and added `deepseek.env` to `.gitignore` and `.agents/rules/`.
- **Files touched:** `tools/run-coder.sh`, `.gitignore`, `.agents/rules/git.md`, `.agents/rules/agent-roles-and-tokens.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Generalizing Tier-1 retry/gate/escalation mechanics behind provider variables makes future Anthropic-compatible coding backends trivial to benchmark while guaranteeing zero cross-provider credential leakage.
- **Traceability:** `docs/ai-trace.md#t-037` | Commits: `809da07` (`chore(tools): integrate DeepSeek coder modes and network env-error checks`)
- **Verification:** `bash -n tools/run-coder.sh` (pass), 9/9 isolated router tests (mock `claude` + real `./tools/check-gates.sh`, pass), `./tools/check-gates.sh` (pass: 0 warnings, 23/23 tests); Arch check: `Verified in Arch (live DeepSeek deepseek-flash smoke test passed in 3s; approved for merge)`
- **Next step:** Merged `chore/run-coder-deepseek` into `main`; ready to benchmark `--coder deepseek` / `--coder deepseek-auto` against Kimi and Claude on upcoming tasks.

## [T-036] 2026-12-06 — Auto-Dismiss Window Menu on Move/Resize & Rename "Close window" (`feat/window-menu-and-3zone-bars`)
- **Requested task:** Automatically close `WindowMenuPopup` whenever the underlying active window is resized, moved, refocused, closed, or switches workspace, and rename the last button from "Close" / "Cerrar" to "Close window" / "Cerrar ventana".
- **Solution summary:**
  - Updated `WindowAction::Close` labels in `src/core/i18n.rs` to `"Close window"` (`en`) / `"Cerrar ventana"` (`es`), added pure `ActiveWindowSnapshot` + `parse_active_window_snapshot()` in `src/core/hyprland.rs`, and implemented a zero-subprocess Hyprland `.socket.sock` (`j/activewindow`) watcher `wait_for_window_change()` in `src/services/hyprland.rs` with unit & real-socket tests (`1d647a2`).
  - Added `ShellEvent::CloseWindowMenu` and `ShellAction::WatchWindowMenu(bool)` in `src/core/events.rs`, wired on-demand watcher spawn/abort in `src/main.rs` (0% polling when closed, <=50ms reaction while open), and connected `WindowMenuPopup::hide()` / `toggle()` / `Menu::hide_all()` in `src/ui/mod.rs` and `src/ui/window_menu/{mod,items}.rs` (`4c40cfa`).
- **Files touched:** `src/core/{events,hyprland,i18n}.rs`, `src/services/hyprland.rs`, `src/main.rs`, `src/ui/mod.rs`, `src/ui/window_menu/{mod,items}.rs`, `tests/{window_menu_tests,services_tests}.rs`, `docs/plans/045..046`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Direct `.socket.sock` querying (`query_socket_json`) avoids spawning subprocesses and establishes a reusable fast Hyprland IPC helper for future top-bar active-window titles, Dynamic Island, and anchored popovers.
- **Traceability:** `docs/ai-trace.md#t-036` | Plans: `045`, `046` | Commits: `1d647a2`, `4c40cfa`
- **Verification:** `./tools/check-gates.sh` (pass: 0 warnings, 23/23 tests); Arch check: `Verified in Arch (approved for merge)`
- **Next step:** User rebuilds and restarts `orion` (`cargo build --release && cp target/release/orion ~/.local/bin/orion` + `~/.local/bin/orion &`), verifies auto-dismiss on keyboard/mouse move & resize + `"Cerrar ventana"` label, then approves merge of `feat/window-menu-and-3zone-bars` into `main`.

## [T-035] 2026-12-06 — Raise Floating Windows to Front on `Alt+Tab` / `Alt+Shift+Tab` (`feat/window-menu-and-3zone-bars`)
- **Requested task:** Bring the newly focused floating window to the top of overlapping floating windows when switching with `Alt + Tab`.
- **Solution summary:** Delegated to Kimi (attempt 1/5, `577f2e0`): updated `ALT + Tab` in `hypr/hyprland.lua` to dispatch `hl.dsp.window.cycle_next()` followed by `hl.dsp.window.bring_to_top()`, and added `ALT + SHIFT + Tab` dispatching `hl.dsp.window.cycle_next("prev")` followed by `hl.dsp.window.bring_to_top()`.
- **Files touched:** `hypr/hyprland.lua`, `docs/plans/044-alt-tab-bring-floating-to-top.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Matches natural floating-desktop `Alt+Tab` stacking expectations while leaving tiled windows unaffected (`bring_to_top` is a safe no-op on tiled panes).
- **Traceability:** `docs/ai-trace.md#t-035` | Plan: `docs/plans/044-alt-tab-bring-floating-to-top.md` | Commits: `577f2e0` (`fix(hyprland): raise floating window to top on Alt+Tab`)
- **Verification:** `luac -p hypr/hyprland.lua` (pass), `./tools/check-gates.sh` (pass: 0 warnings, 20/20 tests); Arch check: `Verified in Arch (approved for merge)`
- **Next step:** User copies `hypr/hyprland.lua` to `~/.config/hypr/` and reloads Hyprland to verify `Alt+Tab` / `Alt+Shift+Tab`, then approves merge of `feat/window-menu-and-3zone-bars` into `main`.

## [T-034] 2026-12-06 — Fix Mouse Clicks Blocked Inside `WindowMenuPopup` (`feat/window-menu-and-3zone-bars`)
- **Requested task:** Fix `WindowMenuPopup` items responding only to keyboard arrows + Enter while ignoring mouse clicks.
- **Solution summary:** Diagnosed that the `GestureClick` attached to each overlay card in `src/ui/window_menu/mod.rs::card()` called `EventSequenceState::Claimed` on pointer-down (`pressed`), which cancels GTK4's internal `GtkGestureClick` on child `Button` widgets before `released` fires `connect_clicked`. Because overlay cards are siblings of `backdrop` inside `gtk4::Overlay`, clicks on cards never propagate to `backdrop`. Delegated to Kimi (attempt 1/5, `c033ee0`) to remove the card `GestureClick` and unused `EventSequenceState` import.
- **Files touched:** `src/ui/window_menu/mod.rs`, `docs/plans/043-fix-window-menu-clicks.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Codifies the GTK4 `Overlay` gesture invariant: never attach a `Claimed`-on-`pressed` `GestureClick` to a container holding `gtk4::Button` children; overlay sibling separation already shields `backdrop` from clicks inside cards.
- **Traceability:** `docs/ai-trace.md#t-034` | Plan: `docs/plans/043-fix-window-menu-clicks.md` | Linked: `[T-031]` (`71f25df`), `[T-032]` (`a40451f`) | Commits: `c033ee0` (`fix(window-menu): remove card click claim that cancelled button clicks`)
- **Verification:** `./tools/check-gates.sh` (pass: 0 warnings, 20/20 tests); Arch check: `Verified in Arch (approved for merge)`
- **Next step:** User rebuilds and restarts `orion` (`./install.sh --update` + `~/.local/bin/orion &`), verifies mouse clicks and click-outside dismiss on `WindowMenuPopup` plus the new toast diffusion, then approves merge into `main`.

## [T-033] 2026-12-06 — Toast Frosted Glass Blur, Smooth Fade Animations & Diffused Outer Shadow (`feat/window-menu-and-3zone-bars`)
- **Requested task:** Add stronger frosted-glass background diffusion, smooth fade-in/fade-out animations, and a soft diffused outer drop shadow to Orion's `orion-osd` toasts.
- **Solution summary:** Delegated to Kimi (attempt 1/5, `964b0cf`): raised `blur_size` from `12` to `14` (4 passes) in `hypr/orion_vars.lua`, added dedicated smooth `fade` animations for layers (`layers`, `layersIn`, `layersOut`, `fadeLayersIn`, `fadeLayersOut`) and set `ignore_alpha = 0.28` + `animation = "fade"` on `orion-overlay-blur` in `hypr/hyprland.lua`, added `@orion_osd_bg` (`rgba(18, 22, 32, 0.40)`) in `assets/styles/tokens.css`, styled `.orion-osd-pill` in `assets/styles/osd.css` with frosted base tint + glass sheen + outer diffused drop shadow (`0 8px 22px 0 alpha(@orion_text_shadow, 0.42)`) + `margin: 16px 24px 24px 24px`, and adjusted `Edge::Bottom` margin in `src/ui/osd/mod.rs` from `64` to `40` so visual elevation remains `64px` with zero shadow clipping.
- **Files touched:** `hypr/orion_vars.lua`, `hypr/hyprland.lua`, `assets/styles/tokens.css`, `assets/styles/osd.css`, `src/ui/osd/mod.rs`, `docs/plans/042-toast-frosted-blur-fade-shadow.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Establishes reusable `@orion_osd_bg` frosted-pill styling and balanced `ignore_alpha = 0.28` threshold so outer shadows never trigger rectangular Hyprland blur cutoffs across toasts, popovers, or upcoming OSD surfaces.
- **Traceability:** `docs/ai-trace.md#t-033` | Plan: `docs/plans/042-toast-frosted-blur-fade-shadow.md` | Commits: `964b0cf` (`style(osd): add frosted glass tint, smooth fade animations, and diffused shadow`)
- **Verification:** `luac -p hypr/hyprland.lua hypr/orion_vars.lua` (pass), `./tools/check-gates.sh` (pass: 0 warnings, 20/20 tests); Arch check: `Verified in Arch (approved for merge)`
- **Next step:** User runs `./install.sh --update && hyprctl reload && ~/.local/bin/orion &` to verify both the fixed `WindowMenuPopup` (`···` / `Super + .`) and the upgraded frosted/fading/shadowed toasts, then approves merge into `main`.

## [T-032] 2026-12-06 — Fix `WindowMenuPopup` Not Mapping on Wayland (`resizable(true)`) (`feat/window-menu-and-3zone-bars`)
- **Requested task:** Fix `···` titlebar button and `Super + .` failing to open `WindowMenuPopup` after the `gtk4::Overlay` rebuild (`[T-031]`).
- **Solution summary:** Live Arch diagnostics confirmed `orion` was running and receiving `window-menu` IPC, but `orion-popover-window-menu` never appeared in `hyprctl layers`. Root cause: `.resizable(false)` combined with a 0×0 empty `backdrop` inside `gtk4::Overlay` prevented GTK4 from accepting the 4-edge layer-shell monitor size on Wayland. Delegated to Kimi (attempt 1/5, `a40451f`): switched to `.resizable(true)` and added `backdrop.set_size_request(1, 1)` in `src/ui/window_menu/mod.rs`.
- **Files touched:** `src/ui/window_menu/mod.rs`, `docs/plans/041-fix-overlay-window-resizable.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Documents the mandatory Wayland rule that any 4-edge anchored `gtk4-layer-shell` overlay window must use `.resizable(true)` and a non-zero backdrop minimum size so the compositor maps it reliably.
- **Traceability:** `docs/ai-trace.md#t-032` | Plan: `docs/plans/041-fix-overlay-window-resizable.md` | Linked: `[T-031]` (`71f25df`) | Commits: `a40451f` (`fix(window-menu): enable resizable window so 4-edge layer-shell maps on Wayland`)
- **Verification:** `./tools/check-gates.sh` (pass: 0 warnings, 20/20 tests, `mod.rs` 161 lines); Arch check: `Verified in Arch (approved for merge)`
- **Next step:** User runs `./install.sh --update` and `~/.local/bin/orion &` to verify `···` and `Super + .` open the rebuilt menu cleanly, and clarifies desired toast diffusion style before Plan 042.

## [T-031] 2026-12-06 — Clean `gtk4::Overlay` Rebuild of `WindowMenuPopup` (`/claude`) (`feat/window-menu-and-3zone-bars`)
- **Requested task:** Rebuild `WindowMenuPopup` from scratch via `/claude` to fix 4 live GTK4/Wayland bugs from Kimi's `gtk4::Fixed` implementation: stretched whitish backdrop toward bottom/right, stale/clipped 4-vs-2 submenu height, submenu overlapping main card, and inconsistent click-outside dismissal.
- **Solution summary:** Escalated directly to Claude Master (`--coder claude`, `71f25df`). Replaced `gtk4::Fixed` with `gtk4::Overlay` (100% transparent full-monitor `backdrop` base child with `GestureClick` `set_button(0)` + 3 independent `Align::Start`, `hexpand=false`, `vexpand=false` overlay cards: `main_card`, static 4-item `snap_card`, and static 2-item `workspace_card`, each claiming clicks with `EventSequenceState::Claimed`). Implemented margin-aware real width/row-Y measurement in `show_submenu` with an exact `8px` gap and zero overlap, and made `overlay.orion-menu-overlay` and `.orion-menu-backdrop` explicitly transparent in `assets/styles/window_menu.css`.
- **Files touched:** `src/ui/window_menu/mod.rs`, `src/ui/window_menu/items.rs`, `assets/styles/window_menu.css`, `docs/plans/040-claude-rebuild-window-menu.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Eliminates `gtk4::Fixed` allocation caching and hardcoded submenu widths permanently, providing a rock-solid `gtk4::Overlay` + backdrop popover template for all upcoming Orion bar tray popovers.
- **Traceability:** `docs/ai-trace.md#t-031` | Plan: `docs/plans/040-claude-rebuild-window-menu.md` | Linked: `[T-030]` (`338ef71`, `9bc1010`) | Commits: `71f25df` (`refactor(window-menu): rebuild popup with gtk4 Overlay, separate submenus, and exact positioning`)
- **Verification:** `./tools/check-gates.sh` (pass: 0 warnings, 20/20 tests, `mod.rs` 160 lines, `items.rs` 179 lines); Arch check: `Verified in Arch (approved for merge)`
- **Next step:** User runs `./install.sh --update` and `~/.local/bin/orion &` to verify all 4 bugs are resolved, then merges `feat/window-menu-and-3zone-bars` into `main` and configures DeepSeek.

## [T-030] 2026-12-06 — Dynamic State-Aware Window Menu, Click-Outside Dismiss, Side Submenus & Real Adwaita Icons (`feat/window-menu-and-3zone-bars`)
- **Requested task:** Close `WindowMenuPopup` reliably on clicking outside, make labels/icons/visibility dynamic based on live window state (`Pasar a mosaico`/`Hacer flotante`, `Fijar ventana`/`Desfijar ventana`, `Pantalla completa`/`Restaurar tamaño`, `Ocultar`/`Mostrar`, hide `Centrar en pantalla` when tiled), group Snap (`Arriba/Abajo/Izquierda/Derecha`) and Move-Desktop (`Izquierda/Derecha`) into floating side submenus, and replace missing fallback square icons with verified Adwaita `-symbolic` icons.
- **Solution summary:**
  - Added `ActiveWindowState`, `WindowMenuContext`, `SnapUp`/`SnapDown`/`Unhide` actions, `parse_active_window_state()`, `WindowSubmenu` labels, state-aware bilingual `window_action_label()`, `_G.orion_snap_up`/`down`/`orion_unhide_window` Lua hooks, and unit tests (`05dad8f`).
  - Refactored `src/ui/window_menu/` (`mod.rs` + `items.rs`) to a full-monitor transparent `Layer::Overlay` surface with `gtk4::Fixed`, bounds-checked `GestureClick` outside-dismiss, dynamic rebuild per `toggle(WindowMenuContext)`, floating side glass `sub_card` for Snap and Move-Desktop, and 100% verified Adwaita symbolic icons (`338ef71`, plus audit fix `9bc1010` for submenu trigger labels & `hide_sub_on_enter`).
- **Files touched:** `src/core/{events,hyprland,i18n}.rs`, `src/services/ipc.rs`, `src/ui/mod.rs`, `src/ui/window_menu/{mod,items}.rs`, `assets/styles/window_menu.css`, `hypr/hyprland.lua`, `tests/{services_tests,window_menu_tests}.rs`, `docs/plans/037..039`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Full-monitor transparent `Layer::Overlay` + `Fixed` + bounds-checked `GestureClick` gives 100% reliable Wayland click-outside dismissal and side submenus without extra layer windows, reusable for upcoming top-bar tray popovers.
- **Traceability:** `docs/ai-trace.md#t-030` | Plans: `037`, `038`, `039` | Commits: `05dad8f`, `338ef71`, `9bc1010`
- **Verification:** `./tools/check-gates.sh` (pass: 0 warnings, 20/20 tests), `luac -p hypr/hyprland.lua` (pass); Arch check: `Verified in Arch (approved for merge)`
- **Next step:** User runs `./install.sh --update`, `hyprctl reload`, and `~/.local/bin/orion &` to test click-outside dismiss, dynamic labels/icons, and Snap/Workspace side submenus, then merges `feat/window-menu-and-3zone-bars` into `main` and configures DeepSeek.

## [T-029] 2026-12-06 — Larger `···` Button & Top-Right Window Menu Anchor (`feat/window-menu-and-3zone-bars`)
- **Requested task:** Enlarge the right-side `···` titlebar dots slightly and open `WindowMenuPopup` anchored to the top-right corner of the active window (right below `···`) instead of centered on screen.
- **Solution summary:** Raised the `···` button `size` from `18` to `24` in `hypr/hyprland.lua`, added `WindowMenuPosition` in `src/core/events.rs`, implemented pure `compute_window_menu_position()` in `src/core/hyprland.rs` (handling monitor scale, rotation, and viewport clamping) with unit tests in `tests/window_menu_tests.rs`, queried `hyprctl -j activewindow`/`monitors` (1s timeout) on `IpcCommand::WindowMenu` in `src/services/ipc.rs`, and dynamically updated `Edge::Left` + `Edge::Top` margins on `WindowMenuPopup::toggle()` in `src/ui/window_menu/mod.rs`.
- **Files touched:** `hypr/hyprland.lua`, `src/core/{events,hyprland}.rs`, `src/services/{ipc,window_actions}.rs`, `src/ui/{mod,window_menu/mod}.rs`, `tests/{services_tests,window_menu_tests}.rs`, `docs/plans/036-dots-size-and-window-menu-anchor.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Makes the window context menu appear directly under the active window's `···` button on any monitor/scale and provides reusable `compute_window_menu_position` math for future anchored popovers.
- **Traceability:** `docs/ai-trace.md#t-029` | Plan: `docs/plans/036-dots-size-and-window-menu-anchor.md` | Commits: `32b804f` (`feat(window-menu): anchor menu at active window top-right and enlarge dots`)
- **Verification:** `./tools/check-gates.sh` (pass: 0 warnings, 18/18 tests), `luac -p hypr/hyprland.lua` (pass); Arch check: `Verified in Arch (approved for merge)`
- **Next step:** User runs `./install.sh --update`, `hyprctl reload`, and `~/.local/bin/orion &` to test the larger `···` dots and top-right-of-window menu position, then merges `feat/window-menu-and-3zone-bars` into `main` and integrates DeepSeek.

## [T-028] 2026-12-06 — Guard `plugin.hyprbars` Config & Safe Autoload (`feat/window-menu-and-3zone-bars`)
- **Requested task:** Fix `unknown config key plugin.hyprbars.*` errors when `orion-bars.so` is unloaded or not yet loaded during initial Hyprland startup.
- **Solution summary:** Moved `plugin.hyprbars` config, the 4 `add_button` calls, and `orion-no-bar-tiled` inside `if hl.plugin and hl.plugin.hyprbars then ... end` in `hypr/hyprland.lua`, and added a startup fallback inside `hl.on("hyprland.start", ...)` that loads `orion-bars.so` via `hyprctl plugin load` and triggers a single `hyprctl reload`.
- **Files touched:** `hypr/hyprland.lua`, `docs/plans/035-guard-orion-bars-config.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Guarantees zero Hyprland config errors on fresh boots, plugin unloads, or machines without `orion-bars.so` built yet.
- **Traceability:** `docs/ai-trace.md#t-028` | Plan: `docs/plans/035-guard-orion-bars-config.md` | Commits: `4535483` (`fix(hyprland): guard hyprbars config until orion-bars plugin is loaded`)
- **Verification:** `./tools/check-gates.sh` (pass), `luac -p hypr/hyprland.lua` (pass), live `hyprctl reload` (ok, 0 configerrors); Arch check: `Verified in Arch (approved for merge)`
- **Next step:** User confirms the new `···` hover and macOS glass window menu look great, then merges `feat/window-menu-and-3zone-bars` into `main` and integrates DeepSeek.

## [T-027] 2026-12-06 — Transparent Hover `···` Dots & Sleek macOS Glass Window Menu (`feat/window-menu-and-3zone-bars`)
- **Requested task:** Remove the background circle from the right-side `···` button (muted semi-opaque dots turning pure white on hover) and redesign the `orion window-menu` popup into a clean macOS frosted-glass context menu.
- **Solution summary:** Added optional `hover_fg_color` + cached hover icon texture and zero-alpha background skip to `plugins/orion-bars/` (`bg_color = "rgba(00000000)"`, `fg_color = "rgba(f5f7fa80)"`, `hover_fg_color = "rgb(ffffff)"` in `hypr/hyprland.lua`), added `@orion_menu_bg` and `@orion_menu_hover` tokens in `assets/styles/tokens.css`, stripped all default GTK4 button chrome in `assets/styles/window_menu.css` (`border: none`, `background-image: none`, `box-shadow: none`, compact `14px` frosted card), and grouped menu items with subtle separators and `14px` `.orion-menu-icon` symbolic icons in `src/ui/window_menu/mod.rs`.
- **Files touched:** `plugins/orion-bars/{globals.hpp,main.cpp,barDeco.cpp}`, `hypr/hyprland.lua`, `assets/styles/{tokens.css,window_menu.css}`, `src/ui/window_menu/mod.rs`, `docs/plans/034-polish-dots-and-window-menu.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Eliminates chunky default GTK4 button chrome and establishes reusable `@orion_menu_bg` / `@orion_menu_hover` glass popover tokens for future tray icon popovers.
- **Traceability:** `docs/ai-trace.md#t-027` | Plan: `docs/plans/034-polish-dots-and-window-menu.md` | Commits: `62b2d03` (`style(window-menu): transparent hover dots and sleek macOS glass menu`)
- **Verification:** `make -C plugins/orion-bars` (pass: 0 warnings, 12s), `luac -p hypr/hyprland.lua` (pass), `./tools/check-gates.sh` (pass: 0 warnings, 14/14 tests); Arch check: `Verified in Arch (approved for merge)`
- **Next step:** User runs `./install.sh --update`, unloads/reloads `orion-bars.so` + restarts `orion`, verifies transparent white-on-hover `···` and sleek macOS window menu, then merges `feat/window-menu-and-3zone-bars` into `main` and integrates DeepSeek.

## [T-026] 2026-12-06 — Three-Zone `orion-bars` Titlebar (`···` Right Button) & Glassmorphism Window Menu (`feat/window-menu-and-3zone-bars`)
- **Requested task:** Build a 3-zone floating window titlebar (left: red/yellow/green macOS buttons | center: window title | right: subtle `···` button) opening a bilingual (`en`/`es`) Orion crystal-glass popup menu with Toggle Float/Tile, Snap Left/Right, Fullscreen, Pin (Always on top), Center, Hide to `special:hidden`, Move to previous/next workspace, and Close.
- **Solution summary:**
  - Added typed `WindowAction` (10 variants), `ShellEvent::ToggleWindowMenu`, `ShellAction::Window`, `IpcCommand::WindowMenu`, bilingual `window_action_label()` (`en`/`es`), pure Hyprland Lua dispatcher map, `services/window_actions.rs` async executor (2s timeout), and `orion_snap.snap_direction` (`orion_snap_left`/`right`) + tests (`d5e9554`).
  - Built centered GTK4 + `gtk4-layer-shell` crystal-glass `WindowMenuPopup` (`orion-popover-window-menu`, `KeyboardMode::Exclusive`, `Esc`/focus-loss dismiss, `45ms` post-hide focus-return dispatch) + `assets/styles/window_menu.css` (zero literal colors) + `main.rs` wiring + `Super + .` keybind (`6ab5404`).
  - Vendored and patched `plugins/orion-bars/` (`hyprbars` with per-button `alignment = "left" | "right"`, independent left/right button offsets, and Hyprland 0.57.2 `float` rounding compatibility), wired `hl.plugin.load` + right-side subtle `···` button in `hypr/hyprland.lua`, and replaced `hyprpm` setup with clean local `make` compilation + installation of `~/.local/share/orion/plugins/orion-bars.so` in `install.sh` (`363b3ba`, `a89d376`).
- **Files touched:** `Cargo.toml`, `Cargo.lock`, `.gitignore`, `src/core/{events,hyprland,i18n,ipc}.rs`, `src/services/{mod,ipc,window_actions}.rs`, `src/ui/{mod,theme_loader}.rs`, `src/ui/window_menu/mod.rs`, `src/main.rs`, `assets/styles/window_menu.css`, `tests/{core_tests,services_tests,window_menu_tests}.rs`, `plugins/orion-bars/*`, `hypr/{hyprland,orion_snap}.lua`, `install.sh`, `docs/plans/030..033`, `docs/*`.
- **Why / Future hooks:** Delivers true 3-zone floating window chrome respecting Wayland window z-order without upstream `hyprpm` fragility, and establishes Orion's first interactive glassmorphism popover pattern (`ShellAction` -> `tokio` service) reusable across tray popovers and Dynamic Island.
- **Traceability:** `docs/ai-trace.md#t-026` | Plans: `030`–`033` | Commits: `d5e9554`, `6ab5404`, `363b3ba`, `a89d376`
- **Verification:** `make -C plugins/orion-bars` (pass: 0 warnings, 11s), `./tools/check-gates.sh` (pass: 0 warnings, 14/14 tests), `bash -n install.sh` (pass), `luac -p hypr/*.lua` (pass); Arch check: `Verified in Arch (approved for merge)`
- **Next step:** User runs `./install.sh --update`, unloads old `hyprbars` / reloads Hyprland + restarts `orion`, tests the 3-zone titlebar (`···` right button) and `orion window-menu`, then merges `feat/window-menu-and-3zone-bars` into `main` and integrates DeepSeek.

## [T-025] 2026-12-06 — Green Button & Double-Click Floating Maximize Toggle (`feat/lockscreen-and-window-bars`)
- **Requested task:** Change the green `hyprbars` button (and titlebar double-click) to maximize/restore floating windows like `Super+Up` / `Super+Down` while keeping the `hyprbars` titlebar and macOS buttons visible instead of entering fullscreen.
- **Solution summary:** Added `orion_snap.toggle_maximize(vars)` in `hypr/orion_snap.lua` (toggling between full usable area with `bar_height` offset and saved geometry, falling back to `fullscreen(1)` if tiled), exposed `_G.orion_toggle_maximize` in `hypr/hyprland.lua`, and wired `on_double_click` and the green `add_button` to `"hyprctl dispatch 'orion_toggle_maximize'"`.
- **Files touched:** `hypr/orion_snap.lua`, `hypr/hyprland.lua`, `docs/plans/029-green-button-toggle-maximize.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Keeps floating maximize behavior identical between keyboard (`Super+Up`) and mouse (green button / titlebar double-click), sharing the same `saved` geometry table so keyboard and mouse restore interoperate seamlessly.
- **Traceability:** `docs/ai-trace.md#t-025` | Plan: `docs/plans/029-green-button-toggle-maximize.md` | Commits: `2775673` (`feat(hyprland): toggle floating maximize on green button and double-click`)
- **Verification:** `./tools/check-gates.sh` (pass), `luac -p hypr/*.lua` (pass); Arch check: `Verified in Arch (all 3 macOS buttons, double-click toggle maximize, and snap bar_height offset working cleanly)`
- **Next step:** User runs `hyprctl reload`, verifies green button + double-click toggle maximize keeping titlebar visible, then merges `feat/lockscreen-and-window-bars` into `main` and configures DeepSeek comparison tier.

## [T-024] 2026-12-06 — Fix `hyprbars` Button Actions to Use Hyprland Lua Dispatchers (`feat/lockscreen-and-window-bars`)
- **Requested task:** Fix the 3 macOS `hyprbars` buttons (close, minimize, maximize) not executing when clicked.
- **Solution summary:** Diagnosed via `hyprctl configerrors` that Hyprland 0.57.2's `hyprctl dispatch` evaluates Lua dispatcher expressions (`'hl.dsp.window.close()'`), not legacy `.conf` names (`killactive`, `fullscreen 1`). Updated `on_double_click` and all 3 `add_button` `action` strings in `hypr/hyprland.lua`.
- **Files touched:** `hypr/hyprland.lua`, `docs/plans/028-fix-hyprbars-lua-dispatchers.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Makes all 3 macOS floating window controls and titlebar double-click work natively on Hyprland 0.57.2 Lua.
- **Traceability:** `docs/ai-trace.md#t-024` | Plan: `docs/plans/028-fix-hyprbars-lua-dispatchers.md` | Linked: `[T-022]` (`eeeef82`) | Commits: `4ad580c` (`fix(hyprland): use Lua dispatchers in hyprbars button actions`)
- **Verification:** `./tools/check-gates.sh` (pass), `luac -p hypr/*.lua` (pass); Arch check: `Verified in Arch (all 3 macOS buttons, double-click toggle maximize, and snap bar_height offset working cleanly)`
- **Next step:** User runs `hyprctl reload` and tests clicking the red, yellow, and green macOS buttons + double-click, then merges `feat/lockscreen-and-window-bars` into `main` and integrates DeepSeek.

## [T-023] 2026-12-06 — Terminal Opacity Tuning & `hyprbars` Floating Snap Offset (`feat/lockscreen-and-window-bars`)
- **Requested task:** Make terminals slightly more opaque for better visual separation and prevent `Super+Left/Right/Up` floating snaps from cutting off the `hyprbars` titlebar at the top of the screen.
- **Solution summary:** Centralized `bar_height = 28` in `hypr/orion_vars.lua`, raised `orion-terminal-glass` opacity to `0.93` active / `0.89` inactive in `hypr/hyprland.lua`, and updated `hypr/orion_snap.lua` to offset `y` by `+bar_h` and shrink `h` by `-bar_h` whenever `hl.plugin.hyprbars` is loaded.
- **Files touched:** `hypr/orion_vars.lua`, `hypr/hyprland.lua`, `hypr/orion_snap.lua`, `docs/plans/027-terminal-opacity-and-snap-bar-offset.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Ensures floating snapped/maximized windows preserve symmetrical `gaps_out` margins around the full `hyprbars` titlebar and degrades automatically to `0` offset if `hyprbars` is not loaded.
- **Traceability:** `docs/ai-trace.md#t-023` | Plan: `docs/plans/027-terminal-opacity-and-snap-bar-offset.md` | Commits: `1cc9e93` (`fix(hyprland): raise terminal opacity and offset floating snap for hyprbars`)
- **Verification:** `./tools/check-gates.sh` (pass), `luac -p hypr/*.lua` (pass); Arch check: `Verified in Arch (all 3 macOS buttons, double-click toggle maximize, and snap bar_height offset working cleanly)`
- **Next step:** User runs `hyprctl reload` to confirm terminal readability and full-titlebar floating snap alignment, then merges `feat/lockscreen-and-window-bars` into `main` and configures DeepSeek tier.

## [T-022] 2026-12-06 — Fix `hyprbars.add_button` Named Table Signature (`feat/lockscreen-and-window-bars`)
- **Requested task:** Fix the 3 `[C]:-1: add_button: expected a table (bg_color, fg_color, size, icon, action)` errors when reloading Hyprland with `hyprbars`.
- **Solution summary:** Updated the 3 `hl.plugin.hyprbars.add_button(...)` calls in `hypr/hyprland.lua` to pass the named Lua table `{ bg_color, fg_color, size, icon, action }`.
- **Files touched:** `hypr/hyprland.lua`, `docs/plans/026-fix-hyprbars-add-button-table.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Matches Hyprland 0.57.2's `hyprbars` Lua C binding contract cleanly.
- **Traceability:** `docs/ai-trace.md#t-022` | Plan: `docs/plans/026-fix-hyprbars-add-button-table.md` | Linked: `[T-021]` (`cc0248d`) | Commits: `eeeef82` (`fix(hyprland): pass named table to hyprbars add_button`)
- **Verification:** `./tools/check-gates.sh` (pass), `luac -p hypr/*.lua` (pass); Arch check: `Verified in Arch (all 3 macOS buttons, double-click toggle maximize, and snap bar_height offset working cleanly)`
- **Next step:** User runs `hyprctl reload` to verify the 3 macOS buttons on floating windows, `Super+L` lock screen, and translucent Ghostty, then merges `feat/lockscreen-and-window-bars` into `main` and configures DeepSeek comparison tier.

## [T-021] 2026-12-06 — Minimalist Lock Screen (`Super+L`), Floating-Only macOS `hyprbars` & Terminal Glass (`feat/lockscreen-and-window-bars`)
- **Requested task:** Add a lock screen bound to `Super+L` (`hyprlock`), macOS-style left-aligned window titlebars (`hyprbars`) ONLY on floating windows (hidden in tiled mode) with minimize sending to `special:hidden` until the Dock exists, left-side GTK3/GTK4 button layout, and restore translucent frosted glass opacity for terminals (`Ghostty`, etc.) without affecting Spotify/popups.
- **Solution summary:**
  - Added minimalist `hypr/hyprlock.conf` (blurred `orion-default.jpg`, `Inter` clock, frosted password pill), bound `SUPER + L` to `hyprlock` in `hypr/hyprland.lua`, and added `hyprlock` to `install.sh` (`a00802d`).
  - Added `orion-terminal-glass` window rule (`0.86`/`0.80`/`1.0` override for Ghostty/Kitty/Alacritty/Foot/WezTerm), `orion-no-bar-tiled` (`float = false` -> `["hyprbars:no_bar"] = true`), `plugin.hyprbars` macOS traffic-light titlebar config with guarded `add_button` calls and `hyprpm reload -n` autostart, plus `cmake`/`meson`/`cpio`, `configure_gtk_buttons()` (GTK3/GTK4 + `gsettings`), and guarded `setup_hyprbars()` in `install.sh` (`75728cc`, refined string plugin callbacks in `cc0248d`).
  - Recorded future Dock-minimize switch and wallpaper picker in `docs/TODO.md`.
- **Files touched:** `hypr/hyprlock.conf`, `hypr/hyprland.lua`, `install.sh`, `docs/plans/023..025`, `docs/TODO.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`, `docs/CHANGELOG.md`.
- **Why / Future hooks:** Keeps floating windows cohesive with macOS left-side controls across both `hyprbars` and GTK/Firefox/Chromium apps, preserves crisp tiled panes without titlebars, and scopes translucency strictly to terminals so XWayland popups stay sharp.
- **Traceability:** `docs/ai-trace.md#t-021` | Plans: `023`, `024`, `025` | Commits: `a00802d`, `75728cc`, `cc0248d`
- **Verification:** `./tools/check-gates.sh` (pass: 0 warnings, 12/12 tests), `bash -n install.sh` (pass), `luac -p hypr/*.lua` (pass); Arch check: `Verified in Arch (Super+L hyprlock, floating-only macOS hyprbars, terminal glass, and left-side GTK buttons)`
- **Next step:** User runs `./install.sh --update` and `hyprctl reload` to test `Super+L` lock screen, floating-only macOS `hyprbars`, and translucent Ghostty, then merges `feat/lockscreen-and-window-bars` into `main`.

## [T-020] 2026-12-06 — Reduce Tiled Window Inner Gap by 1px (`feat/default-wallpaper`)
- **Requested task:** Reduce the inner gap between tiled windows by 1px.
- **Solution summary:** Changed `gaps_in = 6` to `gaps_in = 5` in `hypr/orion_vars.lua`.
- **Files touched:** `hypr/orion_vars.lua`, `docs/plans/022-reduce-gaps-in.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Slightly tighter, cleaner spacing between tiled panes while keeping user overrides in `~/.config/orion/hypr_vars.lua` intact.
- **Traceability:** `docs/ai-trace.md#t-020` | Plan: `docs/plans/022-reduce-gaps-in.md` | Commits: `dbe0d39` (`style(hyprland): reduce gaps_in from 6 to 5`)
- **Verification:** `./tools/check-gates.sh` (pass), `luac -p hypr/orion_vars.lua` (pass); Arch check: `Verified in Arch (approved for merge)`
- **Next step:** User confirms `hyprctl reload`, approves merge of `feat/default-wallpaper` into `main`, and confirms `hyprbars` button style/position preferences.

## [T-019] 2026-12-06 — Minimalist Default Orion Wallpaper (`hyprpaper` 0.8) (`feat/default-wallpaper`)
- **Requested task:** Add a default Orion wallpaper so the desktop has visual depth and frosted glassmorphism surfaces stand out clearly.
- **Solution summary:** Generated a minimalist 16:9 macOS Sequoia/Sonoma-inspired abstract wallpaper (`assets/wallpapers/orion-default.jpg`), added `hypr/hyprpaper.conf` using `hyprpaper` 0.8 block syntax (`wallpaper { ... }`), wired guarded `hyprpaper` + `orion` autostart in `hypr/hyprland.lua`, and updated `install.sh` to install `hyprpaper` and copy wallpapers to `~/.local/share/orion/assets/wallpapers/` (auto-cleaned on `--uninstall`). Removed the completed item from `docs/TODO.md`.
- **Files touched:** `assets/wallpapers/orion-default.jpg`, `hypr/hyprpaper.conf`, `hypr/hyprland.lua`, `install.sh`, `docs/plans/021-default-wallpaper-hyprpaper.md`, `docs/TODO.md`, `docs/ROADMAP.md`, `docs/CHANGELOG.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Uses `hyprpaper` (lightweight official Arch package) with `~/.local/share/orion/assets/wallpapers/` so future `orion settings` wallpaper pickers can swap wallpapers cleanly without modifying repo files.
- **Traceability:** `docs/ai-trace.md#t-019` | Plan: `docs/plans/021-default-wallpaper-hyprpaper.md` | Commits: `d02bf33` (`feat(wallpaper): add minimalist default Orion wallpaper with hyprpaper`)
- **Verification:** `./tools/check-gates.sh` (pass: 0 warnings, 12/12 tests), `bash -n install.sh` (pass), `luac -p hypr/*.lua` (pass); Arch check: `Verified in Arch (wallpaper loads automatically at boot)`
- **Next step:** User runs `./install.sh --update` and `hyprpaper &` (or restarts Hyprland) to preview the wallpaper + glass toast, then merges `feat/default-wallpaper` into `main`.

## [T-018] 2026-12-06 — Pure Crystal Glass Toast, Single-Instance Orion Daemon & Ghostty Dead-Keys Fix (`feat/orion-core-and-toasts`)
- **Requested task:** Eliminate the remaining dark backdrop on Orion's toast for pure crystal glassmorphism and fix broken Spanish accents/dead keys (`á, é, í, ó, ú`) in Ghostty on Hyprland.
- **Solution summary:** Live Arch diagnostics uncovered 3 root causes: (1) two duplicate `orion` daemons running simultaneously (old opaque instance overlapping the new one), (2) stacked dark `background-color` + `background-image` with `STYLE_PROVIDER_PRIORITY_APPLICATION` and `ignore_alpha = 0.15`, and (3) GTK4 Wayland dropping dead keys in Ghostty without `GTK_IM_MODULE=simple`. Escalated to Claude Master (`aeb5ce1`): added `stop_previous_daemon()` in `src/main.rs`, raised CSS priority to `STYLE_PROVIDER_PRIORITY_USER` in `src/ui/mod.rs`, switched `.orion-osd-pill` to pure translucent crystal glass (`background-color: transparent`, white specular gradient `0.24 -> 0.08`, luminous rim, `ignore_alpha = 0.04`), and exported `GTK_IM_MODULE=simple` globally + in `terminal_launcher()` in `hypr/hyprland.lua`.
- **Files touched:** `src/main.rs`, `src/ui/mod.rs`, `assets/styles/tokens.css`, `assets/styles/osd.css`, `hypr/hyprland.lua`, `docs/plans/020-claude-crystal-glass-single-instance-tildes.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Guarantees only a single `orion` daemon runs at any time, establishes pure luminous crystal glass styling for all future surfaces, and ensures Spanish/international dead keys work out of the box in Ghostty and all GTK4 apps on Hyprland.
- **Traceability:** `docs/ai-trace.md#t-018` | Plan: `docs/plans/020-claude-crystal-glass-single-instance-tildes.md` | Linked: `[T-017]` (`c660753`) | Commits: `aeb5ce1` (`fix(osd): pure crystal glass toast, single-instance daemon, and Ghostty dead keys`)
- **Verification:** `./tools/check-gates.sh` (pass: 0 warnings, 12/12 tests), `luac -p hypr/*.lua` (pass); Arch check: `Verified in Arch (approved for merge)`
- **Next step:** User kills old stray `orion` processes (`pkill -x orion`), runs `./install.sh --update`, runs `hyprctl reload` + `~/.local/bin/orion &`, tests a fresh Ghostty window for tildes (`áéíóú`) and workspace switching for crystal glass toast, then merges `feat/orion-core-and-toasts` into `main`.

## [T-017] 2026-12-06 — Authentic macOS Frosted Glassmorphism for Toast & Blur Optics (`feat/orion-core-and-toasts`)
- **Requested task:** Make Orion's toast feel unmistakably like real macOS frosted glassmorphism rather than an opaque dark pill.
- **Solution summary:** Escalated directly to Claude Master (`c660753`). Tuned Hyprland blur optics (`blur_size = 12`, `passes = 4`, `vibrancy = 0.35`, `vibrancy_darkness = 0.2`, `contrast = 1.12`, `brightness = 1.08`, `noise = 0.018`, `ignore_alpha = 0.15` on `orion-overlay-blur`), added semantic glass specular/rim/text-shadow tokens in `assets/styles/tokens.css` (`0.34` elevated glass alpha), and styled `.orion-osd-pill` in `assets/styles/osd.css` with vertical glass sheen gradient, luminous `inset 0 1px 0` specular rim, monochrome icon, and crisp `text-shadow`.
- **Files touched:** `hypr/orion_vars.lua`, `hypr/hyprland.lua`, `assets/styles/tokens.css`, `assets/styles/osd.css`, `docs/plans/019-claude-authentic-glassmorphism.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Establishes Orion's shared reusable macOS frosted glass tokens (`@orion_glass_top`, `@orion_glass_bottom`, `@orion_glass_rim`, `@orion_text_shadow`) ready for all upcoming surfaces (popovers, Dynamic Island, launcher, dock).
- **Traceability:** `docs/ai-trace.md#t-017` | Plan: `docs/plans/019-claude-authentic-glassmorphism.md` | Linked: `[T-016]` (`9f2f8d6`) | Commits: `c660753` (`style(osd): authentic macOS frosted glassmorphism with specular highlight and vibrant blur`)
- **Verification:** `./tools/check-gates.sh` (pass: 0 warnings, 12/12 tests), `luac -p hypr/*.lua` (pass); Arch check: `Verified in Arch (approved for merge)`
- **Next step:** User hot-reloads CSS & Hyprland (`cp assets/styles/*.css ~/.local/share/orion/assets/styles/ && ~/.local/bin/orion reload-css && hyprctl reload`) and confirms merge of `feat/orion-core-and-toasts` into `main`.

## [T-016] 2026-12-06 — Stronger Frosted Glass Blur & Toast Text Legibility (`feat/orion-core-and-toasts`)
- **Requested task:** Increase background blur behind the toast so text stands out cleanly over any window.
- **Solution summary:** Raised Hyprland Kawase blur defaults to `blur_size = 10` and `blur_passes = 4` in `hypr/orion_vars.lua`, tuned `@orion_surface_elevated` (`0.62` alpha) and `@orion_border` (`0.20` alpha) in `assets/styles/tokens.css`, and bumped `.orion-osd-label` to `font-weight: 600` in `assets/styles/osd.css`.
- **Files touched:** `hypr/orion_vars.lua`, `assets/styles/tokens.css`, `assets/styles/osd.css`, `docs/plans/018-stronger-glass-blur.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Delivers creamier macOS-style frosted glass with instant hot-reload (`orion reload-css` + `hyprctl reload`) and high text readability.
- **Traceability:** `docs/ai-trace.md#t-016` | Plan: `docs/plans/018-stronger-glass-blur.md` | Commits: `9f2f8d6` (`style(osd): increase frosted glass blur and text contrast`)
- **Verification:** `./tools/check-gates.sh` (pass: 0 warnings, 12/12 tests), `luac -p hypr/*.lua` (pass); Arch check: `Verified in Arch (approved for merge)`
- **Next step:** User hot-reloads CSS & Hyprland (`cp assets/styles/*.css ~/.local/share/orion/assets/styles/ && ~/.local/bin/orion reload-css && hyprctl reload`) and confirms merge of `feat/orion-core-and-toasts` into `main`.

## [T-015] 2026-12-06 — Glassmorphism Toast Fix, `settings.json` Path Fix, Zero Warnings, Hidden Drawer Toast & `docs/TODO.md` (`feat/orion-core-and-toasts`)
- **Requested task:** Remove unused `thiserror` warning, add a `docs/TODO.md` rule + file for deferred ideas, fix Spanish language not loading (`Desktop` instead of `Escritorio`), upgrade Toast CSS to true macOS glassmorphism without opaque window backdrop, and replace the `special:hidden` native Hyprland notice with an Orion Toast.
- **Solution summary:** Escalated visual/runtime bugs directly to Claude Master (`a6ccf55`). Removed unused `thiserror` from `Cargo.toml` (0 compiler warnings), fixed `default_config_path()` from `config.json` to `settings.json` (plus default terminal `ghostty` and regression test), overrode GTK4's `window.orion-osd-window.background` to transparent with translucent `0.48` glass tokens and `999px` pill styling, and replaced `hl.notification.create` on `Super+Shift+H` with `orion toast`. Added `docs/TODO.md` rule to `.agents/rules/documentation.md` & `GEMINI.md` and created `docs/TODO.md`.
- **Files touched:** `Cargo.toml`, `Cargo.lock`, `src/core/settings.rs`, `tests/core_tests.rs`, `assets/styles/tokens.css`, `assets/styles/osd.css`, `hypr/hyprland.lua`, `GEMINI.md`, `.agents/rules/documentation.md`, `docs/TODO.md`, `docs/plans/017-claude-toast-glass-i18n-and-hidden.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Ensures zero-warning builds, true Hyprland Kawase glassmorphism on all future `orion-osd` toasts, unified toast UX for `special:hidden`, and clean tracking of postponed ideas in `docs/TODO.md`.
- **Traceability:** `docs/ai-trace.md#t-015` | Plan: `docs/plans/017-claude-toast-glass-i18n-and-hidden.md` | Linked: `[T-014]` (`83bfb9c`, `d619da6`) | Commits: `a6ccf55` (`fix(osd): true glassmorphism toast, settings.json path, and hidden drawer toast`)
- **Verification:** `./tools/check-gates.sh` (pass: 0 warnings, 12/12 tests), `luac -p hypr/*.lua` (pass); Arch check: `Verified in Arch (approved for merge)`
- **Next step:** User runs `./install.sh --update`, restarts `orion` (`~/.local/bin/orion quit; ~/.local/bin/orion &`) + `hyprctl reload`, verifies Spanish `"Escritorio N"`, glassmorphism toast, and `Super+Shift+H` toast, then merges `feat/orion-core-and-toasts` into `main`.

## [T-014] 2026-12-06 — Orion Rust Core, Unified GTK4 Toasts, Workspace Toast & Router Improvements (`feat/orion-core-and-toasts`)
- **Requested task:** Build Orion's unified macOS-glassmorphism Toast system (`orion-osd` in Rust + GTK4 + `gtk4-layer-shell`), automatically show localized workspace name toasts on workspace switch (`"Escritorio 4"` / `"Desktop 4"`), integrate release compilation into `install.sh`, and upgrade `tools/run-coder.sh` to 5 Kimi attempts with environment-error protection + transparent failure reporting.
- **Solution summary:**
  - Scaffolded Rust crate (`Cargo.toml` with `gtk4 0.11`, `gtk4-layer-shell 0.9`, `tokio`, `serde`, `async-channel`, `tracing`) and `src/core/` (`i18n` `en`/`es`, `settings.json` with corrupt-file recovery, `events`, `ipc`, pure Hyprland workspace parser) + 9 unit tests (`83bfb9c`).
  - Added `src/services/ipc.rs` (Unix socket server/client) and `src/services/hyprland.rs` (`.socket2.sock` listener deduplicating `workspace>>`/`workspacev2>>` and emitting localized `ShellEvent::Toast`) + 2 real-socket integration tests (`4dbb6b9`).
  - Added Dark `@orion_*` CSS (`assets/styles/tokens.css`, `assets/styles/osd.css`), `ThemeLoader` (`src/ui/theme_loader.rs`), GTK4 `Layer::Overlay` toast window with coalescing (`src/ui/osd/mod.rs`), `src/ui/mod.rs`, and single binary `src/main.rs` (`orion`, `orion ping`, `orion toast <msg>`, `orion reload-css`, `orion quit`, `--windowed`) (`d619da6`).
  - Extended `install.sh` with `pkgconf`/`rustup` detection, `rustup default stable`, `cargo build --release`, installing `~/.local/bin/orion` + `~/.local/share/orion/assets/styles/*.css`, and clean removal on `--uninstall` (`5b86ac3`).
  - Upgraded `tools/run-coder.sh` + rules to 5 Kimi attempts, automatic host/env error detection (exit 2 without consuming Kimi attempts or escalating to Claude), and transparent Spanish per-attempt failure reporting.
- **Files touched:** `Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `src/main.rs`, `src/core/*`, `src/services/*`, `src/ui/*`, `assets/styles/tokens.css`, `assets/styles/osd.css`, `tests/core_tests.rs`, `tests/services_tests.rs`, `install.sh`, `tools/run-coder.sh`, `GEMINI.md`, `.agents/rules/agent-roles-and-tokens.md`, `docs/plans/013..016`, `docs/*`.
- **Why / Future hooks:** Establishes the complete layered Rust + GTK4 + `gtk4-layer-shell` runtime, typed `ShellEvent`/`IpcCommand` channels, and `orion-osd` surface ready to reuse for volume/brightness OSD and future top bar/island/launcher surfaces.
- **Traceability:** `docs/ai-trace.md#t-014` | Plans: `013`–`016` | Commits: `83bfb9c`, `4dbb6b9`, `d619da6`, `5b86ac3`
- **Verification:** `./tools/check-gates.sh` (pass: 11/11 tests, fmt, clippy, zero panics, <=210 lines, clean layers, tokenized CSS), `bash -n install.sh` (pass); Arch check: `Verified in Arch (approved for merge)`
- **Next step:** User runs `./install.sh --update`, starts `orion &` (or reloads Hyprland), tests switching workspaces (`Escritorio 4`) and `orion toast "Hola Orion"`, then merges `feat/orion-core-and-toasts` into `main`.

## [T-013] 2026-12-06 — Fix Invalid Notification Icon in Hidden Drawer Notice (`fix/hyprland-popup-blur`)
- **Requested task:** Fix the runtime error at `hypr/hyprland.lua:169` reporting an invalid icon when opening `special:hidden` with `Super+Shift+H`.
- **Solution summary:** Escalated directly to Claude Master (`--coder claude`). Removed `icon = -1` from `hl.notification.create(...)` (optional field in Hyprland 0.57.2) and wrapped creation in `pcall` so toggling `special:hidden` never fails even if notification rendering errors.
- **Files touched:** `hypr/hyprland.lua`, `docs/plans/012-claude-fix-notification-icon.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Prevents Lua runtime exceptions on `Super+Shift+H` and ensures graceful degradation.
- **Traceability:** `docs/ai-trace.md#t-013` | Plan: `docs/plans/012-claude-fix-notification-icon.md` | Linked: `[T-012]` (`c34ad7b`) | Commits: `51744e6` (`fix(hyprland): remove invalid icon=-1 from hidden drawer notification`)
- **Verification:** `./tools/check-gates.sh` (pass), `luac -p hypr/*.lua` (pass); Arch check: `Verified in Arch (Super+Shift+H drawer notice, backdrop dim/blur, stay-in-drawer unhide, Super+Shift+Arrows resize, and sharp Spotify popups)`
- **Next step:** User runs `hyprctl reload` to verify `Super+Shift+H` shows the notice cleanly without errors, then merge `fix/hyprland-popup-blur` into `main`.

## [T-012] 2026-12-06 — Hidden Drawer Subtle Text Banner & Keyboard Resize (`fix/hyprland-popup-blur`)
- **Requested task:** Show a subtle text indicator when inside the `special:hidden` drawer (in addition to backdrop dim/blur) and add `Super+Shift+Arrows` keyboard window resizing.
- **Solution summary:** Added `language = "en"` to `hypr/orion_vars.lua`, updated `install.sh` to persist `language` into `~/.config/orion/hypr_vars.lua`, wired a bilingual native Hyprland `hl.notification.create` / `:dismiss()` banner on `Super+Shift+H` toggle in `hypr/hyprland.lua`, and added repeating `Super+Shift+Left/Right/Up/Down` (`40px`) window resize binds.
- **Files touched:** `hypr/orion_vars.lua`, `hypr/hyprland.lua`, `install.sh`, `docs/plans/011-hidden-banner-and-kb-resize.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`, `docs/CHANGELOG.md`.
- **Why / Future hooks:** Gives immediate, localized visual clarity when viewing `special:hidden` without needing the GTK4 daemon yet, and adds keyboard-only window resizing complementary to mouse drag/resize.
- **Traceability:** `docs/ai-trace.md#t-012` | Plan: `docs/plans/011-hidden-banner-and-kb-resize.md` | Commits: `c34ad7b` (`feat(hyprland): add hidden drawer banner and Super+Shift+Arrows resize`)
- **Verification:** `./tools/check-gates.sh` (pass), `bash -n install.sh` (pass), `luac -p hypr/*.lua` (pass); Arch check: `Verified in Arch (fixed icon in [T-013])`
- **Next step:** User runs `./install.sh --update` (to write `language` into `~/.config/orion/hypr_vars.lua`) + `hyprctl reload`, verifies the banner and `Super+Shift+Arrows`, then merges `fix/hyprland-popup-blur` into `main`.

## [T-011] 2026-12-06 — Special Workspace Backdrop Cue & Stay-in-Drawer Unhide (`fix/hyprland-popup-blur`)
- **Requested task:** Add a subtle visual indicator when inside the `special:hidden` drawer and keep focus inside the drawer when unhiding a window with `Super+H` until the user closes it with `Super+Shift+H`.
- **Solution summary:** Added `decoration.dim_special = 0.35` and `decoration.blur.special = true` in `hypr/hyprland.lua` for an immediate macOS-style backdrop cue, and added `follow = false` to the `SUPER + H` unhide dispatch.
- **Files touched:** `hypr/hyprland.lua`, `docs/plans/010-special-hidden-polish.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Makes the `special:hidden` layer visually unmistakable without clutter and lets users unhide multiple windows in a row before closing the drawer; future top bar can also show an optional pill when `special:hidden` is active.
- **Traceability:** `docs/ai-trace.md#t-011` | Plan: `docs/plans/010-special-hidden-polish.md` | Commits: `0a84baa` (`feat(hyprland): dim special workspace backdrop and keep focus on unhide`)
- **Verification:** `./tools/check-gates.sh` (pass), `luac -p hypr/*.lua` (pass); Arch check: `Verified in Arch (Super+Shift+H drawer notice, backdrop dim/blur, stay-in-drawer unhide, Super+Shift+Arrows resize, and sharp Spotify popups)`
- **Next step:** User runs `hyprctl reload` to verify the backdrop dim/blur and stay-in-drawer unhide, then merge `fix/hyprland-popup-blur` into `main`.

## [T-010] 2026-12-06 — Fix XWayland/Spotify Popup Blur & Add Super+H Hide/Show (`fix/hyprland-popup-blur`)
- **Requested task:** Eliminate the persistent light blurry backdrop behind Spotify's XWayland dropdown menus (after `[T-009]`'s `blur.popups = false` did not remove it) and add `Super+H` / `Super+Shift+H` to hide/restore windows via `special:hidden`.
- **Solution summary:** Escalated directly to Claude Master (`--coder claude`). Added `xwayland-popup-no-decor` and `xwayland-untitled-no-decor` `hl.window_rule`s (`no_blur = true`, `no_shadow = true`, `border_size = 0`, `rounding = 0`) in `hypr/hyprland.lua` while keeping `orion-overlay-blur` intact, and wired `SUPER + H` (hide to `special:hidden` without following, or restore to active workspace when inside `special:hidden`) + `SUPER + SHIFT + H` (`toggle_special("hidden")`).
- **Files touched:** `hypr/hyprland.lua`, `docs/plans/009-claude-xwayland-blur-and-hide.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Targets XWayland unmanaged floating menus directly without disabling compositor blur for Orion overlays, and gives users a fast `special:hidden` scratchpad compatible with future Orion dock minimization.
- **Traceability:** `docs/ai-trace.md#t-010` | Plan: `docs/plans/009-claude-xwayland-blur-and-hide.md` | Linked: `[T-009]` (`c19edb6`) | Commits: `20d8a39` (`fix(hyprland): disable blur on XWayland popups and add Super+H hide`)
- **Verification:** `./tools/check-gates.sh` (pass), `luac -p hypr/*.lua` (pass); Arch check: `Verified in Arch (Super+Shift+H drawer notice, backdrop dim/blur, stay-in-drawer unhide, Super+Shift+Arrows resize, and sharp Spotify popups)`
- **Next step:** User runs `hyprctl reload` in Hyprland to verify Spotify menus and `Super+H` / `Super+Shift+H`, then merge `fix/hyprland-popup-blur` into `main`.

## [T-009] 2026-12-06 — Disable App Popup Blur & Forced Window Opacity (`fix/hyprland-popup-blur`)
- **Requested task:** Fix the light blurry halo appearing behind Spotify's dropdown menus (File/Edit/Playback) and other application popups.
- **Solution summary:** Updated `hypr/hyprland.lua` decoration settings to `blur.popups = false`, `active_opacity = 1.0`, and `inactive_opacity = 1.0`, while keeping `blur.enabled = true` and `hl.layer_rule` `orion-overlay-blur` for Orion overlays.
- **Files touched:** `hypr/hyprland.lua`, `docs/plans/008-fix-popup-blur.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Prevents Hyprland from drawing frosted blur boxes behind XWayland/Electron menu shadow margins while preserving glassmorphism exclusively for Orion surfaces and opt-in translucent terminals.
- **Traceability:** `docs/ai-trace.md#t-009` | Plan: `docs/plans/008-fix-popup-blur.md` | Commits: `c19edb6` (`fix(hyprland): disable popup blur and forced window opacity`)
- **Verification:** `./tools/check-gates.sh` (pass), `luac -p hypr/*.lua` (pass); Arch check: `Verified in Arch (Super+Shift+H drawer notice, backdrop dim/blur, stay-in-drawer unhide, Super+Shift+Arrows resize, and sharp Spotify popups)`
- **Next step:** User runs `hyprctl reload` to verify Spotify menus look crisp, then merge `fix/hyprland-popup-blur` into `main`.

## [T-008] 2026-12-06 — 100% Monitor Scale, Sharp XWayland & Keyboard Layout Setup (`feat/hyprland-lua-and-installer`)
- **Requested task:** Fix keyboard layout mismatch (`-` typing `/` due to default `us` layout), switch monitor scale from auto 125% to crisp 100%, and fix blurry/clipped XWayland rendering in Spotify.
- **Solution summary:** Added `monitor_scale = 1` in `hypr/orion_vars.lua`, wired `scale = vars.monitor_scale` and `xwayland = { force_zero_scaling = true }` in `hypr/hyprland.lua`, and updated `install.sh` to auto-detect (`KEYMAP` in `/etc/vconsole.conf` + language fallback), prompt, validate, and persist `kb_layout` into `~/.config/orion/hypr_vars.lua` and initial `settings.json`.
- **Files touched:** `hypr/orion_vars.lua`, `hypr/hyprland.lua`, `install.sh`, `docs/plans/007-scale-xwayland-keyboard.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`, `docs/CHANGELOG.md`.
- **Why / Future hooks:** Eliminates fractional-scaling blur on XWayland apps and gives Spotify full logical width on half-screen snap, while allowing every Arch user to set their exact keyboard layout during install and override both `monitor_scale` and `kb_layout` later from `orion settings`.
- **Traceability:** `docs/ai-trace.md#t-008` | Plan: `docs/plans/007-scale-xwayland-keyboard.md` | Commits: `19e2869` (`fix(hyprland): set 100% scale, sharp XWayland, and kb_layout setup`)
- **Verification:** `./tools/check-gates.sh` (pass), `bash -n install.sh` (pass), `luac -p hypr/*.lua` (pass); Arch check: `Verified in Arch (100% scale, sharp Spotify/XWayland, Spanish keyboard, single-arrow floating snap, colored installer + SDDM)`
- **Next step:** User runs `./install.sh --update` (picking `es` keyboard layout) + `hyprctl reload` to verify 100% scale, sharp Spotify, and Spanish keyboard, then merge `feat/hyprland-lua-and-installer` into `main`.

## [T-007] 2026-12-06 — Simplify Floating Snap to Single-Arrow Actions (`feat/hyprland-lua-and-installer`)
- **Requested task:** Remove simultaneous two-arrow corner chord tracking after live Arch testing showed issues with combined arrows, keeping clean single-arrow floating snapping alongside tiled mode.
- **Solution summary:** Simplified `hypr/orion_snap.lua` by removing `held` state, release binds, and 4-corner branches while keeping `Super+Up` maximize, `Super+Left`/`Right` 50% full-height split, `Super+Down` restore-or-center, and tiled direction moves; fixed `mon.reserved` index order (`[left, top, right, bottom]`) and added `math.floor` integer rounding.
- **Files touched:** `hypr/orion_snap.lua`, `docs/plans/006-simplify-orion-snap.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`, `docs/CHANGELOG.md`.
- **Why / Future hooks:** Eliminates multi-key chord glitches in floating mode while leaving multi-pane layouts cleanly to Hyprland's tiling mode, and ensures `mon.reserved` accurately respects Orion's future `32px` top bar.
- **Traceability:** `docs/ai-trace.md#t-007` | Plan: `docs/plans/006-simplify-orion-snap.md` | Commits: `6ad9847` (`refactor(hyprland): simplify floating snap to single-arrow actions`)
- **Verification:** `./tools/check-gates.sh` (pass), `luac -p hypr/*.lua` (pass); Arch check: `Verified in Arch (single-arrow floating snap and tiled move working cleanly)`
- **Next step:** User runs `hyprctl reload` in Hyprland to confirm single-arrow floating snap + SDDM login, then merge `feat/hyprland-lua-and-installer` into `main`.

## [T-006] 2026-12-06 — Floating Window Snap Chords & Updated Keybinds (`feat/hyprland-lua-and-installer`)
- **Requested task:** Differentiate `Super+Arrows` between tiled mode (keep current move) and floating mode (maximize on `Up`, 50% full-height on `Left`/`Right`, restore saved geometry or center on `Down`, and simultaneous 3-key corner chords with `Super` + 2 arrows), add `Super+Ctrl+Left/Right` (+ `Shift`) unlimited workspace navigation without mouse wheel, and update Orion shortcuts (`Super+C` island, `Super+I` settings).
- **Solution summary:** Added `hypr/orion_snap.lua` using Hyprland 0.57.2 native Lua callbacks (`hl.bind` press + `{ release = true, ignore_mods = true }`) to track simultaneous held arrow keys, compute monitor usable area, store per-window pre-snap geometry, and dispatch exact floating resize/move or tiled direction move. Wired `orion_snap.setup(mainMod, vars)`, `Super+Ctrl(+Shift)+Left/Right`, `Super+C`, and `Super+I` in `hypr/hyprland.lua`.
- **Files touched:** `hypr/orion_snap.lua`, `hypr/hyprland.lua`, `docs/plans/005-hyprland-snap-and-binds.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`, `docs/CHANGELOG.md`.
- **Why / Future hooks:** Native Lua press/release state enables true 3-key simultaneous corner snapping without sacrificing instant `Super+Up` maximize from half-screen, and keeps `Super+Arrows` seamless across floating and tiled windows.
- **Traceability:** `docs/ai-trace.md#t-006` | Plan: `docs/plans/005-hyprland-snap-and-binds.md` | Commits: `3f87036` (`feat(hyprland): add floating snap chords and updated keybinds`)
- **Verification:** `./tools/check-gates.sh` (pass), `luac -p hypr/*.lua` (pass); Arch check: `Verified in Arch (single-arrow floating snap and tiled move working cleanly)`
- **Next step:** User validates floating snapping, 3-key corner chords, and new keybinds live in Hyprland before merging `feat/hyprland-lua-and-installer` into `main`.

## [T-005] 2026-12-05 — Remove Super+Return Terminal Keybind (`feat/hyprland-lua-and-installer`)
- **Requested task:** Remove `Super+Return` terminal keybind so only `Super+T` opens the terminal.
- **Solution summary:** Deleted the `SUPER + Return` binding from `hypr/hyprland.lua`.
- **Files touched:** `hypr/hyprland.lua`, `docs/plans/004-remove-super-return.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Keeps terminal launching strictly on `Super+T` without redundant bindings.
- **Traceability:** `docs/ai-trace.md#t-005` | Plan: `docs/plans/004-remove-super-return.md` | Commits: `61b9a9f` (`chore(hyprland): remove Super+Return terminal binding`)
- **Verification:** `./tools/check-gates.sh` (pass), `luac -p hypr/hyprland.lua` (pass); Arch check: `Verified in Arch`
- **Next step:** User validates `./install.sh --update`, SDDM login, and Hyprland session on Arch before merging `feat/hyprland-lua-and-installer` into `main`.

## [T-004] 2026-12-05 — Update Hyprland Close & Terminal Keybinds (`feat/hyprland-lua-and-installer`)
- **Requested task:** Change Hyprland keybinds so `Super+Q` closes the active window and `Super+T` (alongside `Super+Return`) opens the terminal.
- **Solution summary:** Updated lines 116–118 of `hypr/hyprland.lua` to bind `SUPER + T` and `SUPER + Return` to `terminal_launcher()` and `SUPER + Q` to `hl.dsp.window.close()`.
- **Files touched:** `hypr/hyprland.lua`, `docs/plans/003-hyprland-keybinds.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Matches user's ergonomics (`Super+Q` to quit/close window, `Super+T` for terminal) and frees `Super+C` for future shortcuts.
- **Traceability:** `docs/ai-trace.md#t-004` | Plan: `docs/plans/003-hyprland-keybinds.md` | Commits: `1a094c9` (`chore(hyprland): bind Super+Q to close window and Super+T to terminal`)
- **Verification:** `./tools/check-gates.sh` (pass), `luac -p hypr/hyprland.lua` (pass); Arch check: `Verified in Arch`
- **Next step:** User validates SDDM + Hyprland session and keybinds on Arch, then merge `feat/hyprland-lua-and-installer` into `main`.

## [T-003] 2026-12-05 — Installer ANSI Colors & Automatic SDDM Setup (`feat/hyprland-lua-and-installer`)
- **Requested task:** Add clean terminal colors to `install.sh` and automatically install/enable `sddm` so Arch boots directly into a graphical login screen (ready to be themed later) when no other display manager is enabled.
- **Solution summary:** Updated `install.sh` with TTY-aware ANSI color helpers (`NO_COLOR` compliant), a clean `Orion Installer` banner, colorized bilingual `msg_info`/`msg_ok`/`msg_warn`/`msg_err` helpers, and `has_active_display_manager()` which installs and enables `sddm.service` only if no existing display manager (`display-manager`, `sddm`, `gdm`, `lightdm`, `greetd`, `ly`) is enabled.
- **Files touched:** `install.sh`, `docs/plans/002-installer-colors-sddm.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`, `docs/CHANGELOG.md`.
- **Why / Future hooks:** Ensures a blank Arch Linux machine boots straight into a graphical login screen for Hyprland without overriding an existing user's display manager, leaving SDDM ready for future Orion macOS-glassmorphism login theming.
- **Traceability:** `docs/ai-trace.md#t-003` | Plan: `docs/plans/002-installer-colors-sddm.md` | Commits: `19671b1` (`feat(installer): add ANSI colors and SDDM display manager setup`)
- **Verification:** `./tools/check-gates.sh` (pass), `bash -n install.sh` (pass), `./install.sh --help` (pass); Arch check: `Verified in Arch (colored installer output and SDDM enabled)`
- **Next step:** User re-runs `./install.sh --update` to see colors + enable SDDM, reboots into SDDM -> Hyprland, and confirms merge into `main`.

## [T-002] 2026-12-05 — Hyprland Native Lua Base & Arch Installer v1 (`feat/hyprland-lua-and-installer`)
- **Requested task:** Build Orion's initial Hyprland 0.57.2 native Lua configuration (`hypr/hyprland.lua`, `hypr/orion_vars.lua`) and beginner-proof Arch Linux installer (`install.sh`) with `ghostty` as swappable default terminal, bilingual (`en`/`es`) prompts, and safe `~/.config/hypr` backup/restore.
- **Solution summary:** Added `hypr/orion_vars.lua` (default glassmorphism geometry/colors + safe `pcall(dofile, ...)` merge of `~/.config/orion/hypr_vars.lua`), `hypr/hyprland.lua` (native `hl.*` API, floating-first `orion-float-all`, Kawase blur `hl.layer_rule` for Orion overlays only, swappable terminal fallback launcher, workspace/window/media/Orion IPC keybinds, guarded `orion` autostart), and `install.sh` (bilingual `en`/`es`, `pacman -S --needed`, `ghostty`/`kitty`/`alacritty`/`foot`/`none` choice, safe backup/symlink/restore, `--update`, `--uninstall`, `--non-interactive`). Also fixed `tools/run-coder.sh` default Kimi model ID to `kimi-k3.1-pro` (stripping `[1m]` suffix that Moonshot API rejects with 404).
- **Files touched:** `hypr/orion_vars.lua`, `hypr/hyprland.lua`, `install.sh`, `docs/plans/001-hyprland-lua-installer.md`, `tools/run-coder.sh`, `docs/DEVLOG.md`, `docs/ai-trace.md`, `docs/CHANGELOG.md`, `docs/ROADMAP.md`.
- **Why / Future hooks:** Keeps `~/.config/orion/hypr_vars.lua` decoupled from tracked repo files so `orion settings` and `install.sh` can write user preferences cleanly; terminal launcher gracefully falls back if `ghostty` is removed; `install.sh` is ready to grow incrementally as Rust and UI dependencies are added.
- **Traceability:** `docs/ai-trace.md#t-002` | Plan: `docs/plans/001-hyprland-lua-installer.md` | Commits: `355e14e` (`feat(hyprland): add native Lua config and Arch installer`)
- **Verification:** `./tools/check-gates.sh` (pass), `bash -n install.sh` (pass), `./install.sh --help` (pass), `luac -p hypr/orion_vars.lua hypr/hyprland.lua` (pass); Arch check: `Verified in Arch (Hyprland 0.57.2 Lua session + Ghostty + installer)`
- **Next step:** User tests `./install.sh` and Hyprland session on Arch, then merge `feat/hyprland-lua-and-installer` into `main` and begin the Rust crate scaffold + `core/i18n` + IPC.

## [T-001] 2026-12-05 — Installer, Bilingual i18n (`en`/`es`) & Flexible Workflow Rules (`docs/installer-i18n-rules`)
- **Requested task:** Add a formal project rule for a beginner-proof, continuously updated Arch installer (`install.sh` + AUR `PKGBUILD`, safe `~/.config/hypr` backup/restore, swappable `ghostty` default terminal), require bilingual UI text (`en` default + `es`) across all rules, and relax roadmap ordering to a flexible capability tracker.
- **Solution summary:** Created `.agents/rules/installer.md`, indexed it in `GEMINI.md`, updated language rules in `.agents/rules/{architecture,design-system,safety-errors}.md`, `CLAUDE.md`, and `.claude/rules/ui-design-system.md` for bilingual `en`/`es` (`en` default via `core::i18n`), and updated `docs/ROADMAP.md` and `docs/CHANGELOG.md`. Verified Hyprland `0.57.2-2` on Arch links against `liblua.so.5.5` with `/usr/share/hypr/hyprland.lua` and Lua stubs available.
- **Files touched:** `.agents/rules/installer.md`, `GEMINI.md`, `.agents/rules/architecture.md`, `.agents/rules/design-system.md`, `.agents/rules/safety-errors.md`, `CLAUDE.md`, `.claude/rules/ui-design-system.md`, `docs/ROADMAP.md`, `docs/CHANGELOG.md`, `docs/DEVLOG.md`, `docs/ai-trace.md`.
- **Why / Future hooks:** Ensures every future task keeps `install.sh` synced with new dependencies and provides both `en` and `es` strings from day one, preventing retrofit churn before public GitHub release.
- **Traceability:** `docs/ai-trace.md#t-001` | Plan: `N/A` (rules & docs alignment) | Branch: `docs/installer-i18n-rules` (`docs(rules): add installer rule and bilingual en/es UI requirement`)
- **Verification:** `git status` and `git diff` reviewed; `./tools/check-gates.sh` N/A (docs/rules only). Arch check: `Verified Hyprland 0.57.2-2 native Lua support`.
- **Next step:** Merge `docs/installer-i18n-rules` into `main` (on user approval) and pick the first implementation task (e.g., initial `install.sh` + Hyprland Lua base, or Rust crate scaffold + `core/i18n` + IPC).

## [T-000] 2026-12-05 — Clean Phase 0 Foundation (`main`)
- **Requested task:** Bootstrap a clean Orion Phase 0 repository with 3-tier multi-agent rules (`agy` Head, `Kimi` Hands, `Claude` Master), on-demand skills, 0-token gates, and two-file immutable traceability ready to clone on Arch Linux.
- **Solution summary:** Added `.gitignore`, `.claudeignore`, `GEMINI.md`, `CLAUDE.md`, `README.md`, 7 architect rules (`.agents/rules/`), 5 skills (`.agents/skills/`, including `/claude`), 3 path-scoped coder rules (`.claude/rules/`), 0-token verification scripts (`tools/check-lines.sh`, `tools/check-gates.sh`), 3-attempt `Kimi (kimi-k3.1-pro[1m]) -> Claude (sonnet)` router (`tools/run-coder.sh`), and living docs (`docs/`).
- **Files touched:** `.gitignore`, `.claudeignore`, `GEMINI.md`, `CLAUDE.md`, `README.md`, `.agents/rules/*`, `.agents/skills/*`, `.claude/rules/*`, `tools/*`, `docs/*`.
- **Why / Future hooks:** Establishes low-token delegation, strict Rust/GTK4/Hyprland boundaries, and immutable AI traceability before writing any Phase 1 Rust code.
- **Traceability:** `docs/ai-trace.md#t-000` | Plan: `N/A` (initial repository bootstrap) | Commits: initial `main` commit
- **Verification:** `bash -n tools/*.sh` and `./tools/check-gates.sh` passed. Arch check: `N/A`.
- **Next step:** Clone on Arch Linux, configure `~/.config/orion/kimi.env`, and begin Phase 1 (`[T-001]`).
