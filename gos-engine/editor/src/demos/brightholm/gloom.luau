--- Those who come out of the dark: they hunt whoever is without light, and light eats them.
local hits = export("hits", 4, "How much a blow of it hurts, in half hearts.", 0, 20)
life = export("life", 20, "How much it takes.", 1, 500)
local leaps = export("leaps", false, "It jumps at one from afar.")
local gives = export("gives", "sunstone", "What it may leave.")
local share = export("share", 0.08, "How often it does.", 0, 1)
local pace = export("pace", 2.9, "Metres a second.", 0, 20)
local burns = export("burns", true, "Light eats it.")
local isle = world.find("Isle")
local ground = isle:find("Ground")
local look = self:find("Look")
local dead, ready, lonely = false, 0, 0

local function prey()
    for _, h in world.near(self.at, 22, "players") do
        if h.here and not h.fallen then return h end
    end
end
--- Goes up in smoke.
function fade()
    if dead then return end
    dead = true
    fx.puff(self.at + vec(0, 0.9, 0), "#352b54", 14, 0.7)
    sound.play("fade", self.at, 0.7)
    self:remove()
end
function start()
    self.speed = pace
    wait(random(0, 0.3))
    while not dead do
        local lamps, open = ground:light(ground:cell(self.at + vec(0, 0.6, 0)))
        if burns and (lamps > 0.62 or open > 0.55 and not isle:dark()) then
            life -= 3
            fx.puff(self.at + vec(0, 1.2, 0), "#6a5a9a", 3, 0.4)
            if life <= 0 then fade() return end
        end
        local p = prey()
        if not p then
            lonely += 1
            self:walk(if chance(0.2) then vec(random(-1, 1), 0, random(-1, 1)) else vec())
            look.clip = if self.name == "Skitter" then (if self.velocity:length() > 0.4 then "walk" else "") else "float"
            if lonely > 60 then dead = true self:remove() return end
            wait(0.5)
            continue
        end
        lonely = 0
        local way = (p.at - self.at):flat()
        local far = self:far(p)
        self:look_at(p)
        -- It does not go where a torch burns, if it can help it.
        local ahead = ground:light(ground:cell(self.at + way:unit() * 1.5 + vec(0, 0.6, 0)))
        if burns and ahead > 0.6 and ahead > lamps then
            self:walk(way:unit():turned(vec(0, pick({ 90, -90, 180 }), 0)))
            wait(0.5)
        elseif far < 1.7 and math.abs(p.at.y - self.at.y) < 1.6 then
            self:stop()
            look:play("claw")
            sound.play(if burns then "hiss" else "click_claw", self.at, 0.6, random(0.9, 1.1))
            wait(0.24)
            if dead then return end
            if p.alive and self:far(p) < 2.2 then p:hurt(hits, self.at) end
            -- (Then it draws back, and one may strike.)
            self:walk(-way:unit() * 0.7)
            wait(if leaps then 0.7 else 0.9)
        else
            if look.clip == "" then look.clip = "walk" end
            self:walk(way:unit())
            if leaps and far < 6 and far > 2.4 and self.grounded and chance(0.35) then
                self:jump(1.3)
                self.velocity += way:unit() * 4
            elseif self.grounded and self.velocity:flat():length() < pace * 0.3 then self:jump(1.25) end
            wait(0.2)
        end
        if chance(0.03) then sound.play(if burns then "whisper" else "click_claw", self.at, 0.5, random(0.8, 1.2)) end
    end
end
function hurt(much, from, hard)
    if dead then return end
    life -= much
    look.glow = 1.6
    look:tween("glow", 0, 0.18)
    sound.play("hit", self.at, 0.7, if hard then 1.3 else 1)
    fx.burst(self.at + vec(0, 1, 0), "#b8a0ff", if hard then 12 else 6, 3)
    self.velocity += (self.at - from):flat():unit() * 7 + vec(0, 3, 0)
    if life > 0 then return end
    if chance(share) then isle:drop(gives, 1, self.at + vec(0, 0.5, 0)) end
    fade()
end
