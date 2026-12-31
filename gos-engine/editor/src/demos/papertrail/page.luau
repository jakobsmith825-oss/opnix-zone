--- A page of the book.
local home = self.at
function tick()
    self.at = home + vec(0, math.sin(world.time() * 2 + home.x) * 0.12, 0)
end
function enter(who)
    world.find("Trail"):take()
    fx.burst(self.at, "#fff2c8", 10, 3)
    self:remove()
end
