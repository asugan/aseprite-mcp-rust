@@_FLATTEN_FRAME@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end
local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end
local clone = Sprite(spr)
clone:flatten()
local img = flatten_frame(clone, idx, nil)
local r, g, b, a = 0, 0, 0, 0
if @@x@@ >= 0 and @@y@@ >= 0 and @@x@@ < img.width and @@y@@ < img.height then
    local pv = img:getPixel(@@x@@, @@y@@)
    r = app.pixelColor.rgbaR(pv)
    g = app.pixelColor.rgbaG(pv)
    b = app.pixelColor.rgbaB(pv)
    a = app.pixelColor.rgbaA(pv)
end
print(string.format("PIXEL:%d,%d,%d,%d", r, g, b, a))
