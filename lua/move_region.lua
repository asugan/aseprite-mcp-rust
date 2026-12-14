@@FIND_LAYER@@
@@NORMALIZE_CEL@@
@@PSET@@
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

    local buf = {}
    for ry = 0, @@height@@ - 1 do
        buf[ry] = {}
        for rx = 0, @@width@@ - 1 do
            local sx = @@x@@ + rx
            local sy = @@y@@ + ry
            if sx >= 0 and sy >= 0 and sx < img.width and sy < img.height then
                buf[ry][rx] = img:getPixel(sx, sy)
                img:putPixel(sx, sy, 0)
            else
                buf[ry][rx] = 0
            end
        end
    end

    for ry = 0, @@height@@ - 1 do
        for rx = 0, @@width@@ - 1 do
            local v = buf[ry][rx]
            if app.pixelColor.rgbaA(v) > 0 then
                pset(img, @@dest_x@@ + rx, @@dest_y@@ + ry, v)
            end
        end
    end
end)

@@save@@
print("OK")
