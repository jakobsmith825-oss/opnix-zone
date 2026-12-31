--- A lever: whoever holds it pulls it down, and then its fire burns.
local seconds = export("seconds", 1.1, "How long it has to be pulled.", 0.1, 10)
local UP, DOWN = 14, -26
local look = self:find("Look")

done = false
local far = 0
local clicks = 0

function start() look:bend("handle", vec(UP, 0, 0)) end
--- Where its knob is now, for the hand that holds it.
function knob() return look:limb_at("handle") end

function pulled(dt)
    if done then return end
    far = math.min(1, far + dt / seconds)
    look:bend("handle", vec(math.lerp(UP, DOWN, far), 0, 0))
    if far * 7 > clicks then
        clicks += 1
        sound.play("chain", self.at, 0.7, 0.9 + far * 0.3)
    end
    if far < 1 then return end
    done = true
    self:find("Fire").on = true
    self:find("Light"):tween("power", 620, 0.8, "bounce")
    sound.play("fire", self.at, 1, 0.8)
    fx.burst(self:find("Fire").at, "#ff9a48", 30, 5)
    world.find("Court"):lit()
end
