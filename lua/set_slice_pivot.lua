@@_FIND_SLICE@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local slice = find_slice(spr, "@@name@@")
if not slice then print("ERROR:Slice not found") return end

app.transaction(function()
    slice.pivot = Point(@@x@@, @@y@@)
end)

@@save@@
print("OK")
