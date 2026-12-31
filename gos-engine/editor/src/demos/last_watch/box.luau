--- Bandages. They are there again after a while.
function enter(who)
    if self:find("Look").hidden or who.fallen or who.health >= 100 then return end
    who.health = 100
    sound.play("power", self.at)
    fx.ring(self.at, "#ff5a6a", 2)
    self:find("Look").hidden = true
    self:find("Glow").hidden = true
    wait(20)
    self:find("Look").hidden = false
    self:find("Glow").hidden = false
end
