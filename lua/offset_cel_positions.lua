local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

@@FIND_LAYER@@
local target_layer = find_layer(spr, "@@layer_name@@")
if not target_layer then print("ERROR:Layer not found") return end

local start_idx = @@start_frame@@
local end_idx = @@end_frame@@
if start_idx < 1 or end_idx > #spr.frames or start_idx > end_idx then
    print("ERROR:Frame range out of bounds") return
end

app.transaction(function()
    for fi = start_idx, end_idx do
        local frame = spr.frames[fi]
        local cel = target_layer:cel(frame)
        if cel then
            local pos = cel.position
            cel.position = Point(pos.x + @@dx@@, pos.y + @@dy@@)
        end
    end
end)

@@save@@
print("OK")
