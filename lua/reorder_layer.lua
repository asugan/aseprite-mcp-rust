@@FIND_LAYER@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local target = find_layer(spr, "@@layer_name@@")
if not target then print("ERROR:Layer not found") return end
if @@position@@ > #spr.layers then print("ERROR:Position out of range") return end

app.transaction(function()
    target.stackIndex = @@position@@
end)

@@save@@
print("OK")
