---
paths:
  - "hypr/**/*.lua"
---

# Hyprland Native Lua Rules

- Use **Hyprland's native Lua API** (`hl.monitor`, `hl.env`, `hl.on`, `hl.config`, `hl.curve`, `hl.animation`, `hl.window_rule`, `hl.layer_rule`, `hl.bind`, `hl.dsp.*`, `hl.dispatch`).
- Never emit legacy `.conf` syntax or string commands like `hyprctl dispatch fullscreen 1`; use `hl.dsp.window.*` / `hl.dispatch(...)`.
- Apply Kawase blur (`hl.layer_rule`) only to floating overlay surfaces (`^orion-(island|launcher|osd|notifications|popover).*$`), never to the transparent `orion-bar`.
- Keep floating-first desktop behavior (`orion-float-all`), GNOME-style `Super+Arrow` snapping, `Alt+Tab` window cycling, and `orion` IPC keybinds intact.
