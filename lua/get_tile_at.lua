@@FIND_LAYER@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end

local target = find_layer(spr, "@@layer_name@@")
if not target then print("ERROR:Layer not found") return end
if not target.isTilemap then print("ERROR:Layer is not a tilemap layer") return end

local grid = spr.gridBounds
local cel = target:cel(spr.frames[idx])
local tile = 0
if cel then
    local cx = @@col@@ - cel.position.x // grid.width
    local cy = @@row@@ - cel.position.y // grid.height
    if cx >= 0 and cy >= 0 and cx < cel.image.width and cy < cel.image.height then
        tile = app.pixelColor.tileI(cel.image:getPixel(cx, cy))
    end
end
print("TILE:" .. tile)
