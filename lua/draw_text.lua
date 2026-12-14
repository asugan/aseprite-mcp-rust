@@FIND_LAYER@@
@@NORMALIZE_CEL@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end

local stamp = Image{ fromFile = "@@safe_png@@" }
if not stamp then print("ERROR:Could not load rendered text") return end

@@layer_lookup@@
app.transaction(function()
    @@create_layer@@
    local cel = normalize_cel(spr, target, spr.frames[idx], true)
    cel.image:drawImage(stamp, Point(@@blit_x@@, @@blit_y@@), 255, BlendMode.NORMAL)
end)

@@save@@
print("OK")
