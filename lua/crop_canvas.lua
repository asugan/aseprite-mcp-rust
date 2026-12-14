local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

if @@x@@ >= spr.width or @@y@@ >= spr.height or @@x@@ + @@width@@ <= 0 or @@y@@ + @@height@@ <= 0 then
    print("ERROR:Crop rect is fully outside the canvas") return
end

app.transaction(function()
    spr:crop(@@x@@, @@y@@, @@width@@, @@height@@)
end)

@@save@@
print("OK")
