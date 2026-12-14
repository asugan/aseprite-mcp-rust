@@_FIND_SLICE@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

if find_slice(spr, "@@name@@") then print("ERROR:Slice with that name already exists") return end

app.transaction(function()
    local slice = spr:newSlice(Rectangle(@@x@@, @@y@@, @@width@@, @@height@@))
    slice.name = "@@name@@"
end)

@@save@@
print("OK")
