--- The spark: runs, jumps, stomps, and comes back at the last lantern it lit.
local look = self:find("Look")
local rock = world.find("Rock")
safe = self.at
out = false

function tick(dt)
    if out then return end
    local v = self.velocity
    if math.abs(v.x) > 0.4 then look.flip = v.x < 0 end
    look.clip = if not self.grounded then "air" elseif math.abs(v.x) > 0.6 then "run" else "idle"
    -- Letting go early cuts the jump short.
    if v.y > 5 and not self.player:held("jump") then self.velocity = vec(v.x, v.y - 60 * dt, 0) end
    if rock:tile(rock:cell(self.at + vec(0, 0.15, 0))) == "lava" then run(burn) end
end
function jumped()
    sound.play("jump", self.at, 0.6)
    fx.puff(self.at, "#c8a890", 5, 0.2)
end
function landed(speed)
    if speed > 9 then
        sound.play("land", self.at, 0.5)
        fx.puff(self.at, "#c8a890", 7, 0.25)
    end
end
function fell() burn() end
function burn()
    if out then return end
    out = true
    look.hidden = true
    fx.blast(self.at + vec(0, 0.4, 0), 0.8, "#ff8a2a")
    sound.play("hurt", self.at)
    self.player:shake(0.6)
    self.player:rumble(0.7, 0.2)
    self:stop()
    wait(0.8)
    self.at = safe
    self.velocity = vec()
    look.hidden = false
    out = false
    fx.flash(self.at + vec(0, 0.4, 0), "#ffb060", 0.8)
end
