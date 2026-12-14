@@FIND_LAYER@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local ok, pal = pcall(function() return spr.palettes[1] end)
if not ok or not pal or #pal == 0 then print("ERROR:No palette") return end

local start_idx = @@start_frame@@
local end_idx = @@end_frame@@
if end_idx < 1 then end_idx = #spr.frames end
if start_idx < 1 or end_idx > #spr.frames or start_idx > end_idx then
    print("ERROR:Frame range out of bounds") return
end

local layers = {}
if "@@layer_name@@" ~= "" then
    local target = find_layer(spr, "@@layer_name@@")
    if not target then print("ERROR:Layer not found") return end
    table.insert(layers, target)
else
    for _, layer in ipairs(spr.layers) do
        if layer.isImage then table.insert(layers, layer) end
    end
end

local colors = {}
for i = 0, #pal - 1 do
    local c = pal:getColor(i)
    table.insert(colors, {c.red, c.green, c.blue})
end

local cache = {}
local function nearest(r, g, b)
    local key = r * 65536 + g * 256 + b
    local hit = cache[key]
    if hit then return hit end
    local best, best_d = colors[1], math.huge
    for _, c in ipairs(colors) do
        local dr, dg, db = r - c[1], g - c[2], b - c[3]
        local d = dr * dr + dg * dg + db * db
        if d < best_d then best, best_d = c, d end
    end
    cache[key] = best
    return best
end

local count = 0
app.transaction(function()
    for _, layer in ipairs(layers) do
        for fi = start_idx, end_idx do
            local cel = layer:cel(spr.frames[fi])
            if cel then
                local img = cel.image
                for py = 0, img.height - 1 do
                    for px = 0, img.width - 1 do
                        local v = img:getPixel(px, py)
                        local a = app.pixelColor.rgbaA(v)
                        if a > 0 then
                            local r = app.pixelColor.rgbaR(v)
                            local g = app.pixelColor.rgbaG(v)
                            local b = app.pixelColor.rgbaB(v)
                            local c = nearest(r, g, b)
                            if c[1] ~= r or c[2] ~= g or c[3] ~= b then
                                img:putPixel(px, py, app.pixelColor.rgba(c[1], c[2], c[3], a))
                                count = count + 1
                            end
                        end
                    end
                end
            end
        end
    end
end)

@@save@@
print("COUNT:" .. count)
