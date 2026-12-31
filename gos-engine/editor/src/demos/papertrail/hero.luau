--- The hero of paper: runs, jumps, and is blown back to where they last stood when they fall.
safe = self.at
hurt = false
local trail = world.find("Trail")

function tick(dt)
    if hurt then return end
    local v = self.velocity
    -- Letting go early cuts the jump short.
    if v.y > 5 and not self.player:held("jump") then self.velocity = vec(v.x, v.y - 60 * dt, 0) end
    if self.grounded and self.at.y > 2.5 then safe = self.at - vec(self.ahead.x * 1.5, 0, 0) end
    if self.at.y < -2 then ouch(true) end
end
function jumped()
    sound.play("jump", self.at, 0.5)
    fx.puff(self.at, "#fff2d8", 5, 0.2)
end
function landed(speed)
    if speed > 9 then
        sound.play("land", self.at, 0.4)
        fx.puff(self.at, "#fff2d8", 6, 0.25)
    end
end
function fell() ouch(true) end

--- Something hurt; `back` takes them to where they last stood.
function ouch(back)
    if hurt then return end
    hurt = true
    trail.hearts = math.max(0, trail.hearts - 1)
    self:play("hurt")
    sound.play("hurt", self.at)
    fx.burst(self.at + vec(0, 0.8, 0), "#fff2d8", 16, 4)
    self.player:rumble(0.6, 0.2)
    self.player:shake(0.4)
    if back then
        self:stop()
        self.at = safe + vec(0, 0.3, 0)
        self.velocity = vec()
    else
        self.velocity = vec(-self.ahead.x * 6, 8, 0)
    end
    if trail.hearts == 0 then
        screen.say("TAKE A BREATH", "#ff8a7a")
        trail.hearts = 3
    end
    wait(0.8)
    hurt = false
end
