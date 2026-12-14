local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

@@FIND_LAYER@@
local target = find_layer(spr, "@@layer_name@@")
if not target then print("ERROR:Layer not found") return end

app.transaction(function()
    target.opacity = @@opacity@@
end)

@@save@@
print("OK")
