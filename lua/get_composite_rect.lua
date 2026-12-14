@@_FLATTEN_FRAME@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end
local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end
local clone = Sprite(spr)
clone:flatten()
local img = flatten_frame(clone, idx, nil)
local iw, ih = img.width, img.height
for py = @@y@@, @@y_end@@ do
    for px = @@x@@, @@x_end@@ do
        local r, g, b, a = 0, 0, 0, 0
        if px >= 0 and py >= 0 and px < iw and py < ih then
            local pv = img:getPixel(px, py)
            r = app.pixelColor.rgbaR(pv)
            g = app.pixelColor.rgbaG(pv)
            b = app.pixelColor.rgbaB(pv)
            a = app.pixelColor.rgbaA(pv)
        end
        print(string.format("PIXEL:%d,%d,%d,%d,%d,%d", px, py, r, g, b, a))
    end
end
