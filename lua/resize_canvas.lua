local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

app.transaction(function()
    spr:resize(@@width@@, @@height@@)
end)

@@save@@
print("OK")
