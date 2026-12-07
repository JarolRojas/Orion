local M = {}

local active = false
local state = nil

local function pair(v)
    v = v or {}
    return v[1] or v.x or 0, v[2] or v.y or 0
end

local function usable_area(vars)
    local mon = hl.get_active_monitor()
    if not mon then
        return nil
    end

    local scale = mon.scale or 1
    if scale <= 0 then
        scale = 1
    end
    local width, height = mon.width or 0, mon.height or 0
    if mon.transform == 1 or mon.transform == 3 or mon.transform == 5 or mon.transform == 7 then
        width, height = height, width
    end
    local reserved = mon.reserved or {}
    local left = reserved.left or reserved[1] or 0
    local top = reserved.top or reserved[2] or 0
    local right = reserved.right or reserved[3] or 0
    local bottom = reserved.bottom or reserved[4] or 0
    local x, y = pair(mon)

    return {
        x = x + left + 40,
        y = y + top + 32,
        w = width / scale - left - right - 80,
        h = height / scale - top - bottom - 64,
    }
end

local function titlebar_height(vars)
    return (hl.plugin and hl.plugin.hyprbars) and (vars.bar_height or 28) or 0
end

local function partition_rows(items, count)
    local total_width = 0
    for _, item in ipairs(items) do
        total_width = total_width + item.w
    end

    local rows = {}
    local first = 1
    local remaining_width = total_width
    for row_index = 1, count do
        local rows_left = count - row_index + 1
        local target = remaining_width / rows_left
        local last = #items - (rows_left - 1)
        local row = { first = first, width = 0, height = 0 }
        while first <= last do
            local item = items[first]
            row.width = row.width + item.w
            row.height = math.max(row.height, item.h)
            first = first + 1
            if rows_left > 1 and row.width >= target then
                break
            end
        end
        row.last = first - 1
        rows[row_index] = row
        remaining_width = remaining_width - row.width
    end
    return rows
end

local function compute_layout(entries, area, gap, bar_h)
    if #entries == 0 or area.w <= 0 or area.h <= 0 then
        return {}
    end

    local items = {}
    for i, entry in ipairs(entries) do
        local w = entry.w > 0 and entry.w or 960
        local h = entry.h > 0 and entry.h or 640
        items[i] = { addr = entry.addr, w = w, h = h + bar_h }
    end

    local best_scale, best_rows = 0, nil
    for count = 1, math.min(#items, 4) do
        local rows = partition_rows(items, count)
        local height = gap * (count - 1)
        local scale = 0.85
        for _, row in ipairs(rows) do
            height = height + row.height
            scale = math.min(scale, (area.w - gap * (row.last - row.first)) / row.width)
        end
        scale = math.min(scale, (area.h - gap * (count - 1)) / (height - gap * (count - 1)))
        if scale > 0 and scale > best_scale then
            best_scale, best_rows = scale, rows
        end
    end
    if not best_rows then
        return {}
    end

    local slots = {}
    local stack_height = gap * (#best_rows - 1)
    for _, row in ipairs(best_rows) do
        row.scaled_height = 0
        row.scaled_width = gap * (row.last - row.first)
        for i = row.first, row.last do
            local item = items[i]
            item.slot_w = math.max(160, math.floor(item.w * best_scale))
            item.slot_h = math.max(120, math.floor(item.h * best_scale) - bar_h)
            row.scaled_width = row.scaled_width + item.slot_w
            row.scaled_height = math.max(row.scaled_height, item.slot_h + bar_h)
        end
        stack_height = stack_height + row.scaled_height
    end

    local top = area.y + (area.h - stack_height) / 2
    for _, row in ipairs(best_rows) do
        local x = area.x + (area.w - row.scaled_width) / 2
        for i = row.first, row.last do
            local item = items[i]
            slots[#slots + 1] = {
                addr = item.addr,
                x = math.floor(x),
                y = math.floor(top + (row.scaled_height - (item.slot_h + bar_h)) / 2 + bar_h),
                w = item.slot_w,
                h = item.slot_h,
            }
            x = x + item.slot_w + gap
        end
        top = top + row.scaled_height + gap
    end
    return slots
end

local function place_window(entry, slot)
    local sel = "address:" .. entry.addr
    hl.dispatch(hl.dsp.window.resize({ x = slot.w, y = slot.h, relative = false, window = sel }))
    hl.dispatch(hl.dsp.window.move({ x = slot.x, y = slot.y, relative = false, window = sel }))
end

local function enter(vars)
    local ws = hl.get_active_workspace()
    if not ws or ws.special then
        return
    end
    local wins = hl.get_workspace_windows(ws.id) or {}
    local mapped = {}
    for _, win in ipairs(wins) do
        if win.mapped then
            mapped[#mapped + 1] = win
        end
    end
    table.sort(mapped, function(a, b)
        return (a.focus_history_id or 0) < (b.focus_history_id or 0)
    end)
    if #mapped == 0 then
        return
    end

    local area = usable_area(vars)
    if not area then
        return
    end
    local bar_h = titlebar_height(vars)
    local entries = {}
    for _, win in ipairs(mapped) do
        local x, y = pair(win.at)
        local w, h = pair(win.size)
        entries[#entries + 1] = {
            addr = win.address,
            x = x,
            y = y,
            w = w,
            h = h,
            was_tiled = not win.floating,
            was_fullscreen = win.fullscreen or 0,
        }
    end
    local slots = compute_layout(entries, area, 20, bar_h)
    if #slots == 0 then
        return
    end

    state = {
        entries = entries,
        slots = slots,
        prev_active = (hl.get_active_window() or {}).address,
        bar_h = bar_h,
        vars = vars,
    }
    active = true
    for i, entry in ipairs(entries) do
        local sel = "address:" .. entry.addr
        if entry.was_fullscreen ~= 0 then
            hl.dispatch(hl.dsp.window.fullscreen_state({ internal = 0, client = 0, action = "set", window = sel }))
        end
        if entry.was_tiled then
            hl.dispatch(hl.dsp.window.float({ action = "set", window = sel }))
        end
        place_window(entry, slots[i])
    end
    hl.dispatch(hl.dsp.submap("orion-expose"))
end

local function exit_expose(chosen_addr)
    hl.dispatch(hl.dsp.submap("reset"))
    local saved = state
    active = false
    state = nil
    if not saved then
        return
    end

    for _, entry in ipairs(saved.entries) do
        local sel = "address:" .. entry.addr
        if hl.get_window(sel) then
            place_window(entry, entry)
            if entry.was_tiled then
                hl.dispatch(hl.dsp.window.float({ action = "unset", window = sel }))
            end
            if entry.was_fullscreen ~= 0 then
                hl.dispatch(hl.dsp.window.fullscreen_state({
                    internal = entry.was_fullscreen,
                    client = entry.was_fullscreen,
                    action = "set",
                    window = sel,
                }))
            end
        end
    end

    local target = chosen_addr or saved.prev_active
    if target and hl.get_window("address:" .. target) then
        hl.dispatch(hl.dsp.focus({ window = "address:" .. target }))
        hl.dispatch(hl.dsp.window.bring_to_top())
    end
end

local function close_active()
    if not active or not state then
        return
    end
    local win = hl.get_active_window()
    if not win or not win.address then
        return
    end
    hl.dispatch(hl.dsp.window.close())
    local remaining = {}
    for _, entry in ipairs(state.entries) do
        if entry.addr ~= win.address then
            remaining[#remaining + 1] = entry
        end
    end
    state.entries = remaining
    if #remaining == 0 then
        exit_expose(nil)
        return
    end

    local area = usable_area(state.vars)
    if not area then
        exit_expose(nil)
        return
    end
    state.slots = compute_layout(remaining, area, 20, state.bar_h)
    for i, entry in ipairs(remaining) do
        if hl.get_window("address:" .. entry.addr) and state.slots[i] then
            place_window(entry, state.slots[i])
        end
    end
end

function M.toggle(vars)
    if active then
        exit_expose(nil)
    else
        enter(vars)
    end
end

function M.setup(mainMod, vars)
    hl.define_submap("orion-expose", function()
        hl.bind("Escape", function() exit_expose(nil) end)
        hl.bind(mainMod .. " + Tab", function() exit_expose(nil) end)
        hl.bind("Return", function() exit_expose((hl.get_active_window() or {}).address) end)
        for key, direction in pairs({ Left = "left", Right = "right", Up = "up", Down = "down" }) do
            hl.bind(key, hl.dsp.focus({ direction = direction }))
        end
        hl.bind("mouse:272", function()
            local x, y = pair(hl.get_cursor_pos())
            if state then
                for _, slot in ipairs(state.slots) do
                    if x >= slot.x and x <= slot.x + slot.w
                        and y >= slot.y - state.bar_h and y <= slot.y + slot.h then
                        exit_expose(slot.addr)
                        return
                    end
                end
            end
            exit_expose(nil)
        end, { mouse = true })
        hl.bind("Q", close_active)
        hl.bind(mainMod .. " + Q", close_active)
    end)
    hl.on("workspace.active", function()
        if active then
            exit_expose(nil)
        end
    end)
    hl.bind(mainMod .. " + Tab", function()
        if hl.plugin and hl.plugin.orion_expose and hl.plugin.orion_expose.toggle then
            hl.plugin.orion_expose.toggle()
        else
            M.toggle(vars)
        end
    end)
    hl.bind(mainMod .. " + SHIFT + Tab", function()
        if hl.plugin and hl.plugin.orion_expose and hl.plugin.orion_expose.toggle_all then
            hl.plugin.orion_expose.toggle_all()
        else
            M.toggle(vars)
        end
    end)
end

return M
