--- Who plays: digs, builds, makes things, eats, sleeps, and is afraid of the dark.
local goods = use("goods")
local REACH, EYE, PLACES = 4.6, 1.58, 36
local usual = export("speed_on_foot", 4.6, "Metres a second.", 1, 20)
local isle, ground
local bar = self:find("Hotbar")
local bagmenu, chestmenu = self:find("Bag"), self:find("Chest")
local camera = self:find("Camera")
local frame, crack = self:find("Frame"), self:find("Crack")
local cube, card, arm = self:find("Cube"), self:find("Card"), self:find("Arm")
local hand = self:find("Hand")
local rest_at = hand.own_at

--- Shown on the screen.
health, food, air = 20, 20, 10
hearts, hearts_half, hearts_gone, loaves, loaves_half, loaves_gone, bubbles = 10, 0, 0, 10, 0, 0, 0
hot, things, recipes, about, tip, goal, chest_things = "", "", "", "", "", "", ""
clock = ""
fallen, here = false, false

local bag = {}
local picked = 0
local home
local made = {}
local digging, dug, swing, steps, hungry, healing, soaked = nil, 0, 0, 0, 0, 0, 0
local lay_in, last_item, name_for = 0, "", 0
local chest_at
local free = false
local stations = {}
for i = 1, PLACES do bag[i] = false end

local function held() local s = bag[bar.at] return if s then s[1] else nil end
local function clean(sound_name, at, loud, pitch) sound.play(sound_name, at, loud, pitch or random(0.92, 1.08)) end

-- ---- The bag -----------------------------------------------------------------------------------

local function count(asked)
    local n = 0
    for _, s in bag do if s and goods.fits(s[1], asked) then n += s[2] end end
    return n
end
local function word(s) return if not s then "" elseif s[2] > 1 then `{s[1]}*{s[2]}` else s[1] end
local function can(m)
    if m[4] and not stations[m[4]] then return false end
    for item, many in m[3] do if count(item) < many then return false end end
    return true
end
local function show()
    local words = {}
    for i = 1, PLACES do words[i] = word(bag[i]) end
    things = table.concat(words, "|")
    hot = table.concat(words, "|", 1, 9)
    local list = {}
    if free then
        for i, item in goods.palette do list[i] = item end
    elseif bagmenu.open then
        for i, m in goods.makes do list[i] = (if can(m) then "" else "-") .. word({ m[1], m[2] }) end
    end
    recipes = table.concat(list, "|")
    if chest_at then
        local w = {}
        for i, s in isle:chest(chest_at) do w[i] = word(s) end
        chest_things = table.concat(w, "|")
    end
    -- What comes next, for who does not know.
    local tools = {}
    for _, s in bag do if s then
        local kind, good = goods.tool(s[1])
        if kind then tools[kind] = math.max(tools[kind] or 0, good) end
    end end
    local pick_of = tools.pick or 0
    goal = if free then "" elseif isle.lit then "THE LIGHT BURNS. THE ISLAND IS YOURS"
        elseif count("great_lamp") > 0 then "CARRY THE GREAT LAMP UP THE TOWER"
        elseif pick_of == 0 and count("any_log") + count("planks") == 0 then "DIG A TREE FOR ITS WOOD: HOLD [dig]"
        elseif pick_of == 0 and count("workbench") == 0 and not made.workbench then "OPEN THE BAG WITH [bag]: PLANKS, THEN A WORKBENCH"
        elseif pick_of == 0 then "SET UP THE WORKBENCH WITH [lay] AND MAKE A PICK"
        elseif pick_of == 1 then "DIG ROCK, AND MAKE A PICK OF STONE"
        elseif count("coal") + count("torch") == 0 and not made.torch then "FIND COAL IN THE ROCK. TORCHES KEEP GLOOMS AWAY"
        elseif not made.kiln and count("kiln") == 0 then "MAKE A KILN: 8 RUBBLE"
        elseif pick_of == 2 then "FIND IRON, MELT IT AT THE KILN, MAKE A PICK"
        elseif count("sunstone") < 3 then `DIG DEEP FOR SUNSTONE: {count("sunstone")} OF 3`
        else "MAKE THE GREAT LAMP: 3 SUNSTONE, 4 COPPER BARS, 4 GLASS"
end

--- Puts something into the bag. Gives how many did not fit.
function gain(item, many)
    local most = goods.most(item)
    for i = 1, PLACES do
        local s = bag[i]
        if s and s[1] == item and s[2] < most then
            local n = math.min(many, most - s[2])
            s[2] += n
            many -= n
        end
        if many == 0 then break end
    end
    for i = 1, PLACES do
        if many == 0 then break end
        if not bag[i] then
            local n = math.min(many, most)
            bag[i] = { item, n }
            many -= n
        end
    end
    show()
    return many
end
local function lose(asked, many)
    for i = PLACES, 1, -1 do
        local s = bag[i]
        if s and many > 0 and goods.fits(s[1], asked) then
            local n = math.min(many, s[2])
            s[2] -= n
            many -= n
            if s[2] == 0 then bag[i] = false end
        end
    end
    show()
end
--- One of what is in the hand is used up.
local function spend()
    if free then return end
    local s = bag[bar.at]
    if not s then return end
    s[2] -= 1
    if s[2] <= 0 then bag[bar.at] = false end
    show()
end
--- Whether they look into a bag or a chest.
function busy_hands() return bagmenu.open or chestmenu.open end
--- What is in the bag, place by place; and two places changed with each other.
function bag_list() return bag end
function swap(a, b)
    bag[a], bag[b] = bag[b], bag[a]
    show()
end
--- How many of a thing there are.
function has(item) return count(item) end
--- Makes something, if there is what it takes. True if it was made.
function make(item)
    for _, m in goods.makes do
        if m[1] == item and can(m) then
            for of, many in m[3] do lose(of, many) end
            local left = gain(m[1], m[2])
            isle:drop(m[1], left, self.at + vec(0, 1, 0))
            made[item] = true
            clean("make", self.at, 0.6)
            self.player:rumble(0.25, 0.08)
            show()
            return true
        end
    end
    return false
end
--- What stands near: a workbench, a kiln.
function look_around()
    stations = {}
    local at = ground:cell(self.at)
    for x = -4, 4 do for y = -2, 3 do for z = -4, 4 do
        local t = ground:tile(at + vec(x, y, z))
        if t == "workbench" or t == "kiln" then stations[t] = true end
    end end end
    show()
end

local function recipe_words(i)
    if free then return goods.called(goods.palette[i] or "") end
    local m = goods.makes[i]
    if not m then return "" end
    local words = {}
    for item, many in m[3] do table.insert(words, `{many} {goods.called(item)} ({count(item)})`) end
    table.sort(words)
    return (if m[2] > 1 then m[2] .. " " else "") .. goods.called(m[1]) .. ": " .. table.concat(words, ", ") .. (if m[4] and not stations[m[4]] then ". NEEDS A " .. goods.called(m[4]) .. " NEAR YOU" else "")
end

local function keep() if here and not free then isle:keep_bag(self.player.name, { bag = bag, health = health, food = food, made = made, home = home and { home.x, home.y, home.z } }) elseif here then isle:keep_bag(self.player.name, { bag = bag, made = made }) end end

--- The island is there: one stands on it.
function arrive()
    free = isle.free
    here, fallen = true, false
    health, food, air, home, made = 20, 20, 10, nil, {}
    for i = 1, PLACES do bag[i] = false end
    local old = isle:bag_of(self.player.name)
    if old then
        for i, s in old.bag do bag[i] = s end
        health, food, made = old.health or 20, old.food or 20, old.made or {}
        if old.home then home = vec(old.home[1], old.home[2], old.home[3]) end
    elseif free then
        for i, item in { "stone", "planks", "log", "brick", "glass", "torch", "turf", "stairs", "door" } do bag[i] = { item, 1 } end
    end
    self.moves = if free then "fly" else "look"
    self.weight = if free then 0 else 1
    self.at = (home or isle.spawn) + vec(random(-0.6, 0.6), 0.1, random(-0.6, 0.6))
    self.velocity = vec()
    if self.player then self.player:aim(vec(isle.WIDE / 2, isle.SEA + 6, isle.WIDE / 2)) end
    camera.on = true
    self:find("Screen").hidden, self:find("Robot").hidden = false, false
    self:find("Plate").hidden = free
    self:find("Right").title = if free then "ALL THERE IS" else "MAKE"
    show()
end

function start()
    isle = world.find("Isle")
    ground = isle:find("Ground")
    camera.on = false
    self.speed = 0
    self.weight = 0
    frame.hidden, crack.hidden = true, true
    if isle.ready then arrive() end
    bar:on("choose", function() name_for = 2 end)
    local slots, makes = self:find("Things"), self:find("Makes")
    slots:on("choose", function(i)
        if picked == 0 then
            if bag[i] then picked = i end
        elseif picked == i then picked = 0
        else
            local a, b = bag[picked], bag[i]
            if a and b and a[1] == b[1] and goods.most(a[1]) > 1 then
                local n = math.min(a[2], goods.most(a[1]) - b[2])
                b[2] += n
                a[2] -= n
                if a[2] == 0 then bag[picked] = false end
            else bag[picked], bag[i] = b, a end
            picked = 0
        end
        slots.at = picked
        show()
    end)
    slots:on("look", function(i) about = if bag[i] then goods.called(bag[i][1]) .. (if picked > 0 then ": PUT IT HERE" else "") elseif picked > 0 then "PUT IT HERE" else " " end)
    makes:on("look", function(i) about = recipe_words(i) end)
    makes:on("choose", function(i, item)
        if free then
            local to = if picked > 0 then picked else bar.at
            bag[to] = { goods.palette[i], 1 }
            picked, slots.at = 0, 0
            show()
        elseif goods.makes[i] and not make(goods.makes[i][1]) then sound.play("no", nil, 0.5) end
        about = recipe_words(i)
    end)
    -- Between a chest and the bag things go with one press.
    self:find("In chest"):on("choose", function(i)
        local box = chest_at and isle:chest(chest_at)
        if box and box[i] then
            local left = gain(box[i][1], box[i][2])
            box[i] = if left > 0 then { box[i][1], left } else false
            isle:touched()
            show()
        end
    end)
    self:find("In bag"):on("choose", function(i)
        local box, s = chest_at and isle:chest(chest_at), bag[i]
        if not box or not s then return end
        for pass = 1, 2 do
            for j = 1, 18 do
                local b = box[j]
                if bag[i] and pass == 1 and b and b[1] == s[1] and goods.most(s[1]) > 1 then
                    local n = math.min(s[2], 99 - b[2])
                    b[2] += n
                    s[2] -= n
                    if s[2] == 0 then bag[i] = false end
                elseif bag[i] and pass == 2 and not b then box[j] = s bag[i] = false end
            end
        end
        isle:touched()
        show()
    end)
    every(7, keep)
end

-- ---- What hands do -------------------------------------------------------------------------------

local function eye() return self.at + vec(0, EYE, 0) end
local function quarter(way) return if math.abs(way.x) > math.abs(way.z) then (if way.x < 0 then 1 else 3) else (if way.z < 0 then 0 else 2) end

--- Whether somebody stands where a block shall be.
local function taken(c)
    local mid = ground:middle(c)
    for _, w in world.near(mid, 3) do
        local d = w.at - mid
        if math.abs(d.x) < 0.5 + 0.3 and math.abs(d.z) < 0.5 + 0.3 and d.y < 0.48 and d.y > -0.5 - (w.tall or 1.6) then return true end
    end
    return false
end

local function put(hit, item)
    local c, tile, turns = hit.before, item, 0
    -- Grass is laid over; it is no wall.
    local old = goods.blocks[hit.tile]
    if hit.tile == "grass" then c = hit.cell end
    local side = hit.cell - c
    local under = ground:tile(c - vec(0, 1, 0))
    local look = self.player.look
    if item == "torch" then
        if side.y == 0 and side:length() > 0 and not goods.blocks[hit.tile].plant then
            tile = "torch_wall"
            turns = if side.z > 0 then 0 elseif side.x > 0 then 1 elseif side.z < 0 then 2 else 3
        elseif not under or under == "water" then return false end
    elseif item == "seeds" then tile = "wheat_1"
    elseif item == "door" then
        if ground:tile(c + vec(0, 1, 0)) or not under then return false end
        turns = quarter(look)
        tile = "door_low"
    elseif item == "stairs" then turns = quarter(look)
    elseif item == "fence" then turns = quarter(look) % 2
    elseif item == "chest" or item == "bedroll" then turns = quarter(-look) end
    local b = goods.blocks[tile]
    if not b then return false end
    if b.plant and under ~= "turf" and under ~= "soil" and under ~= "heath" then return false, "IT ONLY GROWS ON SOIL" end
    if item == "great_lamp" and not free then return false, "IT BELONGS INTO THE GOLDEN FRAME AT THE TOP OF THE TOWER" end
    local now = ground:tile(c)
    if now and now ~= "water" and now ~= "grass" then return false end
    if not (b.plant or b.light or tile == "mushroom") and taken(c) then return false end
    isle:lay(c, tile, turns)
    if tile == "door_low" then isle:lay(c + vec(0, 1, 0), "door_high", turns) end
    clean(b.sound, ground:middle(c), 0.7, 0.8)
    return true
end

local function open_door(c, tile)
    local b = goods.blocks[tile]
    local low = if b.other > 0 then c else c - vec(0, 1, 0)
    local turns = ground:turns(low)
    local open = tile:find("_open") == nil
    if not open and (taken(low) or taken(low + vec(0, 1, 0))) then return end
    ground:put(low, if open then "door_low_open" else "door_low", turns)
    ground:put(low + vec(0, 1, 0), if open then "door_high_open" else "door_high", turns)
    isle:touched()
    clean("door", ground:middle(c), 0.7, if open then 1.1 else 0.9)
end

--- Does something with a block, if it is one for that. True if it was.
local function handle(c, tile)
    local b = goods.blocks[tile]
    local what = b and b.use
    if what == "bag" then
        bagmenu.open = true
    elseif what == "chest" then
        chest_at = c
        show()
        chestmenu.open = true
        clean("door", ground:middle(c), 0.5, 1.4)
    elseif what == "door" then open_door(c, tile)
    elseif what == "sleep" then
        home = ground:middle(c) + vec(0, 0.3, 0)
        if isle:sleep() then
            self.player:flash("black", 1)
            health = math.min(20, health + 8)
            sound.play("morning", nil, 0.5)
        else self.player:say("THIS IS HOME NOW. ONE SLEEPS HERE AT NIGHT", "#78aac8") end
    elseif what == "pluck" then
        isle:lay(c, "bush")
        isle:drop("berries", 2, ground:middle(c))
        clean("leaf", ground:middle(c), 0.6)
    elseif what == "socket" then
        if isle.lit then self.player:say("IT BURNS", "#ffd860")
        elseif count("great_lamp") > 0 then
            lose("great_lamp", 1)
            isle:kindle()
            show()
        else self.player:say("THE GREAT LAMP IS MISSING. IT TAKES SUNSTONE", "#ffd860") end
    else return false end
    return true
end

local function eat(item)
    if food >= 20 and health >= 20 then return end
    food = math.min(20, food + goods.foods[item])
    if item == "mushroom" then health = math.min(20, health + 1) end
    clean("eat", self.at, 0.7)
    spend()
    swing = 1
end

local function strike(foe)
    swing = 1
    local much = goods.blow(held())
    -- From above it hurts more.
    local hard = self.velocity.y < -2
    foe:hurt(if hard then math.ceil(much * 1.5) else much, self.at, hard)
    self.player:rumble(0.4, 0.08)
    self.player:shake(0.06)
end

local function hands(dt)
    local p = self.player
    local from, way = eye(), p.look
    local hit = ground:ray(from, way, REACH)
    local item = held()
    local foe = world.ray(from + way * 0.2, way, if hit then math.min(hit.far, 3.4) else 3.4, "creatures")
    frame.hidden = hit == nil or foe ~= nil
    if hit then
        frame.at = ground:middle(hit.cell)
        frame.turn = vec()
    end
    tip = ""
    if hit and not foe then
        local use = goods.blocks[hit.tile] and goods.blocks[hit.tile].use
        if use == "socket" and not isle.lit then tip = if count("great_lamp") > 0 then "[lay] LIGHT IT" else "HERE THE GREAT LAMP BELONGS"
        elseif use == "sleep" then tip = "[lay] SLEEP" elseif use == "door" then tip = "[lay] DOOR" elseif use == "chest" then tip = "[lay] OPEN" elseif use == "bag" then tip = "[lay] MAKE THINGS" elseif use == "pluck" then tip = "[lay] PICK BERRIES" end
    end
    if tip == "" and item and goods.foods[item] and food < 17 then tip = "[lay] EAT" end
    -- Digging, or a blow.
    if foe and p:hit("dig") then strike(foe.node) end
    if p:held("dig") and hit and not foe then
        local takes, gives = goods.digs(hit.tile, item)
        if free then takes = if p:hit("dig") or dug < 0 then 0.01 else 0.22 end
        if digging ~= hit.cell then digging, dug = hit.cell, 0 end
        if takes and not (free and hit.tile == "heartstone") then
            local was = dug
            dug += dt
            swing = math.max(swing, 0.02)
            local b = goods.blocks[hit.tile]
            if dug // 0.24 ~= was // 0.24 or was == 0 then
                clean(b.sound, hit.at, 0.35, 1.1)
                fx.puff(hit.at, isle:tint(hit.tile), 2, 0.12)
                if swing <= 0.05 then swing = 1 end
            end
            if dug >= takes then
                clean(b.sound, hit.at, 0.9, 0.85)
                fx.burst(ground:middle(hit.cell), isle:tint(hit.tile), 9, 2.4)
                p:rumble(0.3, 0.06)
                isle:dig(hit.cell, gives)
                digging, dug = nil, 0
            end
            crack.hidden = free or takes < 0.2 or dug < 0.05
            if not crack.hidden then
                crack.at = ground:middle(hit.cell)
                crack.turn = vec()
                crack.model = "crack_" .. math.clamp(math.floor(dug / takes * 4) + 1, 1, 4)
            end
        else
            crack.hidden = true
            if p:hit("dig") then clean("stone", hit.at, 0.5, 1.6) swing = 1 end
        end
    else
        digging, dug = nil, 0
        crack.hidden = true
        if p:hit("dig") and not foe then swing = 1 end
    end
    -- Laying, using, eating.
    lay_in -= dt
    if p:hit("lay") or p:held("lay") and lay_in <= 0 then
        local fresh = p:hit("lay")
        lay_in = if fresh then 0.32 else 0.2
        if fresh and hit and not foe and handle(hit.cell, hit.tile) then
            swing = 1
        elseif item and goods.foods[item] and not (item == "mushroom" and free) then
            if fresh then eat(item) end
        elseif item and hit then
            local done, why = put(hit, item)
            if done then swing = 1 spend() elseif why and fresh then p:say(why, "white") end
        end
    end
    if p:hit("drop") and item and not free then
        isle:drop(item, 1, from + way * 1.2)
        spend()
    end
end

--- What is in the hand, as one sees it.
local function wield(dt)
    local item = held() or ""
    if item ~= last_item then
        last_item = item
        name_for = 2
        local flat = goods.tool(item) ~= nil or not isle:is_cube(item)
        cube.hidden = item == "" or flat
        card.hidden = item == "" or not flat
        arm.hidden = item ~= ""
        if not cube.hidden then cube.model = "cube_" .. item end
        if not card.hidden then card.sprite = item end
        swing = math.max(swing, 0.5)
    end
    swing = approach(swing, 0, dt * 3.6)
    local k = math.sin(swing * math.pi)
    local going = self.velocity:flat():length()
    steps += going * dt
    hand.own_at = rest_at + vec(math.sin(steps * 1.7) * 0.014 - k * 0.12, math.abs(math.cos(steps * 1.7)) * 0.016 - 0.01 + k * 0.05, -k * 0.16)
    hand.own_turn = vec(-k * 52, k * 18, 0)
    name_for -= dt
    self:find("Name").text = if name_for > 0 and item ~= "" then goods.called(item) else ""
end

-- ---- What the body wants -----------------------------------------------------------------------------

local function bars()
    local h, f = math.ceil(health), math.ceil(food)
    hearts, hearts_half = h // 2, h % 2
    hearts_gone = 10 - hearts - hearts_half
    loaves, loaves_half = f // 2, f % 2
    loaves_gone = 10 - loaves - loaves_half
    bubbles = if air >= 10 then 0 else math.max(0, math.ceil(air))
end

function hurt(much, from, hard)
    if fallen or free or not here then return end
    health -= much
    healing = -3
    clean("hurt", self.at, 0.7)
    self.player:flash("red", 0.35)
    self.player:shake(0.5)
    self.player:rumble(0.7, 0.2)
    if from then self.velocity += ((self.at - from):flat():unit() * 5) + vec(0, 3, 0) end
    if health > 0 then return end
    health, fallen = 0, true
    self.speed = 0
    sound.play("lose", nil, 0.5)
    screen.say(self.player.name .. " IS OUT COLD", "#b8a0ff")
    after(3, function()
        fallen = false
        health, food, air = 20, math.max(food, 10), 10
        self.at = home or isle.spawn
        self.velocity = vec()
        self.player:say(if home then "YOU WAKE UP AT HOME" else "YOU WAKE UP AT THE TOWER", "white")
    end)
end

function landed(speed)
    if free then return end
    clean("step_" .. isle:sound_of(ground:cell(self.at - vec(0, 0.3, 0))), self.at, math.min(0.25 + speed * 0.04, 0.9), 0.8)
    if speed > 13.5 then hurt(math.ceil((speed - 12.5) * 1.1)) end
end

local function body(dt)
    local going = self.velocity:flat():length()
    local running = self.player:held("run") and food > 4
    self.speed = if fallen then 0 elseif free then (if self.player:held("run") then 20 else 9) elseif running then usual * 1.5 else usual
    if free then return end
    -- Steps, by what one walks on.
    if self.grounded and going > 1 and steps % 2.3 < going * dt then
        clean("step_" .. isle:sound_of(ground:cell(self.at - vec(0, 0.3, 0))), self.at, 0.3)
    end
    hungry += dt * (if running and going > 1 then 2 else 1)
    if hungry > 34 then hungry = 0 food = math.max(0, food - 1) end
    healing += dt
    if healing > 4 then
        healing = 0
        if food >= 14 and health < 20 then health = math.min(20, health + 1)
        elseif food == 0 and health > 5 then health -= 1 clean("hurt", self.at, 0.4) end
    end
    -- Air.
    local head = ground:tile(ground:cell(eye()))
    if head == "water" then
        air -= dt
        if air < 0 then air = 1 hurt(2) end
    else air = math.min(10, air + dt * 5) end
    local wet = self.swims
    if wet and soaked <= 0 then clean("splash", self.at, 0.6) fx.puff(self.at + vec(0, 0.6, 0), "#a8d8f0", 6, 0.3) end
    soaked = if wet then 0.6 else soaked - dt
    self.player.under = head == "water"
end

function tick(dt)
    if not isle then return end
    if not here or not isle.ready then
        self.speed = 0
        frame.hidden = true
        if not isle.ready and here then here = false camera.on = false self:find("Screen").hidden = true self.weight = 0 self.velocity = vec() end
        return
    end
    local busy = bagmenu.open or chestmenu.open
    if busy and not self.busy then
        picked = 0
        about = " "
        self:find("Things").at = 0
        look_around()
        sound.play("page", nil, 0.4)
    elseif not busy and self.busy then
        chest_at = nil
        show()
    end
    self.busy = busy
    body(dt)
    bars()
    if not busy and not fallen then hands(dt) else frame.hidden, crack.hidden = true, true end
    wield(dt)
    self:find("Water").hidden = not (self.player.under == true)
    local h = math.floor(isle.hour)
    clock = string.format("DAY %d  %02d:%02d", isle.days, h, math.floor((isle.hour - h) * 6) * 10)
end
