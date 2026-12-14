local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

app.transaction(function()
    for i = 1, @@count@@ do
        spr:newFrame()
        @@duration_line@@
    end
end)

@@save@@
print("OK")
