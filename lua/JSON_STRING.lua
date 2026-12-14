-- Lua %q emits Lua-only escapes for control characters. Reports must be single-line JSON.
local function esc(value)
    return (value:gsub('[%z\1-\31"\\]', function(c)
        return string.format('\\u%04x', string.byte(c))
    end))
end
local function json_string(value)
    return '"' .. esc(value) .. '"'
end
