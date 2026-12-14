@@FIND_LAYER@@
    local spr = app.activeSprite
    if not spr then print("ERROR:No active sprite") return end

    local target = find_layer(spr, "@@layer_name@@")
    if not target then print("ERROR:Layer not found") return end
    if not target.isTilemap then print("ERROR:Layer is not a tilemap layer") return end

    local ts = target.tileset
    if not ts then print("ERROR:Layer has no tileset") return end

    local idx = @@tile_index@@
    if idx > #ts then print("ERROR:tile_index out of range (tileset has " .. (#ts - 1) .. " real tiles; pass " .. #ts .. " to append)") return end

    app.transaction(function()
        if idx == #ts then
            spr:newTile(ts)
        end
        local tile = ts:tile(idx)
        local img = tile.image:clone()
        local function put(im, x, y, color)
            if x >= 0 and y >= 0 and x < im.width and y < im.height then
                im:putPixel(x, y, color)
            end
        end
@@puts_lua@@
        tile.image = img
    end)

    @@save@@
    print("OK")
