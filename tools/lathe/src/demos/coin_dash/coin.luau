--- Bobs up and down until somebody takes it.
local base = self.y
local phase = random(0, 6)

function tick(dt)
    self.y = base + math.sin(world.time * 2.4 + phase) * 0.12
end

function enter(who)
    who:got()
    sound.play("coin", self.at, 0.8, 1 + (who.coins % 8) * 0.06)
    fx.burst(self.at, "gold", 14, 4)
    fx.flare(self.at, "gold", 120)
    self:remove()
end
