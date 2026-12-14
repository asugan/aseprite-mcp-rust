local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local src_idx = @@source_frame@@
if src_idx < 1 or src_idx > #spr.frames then print("ERROR:Source frame out of range") return end

local dst_idx = @@target_frame@@
app.transaction(function()
    local dst_frame = nil
    if dst_idx == nil then
        dst_frame = spr:newFrame()
    else
        if dst_idx < 1 or dst_idx > #spr.frames then return end
        dst_frame = spr.frames[dst_idx]
        if @@overwrite@@ then
            for _, layer in ipairs(spr.layers) do
                if not layer.isGroup then
                    local cel = layer:cel(dst_frame)
                    if cel then spr:deleteCel(cel) end
                end
            end
        end
    end

    for _, layer in ipairs(spr.layers) do
        if not layer.isGroup then
            local cel = layer:cel(spr.frames[src_idx])
            if cel then
                local img = cel.image:clone()
                spr:newCel(layer, dst_frame, img, cel.position)
            end
        end
    end
end)

@@save@@
print("OK")
