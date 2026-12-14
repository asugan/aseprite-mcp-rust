local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

@@JSON_STRING@@
for _, slice in ipairs(spr.slices) do
    local b = slice.bounds
    local parts = {}
    parts[#parts + 1] = string.format('"name":%s', json_string(slice.name))
    parts[#parts + 1] = string.format('"x":%d,"y":%d,"width":%d,"height":%d', b.x, b.y, b.width, b.height)
    if slice.center then
        local c = slice.center
        parts[#parts + 1] = string.format('"center":{"x":%d,"y":%d,"width":%d,"height":%d}', c.x, c.y, c.width, c.height)
    end
    if slice.pivot then
        parts[#parts + 1] = string.format('"pivot":{"x":%d,"y":%d}', slice.pivot.x, slice.pivot.y)
    end
    print("SLICE:{" .. table.concat(parts, ",") .. "}")
end
print("DONE")
