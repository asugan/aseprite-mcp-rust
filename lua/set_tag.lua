local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local start_idx = @@from_frame@@
local end_idx = @@to_frame@@
if start_idx < 1 or end_idx > #spr.frames or start_idx > end_idx then
    print("ERROR:Frame range out of bounds") return
end

local tag = nil
for _, t in ipairs(spr.tags) do
    if t.name == "@@name@@" then tag = t break end
end
if not tag then
    tag = spr:newTag(start_idx, end_idx)
else
    tag.fromFrame = spr.frames[start_idx]
    tag.toFrame = spr.frames[end_idx]
end
tag.name = "@@name@@"
tag.aniDir = @@ani_dir@@

@@save@@
print("OK")
