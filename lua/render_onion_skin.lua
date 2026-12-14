@@_FLATTEN_FRAME@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end

local clone = Sprite(spr)
clone:flatten()

local white = app.pixelColor.rgba(255, 255, 255, 255)
local comp = Image(clone.width, clone.height, ColorMode.RGB)
for py = 0, comp.height - 1 do
    for px = 0, comp.width - 1 do
        comp:putPixel(px, py, white)
    end
end

-- Ghosts: oldest first so closer frames draw on top
for offset = @@before@@, 1, -1 do
    local fi = idx - offset
    if fi >= 1 then
        comp:drawImage(flatten_frame(clone, fi, nil), Point(0, 0), @@ghost_opacity@@, BlendMode.NORMAL)
    end
end
for offset = @@after@@, 1, -1 do
    local fi = idx + offset
    if fi <= #clone.frames then
        comp:drawImage(flatten_frame(clone, fi, nil), Point(0, 0), @@ghost_opacity@@, BlendMode.NORMAL)
    end
end
comp:drawImage(flatten_frame(clone, idx, nil), Point(0, 0), 255, BlendMode.NORMAL)

local s = @@scale@@
local big = Image(comp.width * s, comp.height * s, ColorMode.RGB)
for py = 0, comp.height - 1 do
    for px = 0, comp.width - 1 do
        local v = comp:getPixel(px, py)
        for oy = 0, s - 1 do
            for ox = 0, s - 1 do
                big:putPixel(px * s + ox, py * s + oy, v)
            end
        end
    end
end

big:saveAs("@@output_filename@@")
print("OK")
