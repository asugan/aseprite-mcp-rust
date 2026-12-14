if spr.colorMode ~= ColorMode.RGB then print('ERROR:RGB sprites only') return end
local pc, wanted = app.pixelColor, {}
local colors = {@@pairs@@}
for _,name in ipairs({@@names@@}) do
    local layer = find_layer(spr, name)
    if not layer or layer.isGroup then print('ERROR:Missing image layer: '..name) return end
    table.insert(wanted, layer)
end
local function selected(layer)
    if #wanted == 0 then return true end
    for _,item in ipairs(wanted) do if item == layer then return true end end
    return false
end
local seen, changed = {}, 0
for _,cel in ipairs(spr.cels) do
    if selected(cel.layer) and not seen[cel.image.id] then
        if cel.layer.isTilemap then print('ERROR:Choose image layers, not tilemaps') return end
        local image = cel.image
        seen[image.id] = true
        for pixel in image:pixels() do
            local p = pixel()
            local alpha = pc.rgbaA(p)
            local c = colors[pc.rgba(pc.rgbaR(p),pc.rgbaG(p),pc.rgbaB(p),255)]
            if alpha > 0 and c then
                pixel(pc.rgba(c[1],c[2],c[3],alpha))
                changed = changed + 1
            end
        end
    end
end
if changed == 0 then print('ERROR:No matching visible pixels') return end
