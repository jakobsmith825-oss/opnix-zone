--- An eye: circles above and spits light.
life = export("life", 28, "How much it takes.", 1, 5000)
local look = self:find("Look")
local dead = false
local side = pick({ -1, 1 })

local function prey()
    for _, h in world.near(self.at, 80, "players") do
        if not h.fallen then return h end
    end
end
function start()
    every(0.1, function()
        local p = prey()
        if dead or not p then self:stop() return end
        self:look_at(p)
        local to = p.at - self.at
        local way = to:flat():unit()
        local far = to:flat():length()
        local high = p.at.y + 3.4 - self.at.y
        self:walk((way * math.clamp((far - 9) / 4, -1, 1) + vec(-way.z, 0, way.x) * side * 0.6 + vec(0, math.clamp(high, -1, 1), 0)):limit(1))
        if chance(0.01) then side = -side end
    end)
    while not dead do
        wait(random(1.8, 3))
        local p = prey()
        if p and not dead then
            look:tween("glow", 2, 0.35)
            wait(0.4)
            look.glow = 0
            if dead or not p.alive then continue end
            local from = self.at + vec(0, 0.35, 0)
            local way = (p.at + vec(0, 1, 0) - from):unit()
            local b = world.spawn("ball", from + way * 0.8)
            b.velocity = way * 12
            sound.play("click", self.at, 1, 0.6)
        end
    end
end
function hurt(much, at)
    if dead then return end
    life -= much
    look.glow = 1.5
    look:tween("glow", 0, 0.15)
    sound.play("hit", self.at, 0.6, 1.3)
    fx.words(at, tostring(much), "white")
    if life > 0 then return end
    dead = true
    self:join("foes", false)
    world.find("Yard"):down(120)
    fx.blast(self.at + vec(0, 0.3, 0), 1.1, "#6ae0ff")
    sound.play("boom", self.at, 0.6, 1.7)
    self:remove()
end
