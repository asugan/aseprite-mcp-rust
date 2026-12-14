@@FIND_LAYER@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local src = find_layer(spr, "@@layer_name@@")
if not src then print("ERROR:Layer not found") return end

local parent = nil
if "@@group@@" ~= "" then
    parent = find_layer(spr, "@@group@@")
    if not parent then print("ERROR:Group not found") return end
    if not parent.isGroup then print("ERROR:Target is not a group") return end
end

app.transaction(function()
    local copy = spr:newLayer()
    copy.name = "@@new_name@@"
    copy.opacity = src.opacity
    copy.blendMode = src.blendMode
    if parent then
        copy.parent = parent
    else
        copy.stackIndex = src.stackIndex + 1
    end
    for _, frame in ipairs(spr.frames) do
        local cel = src:cel(frame)
        if cel then
            local c = spr:newCel(copy, frame, cel.image:clone(), cel.position)
            c.opacity = cel.opacity
        end
    end
end)

@@save@@
print("OK")
