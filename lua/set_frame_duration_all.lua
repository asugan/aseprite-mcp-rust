local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

app.transaction(function()
    for i = 1, #spr.frames do
        spr.frames[i].duration = @@duration_ms@@ / 1000.0
    end
end)

@@save@@
print("OK")
