local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

app.transaction(function()
    local cel = app.activeCel
    if not cel then
        app.activeLayer = spr.layers[1]
        app.activeFrame = spr.frames[1]
        cel = app.activeCel
        if not cel then
            print("ERROR:No active cel and couldn't create one") return
        end
    end

    local color = Color(@@r@@, @@g@@, @@b@@, @@a@@)
    local tool = @@shape@@
    app.useTool({
        tool=tool,
        color=color,
        points={
            Point(@@left@@, @@top@@),
            Point(@@right@@, @@bottom@@)
        }
    })
end)

@@save@@
print("OK")
