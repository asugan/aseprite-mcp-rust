@@FIND_LAYER@@
@@NORMALIZE_CEL@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end

local src = Image{ fromFile = "@@image_path@@" }
if not src then print("ERROR:Could not load image") return end

local target = find_layer(spr, "@@layer_name@@")
app.transaction(function()
    if not target then
        target = spr:newLayer()
        target.name = "@@layer_name@@"
    end
    local cel = normalize_cel(spr, target, spr.frames[idx], true)
    cel.image:drawImage(src, Point(@@x@@, @@y@@))
end)

@@save@@
print("OK")
