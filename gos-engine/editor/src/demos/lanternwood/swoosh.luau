--- The trail of a blade: there, wide, gone.
function start()
    self:tween("scale", vec(1.25, 1, 1.25), 0.13, "out")
    self:remove(0.13)
end
