local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local src_idx = @@source_frame@@
local dst_idx = @@target_frame@@
if src_idx < 1 or src_idx > #spr.frames then print("ERROR:Source frame out of range") return end
if dst_idx < 1 or dst_idx > #spr.frames then print("ERROR:Target frame out of range") return end

@@FIND_LAYER@@
local target = find_layer(spr, "@@layer_name@@")
if not target then print("ERROR:Layer not found") return end

app.transaction(function()
    local src = target:cel(spr.frames[src_idx])
    if not src then return end
    local dst = target:cel(spr.frames[dst_idx])
    if dst and @@replace@@ then
        spr:deleteCel(dst)
        dst = nil
    end
    if not dst then
        local img = src.image:clone()
        spr:newCel(target, spr.frames[dst_idx], img, src.position)
    end
end)

@@save@@
print("OK")
