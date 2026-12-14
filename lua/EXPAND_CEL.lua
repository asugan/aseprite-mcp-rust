local function expand_cel(spr, layer, frame, create)
    if layer.isGroup or layer.isTilemap then error('Expected an image layer') end
    local cel = layer:cel(frame)
    if not cel then
        if not create then return nil end
        return spr:newCel(layer, frame, Image(spr.spec), Point(0, 0))
    end
    local x, y = cel.position.x, cel.position.y
    local left, top = math.min(x, 0), math.min(y, 0)
    local width = math.max(spr.width, x + cel.image.width) - left
    local height = math.max(spr.height, y + cel.image.height) - top
    if width ~= cel.image.width or height ~= cel.image.height then
        if width * height > 16777216 then error('Expanded cel exceeds 16 megapixels') end
        local spec = cel.image.spec
        spec.width, spec.height = width, height
        local image = Image(spec)
        image:drawImage(cel.image, Point(x - left, y - top))
        cel.image = image
        cel.position = Point(left, top)
    end
    return cel
end
