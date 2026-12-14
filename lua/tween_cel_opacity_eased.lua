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
        local op = math.floor(@@start_opacity@@ + (@@end_opacity@@ - @@start_opacity@@) * e + 0.5)
        if op < 0 then op = 0 end
        if op > 255 then op = 255 end
        local frame = spr.frames[fi]
        local cel = target_layer:cel(frame)
        if not cel and @@create_missing_cels@@ then
            local source_frame = @@source_frame_index@@
            if source_frame == nil then
                source_frame = start_idx
            end
            local source_cel = target_layer:cel(spr.frames[source_frame])
            if source_cel then
                local img = source_cel.image:clone()
                cel = spr:newCel(target_layer, frame, img, source_cel.position)
            else
                local img = Image(spr.width, spr.height, spr.colorMode)
                cel = spr:newCel(target_layer, frame, img, Point(0, 0))
            end
        end
        if cel then
            cel.opacity = op
        end
    end
end)

@@save@@
print("OK")
