local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end

local cel = nil
if "@@layer_name@@" ~= "" then
    @@FIND_LAYER@@
    local target = find_layer(spr, "@@layer_name@@")
    if not target then print("ERROR:Layer not found") return end
    cel = target:cel(spr.frames[idx])
    if not cel then print("ERROR:No cel at that layer/frame") return end
else
    app.activeFrame = spr.frames[idx]
    cel = app.activeCel
    if not cel then print("ERROR:No active cel") return end
end

local img = cel.image
local ox = cel.position.x
local oy = cel.position.y
local iw = img.width
local ih = img.height

for py = @@y@@, @@y_end@@ do
    for px = @@x@@, @@x_end@@ do
        local cx = px - ox
        local cy = py - oy
        local r, g, b, a = 0, 0, 0, 0
        if cx >= 0 and cy >= 0 and cx < iw and cy < ih then
            local px_val = img:getPixel(cx, cy)
            r = app.pixelColor.rgbaR(px_val)
            g = app.pixelColor.rgbaG(px_val)
            b = app.pixelColor.rgbaB(px_val)
            a = app.pixelColor.rgbaA(px_val)
        end
        print(string.format("PIXEL:%d,%d,%d,%d,%d,%d", px, py, r, g, b, a))
    end
end
