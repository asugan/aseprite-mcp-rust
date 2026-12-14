@@FIND_LAYER@@
@@HSL@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end

local target = find_layer(spr, "@@layer_name@@")
if not target then print("ERROR:Layer not found") return end

local cel = target:cel(spr.frames[idx])
if not cel then print("ERROR:No cel at that layer/frame") return end

app.transaction(function()
    local img = cel.image
    for py = 0, img.height - 1 do
        for px = 0, img.width - 1 do
            local v = img:getPixel(px, py)
            local a = app.pixelColor.rgbaA(v)
            if a > 0 then
                local h, s, l = rgb_to_hsl(
                    app.pixelColor.rgbaR(v),
                    app.pixelColor.rgbaG(v),
                    app.pixelColor.rgbaB(v))
                h = h + (@@hue_shift@@)
                s = math.min(1, math.max(0, s + (@@saturation_shift@@) / 100))
                l = math.min(1, math.max(0, l + (@@lightness_shift@@) / 100))
                local nr, ng, nb = hsl_to_rgb(h, s, l)
                img:putPixel(px, py, app.pixelColor.rgba(nr, ng, nb, a))
            end
        end
    end
end)

@@save@@
print("OK")
