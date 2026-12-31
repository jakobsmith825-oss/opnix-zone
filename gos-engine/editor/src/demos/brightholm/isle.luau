--- The island: rises out of the sea, lets the days pass, keeps what was built, and says who comes.
local goods = use("goods")
local day_minutes = export("day_minutes", 14, "How long a day and a night are together.", 1, 120)
--- How large it is, in blocks, and how high the sea stands.
WIDE, HIGH, SEA = 128, 64, 20
local ground = self:find("Ground")
local sky = self:find("Sky")
local menu, postcard = self:find("Main menu"), self:find("Postcard")

ready = false
line, done = "", 0
hour, days = 8, 1
lit, free = false, false
seed = 1
spawn = vec(WIDE / 2, 40, WIDE / 2)
tower = vec()
sign = ""
local growing, chests, bags = {}, {}, {}
local flows, changed, since = {}, false, 0
took = ""
local song, calm = "", false

local function key(c) return `{c.x},{c.y},{c.z}` end
local function cell_of(k) local x, y, z = k:match("(-?%d+),(-?%d+),(-?%d+)") return vec(tonumber(x), tonumber(y), tonumber(z)) end
local function smooth(a, b, x) local k = math.clamp((x - a) / (b - a), 0, 1) return k * k * (3 - 2 * k) end

-- ---- How it comes to be ------------------------------------------------------------------------

local dice = 1
local function roll() dice = dice * 16807 % 2147483647 return dice / 2147483647 end
local function rolls(many) return math.floor(roll() * many) end

local function tree(x, y, z, kind)
    local function crown(cx, cy, cz, r, leaf, cut)
        ground:fill(vec(cx - r, cy, cz - r), vec(cx + r, cy, cz + r), leaf, "")
        if cut then
            for _, c in { vec(-r, 0, -r), vec(r, 0, -r), vec(-r, 0, r), vec(r, 0, r) } do
                if roll() < cut and ground:tile(vec(cx, cy, cz) + c) == leaf then ground:take(vec(cx, cy, cz) + c) end
            end
        end
    end
    if kind == "pine" then
        local high = 7 + rolls(4)
        for i = 3, high do
            local r = if i == high then 0 elseif (high - i) % 2 == 1 then math.min(1 + (high - i) // 3, 2) else math.min((high - i) // 3, 2)
            if r > 0 or i > high - 3 then crown(x, y + i, z, r, "needles", if r > 0 then 1 else nil) end
        end
        ground:fill(vec(x, y + high, z), vec(x, y + high + 1, z), "needles", "")
        ground:fill(vec(x, y, z), vec(x, y + high - 1, z), "pine")
    else
        local leaf = if kind == "birch" then "gold" else "leaves"
        local high = (if kind == "birch" then 5 else 4) + rolls(3)
        crown(x, y + high - 2, z, 2, leaf, 0.6)
        crown(x, y + high - 1, z, 2, leaf, 0.8)
        crown(x, y + high, z, 1, leaf, 0.3)
        crown(x, y + high + 1, z, 1, leaf, 1)
        ground:fill(vec(x, y, z), vec(x, y + high - 1, z), if kind == "birch" then "birch" else "log")
    end
end

--- The tower whose light is out: walls in red and white, stairs up along them, glass at the top.
local function build_tower(x, y, z)
    local function wall(cy, tile)
        for i = -2, 2 do
            for _, c in { vec(x + i, cy, z - 3), vec(x + i, cy, z + 3), vec(x - 3, cy, z + i), vec(x + 3, cy, z + i) } do ground:put(c, tile) end
        end
    end
    ground:fill(vec(x - 4, y - 5, z - 4), vec(x + 4, y - 1, z + 4), "rubble")
    ground:fill(vec(x - 3, y - 1, z - 3), vec(x + 3, y - 1, z + 3), "smooth")
    ground:fill(vec(x - 4, y, z - 4), vec(x + 4, y + 20, z + 4))
    for i = 0, 11 do wall(y + i, if i // 3 % 2 == 0 then "white" else "red") end
    for i, c in { vec(-2, 0, -2), vec(2, 0, -2), vec(-2, 0, 2), vec(2, 0, 2) } do ground:fill(vec(x, y, z) + c, vec(x, y + 14, z) + c, "white") end
    -- (The way in looks away from the stairs' first steps.)
    ground:fill(vec(x, y, z + 3), vec(x, y + 1, z + 3))
    ground:fill(vec(x - 2, y, z - 2), vec(x + 2, y + 11, z + 2))
    local steps = { { vec(-1, 0, -2), vec(1, 0, 0), 3 }, { vec(2, 0, -1), vec(0, 0, 1), 2 }, { vec(1, 0, 2), vec(-1, 0, 0), 1 }, { vec(-2, 0, 1), vec(0, 0, -1), 0 } }
    -- The floor under the light, but for where the stairs come up.
    ground:fill(vec(x - 2, y + 11, z - 2), vec(x + 2, y + 11, z + 2), "planks")
    ground:fill(vec(x - 2, y + 11, z), vec(x - 2, y + 11, z + 1))
    for side, s in steps do
        for i = 0, 2 do ground:put(vec(x, y + (side - 1) * 3 + i, z) + s[1] + s[2] * i, "stairs", s[3]) end
        ground:put(vec(x, y + side * 3 - 1, z) + s[1] + s[2] * 3, "planks")
    end
    -- The room of the light.
    for i = 12, 14 do wall(y + i, if i == 14 then "red" else "glass") end
    for _, c in { vec(-3, 0, 0), vec(3, 0, 0), vec(0, 0, -3), vec(0, 0, 3) } do ground:fill(vec(x, y + 12, z) + c, vec(x, y + 13, z) + c, "white") end
    ground:fill(vec(x - 3, y + 15, z - 3), vec(x + 3, y + 15, z + 3), "red")
    ground:fill(vec(x - 2, y + 16, z - 2), vec(x + 2, y + 16, z + 2), "red")
    ground:fill(vec(x - 1, y + 17, z - 1), vec(x + 1, y + 17, z + 1), "white")
    ground:put(vec(x, y + 12, z), "socket")
    ground:put(vec(x + 1, y, z + 1), "torch")
    tower = vec(x, y + 13, z)
end

local function rise()
    ready, done = false, 0
    line = "AN ISLAND RISES FROM THE SEA"
    dice = seed * 7919 % 2147483646 + 1
    for _ = 1, 8 do roll() end
    local off = roll() * 900
    ground:fill(vec(0, 0, 0), vec(WIDE - 1, HIGH - 1, WIDE - 1))
    wait()
    local mid = WIDE / 2
    -- One mountain, and over the water from it the tower.
    local way = roll() * math.pi * 2
    local peak = vec(mid + math.cos(way) * 24, 0, mid + math.sin(way) * 24)
    local high = {}
    local function shape(x, z)
        local dx, dz = (x - mid) / mid, (z - mid) / mid
        local far = math.sqrt(dx * dx + dz * dz) + (noise(x / 17 + off, 3, z / 17) - 0.5) * 0.45
        local fall = 1 - smooth(0.50, 0.96, far)
        local hills = noise(x / 30 + off, 0, z / 30) * 0.7 + noise(x / 12, off, z / 12) * 0.3
        local px, pz = x - peak.x, z - peak.z
        local mount = math.exp(-(px * px + pz * pz) / 420) * (18 + noise(x / 8 + off, 7, z / 8) * 16)
        return SEA - 9 + fall * (8 + hills * 13) + mount * fall
    end
    -- Where the coast is, on the other side.
    local tx, tz = mid, mid
    for i = 10, 56 do
        local x, z = mid - math.cos(way) * i, mid - math.sin(way) * i
        if shape(x, z) < SEA + 2.2 then break end
        tx, tz = x, z
    end
    tx, tz = math.floor(tx), math.floor(tz)
    local base = SEA + 4
    for z = 0, WIDE - 1 do
        for x = 0, WIDE - 1 do
            local h = shape(x, z)
            local near = math.sqrt((x - tx) ^ 2 + (z - tz) ^ 2)
            h = lerp(base, h, smooth(8, 19, near))
            high[x + z * WIDE] = math.clamp(math.floor(h + 0.5), 4, HIGH - 14)
        end
        breathe()
    end
    done = 0.12
    -- Rock, soil and what grows on it.
    ground:fill(vec(0, 0, 0), vec(WIDE - 1, 0, WIDE - 1), "heartstone")
    local tops = {}
    for z = 0, WIDE - 1 do
        for x = 0, WIDE - 1 do
            local h = high[x + z * WIDE]
            local steep = 0
            for _, n in { (x + 1) + z * WIDE, (x - 1) + z * WIDE, x + (z + 1) * WIDE, x + (z - 1) * WIDE } do steep = math.max(steep, h - (high[n] or h)) end
            local wild = noise(x / 26 + off, 40, z / 26)
            local top = "turf"
            if h <= SEA + 1 then top = if noise(x / 10, 50, z / 10 + off) > 0.62 then "clay" elseif h < SEA - 5 then "gravel" else "sand"
            elseif h > SEA + 21 then top = "snow"
            elseif steep > 2 or h > SEA + 17 then top = "stone"
            elseif wild > 0.60 then top = "heath" end
            local deep = if top == "stone" then 0 elseif top == "snow" then 1 else 3
            ground:fill(vec(x, 1, z), vec(x, h - deep - 1, z), "stone")
            if deep > 0 then
                ground:fill(vec(x, h - deep, z), vec(x, h - 1, z), if top == "sand" or top == "gravel" or top == "clay" then top else "soil")
            end
            ground:put(vec(x, h - 1, z), top)
            tops[x + z * WIDE] = top
        end
        done = 0.12 + 0.4 * z / WIDE
        breathe()
    end
    ground:fill(vec(0, 1, 0), vec(WIDE - 1, SEA, WIDE - 1), "water", "")
    wait()
    -- What lies in the rock.
    line = "ROCK, ORE AND CAVES"
    local low, far = vec(1, 1, 1), vec(WIDE - 2, HIGH - 2, WIDE - 2)
    for i, v in {
        { "gravel", 0.80, 7, 60 }, { "clay", 0.83, 6, 60 }, { "coal_ore", 0.80, 4.2, 60 }, { "copper_ore", 0.83, 3.6, 34 }, { "iron_ore", 0.835, 3.4, 26 }, { "sunstone_ore", 0.875, 2.8, 11 },
    } do
        ground:vein(low, vec(far.x, v[4], far.z), v[1], { over = "stone", above = v[2], large = v[3], seed = seed + i * 13 })
        wait()
        done = 0.52 + i * 0.03
    end
    -- Caves: halls lower down, and where one of them comes near the sun, a way in.
    local cave = { above = 0.66, large = 12, flat = 1.7, seed = seed + 5 }
    for _, over in { "stone", "coal_ore", "copper_ore", "iron_ore", "gravel" } do
        cave.over = over
        ground:vein(vec(1, 3, 1), vec(far.x, SEA + 24, far.z), nil, cave)
        wait()
    end
    for _, over in { "soil", "turf", "heath", "clay" } do
        cave.over = over
        ground:vein(vec(1, SEA + 3, 1), vec(far.x, SEA + 24, far.z), nil, cave)
        wait()
    end
    done = 0.78
    -- Nobody shall look for sunstone in vain.
    local suns = #ground:all("sunstone_ore")
    while suns < 14 do
        local c = vec(20 + rolls(WIDE - 40), 3 + rolls(8), 20 + rolls(WIDE - 40))
        if ground:tile(c) == "stone" then ground:put(c, "sunstone_ore") ground:put(c + vec(1, 0, 0), "sunstone_ore") suns += 2 end
    end
    line = "WOODS AND MEADOWS"
    build_tower(tx, base, tz)
    wait()
    for z = 3, WIDE - 4 do
        for x = 3, WIDE - 4 do
            local h, top = high[x + z * WIDE], tops[x + z * WIDE]
            local at = vec(x, h, z)
            if (x - tx) ^ 2 + (z - tz) ^ 2 < 60 or h <= SEA + 1 or ground:tile(at - vec(0, 1, 0)) ~= top then continue end
            local wood = noise(x / 15 + off, 60, z / 15)
            local luck = roll()
            if top == "turf" or top == "heath" then
                if wood > 0.50 and luck < (wood - 0.46) * 0.16 or luck < 0.0025 then
                    tree(x, h, z, if top == "heath" then "birch" elseif h > SEA + 11 or noise(x / 20, 70, z / 20 + off) > 0.58 then "pine" else "oak")
                elseif luck < 0.17 then ground:put(at, "grass")
                elseif luck < 0.185 then ground:put(at, if noise(x / 9, 80, z / 9) > 0.5 then "flower_red" else "flower_blue")
                elseif luck < 0.190 then ground:put(at, "bush_ripe") end
            elseif top == "snow" and luck < 0.012 then tree(x, h, z, "pine") end
        end
        done = 0.78 + 0.17 * z / WIDE
        breathe()
    end
    -- What glows in the dark.
    for _ = 1, 900 do
        local c = vec(4 + rolls(WIDE - 8), 3 + rolls(SEA), 4 + rolls(WIDE - 8))
        if ground:tile(c) == nil and ground:tile(c - vec(0, 1, 0)) == "stone" then ground:put(c, "mushroom") end
    end
    spawn = vec(tx + 0.5, high[tx + (tz + 11) * WIDE] + 0.05, tz + 11.5)
    ground:mark()
    wait()
    done = 1
end

-- ---- What is dug and laid ----------------------------------------------------------------------

--- Lets something fall out: a few of a thing, at a place.
function drop(item, many, at)
    if free or item == "" or not item or many <= 0 then return end
    local old = world.all("drops")
    if #old > 90 then old[1]:remove() end
    local d = world.spawn("drop", at)
    d:show(item, many)
end

local function water_near(c)
    for _, n in { vec(0, 1, 0), vec(1, 0, 0), vec(-1, 0, 0), vec(0, 0, 1), vec(0, 0, -1) } do
        if ground:tile(c + n) == "water" then return true end
    end
end
--- Water comes in: down as far as it can, to the side only a little.
local function flow(c, left)
    if #flows < 200 and ground:tile(c) == nil and c.y > 0 then table.insert(flows, { c, left }) end
end

local function loosen(c)
    -- What stood on it falls, and so does sand.
    local up = c + vec(0, 1, 0)
    local over = ground:tile(up)
    local b = over and goods.blocks[over]
    if not b then return end
    if b.plant or over == "torch" or over == "mushroom" then dig(up, true)
    elseif b.falls and ground:tile(c) == nil then
        local to = c
        while to.y > 1 and ground:tile(to - vec(0, 1, 0)) == nil do to -= vec(0, 1, 0) end
        ground:take(up)
        ground:put(to, over)
        fx.puff(ground:middle(to), "#c8b48a", 4, 0.3)
        sound.play("sand", ground:middle(to), 0.6)
        loosen(up)
    end
end

--- Takes a block away. What it leaves falls out if `gives`.
function dig(c, gives)
    local tile = ground:tile(c)
    local b = tile and goods.blocks[tile]
    if not b or not b.hard then return false end
    local k = key(c)
    ground:take(c)
    local at = ground:middle(c)
    if b.other then ground:take(c + vec(0, b.other, 0)) end
    if gives then
        drop(b.drop or tile, b.many or 1, at)
        for item, share in b.chance or {} do if chance(share) then drop(item, if item == "berries" then 2 else 1, at) end end
        if tile == "gravel" and chance(0.2) then drop("coal", 1, at) end
    end
    growing[k] = nil
    if chests[k] then
        for _, s in chests[k] do if s then drop(s[1], s[2], at) end end
        chests[k] = nil
    end
    -- A torch that leaned on it.
    for i, n in { vec(0, 0, -1), vec(-1, 0, 0), vec(0, 0, 1), vec(1, 0, 0) } do
        if ground:tile(c + n) == "torch_wall" and ground:turns(c + n) == i - 1 then dig(c + n, true) end
    end
    if tile == "great_lamp" and lit and c == tower then darken() end
    loosen(c)
    if water_near(c) then flow(c, 5) end
    changed = true
    return true
end

--- Lays a block.
function lay(c, tile, turns)
    ground:put(c, tile, turns or 0)
    local b = goods.blocks[tile]
    if b and b.grows then growing[key(c)] = days * 24 + hour + random(b.grows[1], b.grows[2]) end
    if b and b.falls then loosen(c - vec(0, 1, 0)) end
    changed = true
end

--- What a chest holds.
function chest(c)
    local k = key(c)
    if not chests[k] then chests[k] = {} for i = 1, 18 do chests[k][i] = false end end
    changed = true
    return chests[k]
end
function touched() changed = true end

local function grow()
    local now = days * 24 + hour
    for k, ripe in growing do
        if now < ripe then continue end
        local c = cell_of(k)
        local tile = ground:tile(c)
        growing[k] = nil
        local b = tile and goods.blocks[tile]
        if not b or not b.grows then continue end
        if b.grows[3] then lay(c, b.grows[3])
        elseif tile == "sapling" then
            ground:take(c)
            tree(c.x, c.y, c.z, pick({ "oak", "birch", "pine" }))
            fx.puff(ground:middle(c), "#86c25a", 10, 0.5)
            changed = true
        end
    end
end

-- ---- The light -------------------------------------------------------------------------------------

local function shine()
    lit = true
    sign = "THE LIGHT OF BRIGHTHOLM BURNS"
    if not self:find("Beam") then world.spawn("beam", ground:middle(tower) + vec(0, 0.2, 0), self) end
end
function darken()
    lit, sign = false, ""
    local b = self:find("Beam")
    if b then b:remove() end
end
--- The lamp is in its place.
function kindle()
    ground:put(tower, "great_lamp")
    shine()
    changed = true
    sound.play("horn", ground:middle(tower), 1)
    sound.play("win")
    screen.flash("#ffe8a0", 0.7)
    screen.shake(0.5)
    fx.ring(ground:middle(tower), "#ffd860", 40)
    for _, g in world.all("glooms") do g:fade() end
    if free then return end
    after(2.5, function()
        -- (Not over a bag that somebody looks into.)
        while true do
            local busy = false
            for _, p in players() do busy = busy or p.node and p.node.busy_hands and p.node:busy_hands() end
            if not busy then break end
            wait(0.3)
        end
        took = if days == 1 then "ONE DAY" else days .. " DAYS"
        self:find("Done").open = true
    end)
end

--- A night slept through.
function sleep()
    if hour > 6 and hour < 18.5 then return false end
    if hour >= 18.5 then days += 1 end
    hour = 6.6
    for _, g in world.all("glooms") do g:remove() end
    changed = true
    screen.say("GOOD MORNING. DAY " .. days, "#ffd860")
    return true
end
function dark() return hour < 5.4 or hour > 18.8 end

-- ---- Who comes ----------------------------------------------------------------------------------------

local function stands(c)
    local under = ground:tile(c - vec(0, 1, 0))
    local free_at = function(p) local t = ground:tile(p) return t == nil or t == "grass" end
    return under and under ~= "water" and goods.blocks[under] and not goods.blocks[under].plant and free_at(c) and free_at(c + vec(0, 1, 0))
end
local function visit()
    if free then return end
    local all = players()
    if #all == 0 then return end
    local who = pick(all).node
    if not who then return end
    local at = ground:cell(who.at)
    local deep = at.y < (ground:top(at.x, at.z) or 0) - 5
    if #world.all("glooms") < (if dark() and not deep then 3 else 2) + #all * 2 then
        for _ = 1, 8 do
            local way, far = random(0, 6.28), random(13, 24)
            local c = vec(math.floor(at.x + math.cos(way) * far), at.y, math.floor(at.z + math.sin(way) * far))
            if deep then c = vec(c.x, at.y + random(9) - 5, c.z) else c = vec(c.x, (ground:top(c.x, c.z) or 0) + 1, c.z) end
            if not stands(c) then continue end
            local lamps, open = ground:light(c)
            if lamps > 0.12 or open > 0.15 and not dark() then continue end
            if lit and c:far(tower) < 40 then continue end
            world.spawn(if open < 0.3 and chance(0.6) then "skitter" else "gloom", ground:middle(c) - vec(0, 0.45, 0))
            return
        end
    end
end
local function herd(many)
    for _ = 1, many * 12 do
        if #world.all("hogs") >= 14 then return end
        local x, z = random(WIDE - 20) + 9, random(WIDE - 20) + 9
        local top = ground:top(x, z)
        if not top then continue end
        local tile = ground:tile(vec(x, top, z))
        if (tile == "turf" or tile == "heath") and top > SEA + 1 and stands(vec(x, top + 1, z)) then world.spawn("hog", vec(x + 0.5, top + 1.05, z + 0.5)) end
    end
end

-- ---- Kept --------------------------------------------------------------------------------------------------

--- Somebody's bag, as it is now.
function keep_bag(name, what) bags[name] = what changed = true end
function bag_of(name) return bags[name] end

local function shelf() return if free then "free" else "isle" end
local function keep()
    if not ready then return end
    changed = false
    save.set(shelf(), { seed = seed, hour = hour, days = days, lit = lit, cells = ground:pack(), growing = growing, chests = chests, bags = bags })
end
local function begin(old, risen)
    ready = false
    for _, group in { "glooms", "hogs", "drops" } do for _, n in world.all(group) do n:remove() end end
    darken()
    growing, chests, bags, flows = {}, {}, {}, {}
    hour, days = 8, 1
    if old then
        seed, hour, days = old.seed, old.hour, old.days
    end
    if not risen then rise() end
    if old then
        if not ground:unpack(old.cells) then screen.say("WHAT WAS BUILT COULD NOT BE READ", "red") end
        growing, chests, bags = old.growing or {}, old.chests or {}, old.bags or {}
        if old.lit then shine() end
    end
    line = "THE SUN COMES OUT"
    wait(0.5)
    if not free then herd(14) end
    ready, line = true, ""
    for _, p in players() do if p.node then p.node:arrive() end end
    if not old then screen.say(if free then "BUILD WHATEVER YOU LIKE" else "DAY 1", "#ffd860") end
end

--- At the desk: an island as it may be, on a bright morning.
function preview()
    rise()
    herd(14)
end

function start()
    -- One is there already, to be seen behind the menu.
    local kept = save.get("isle")
    seed = if kept then kept.seed else random(1000000)
    run(function()
        rise()
        line, calm = "", true
    end)
    local function go(how, old)
        menu.open = false
        free = how
        run(function()
            line = "AN ISLAND RISES FROM THE SEA"
            while not calm do wait() end
            local risen = if old then false else kept == nil
            if not old and not risen then seed = random(1000000) end
            begin(old, risen)
        end)
    end
    self:find("Continue").on = save.get("isle") ~= nil
    self:find("Build on").on = save.get("free") ~= nil
    self:find("Continue"):on("press", function() go(false, save.get("isle")) end)
    self:find("New"):on("press", function() go(false) end)
    self:find("Build on"):on("press", function() go(true, save.get("free")) end)
    self:find("Free"):on("press", function() go(true) end)
    self:find("Finish"):on("press", function() keep() game.win("THE LIGHT OF BRIGHTHOLM BURNS AGAIN. IT TOOK " .. days .. (if days == 1 then " DAY" else " DAYS")) end)
    every(1.5, function() if ready then visit() end end)
    every(2, function() if ready then grow() end end)
    every(40, function() if ready and not free then herd(1) end end)
    every(0.12, function()
        for _ = 1, math.min(#flows, 12) do
            local c, left = flows[1][1], flows[1][2]
            table.remove(flows, 1)
            if ground:tile(c) ~= nil then continue end
            ground:put(c, "water")
            changed = true
            local below = c - vec(0, 1, 0)
            if ground:tile(below) == nil then flow(below, 5)
            elseif left > 0 then
                for _, n in { vec(1, 0, 0), vec(-1, 0, 0), vec(0, 0, 1), vec(0, 0, -1) } do flow(c + n, left - 1) end
            end
        end
    end)
    every(12, function() if changed then keep() end end)
end

--- Behind the menu one flies along the coast, past the tower.
local around = 0
local function drift(dt)
    around += dt * 1.6
    local mid = vec(WIDE / 2, 0, WIDE / 2)
    local out = if calm then (tower - mid):flat():unit() else vec(0, 0, -1)
    local from = (if calm then tower else mid + vec(0, SEA + 14, 0)) + out:turned(vec(0, 42 + math.sin(around * 0.05) * 16, 0)) * 24 + vec(0, 2, 0)
    postcard.at = from
    postcard:look_at((if calm then tower else mid) - out * 14 + out:cross(vec(0, 1, 0)) * 7 - vec(0, 5, 0), true)
end

function tick(dt)
    if not ready then drift(dt) return end
    local was = hour
    hour += dt * 24 / (day_minutes * 60)
    if hour >= 24 then hour -= 24 days += 1 end
    sky.hour = hour
    if was < 18.8 and hour >= 18.8 then
        if not free and not lit then screen.say("NIGHT FALLS. THE GLOOMS COME OUT OF THE DARK", "#b8a0ff") sound.play("howl", nil, 0.5) end
    elseif was < 6 and hour >= 6 then
        screen.say("DAY " .. days, "#ffd860")
        sound.play("morning", nil, 0.5)
    end
    local want = if dark() then "night" else "day"
    if want ~= song then song = want sound.song(want) sound.heat(if dark() then 0.35 else 0.5) end
end

-- ---- What others ask -------------------------------------------------------------------------------------

local TINTS = { soil = "#8a5f43", sand = "#e2cd98", stone = "#8b919c", wood = "#b98a54", leaf = "#6aa84a", glass = "#d8f0f4" }
--- The color of the dust of a block.
function tint(tile) local b = goods.blocks[tile] return TINTS[b and b.sound or "stone"] or "white" end
--- How it sounds to walk on what is in a cell.
function sound_of(c) local t = ground:tile(c) local b = t and goods.blocks[t] return if b then b.sound else "soil" end
--- Whether a tile holds something up.
function solid(tile) local b = goods.blocks[tile] return b ~= nil and not b.plant and not b.light and tile ~= "mushroom" and tile:find("_open") == nil end
local FLAT = { torch = true, lantern = true, door = true, chest = true, bedroll = true, great_lamp = true, grass = true, flower_red = true, flower_blue = true, mushroom = true, sapling = true, bush = true }
--- Whether a thing is seen as a small block, not as a picture.
function is_cube(item) return goods.blocks[item] ~= nil and not FLAT[item] end
