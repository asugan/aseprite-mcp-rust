@@FIND_LAYER@@
@@NORMALIZE_CEL@@
@@PSET@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end

local target = find_layer(spr, "@@layer_name@@")
if not target then print("ERROR:Layer not found") return end

local bayer = {
    { 0,  8,  2, 10},
    {12,  4, 14,  6},
    { 3, 11,  1,  9},
    {15,  7, 13,  5},
}

app.transaction(function()
    local cel = normalize_cel(spr, target, spr.frames[idx], @@create_if_missing@@)
    if not cel then print("ERROR:No cel at that layer/frame") return end
    local img = cel.image
    local c1 = app.pixelColor.rgba(@@r1@@, @@g1@@, @@b1@@, 255)
    local c2 = app.pixelColor.rgba(@@r2@@, @@g2@@, @@b2@@, 255)
    for py = @@y@@, @@y@@ + @@height@@ - 1 do
        for px = @@x@@, @@x@@ + @@width@@ - 1 do
            local f = (@@axis@@) / math.max(1, @@span@@ - 1)
            local threshold = (bayer[(py % 4) + 1][(px % 4) + 1] + 0.5) / 16
            if f >= threshold then
                pset(img, px, py, c2)
            else
                pset(img, px, py, c1)
            end
        end
    end
end)

@@save@@
print("OK")
