@@NORMALIZE_CEL@@
@@PSET@@
@@FIND_LAYER@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end

local target = find_layer(spr, "@@layer_name@@")
if not target then print("ERROR:Layer not found") return end

app.transaction(function()
    app.activeLayer = target
    app.activeFrame = spr.frames[idx]
    local cel = normalize_cel(spr, target, spr.frames[idx], @@create_if_missing@@)
    if not cel then print("ERROR:No cel at that layer/frame") return end
    local img = cel.image
    local w = @@width@@
    local h = @@height@@
    for iy = 0, h - 1 do
        for ix = 0, w - 1 do
            local t = 0
            if @@horizontal@@ then
                t = (w > 1) and (ix / (w - 1)) or 0
            else
                t = (h > 1) and (iy / (h - 1)) or 0
            end
            local r = math.floor(@@sr@@ + (@@er@@ - @@sr@@) * t + 0.5)
            local g = math.floor(@@sg@@ + (@@eg@@ - @@sg@@) * t + 0.5)
            local b = math.floor(@@sb@@ + (@@eb@@ - @@sb@@) * t + 0.5)
            local a = math.floor(@@sa@@ + (@@ea@@ - @@sa@@) * t + 0.5)
            pset(img, @@x@@ + ix, @@y@@ + iy, Color(r, g, b, a))
        end
    end
end)

@@save@@
print("OK")
