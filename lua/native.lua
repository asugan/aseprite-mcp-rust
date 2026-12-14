@@FIND_LAYER@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end
local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end
app.activeFrame = spr.frames[idx]
if "@@layer_name@@" ~= "" then
    local target = find_layer(spr, "@@layer_name@@")
    if not target then print("ERROR:Layer not found") return end
    app.activeLayer = target
end
app.transaction(function()
    @@command@@
end)
@@save@@
print("OK")
