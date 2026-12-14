local old_w = img.width
local old_h = img.height
local new_img = Image(old_h, old_w, img.colorMode)
for py = 0, old_h - 1 do
    for px = 0, old_w - 1 do
        new_img:putPixel(old_h - 1 - py, px, img:getPixel(px, py))
    end
end
cel.image = new_img
