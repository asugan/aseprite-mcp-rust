local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end
if #spr.frames <= 1 then print("ERROR:Cannot delete the only frame") return end

app.transaction(function()
    spr:deleteFrame(spr.frames[idx])
end)

@@save@@
print("OK")
