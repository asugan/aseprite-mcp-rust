local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local start_idx = @@start_frame@@
local end_idx = @@end_frame@@
local times = @@times@@
if start_idx < 1 or end_idx > #spr.frames or start_idx > end_idx then
    print("ERROR:Frame range out of bounds") return
end
if times < 1 then print("ERROR:Times must be >= 1") return end

app.transaction(function()
    for t = 1, times do
        for fi = start_idx, end_idx do
            app.activeFrame = spr.frames[#spr.frames]
            local new_frame = spr:newFrame()
            for _, layer in ipairs(spr.layers) do
                if not layer.isGroup then
                    local cel = layer:cel(spr.frames[fi])
                    if cel then
                        local img = cel.image:clone()
                        spr:newCel(layer, new_frame, img, cel.position)
                    end
                end
            end
        end
    end
end)

@@save@@
print("OK")
