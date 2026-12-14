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

local span = end_idx - start_idx
app.transaction(function()
    for fi = start_idx, end_idx do
        local t = 0
        if span > 0 then
            t = (fi - start_idx) / span
        end
        local x = math.floor(@@start_x@@ + (@@end_x@@ - @@start_x@@) * t + 0.5)
        local y = math.floor(@@start_y@@ + (@@end_y@@ - @@start_y@@) * t + 0.5)
        local frame = spr.frames[fi]
        local cel = target_layer:cel(frame)
        if not cel and @@create_missing_cels@@ then
            local source_frame = @@source_frame_index@@
            if source_frame == nil then
                source_frame = start_idx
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
        if cel then
            cel.position = Point(x, y)
        end
    end
end)

@@save@@
print("OK")
