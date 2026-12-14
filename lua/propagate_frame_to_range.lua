local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local src_idx = @@source_frame@@
local start_idx = @@start_frame@@
local end_idx = @@end_frame@@
if src_idx < 1 or src_idx > #spr.frames then print("ERROR:Source frame out of range") return end
if start_idx < 1 or end_idx > #spr.frames or start_idx > end_idx then
    print("ERROR:Frame range out of bounds") return
end

app.transaction(function()
    for fi = start_idx, end_idx do
        if fi ~= src_idx then
            local dst_frame = spr.frames[fi]
            if @@overwrite@@ then
                for _, layer in ipairs(spr.layers) do
                    if not layer.isGroup then
                        local dst_cel = layer:cel(dst_frame)
                        if dst_cel then spr:deleteCel(dst_cel) end
                    end
                end
            end
            for _, layer in ipairs(spr.layers) do
                if not layer.isGroup then
                    local src_cel = layer:cel(spr.frames[src_idx])
                    if src_cel then
                        local img = src_cel.image:clone()
                        spr:newCel(layer, dst_frame, img, src_cel.position)
                    end
                end
            end
        end
    end
end)

@@save@@
print("OK")
