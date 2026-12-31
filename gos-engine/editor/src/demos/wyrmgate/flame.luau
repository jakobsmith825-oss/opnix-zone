--- One lick of fire.
function start() self:remove(1.6) end
function enter(other)
    if other:is("foes") then return end
    if other:is("players") then other:hurt(7, self.at) end
    fx.burst(self.at, "#ff8a3a", 10, 4)
    self:remove()
end
