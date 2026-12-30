--- The Hollow King. Below half of his life he stops being patient.
local most = export("health", 900, "How much he takes.", 1, 10000)
local book = use("book")
local look = self:find("Look")
health_now = most
life = ""
share = 1
local awake, dead = false, false

--- His room ends at this z: beyond is the door, and whoever stands there has not come to him yet.
local THRESHOLD = 14
local function prey()
    for _, h in world.near(self.at, 40, "players") do
        if not h.fallen and h.at.z < THRESHOLD then return h end
    end
end
local function mark(at, power, wide)
    local m = world.spawn("mark", vec(at.x, 0.06, at.z))
    m.power, m.wide = power, wide
end
local function slam(p)
    self:look_at(p)
    look.clip = "wind"
    mark(p.at, 26, 3.6)
    local way = (p.at - self.at):flat()
    self.velocity = way / 0.9 * 0.95 + vec(0, 9, 0)
    wait(0.9)
    look.clip = "strike"
    screen.shake(0.8)
    fx.ring(self.at + vec(0, 0.2, 0), "#c49aff", 6)
end
local function fan(p)
    look.clip = "wind"
    wait(0.5)
    look.clip = "strike"
    self:look_at(p)
    for i = -3, 3 do
        local a = i * 0.24
        local d = self.ahead
        local way = vec(d.x * math.cos(a) - d.z * math.sin(a), 0, d.x * math.sin(a) + d.z * math.cos(a))
        local s = world.spawn("soul", self.at + vec(0, 1.1, 0) + way * 1.4)
        s.power, s.prey = 14, "players"
        s.velocity = way * 9
    end
    sound.play("storm", self.at, 0.7)
end
local function rain()
    look.clip = "cast"
    sound.play("roar", self.at, 0.8)
    for i = 1, if share < 0.5 then 9 else 5 do
        local p = prey()
        if not p then return end
        mark(p.at + p.velocity:flat() * random(0, 0.6) + vec(random(-1.5, 1.5), 0, random(-1.5, 1.5)), 20, 2.4)
        wait(0.28)
    end
end
local function call()
    if #world.near(self.at, 30, "foes") > 3 then return end
    look.clip = "cast"
    sound.play("roar", self.at)
    for i = 1, 2 do
        local at = self.at + vec(random(-6, 6), 0.3, random(-5, 5))
        fx.bolt(at + vec(0, 5, 0), at, "#c49aff")
        world.spawn("bones", at)
    end
end

function start()
    world.find("Boss bar").hidden = true
    -- (Slain, or slain and told of.)
    if book.data.quests.king == true or book.data.quests.king == 1 then
        self:remove()
        return
    end
    repeat
        wait(0.3)
        local first = prey()
    until first and self:far(first) < 11
    awake = true
    world.find("Boss bar").hidden = false
    sound.song("king")
    sound.heat(1)
    sound.play("roar", self.at)
    screen.say("THE HOLLOW KING", "#c49aff")
    screen.shake(1)
    wait(1.4)
    local turn = 0
    while not dead do
        local p = prey()
        if not p then
            self:stop()
            wait(1)
            continue
        end
        turn += 1
        if turn % 5 == 0 then call()
        elseif turn % 3 == 0 then rain()
        elseif self:far(p) > 6 then pick({ slam, fan })(p)
        else pick({ slam, fan, rain })(p) end
        wait(0.4)
        look.clip = ""
        self:go(p.at)
        wait(if share < 0.5 then 0.7 else 1.5)
        self:stop()
    end
end

function hurt(much, from, who, crit)
    if dead or not awake then return end
    much = math.ceil(much)
    health_now -= much
    share = math.max(0, health_now / most)
    world.find("Boss bar").share = share
    fx.words(self.at + vec(random(-0.6, 0.6), 3.2, 0), tostring(much) .. (if crit then "!" else ""), if crit then "#ffd23c" else "white")
    fx.burst(self.at + vec(0, 1.8, 0), "#c49aff", 16, 6)
    sound.play(if crit then "crit" else "hit", self.at)
    look.glow = 1.2
    look:tween("glow", 0, 0.2)
    if health_now <= 0 then fall() end
end
function chill(seconds)
    look.color = color("#9ad0ff")
    after(seconds, function() look.color = color("white") end)
end
function fall()
    dead = true
    self:stop()
    self:join("foes", false)
    for _, f in world.all("foes") do f:hurt(9999, self.at) end
    look.clip = "fallen"
    world.pace(0.35)
    sound.play("roar", nil, 0.9, 0.7)
    for i = 1, 6 do
        fx.blast(self.at + vec(random(-1, 1), random(0.5, 2.5), random(-1, 1)), 1.6, "#c49aff")
        wait(0.16)
    end
    world.pace(1)
    world.find("Boss bar").hidden = true
    sound.song("crypt")
    sound.play("win")
    book.happened("slay", "king")
    book.earn(120, 100)
    screen.say("BRING THE FLAME BACK TO MARN", "gold")
    world.spawn("flame_free", self.at + vec(0, 1, 0))
    self:remove()
end
