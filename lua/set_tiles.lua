@@FIND_LAYER@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end

local target = find_layer(spr, "@@layer_name@@")
if not target then print("ERROR:Layer not found") return end
if not target.isTilemap then print("ERROR:Layer is not a tilemap layer") return end

local ts = target.tileset
local grid = spr.gridBounds
local tw, th = grid.width, grid.height
local cols = math.ceil(spr.width / tw)
local rows = math.ceil(spr.height / th)

local tiles = { @@tiles_lua@@ }
for _, t in ipairs(tiles) do
    if t[1] < 0 or t[1] >= cols or t[2] < 0 or t[2] >= rows then
        print("ERROR:Tile position (" .. t[1] .. "," .. t[2] .. ") outside the " .. cols .. "x" .. rows .. " map")
        return
    end
    if t[3] < 0 or t[3] >= #ts then
        print("ERROR:tile_index " .. t[3] .. " out of range (tileset has " .. (#ts - 1) .. " real tiles)")
        return
    end
end

app.transaction(function()
    local frame = spr.frames[idx]
    local cel = target:cel(frame)
    local img
    if cel and cel.image.width == cols and cel.image.height == rows
       and cel.position.x == 0 and cel.position.y == 0 then
        img = cel.image
    else
        img = Image(cols, rows, ColorMode.TILEMAP)
        if cel then
            local old = cel.image
            local ox = cel.position.x // tw
            local oy = cel.position.y // th
            for y = 0, old.height - 1 do
                for x = 0, old.width - 1 do
                    local nx, ny = x + ox, y + oy
                    if nx >= 0 and ny >= 0 and nx < cols and ny < rows then
                        img:putPixel(nx, ny, old:getPixel(x, y))
                    end
                end
            end
        end
        cel = spr:newCel(target, frame, img, Point(0, 0))
    end
    for _, t in ipairs(tiles) do
        img:putPixel(t[1], t[2], t[3])
    end
    cel.image = img
end)

@@save@@
print("OK")
