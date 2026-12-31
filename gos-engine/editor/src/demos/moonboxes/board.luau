--- The whole puzzle. `#` wall, `.` moon, `$` crate, `*` crate on a moon, `@` the cat, `+` the cat on a moon.
local levels = {
    { "THE FIRST CRATE", "#######", "#     #", "#@ $ .#", "#     #", "#######" },
    { "FOUR CORNERS", "##########", "#.  ##  .#", "# $    $ #", "#  #@ #  #", "# $  # $ #", "#.  ##  .#", "##########" },
    { "TWO AND TWO", "#######", "#  .  #", "# $.$ #", "#  @  #", "#######" },
    { "THE CORNER", "######  ", "#    #  ", "# #@ #  ", "# $* #  ", "# .* #  ", "#    #  ", "######  " },
    { "THREE MOONS", "########", "#  .   #", "# $$$@ #", "#  . . #", "#      #", "########" },
}
-- (The hard one comes last.)
levels[2], levels[5] = levels[5], levels[2]
title, steps = "", 0
local now = save.get("level", 1)
if now > #levels then now = 1 end
local pieces = self:find("Pieces")
local walls, moons, crates, cat = {}, {}, {}, nil
local before = {}
local busy = 0
local middle = vec()

local function key(x, z) return x * 100 + z end
local function place(x, z) return vec(x, 0, z) - middle end
local function done()
    for k in moons do if not crates[k] then return false end end
    return true
end
local function shine(k)
    local c = crates[k]
    if c then c.node.glow = if moons[k] then 0.9 else 0 end
end
local function build(i)
    for _, n in pieces:kids() do n:remove() end
    walls, moons, crates, before = {}, {}, {}, {}
    steps, now = 0, i
    local rows = levels[i]
    title = `{i} / {#levels}   {rows[1]}`
    local wide = 0
    for r = 2, #rows do wide = math.max(wide, #rows[r]) end
    middle = vec((wide - 1) / 2, 0, (#rows - 2) / 2)
    for r = 2, #rows do
        local z = r - 2
        local from, to = string.find(rows[r], "#"), #rows[r]
        for x = 0, #rows[r] - 1 do
            local c = string.sub(rows[r], x + 1, x + 1)
            local at, k = place(x, z), key(x, z)
            if c == "#" then
                walls[k] = true
                world.spawn("wall", at, pieces)
            elseif x + 1 > from and x + 1 < to then
                world.spawn("floor", at, pieces)
            end
            if c == "." or c == "*" or c == "+" then
                moons[k] = true
                world.spawn("moon", at, pieces)
            end
            if c == "$" or c == "*" then crates[k] = { node = world.spawn("crate", at, pieces) } shine(k) end
            if c == "@" or c == "+" then cat = { node = world.spawn("cat", at, pieces), x = x, z = z } end
        end
    end
end
local function step(dx, dz)
    local x, z = cat.x + dx, cat.z + dz
    local k = key(x, z)
    cat.node:look_at(cat.node.at + vec(dx, 0, dz))
    local c = crates[k]
    if walls[k] then sound.play("click", nil, 0.3, 0.6) return end
    if c then
        local to = key(x + dx, z + dz)
        if walls[to] or crates[to] then sound.play("click", nil, 0.3, 0.6) return end
        crates[k], crates[to] = nil, c
        c.node:tween("at", place(x + dx, z + dz), 0.14)
        shine(to)
        if moons[to] then
            sound.play("moon")
            fx.ring(place(x + dx, z + dz) + vec(0, 0.2, 0), "#ffe9a0", 1.6)
            for _, p in players() do p:rumble(0.4, 0.1) end
        else
            sound.play("shove", nil, 0.7)
        end
    else
        sound.play("step", nil, 0.4)
    end
    before[#before + 1] = { dx, dz, c ~= nil }
    cat.x, cat.z = x, z
    cat.node:tween("at", place(x, z), 0.14)
    steps += 1
    busy = 0.15
end
local function back()
    local b = table.remove(before)
    if not b then return end
    local dx, dz = b[1], b[2]
    local k = key(cat.x + dx, cat.z + dz)
    if b[3] then
        local c = crates[k]
        crates[k] = nil
        crates[key(cat.x, cat.z)] = c
        c.node:tween("at", place(cat.x, cat.z), 0.1)
        shine(key(cat.x, cat.z))
    end
    cat.x, cat.z = cat.x - dx, cat.z - dz
    cat.node:tween("at", place(cat.x, cat.z), 0.1)
    steps -= 1
    busy = 0.11
    sound.play("click", nil, 0.5)
end
--- At the desk: the first of them.
function preview() build(1) end
function start()
    build(now)
    while true do
        wait()
        busy -= 1 / 60
        local p = players()[1]
        if not p or busy > 0 then continue end
        local w = p.step
        if p:held("back") then back()
        elseif p:hit("again") then build(now)
        elseif math.abs(w.x) > 0.5 and math.abs(w.x) >= math.abs(w.z) then step(math.sign(w.x), 0)
        elseif math.abs(w.z) > 0.5 then step(0, math.sign(w.z)) end
        if done() then
            wait(0.3)
            sound.play("win")
            for k in moons do fx.burst(crates[k].node.at + vec(0, 1, 0), "#ffe9a0", 18, 4) end
            screen.say(`DONE IN {steps} STEPS`, "#ffe9a0")
            wait(1.6)
            save.set("level", now + 1)
            if now == #levels then
                save.set("level", 1)
                game.win("EVERY MOON HAS ITS CRATE")
                return
            end
            build(now + 1)
        end
    end
end
