local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

@@FIND_LAYER@@
local target_layer = find_layer(spr, "@@layer_name@@")
if not target_layer then print("ERROR:Layer not found") return end

local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then
    print("ERROR:Frame index out of range") return
end

app.transaction(function()
    local frame = spr.frames[idx]
    local cel = target_layer:cel(frame)
    if not cel and @@create_if_missing@@ then
        local source_frame = @@source_frame_index@@
        if source_frame == nil then
            source_frame = idx
        end
        if source_frame < 1 or source_frame > #spr.frames then
            print("ERROR:Source frame out of range") return
        end
        local source_cel = target_layer:cel(spr.frames[source_frame])
        if source_cel then
            local img = source_cel.image:clone()
            cel = spr:newCel(target_layer, frame, img, source_cel.position)
        else
            local img = Image(spr.width, spr.height, spr.colorMode)
            cel = spr:newCel(target_layer, frame, img, Point(0, 0))
        end
    end
    if not cel then print("ERROR:No cel at that layer/frame") return end
    cel.position = Point(@@x@@, @@y@@)
end)

@@save@@
print("OK")
