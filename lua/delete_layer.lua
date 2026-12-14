@@FIND_LAYER@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local target = find_layer(spr, "@@layer_name@@")
if not target then print("ERROR:Layer not found") return end
if #spr.layers <= 1 then print("ERROR:Cannot delete the only layer") return end

app.transaction(function()
    spr:deleteLayer(target)
end)

@@save@@
print("OK")
