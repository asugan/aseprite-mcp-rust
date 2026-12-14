local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then
    print("ERROR:Frame index out of range") return
end

app.transaction(function()
    spr.frames[idx].duration = @@duration_ms@@ / 1000.0
end)

@@save@@
print("OK")
