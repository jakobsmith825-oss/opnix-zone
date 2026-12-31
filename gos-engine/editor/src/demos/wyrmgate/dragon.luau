--- The dragon. It has one walk, one bite and one beat of its wings; where it looks, how its jaw
--- opens and how its tail lashes is worked out here, while it does those.
life = export("life", 160, "How much it takes.", 1, 5000)
local out = export("out", vec(0, 0, -6), "Where it goes when it wakes.")
local look = self:find("Look")
local ember = self:find("Ember")
local full = life

awake = false
local dead, busy = false, false
local jaw, lash = 0, 6

local function prey()
    for _, h in world.near(self.at, 60, "players") do
        if not h.fallen then return h end
    end
end

--- Asleep: the head lies on the ground, the wings are folded.
local function lie_down()
    look:bend("neck", vec(-78, 24, 0))
    look:bend("head", vec(48, 0, 0))
end
--- At the desk it sleeps too.
function preview() lie_down() end

function start()
    lie_down()
    look:on("cue", function(name, clip)
        if name == "step" then
            sound.play("land", self.at, 0.7, 0.6)
            screen.shake(0.12)
        elseif name == "flap" then
            sound.play("swing", self.at, 1, 0.5)
            fx.puff(self.at, "#8a8278", 8, 0.5)
        elseif name == "hit" then
            local at = look:limb_at("head")
            for _, h in world.near(at, 3, "players") do h:hurt(16, self.at) end
        end
    end)
end

--- Breathes fire at somebody: the jaw is open for as long as it lasts.
local function breathe(p)
    ember:tween("power", 700, 0.5)
    jaw = 34
    sound.play("roar", self.at, 0.5, 1.4)
    wait(0.6)
    for i = 1, 9 do
        if dead or not p.alive then break end
        local mouth = look:limb_at("head")
        local way = (p.at + vec(0, 0.7, 0) - mouth):unit()
        local f = world.spawn("flame", mouth + way * 0.4)
        f.velocity = (way + vec(random(-0.1, 0.1), random(-0.04, 0.06), random(-0.1, 0.1))) * 13
        f:look_at(p, true)
        sound.play("fire", mouth, 0.5, random(0.9, 1.2))
        wait(0.11)
    end
    jaw = 0
    ember:tween("power", 0, 0.5)
end
--- Up, and down again on the court: whoever stands there is thrown over.
local function leap()
    look.clip = "fly"
    self:push(vec(0, 14, 0))
    wait(0.3)
    repeat wait(0.05) until self.grounded or dead
    look.clip = ""
    if dead then return end
    sound.play("boom", self.at)
    screen.shake(1)
    fx.ring(self.at, "#ff9a48", 9)
    fx.puff(self.at, "#8a8278", 30, 0.9)
    for _, h in world.near(self.at, 8, "players") do
        if h.grounded then h:hurt(20, self.at) end
    end
end

function wake()
    awake = true
    look:bend("neck")
    look:bend("head")
    wait(0.5)
    jaw, lash = 38, 22
    sound.play("roar", self.at, 1.2, 0.8)
    screen.shake(0.9)
    look:play("fly", "wing_right")
    look:play("fly", "wing_left")
    wait(1.5)
    look:halt("fly")
    jaw = 0
    -- Out into the court first: there is no room for it in there.
    self:go(out)
    for i = 1, 50 do
        if dead or (self.at - out):flat():length() < 1.5 then break end
        wait(0.1)
    end
    while not dead do
        local p = prey()
        if not p then
            self:stop()
            wait(0.3)
            continue
        end
        local far = (p.at - self.at):flat():length()
        if far < 4.4 then
            self:stop()
            self:look_at(p)
            look:play("attack")
            wait(1.2)
        elseif life < full * 0.6 and chance(0.02) then
            self:stop()
            leap()
            wait(0.6)
        elseif far < 15 and chance(0.02) then
            self:stop()
            self:look_at(p)
            breathe(p)
            wait(0.5)
        else
            self:go(p.at)
            wait(0.1)
        end
    end
end

function tick(dt)
    if dead then return end
    -- Neck and head follow whoever is nearest; the tail lashes, more when it is awake.
    look:bend("tail", vec(0, math.sin(world.time() * if awake then 4 else 1) * lash, 0))
    look:bend("jaw", vec(-jaw, 0, 0))
    if not awake then return end
    local p = prey()
    if p then
        look:aim("neck", p.at + vec(0, 3.4, 0))
        look:aim("head", p.at + vec(0, 1, 0))
    end
end

function hurt(much, at)
    if dead or not awake then return end
    life -= much
    world.find("Court").wyrm = math.max(0, life / full * 100)
    sound.play("hit", at, 1, random(0.8, 1.1))
    fx.burst(at, "#9affc0", 14, 5)
    fx.words(at + vec(0, 0.6, 0), tostring(much), "white")
    look.glow = 0.8
    look:tween("glow", 0, 0.15)
    look:play("hurt", "neck")
    if life > 0 then return end
    dead = true
    self:join("foes", false)
    self:stop()
    look.clip = ""
    look:aim("neck")
    look:aim("head")
    look:bend("neck", vec(-60, 20, 0))
    look:bend("jaw", vec(-26, 0, 0))
    look:bend("wing_left", vec(0, 0, 40))
    look:tween("own_turn", vec(0, 0, 68), 1.2, "bounce")
    look:tween("own_at", vec(0, 0.5, 0), 1.2)
    sound.play("roar", self.at, 1, 0.55)
    world.find("Court"):won()
end
