@@FIND_LAYER@@
@@ISOLATE_LAYER@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end
local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end
@@render_source@@
local img = render_frame(idx)
local x0, y0, w, h = @@x@@, @@y@@, @@w@@, @@h@@
if w == 0 then x0, y0, w, h = 0, 0, img.width, img.height end
print(string.format("ORIGIN:%d,%d", x0, y0))
local pc = app.pixelColor
for py = y0, y0 + h - 1 do
    local cells = {}
    for px = x0, x0 + w - 1 do
        local cell = "."
        if px >= 0 and py >= 0 and px < img.width and py < img.height then
            local v = img:getPixel(px, py)
            local a = pc.rgbaA(v)
            if a > 0 then
                cell = string.format("%02x%02x%02x%02x", pc.rgbaR(v), pc.rgbaG(v), pc.rgbaB(v), a)
            end
        end
        cells[#cells + 1] = cell
    end
    print("ROW:" .. table.concat(cells, " "))
end
