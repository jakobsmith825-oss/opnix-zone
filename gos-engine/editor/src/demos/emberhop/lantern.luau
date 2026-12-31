--- Lights up when somebody comes by. That is where they come back.
local lit = false
function enter(who)
    who.safe = self.at + vec(0, 0.1, 0)
    if lit then return end
    lit = true
    self:find("Look").clip = "lit"
    self:find("Look").glow = 1.5
    self:find("Light"):tween("power", 700, 0.5)
    sound.play("power", self.at, 0.7)
    fx.ring(self.at + vec(0, 1, 0), "#ffd080", 3)
end
