local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local src_idx = @@source_frame@@
local start_idx = @@start_frame@@
local end_idx = @@end_frame@@
if src_idx < 1 or src_idx > #spr.frames then print("ERROR:Source frame out of range") return end
if start_idx < 1 or end_idx > #spr.frames or start_idx > end_idx then
    print("ERROR:Frame range out of bounds") return
end

@@FIND_LAYER@@
local name_list = @@layers_lua@@
local targets = {}
for _, name in ipairs(name_list) do
    local m = find_layer(spr, name)
    if m then table.insert(targets, m) end
end
if #targets == 0 then print("ERROR:No layers found") return end

app.transaction(function()
    for fi = start_idx, end_idx do
        if fi ~= src_idx then
            local dst_frame = spr.frames[fi]
            for _, layer in ipairs(targets) do
                local src_cel = layer:cel(spr.frames[src_idx])
                if src_cel then
                    local dst_cel = layer:cel(dst_frame)
                    if dst_cel and @@replace@@ then
                        spr:deleteCel(dst_cel)
                        dst_cel = nil
                    end
                    if not dst_cel then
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
