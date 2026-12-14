local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end
for _, tag in ipairs(spr.tags) do
    if tag.name == "@@tag_name@@" then
        print("RANGE:" .. (tag.fromFrame.frameNumber - 1) .. "," .. (tag.toFrame.frameNumber - 1))
        return
    end
end
print("ERROR:Tag not found")
