@@FIND_LAYER@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end

local target = find_layer(spr, "@@layer_name@@")
if not target then print("ERROR:Layer not found") return end

local cel = target:cel(spr.frames[idx])
if not cel then print("ERROR:No cel at that layer/frame") return end

local count = 0
app.transaction(function()
    local img = cel.image
    for py = 0, img.height - 1 do
        for px = 0, img.width - 1 do
            local v = img:getPixel(px, py)
            local a = app.pixelColor.rgbaA(v)
            if a > 0 then
                local cr = math.abs(app.pixelColor.rgbaR(v) - @@sr@@)
                local cg = math.abs(app.pixelColor.rgbaG(v) - @@sg@@)
                local cb = math.abs(app.pixelColor.rgbaB(v) - @@sb@@)
                if cr <= @@tolerance@@ and cg <= @@tolerance@@ and cb <= @@tolerance@@ then
                    img:putPixel(px, py, app.pixelColor.rgba(@@dr@@, @@dg@@, @@db@@, a))
                    count = count + 1
                end
            end
        end
    end
end)

@@save@@
print("COUNT:" .. count)
