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
    local w = img.width
    local h = img.height
    local flip_horizontal = @@flip_h@@

    local pixels = {}
    for py = 0, h - 1 do
        pixels[py] = {}
        for px = 0, w - 1 do
            pixels[py][px] = img:getPixel(px, py)
        end
    end

    for py = 0, h - 1 do
        for px = 0, w - 1 do
            if flip_horizontal then
                img:putPixel(px, py, pixels[py][w - 1 - px])
            else
                img:putPixel(px, py, pixels[h - 1 - py][px])
            end
        end
    end
end)

@@save@@
print("OK")
