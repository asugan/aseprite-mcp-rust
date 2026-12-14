local spr = app.activeSprite
    if not spr then print("ERROR:No active sprite") return end

    local pal = Palette(@@palette_size@@)
@@palette_entries@@
    spr:setPalette(pal)
    @@save@@
    print("OK")
