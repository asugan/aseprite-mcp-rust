local function isolate_layer(layers, target)
    local found = false
    for _, layer in ipairs(layers) do
        if layer == target then
            layer.isVisible = true
            found = true
        elseif layer.isGroup and isolate_layer(layer.layers, target) then
            layer.isVisible = true
            found = true
        else
            layer.isVisible = false
        end
    end
    return found
end
