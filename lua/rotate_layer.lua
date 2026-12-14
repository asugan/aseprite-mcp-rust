local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end

@@FIND_LAYER@@
local target = find_layer(spr, "@@layer_name@@")
if not target then print("ERROR:Layer not found") return end

local cel = target:cel(spr.frames[idx])
if not cel then print("ERROR:No cel at that layer/frame") return end

app.transaction(function()
    local img = cel.image
    @@rotate_lua@@
end)

@@save@@
print("OK")
