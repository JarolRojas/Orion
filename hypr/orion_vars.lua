local vars = {
    terminal = "ghostty",
    kb_layout = "us",
    language = "en",
    monitor_scale = 1,
    gaps_in = 5,
    gaps_out = 14,
    rounding = 14,
    blur_size = 14,
    blur_passes = 4,
    border_size = 1,
    bar_height = 28,
    active_border = "rgba(d4d8e066)",
    inactive_border = "rgba(7a808c33)",
}

local home = os.getenv("HOME")
if home then
    local ok, overrides = pcall(dofile, home .. "/.config/orion/hypr_vars.lua")
    if ok and type(overrides) == "table" then
        for key, value in pairs(overrides) do
            vars[key] = value
        end
    end
end

return vars
