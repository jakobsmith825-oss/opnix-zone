--- An ember to pick up.
function enter(who)
    world.find("Rock").parent:take()
    fx.burst(self.at, "#ffb040", 8, 3)
    self:remove()
end
