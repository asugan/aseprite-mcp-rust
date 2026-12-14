@@FIND_LAYER@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local parent = nil
if "@@parent_group@@" ~= "" then
    parent = find_layer(spr, "@@parent_group@@")
    if not parent then print("ERROR:Parent group not found") return end
    if not parent.isGroup then print("ERROR:Target is not a group") return end
end

app.transaction(function()
    local grp = spr:newGroup()
    grp.name = "@@group_name@@"
    if parent then grp.parent = parent end
end)

@@save@@
print("OK")
