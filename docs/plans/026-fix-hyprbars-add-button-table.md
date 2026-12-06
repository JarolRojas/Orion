# Plan 026 — Fix `hyprbars.add_button` Table Signature

## Goal
Update the 3 `hl.plugin.hyprbars.add_button` calls in `hypr/hyprland.lua` to pass the named Lua table `{ bg_color, fg_color, size, icon, action }` required by Hyprland 0.57.2's `hyprbars` plugin.

## Exact Files
- `hypr/hyprland.lua` — update the 3 `hl.plugin.hyprbars.add_button(...)` calls (lines 82–86).

## Contracts & Behavior
Replace the 3 positional `add_button` calls with:
```lua
if hl.plugin and hl.plugin.hyprbars and hl.plugin.hyprbars.add_button then
    hl.plugin.hyprbars.add_button({
        bg_color = "rgb(ff5f57)",
        fg_color = "rgb(ff5f57)",
        size = 12,
        icon = "",
        action = "hyprctl dispatch killactive",
    })
    hl.plugin.hyprbars.add_button({
        bg_color = "rgb(febc2e)",
        fg_color = "rgb(febc2e)",
        size = 12,
        icon = "",
        action = "hyprctl dispatch movetoworkspacesilent special:hidden",
    })
    hl.plugin.hyprbars.add_button({
        bg_color = "rgb(28c840)",
        fg_color = "rgb(28c840)",
        size = 12,
        icon = "",
        action = "hyprctl dispatch fullscreen 1",
    })
end
```

## Constraints
- Keep all other config, rules, and binds untouched.
- Follow `CLAUDE.md` finish protocol: run `./tools/check-gates.sh`, commit `fix(hyprland): pass named table to hyprbars add_button`, never push.
