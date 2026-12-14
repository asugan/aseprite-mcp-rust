@@FIND_LAYER@@
@@NORMALIZE_CEL@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end

local target = find_layer(spr, "@@layer_name@@")
if not target then print("ERROR:Layer not found") return end

app.transaction(function()
    local cel = normalize_cel(spr, target, spr.frames[idx], false)
    if not cel then print("ERROR:No cel at that layer/frame") return end
    local img = cel.image
    for py = math.max(0, @@y@@), math.min(img.height - 1, @@y@@ + @@height@@ - 1) do
        for px = math.max(0, @@x@@), math.min(img.width - 1, @@x@@ + @@width@@ - 1) do
            img:putPixel(px, py, 0)
        end
    end
end)

@@save@@
print("OK")
