local w = img.width
local h = img.height
local pixels = {}
for py = 0, h - 1 do
    pixels[py] = {}
    for px = 0, w - 1 do
        pixels[py][px] = img:getPixel(px, py)
    end
end
for py = 0, h - 1 do
    for px = 0, w - 1 do
        img:putPixel(px, py, pixels[h - 1 - py][w - 1 - px])
    end
end
