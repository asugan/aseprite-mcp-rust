local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

app.command.ChangePixelFormat { format = "@@mode@@" }

@@save@@
print("OK")
