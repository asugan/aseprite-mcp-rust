local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

@@FIND_LAYER@@
local target_layer = find_layer(spr, "@@layer_name@@")
if not target_layer then print("ERROR:Layer not found") return end

local start_idx = @@start_frame@@
local end_idx = @@end_frame@@
if start_idx < 1 or end_idx > #spr.frames or start_idx > end_idx then
    print("ERROR:Frame range out of bounds") return
end

local source_frame = @@source_frame_index@@
if source_frame == nil then
    source_frame = start_idx
end
if source_frame < 1 or source_frame > #spr.frames then
    print("ERROR:Source frame out of range") return
end

local source_cel = target_layer:cel(spr.frames[source_frame])
if not source_cel then
    print("ERROR:Source cel not found") return
end

local base_img = source_cel.image:clone()
local base_w = base_img.width
local base_h = base_img.height
local base_pos = source_cel.position

local function ease(t)
    local mode = "@@easing@@"
    if mode == "linear" then return t end
    if mode == "ease_in" then return t * t end
    if mode == "ease_out" then return 1 - (1 - t) * (1 - t) end
    if mode == "ease_in_out" then
        if t < 0.5 then return 2 * t * t end
        local u = -2 * t + 2
        return 1 - (u * u) / 2
    end
    return t * t * (3 - 2 * t)
end

local span = end_idx - start_idx
app.transaction(function()
    for fi = start_idx, end_idx do
        local t = 0
        if span > 0 then
            t = (fi - start_idx) / span
        end
        local e = ease(t)
        local scale = @@start_scale@@ + (@@end_scale@@ - @@start_scale@@) * e
        local new_w = math.max(1, math.floor(base_w * scale + 0.5))
        local new_h = math.max(1, math.floor(base_h * scale + 0.5))

        local dst_frame = spr.frames[fi]
        local dst_cel = target_layer:cel(dst_frame)
        if dst_cel and @@replace@@ then
            spr:deleteCel(dst_cel)
            dst_cel = nil
        end
        if not dst_cel and @@create_missing_cels@@ then
            local img = base_img:clone()
            img:resize(new_w, new_h)
            local pos_x = base_pos.x
            local pos_y = base_pos.y
            if "@@anchor@@" == "center" then
                local cx = base_pos.x + base_w / 2
                local cy = base_pos.y + base_h / 2
                pos_x = math.floor(cx - new_w / 2 + 0.5)
                pos_y = math.floor(cy - new_h / 2 + 0.5)
            end
            dst_cel = spr:newCel(target_layer, dst_frame, img, Point(pos_x, pos_y))
        end
    end
end)

@@save@@
print("OK")
