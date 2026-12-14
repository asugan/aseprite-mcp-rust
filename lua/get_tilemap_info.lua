@@FIND_LAYER@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local target = find_layer(spr, "@@layer_name@@")
if not target then print("ERROR:Layer not found") return end
if not target.isTilemap then print("ERROR:Layer is not a tilemap layer") return end

local ts = target.tileset
local grid = spr.gridBounds
print(string.format("INFO:%d,%d,%d,%d,%d",
    grid.width, grid.height, #ts - 1,
    math.ceil(spr.width / grid.width),
    math.ceil(spr.height / grid.height)))
