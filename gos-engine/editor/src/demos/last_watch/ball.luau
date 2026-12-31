--- What the eyes spit.
function start() self:remove(4) end
function enter(other)
    if other:is("foes") then return end
    if other:is("players") then other:hurt(9, self.at) end
    fx.burst(self.at, "#6ae0ff", 14, 4)
    fx.flash(self.at, "#6ae0ff", 0.5)
    self:remove()
end
