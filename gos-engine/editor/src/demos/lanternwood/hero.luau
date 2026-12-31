--- The player: sword, bow and spells, a roll that saves one, potions, and a hand for everything
--- that can be used. What one owns is in the script `book`.
local book = use("book")
local SPEED = 6.2
local COMBO = {
    { clip = "slash1", hits = 1, wait = 0.30 },
    { clip = "slash2", hits = 1.1, wait = 0.30 },
    { clip = "slash3", hits = 1.9, wait = 0.48 },
}

health, mana = book.most_health(), book.most_mana()
health_share, mana_share, xp_share = 1, 1, 0
level, gold, red, blue = 1, 0, 0, 0
spell_name, quest_line, hint, where_line = "", "", "", ""
fallen = false

local look = self:find("Look")
local ready, chain, chained, safe_for = 0, 0, 0, 0
local dry = self.at
local steps, looked = 0, 0
local thing = nil
local goal = ""

function start()
    -- Out of the door one went in by.
    local from = world.find("From " .. book.data.came)
    if from then
        -- (One behind the other: the crypt begins with a narrow way.)
        self.at = from:out(vec(0, 0.3, (1 - self.player.number) * 1.2))
        self.turn = from.turn
    end
    dry = self.at
    refresh()
    every(0.6, function()
        mana = math.min(book.most_mana(), mana + 1.6)
        mana_share = mana / book.most_mana()
    end)
end

--- Something in the book has changed.
function refresh()
    local d = book.data
    level, gold, red, blue = d.level, d.gold, d.red, d.blue
    xp_share = d.xp / book.need(d.level)
    health_share, mana_share = health / book.most_health(), mana / book.most_mana()
    spell_name = book.SPELLS[d.spell].name
    self:find("Spell").color = color(book.SPELLS[d.spell].color)
    look:find("Sword").model = book.SWORDS[d.sword].model
    quest_line, goal = book.now()
end
function grew()
    health, mana = book.most_health(), book.most_mana()
    refresh()
    sound.play("level", self.at)
    fx.ring(self.at + vec(0, 0.1, 0), "gold", 5)
    for i = 0, 5 do
        fx.burst(self.at + vec(0, 0.4 + i * 0.35, 0), "gold", 16, 3)
    end
    self.player:rumble(0.7, 0.4)
end

local function act(clip, seconds)
    look.clip = clip
    ready = seconds
end
--- Turns to whoever is near and roughly in front: hitting should not be a matter of degrees.
local function aim(far)
    local best, score = nil, 0.15
    for _, foe in world.near(self.at, far, "foes") do
        local s = self.ahead:dot(self:toward(foe):flat():unit()) + 0.4 - self:far(foe) / far * 0.5
        if s > score then best, score = foe, s end
    end
    if best then self:look_at(best) end
    return best
end

local function strike()
    chain = if chained > 0 then chain % #COMBO + 1 else 1
    local c = COMBO[chain]
    aim(3.4)
    act(c.clip, c.wait)
    chained = c.wait + 0.35
    self:push(self.ahead * (if chain == 3 then 5 else 3))
    sound.play("swing", self.at, 0.7, 1 - chain * 0.08)
    after(0.1, function()
        local swoosh = world.spawn("swoosh", vec(0, 1.0, 0), self)
        swoosh.own_turn = vec(if chain == 3 then 70 else 0, 0, if chain == 2 then 180 else 0)
        local hit = false
        for _, foe in world.near(self.at + self.ahead * 1.2, 1.9, "foes") do
            local hard = random(0.85, 1.15) * c.hits
            local crit = chance(0.12)
            foe:hurt(book.power() * hard * (if crit then 2 else 1), self.at, self, crit)
            hit = true
        end
        for _, b in world.near(self.at + self.ahead * 1.2, 1.7, "breaks") do
            b:hurt(1, self.at, self)
            hit = true
        end
        if hit then
            self.player:shake(0.15 + chain * 0.08)
            self.player:rumble(0.3 + chain * 0.12, 0.1)
        end
    end)
end

local function shot(scene, speed, power)
    local at = self:out(vec(0.15, 1.25, -0.8))
    local foe = aim(22)
    local way = if foe then ((foe.at + vec(0, 0.7, 0)) - at):unit() else self.ahead
    local s = world.spawn(scene, at)
    s.who, s.power, s.prey = self, power, "foes"
    s.velocity = way * speed
    s:look_at(at + way, true)
    return s
end
local function shoot()
    act("shoot", 0.42)
    sound.play("bow", self.at)
    shot("arrow", 30, book.power() * 0.75)
    self.player:rumble(0.2, 0.08)
end

local function cast()
    local name = book.data.spell
    local spell = book.SPELLS[name]
    if mana < spell.cost then
        ready = 0.3
        sound.play("no", self.at)
        self.player:say("NOT ENOUGH MANA", "#8ab0ff")
        return
    end
    mana -= spell.cost
    act("cast", 0.5)
    sound.play(name, self.at)
    if name == "storm" then
        local from = self:out(vec(0, 1.6, -0.6))
        local many = 0
        for _, foe in world.near(self.at, 11, "foes") do
            many += 1
            if many > 5 then break end
            fx.bolt(from, foe.at + vec(0, 0.8, 0), spell.color)
            from = foe.at + vec(0, 0.8, 0)
            foe:hurt(book.power() * 1.5, self.at, self)
        end
        fx.ring(self.at + vec(0, 0.2, 0), spell.color, if many > 0 then 11 else 4)
        self.player:shake(0.4)
    else
        shot(name, 17, book.power() * (if name == "fire" then 1.7 else 1.0))
    end
end

local function drink()
    if red == 0 then
        self.player:say("NO RED POTIONS LEFT", "#ff8a8a")
        sound.play("no", self.at)
        return
    end
    book.data.red -= 1
    book.keep()
    heal(60)
    ready = 0.35
    book.tell()
end
function heal(much)
    health = math.min(book.most_health(), health + much)
    health_share = health / book.most_health()
    sound.play("drink", self.at)
    fx.words(self.at + vec(0, 2, 0), "+" .. much, "#7aff8a")
    fx.burst(self.at + vec(0, 1, 0), "#7aff8a", 20, 3)
end

--- The bag: what one has, and what one can do with it.
local function bag()
    local d = book.data
    local names = {}
    for _, s in d.spells do table.insert(names, book.SPELLS[s].name) end
    local words = "LEVEL " .. d.level .. "   GOLD " .. d.gold .. (if d.level < book.TOP_LEVEL then "   NEXT LEVEL IN " .. math.ceil(book.need(d.level) - d.xp) .. " XP\n" else "   THERE IS NO HIGHER\n")
        .. book.SWORDS[d.sword].name .. "  (POWER " .. book.power() .. ")\n"
        .. book.COATS[d.coat].name .. "  (GUARD " .. book.COATS[d.coat].guard .. ")\nSPELLS: " .. table.concat(names, ", ")
    local what = ask("YOUR BAG", words, { "RED POTION  x" .. d.red, "BLUE POTION  x" .. d.blue, "CLOSE" })
    if what == 1 then
        drink()
    elseif what == 2 and d.blue > 0 then
        d.blue -= 1
        mana = book.most_mana()
        sound.play("drink", self.at)
        fx.burst(self.at + vec(0, 1, 0), "#6a9aff", 20, 3)
        book.keep()
        book.tell()
    end
end

local function swap()
    local all = book.data.spells
    book.data.spell = all[(table.find(all, book.data.spell) or 1) % #all + 1]
    sound.play("click", self.at)
    book.tell()
end

--- What can be used from here, looked for a few times a second.
local function around()
    thing, hint = nil, ""
    local far = 2.6
    for _, t in world.all("usable") do
        if t ~= self and self:far(t) < far then
            thing, far = t, self:far(t)
        end
    end
    if thing then hint = "[use]  " .. thing.hint end
    local needle = self:find("Needle")
    local to = if goal == "" then nil else world.find(goal)
    needle.hidden = to == nil or self:far(to) < 6
    where_line = ""
    if to then
        needle:look_at(to)
        where_line = math.floor(self:far(to)) .. " M"
    end
end

function tick(dt)
    if fallen then return end
    ready -= dt
    chained -= dt
    safe_for -= dt
    looked -= dt
    if ready <= 0 and look.clip ~= "" then look.clip = "" end
    self.speed = SPEED * (if ready > 0.1 then 0.45 else 1)
    if looked <= 0 then
        looked = 0.12
        around()
    end
    if self.grounded then
        dry = if self.at.y > -1.6 then self.at else dry
        steps += self.velocity:flat():length() * dt
        if steps > 2.1 then
            steps = 0
            sound.play("step", self.at, 0.3)
        end
    end
    if self.at.y < -3 then fell() end
    local p = self.player
    if p:hit("dodge") and ready < 0.25 and self.grounded then
        local way = if p.way:length() > 0.2 then p.way:unit() else self.ahead
        self:look_at(self.at + way)
        self:push(way * 11 + vec(0, 1.5, 0))
        act("roll", 0.42)
        safe_for = 0.42
        sound.play("roll", self.at, 0.6)
        fx.puff(self.at, "#c8b898", 6, 0.3)
    elseif ready <= 0 then
        if p:hit("strike") then strike()
        elseif p:hit("shoot") then shoot()
        elseif p:hit("cast") then cast()
        elseif p:hit("drink") then drink()
        elseif p:hit("swap") then swap()
        elseif p:hit("bag") then run(bag)
        elseif p:hit("use") and thing and thing.alive and thing:is("usable") then
            local t = thing
            run(function() t:used(self) end)
        end
    end
end

--- Somebody has hit us.
function hurt(much, from)
    if fallen or safe_for > 0 then return end
    much = math.ceil(book.guarded(much))
    health -= much
    health_share = math.max(0, health / book.most_health())
    safe_for = 0.35
    fx.words(self.at + vec(0, 2, 0), tostring(much), "#ff6a5a")
    fx.burst(self.at + vec(0, 1, 0), "#ff4a3a", 12, 4)
    sound.play("hurt", self.at, 0.8)
    self:push((self.at - from):flat():unit() * 5 + vec(0, 1.5, 0))
    self.player:shake(0.5)
    self.player:flash("red", 0.28)
    self.player:rumble(0.7, 0.18)
    if health <= 0 then fall() end
end
local falls = 0
function fall()
    fallen = true
    falls += 1
    local this = falls
    self.speed = 0
    look.clip = "fallen"
    self:join("usable")
    self.hint = "HELP UP"
    sound.play("lose", nil, 0.6)
    screen.say(self.player.name .. " HAS FALLEN", "#ff8a7a")
    after(4, function()
        if not fallen or falls ~= this then return end
        -- Nobody came: awake at the nearest flame, a few coins lighter.
        local lost = book.data.gold // 10
        book.earn(-lost, 0)
        local flames = world.all("flames")
        table.sort(flames, function(a, b) return self:far(a) < self:far(b) end)
        if flames[1] then self.at = flames[1].at + vec(1.6, 0.4, 1.6) end
        self.velocity = vec(0, 0, 0)
        rise(1)
        self.player:say(if lost > 0 then "THE FLAME CALLS YOU BACK. IT KEEPS " .. lost .. " GOLD" else "THE FLAME CALLS YOU BACK", "#ffc47a")
    end)
end
function rise(share)
    fallen = false
    self:join("usable", false)
    health = book.most_health() * share
    health_share = share
    safe_for = 2
    ready = 0
    look.clip = ""
    fx.ring(self.at, "#ffc47a", 3)
end
--- A friend gives us a hand.
function used(friend)
    if fallen then rise(0.5) end
end

function jumped()
    sound.play("jump", self.at, 0.5)
end
function landed(speed)
    if speed > 6 then
        sound.play("land", self.at, math.min(speed / 20, 1))
        fx.puff(self.at, "#c8b898", 6, 0.3)
    end
end
function fell()
    self.at = dry + vec(0, 0.5, 0)
    self.velocity = vec(0, 0, 0)
    self.player:say("TOO DEEP", "#8ad0ff")
end
