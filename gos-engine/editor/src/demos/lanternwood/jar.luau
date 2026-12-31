--- Breaks, and there may be something in it.
function start()
    self:join("breaks")
end
function hurt(much, from, who)
    sound.play("break", self.at)
    fx.puff(self.at + vec(0, 0.4, 0), "#b87a50", 12, 0.35)
    fx.burst(self.at + vec(0, 0.4, 0), "#d8905a", 14, 4)
    if chance(0.6) then
        world.spawn("gold", self.at + vec(0, 0.5, 0)).worth = random(3)
    elseif chance(0.2) then
        world.spawn("potion", self.at + vec(0, 0.4, 0))
    end
    self:remove()
end
