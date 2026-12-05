# Plan 009 (Claude Escalation) — Fix XWayland/Spotify Popup Blur & Add Super+H Hide/Show

## Original Task & Goal
1. Eliminate the light frosted/blurry box appearing behind Spotify's dropdown menus (File, Edit, Playback) and other XWayland app popups.
2. Add smart window hide/show shortcuts: `SUPER + H` (hide active window to `special:hidden`, or restore it to the active workspace if already in `special:hidden`) and `SUPER + SHIFT + H` (toggle the `special:hidden` drawer).

## What Kimi Already Tried (Commits + Gaps)
- Commit `c19edb6` (`[T-009]`): Kimi edited `hypr/hyprland.lua` to set `active_opacity = 1.0`, `inactive_opacity = 1.0`, and `decoration.blur.popups = false`.
- Gap: After `hyprctl reload` on Arch Linux (Hyprland `0.57.2-2`), the blurry light backdrop behind Spotify's black dropdown menus STILL appears.

## User's Latest Explanation
- "ya hice el hyprctl reload y tambien el ./install.sh y sigue estando el blur."
- "me gusta la segunda opcion de esconderlo, pero que sea con super+h, que funcione asi: si yo hago super+h oculta la flotante o mosaico y si la vuelvo a presionar se muestre (pero claro, cuando hay mosaicos siempre hay una ventana activa, entonces lo que hara es ocultar solamente)."

## Exact Files & Root Cause Diagnosis
- `hypr/hyprland.lua` — edit decoration/window rules and add `Super+H` / `Super+Shift+H` bindings.
- Root cause of Spotify menu blur:
  - Spotify runs on **XWayland**, where dropdown menus are unmanaged/floating XWayland windows (not Wayland `xdg_popup`s), often matching `xwayland = true, class = "^$", title = "^$"` OR `xwayland = true, float = true` with transparent shadow margins.
  - Because `decoration.blur.enabled = true` is globally active, Hyprland blurs transparent regions of those XWayland popup windows unless a `hl.window_rule` disables blur/shadow/border on them (e.g. `no_blur = true`, `no_shadow = true`, `border_size = 0`, `rounding = 0` — verify exact Hyprland 0.57.2 Lua rule property names in `/usr/share/hypr/hyprland.lua` or `/usr/share/hypr/stubs/hl.meta.lua`; also consider `no_blur = true` on `xwayland = true, float = true, title = "^$"` and/or `decoration.blur.ignore_opacity = false` / `decoration.blur.new_optimizations = true` so opaque apps and XWayland popups never get frosted halos while `hl.layer_rule` `orion-overlay-blur` still blurs Orion overlays).

## Required Fix & Behavior
1. **Fix XWayland/Spotify popup blur in `hypr/hyprland.lua`:**
   - Ensure XWayland popup/unmanaged windows (`class = "^$", title = "^$", xwayland = true, float = true` and `xwayland = true, float = true, title = "^$"`) have blur, shadow, border, and rounding disabled using valid Hyprland 0.57.2 Lua `hl.window_rule` fields.
   - Keep `decoration.blur.enabled = true` and `hl.layer_rule` `orion-overlay-blur` intact for Orion's floating overlays.
2. **Add `SUPER + H` and `SUPER + SHIFT + H` in `hypr/hyprland.lua`:**
   - `SUPER + H` (Lua callback): inspect `win = hl.get_active_window()`. If `not win`, return. If `win.workspace and win.workspace.name == "special:hidden"`, move `win` back to the active monitor's regular workspace (`mon = hl.get_active_monitor()`, `ws = mon and mon.active_workspace`, dispatch `hl.dsp.window.move({ workspace = ws.id })`). Otherwise hide `win` into `special:hidden` without following (`hl.dispatch(hl.dsp.window.move({ workspace = "special:hidden", follow = false }))`).
   - `SUPER + SHIFT + H`: `hl.dsp.workspace.toggle_special("hidden")` so the user can view/toggle hidden windows even when tiled windows are active.

## Constraints
- Native Hyprland 0.57.2 Lua API only; preserve all previous commits (`c19edb6`, etc.).
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, create a new Conventional Commit (`fix(hyprland): disable blur on XWayland popups and add Super+H hide`), never amend or push.
