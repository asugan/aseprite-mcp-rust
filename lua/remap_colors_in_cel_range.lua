local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local start_idx = @@start_frame@@
local end_idx = @@end_frame@@
if start_idx < 1 or end_idx > #spr.frames or start_idx > end_idx then
    print("ERROR:Frame range out of bounds") return
end

@@FIND_LAYER@@
local target = find_layer(spr, "@@layer_name@@")
if not target then print("ERROR:Layer not found") return end

local source_frame = @@source_frame_index@@
if source_frame == nil then
    source_frame = start_idx
end
if source_frame < 1 or source_frame > #spr.frames then
    print("ERROR:Source frame out of range") return
end

local map = { @@mapping_lua@@ }

app.transaction(function()
    for fi = start_idx, end_idx do
        local frame = spr.frames[fi]
        local cel = target:cel(frame)
        if not cel and @@create_missing_cels@@ then
            local source_cel = target:cel(spr.frames[source_frame])
            if source_cel then
                local img = source_cel.image:clone()
                cel = spr:newCel(target, frame, img, source_cel.position)
            else
                local img = Image(spr.width, spr.height, spr.colorMode)
                cel = spr:newCel(target, frame, img, Point(0, 0))
            end
        end
        if cel then
            local img = cel.image
            for y = 0, img.height - 1 do
                for x = 0, img.width - 1 do
                    local c = img:getPixel(x, y)
                    local r = app.pixelColor.rgbaR(c)
                    local g = app.pixelColor.rgbaG(c)
                    local b = app.pixelColor.rgbaB(c)
                    local a = app.pixelColor.rgbaA(c)
                    if a > 0 then
                        for _, m in ipairs(map) do
                            if r == m[1] and g == m[2] and b == m[3] then
                                local nc = app.pixelColor.rgba(m[4], m[5], m[6], a)
                                img:putPixel(x, y, nc)
                                break
                            end
                        end
                    end
                end
            end
        end
    end
end)

@@save@@
print("OK")
