--- Throws whoever steps on it high up.
local power = export("power", 17, "How fast it throws, in metres a second.", 1, 60)

self:find("Pad"):on("enter", function(who)
    who.velocity = vec(who.velocity.x, power, who.velocity.z)
    sound.play("boing", self.at)
    fx.ring(self.at + vec(0, 0.7, 0), "#ff5ab0", 2.2)
    local look = self:find("Look")
    look.scale = vec(1.2, 0.5, 1.2)
    look:tween("scale", vec(1, 1, 1), 0.5, "bounce")
end)
