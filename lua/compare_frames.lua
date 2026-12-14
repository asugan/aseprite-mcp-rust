@@FIND_LAYER@@
@@ISOLATE_LAYER@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local a = @@frame_a@@
local b = @@frame_b@@
if a < 1 or a > #spr.frames or b < 1 or b > #spr.frames then
    print("ERROR:Frame index out of range") return
end

@@render_source@@

local img_a = render_frame(a)
local img_b = render_frame(b)

-- Region clipped to the canvas (the whole canvas when none was given).
local x0, y0, x1, y1 = 0, 0, img_a.width - 1, img_a.height - 1
if @@rw@@ > 0 then
    x0, y0 = math.max(0, @@rx@@), math.max(0, @@ry@@)
    x1, y1 = math.min(x1, @@rx_end@@), math.min(y1, @@ry_end@@)
    if x1 < x0 or y1 < y0 then print("ERROR:Region is outside the sprite") return end
end

local changed = 0
local min_x, min_y = math.huge, math.huge
local max_x, max_y = -1, -1
for py = y0, y1 do
    for px = x0, x1 do
        local va = img_a:getPixel(px, py)
        local vb = img_b:getPixel(px, py)
        local aa = app.pixelColor.rgbaA(va)
        local ab = app.pixelColor.rgbaA(vb)
        local diff
        if aa == 0 and ab == 0 then
            diff = false
        else
            diff = va ~= vb
        end
        if diff then
            changed = changed + 1
            if px < min_x then min_x = px end
            if py < min_y then min_y = py end
            if px > max_x then max_x = px end
            if py > max_y then max_y = py end
        end
    end
end

if changed == 0 then
    -- math.huge has no integer representation for %d
    min_x, min_y, max_x, max_y = 0, 0, -1, -1
end
print(string.format("DIFF:%d,%d,%d,%d,%d,%d,%d",
    changed, (x1 - x0 + 1) * (y1 - y0 + 1), min_x, min_y, max_x, max_y,
    (changed > 0) and 1 or 0))
