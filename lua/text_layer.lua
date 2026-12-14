if not target then
    if not @@create_if_missing@@ then print("ERROR:Layer not found") return end
    target = spr:newLayer()
    target.name = "@@layer_name@@"
end
