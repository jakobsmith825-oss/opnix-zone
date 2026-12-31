--- Flies to and fro. Jump on it; do not run into it.
local home = self.at
local flat = false

function tick()
    if flat then return end
    local t = world.time() * 0.9 + home.x
    self.at = home + vec(math.sin(t) * 2.2, math.sin(t * 2.3) * 0.25, 0)
    -- (Models look along -z: a quarter to the right is ahead, to the left is back.)
    self:find("Look").turn = vec(0, if math.cos(t) > 0 then -90 else 90, 0)
end
function enter(who)
    if flat then return end
    if who.velocity.y < -1 and who.at.y > self.at.y - 0.35 then
        flat = true
        who.velocity = vec(who.velocity.x, if who.player:held("jump") then 15 else 10, 0)
        who.player:rumble(0.4, 0.1)
        sound.play("hit", self.at)
        fx.burst(self.at, "#6a4a7a", 18, 5)
        self:remove()
    else
        who:ouch(false)
    end
end
