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
    local src = img:clone()
    local outline = app.pixelColor.rgba(@@r@@, @@g@@, @@b@@, 255)

    -- Shapes to outline: the whole cel, or only what lies in the region.
    local x0, y0, x1, y1 = 0, 0, src.width - 1, src.height - 1
    if @@rw@@ > 0 then
        x0, y0, x1, y1 = @@rx@@, @@ry@@, @@rx_end@@, @@ry_end@@
    end

    local function opaque(x, y)
        if x < x0 or y < y0 or x > x1 or y > y1 then return false end
        if x < 0 or y < 0 or x >= src.width or y >= src.height then return false end
        return app.pixelColor.rgbaA(src:getPixel(x, y)) > 0
    end

    for py = math.max(0, y0 - 1), math.min(img.height - 1, y1 + 1) do
        for px = math.max(0, x0 - 1), math.min(img.width - 1, x1 + 1) do
            if app.pixelColor.rgbaA(src:getPixel(px, py)) == 0 then
                local touch = opaque(px - 1, py) or opaque(px + 1, py)
                              or opaque(px, py - 1) or opaque(px, py + 1)
                if not touch and @@include_diagonals@@ then
                    touch = opaque(px - 1, py - 1) or opaque(px + 1, py - 1)
                            or opaque(px - 1, py + 1) or opaque(px + 1, py + 1)
                end
                if touch then
                    img:putPixel(px, py, outline)
                end
            end
        end
    end
end)

@@save@@
print("OK")
