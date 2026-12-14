@@NORMALIZE_CEL@@
@@PSET@@
@@FIND_LAYER@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local function put_thick(img, x, y, color, size)
    local rad = math.max(0, math.floor(size / 2))
    for oy = -rad, rad do
        for ox = -rad, rad do
            pset(img, x + ox, y + oy, color)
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
            pset(img, x0, y0, color)
        end
        if x0 == x1 and y0 == y1 then break end
        local e2 = 2 * err
        if e2 >= dy then err = err + dy; x0 = x0 + sx end
        if e2 <= dx then err = err + dx; y0 = y0 + sy end
    end
end

local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end

local target = find_layer(spr, "@@layer_name@@")
if not target then print("ERROR:Layer not found") return end

app.transaction(function()
    app.activeLayer = target
    app.activeFrame = spr.frames[idx]
    local cel = normalize_cel(spr, target, spr.frames[idx], @@create_if_missing@@)
    if not cel then print("ERROR:No cel at that layer/frame") return end
    local img = cel.image
    local color = Color(@@r@@, @@g@@, @@b@@, @@a@@)
    local pts = { @@points_lua@@ }
    for i = 1, #pts - 1 do
        draw_line(img, pts[i].x, pts[i].y, pts[i + 1].x, pts[i + 1].y, color, @@thickness@@)
    end
end)

@@save@@
print("OK")
