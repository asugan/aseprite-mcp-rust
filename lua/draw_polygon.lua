@@NORMALIZE_CEL@@
@@PSET@@
@@FIND_LAYER@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

-- Points are sprite-global; normalize_cel anchors the cel at (0,0)
-- canvas-sized, so no cel-offset math is needed and pset() bounds-guards.
local function draw_line(img, x0, y0, x1, y1, color)
    local dx = math.abs(x1 - x0)
    local sx = x0 < x1 and 1 or -1
    local dy = -math.abs(y1 - y0)
    local sy = y0 < y1 and 1 or -1
    local err = dx + dy
    while true do
        pset(img, x0, y0, color)
        if x0 == x1 and y0 == y1 then break end
        local e2 = 2 * err
        if e2 >= dy then err = err + dy; x0 = x0 + sx end
        if e2 <= dx then err = err + dx; y0 = y0 + sy end
    end
end

local function fill_polygon(img, pts, color)
    local minY = pts[1].y
    local maxY = pts[1].y
    for i = 2, #pts do
        if pts[i].y < minY then minY = pts[i].y end
        if pts[i].y > maxY then maxY = pts[i].y end
    end
    for y = minY, maxY do
        local nodes = {}
        local j = #pts
        for i = 1, #pts do
            local xi, yi = pts[i].x, pts[i].y
            local xj, yj = pts[j].x, pts[j].y
            if (yi < y and yj >= y) or (yj < y and yi >= y) then
                local x = xi + (y - yi) * (xj - xi) / (yj - yi)
                table.insert(nodes, x)
            end
            j = i
        end
        table.sort(nodes)
        for k = 1, #nodes, 2 do
            if nodes[k + 1] ~= nil then
                local x_start = math.floor(nodes[k] + 0.5)
                local x_end = math.floor(nodes[k + 1] + 0.5)
                for x = x_start, x_end do
                    pset(img, x, y, color)
                end
            end
        end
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
    if @@fill@@ then
        fill_polygon(img, pts, color)
    end
    for i = 1, #pts do
        local n = i + 1
        if n > #pts then n = 1 end
        draw_line(img, pts[i].x, pts[i].y, pts[n].x, pts[n].y, color)
    end
end)

@@save@@
print("OK")
