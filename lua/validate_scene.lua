local spr = app.activeSprite
if not spr then print("ERROR:No active sprite") return end

local start_idx = @@start_frame@@
local end_idx = @@end_frame@@
if end_idx == nil then end_idx = #spr.frames end
if start_idx < 1 or end_idx > #spr.frames or start_idx > end_idx then
    print("ERROR:Frame range out of bounds") return
end

local names = @@layers_lua@@
local missing_layers = {}
local missing_cels = {}

local function find_layer(name)
    for _, layer in ipairs(spr.layers) do
        if layer.name == name then return layer end
    end
    return nil
end

for _, name in ipairs(names) do
    local layer = find_layer(name)
    if not layer then
        table.insert(missing_layers, name)
    else
        for fi = start_idx, end_idx do
            local frame = spr.frames[fi]
            if not layer:cel(frame) then
                table.insert(missing_cels, {layer=name, frame=fi})
            end
        end
    end
end

@@JSON_STRING@@
local parts = {}
table.insert(parts, "{")
table.insert(parts, "\"frames\":" .. #spr.frames .. ",")
table.insert(parts, "\"range\":{\"start\":" .. start_idx .. ",\"end\":" .. end_idx .. "},")
table.insert(parts, "\"missing_layers\":[")
for i, name in ipairs(missing_layers) do
    table.insert(parts, json_string(name))
    if i < #missing_layers then table.insert(parts, ",") end
end
table.insert(parts, "],")
table.insert(parts, "\"missing_cels\":[")
for i, entry in ipairs(missing_cels) do
    table.insert(parts, '{"layer":"' .. esc(entry.layer) .. '","frame":' .. entry.frame .. '}')
    if i < #missing_cels then table.insert(parts, ",") end
end
table.insert(parts, "]}")
print(table.concat(parts))
