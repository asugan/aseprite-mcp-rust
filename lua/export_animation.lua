local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end
local tag = "@@tag@@"
if tag ~= "" then
    local found = false
    for _, t in ipairs(spr.tags) do
        if t.name == tag then found = true end
    end
    if not found then print("ERROR:Tag not found") return end
end
if @@bg@@ then
    local copy = Sprite(spr)
    app.activeSprite = copy
    if copy.colorMode ~= ColorMode.RGB then
        app.command.ChangePixelFormat{ ui=false, format="rgb" }
    end
    local layer = copy:newLayer()
    layer.name = "export background"
    layer.stackIndex = 1
    local color = Color(@@r@@, @@g@@, @@b@@, @@a@@)
    for _, frame in ipairs(copy.frames) do
        local img = Image(copy.width, copy.height, ColorMode.RGB)
        img:clear(color)
        copy:newCel(layer, frame, img, Point(0, 0))
    end
    copy:saveAs("@@safe_copy@@")
end
print("OK")
