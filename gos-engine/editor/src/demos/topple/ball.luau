--- A cannonball.
local hit = false
function start() self:remove(9) end
function touch(other, speed)
    if not hit and speed > 4 then
        hit = true
        self:find("Smoke").on = false
        sound.play("hit", self.at, 0.9, 0.6)
        fx.puff(self.at, "#e8d8b0", 10, 0.7)
        screen.shake(math.min(0.6, speed / 40))
    end
end
