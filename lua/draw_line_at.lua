local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local function put_thick(img, x, y, color, size)
    local r = math.max(0, math.floor(size / 2))
    for oy = -r, r do
        for ox = -r, r do
            img:putPixel(x + ox, y + oy, color)
        end
    end
end

local function draw_line(img, x0, y0, x1, y1, color, size)
    local dx = math.abs(x1 - x0)
    local sx = x0 < x1 and 1 or -1
    local dy = -math.abs(y1 - y0)
    local sy = y0 < y1 and 1 or -1
    local err = dx + dy
    while true do
        if size > 1 then
            put_thick(img, x0, y0, color, size)
        else
            img:putPixel(x0, y0, color)
        end
        if x0 == x1 and y0 == y1 then break end
        local e2 = 2 * err
        if e2 >= dy then err = err + dy; x0 = x0 + sx end
        if e2 <= dx then err = err + dx; y0 = y0 + sy end
    end
end

local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end

@@FIND_LAYER@@
local target = find_layer(spr, "@@layer_name@@")
if not target then print("ERROR:Layer not found") return end

app.transaction(function()
    app.activeLayer = target
    app.activeFrame = spr.frames[idx]
    @@EXPAND_CEL@@
    local cel = expand_cel(spr, target, spr.frames[idx], @@create_if_missing@@)
    if not cel then print("ERROR:No cel at that layer/frame") return end
    local img = cel.image
    local cox = cel.position.x
    local coy = cel.position.y
    local color = Color(@@r@@, @@g@@, @@b@@, @@a@@)
    draw_line(img, @@x1@@ - cox, @@y1@@ - coy, @@x2@@ - cox, @@y2@@ - coy, color, @@thickness@@)
end)

@@save@@
print("OK")
