@@FIND_LAYER@@
@@NORMALIZE_CEL@@
@@PSET@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local src_idx = @@frame_index@@
local dst_idx = @@target_frame@@
if src_idx < 1 or src_idx > #spr.frames then print("ERROR:Source frame index out of range") return end
if dst_idx < 1 or dst_idx > #spr.frames then print("ERROR:Target frame index out of range") return end

local src_layer = find_layer(spr, "@@layer_name@@")
if not src_layer then print("ERROR:Source layer not found") return end
local dst_layer = find_layer(spr, "@@target_layer_name@@")
if not dst_layer then print("ERROR:Target layer not found") return end

app.transaction(function()
    local src_cel = normalize_cel(spr, src_layer, spr.frames[src_idx], false)
    if not src_cel then print("ERROR:No cel at source layer/frame") return end
    local src_img = src_cel.image

    local buf = {}
    for ry = 0, @@height@@ - 1 do
        buf[ry] = {}
        for rx = 0, @@width@@ - 1 do
            local sx = @@x@@ + rx
            local sy = @@y@@ + ry
            if sx >= 0 and sy >= 0 and sx < src_img.width and sy < src_img.height then
                buf[ry][rx] = src_img:getPixel(sx, sy)
            else
                buf[ry][rx] = 0
            end
        end
    end

    local dst_cel = normalize_cel(spr, dst_layer, spr.frames[dst_idx], true)
    local dst_img = dst_cel.image
    for ry = 0, @@height@@ - 1 do
        for rx = 0, @@width@@ - 1 do
            local v = buf[ry][rx]
            if app.pixelColor.rgbaA(v) > 0 then
                pset(dst_img, @@dest_x@@ + rx, @@dest_y@@ + ry, v)
            end
        end
    end
end)

@@save@@
print("OK")
