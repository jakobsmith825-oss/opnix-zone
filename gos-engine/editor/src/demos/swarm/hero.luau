--- Walks and dashes; the lamp shoots by itself at whoever is nearest.
health = 100
growth = 0
safe = 0
fallen = false
local ready = 0

function tick(dt)
    ready -= dt
    safe -= dt
    if fallen then return end
    if self.player:hit("dash") and ready <= 0 then
        ready = 1.4
        safe = 0.45
        local way = self.player.way
        self:push((if way:length() > 0.1 then way:unit() else self.ahead) * 19)
        sound.play("dash", self.at)
        fx.ring(self.at + vec(0, 0.2, 0), "#ffd8a0", 2)
        self.player:rumble(0.4, 0.12)
    end
end
function hurt(much)
    if safe > 0 or fallen then return end
    safe = 0.35
    health -= much
    sound.play("hurt", self.at, 0.7)
    self.player:shake(0.6)
    self.player:rumble(0.6, 0.15)
    self.player:flash("red", 0.3)
    if health <= 0 then
        fallen = true
        self:find("Robot").pose = "sit"
        self:find("Light"):tween("power", 60, 0.6)
        self:stop()
        self.speed = 0
        fx.blast(self.at + vec(0, 1, 0), 1.4, "#ffd8a0")
        world.find("Night"):check()
    end
end
