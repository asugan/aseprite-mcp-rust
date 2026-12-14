local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end
app.transaction(function()
    app.command.ColorQuantization{ui=false, maxColors=@@max_colors@@, withAlpha=@@with_alpha@@}
end)
@@save@@
local pal = spr.palettes[1]
for i = 0, #pal - 1 do
    local c = pal:getColor(i)
    print(string.format("PALETTE:#%02X%02X%02X", c.red, c.green, c.blue))
end
print("OK")
