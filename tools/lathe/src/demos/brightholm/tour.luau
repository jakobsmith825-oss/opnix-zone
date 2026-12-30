--- (For the test: a bot that lives through the whole story, from the first tree to the light.)
local isle = world.find("Isle")
local ground = isle:find("Ground")
local b, me

--- A place beside a cell from which one can reach it. If there is none, one is made.
local function stand_by(c)
    local ways = { vec(1, 0, 0), vec(-1, 0, 0), vec(0, 0, 1), vec(0, 0, -1) }
    for pass = 1, 2 do
        for _, w in ways do
            local feet = c + w - (if c.y > isle.SEA then vec() else vec(0, 1, 0))
            local under = ground:tile(feet - vec(0, 1, 0))
            if pass == 2 then
                if ground:tile(feet) == "water" or feet.y < 2 then continue end
                ground:take(feet)
                ground:take(feet + vec(0, 1, 0))
                if not under then ground:put(feet - vec(0, 1, 0), "stone") end
                under = "stone"
            end
            if under and under ~= "water" and isle:solid(under) and not ground:tile(feet) and not ground:tile(feet + vec(0, 1, 0)) then
                me.at = ground:middle(feet) - vec(0, 0.48, 0)
                me.velocity = vec()
                return true
            end
        end
    end
end
local function hold(item)
    for i, s in me:bag_list() do
        if s and s[1] == item then
            if i > 9 then me:swap(i, 1) i = 1 end
            me:find("Hotbar").at = i
            return true
        end
    end
end
local function dig(c, tool)
    if tool then hold(tool) end
    if not stand_by(c) then return false end
    wait(0.1)
    local tile = ground:tile(c)
    b:press("dig", true)
    for _ = 1, 160 do
        b:aim(ground:middle(c))
        me.health, me.food = 20, 20
        wait(0.05)
        if ground:tile(c) ~= tile then break end
    end
    b:press("dig", false)
    wait(0.5)
    -- What it left may have fallen far.
    for _, d in world.all("drops") do
        if d:far(me) < 14 then me.at = d.at wait(0.15) end
    end
    return ground:tile(c) ~= tile
end
--- Digs until there are so many of a thing.
local function fetch(tile, item, many, tool)
    local tried = {}
    for _ = 1, 240 do
        if me:has(item) >= many then return end
        local best, near = nil, math.huge
        local here = ground:cell(me.at)
        for one in tile:gmatch("%S+") do
            local list = ground:all(one, here, 24)
            breathe()
            if #list == 0 then list = ground:all(one, here, 120) end
            for _, c in list do
                if not tried[`{c.x} {c.y} {c.z}`] then
                    if c:far(here) < near then best, near = c, c:far(here) end
                    break
                end
            end
        end
        if not best then break end
        tried[`{best.x} {best.y} {best.z}`] = true
        dig(best, tool)
    end
    if me:has(item) < many then error("could not get " .. item .. ", only " .. me:has(item)) end
end
local function make(item)
    me:look_around()
    if not me:make(item) then error("could not make " .. item) end
end
--- Sets something up beside one.
local function set_up(item)
    hold(item)
    for _, far in { 2, 1, 3 } do for turn = 0, 270, 90 do for down = 1, 3 do
        local c = ground:cell(me.at) + vec(far, 0, 0):turned(vec(0, turn, 0)):round() - vec(0, down - 1, 0)
        if ground:tile(c - vec(0, 1, 0)) and not ground:tile(c) then
            b:aim(ground:middle(c - vec(0, 1, 0)) + vec(0, 0.45, 0))
            wait(0.15)
            -- (What stands in the way would be used instead.)
            local hit = ground:ray(me.at + vec(0, 1.58, 0), b.look, 5)
            if not hit or hit.before ~= c or hit.tile == "workbench" then continue end
            b:press("lay")
            wait(0.3)
            if me:has(item) == 0 then return end
        end
    end end end
    error("nowhere to put " .. item)
end

function start()
    wait(0.1)
    isle:find("New"):send("press", players()[1])
    while not isle.ready do wait(0.1) end
    b = game.bot("SCOUT")
    wait(0.3)
    me = b.node
    fetch("log pine birch", "any_log", 16)
    for _ = 1, 9 do make("planks") end
    for _ = 1, 3 do make("stick") end
    make("workbench")
    me.at = isle.spawn
    wait(0.4)
    set_up("workbench")
    make("wood_pick")
    local base = me.at
    fetch("stone", "rubble", 14, "wood_pick")
    fetch("coal_ore", "coal", 6, "wood_pick")
    make("torch")
    fetch("sand", "sand", 4)
    me.at = base
    wait(0.2)
    make("stone_pick")
    make("kiln")
    set_up("kiln")
    fetch("iron_ore", "iron", 4, "stone_pick")
    fetch("copper_ore", "copper", 4, "stone_pick")
    me.at = base
    wait(0.2)
    for _, item in { "iron_bar", "iron_bar", "copper_bar", "copper_bar", "glass", "iron_pick" } do make(item) end
    fetch("sunstone_ore", "sunstone", 3, "iron_pick")
    me.at = base
    wait(0.2)
    make("great_lamp")
    -- Up the tower.
    me.at = ground:middle(isle.tower + vec(1, -1, 1)) + vec(0, 0.02, 0)
    wait(0.3)
    b:aim(ground:middle(isle.tower - vec(0, 1, 0)))
    wait(0.2)
    b:press("lay")
    wait(3.5)
    if not isle.lit then error("it does not burn") end
    isle:find("Finish"):send("press", b)
end
