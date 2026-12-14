@@_FLATTEN_FRAME@@
local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local idx = @@frame_index@@
if idx < 1 or idx > #spr.frames then print("ERROR:Frame index out of range") return end

local clone = Sprite(spr)
clone:flatten()
local img = flatten_frame(clone, idx, nil)

local counts = {}
local opaque = 0
for py = 0, img.height - 1 do
    for px = 0, img.width - 1 do
        local v = img:getPixel(px, py)
        if app.pixelColor.rgbaA(v) > 0 then
            opaque = opaque + 1
            local hex = string.format("#%02X%02X%02X",
                app.pixelColor.rgbaR(v),
                app.pixelColor.rgbaG(v),
                app.pixelColor.rgbaB(v))
            counts[hex] = (counts[hex] or 0) + 1
        end
    end
end

local unique = 0
for hex, count in pairs(counts) do
    unique = unique + 1
    print("COLOR:" .. hex .. "," .. count)
end
print("OPAQUE:" .. opaque)
print("UNIQUE:" .. unique)
