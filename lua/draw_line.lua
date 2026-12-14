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

app.transaction(function()
    local cel = app.activeCel
    if not cel then
        app.activeLayer = spr.layers[1]
        app.activeFrame = spr.frames[1]
        cel = app.activeCel
        if not cel then
            print("ERROR:No active cel and couldn't create one") return
        end
    end
    local img = cel.image
    local cox = cel.position.x
    local coy = cel.position.y
    local color = Color(@@r@@, @@g@@, @@b@@, @@a@@)
    -- Translate sprite-global args into cel-local space so the
    -- inner Bresenham/putPixel helpers do not need to know about
    -- cel.position.
    draw_line(img, @@x1@@ - cox, @@y1@@ - coy, @@x2@@ - cox, @@y2@@ - coy, color, @@thickness@@)
end)

@@save@@
print("OK")
