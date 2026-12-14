@@NORMALIZE_CEL@@
    @@PSET@@
    @@FIND_LAYER@@
    local spr = app.activeSprite
    if not spr then print("ERROR:No active sprite") return end

    local idx = @@frame_index@@
    if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end

    local target = find_layer(spr, "@@layer_name@@")
    if not target then print("ERROR:Layer not found") return end

    local palette = { @@palette_lua@@ }
    -- {y, x_first, x_last, palette index}, sprite-global
    local runs = {
@@runs_lua@@
    }

    app.transaction(function()
        app.activeLayer = target
        app.activeFrame = spr.frames[idx]
        local cel = normalize_cel(spr, target, spr.frames[idx], @@create_if_missing@@)
        if not cel then print("ERROR:No cel at that layer/frame") return end
        local img = cel.image
        for _, run in ipairs(runs) do
            local color = palette[run[4]]
            for px = run[2], run[3] do
                pset(img, px, run[1], color)
            end
        end
    end)

    @@save@@
    print("OK")
