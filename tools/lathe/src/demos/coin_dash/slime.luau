--- Hops about near its home, and after whoever comes close. Jump on it.
local roams = export("roams", 3, "How far from home it goes, in metres.", 0, 20)
local sees = export("sees", 5, "How far it sees a player, in metres.", 0, 30)

local home = self.at

function start()
    while true do
        local prey = world.near(self.at, sees, "players")[1]
        local to = home + vec(random(-roams, roams), 0, random(-roams, roams))
        if prey and home:far(prey.at) < roams + 2 then
            to = prey.at
        end
        self:walk((to - self.at):flat():limit(1))
        self:jump(0.7)
        wait(0.55)
        self:stop()
        wait(random(0.3, 0.8))
    end
end

function landed(speed)
    fx.puff(self.at, "#58d06a", 3, 0.2)
end

self:find("Bite"):on("enter", function(who)
    if who.velocity.y < -1 and who.at.y > self.at.y + 0.35 then
        who.velocity = vec(who.velocity.x, 9, who.velocity.z)
        sound.play("hit", self.at)
        fx.burst(self.at + vec(0, 0.4, 0), "#58d06a", 40, 6)
        fx.ring(self.at, "#9df0a0", 2.5)
        who.player:rumble(0.6, 0.15)
        self:remove()
    else
        who:hurt(self.at)
    end
end)
