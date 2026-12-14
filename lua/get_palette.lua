local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local ok, pal = pcall(function() return spr.palettes[1] end)
if not ok or not pal then print("ERROR:No palette") return end

local parts = {}
local size = #pal
table.insert(parts, "[")
for i = 0, size - 1 do
    local c = pal:getColor(i)
    local hex = string.format("#%02X%02X%02X", c.red, c.green, c.blue)
    table.insert(parts, "\"" .. hex .. "\"")
    if i < size - 1 then
        table.insert(parts, ",")
    end
end
table.insert(parts, "]")
print(table.concat(parts))
