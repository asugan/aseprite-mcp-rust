@@FIND_LAYER@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local target = find_layer(spr, "@@layer_name@@")
if not target then print("ERROR:Layer not found") return end
if target.stackIndex <= 1 then print("ERROR:Layer is the bottom layer; nothing to merge into") return end

app.activeLayer = target
app.command.MergeDownLayer()

@@save@@
print("OK")
