--- A loose block: is heard when it falls on something.
function touch(other, speed)
    if speed > 2.5 and world.time() > 1.5 then
        sound.play("knock", self.at, math.min(1, speed / 9), random(0.8, 1.2))
        if speed > 6 then fx.puff(self.at, "#d8c8a0", 3, 0.4) end
    end
end
