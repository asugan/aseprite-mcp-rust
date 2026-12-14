local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local target = nil
for _, tag in ipairs(spr.tags) do
    if tag.name == "@@name@@" then target = tag break end
end
if not target then print("ERROR:Tag not found") return end

app.transaction(function()
    spr:deleteTag(target)
end)

@@save@@
print("OK")
