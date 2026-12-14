local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end

@@FIND_LAYER@@
local target = find_layer(spr, "@@layer_name@@")
if not target then print("ERROR:Layer not found") return end

app.transaction(function()
    local frame = spr.frames[idx]
    local cel = target:cel(frame)
    if cel then return end
    local img = Image(spr.width, spr.height, spr.colorMode)
    spr:newCel(target, frame, img, Point(@@x@@, @@y@@))
end)

@@save@@
print("OK")
