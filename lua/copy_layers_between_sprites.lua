local src = app.open("@@source_filename@@")
if not src then print("ERROR:Source sprite not opened") return end
local dst = app.open("@@target_filename@@")
if not dst then print("ERROR:Target sprite not opened") return end

@@FIND_LAYER@@

local names = @@layers_lua@@
local missing = {}
local valid = {}
for _, name in ipairs(names) do
    if find_layer(src, name) then
        table.insert(valid, name)
    else
        table.insert(missing, name)
    end
end
if #valid == 0 then
    print("ERROR:None of the requested layers exist in the source: " .. table.concat(missing, ", ")) return
end

app.transaction(function()
    if @@create_missing_frames@@ then
        while #dst.frames < #src.frames do
            dst:newFrame()
        end
    end

    for _, name in ipairs(valid) do
        local src_layer = find_layer(src, name)
        local dst_layer = find_layer(dst, name)
        if not dst_layer then
            dst_layer = dst:newLayer()
            dst_layer.name = name
        end
        if @@replace@@ then
            for i = 1, #dst.frames do
                local cel = dst_layer:cel(dst.frames[i])
                if cel then dst:deleteCel(cel) end
            end
        end
        for i = 1, #src.frames do
            if i <= #dst.frames then
                local src_cel = src_layer:cel(src.frames[i])
                if src_cel then
                    local dst_cel = dst_layer:cel(dst.frames[i])
                    if dst_cel and @@replace@@ then
                        dst:deleteCel(dst_cel)
                        dst_cel = nil
                    end
                    if not dst_cel then
                        local img = src_cel.image:clone()
                        dst:newCel(dst_layer, dst.frames[i], img, src_cel.position)
                    end
                end
            end
        end
    end
end)

local spr = dst
@@save@@
if #missing > 0 then
    print("MISSING:" .. table.concat(missing, ", "))
end
print("OK")
