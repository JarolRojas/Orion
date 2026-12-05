---
name: new-ui-surface
description: Blueprint for planning a new GTK4 + gtk4-layer-shell desktop surface, component, or independent tray icon popover adhering to Orion's macOS glassmorphism design system.
---

# New UI Surface / Popover Blueprint

Use this skill when planning any new visual surface (`bar`, `island`, `launcher`, `osd`, `notifications`, `settings`, `dock`, or independent tray popovers).

## Design & Architecture Checklist
1. **Layer Isolation:**
   - UI lives in `src/ui/<surface>/` and imports only `core/`, `gtk4`, `gtk4-layer-shell`, `async_channel`, and `ui/components/`.
   - Never import `services/` or run blocking I/O on the GTK thread. Send user commands via `ShellAction` (`send_blocking`).
2. **Surface Configuration (`gtk4-layer-shell`):**
   - Use namespace `"orion-<surface>"` (e.g., `orion-island`, `orion-launcher`, `orion-osd`, `orion-notifications`).
   - Support `--windowed` fallback cleanly for desktop previews.
   - Ensure `hypr/hyprland.lua` `hl.layer_rule` covers the new floating surface namespace for GPU Kawase blur.
3. **Modular CSS (`assets/styles/<surface>.css`):**
   - Register the stylesheet filename in `src/ui/theme_loader.rs`.
   - Use **zero** literal colors (`#hex`, `rgb()`, `rgba()`); reference only `@orion_*` tokens or `alpha(@orion_*, ...)`.
   - Follow spacing (`4px` grid) and radii (`18px` surfaces/popovers, `12px` inner cards, `10px` controls, `999px` pills).
4. **Visual & Language Rules:**
   - `"Inter", sans-serif` font; `.orion-numeric` (`tabular-nums`) on changing numbers.
   - Native `-symbolic` icons only; zero emojis.
   - All visible strings, tooltips, and error notices in friendly, concise **Spanish**.
5. **IPC Integration (if toggleable):**
   - Wire CLI subcommand -> `IpcCommand` (`src/core/ipc.rs` & `src/main.rs`) -> `src/ui/mod.rs`.
6. **Coder Selection:** Use `--coder auto` (Kimi) for standard GTK4 widgets/CSS; consider `--coder claude` only for tricky `gtk4-layer-shell` focus/keyboard-grab/Cairo animation edge cases.
