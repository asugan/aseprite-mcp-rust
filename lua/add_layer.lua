@@FIND_LAYER@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local parent = nil
if "@@group@@" ~= "" then
    parent = find_layer(spr, "@@group@@")
    if not parent then print("ERROR:Group not found") return end
    if not parent.isGroup then print("ERROR:Target is not a group") return end
end

app.transaction(function()
    local lyr = spr:newLayer()
    lyr.name = "@@layer_name@@"
    if parent then lyr.parent = parent end
end)

@@save@@
print("OK")
