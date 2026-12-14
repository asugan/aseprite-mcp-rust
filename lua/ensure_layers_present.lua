local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local start_idx = @@start_frame@@
local end_idx = @@end_frame@@
if end_idx == nil then end_idx = #spr.frames end
if start_idx < 1 or end_idx > #spr.frames or start_idx > end_idx then
    print("ERROR:Frame range out of bounds") return
end

local names = @@layers_lua@@
local targets = {}
for _, name in ipairs(names) do
    for _, layer in ipairs(spr.layers) do
        if layer.name == name then
            table.insert(targets, layer)
            break
        end
    end
end
if #targets == 0 then print("ERROR:No layers found") return end

app.transaction(function()
    for fi = start_idx, end_idx do
        local frame = spr.frames[fi]
        for _, layer in ipairs(targets) do
            local cel = layer:cel(frame)
            if not cel then
                local img = Image(spr.width, spr.height, spr.colorMode)
                spr:newCel(layer, frame, img, Point(0, 0))
            end
        end
    end
end)

@@save@@
print("OK")
