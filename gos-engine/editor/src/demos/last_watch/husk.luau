--- A husk: runs at whoever is nearest and claws.
life = export("life", 40, "How much it takes.", 1, 5000)
local hits = export("hits", 12, "How much it hurts.", 0, 100)
local look = self:find("Look")
local dead = false

local function prey()
    for _, h in world.near(self.at, 80, "players") do
        if not h.fallen then return h end
    end
end
function start()
    wait(random(0, 0.4))
    while not dead do
        local p = prey()
        if not p then self:stop() wait(0.5) continue end
        if self:far(p) < 1.6 then
            self:stop()
            self:look_at(p)
            look.clip = "claw"
            wait(0.24)
            if dead then return end
            if p.alive and self:far(p) < 2 then p:hurt(hits, self.at) end
            wait(0.4)
            look.clip = "run"
        else
            self:go(p.at)
            wait(if self:far(p) > 8 then 0.5 else 0.2)
        end
        if chance(0.02) then sound.play("growl", self.at, 0.6, random(0.8, 1.2)) end
    end
end
function hurt(much, at, head)
    if dead then return end
    life -= much
    look.glow = 1.5
    look:tween("glow", 0, 0.15)
    sound.play("hit", self.at, 0.6, if head then 1.5 else 1)
    fx.words(at, tostring(much), if head then "#ffd23c" else "white")
    if life > 0 then return end
    dead = true
    self:join("foes", false)
    world.find("Yard"):down(if head then 150 else 100)
    fx.blast(self.at + vec(0, 1, 0), 0.9, "#ff7a3a")
    sound.play("boom", self.at, 0.5, 1.4)
    self:remove()
end
