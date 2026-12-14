local spr = app.activeSprite
local function step(index, fn)
    local ok, err = pcall(fn, function(msg)
        if string.sub(tostring(msg),1,6) == 'ERROR:' then error(string.sub(msg,7),0) end
    end)
    if not ok then print('ERROR:Step '..index..': '..tostring(err)) end
    return ok
end
