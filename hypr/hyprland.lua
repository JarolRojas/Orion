local vars = require("orion_vars")
local snap = require("orion_snap")
local expose = require("orion_expose")

_G.orion_toggle_maximize = function()
    snap.toggle_maximize(vars)
end

_G.orion_snap_left = function()
    snap.snap_direction("left", vars)
end

_G.orion_snap_right = function()
    snap.snap_direction("right", vars)
end

_G.orion_snap_up = function()
    snap.snap_direction("up", vars)
end

_G.orion_snap_down = function()
    snap.snap_direction("down", vars)
end

local function is_hidden_workspace(name)
    return name == "special:hidden" or name:sub(1, 15) == "special:hidden-"
end

_G.orion_hide_window = function()
    local win = hl.get_active_window()
    local mon = hl.get_active_monitor()
    local ws = mon and mon.active_workspace
    if win and ws and ws.id and not (win.workspace and is_hidden_workspace(win.workspace.name)) then
        hl.dispatch(hl.dsp.window.move({ workspace = "special:hidden-" .. tostring(ws.id), follow = false }))
    end
end

_G.orion_unhide_window = function()
    local win = hl.get_active_window()
    if not win or not win.workspace or not is_hidden_workspace(win.workspace.name) then
        return
    end
    local mon = hl.get_active_monitor()
    local ws = mon and mon.active_workspace
    if ws and ws.id then
        hl.dispatch(hl.dsp.window.move({ workspace = ws.id, follow = false }))
    end
end

hl.monitor({ output = "", mode = "preferred", position = "auto", scale = vars.monitor_scale })
hl.env("XCURSOR_SIZE", "24")
hl.env("HYPRCURSOR_SIZE", "24")
hl.env("GTK_IM_MODULE", "simple")

local orion_bars_path = os.getenv("HOME") .. "/.local/share/orion/plugins/orion-bars.so"
local orion_bars_file = io.open(orion_bars_path, "r")
if orion_bars_file then
    orion_bars_file:close()
    pcall(hl.plugin.load, orion_bars_path)
end

local orion_expose_path = os.getenv("HOME") .. "/.local/share/orion/plugins/orion-expose.so"
local orion_expose_file = io.open(orion_expose_path, "r")
if orion_expose_file then
    orion_expose_file:close()
    pcall(hl.plugin.load, orion_expose_path)
end

if hl.plugin and hl.plugin.orion_expose and hl.plugin.orion_expose.set_language then
    pcall(hl.plugin.orion_expose.set_language, vars.language)
end

hl.config({
    general = {
        gaps_in = vars.gaps_in,
        gaps_out = vars.gaps_out,
        border_size = vars.border_size,
        col = {
            active_border = vars.active_border,
            inactive_border = vars.inactive_border,
        },
        resize_on_border = true,
        layout = "dwindle",
        snap = {
            enabled = true,
            window_gap = 8,
            monitor_gap = 8,
            respect_gaps = true,
        },
    },
    decoration = {
        rounding = vars.rounding,
        rounding_power = 2,
        active_opacity = 1.0,
        inactive_opacity = 1.0,
        dim_special = 0.35,
        shadow = {
            enabled = true,
            range = 18,
            render_power = 3,
            color = "rgba(00000055)",
        },
        blur = {
            enabled = true,
            size = vars.blur_size,
            passes = vars.blur_passes,
            vibrancy = 0.35,
            vibrancy_darkness = 0.2,
            contrast = 1.12,
            brightness = 1.08,
            noise = 0.018,
            new_optimizations = true,
            popups = false,
            special = true,
        },
    },
    animations = { enabled = true },
    input = {
        kb_layout = vars.kb_layout,
        follow_mouse = 1,
        touchpad = { natural_scroll = true },
    },
    xwayland = { force_zero_scaling = true },
    dwindle = { preserve_split = true },
    misc = {
        disable_hyprland_logo = true,
        force_default_wallpaper = 0,
    },
})

if hl.plugin and hl.plugin.hyprbars then
    hl.config({
        plugin = {
            hyprbars = {
                bar_height = vars.bar_height,
                bar_color = "rgba(181c26dd)",
                col = { text = "rgba(f5f7faff)" },
                bar_text_size = 11,
                bar_text_font = "Inter",
                bar_text_align = "center",
                bar_buttons_alignment = "left",
                bar_button_padding = 8,
                bar_padding = 12,
                bar_precedence_over_border = true,
                bar_part_of_window = true,
                on_double_click = "hyprctl dispatch 'orion_toggle_maximize'",
            },
        },
    })
    hl.plugin.hyprbars.add_button({
        bg_color = "rgb(ff5f57)",
        fg_color = "rgb(ff5f57)",
        size = 12,
        icon = "",
        action = "hyprctl dispatch 'hl.dsp.window.close()'",
    })
    hl.plugin.hyprbars.add_button({
        bg_color = "rgb(febc2e)",
        fg_color = "rgb(febc2e)",
        size = 12,
        icon = "",
        action = "hyprctl dispatch 'orion_hide_window'",
    })
    hl.plugin.hyprbars.add_button({
        bg_color = "rgb(28c840)",
        fg_color = "rgb(28c840)",
        size = 12,
        icon = "",
        action = "hyprctl dispatch 'orion_toggle_maximize'",
    })
    hl.plugin.hyprbars.add_button({
        bg_color = "rgba(00000000)",
        fg_color = "rgba(f5f7fa80)",
        hover_fg_color = "rgb(ffffff)",
        size = 24,
        icon = "···",
        action = "$HOME/.local/bin/orion window-menu || orion window-menu",
        alignment = "right",
    })
    hl.window_rule({
        name = "orion-no-bar-tiled",
        match = { float = false },
        ["hyprbars:no_bar"] = true,
    })
end

hl.curve("easeOutQuint", { type = "bezier", points = { { 0.23, 1 }, { 0.32, 1 } } })
hl.curve("almostLinear", { type = "bezier", points = { { 0.5, 0.5 }, { 0.75, 1 } } })
hl.curve("quick", { type = "bezier", points = { { 0.15, 0 }, { 0.1, 1 } } })
hl.curve("easy", { type = "spring", mass = 1, stiffness = 238.1191, damping = 24.21279333 })
hl.animation({ leaf = "global", enabled = true, speed = 8, bezier = "quick" })
hl.animation({ leaf = "windows", enabled = true, speed = 4.79, spring = "easy" })
hl.animation({ leaf = "windowsIn", enabled = true, speed = 4.1, spring = "easy", style = "popin 87%" })
hl.animation({ leaf = "windowsOut", enabled = true, speed = 1.49, bezier = "almostLinear", style = "popin 87%" })
hl.animation({ leaf = "fade", enabled = true, speed = 3.03, bezier = "quick" })
hl.animation({ leaf = "layers", enabled = true, speed = 3.81, bezier = "easeOutQuint", style = "fade" })
hl.animation({ leaf = "layersIn", enabled = true, speed = 3.0, bezier = "easeOutQuint", style = "fade" })
hl.animation({ leaf = "layersOut", enabled = true, speed = 2.4, bezier = "almostLinear", style = "fade" })
hl.animation({ leaf = "fadeLayersIn", enabled = true, speed = 2.8, bezier = "easeOutQuint" })
hl.animation({ leaf = "fadeLayersOut", enabled = true, speed = 2.4, bezier = "almostLinear" })
hl.animation({ leaf = "workspaces", enabled = true, speed = 1.94, bezier = "almostLinear", style = "fade" })

hl.window_rule({
    name = "orion-float-all",
    match = { class = ".*" },
    float = true,
})
hl.window_rule({
    name = "orion-terminal-glass",
    match = { class = "^(com\\.mitchellh\\.ghostty|kitty|Alacritty|foot|org\\.wezfurlong\\.wezterm)$" },
    opacity = "0.93 override 0.89 override 1.0 override",
})
hl.window_rule({
    name = "fix-xwayland-drags",
    match = {
        class = "^$",
        title = "^$",
        xwayland = true,
        float = true,
        fullscreen = false,
        pin = false,
    },
    no_focus = true,
})
-- XWayland menus (e.g. Spotify) are unmanaged floating windows, not xdg_popups,
-- so decoration.blur.popups does not apply: strip blur and decorations here.
hl.window_rule({
    name = "xwayland-popup-no-decor",
    match = { class = "^$", title = "^$", xwayland = true, float = true },
    no_blur = true,
    no_shadow = true,
    border_size = 0,
    rounding = 0,
})
hl.window_rule({
    name = "xwayland-untitled-no-decor",
    match = { title = "^$", xwayland = true, float = true },
    no_blur = true,
    no_shadow = true,
    border_size = 0,
    rounding = 0,
})
hl.layer_rule({
    name = "orion-overlay-blur",
    match = { namespace = "^orion-(island|launcher|osd|notifications|popover).*$" },
    blur = true,
    ignore_alpha = 0.28,
    animation = "fade",
})

local function shell_quote(value)
    return "'" .. tostring(value):gsub("'", "'\\''") .. "'"
end

local function terminal_launcher()
    local candidates = {
        vars.terminal,
        "ghostty",
        "kitty",
        "alacritty",
        "foot",
        "wezterm",
        "xdg-terminal-exec",
    }
    local quoted = {}
    for _, candidate in ipairs(candidates) do
        quoted[#quoted + 1] = shell_quote(candidate)
    end
    return "for terminal in " .. table.concat(quoted, " ")
        .. "; do if command -v \"$terminal\" >/dev/null 2>&1; then export GTK_IM_MODULE=\"${GTK_IM_MODULE:-simple}\"; exec \"$terminal\"; fi; done"
end

local mainMod = "SUPER"
hl.bind(mainMod .. " + L", hl.dsp.exec_cmd("command -v hyprlock >/dev/null 2>&1 && ! pgrep -x hyprlock >/dev/null 2>&1 && hyprlock"))
hl.bind(mainMod .. " + T", hl.dsp.exec_cmd(terminal_launcher()))
hl.bind(mainMod .. " + Q", hl.dsp.window.close())
hl.bind(mainMod .. " + V", hl.dsp.window.float({ action = "toggle" }))
hl.bind(mainMod .. " + F", hl.dsp.window.fullscreen(1))
hl.bind(mainMod .. " + H", function()
    local win = hl.get_active_window()
    if not win then
        return
    end
    if win.workspace and is_hidden_workspace(win.workspace.name) then
        _G.orion_unhide_window()
    else
        _G.orion_hide_window()
    end
end)
hl.bind(mainMod .. " + SHIFT + H", function()
    local mon = hl.get_active_monitor()
    local ws = mon and mon.active_workspace
    if not ws or not ws.id then
        return
    end
    local drawer = "hidden-" .. tostring(ws.id)
    local special = "special:" .. drawer
    local was_open = mon.active_special_workspace and mon.active_special_workspace.name == special
    hl.dispatch(hl.dsp.workspace.toggle_special(drawer))
    if not was_open then
        local label = vars.language == "es" and "Ventanas ocultas" or "Hidden windows"
        hl.exec_cmd("$HOME/.local/bin/orion toast '" .. label .. "' || orion toast '" .. label .. "'")
    end
end)
hl.on("workspace.active", function()
    local mon = hl.get_active_monitor()
    local ws = mon and mon.active_workspace
    local drawer = mon and mon.active_special_workspace
    if ws and ws.id and drawer and is_hidden_workspace(drawer.name) and
        drawer.name ~= "special:hidden-" .. tostring(ws.id) then
        hl.dispatch(hl.dsp.workspace.toggle_special(drawer.name:sub(9)))
    end
end)
hl.bind("ALT + Tab", function()
    hl.dispatch(hl.dsp.window.cycle_next())
    hl.dispatch(hl.dsp.window.bring_to_top())
end)
hl.bind("ALT + SHIFT + Tab", function()
    hl.dispatch(hl.dsp.window.cycle_next("prev"))
    hl.dispatch(hl.dsp.window.bring_to_top())
end)
hl.bind(mainMod .. " + SHIFT + Left", hl.dsp.window.resize({ x = -40, y = 0, relative = true }), { repeating = true })
hl.bind(mainMod .. " + SHIFT + Right", hl.dsp.window.resize({ x = 40, y = 0, relative = true }), { repeating = true })
hl.bind(mainMod .. " + SHIFT + Up", hl.dsp.window.resize({ x = 0, y = -40, relative = true }), { repeating = true })
hl.bind(mainMod .. " + SHIFT + Down", hl.dsp.window.resize({ x = 0, y = 40, relative = true }), { repeating = true })
snap.setup(mainMod, vars)
expose.setup(mainMod, vars)
hl.bind(mainMod .. " + CTRL + Left", hl.dsp.focus({ workspace = "r-1" }))
hl.bind(mainMod .. " + CTRL + Right", hl.dsp.focus({ workspace = "r+1" }))
hl.bind(mainMod .. " + CTRL + SHIFT + Left", hl.dsp.window.move({ workspace = "r-1" }))
hl.bind(mainMod .. " + CTRL + SHIFT + Right", hl.dsp.window.move({ workspace = "r+1" }))

for workspace = 1, 10 do
    local key = workspace % 10
    hl.bind(mainMod .. " + " .. key, hl.dsp.focus({ workspace = workspace }))
    hl.bind(mainMod .. " + SHIFT + " .. key, hl.dsp.window.move({ workspace = workspace }))
end

hl.bind(mainMod .. " + mouse:272", hl.dsp.window.drag(), { mouse = true })
hl.bind(mainMod .. " + mouse:273", hl.dsp.window.resize(), { mouse = true })
hl.bind("XF86AudioRaiseVolume", hl.dsp.exec_cmd("wpctl set-volume -l 1 @DEFAULT_AUDIO_SINK@ 5%+"), { locked = true, repeating = true })
hl.bind("XF86AudioLowerVolume", hl.dsp.exec_cmd("wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-"), { locked = true, repeating = true })
hl.bind("XF86AudioMute", hl.dsp.exec_cmd("wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle"), { locked = true, repeating = true })
hl.bind("XF86AudioMicMute", hl.dsp.exec_cmd("wpctl set-mute @DEFAULT_AUDIO_SOURCE@ toggle"), { locked = true, repeating = true })
hl.bind("XF86MonBrightnessUp", hl.dsp.exec_cmd("brightnessctl -e4 -n2 set 5%+"), { locked = true, repeating = true })
hl.bind("XF86MonBrightnessDown", hl.dsp.exec_cmd("brightnessctl -e4 -n2 set 5%-"), { locked = true, repeating = true })
hl.bind("XF86AudioNext", hl.dsp.exec_cmd("playerctl next"), { locked = true })
hl.bind("XF86AudioPause", hl.dsp.exec_cmd("playerctl play-pause"), { locked = true })
hl.bind("XF86AudioPlay", hl.dsp.exec_cmd("playerctl play-pause"), { locked = true })
hl.bind("XF86AudioPrev", hl.dsp.exec_cmd("playerctl previous"), { locked = true })

hl.bind(mainMod .. " + Space", hl.dsp.exec_cmd("orion launcher"))
hl.bind(mainMod .. " + period", hl.dsp.exec_cmd("$HOME/.local/bin/orion window-menu || orion window-menu"))
hl.bind(mainMod .. " + C", hl.dsp.exec_cmd("orion toggle"))
hl.bind(mainMod .. " + I", hl.dsp.exec_cmd("orion settings"))
hl.on("hyprland.start", function()
    if not (hl.plugin and hl.plugin.hyprbars) and orion_bars_file then
        hl.exec_cmd("hyprctl plugin load \"$HOME/.local/share/orion/plugins/orion-bars.so\" >/dev/null 2>&1 && hyprctl reload")
    end
    if not (hl.plugin and hl.plugin.orion_expose) and orion_expose_file then
        hl.exec_cmd("hyprctl plugin load \"$HOME/.local/share/orion/plugins/orion-expose.so\" >/dev/null 2>&1 && hyprctl reload")
    end
    hl.exec_cmd("command -v hyprpaper >/dev/null 2>&1 && ! pgrep -x hyprpaper >/dev/null 2>&1 && hyprpaper")
    hl.exec_cmd("if [ -x \"$HOME/.local/bin/orion\" ]; then \"$HOME/.local/bin/orion\"; elif command -v orion >/dev/null 2>&1; then orion; fi")
end)
