local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

app.transaction(function()
    local cel = app.activeCel
    if not cel then
        -- If no active cel, create one
        app.activeLayer = spr.layers[1]
        app.activeFrame = spr.frames[1]
        cel = app.activeCel
        if not cel then
            print("ERROR:No active cel and couldn't create one") return
        end
    end

    local img = cel.image
    local cox = cel.position.x
    local coy = cel.position.y
    @@puts_lua@@
end)
@@save@@
print("OK")
