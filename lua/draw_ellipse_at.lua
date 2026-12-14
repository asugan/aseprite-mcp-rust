local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end

@@FIND_LAYER@@
local target = find_layer(spr, "@@layer_name@@")
if not target then print("ERROR:Layer not found") return end

app.transaction(function()
    app.activeLayer = target
    app.activeFrame = spr.frames[idx]
    local cel = target:cel(spr.frames[idx])
    if not cel and @@create_if_missing@@ then
        local img = Image(spr.width, spr.height, spr.colorMode)
        cel = spr:newCel(target, spr.frames[idx], img, Point(0, 0))
    end
    if not cel then print("ERROR:No cel at that layer/frame") return end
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
