local M = {}

local saved = {}

local function pair(value)
    value = value or {}
    return value[1] or value.x or 0, value[2] or value.y or 0
end

local function usable_area(mon, gaps_out, bar_h)
    local scale = mon.scale or 1
    local width = (mon.width or 0) / scale
    local height = (mon.height or 0) / scale
    local transform = mon.transform
    if transform == 1 or transform == 3 or transform == 5 or transform == 7 then
        width, height = height, width
    end

    local reserved = mon.reserved or {}
    local left = reserved.left or reserved[1] or 0
    local top = reserved.top or reserved[2] or 0
    local right = reserved.right or reserved[3] or 0
    local bottom = reserved.bottom or reserved[4] or 0

    return {
        x = (mon.x or 0) + left + gaps_out,
        y = (mon.y or 0) + top + gaps_out + bar_h,
        w = width - left - right - (2 * gaps_out),
        h = height - top - bottom - (2 * gaps_out) - bar_h,
    }
end

local function target_geometry(area, dir, gaps_in)
    local half_w = (area.w - gaps_in) / 2

    if dir == "up" then
        return area.x, area.y, area.w, area.h
    elseif dir == "left" then
        return area.x, area.y, half_w, area.h
    elseif dir == "right" then
        return area.x + half_w + gaps_in, area.y, half_w, area.h
    end
    return nil
end

local function apply_geometry(x, y, w, h)
    hl.dispatch(hl.dsp.window.resize({ x = math.floor(w), y = math.floor(h), relative = false }))
    hl.dispatch(hl.dsp.window.move({ x = math.floor(x), y = math.floor(y), relative = false }))
end

local function save_geometry(win)
    if saved[win.address] then
        return
    end
    local x, y = pair(win.at)
    local w, h = pair(win.size)
    saved[win.address] = { x = x, y = y, w = w, h = h }
end

local function on_press(dir, vars)
    local win = hl.get_active_window()
    if not win then
        return
    end
    if not win.floating then
        hl.dispatch(hl.dsp.window.move({ direction = dir }))
        return
    end

    local mon = win.monitor or hl.get_active_monitor()
    if not mon then
        return
    end
    local bar_h = (hl.plugin and hl.plugin.hyprbars) and (vars.bar_height or 28) or 0
    local area = usable_area(mon, vars.gaps_out or 0, bar_h)
    local x, y, w, h = target_geometry(area, dir, vars.gaps_in or 0)
    if not x then
        local previous = saved[win.address]
        if previous then
            apply_geometry(previous.x, previous.y, previous.w, previous.h)
            saved[win.address] = nil
        else
            hl.dispatch(hl.dsp.window.center())
        end
        return
    end

    save_geometry(win)
    apply_geometry(x, y, w, h)
end

function M.snap_direction(dir, vars)
    on_press(dir, vars)
end

function M.toggle_maximize(vars)
    local win = hl.get_active_window()
    if not win then
        return
    end
    if not win.floating then
        hl.dispatch(hl.dsp.window.fullscreen(1))
        return
    end

    local previous = saved[win.address]
    if previous then
        apply_geometry(previous.x, previous.y, previous.w, previous.h)
        saved[win.address] = nil
        return
    end

    local mon = win.monitor or hl.get_active_monitor()
    if not mon then
        return
    end
    local bar_h = (hl.plugin and hl.plugin.hyprbars) and (vars.bar_height or 28) or 0
    local area = usable_area(mon, vars.gaps_out or 0, bar_h)
    save_geometry(win)
    apply_geometry(area.x, area.y, area.w, area.h)
end

function M.setup(mainMod, vars)
    local directions = {
        { dir = "left", key = "Left" },
        { dir = "right", key = "Right" },
        { dir = "up", key = "Up" },
        { dir = "down", key = "Down" },
    }
    for _, binding in ipairs(directions) do
        local dir = binding.dir
        local key = mainMod .. " + " .. binding.key
        hl.bind(key, function()
            on_press(dir, vars)
        end)
    end
end

return M
