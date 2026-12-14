do
    @@FIND_LAYER@@
    @@EXPAND_CEL@@
    local spr = app.activeSprite
    if not spr then print('ERROR:No active sprite') return end
    local layer = app.activeLayer
    if "@@layer@@" ~= "" then layer = find_layer(spr, "@@layer@@") end
    local frame = spr.frames[@@frame_index@@]
    if not layer or layer.isGroup or not frame then
        print('ERROR:Invalid selection; set layer and frame again') return
    end
    app.activeLayer = layer
    app.activeFrame = frame
    expand_cel(spr, layer, frame, true)
end
