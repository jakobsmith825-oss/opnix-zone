--- A moss hog: grazes, wanders, runs when it is hurt. Moss grows on it.
local look = self:find("Look")
local life, scared = 10, 0
local dead = false
function start()
    while not dead do
        if scared > 0 then
            look:play("walk")
            look.pace = 2
            self.speed = 4.2
            self:walk(vec(random(-1, 1), 0, random(-1, 1)):unit())
            wait(random(0.6, 1.2))
            scared -= 1
        elseif chance(0.5) then
            look.clip, look.pace = "walk", 1
            self.speed = 1.3
            self:walk(vec(random(-1, 1), 0, random(-1, 1)):unit())
            wait(random(1, 3))
        else
            self:stop()
            look.clip, look.pace = if chance(0.6) then "graze" else "", 1
            if chance(0.25) then sound.play("grunt", self.at, 0.45, random(0.9, 1.2)) end
            wait(random(2, 5))
        end
    end
end
function tick(dt)
    -- Up a step, and not into the sea.
    if self.velocity:flat():length() < 0.4 and look.clip == "walk" and self.grounded and chance(0.05) then self:jump(1.2) end
    if self.at.y < 0 then self:remove() end
end
function hurt(much, from)
    if dead then return end
    life -= much
    scared = 5
    look.glow = 1
    look:tween("glow", 0, 0.2)
    sound.play("grunt", self.at, 0.8, 1.5)
    self.velocity += (self.at - from):flat():unit() * 5 + vec(0, 3.5, 0)
    if life > 0 then return end
    dead = true
    local isle = world.find("Isle")
    isle:drop("meat", random(2), self.at + vec(0, 0.5, 0))
    isle:drop("moss", random(3), self.at + vec(0, 0.5, 0))
    fx.puff(self.at + vec(0, 0.5, 0), "#a4c280", 10, 0.5)
    self:remove()
end
