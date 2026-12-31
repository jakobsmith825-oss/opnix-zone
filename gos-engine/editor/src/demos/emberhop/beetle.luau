--- Walks to and fro, turns at walls and edges. Jump on it.
local rock = world.find("Rock")
local look = self:find("Look")
local side = -1
local flat = false

function start()
    self:find("Bite"):on("enter", function(who)
        if flat or who.out then return end
        if who.velocity.y < -1 and who.at.y > self.at.y + 0.3 then
            flat = true
            who.velocity = vec(who.velocity.x, if who.player:held("jump") then 15 else 10, 0)
            who.player:rumble(0.4, 0.1)
            self:stop()
            look.clip = "flat"
            sound.play("hit", self.at)
            fx.burst(self.at + vec(0, 0.4, 0), "#8a5ae0", 14, 4)
            self:remove(0.5)
        else
            who:burn()
        end
    end)
end
function tick()
    if flat then return end
    local before = self.at + vec(side * 0.6, 0.3, 0)
    if self.grounded and (rock:tile(rock:cell(before)) or not rock:tile(rock:cell(before - vec(0, 1, 0)))) then side = -side end
    look.flip = side < 0
    self:walk(vec(side, 0, 0))
end
