local source = spr
if "@@layer_name@@" ~= "" then
    source = Sprite(spr)
    local target = find_layer(source, "@@layer_name@@")
    if not target then print("ERROR:Layer not found") return end
    isolate_layer(source.layers, target)
end
local function render_frame(frame_idx)
    local img = Image(source.width, source.height, ColorMode.RGB)
    img:drawSprite(source, frame_idx)
    return img
end
