local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

@@FIND_LAYER@@
local target = find_layer(spr, "@@layer_name@@")

if not target then
    if not @@create_if_missing@@ then print("ERROR:Layer not found") return end
    target = spr:newLayer()
    target.name = "@@layer_name@@"
end
if target.isGroup then print("ERROR:Select an image layer, not a group") return end
@@save@@
print("OK")
