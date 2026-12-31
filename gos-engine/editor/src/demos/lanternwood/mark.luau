--- A circle on the ground that says where something will come down.
local after_ = export("wait_for", 0.9, "Seconds one has to get away.", 0.1, 5)
power, wide = 18, 3

function start()
    wait()
    local look = self:find("Look")
    look.scale = vec(0.1, 1, 0.1)
    look:tween("scale", vec(wide, 1, wide), after_, "straight")
    wait(after_)
    fx.blast(self.at + vec(0, 0.4, 0), wide * 0.6, "#a06aff")
    sound.play("boom", self.at)
    for _, h in world.near(self.at, wide, "players") do h:hurt(power, self.at) end
    self:remove()
end
