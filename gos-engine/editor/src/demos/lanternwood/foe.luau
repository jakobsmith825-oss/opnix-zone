--- Every enemy but the last: wanders about its home, sees somebody, comes for them. How is a
--- matter of the numbers in the inspector.
local title = export("title", "MUDLING", "What it is called.")
local breed = export("breed", "mudling", "What quests call it.")
local most = export("health", 30, "How much it takes.", 1, 5000)
local hits = export("hits", 6, "How much it hurts.", 0, 500)
local way = export("way", "fight", "How it fights: `fight` close by, `leap` at somebody, `shoot` from afar.")
local sees = export("sees", 9, "How far it sees, in metres.", 0, 60)
local reach = export("reach", 1.7, "How near it must be to hit, in metres.", 0.5, 20)
local rest = export("rest", 0.9, "Seconds between two hits.", 0.1, 10)
local xp = export("xp", 12, "What it teaches.", 0, 1000)
local gold = export("gold", 4, "About how much gold it leaves.", 0, 500)
local ink = export("ink", "#8a6a40", "The color of what flies off it.")
local missile = export("missile", "arrow", "What it shoots.", "scene")

life = ""
health_now = most
local quick = self.speed
local home = self.at
local prey = nil
local look = self:find("Look")
local dead = false

local function find()
    local far = if health_now < most then sees * 2 else sees
    for _, h in world.near(self.at, far, "players") do
        if not h.fallen then return h end
    end
end

local function bite()
    self:stop()
    self:look_at(prey)
    -- It draws back first: that is the moment to roll.
    look.clip = "wind"
    wait(0.38)
    if dead then return end
    look.clip = "strike"
    sound.play("swing", self.at, 0.5, 1.3)
    if way == "leap" then self:push(self.ahead * 5 + vec(0, 3, 0)) end
    wait(0.12)
    if dead then return end
    if prey.alive and self:far(prey) < reach + 0.7 then prey:hurt(hits * random(0.8, 1.2), self.at) end
    wait(0.25)
    if dead then return end
    look.clip = ""
    wait(rest * random(0.7, 1.3))
end
local function shoot()
    self:stop()
    self:look_at(prey)
    look.clip = "wind"
    wait(0.5)
    if dead or not prey.alive then return end
    self:look_at(prey)
    look.clip = "strike"
    local from = self:out(vec(0, 1.2, -0.7))
    local s = world.spawn(missile, from)
    s.power, s.prey = hits, "players"
    local to = (prey.at + vec(0, 0.9, 0) + prey.velocity:flat() * 0.25) - from
    s.velocity = to:unit() * 14
    s:look_at(from + to, true)
    sound.play("bow", self.at, 0.6)
    wait(0.3)
    if dead then return end
    look.clip = ""
    wait(rest * random(0.7, 1.3))
end

function start()
    wait(random(0, 0.6))
    while not dead do
        prey = find()
        if not prey then
            if chance(0.4) then
                local a = random(0, 6.28)
                self:go(home + vec(math.cos(a), 0, math.sin(a)) * random(1, 4))
            end
            wait(random(0.8, 2))
        elseif way == "shoot" and self:far(prey) < sees * 0.8 then
            shoot()
            if prey.alive and self:far(prey) < 5 then
                self:walk((self.at - prey.at):flat():unit())
                wait(0.7)
            end
        elseif self:far(prey) < reach then
            bite()
        else
            self:go(prey.at)
            wait(0.3)
        end
    end
end

--- A hit: how hard, from where, by whom, and whether it was an uncommonly good one.
function hurt(much, from, who, crit)
    if dead then return end
    much = math.ceil(much)
    health_now -= much
    fx.words(self.at + vec(0, self.tall + 0.3, 0), tostring(much) .. (if crit then "!" else ""), if crit then "#ffd23c" else "white")
    fx.burst(self.at + vec(0, self.tall * 0.6, 0), ink, if crit then 26 else 14, 5)
    sound.play(if crit then "crit" else "hit", self.at)
    self:push((self.at - from):flat():unit() * 4)
    look.glow = 1.6
    look:tween("glow", 0, 0.2)
    life = title .. "\n" .. string.rep("I", math.ceil(math.max(0, health_now) / most * 12))
    if health_now <= 0 then die() end
end
--- Cold: slower for a while.
function chill(seconds)
    self.speed = quick * 0.35
    look.color = color("#7ac8ff")
    after(seconds, function()
        self.speed = quick
        look.color = color("white")
    end)
end
function die()
    dead = true
    life = ""
    self:stop()
    self:join("foes", false)
    self.ghost = true
    look.clip = "fallen"
    sound.play("die", self.at)
    book_it()
    self:send("slain")
    after(0.7, function()
        fx.puff(self.at + vec(0, 0.4, 0), ink, 14, 0.5)
        self:remove()
    end)
end
function book_it()
    local book = use("book")
    book.earn(0, xp)
    book.happened("slay", breed)
    fx.words(self.at + vec(0, 1.2, 0), xp .. " XP", "#b8a0ff")
    for i = 1, math.min(6, math.ceil(gold / 3)) do
        local c = world.spawn("gold", self.at + vec(0, 0.6, 0))
        c.worth = math.max(1, math.floor(gold / math.min(6, math.ceil(gold / 3)) * random(0.7, 1.3) + 0.5))
        c.velocity = vec(random(-3, 3), random(4, 7), random(-3, 3))
    end
    if chance(0.12) then world.spawn("potion", self.at + vec(0, 0.4, 0)) end
end
function fell()
    self.at = home
end
signal("slain", "It is dead.")
