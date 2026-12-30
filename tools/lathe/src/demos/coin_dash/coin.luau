--- Bobs up and down until somebody takes it.
local base = self.own_at
local phase = random(0, 6)

function tick(dt)
    self.own_at = base + vec(0, math.sin(world.time() * 2.4 + phase) * 0.12, 0)
end

function enter(who)
    who:got()
    sound.play("coin", self.at, 0.8, 1 + (who.coins % 8) * 0.06)
    fx.burst(self.at, "gold", 14, 4)
    fx.flash(self.at, "gold", 0.6)
    self:remove()
end
