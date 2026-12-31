--- An idol: out when it lies on the sand, or on its side.
local first = nil
function start()
    wait(1)
    first = self.at
    while true do
        wait(0.2)
        local upright = self:out(vec(0, 1, 0)).y - self.at.y
        if upright < 0.45 or self.at.y < first.y - 0.8 or self.at.y < -1 then break end
    end
    self:join("idols", false)
    sound.play("hit", self.at, 1, 1.5)
    fx.burst(self.at, "gold", 26, 6)
    fx.words(self.at + vec(0, 1, 0), "DOWN", "gold")
    world.all("range")[1]:fell_one()
    self:remove(0.4)
end
