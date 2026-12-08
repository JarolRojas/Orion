# Orion AI Traceability & Technical Memory

Immutable reverse-chronological technical log linking every `[T-NNN]` task in `docs/DEVLOG.md`, exact Git commits, AI reasoning, Kimi retry diagnostics, and handoff notes for subsequent agents. Never delete historical entries or commit hashes.

## [T-049] 2026-12-08 — Per-Desktop Hidden Window Drawers (`special:hidden-<id>`, `feat/window-expose`) {#t-049}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-049]`) | **Linked Tasks:** `[T-046]`, `[T-048]` | **Plan:** `docs/plans/068-per-desktop-hidden-drawers.md`
- **Commits (immutable):** `a4ac994` — `feat(hidden): scope hidden window drawers per desktop`
- **Execution:** `Kimi (kimi-k3.1-pro, --coder auto, attempt 2/5, 399s, 0 Claude tokens)` — attempt 1 implemented all 5 files and committed `a4ac994` before hitting `max_turns (18)`; attempt 2 verified clean plugin build, `luac -p`, and `./tools/check-gates.sh` without duplicating the commit.
- **Technical reasoning & mental model:**
  - Hyprland special workspaces are monitor-global if a single `special:hidden` name is reused; naming them `special:hidden-<ws.id>` plus auto-closing any mismatched `special:hidden*` drawer on `workspace.active` isolates hidden windows strictly per desktop.
  - Routing all hide triggers (`Super+H`, `hyprbars` yellow button, and Rust `WindowAction::Hide`) through `_G.orion_hide_window` keeps a single source of truth for the `special:hidden-<ws.id>` naming scheme.
  - In `plugins/orion-expose/expose.cpp`, `CURRENT_WORKSPACE` filters `Ocultas` to `special:hidden-<active_id>`, while `ALL_WORKSPACES` aggregates all `special:hidden-*` drawers ordered by parsed owner ID and restores clicked hidden windows directly onto their owner desktop.
- **Handoff notes for next AI:**
  - Keep `special:hidden` legacy matching in `is_hidden_workspace` / `parse_active_window_state` so any window moved manually to `special:hidden` remains unhideable.

## [T-048] 2026-12-07 — Fix Off-Workspace Live Window Snapshots & In-Exposé Workspace Switching (`feat/window-expose`) {#t-048}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-048]`) | **Linked Tasks:** `[T-046]`, `[T-047]` | **Plan:** `docs/plans/067-fix-offworkspace-snapshots-and-workspace-switching.md`
- **Commits (immutable):** `fd935a6` — `fix(expose): capture off-workspace live snapshots and allow workspace switching`
- **Execution:** `Kimi (kimi-k3.1-pro, --coder auto, attempt 1/5, 186s, 0 Claude tokens)`
- **Technical reasoning & mental model:**
  - `makeSnapshotFB(window, Render::eSceneMode::WORKSPACE_WINDOWS)` returned `nullptr` for inactive workspaces, causing `renderOverride` to draw `makeFallbackCardTexture` (window title text only). Meanwhile the default `makeSnapshotFB(window)` requires the window's workspace to be both `visible()` and bound as the monitor's `m_activeWorkspace` (or `m_activeSpecialWorkspace` for `SPECIAL` workspaces) with `m_alpha = 1.0F` and `m_renderOffset = {0, 0}` so `resolveWindowPresentation` sets `workspaceVisible = true, alphaVisible = true`.
  - Temporarily saving & swapping all 6 fields around `makeSnapshotFB(window)` and guarding `onWorkspaceActive()` with `m_inSnapshot || m_switchingWorkspace` reproduces the exact active-workspace render context without emitting workspace-change events.
  - Intercepting `Super + Ctrl + Left/Right` and `Super + 1..0` BEFORE plain arrow-key navigation in `onKeyboardKey()` lets users browse across desktops (including empty ones) inside `Super + Tab` while keeping keyboard/pointer seat focus cleared.
- **Handoff notes for next AI:**
  - `onWorkspaceActive()` must remain guarded by `m_inSnapshot || m_switchingWorkspace` so internal workspace switches or snapshot swaps never auto-close Exposé.

## [T-047] 2026-12-07 — Fix Off-Workspace Transparent Previews & Reverse-DNS App Icons (Ghostty) (`feat/window-expose`) {#t-047}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-047]`) | **Linked Task:** `[T-046]` | **Plans:** `docs/plans/065-fix-expose-offworkspace-alpha-and-rdns-icons.md`, `docs/plans/066-fix-expose-scene-mode-and-icon-parent-res.md`
- **Commits (immutable):**
  - `3aaee2d` — `fix(expose): render off-workspace alpha and reverse-DNS icons`
  - `6a17c75` — `fix(expose): use WORKSPACE_WINDOWS snapshot mode and full icon resolution`
- **Execution:** **0 Kimi / 0 Claude tokens used**:
  - Plan 065: `DeepSeek (deepseek-flash, --coder deepseek-auto, attempt 2/4, 67s)` — attempt 1 left helper functions unused (`-Wunused-function`); attempt 2 wired them, compiled cleanly, and committed `3aaee2d`.
  - Plan 066: `DeepSeek (deepseek-flash, --coder deepseek-auto, attempt 2/4, 71s)` — attempt 1 edited both files and hit `max_turns (12)` during final check; attempt 2 verified clean build + `./tools/check-gates.sh` and committed `6a17c75`.
- **Technical reasoning & mental model:**
  - `fs::path("com.mitchellh.ghostty").stem()` treated `.ghostty` as a file extension and returned `"com.mitchellh"`; stripping only `.svg`/`.png`/`.xpm` preserves all reverse-DNS Wayland/Flatpak icon names (`com.mitchellh.ghostty`, `org.wezfurlong.wezterm`, etc.).
  - Walking ancestor directories in `iconResolution()` handles standard XDG `<theme>/<NxN>/apps/<icon>.png` layouts so high-res `256x256`/`512x512` PNGs beat `16x16`.
  - Because `hypr/hyprland.lua` animates workspaces with `style = "fade"`, inactive workspaces keep `workspace->m_alpha->value() == 0.0f` and `workspaceVisible == false`; combining `Render::eSceneMode::WORKSPACE_WINDOWS` with direct non-signalling save/restore of `m_alpha->value()` and `m_renderOffset->value()` produces opaque off-workspace snapshots without disturbing Hyprland's animation manager.
- **Handoff notes for next AI:**
  - Always use `Render::eSceneMode::WORKSPACE_WINDOWS` when taking Hyprland 0.57.2 snapshots of windows on inactive or special workspaces.

## [T-046] 2026-12-07 — Exposé Hidden Tab, `Super+Shift+Tab` All-Desktops Mode, Floating App Icons & Corner Close Button (`feat/window-expose`) {#t-046}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-046]`) | **Linked Tasks:** `[T-042]`, `[T-043]`, `[T-044]`, `[T-045]` | **Plans:** `docs/plans/062-expose-ui-icons-and-geometry.md`, `docs/plans/063-expose-tabs-all-workspaces-and-icons-wiring.md`, `docs/plans/064-wire-expose-all-language-and-polish.md`
- **Commits (immutable):**
  - `1db3a64` — `feat(expose): add UI helpers, icon cache, and updated geometry`
  - `1a275ec` — `feat(expose): wire tabs, all workspaces, and icons`
  - `9e9a080` — `feat(expose): wire Super+Shift+Tab, language sync, and layout polish`
- **Execution:** **0 Claude tokens used**:
  - Plan 062: `Kimi (kimi-k3.1-pro, --coder auto, attempt 2/5, 319s)` — attempt 1 hit `max_turns (16)` after creating `icons.*`/`ui.*`; attempt 2 finished `layout.*`/`Makefile`, built with 0 warnings, and committed `1db3a64`.
  - Plan 063: `Kimi (kimi-k3.1-pro, --coder auto, attempt 3/5, 543s)` — attempts 1–2 hit `max_turns (18)` wiring `expose.{hpp,cpp}`; attempt 3 completed `main.cpp`, compiled with 0 warnings, passed `./tools/check-gates.sh`, and committed `1a275ec`.
  - Plan 064: `--coder deepseek-auto` cascade (`274s`) — DeepSeek applied all 6 edits and committed `9e9a080`, then hit `max_turns (12)` because `bash -n` is not in `ALLOWED_TOOLS`; Kimi fallback attempt 1/3 verified the clean build, `luac -p`, and `./tools/check-gates.sh` without duplicating the commit.
- **Technical reasoning & mental model:**
  - `CExposeIconCache` resolves `.desktop` entries via `gio-unix-2.0` (`GDesktopAppInfo` + `StartupWMClass` fallback) and XDG icon themes, rasterizing SVG via `librsvg-2.0` and PNG via `gdk-pixbuf-2.0` onto transparent `CAIRO_FORMAT_ARGB32` surfaces so icons float cleanly half-in/half-out at bottom-center with zero circle/border.
  - Because `closeButtonBox` sits centered on the top-right corner (`{ x + w - 14, y - 14, 28, 28 }`, 1/4 in / 3/4 out), `updateHover()` preserves `m_hoveredIdx` via a `stickyClose` check whenever the cursor moves onto the outer 3/4 of the button.
  - Off-workspace and `special:hidden` windows require temporarily toggling `workspace->m_forceRendering = true` around `makeSnapshotFB(window)` (always restored immediately afterward) and tracking per-item `sourceMonSize` for multi-monitor FBO affine mapping, with `makeFallbackCardTexture` as a clean fallback if a hidden surface has no snapshot yet.
  - Architect audit of Plans 062–063 caught that `y = 18` overlapped Orion's 32px top bar clock, `GAP = 24` risked row-1 bottom icons touching row-2 tiles, and `removeWindow` did not decrement tab counts — all fixed in Plan 064 (`y = 44`, `MARGIN_TOP = 98`, `GAP = 36`, live counter decrement, smooth tab alpha).
- **Handoff notes for next AI:**
  - When `orion settings` later updates the user's language live, call `hl.plugin.orion_expose.set_language(lang)` (or re-run `hyprctl reload`) so Exposé's tab bar and workspace badges switch immediately.
  - Consider adding `Bash(bash -n:*)` to `ALLOWED_TOOLS` in `tools/run-coder.sh` so DeepSeek can validate `install.sh` directly without spending turns on denied commands.

## [T-045] 2026-12-07 — Stabilize Exposé Spatial Window Order & Fix `Super` Modifier Desync (`feat/window-expose`) {#t-045}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-045]`) | **Linked Tasks:** `[T-042]`, `[T-043]`, `[T-044]` | **Plan:** `docs/plans/061-fix-expose-stable-order-and-modifier-release.md`
- **Commits (immutable):** `4a14ea2` — `fix(expose): stabilize ordering and modifier release`
- **Execution:** `--coder deepseek-auto` cascade → `Kimi (kimi-k3.1-pro, attempt 2/3 after 4 DeepSeek failures, 248s, 0 Claude tokens)`
- **Technical reasoning & mental model:**
  - `Desktop::windowState()->windows()` reflects focus Z-order, which mutates as `follow_mouse = 1` focuses hovered windows; sorting `m_items` by `(floor(centerY/200), centerX, uintptr_t)` yields a deterministic spatial order independent of cursor position.
  - Cancelling `WL_KEYBOARD_KEY_STATE_RELEASED` on `KEY_LEFTMETA` (`Super`) prevented Hyprland's XKB state machine from clearing `Super` after the very first `Super+Tab`, explaining why `Super+Tab` worked once right after boot and then required two presses afterward.
  - Clearing `g_pSeatManager` keyboard & pointer focus on open prevents any input from reaching clients while allowing modifier/release events to pass through to Hyprland's XKB state cleanly.
- **Handoff notes for next AI:**
  - Any future Hyprland plugin cancelling `input.keyboard.key` MUST let `WL_KEYBOARD_KEY_STATE_RELEASED` and modifier keys pass through to avoid XKB modifier desync, and clear `g_pSeatManager` focus instead.

## [T-044] 2026-12-07 — Map Full-Monitor `makeSnapshotFB` Textures 1:1 to Window Tiles (`feat/window-expose`) {#t-044}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-044]`) | **Linked Tasks:** `[T-042]`, `[T-043]` | **Plan:** `docs/plans/060-fix-expose-monitor-fbo-mapping.md`
- **Commits (immutable):**
  - `be02aee` — `fix(expose): map monitor-sized snapshots to window tiles`
  - `6b67f88` — `chore(expose): verify monitor FBO snapshot mapping`
- **Execution:** `Kimi (kimi-k3.1-pro, --coder auto, attempt 2/5, 186s, 0 Claude tokens)` — explicitly requested by user.
- **Technical reasoning & mental model:**
  - `IHyprRenderer::makeSnapshotFB(PHLWINDOW)` internally uses `beginFullFakeRender(monitor, ...)` and produces a framebuffer sized to `monitor->m_pixelSize` (transparent everywhere except the window's original monitor-local rect).
  - Drawing the texture at `{ current.x - origBox.x * sx, current.y - origBox.y * sy, texLogical.x * sx, texLogical.y * sy }` maps the window sub-rect 1:1 onto `current` with zero jump at `m_progress == 0` (`sx = sy = 1.0`) and preserves native Hyprland rounded corners and drop shadow.
  - Throttling `makeSnapshotFB` to `SNAPSHOT_INTERVAL_MS = 33.0` (with immediate capture on open / new windows) prevents unnecessary per-frame FBO reallocation at 144Hz while keeping windows live.
- **Attempt log:**
  - Attempt 1/5 implemented the mapping & throttling and committed `be02aee`, hitting `max_turns (12)`; Attempt 2/5 verified clean compilation + `./tools/check-gates.sh` (`6b67f88`).
- **Handoff notes for next AI:**
  - Because `makeSnapshotFB` includes transparent pixels across the whole monitor, if a window ever extends outside monitor bounds, consider setting `textureData.clipBox` around `current` + shadow margin if clipping is ever needed.

## [T-043] 2026-12-06 — Fix Exposé Fake Box Artifacts, Visible Bounds Alignment & Single-Press `Super+Tab` (`feat/window-expose`) {#t-043}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-043]`) | **Linked Task:** `[T-042]` (`6abc1cc`, `4482b7c`) | **Plans:** `docs/plans/058-fix-expose-box-chrome-and-double-toggle.md`, `docs/plans/059-fix-expose-initial-arrow-select.md`
- **Commits (immutable):**
  - `8ec15ff` — `fix(expose): align window rendering and toggle debounce`
  - `0e3c0b3` — `fix(expose): activate initial arrow selection and enter fallback`
- **Execution:** **0 Claude tokens used**:
  - Plan 058: `--coder deepseek-auto` cascade (DeepSeek 4/4 hit missing `WindowPresentation.hpp` header -> Kimi attempt 1/3 added the include, compiled with 0 warnings, committed `8ec15ff` in 164s total).
  - Plan 059: `DeepSeek (deepseek-flash, --coder deepseek-auto, attempt 1/4, 21s, 0 Kimi / 0 Claude tokens)` -> `0e3c0b3`.
- **Technical reasoning & mental model:**
  - `CRectPassElement` has no blur, so drawing an expanded dark rect behind each window created an ugly solid frame; meanwhile `getFullWindowBoundingBox()` includes ~18px of transparent drop-shadow padding around the window, causing `CBorderPassElement` and `closeButtonBox` to float detached from the actual window edges.
  - Using `mainBox + getFullWindowReservedArea()` as `origBox` while dynamically expanding the `CTexPassElement` draw box when `tex->m_size / scale` matches `fullBox.size()` aligns borders and the `×` close button tightly to the real window edges with zero fake boxes.
  - Because Hyprland dispatches `Super+Tab` to `toggle()` (`beginOpen()`) and then delivers the same `KEY_TAB + META` event to `onKeyboardKey()` milliseconds later, sharing a `220ms` `m_lastToggle` debounce in both `toggle()` and `onKeyboardKey()` eliminates the immediate self-close on the first keypress.
- **Handoff notes for next AI:**
  - Remember to unload the old `.so` (`hyprctl plugin unload ...`) before loading a newly compiled `orion-expose.so` in an active Hyprland session so the new binary takes effect immediately.

## [T-042] 2026-12-06 — Native Hyprland 0.57.2 C++ GPU-Scaled Live Exposé Plugin (`plugins/orion-expose/`, `feat/window-expose`) {#t-042}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-042]`) | **Linked Tasks:** `[T-040]`, `[T-041]` | **Plans:** `docs/plans/056-orion-expose-cpp-plugin.md`, `docs/plans/057-wire-orion-expose-plugin-and-hook-fix.md`
- **Commits (immutable):**
  - `6abc1cc` — `feat(expose): add native Hyprland overview plugin`
  - `4482b7c` — `fix(expose): wire native plugin and harden hooks`
  - `731011b` — `chore(tools): allow make in coder ALLOWED_TOOLS`
- **Execution:** **0 Claude tokens used**:
  - Plan 056: `Kimi (kimi-k3.1-pro)` attempt 5/5 (1158s; attempts 1–4 hit `max_turns (18)` iterating on Hyprland 0.57.2 headers; attempt 5 replaced non-existent `CTexture` with `g_pHyprRenderer->createTexture(cairo_surface_t*)` and built with 0 warnings under `-Wall -Wextra -Wpedantic`).
  - Plan 057: `--coder deepseek-auto` cascade in action — DeepSeek attempts 1–4 hit `max_turns (12)` (partly due to `bash -n` permission denial), automatically fell back to `Kimi (kimi-k3.1-pro)` attempt 1/3 which passed all gates and committed `4482b7c` (217s total).
- **Technical reasoning & mental model:**
  - Lua physical resize (`[T-040]`) reflowed terminal/app internals and allowed typing/interaction inside windows; native C++ plugin hooks `Render::IHyprRenderer::renderWorkspaceWindows` & `renderWorkspaceWindowsFullscreen` (both `eSceneMode` and non-`eSceneMode` overloads, matched strictly via `match.demangled.contains(name + "(")` so substring search cannot misbind) and captures live GPU FBOs in `Event::bus()->m_events.render.pre` via `g_pHyprRenderer->makeSnapshotFB(window)` under an `m_inSnapshot` re-entrancy guard.
  - All input events (`input.mouse.{move,button,axis}`, `input.keyboard.key`) cancel via `info.cancelled = true` when active so zero clicks/scroll/keystrokes leak into underlying apps; `setCursorFromName("pointer", true)` updates pointer feedback cleanly on hover.
  - `hypr/orion_expose.lua` routes `SUPER + Tab` to `hl.plugin.orion_expose.toggle()` when loaded and retains the Lua fallback otherwise; `install.sh` compiles and installs `orion-expose.so` alongside `orion-bars.so`.
- **Handoff notes for next AI:**
  - `plugins/orion-expose/` compiles against `/usr/include/hyprland` (Hyprland 0.57.2) with `make -C plugins/orion-expose`; if Hyprland upgrades its renderer headers later, check `IHyprRenderer::renderWorkspaceWindows*` and `makeSnapshotFB` signatures first.

## [T-041] 2026-12-06 — Fix Invalid `workspace.focused` Event Name in `hypr/orion_expose.lua` (`feat/window-expose`) {#t-041}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-041]`) | **Linked Task:** `[T-040]` (`1a8cf49`) | **Plan:** `docs/plans/055-fix-expose-workspace-active-event.md`
- **Commits (immutable):** `0d27a55` — `fix(expose): use valid workspace.active event in Lua config`
- **Execution:** `DeepSeek (deepseek-flash, --coder deepseek-auto, attempt 1/4, 11s, 0 Kimi / 0 Claude tokens)`
- **Technical reasoning & mental model:**
  - Hyprland 0.57.2 threw a config load error at `hypr/orion_expose.lua:308` because `HL.EventName` defines `"workspace.active"`, not `"workspace.focused"`.
  - Updated line 308 to `hl.on("workspace.active", ...)`; `luac -p` ran directly inside the coder thanks to `01d5fce` (`ALLOWED_TOOLS`).
- **Handoff notes for next AI:**
  - Valid workspace events in Hyprland 0.57.2 Lua (`hl.meta.lua` lines 36–41) are `"workspace.active"`, `"workspace.created"`, `"workspace.created_early"`, `"workspace.move_to_monitor"`, `"workspace.removed"`, and `"workspace.special_active"`.

## [T-040] 2026-12-06 — Native Hyprland Lua Physical Window Exposé (`Super+Tab`) & Cleanup of Superseded GTK4 Overlay (`feat/window-expose`) {#t-040}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-040]`) | **Linked Tasks:** `[T-038]`, `[T-039]` | **Plans:** `docs/plans/053-lua-physical-window-expose.md`, `docs/plans/054-cleanup-unused-gtk-expose.md`
- **Commits (immutable):**
  - `1a8cf49` — `feat(expose): add native physical window overview`
  - `0106c99` — `refactor(expose): remove unused gtk overlay and polish lua geometry`
  - `01d5fce` — `chore(tools): allow git rm and luac in coder ALLOWED_TOOLS`
- **Execution:** **0 Claude tokens used**:
  - Plan 053: `Kimi (kimi-k3.1-pro)` attempt 1/5 (223s).
  - Plan 054: First run hit `ALLOWED_TOOLS` missing `git rm` (DeepSeek 4/4 -> Kimi 1/3 reported permission rejection cleanly, proving the new cascade works). Architect stopped the run before wasting Claude tokens, added `Bash(git rm:*)` and `Bash(luac:*)` to `tools/run-coder.sh` (`01d5fce`), and re-ran `--coder deepseek-auto`: `DeepSeek (deepseek-flash)` completed all 26 file deletions/edits on attempt 2/4 in **42s** (`0106c99`, 0 Kimi / 0 Claude tokens).
- **Technical reasoning & mental model:**
  - User preferred real physical Hyprland windows moving & shrinking on the desktop (zero overlay, zero duplicate copies behind translucent glass) over a GTK4 screencopy overlay.
  - `hypr/orion_expose.lua` saves each window's `{ addr, x, y, w, h, was_tiled, was_fullscreen }`, arranges mapped active-workspace windows in 1–4 balanced rows accounting for `orion-bars` titlebar height (`bar_h`), and enters `"orion-expose"` submap (`Escape`/`Super+Tab`/empty `mouse:272` cancel; `mouse:272` on slot or `Return` selects & raises; arrows focus; `Q` closes & re-lays out; `workspace.focused` safely exits).
  - Removing the unused GTK4 Exposé overlay and `wayland-client`/`wayland-protocols-hyprland` keeps the `orion` crate lean and free of dead code while preserving full immutable commit history (`f46d440`..`aed6fa9`).
- **Handoff notes for next AI:**
  - `tools/run-coder.sh` now allows `Bash(git rm:*)` and `Bash(luac:*)` in `ALLOWED_TOOLS`, enabling coders to delete tracked files and validate Hyprland Lua syntax directly.

## [T-039] 2026-12-06 — Redesign Exposé Overlay to GNOME-Style Proportional Overview (`/claude`, `feat/window-expose`) {#t-039}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-039]`) | **Linked Task:** `[T-038]` (`f46d440`, `fee6948`, `0510b90`, `823380b`, `506fed2`) | **Plan:** `docs/plans/052-claude-gnome-overview-expose.md`
- **Commits (immutable):** `aed6fa9` — `feat(expose): redesign overlay to GNOME proportional overview layout`
- **Execution:** `Claude (/claude direct, sonnet, effort=high, 3m19s)` — explicitly invoked by user with GNOME Overview reference screenshot.
- **Technical reasoning & mental model:**
  - The initial Exposé UI (`823380b`/`506fed2`) rendered uniform `280x168` framed cards inside a `ScrolledWindow` with `640px` captures, which felt like a modal thumbnail picker rather than GNOME Overview spreading the actual windows proportionally across the screen.
  - `src/core/expose_layout.rs::compute_gnome_layout()` evaluates row counts `1..=min(N, 4)` using width-balanced contiguous partitions, maximizes a shared scale `s <= 0.85` against each window's real dimensions (`win.width x win.height`), and centers each row horizontally and the full stack vertically within the active monitor's logical bounds (`parse_monitor_logical_size` from `j/monitors`).
  - `src/ui/expose/card.rs` strips all card chrome (`padding: 0`, `border: none`, transparent bg) so the `12px`-rounded `Picture` (`MAX_CAPTURE_WIDTH = 1440`) floats directly over the blurred desktop with a subtle drop shadow, `2px` `@orion_accent` highlight ring, non-targeting circular app-icon badge at bottom-center, and hover-revealed title pill + `@orion_danger` close button.
  - `render::select()` toggles `.orion-expose-tile-selected` in place without rebuilding widgets, paired with 2D spatial `slot_next_index()` navigation across uneven centered rows.
- **Attempt log:**
  - Claude Master completed all 12 source/test/CSS edits cleanly and passed `./tools/check-gates.sh` (48/48 tests, 0 warnings), hitting `max_turns (20)` right before `git commit`. Architect audited the full diff, verified 0 missing CSS tokens in `assets/styles/expose.css`, and committed `aed6fa9`.
- **Handoff notes for next AI:**
  - Empty-space click dismissal attaches bubble-phase `connect_released` `GestureClick` controllers to both `backdrop` and `canvas` (never claiming `pressed` on ancestors of buttons, honoring the `[T-034]` GTK4 gesture invariant).

## [T-038] 2026-12-06 — Window Exposé Overlay (`Super+Tab`) with Real Thumbnails, `Windows`/`Hidden` Tabs & 4-Tier Cascade Router (`feat/window-expose`) {#t-038}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-038]`) | **Plans:** `docs/plans/047-expose-core-and-tests.md`, `048-expose-wayland-service.md`, `049-expose-ipc-and-wiring.md`, `050-expose-gtk4-ui-css-and-bind.md`, `051-fix-expose-css-tokens-and-window-class.md`
- **Commits (immutable):**
  - `f46d440` — `feat(expose): add core domain and pixel normalization`
  - `4106ec9` — `chore(tools): add DeepSeek(4) -> Kimi(3) -> Claude cascade and update rules`
  - `fee6948` — `feat(expose): add Wayland thumbnail capture service`
  - `0510b90` — `feat(expose): wire expose IPC, events, and thumbnail streaming`
  - `56db871` — `docs(plans): add plan 049 for expose IPC and wiring`
  - `823380b` — `feat(expose): add GTK4 overlay UI and styling`
  - `506fed2` — `fix(expose): correct css tokens, window class, and grid spacing`
- **Execution:** **0 Claude tokens used** across all 5 plans:
  - Plan 047: `Kimi (kimi-k3.1-pro)` attempt 2/5 (525s).
  - Cascade router + rules (`4106ec9`): Architect (`agy`) direct tooling update, verified with 3 isolated cascade tests.
  - Plan 048: `Kimi (kimi-k3.1-pro)` attempt 5/5 (970s).
  - Plan 049: `DeepSeek (deepseek-flash)` via `--coder deepseek-auto` attempt 2/4 (**86s**, 0 Kimi / 0 Claude tokens).
  - Plan 050: `Kimi (kimi-k3.1-pro)` attempt 4/5 (669s).
  - Plan 051: `DeepSeek (deepseek-flash)` via `--coder deepseek-auto` attempt 3/4 (**86s**, 0 Kimi / 0 Claude tokens).
- **Technical reasoning & mental model:**
  - Using `wayland-client 0.31` + `wayland-protocols-hyprland 1.2` (`hyprland_toplevel_export_manager_v1`) with an unlinked temp file in `$XDG_RUNTIME_DIR` passed to `wl_shm.create_pool` gives live per-window captures (even for obscured windows) with zero `unsafe`, zero C++ ABI coupling, and zero app window resizing.
  - `normalize_shm_pixels()` downscales large captures to <=640px wide in pure Rust (preserving aspect ratio, handling `ARGB`/`XRGB`/`ABGR`/`XBGR` and `y_invert`), keeping per-thumbnail RAM under ~500 KB.
  - Architect audit of `fee6948` caught a blocking `guard.read()` + missing `s.finished` early exit on `Event::Failed` (critical for unmapped `special:hidden` windows); fixed in Plan 049 via bounded `queue.roundtrip(state)` loop.
  - Architect audit of `823380b` caught 5 visual/CSS defects before Arch testing: non-existent `@orion_fg`/`@orion_muted` tokens, missing `orion-expose` window class & `--windowed` guard, invalid GTK4 CSS `column-spacing`/`row-spacing`, `@orion_accent` instead of `@orion_danger` on close hover, and hardcoded fallback icon ignoring `IconTheme` lookup; fixed in Plan 051 via DeepSeek in 86s.
- **Attempt log:**
  - Plan 047: Attempt 1/5 hit `max_turns (12)`; Attempt 2/5 trimmed `expose.rs` to 210 lines, passed gates (`f46d440`).
  - Plan 048: Attempts 1–4 hit `max_turns (12)` while splitting `expose_capture/protocol.rs`; Attempt 5/5 passed gates and committed `fee6948`.
  - Plan 049: DeepSeek Attempt 1/4 committed full implementation (`0510b90`) and hit `max_turns (12)` leaving plan file untracked; Attempt 2/4 committed plan (`56db871`) and passed all gates.
  - Plan 050: Attempts 1–3 hit `max_turns (12)` splitting `src/ui/expose/{mod,card,input,render}.rs`; Attempt 4/5 fixed `dead_code` on `button`, passed gates (`823380b`).
  - Plan 051: DeepSeek Attempts 1–2 hit `max_turns (12)` after accidentally dropping `current_windows` re-export; Attempt 3/4 restored import, verified all tokens, passed gates (`506fed2`).
- **Handoff notes for next AI:**
  - `hyprland-toplevel-export-v1` may emit `Event::Failed` for windows currently unmapped in `special:hidden`; `CardWidget` gracefully shows the app's `IconTheme` icon + title fallback and caches received thumbnails by window address across tab switches.
  - Remember Hyprland 0.57.2 Lua dispatchers for targeted windows require table syntax: `hl.dsp.focus({ window = "address:0x..." })`, `hl.dsp.window.close({ window = "address:0x..." })`, and `hl.dsp.window.move({ workspace = N, window = "address:0x...", follow = false })`.

## [T-037] 2026-12-06 — Integrate DeepSeek Provider & Network Error Detection in `tools/run-coder.sh` (`chore/run-coder-deepseek`) {#t-037}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-037]`) | **Plan:** Direct Architect tooling update (no `src/`/`tests/`/`assets/styles/`/`hypr/` changes)
- **Commits (immutable):** `809da07` — `chore(tools): integrate DeepSeek coder modes and network env-error checks`
- **Execution:** `Architect (agy) direct tooling update` (consistent with `fb882c2`, `aa7debe`, `da697be`).
- **Technical reasoning & mental model:**
  - DeepSeek's Anthropic-compatible endpoint (`https://api.deepseek.com/anthropic`) uses the V4 lineup (`deepseek-flash` default, `deepseek-v4-pro` flagship; legacy `deepseek-chat`/`deepseek-reasoner` retired) and recommends `CLAUDE_CODE_SUBAGENT_MODEL`, `API_TIMEOUT_MS=600000`, and `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`.
  - Sourcing `~/.config/orion/deepseek.env` directly into the main shell would risk leaking `ANTHROPIC_BASE_URL`/`ANTHROPIC_AUTH_TOKEN`/`ANTHROPIC_MODEL` into `run_claude_master` during `--coder deepseek-auto` fallback if a user copied DeepSeek's Anthropic env vars verbatim. Reading `.env` files inside a subshell (`load_kimi_env`/`load_deepseek_env`) normalizes provider variables without polluting the parent environment, and preserves caller inline env overrides.
  - Scoped `--model` to the active Tier-1 or Claude mode so `--coder deepseek-auto --model deepseek-v4-pro` never passes `deepseek-v4-pro` to Claude Master on fallback.
  - Checking `is_environment_error "$CODER_LOG"` before `run_gates` avoids wasting `cargo test` time when an attempt already hit `EAI_AGAIN`, `Can't reach the API server`, or `API Error: 401/402/403/404`.
  - Validated all 9 router paths (defaults, Anthropic-style `.env` mapping, zero Claude fallback leakage, `--model` scoping, `EAI_AGAIN`, `Can't reach the API server`, `API Error: 402`, missing key, Kimi `[1m]` strip, strict `--coder deepseek` no-fallback, invalid mode) using a mock `claude` stub + real `./tools/check-gates.sh`.
- **Attempt log:**
  - Single pass: `bash -n`, 9/9 isolated router tests, and `./tools/check-gates.sh` (23/23 Cargo tests, 0 warnings) all passed.
- **Handoff notes for next AI:**
  - `~/.config/orion/deepseek.env` accepts either `DEEPSEEK_API_KEY` (+ optional `DEEPSEEK_MODEL`, `DEEPSEEK_BASE_URL`, `DEEPSEEK_MAX_TURNS`, `DEEPSEEK_EFFORT`, `DEEPSEEK_MAX_ATTEMPTS`, `DEEPSEEK_API_TIMEOUT_MS`) or standard `ANTHROPIC_AUTH_TOKEN`/`ANTHROPIC_MODEL`/`ANTHROPIC_BASE_URL`.
  - Unlike Kimi (where Moonshot rejects trailing `[1m]` with 404), `DEEPSEEK_MODEL` is passed verbatim so users can opt into `deepseek-flash[1m]` or `deepseek-v4-pro[1m]` if desired.

## [T-036] 2026-12-06 — Auto-Dismiss Window Menu on Move/Resize & Rename "Close window" (`feat/window-menu-and-3zone-bars`) {#t-036}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-036]`) | **Plans:** `docs/plans/045-close-window-label-and-watcher.md`, `docs/plans/046-wire-window-menu-auto-dismiss.md`
- **Commits (immutable):**
  - `1d647a2` — `feat(window-menu): rename close window label and add active window change watcher`
  - `4c40cfa` — `feat(window-menu): auto-close popup when active window moves or resizes`
- **Execution:** `Kimi (kimi-k3.1-pro)` across both plans — **0 Claude tokens used** (Plan 045: attempt 2/5; Plan 046: attempt 1/5).
- **Technical reasoning & mental model:**
  - Verified against `/usr/bin/Hyprland` and `/usr/share/hypr/stubs/hl.meta.lua` that neither `.socket2.sock` nor `hl.on("window.update_state", ...)` emits events for floating window move/resize geometry changes (`Super+Shift+Arrows`, `Super+Arrows`, `Super+Mouse drag/resize`).
  - Verified direct Unix socket `j/activewindow` query against `$XDG_RUNTIME_DIR/hypr/$HYPRLAND_INSTANCE_SIGNATURE/.socket.sock` works in `< 0.1ms` with zero subprocess spawning.
  - Spawning `wait_for_window_change` strictly between `WindowMenuPopup::toggle` (open) and `Menu::hide_all` (close) keeps idle CPU at 0% while auto-dismissing within `<= 50ms` on any `at`/`size`/`address`/`workspace_id`/`floating`/`fullscreen`/`pinned` change.
  - Kept `watch_workspaces` untouched so `tests/services_tests.rs::hyprland_deduplicates_workspace_events_in_both_languages` remains 100% immutable.
- **Attempt log:**
  - Plan 045: Attempt 1/5 hit `max_turns (12)` while editing 5 files + tests; Attempt 2/5 finished mock socket read validation, passed `./tools/check-gates.sh` (23/23 tests), and committed `1d647a2`.
  - Plan 046: Attempt 1/5 wired `ShellEvent::CloseWindowMenu` + `ShellAction::WatchWindowMenu(bool)` cleanly across all 5 files, passed `./tools/check-gates.sh` (23/23 tests), and committed `4c40cfa` in 1m41s.
  - Architect audit: Inspected full diffs of `1d647a2` and `4c40cfa`, read `src/services/hyprland.rs`, and re-verified `./tools/check-gates.sh`.
- **Handoff notes for next AI:**
  - `src/services/hyprland.rs::query_socket_json` is available for future direct Hyprland JSON queries (note: if used on long responses later, consider wrapping `write_all` + `read_to_string` inside the existing `timeout` block).

## [T-035] 2026-12-06 — Raise Floating Windows to Front on `Alt+Tab` / `Alt+Shift+Tab` (`feat/window-menu-and-3zone-bars`) {#t-035}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-035]`) | **Plan:** `docs/plans/044-alt-tab-bring-floating-to-top.md`
- **Commits (immutable):** `577f2e0` — `fix(hyprland): raise floating window to top on Alt+Tab`
- **Execution:** `Kimi (attempt 1/5, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - Hyprland's `cycle_next()` changes keyboard focus without elevating the target floating window above overlapping floating windows.
  - Verified live via `hyprctl repl` and `/usr/bin/Hyprland` strings that `hl.dsp.window.bring_to_top()` is a non-deprecated zero-arg Lua dispatcher in Hyprland 0.57.2 (whereas `alter_zorder` requires a `{ mode, window? }` table).
  - Wrapping `cycle_next()` + `bring_to_top()` in Lua callbacks for both `ALT + Tab` and `ALT + SHIFT + Tab` raises floating windows cleanly on keyboard cycling without disturbing hover focus.
- **Attempt log:**
  - Attempt 1/5: Updated `ALT + Tab` and added `ALT + SHIFT + Tab` in `hypr/hyprland.lua`, passed `./tools/check-gates.sh`, committed `577f2e0` in 1m18s.
  - Architect audit: Inspected full `git show 577f2e0`, verified `luac -p hypr/hyprland.lua`, and re-ran `./tools/check-gates.sh` (0 warnings, 20/20 tests).
- **Handoff notes for next AI:**
  - For any future keyboard focus-switching bind or window switcher surface, pair focus dispatch with `hl.dsp.window.bring_to_top()` so floating windows surface cleanly.

## [T-034] 2026-12-06 — Fix Mouse Clicks Blocked Inside `WindowMenuPopup` (`feat/window-menu-and-3zone-bars`) {#t-034}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-034]`) | **Plan:** `docs/plans/043-fix-window-menu-clicks.md`
- **Commits (immutable):** `c033ee0` — `fix(window-menu): remove card click claim that cancelled button clicks`
- **Execution:** `Kimi (attempt 1/5, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - `gtk4::Button` triggers `connect_clicked` on pointer release inside its internal `GtkGestureClick`, leaving the sequence unclaimed on pointer-down.
  - Calling `gesture.set_state(EventSequenceState::Claimed)` in a parent card's `connect_pressed` immediately denies/cancels child `Button` gestures, making buttons clickable only via keyboard activation.
  - Because `main_card`, `snap_card`, and `workspace_card` are overlay siblings of `backdrop` inside `gtk4::Overlay` (not children of `backdrop`), clicks anywhere on the cards never bubble to `backdrop`'s outside-dismiss gesture anyway.
- **Attempt log:**
  - Attempt 1/5: Removed `consume` `GestureClick` from `card()` and unused `EventSequenceState` import in `src/ui/window_menu/mod.rs`, passed `cargo fmt` and `./tools/check-gates.sh`, committed `c033ee0` in 41s.
  - Architect audit: Inspected full `git show c033ee0` and re-verified `./tools/check-gates.sh` (0 warnings, 20/20 tests).
- **Handoff notes for next AI:**
  - Never put a `GestureClick` calling `EventSequenceState::Claimed` on `pressed` onto a GTK4 container that wraps `Button` children; inside `gtk4::Overlay`, overlay cards naturally intercept clicks over their border boxes without leaking to `backdrop`.

## [T-033] 2026-12-06 — Toast Frosted Glass Blur, Smooth Fade Animations & Diffused Outer Shadow (`feat/window-menu-and-3zone-bars`) {#t-033}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-033]`) | **Plan:** `docs/plans/042-toast-frosted-blur-fade-shadow.md`
- **Commits (immutable):** `964b0cf` — `style(osd): add frosted glass tint, smooth fade animations, and diffused shadow`
- **Execution:** `Kimi (attempt 1/5, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - Combining Hyprland Kawase blur with an outer CSS drop shadow requires careful alpha separation: `.orion-osd-pill` interior has alpha `0.42–0.50` (`@orion_osd_bg` `0.40` + glass gradient) and `.orion-window-menu-card` has `>= 0.62`, whereas `0 8px 22px 0 alpha(@orion_text_shadow, 0.42)` peaks around `~0.14` outside the pill border. Setting `ignore_alpha = 0.28` cleanly blurs 100% of every overlay card/pill interior while excluding the soft outer shadow halo.
  - Giving `.orion-osd-pill` CSS `margin: 16px 24px 24px 24px` inside the transparent `orion-osd` window and lowering `Edge::Bottom` layer margin from `64` to `40` prevents GTK4/Wayland window-edge shadow clipping while keeping the exact `64px` screen offset.
  - Explicitly defining `layersIn`, `layersOut`, `fadeLayersIn`, and `fadeLayersOut` plus `animation = "fade"` on `orion-overlay-blur` enables GPU-composited smooth fade-in and `CLayerFadeout` fade-out on unmap.
- **Attempt log:**
  - Attempt 1/5: Implemented all 5 file updates cleanly, passed `cargo fmt` and `./tools/check-gates.sh`, committed `964b0cf` in 1m38s (note: `luac -p` was blocked by coder shell prompt and validated by architect during audit).
  - Architect audit: Inspected full `git show 964b0cf`, verified `luac -p hypr/hyprland.lua hypr/orion_vars.lua`, and re-ran `./tools/check-gates.sh` (0 warnings, 20/20 tests).
- **Handoff notes for next AI:**
  - Keep `ignore_alpha = 0.28` aligned with future overlay card alphas (`>= 0.38`) and outer shadow peak alphas (`<= 0.16`) so blur never rings around drop shadows.

## [T-032] 2026-12-06 — Fix `WindowMenuPopup` Not Mapping on Wayland (`resizable(true)`) (`feat/window-menu-and-3zone-bars`) {#t-032}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-032]`) | **Plan:** `docs/plans/041-fix-overlay-window-resizable.md`
- **Commits (immutable):** `a40451f` — `fix(window-menu): enable resizable window so 4-edge layer-shell maps on Wayland`
- **Execution:** `Kimi (attempt 1/5, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - Under Wayland `gtk4-layer-shell`, anchoring all 4 edges (`Top`, `Bottom`, `Left`, `Right`) asks the compositor to configure the surface to full monitor dimensions (`1920x1080`).
  - When `Window::builder().resizable(false)` is paired with an empty `gtk4::Overlay` base child (`backdrop` measuring `0x0`), GTK4 refuses to commit a valid non-zero buffer, so Hyprland never maps the layer surface (`hyprctl layers` showed nothing in `Layer level 3`).
  - Setting `.resizable(true)` and `backdrop.set_size_request(1, 1)` guarantees a valid initial geometry and lets GTK4 adopt the full-monitor compositor configure size cleanly.
- **Attempt log:**
  - Attempt 1/5: Applied exact 2-line fix in `src/ui/window_menu/mod.rs`, passed `cargo fmt` and `./tools/check-gates.sh` (0 warnings, 20/20 tests), committed `a40451f` in 52s.
  - Architect audit: Inspected full `git show a40451f`, full `src/ui/window_menu/{mod,items}.rs`, `src/ui/mod.rs`, `src/main.rs`, and re-verified `./tools/check-gates.sh`.
- **Handoff notes for next AI:**
  - Every 4-edge anchored `gtk4-layer-shell` `Overlay` window in Orion MUST set `.resizable(true)` and `backdrop.set_size_request(1, 1)`.

## [T-031] 2026-12-06 — Clean `gtk4::Overlay` Rebuild of `WindowMenuPopup` (`/claude`) (`feat/window-menu-and-3zone-bars`) {#t-031}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-031]`) | **Plan:** `docs/plans/040-claude-rebuild-window-menu.md`
- **Commits (immutable):** `71f25df` — `refactor(window-menu): rebuild popup with gtk4 Overlay, separate submenus, and exact positioning` (replaces `gtk4::Fixed` design from `[T-030]` `338ef71`, `9bc1010`)
- **Execution:** `Claude (/claude direct — user-requested escalation)`
- **Technical reasoning & mental model:**
  - `gtk4::Fixed` caused stretched allocations, stale submenu heights when swapping 4 vs 2 items, and fragile bounds-checking.
  - Rebuilt around `gtk4::Overlay`: transparent full-monitor `backdrop` (`GestureClick` `set_button(0)`) + 3 separate `Align::Start` non-expanding cards (`main_card`, `snap_card`, `workspace_card`) each claiming clicks via `EventSequenceState::Claimed`.
  - Crucial GTK4 measurement nuance handled cleanly: GTK4 returns `0` for `preferred_size()` on hidden widgets and includes margins in measured sizes, so `show_submenu` resets target margins to `0` and shows `target` before measuring `target.preferred_size().1.width()`, and subtracts `main_x` when computing `main_card` width, yielding an exact `8px` gap with zero overlap.
- **Attempt log:**
  - Prior Kimi `[T-030]` (`338ef71`, `9bc1010`): Used `gtk4::Fixed` + single mutated `sub_card` + hardcoded `-168`/`+228` offsets, causing 4 visual/interaction bugs on Arch.
  - Claude direct (`71f25df`): Clean `gtk4::Overlay` rebuild in 1m37s (`mod.rs` 160 lines, `items.rs` 179 lines), passed `./tools/check-gates.sh` (0 warnings, 20/20 tests).
  - Architect audit: Read full contents of `mod.rs`, `items.rs`, and `window_menu.css`; verified `./tools/check-gates.sh`.
- **Handoff notes for next AI:**
  - Use `gtk4::Overlay` (transparent `backdrop` + `Align::Start` non-expanding overlay cards + `EventSequenceState::Claimed`) — NEVER `gtk4::Fixed` — for future Orion floating popovers and menus.

## [T-030] 2026-12-06 — Dynamic State-Aware Window Menu, Click-Outside Dismiss, Side Submenus & Real Adwaita Icons (`feat/window-menu-and-3zone-bars`) {#t-030}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-030]`) | **Plans:** `docs/plans/037-dynamic-window-state-and-i18n.md`, `docs/plans/038-dynamic-window-menu-submenus-ui.md`, `docs/plans/039-fix-submenu-labels-and-hover.md`
- **Commits (immutable):**
  - `05dad8f` — `feat(window-menu): add live window state, snap/unhide actions, and dynamic i18n`
  - `338ef71` — `feat(window-menu): click-outside dismiss, side submenus, and dynamic icons`
  - `9bc1010` — `fix(window-menu): use submenu labels and keep submenu open on item hover`
- **Execution:** `Kimi (kimi-k3.1-pro)` across all 3 plans — **0 Claude tokens used** (Plan 037: 2/5; Plan 038: 5/5; Plan 039: 2/5).
- **Technical reasoning & mental model:**
  - Verified all symbolic icon names directly against `/usr/share/icons/Adwaita/symbolic/` (`view-grid-symbolic`, `focus-windows-symbolic`, `view-dual-symbolic`, `format-justify-center-symbolic`, `view-fullscreen-symbolic`, `view-restore-symbolic`, `view-pin-symbolic`, `view-conceal-symbolic`, `view-reveal-symbolic`, `user-desktop-symbolic`, `go-{up,down,previous,next}-symbolic`, `pan-end-symbolic`, `window-close-symbolic`) to eliminate missing-icon fallback squares.
  - Anchoring `WindowMenuPopup` to all 4 edges (`Top/Bottom/Left/Right`) with a transparent `Fixed` container enables bounds-checked `GestureClick` outside-dismiss AND floating side submenus (`sub_card`) inside the same `orion-popover-window-menu` surface (Hyprland `ignore_alpha = 0.04` blurs only the two cards).
- **Attempt log:**
  - Plan 037: Attempt 1 hit `max_turns (12)`; Attempt 2 passed (`05dad8f`).
  - Plan 038: Attempts 1–4 hit `max_turns (12)` while splitting `items.rs` and keeping `mod.rs <= 210` lines; Attempt 5 succeeded at 198 lines (`338ef71`).
  - Architect audit of `338ef71` caught wrong submenu trigger labels (`SnapRight`/`MoveNextWorkspace`) and `connect_enter` hiding `sub_card` when hovering submenu child buttons; Plan 039 fixed both on Kimi Attempt 2/5 (`9bc1010`).
- **Handoff notes for next AI:**
  - Always verify `-symbolic` icon names exist in `/usr/share/icons/Adwaita/symbolic/` before putting them in `src/ui/`.
  - For any future popover needing click-outside dismissal on Wayland/Hyprland, reuse the 4-edge transparent `Fixed` + bounds-checked `GestureClick` pattern from `src/ui/window_menu/mod.rs`.

## [T-029] 2026-12-06 — Larger `···` Button & Top-Right Window Menu Anchor (`feat/window-menu-and-3zone-bars`) {#t-029}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-029]`) | **Plan:** `docs/plans/036-dots-size-and-window-menu-anchor.md`
- **Commits (immutable):** `32b804f` — `feat(window-menu): anchor menu at active window top-right and enlarge dots`
- **Execution:** `Kimi (attempt 1/5, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - `compute_window_menu_position()` in `src/core/hyprland.rs` computes logical monitor dimensions (accounting for `scale` and `transform` 90/270 deg), positions the menu right below the active window's top-right edge (`win_x + win_w - menu_w - 8`, `win_y + 4`), and clamps within `[8, mon_size - menu_size - 8]`.
  - `WindowMenuPopup::toggle(Option<WindowMenuPosition>)` anchors `Edge::Top` + `Edge::Left` and sets margins right before `present()` (falling back to `(16, 48)` if no active window).
- **Attempt log:**
  - Attempt 1/5: Implemented core math, IPC query, UI dynamic anchoring, larger `···` (`24`), and 4 new unit tests; passed `./tools/check-gates.sh` (18/18 tests) and committed `32b804f` in 4m40s.
  - Architect audit: Verified full diff, `luac -p hypr/hyprland.lua`, and `./tools/check-gates.sh`.
- **Handoff notes for next AI:**
  - `services/ipc.rs` uses `240x400` as estimated menu size for clamping.

## [T-028] 2026-12-06 — Guard `plugin.hyprbars` Config & Safe Autoload (`feat/window-menu-and-3zone-bars`) {#t-028}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-028]`) | **Plan:** `docs/plans/035-guard-orion-bars-config.md`
- **Commits (immutable):** `4535483` — `fix(hyprland): guard hyprbars config until orion-bars plugin is loaded`
- **Execution:** `Kimi (attempt 1/5, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - `hl.config({ plugin = { hyprbars = ... } })` raises `unknown config key` if evaluated before `orion-bars.so` registers its `plugin:hyprbars:*` config options.
  - Guarding the entire `hyprbars` config, buttons, and `orion-no-bar-tiled` behind `if hl.plugin and hl.plugin.hyprbars then` plus loading via `hyprctl plugin load ... && hyprctl reload` inside `hyprland.start` makes boot and plugin reload 100% error-free.
- **Attempt log:**
  - Attempt 1/5: Guarded config block and added startup load fallback, passed `./tools/check-gates.sh`, committed `4535483` in 1m28s.
  - Architect audit: Verified full diff, `luac -p hypr/hyprland.lua`, and `./tools/check-gates.sh`.
- **Handoff notes for next AI:**
  - Never put `plugin.hyprbars.*` keys inside the unguarded top-level `hl.config({ ... })` block.

## [T-027] 2026-12-06 — Transparent Hover `···` Dots & Sleek macOS Glass Window Menu (`feat/window-menu-and-3zone-bars`) {#t-027}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-027]`) | **Plan:** `docs/plans/034-polish-dots-and-window-menu.md`
- **Commits (immutable):** `62b2d03` — `style(window-menu): transparent hover dots and sleek macOS glass menu`
- **Execution:** `Kimi (attempt 1/5, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - Added `hasHoverFg` / `hoverFgCol` / `hoverIconTex` in `plugins/orion-bars/` and skipped `renderRect` when `color.a <= 0.001F` so `···` renders with zero background pill and swaps cleanly to pure white on hover.
  - Stripped GTK4 Adwaita default button chrome (`border: none; background-image: none; box-shadow: none; min-height: 0;`) and grouped `WINDOW_ACTIONS` into 4 logical sections separated by subtle `.orion-menu-sep` dividers.
- **Attempt log:**
  - Attempt 1/5: Updated C++, Lua, CSS, and Rust cleanly, passed `./tools/check-gates.sh`, committed `62b2d03` in 3m12s.
  - Architect audit: Verified `make -C plugins/orion-bars` (0 warnings, 12s), `luac -p`, `./tools/check-gates.sh` (14/14 tests), and full diff.
- **Handoff notes for next AI:**
  - Reuse `@orion_menu_bg`, `@orion_menu_hover`, and the `button.orion-menu-item` GTK4 reset pattern across future tray popovers.

## [T-026] 2026-12-06 — Three-Zone `orion-bars` Titlebar (`···` Right Button) & Glassmorphism Window Menu (`feat/window-menu-and-3zone-bars`) {#t-026}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-026]`) | **Plans:** `docs/plans/030-window-actions-core-and-service.md`, `docs/plans/031-gtk4-window-menu-ui.md`, `docs/plans/032-three-zone-orion-bars.md`, `docs/plans/033-fix-orion-bars-hyprland-057-rounding.md`
- **Commits (immutable):**
  - `d5e9554` — `feat(window-menu): add window actions core, i18n, and Hyprland executor`
  - `6ab5404` — `feat(ui): add GTK4 glassmorphism window menu popover and wiring`
  - `363b3ba` — `feat(bars): add 3-zone orion-bars plugin with right-side window menu button`
  - `a89d376` — `fix(bars): match Hyprland 0.57.2 float rounding API in orion-bars`
- **Execution:** `Kimi (kimi-k3.1-pro)` across all 4 plans — **0 Claude tokens used** (Plan 030: 3/5 after 2 transient `EAI_AGAIN` DNS failures; Plan 031: 3/5; Plan 032: 2/5; Plan 033: 1/5).
- **Technical reasoning & mental model:**
  - `WindowMenuPopup` (`orion-popover-window-menu`) hides itself immediately on click and waits `45ms` before dispatching `ShellAction::Window(action)` so Wayland returns focus to the underlying window before `hyprctl dispatch` executes.
  - Upstream `hyprbars` only supported global `bar_buttons_alignment`; vendoring into `plugins/orion-bars/` and adding per-button `alignment = "left" | "right"` with independent `leftOffset`/`rightOffset` in `doButtonPress`, `renderBarButtons`, `renderBarButtonsText`, and `damageOnButtonHover` delivers exact 3-zone titlebars compiled directly against `/usr/include/hyprland` (no `hyprpm` needed).
  - Adapted 4 rounding lines from upstream 0.58 `Math::SCornerRadii` back to Hyprland 0.57.2 `float` `presentation().rounding()`.
- **Attempt log:**
  - Plan 030: Attempts 1 & 2 failed on transient `EAI_AGAIN` API network errors; Attempt 3 passed (`d5e9554`).
  - Plan 031: Attempts 1 & 2 hit `max_turns (12)` creating 6 files and fixing GTK4 deprecations; Attempt 3 passed (`6ab5404`).
  - Plan 032: Attempt 1 hit `max_turns (12)`; Attempt 2 passed (`363b3ba`).
  - Architect audit caught Hyprland 0.58 `SCornerRadii` mismatch via `make -C plugins/orion-bars`; Plan 033 fixed it on Kimi Attempt 1/5 (`a89d376`), and `make -C plugins/orion-bars` compiled `orion-bars.so` (401K) cleanly in 11s with 0 warnings.
- **Handoff notes for next AI:**
  - If Hyprland upgrades to 0.58+ and changes `presentation().rounding()` to `SCornerRadii`, update `plugins/orion-bars/barDeco.cpp` lines 587–656.
  - Add `EAI_AGAIN` / `Can't reach the API server` to `is_environment_error()` in `tools/run-coder.sh` when integrating DeepSeek next.

## [T-025] 2026-12-06 — Green Button & Double-Click Floating Maximize Toggle (`feat/lockscreen-and-window-bars`) {#t-025}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-025]`) | **Plan:** `docs/plans/029-green-button-toggle-maximize.md`
- **Commits (immutable):** `2775673` — `feat(hyprland): toggle floating maximize on green button and double-click`
- **Execution:** `Kimi (attempt 1/5, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - `orion_snap.toggle_maximize(vars)` shares `saved` geometry with `Super+Arrows`, toggling between full usable area (with `bar_height` offset) and previous size/position while keeping `hyprbars` visible.
  - Exposing `_G.orion_toggle_maximize` and calling `hyprctl dispatch 'orion_toggle_maximize'` passes the Lua function directly to `hl.dispatch(...)`.
- **Attempt log:**
  - Attempt 1/5: Added `toggle_maximize`, exposed `_G.orion_toggle_maximize`, wired button + double-click, passed `./tools/check-gates.sh`, committed `2775673` in 1m8s.
  - Architect audit: Verified full diff and `luac -p hypr/*.lua`.
- **Handoff notes for next AI:**
  - Both `Super+Up`/`Super+Down` and the green `hyprbars` button/double-click share the same `orion_snap` saved-geometry state.

## [T-024] 2026-12-06 — Fix `hyprbars` Button Actions to Use Hyprland Lua Dispatchers (`feat/lockscreen-and-window-bars`) {#t-024}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-024]`) | **Plan:** `docs/plans/028-fix-hyprbars-lua-dispatchers.md`
- **Commits (immutable):** `4ad580c` — `fix(hyprland): use Lua dispatchers in hyprbars button actions` (fixes `[T-022]` `eeeef82`)
- **Execution:** `Kimi (attempt 1/5, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - `hyprctl configerrors` reported `hl.dispatch: expected a dispatcher (e.g. hl.dsp.window.close()) or a lua function` when `hyprbars` ran `hyprctl dispatch killactive`.
  - Updated all 3 `add_button` `action` strings and `on_double_click` to pass quoted Lua dispatchers (`hyprctl dispatch 'hl.dsp.window.close()'`, `hl.dsp.window.move(...)`, `hl.dsp.window.fullscreen(1)`).
- **Attempt log:**
  - Attempt 1/5: Updated all 4 action strings in `hypr/hyprland.lua`, passed `./tools/check-gates.sh`, committed `4ad580c`.
  - Architect audit: Verified full diff and `luac -p hypr/*.lua`.
- **Handoff notes for next AI:**
  - Whenever shell commands call `hyprctl dispatch` under Hyprland 0.57.2 Lua config, ALWAYS pass quoted Lua dispatcher expressions (`'hl.dsp.*'`), never legacy `.conf` dispatcher names.

## [T-023] 2026-12-06 — Terminal Opacity Tuning & `hyprbars` Floating Snap Offset (`feat/lockscreen-and-window-bars`) {#t-023}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-023]`) | **Plan:** `docs/plans/027-terminal-opacity-and-snap-bar-offset.md`
- **Commits (immutable):** `1cc9e93` — `fix(hyprland): raise terminal opacity and offset floating snap for hyprbars`
- **Execution:** `Kimi (attempt 1/5, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - `hyprbars` renders `bar_height` (`28px`) above the client rect positioned by `hl.dsp.window.move`/`resize`.
  - Offsetting `usable_area.y` by `+bar_h` and reducing `usable_area.h` by `-bar_h` when `hl.plugin and hl.plugin.hyprbars` is active keeps the titlebar completely inside the monitor with symmetrical `gaps_out` margins.
  - Raised `orion-terminal-glass` from `0.86/0.80` to `0.93/0.89` for cleaner visual separation.
- **Attempt log:**
  - Attempt 1/5: Updated `hypr/orion_vars.lua`, `hypr/hyprland.lua`, `hypr/orion_snap.lua`, passed `./tools/check-gates.sh`, committed `1cc9e93` in 55s.
  - Architect audit: Verified full diff, `luac -p hypr/*.lua`, and `./tools/check-gates.sh`.
- **Handoff notes for next AI:**
  - Keep `bar_height` single-sourced in `hypr/orion_vars.lua` so both `hyprbars` and `orion_snap.lua` stay synchronized.

## [T-022] 2026-12-06 — Fix `hyprbars.add_button` Named Table Signature (`feat/lockscreen-and-window-bars`) {#t-022}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-022]`) | **Plan:** `docs/plans/026-fix-hyprbars-add-button-table.md`
- **Commits (immutable):** `eeeef82` — `fix(hyprland): pass named table to hyprbars add_button` (fixes `[T-021]` `cc0248d`)
- **Execution:** `Kimi (attempt 1/5, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - Live Hyprland 0.57.2 `hyprbars` plugin C binding requires `hl.plugin.hyprbars.add_button({ bg_color, fg_color, size, icon, action })` rather than positional arguments.
- **Attempt log:**
  - Attempt 1/5: Replaced positional calls with named tables, passed `./tools/check-gates.sh`, committed `eeeef82`.
  - Architect audit: Verified full diff and `luac -p hypr/*.lua`.
- **Handoff notes for next AI:**
  - Always pass `{ bg_color, fg_color, size, icon, action }` table to `hl.plugin.hyprbars.add_button` in Hyprland 0.57.2 Lua.

## [T-021] 2026-12-06 — Minimalist Lock Screen (`Super+L`), Floating-Only macOS `hyprbars` & Terminal Glass (`feat/lockscreen-and-window-bars`) {#t-021}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-021]`) | **Plans:** `docs/plans/023-hyprlock-super-l.md`, `docs/plans/024-hyprbars-floating-and-terminal-glass.md`, `docs/plans/025-fix-hyprbars-string-cmds.md`
- **Commits (immutable):**
  - `a00802d` — `feat(lock): add minimalist hyprlock config and Super+L keybind`
  - `75728cc` — `feat(hyprland): add floating-only macOS hyprbars and terminal glass opacity`
  - `cc0248d` — `fix(hyprland): pass command strings to hyprbars plugin actions`
- **Execution:** `Kimi (kimi-k3.1-pro, attempt 1/5 on all 3 plans — 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - `hyprlock` (`0.9.7-4`) provides GPU-accelerated native Wayland lock screen bound to `SUPER + L` with double-launch guard.
  - `orion-terminal-glass` scopes translucent opacity (`0.86 override 0.80 override 1.0 override`) solely to terminal classes so normal apps/XWayland popups stay 100% opaque and sharp.
  - `hyprbars` C++ plugin requires string commands (`"hyprctl dispatch ..."`) for `on_double_click` and `add_button` (caught during Architect diff audit of `75728cc` and fixed in `cc0248d`).
  - `orion-no-bar-tiled` hides `hyprbars` whenever `float = false`; `configure_gtk_buttons()` sets `gtk-decoration-layout=close,minimize,maximize:` for GTK3/GTK4 + `gsettings` to align app CSD controls on the left.
- **Attempt log:**
  - Plan 023 (`a00802d`), Plan 024 (`75728cc`), Plan 025 (`cc0248d`): all passed on Kimi attempt 1/5.
  - Architect audit: Verified full branch diff, caught C++ plugin closure-vs-string quirk in `75728cc`, verified `cc0248d`, `bash -n install.sh`, `luac -p hypr/*.lua`, and `./tools/check-gates.sh`.
- **Handoff notes for next AI:**
  - When `src/ui/dock/` is built, update the yellow `hyprbars` minimize button (`special:hidden`) to dock minimization and delete the corresponding item from `docs/TODO.md`.

## [T-020] 2026-12-06 — Reduce Tiled Window Inner Gap by 1px (`feat/default-wallpaper`) {#t-020}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-020]`) | **Plan:** `docs/plans/022-reduce-gaps-in.md`
- **Commits (immutable):** `dbe0d39` — `style(hyprland): reduce gaps_in from 6 to 5`
- **Execution:** `Kimi (attempt 1/5, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - Updated `gaps_in` from `6` to `5` in `hypr/orion_vars.lua`.
- **Attempt log:**
  - Attempt 1/5: Applied exact 1-line edit, passed `./tools/check-gates.sh`, committed `dbe0d39`.
  - Architect audit: Verified diff and `luac -p hypr/orion_vars.lua`.
- **Handoff notes for next AI:**
  - Default `gaps_in` is now `5` (`gaps_out = 14`).

## [T-019] 2026-12-06 — Minimalist Default Orion Wallpaper (`hyprpaper` 0.8) (`feat/default-wallpaper`) {#t-019}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-019]`) | **Plan:** `docs/plans/021-default-wallpaper-hyprpaper.md`
- **Commits (immutable):** `d02bf33` — `feat(wallpaper): add minimalist default Orion wallpaper with hyprpaper`
- **Execution:** `Kimi (attempt 1/5, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - Verified Arch package `hyprpaper 0.8.5-5` uses block-based `wallpaper { monitor = ... path = ... fit_mode = cover }` syntax (no legacy `preload =`).
  - Installed `assets/wallpapers/orion-default.jpg` into `~/.local/share/orion/assets/wallpapers/` via `install.sh` (`$DATA_DIR` already wiped on `--uninstall`), and started `hyprpaper` guarded with `! pgrep -x hyprpaper` in `hypr/hyprland.lua`.
  - Also hardened `orion` autostart in `hypr/hyprland.lua` to prefer `$HOME/.local/bin/orion` with `PATH` fallback.
- **Attempt log:**
  - Attempt 1/5: Created `hypr/hyprpaper.conf`, updated `hypr/hyprland.lua` & `install.sh`, passed `./tools/check-gates.sh`, committed `d02bf33` in 1m0s.
  - Architect audit: Verified full diff, `bash -n install.sh`, `luac -p hypr/*.lua`, `./tools/check-gates.sh`, and removed completed wallpaper entry from `docs/TODO.md`.
- **Handoff notes for next AI:**
  - Future `orion settings` wallpaper selector can drop images in `~/.local/share/orion/assets/wallpapers/` or send `hyprctl hyprpaper wallpaper` IPC commands.

## [T-018] 2026-12-06 — Pure Crystal Glass Toast, Single-Instance Orion Daemon & Ghostty Dead-Keys Fix (`feat/orion-core-and-toasts`) {#t-018}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-018]`) | **Plan:** `docs/plans/020-claude-crystal-glass-single-instance-tildes.md`
- **Commits (immutable):** `aeb5ce1` — `fix(osd): pure crystal glass toast, single-instance daemon, and Ghostty dead keys` (refines `[T-017]` `c660753`)
- **Execution:** `Claude (/claude direct — live runtime & visual root-cause escalation)`
- **Technical reasoning & mental model:**
  - Live Arch inspection (`pgrep -af orion`) showed two concurrent `orion` instances (`15730` + `17022`) because `run_server` overwrote `orion.sock` without stopping the older process. Added `stop_previous_daemon()` in `src/main.rs` sending `IpcCommand::Quit` before startup.
  - Switched `src/ui/mod.rs` to `STYLE_PROVIDER_PRIORITY_USER`, removed dark `background-color` from `.orion-osd-pill` (keeping `background-color: transparent` + luminous white frosted gradient `0.24 -> 0.08` + `0.36` border + `0.50` inset rim), and lowered Hyprland `orion-overlay-blur` `ignore_alpha` to `0.04`.
  - Fixed Ghostty/GTK4 Wayland dead keys (`á, é, í, ó, ú`) by setting `hl.env("GTK_IM_MODULE", "simple")` and exporting `GTK_IM_MODULE="${GTK_IM_MODULE:-simple}"` in `terminal_launcher()`.
- **Attempt log:**
  - Claude direct (`aeb5ce1`): Applied all 5 file updates, passed `./tools/check-gates.sh` (0 warnings, 12/12 tests) in 30s.
  - Architect audit: Inspected full diff across `src/`, `assets/`, and `hypr/`; verified `luac -p` and `./tools/check-gates.sh`.
- **Handoff notes for next AI:**
  - Keep `GTK_IM_MODULE=simple` unless the user explicitly installs `fcitx5`/`ibus`; never stack dark `background-color` underneath frosted crystal `background-image` gradients.

## [T-017] 2026-12-06 — Authentic macOS Frosted Glassmorphism for Toast & Blur Optics (`feat/orion-core-and-toasts`) {#t-017}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-017]`) | **Plan:** `docs/plans/019-claude-authentic-glassmorphism.md`
- **Commits (immutable):** `c660753` — `style(osd): authentic macOS frosted glassmorphism with specular highlight and vibrant blur` (refines `[T-016]` `9f2f8d6`)
- **Execution:** `Claude (/claude direct — visual polish escalation)`
- **Technical reasoning & mental model:**
  - Lowering `@orion_surface_elevated` alpha from `0.62` to `0.34` and `orion-overlay-blur` `ignore_alpha` to `0.15` lets Hyprland's Kawase blur (`size = 12, passes = 4, vibrancy = 0.35, contrast = 1.12, brightness = 1.08, noise = 0.018`) show cleanly through the pill while keeping transparent rounded corners sharp.
  - Added vertical glass gradient (`@orion_glass_top` -> `@orion_glass_bottom`), `inset 0 1px 0 @orion_glass_rim`, and `@orion_text_shadow` for unmistakable macOS crystal legibility.
- **Attempt log:**
  - Claude direct (`c660753`): Applied all 4 file updates, passed `./tools/check-gates.sh` (0 warnings, 12/12 tests) in 29s.
  - Architect audit: Verified full diff, `luac -p hypr/*.lua`, and `./tools/check-gates.sh`.
- **Handoff notes for next AI:**
  - Reuse `@orion_glass_top`, `@orion_glass_bottom`, `@orion_glass_rim`, and `@orion_text_shadow` across future floating glass surfaces (island, popovers, launcher) for visual consistency.

## [T-016] 2026-12-06 — Stronger Frosted Glass Blur & Toast Text Legibility (`feat/orion-core-and-toasts`) {#t-016}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-016]`) | **Plan:** `docs/plans/018-stronger-glass-blur.md`
- **Commits (immutable):** `9f2f8d6` — `style(osd): increase frosted glass blur and text contrast`
- **Execution:** `Kimi (attempt 1/5, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - Increased `blur_size` (6 -> 10) and `blur_passes` (3 -> 4) in `hypr/orion_vars.lua`, tuned `@orion_surface_elevated` (0.48 -> 0.62) and `@orion_border` (0.16 -> 0.20) in `assets/styles/tokens.css`, and set `.orion-osd-label` `font-weight: 600` in `assets/styles/osd.css`.
- **Attempt log:**
  - Attempt 1/5: Applied exact 3-file style update, passed `./tools/check-gates.sh`, committed `9f2f8d6` in 55s.
  - Architect audit: Verified full diff, `luac -p hypr/*.lua`, and `./tools/check-gates.sh`.
- **Handoff notes for next AI:**
  - CSS/Hyprland style tweaks can be tested instantaneously via `cp assets/styles/*.css ~/.local/share/orion/assets/styles/ && ~/.local/bin/orion reload-css && hyprctl reload` without recompiling Rust.

## [T-015] 2026-12-06 — Glassmorphism Toast Fix, `settings.json` Path Fix, Zero Warnings, Hidden Drawer Toast & `docs/TODO.md` (`feat/orion-core-and-toasts`) {#t-015}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-015]`) | **Plan:** `docs/plans/017-claude-toast-glass-i18n-and-hidden.md`
- **Commits (immutable):** `a6ccf55` — `fix(osd): true glassmorphism toast, settings.json path, and hidden drawer toast` (fixes `[T-014]` Kimi commits `83bfb9c`, `d619da6`)
- **Execution:** `Claude (/claude direct — runtime/visual bug escalation)`
- **Technical reasoning & mental model:**
  - `src/core/settings.rs::default_config_path()` pointed to `orion/config.json` instead of `orion/settings.json` (which `install.sh` creates), so Orion always fell back to `Language::En`. Fixed + added regression test in `tests/core_tests.rs`.
  - GTK4's default `window.background` painted an opaque rectangle behind `.orion-osd-pill`, and `0.86` surface alpha blocked Hyprland's Kawase blur. Overrode `window.orion-osd-window.background` to transparent, lowered glass tokens (`0.44` / `0.48` + `0.16` light border), and styled `.orion-osd-pill` as a `999px` frosted pill with `box-shadow: none`.
  - Removed unused `thiserror` from `Cargo.toml` (tracked in new `docs/TODO.md` for future `src/core/errors.rs`).
  - Replaced `hl.notification.create` on `Super+Shift+H` in `hypr/hyprland.lua` with `$HOME/.local/bin/orion toast ... || orion toast ...`.
- **Attempt log:**
  - Claude direct (`a6ccf55`): Applied all 4 fixes + regression test, passed `./tools/check-gates.sh` with 0 warnings and 12/12 tests in 48s.
  - Architect audit: Inspected full diff across `Cargo.toml`, `src/`, `tests/`, `assets/`, and `hypr/`; verified `luac -p` and `./tools/check-gates.sh`.
- **Handoff notes for next AI:**
  - Always override `window.<class>.background { background-color: transparent; background-image: none; box-shadow: none; }` on every GTK4 transparent/floating layer-shell surface.
  - Maintain `docs/TODO.md` strictly: add deferred ideas when postponed, delete them once implemented.

## [T-014] 2026-12-06 — Orion Rust Core, Unified GTK4 Toasts, Workspace Toast & Router Improvements (`feat/orion-core-and-toasts`) {#t-014}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-014]`) | **Plans:** `docs/plans/013-rust-core-and-i18n.md`, `docs/plans/014-services-ipc-hyprland.md`, `docs/plans/015-gtk4-toast-surface-and-main.md`, `docs/plans/016-installer-rust-build.md`
- **Commits (immutable):**
  - `83bfb9c` — `feat(core): scaffold Rust crate, bilingual i18n, settings, IPC, and Hyprland parser`
  - `4dbb6b9` — `feat(services): add async Unix IPC and Hyprland workspace toast listener`
  - `d619da6` — `feat(ui): add GTK4 glassmorphism toast overlay and orion binary wiring`
  - `5b86ac3` — `feat(installer): build and install orion binary and CSS styles`
- **Execution:** `Kimi (kimi-k3.1-pro)` across all 4 plans — **0 Claude tokens used** (Plan 013: 1/3 after `rustup default stable`; Plan 014: 2/3; Plan 015: 2/3; Plan 016: 1/5).
- **Technical reasoning & mental model:**
  - `gtk4-layer-shell 0.9` requires `gtk4 0.11` (`gtk4-sys 0.11`), compiling cleanly against Arch's GTK `4.24.2` + `gtk4-layer-shell` `1.3.0`.
  - Strict layer isolation enforced: `src/core/` (pure domain, zero GTK/tokio), `src/services/` (`tokio` Unix IPC + Hyprland `.socket2.sock` deduplicated workspace watcher), `src/ui/` (GTK4 + `gtk4-layer-shell` on GLib main thread with `ApplicationHoldGuard` and coalescing `SourceId`), composition solely in `src/main.rs`.
  - `orion-osd` namespace matches Hyprland's `orion-overlay-blur` `hl.layer_rule` for automatic GPU Kawase blur.
  - Upgraded `tools/run-coder.sh` to `KIMI_MAX_ATTEMPTS=5` + `check_environment()` / `is_environment_error()` (exit code 2 without burning Kimi attempts or escalating to Claude).
- **Attempt log:**
  - Plan 013: Initial run blocked by host missing `rustup default stable` (not a code error); once `rustup default stable` was set, Kimi passed on attempt 1/3 (`83bfb9c`).
  - Plan 014: Attempt 1 hit `max_turns (12)` while debugging a deterministic socket-close assertion in `tests/services_tests.rs`; Attempt 2 fixed the test cleanly and passed (`4dbb6b9`).
  - Plan 015: Attempt 1 hit `max_turns (12)` creating 7 files; Attempt 2 completed `src/main.rs`, passed all gates, and committed (`d619da6`).
  - Plan 016: Passed on attempt 1/5 (`5b86ac3`).
  - Architect audit: Inspected full contents of `tokens.css`, `osd.css`, `theme_loader.rs`, `osd/mod.rs`, `ui/mod.rs`, `main.rs`, and `install.sh` diff; all gates and 11 tests passed.
- **Handoff notes for next AI:**
  - Note for `--windowed` mode in `src/ui/mod.rs`: `application.run()` forwards CLI args to GTK4; if `--windowed` triggers a GTK unknown-flag warning in future dev previews, switch to `application.run_with_args::<&str>(&[])`.
  - `thiserror` is in `Cargo.toml` ready for `src/core/errors.rs` (`OperationalError`) in upcoming service tasks.

## [T-013] 2026-12-06 — Fix Invalid Notification Icon in Hidden Drawer Notice (`fix/hyprland-popup-blur`) {#t-013}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-013]`) | **Plan:** `docs/plans/012-claude-fix-notification-icon.md`
- **Commits (immutable):** `51744e6` — `fix(hyprland): remove invalid icon=-1 from hidden drawer notification` (fixes `[T-012]` Kimi commit `c34ad7b`)
- **Execution:** `Claude (/claude direct — runtime bug escalation)`
- **Technical reasoning & mental model:**
  - Hyprland `0.57.2` rejects `icon = -1` inside `hl.notification.create(...)`; `icon` is optional in `HL.NotificationOptions`.
  - Omitted `icon` and wrapped `hl.notification.create` in `pcall` so `hidden_notice` is only stored on success.
- **Attempt log:**
  - Prior Kimi `[T-012]` (`c34ad7b`): Passed `icon = -1`, causing runtime error on `Super+Shift+H`.
  - Claude direct (`51744e6`): Removed `icon = -1`, added `pcall`, passed `./tools/check-gates.sh` in 16s.
  - Architect audit: Verified full diff and `luac -p hypr/*.lua`.
- **Handoff notes for next AI:**
  - Never pass negative integers to `hl.notification.create`'s `icon` field in Hyprland Lua; omit `icon` or use valid named icons.

## [T-012] 2026-12-06 — Hidden Drawer Subtle Text Banner & Keyboard Resize (`fix/hyprland-popup-blur`) {#t-012}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-012]`) | **Plan:** `docs/plans/011-hidden-banner-and-kb-resize.md`
- **Commits (immutable):** `c34ad7b` — `feat(hyprland): add hidden drawer banner and Super+Shift+Arrows resize`
- **Execution:** `Kimi (attempt 1/3, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - Verified `hl.notification.create({ text, timeout, color, icon, font_size })` and `HL.Notification:is_alive()`/`:dismiss()` in `/usr/share/hypr/stubs/hl.meta.lua`.
  - Persisting `language` in `~/.config/orion/hypr_vars.lua` allows Hyprland Lua notices to honor the user's `en`/`es` preference installed by `install.sh`.
  - Added `{ repeating = true }` `hl.dsp.window.resize({ x, y, relative = true })` binds in 40px increments on `Super+Shift+Left/Right/Up/Down`.
- **Attempt log:**
  - Attempt 1/3: Updated `hypr/orion_vars.lua`, `hypr/hyprland.lua`, and `install.sh`, passed `./tools/check-gates.sh`, committed `c34ad7b` in 50s.
  - Architect audit: Verified full diff, `bash -n install.sh`, `luac -p hypr/*.lua`, and `./tools/check-gates.sh`.
- **Handoff notes for next AI:**
  - Once Orion's GTK4 top bar / OSD is built, the `special:hidden` banner can optionally be superseded by a subtle Orion bar indicator.

## [T-011] 2026-12-06 — Special Workspace Backdrop Cue & Stay-in-Drawer Unhide (`fix/hyprland-popup-blur`) {#t-011}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-011]`) | **Plan:** `docs/plans/010-special-hidden-polish.md`
- **Commits (immutable):** `0a84baa` — `feat(hyprland): dim special workspace backdrop and keep focus on unhide`
- **Execution:** `Kimi (attempt 1/3, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - `decoration.dim_special = 0.35` and `decoration.blur.special = true` (verified in `hl.meta.lua`) subtly dim and blur the underlying desktop whenever `special:hidden` is open.
  - Setting `follow = false` in `hl.dsp.window.move({ workspace = ws.id, follow = false })` returns the unhidden window to the active workspace without kicking the user out of `special:hidden`.
- **Attempt log:**
  - Attempt 1/3: Applied exact 3-line edit in `hypr/hyprland.lua`, passed `./tools/check-gates.sh`, committed `0a84baa` in 38s.
  - Architect audit: Verified full diff and `luac -p hypr/*.lua`.
- **Handoff notes for next AI:**
  - `Super+H` hides/unhides with `follow = false` in both directions; `Super+Shift+H` toggles `special:hidden`.

## [T-010] 2026-12-06 — Fix XWayland/Spotify Popup Blur & Add Super+H Hide/Show (`fix/hyprland-popup-blur`) {#t-010}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-010]`) | **Plan:** `docs/plans/009-claude-xwayland-blur-and-hide.md`
- **Commits (immutable):** `20d8a39` — `fix(hyprland): disable blur on XWayland popups and add Super+H hide` (follows `[T-009]` Kimi commit `c19edb6`)
- **Execution:** `Claude (/claude direct — runtime/visual bug escalation)`
- **Technical reasoning & mental model:**
  - Spotify's menus on XWayland are unmanaged floating windows rather than Wayland `xdg_popup`s, so `decoration.blur.popups = false` (`c19edb6`) did not strip blur from their shadow margins.
  - Added `xwayland-popup-no-decor` (`class="^$", title="^$", xwayland=true, float=true`) and `xwayland-untitled-no-decor` (`title="^$", xwayland=true, float=true`) with `no_blur = true`, `no_shadow = true`, `border_size = 0`, `rounding = 0`.
  - Added smart `SUPER + H` callback (moves active window to `special:hidden` without following, or restores it to `mon.active_workspace.id` when already in `special:hidden`) and `SUPER + SHIFT + H` (`toggle_special("hidden")`).
- **Attempt log:**
  - Prior Kimi `[T-009]` (`c19edb6`): Disabled `blur.popups` and forced window opacity, but XWayland popup blur persisted at runtime.
  - Claude direct (`20d8a39`): Added XWayland window rules + `Super+H` / `Super+Shift+H`, passed `./tools/check-gates.sh` in 35s.
  - Architect audit: Verified full `git diff HEAD~1 -- hypr/hyprland.lua` and `luac -p hypr/*.lua`.
- **Handoff notes for next AI:**
  - Verify on live Hyprland 0.57.2 whether `no_blur` / `no_shadow` reload cleanly without Lua property warnings (or if Spotify menus carry a non-empty `title`/`class` requiring a `spotify`-scoped rule).

## [T-009] 2026-12-06 — Disable App Popup Blur & Forced Window Opacity (`fix/hyprland-popup-blur`) {#t-009}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-009]`) | **Plan:** `docs/plans/008-fix-popup-blur.md`
- **Commits (immutable):** `c19edb6` — `fix(hyprland): disable popup blur and forced window opacity`
- **Execution:** `Kimi (attempt 1/3, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - `decoration.blur.popups = true` blurred the transparent shadow padding around XWayland/Electron dropdown menus (like Spotify's File/Edit/Playback), and `active_opacity = 0.97` / `inactive_opacity = 0.94` bled background blur through normal apps.
  - Set `blur.popups = false`, `active_opacity = 1.0`, `inactive_opacity = 1.0` while preserving `orion-overlay-blur` layer rule.
- **Attempt log:**
  - Attempt 1/3: Updated `hypr/hyprland.lua`, passed `./tools/check-gates.sh`, committed `c19edb6` in 32s.
  - Architect audit: Verified full diff and `luac -p hypr/*.lua`.
- **Handoff notes for next AI:**
  - Keep normal application windows opaque (`1.0`) and `blur.popups = false`; apply glassmorphism only on Orion layer surfaces (`orion-overlay-blur`) and opt-in apps.

## [T-008] 2026-12-06 — 100% Monitor Scale, Sharp XWayland & Keyboard Layout Setup (`feat/hyprland-lua-and-installer`) {#t-008}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-008]`) | **Plan:** `docs/plans/007-scale-xwayland-keyboard.md`
- **Commits (immutable):** `19e2869` — `fix(hyprland): set 100% scale, sharp XWayland, and kb_layout setup`
- **Execution:** `Kimi (attempt 1/3, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - `scale = "auto"` picked `1.25` on the user's laptop, causing blurry XWayland apps (Spotify) and reducing logical half-screen width below Spotify's ~800px minimum.
  - Set `monitor_scale = 1` in `hypr/orion_vars.lua`, wired `scale = vars.monitor_scale`, and enabled `xwayland = { force_zero_scaling = true }` (verified in `HL.ConfigOpt.Xwayland` in `/usr/share/hypr/stubs/hl.meta.lua`).
  - Added `detect_kb_layout()` and bilingual `kb_layout` prompt in `install.sh`, persisting `kb_layout` to `~/.config/orion/hypr_vars.lua` and initial `settings.json`.
- **Attempt log:**
  - Attempt 1/3: Updated all 3 files cleanly, passed `./tools/check-gates.sh`, committed `19e2869`.
  - Architect audit: Verified full diff, `bash -n install.sh`, `luac -p hypr/*.lua`, and `./tools/check-gates.sh`.
- **Handoff notes for next AI:**
  - Future `orion settings` should read/write `kb_layout` and `monitor_scale` in `settings.json` + `~/.config/orion/hypr_vars.lua`.

## [T-007] 2026-12-06 — Simplify Floating Snap to Single-Arrow Actions (`feat/hyprland-lua-and-installer`) {#t-007}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-007]`) | **Plan:** `docs/plans/006-simplify-orion-snap.md`
- **Commits (immutable):** `6ad9847` — `refactor(hyprland): simplify floating snap to single-arrow actions`
- **Execution:** `Kimi (attempt 1/3, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - Live Arch testing showed simultaneous 2-arrow chords were unreliable/unnecessary when tiling mode already handles 3+ pane layouts.
  - Removed `held` state and release binds; kept single-arrow floating snap (`up` maximize, `left`/`right` 50% full-height, `down` restore saved geometry or center) and tiled move.
  - Fixed `mon.reserved` fallback indices to `[left, top, right, bottom]` and rounded resize/move coordinates with `math.floor`.
- **Attempt log:**
  - Attempt 1/3: Simplified `hypr/orion_snap.lua`, passed `./tools/check-gates.sh`, committed `6ad9847`.
  - Architect audit: Verified full diff and `luac -p hypr/*.lua`.
- **Handoff notes for next AI:**
  - `hypr/orion_snap.lua` is now single-arrow only and ready for Orion's `32px` top bar reserved area.

## [T-006] 2026-12-06 — Floating Window Snap Chords & Updated Keybinds (`feat/hyprland-lua-and-installer`) {#t-006}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-006]`) | **Plan:** `docs/plans/005-hyprland-snap-and-binds.md`
- **Commits (immutable):** `3f87036` — `feat(hyprland): add floating snap chords and updated keybinds`
- **Execution:** `Kimi (attempt 1/3, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - Verified native Hyprland 0.57.2 Lua APIs (`hl.bind` Lua callbacks + `{ release = true, ignore_mods = true }`, `hl.get_active_window()`, `hl.get_active_monitor()`, `hl.dispatch(hl.dsp.window.resize/move/center)`).
  - `hypr/orion_snap.lua` tracks `held = { left, right, up, down }` so holding `Super` + any horizontal + vertical arrow snaps to the corresponding quarter regardless of press order, while single `Super+Up` always maximizes and `Super+Down` restores pre-snap geometry or centers.
  - `Super+Ctrl+Left/Right` and `Super+Ctrl+Shift+Left/Right` use `r-1`/`r+1` for unlimited dynamic workspace navigation without mouse wheel bindings.
- **Attempt log:**
  - Attempt 1/3: Created `hypr/orion_snap.lua`, updated `hypr/hyprland.lua`, passed `./tools/check-gates.sh`, committed `3f87036`.
  - Architect audit: Verified full diff + `luac -p hypr/*.lua`. Noted minor future refinement in `hypr/orion_snap.lua`: confirm `mon.reserved` index order (`[left, top, right, bottom]` vs `[top, bottom, left, right]`) and `math.floor` integer rounding once top bar reserved area is active or if runtime check flags it.
- **Handoff notes for next AI:**
  - Orion keybinds are now: `Super+T` (terminal), `Super+Q` (close), `Super+Space` (launcher), `Super+C` (island toggle), `Super+I` (settings), `Super+Ctrl(+Shift)+Left/Right` (workspaces).

## [T-005] 2026-12-05 — Remove Super+Return Terminal Keybind (`feat/hyprland-lua-and-installer`) {#t-005}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-005]`) | **Plan:** `docs/plans/004-remove-super-return.md`
- **Commits (immutable):** `61b9a9f` — `chore(hyprland): remove Super+Return terminal binding`
- **Execution:** `Kimi (attempt 1/3, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - Removed redundant `SUPER + Return` binding from `hypr/hyprland.lua`; only `SUPER + T` launches the terminal.
- **Attempt log:**
  - Attempt 1/3: Removed exact line, passed `./tools/check-gates.sh`, committed `61b9a9f`.
  - Architect audit: Verified full diff and `luac -p hypr/hyprland.lua`.
- **Handoff notes for next AI:**
  - Terminal keybind is exclusively `Super+T`.

## [T-004] 2026-12-05 — Update Hyprland Close & Terminal Keybinds (`feat/hyprland-lua-and-installer`) {#t-004}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-004]`) | **Plan:** `docs/plans/003-hyprland-keybinds.md`
- **Commits (immutable):** `1a094c9` — `chore(hyprland): bind Super+Q to close window and Super+T to terminal`
- **Execution:** `Kimi (attempt 1/3, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - Updated `hypr/hyprland.lua` lines 116–118: `SUPER + T` and `SUPER + Return` invoke `terminal_launcher()`, `SUPER + Q` invokes `hl.dsp.window.close()`.
- **Attempt log:**
  - Attempt 1/3: Applied exact edit, passed `./tools/check-gates.sh`, committed `1a094c9` in 23s.
  - Architect audit: Verified full diff and `luac -p hypr/hyprland.lua`.
- **Handoff notes for next AI:**
  - Keep `Super+Q` = close window and `Super+T` = terminal across all future docs and shortcuts.

## [T-003] 2026-12-05 — Installer ANSI Colors & Automatic SDDM Setup (`feat/hyprland-lua-and-installer`) {#t-003}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-003]`) | **Plan:** `docs/plans/002-installer-colors-sddm.md`
- **Commits (immutable):** `19671b1` — `feat(installer): add ANSI colors and SDDM display manager setup`
- **Execution:** `Kimi (attempt 2/3, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - ANSI escape sequences use Bash `$'\033[...'` syntax and activate only when `[[ -t 1 && -z "${NO_COLOR:-}" ]]` so piped logs and `NO_COLOR=1` runs remain clean.
  - `has_active_display_manager()` checks `systemctl is-enabled --quiet` across `display-manager.service`, `sddm.service`, `gdm.service`, `lightdm.service`, `greetd.service`, and `ly.service` so `sddm` is installed and enabled only on systems lacking a display manager.
- **Attempt log:**
  - Attempt 1/3: Added color helpers and SDDM logic before hitting `max_turns (12)` prior to wiring `print_banner`.
  - Attempt 2/3: Wired `print_banner`, verified `./tools/check-gates.sh`, and committed `19671b1`.
  - Architect audit: Verified full `git diff HEAD~1 -- install.sh`, `bash -n install.sh`, `./install.sh --help`, and `./tools/check-gates.sh`.
- **Handoff notes for next AI:**
  - SDDM theming can later be added as an optional step in `install.sh` without touching the existing display-manager preservation check.

## [T-002] 2026-12-05 — Hyprland Native Lua Base & Arch Installer v1 (`feat/hyprland-lua-and-installer`) {#t-002}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-002]`) | **Plan:** `docs/plans/001-hyprland-lua-installer.md`
- **Commits (immutable):** `355e14e` — `feat(hyprland): add native Lua config and Arch installer`
- **Execution:** `Kimi (attempt 2/3, 0 Claude tokens used)`
- **Technical reasoning & mental model:**
  - Verified Hyprland `0.57.2-2` Lua API directly from `/usr/share/hypr/hyprland.lua` and `/usr/share/hypr/stubs/hl.meta.lua` (`hl.monitor`, `hl.env`, `hl.config`, `hl.curve`, `hl.animation`, `hl.window_rule`, `hl.layer_rule`, `hl.bind`, `hl.dsp.*`, `hl.on`).
  - `hypr/orion_vars.lua` merges `~/.config/orion/hypr_vars.lua` via `pcall(dofile, ...)` so user customizations survive repo updates.
  - `terminal_launcher()` in `hypr/hyprland.lua` tries `vars.terminal` then falls back through `ghostty`, `kitty`, `alacritty`, `foot`, `wezterm`, `xdg-terminal-exec` so uninstalling `ghostty` never breaks terminal keybinds.
  - `install.sh` validates backup paths strictly against `$HOME/.config/hypr.orion-backup-*` before restoring on `--uninstall`, uses `pacman -S --needed`, and writes initial `~/.config/orion/settings.json` only if missing.
  - Moonshot API (`https://api.moonshot.ai/anthropic`) returned 404 for `kimi-k3.1-pro[1m]` and 200 for `kimi-k3.1-pro`; updated `tools/run-coder.sh` to default to `kimi-k3.1-pro` and strip any trailing `[1m]`.
- **Attempt log:**
  - Attempt 1/3: `kimi-k3.1-pro` created `hypr/orion_vars.lua` and `hypr/hyprland.lua` before hitting `max_turns (12)`.
  - Attempt 2/3: Completed `install.sh`, ran `./tools/check-gates.sh`, and committed `355e14e`.
  - Architect audit: Verified full diff of all 3 files + `bash -n install.sh`, `./install.sh --help`, `luac -p hypr/*.lua`, and `./tools/check-gates.sh`.
- **Handoff notes for next AI:**
  - Whenever a new system package, font, or CLI tool is introduced in Rust/UI tasks, add it to the `packages` array in `install.sh`.
  - When `Cargo.toml` is added, extend `install.sh` (`install` and `--update`) to compile and install the `orion` binary into `~/.local/bin/orion` (or `/usr/local/bin/orion`).

## [T-001] 2026-12-05 — Installer, Bilingual i18n (`en`/`es`) & Flexible Workflow Rules (`docs/installer-i18n-rules`) {#t-001}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-001]`) | **Plan:** `N/A` (architect rules & living docs alignment)
- **Commits (immutable):** `docs/installer-i18n-rules` — `docs(rules): add installer rule and bilingual en/es UI requirement`
- **Execution:** `Antigravity (agy)` (docs & rules update)
- **Technical reasoning & mental model:**
  - Orion will be published on GitHub for Arch Linux users starting from blank or partial installs; therefore `install.sh` must be idempotent (`pacman -S --needed`), keep the system clean, back up `~/.config/hypr` with a timestamp, restore on `--uninstall`, and be updated incrementally whenever any new dependency is added.
  - Default terminal is `ghostty` (with installer alternatives), stored configurably so uninstalling or swapping it never breaks Orion.
  - All user-visible UI text must support both English (`en`, default) and Spanish (`es`) via `src/core/i18n.rs`, chosen during installation and stored in `settings.json`.
  - Verified on host Arch Linux: `hyprland 0.57.2-2` links `liblua.so.5.5` and ships `/usr/share/hypr/hyprland.lua` + `/usr/share/hypr/stubs` for reference when authoring `hypr/hyprland.lua`.
- **Attempt log:**
  - Single-pass rules & docs alignment.
- **Handoff notes for next AI:**
  - Every UI/service task must add both `en` and `es` entries in `src/core/i18n.rs` (default `en`).
  - Whenever a new system package, font, or CLI tool is introduced, update `install.sh` in the same task or immediately after.
  - Do not enforce rigid Phase 1..6 ordering; follow user priorities and offer clear next-step options.

## [T-000] 2026-12-05 — Clean Phase 0 Foundation (`main`) {#t-000}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-000]`) | **Plan:** `N/A` (initial repository bootstrap)
- **Commits (immutable):** Initial `main` commit (`chore: bootstrap Orion Phase 0 foundation, 3-tier AI rules, skills, and tooling`)
- **Execution:** `Antigravity (agy)` (clean Phase 0 repository bootstrap)
- **Technical reasoning & mental model:**
  - 3-tier workflow: `agy` (Architect/Reviewer/Documenter) -> `Kimi` (`kimi-k3.1-pro[1m]`, up to 3 automatic attempts against `./tools/check-gates.sh`) -> `Claude` (`sonnet`, `CLAUDE_MAX_TURNS=12`, auto-fallback after 3 Kimi failures or direct via `/claude`).
  - `tools/run-coder.sh` preserves non-zero exit codes via `|| KIMI_EXIT=$?`, detects `Error: Reached max turns` / `Execution error` in `KIMI_LOG`, maps `ANTHROPIC_DEFAULT_{OPUS,SONNET,HAIKU}_MODEL` to `$KIMI_MODEL`, and blocks `git push`, `git reset`, `git commit --amend`, and `sudo`.
  - `.claude/rules/` loads conditionally by path glob (`src/**/*.rs`, `src/ui/**/*.rs` + `assets/styles/**/*.css`, `hypr/**/*.lua`) to minimize coder prompt tokens.
- **Attempt log:**
  - Verified end-to-end in an isolated sandbox before generating this clean single-commit Phase 0 baseline; `bash -n tools/*.sh` and `./tools/check-gates.sh` passed.
- **Handoff notes for next AI:**
  - No Rust crate (`Cargo.toml`) exists yet. Start Phase 1 on a new branch from `main` as `[T-001]` (`docs/plans/001-*.md`), keeping plans small (2–5 files, <= 45 lines).
