@@FIND_LAYER@@
@@ISOLATE_LAYER@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end
local picked = { @@picked_lua@@ }
if #picked == 0 then
    for i = 1, #spr.frames do picked[i] = i end
end
for _, f in ipairs(picked) do
    if f > #spr.frames then
        print("ERROR:Frame " .. f .. " out of range (sprite has " .. #spr.frames .. " frames)") return
    end
end

@@render_source@@

for _, f in ipairs(picked) do
    local r = render_frame(f):shrinkBounds()
    print(string.format("BOUNDS:%d,%d,%d,%d,%d,%d", f, r.x, r.y, r.width, r.height, r.isEmpty and 1 or 0))
end
