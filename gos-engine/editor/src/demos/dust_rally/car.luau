--- A car: a player drives it, or it drives itself along the road.
local driver = export("driver", "player", "Who drives: `player` or `engine`.")
local track = use("track")
local look = self:find("Look")
local dust = self:find("Dust")
local usual = self.speed

place, lap, laps, fuel, shown_speed, tip = "", 1, 3, 1, 0, ""
skill = 1
along, spot = 0, 1
done = false
local far, said, wrong = 0, 0, 0
local boosting, side = false, random(-2, 2)

function start()
    spot = 1
    for i = 1, #track.road do
        if (track.road[i] - self.at):flat():length() < (track.road[spot] - self.at):flat():length() then spot = i end
    end
    along = if spot > #track.road / 2 then spot - #track.road else spot
    if self.player then look.color = self.player.color end
end
function tick(dt)
    local race = world.find("Rally")
    laps = race.laps
    local last = spot
    spot, far = track.near(self.at, last)
    local gone = (spot - last + #track.road / 2) % #track.road - #track.road / 2
    along += gone
    lap = math.clamp(math.floor(along / #track.road) + 1, 1, laps)
    local v = self.velocity:flat():length()
    look.pace = v / 5
    local off = far > track.wide * 0.6
    dust.on = v > 6 and self.grounded
    if not race.going then
        self.speed = 0
        self:stop()
        return
    end
    if driver == "player" and not done then
        boosting = self.player:held("boost") and fuel > 0.02 and v > 3
        fuel = math.clamp(fuel + (if boosting then -0.42 else 0.10) * dt, 0, 1)
        if self.player:hit("boost") and boosting then
            sound.play("boost", self.at)
            self.player:shake(0.3)
        end
        if boosting then self.player:rumble(0.25, 0.1) end
        self:find("Flame").on = boosting
        -- The sand beside the road holds the wheels.
        self.speed = usual * (if boosting then 1.5 else 1) * (if off then 0.55 else 1)
        shown_speed = math.floor(v * 7)
        said -= dt
        if v > 1 and said <= 0 then
            said = 0.14
            sound.play("motor", self.at, 0.28, 0.7 + v / 22)
        end
        local ahead = track.road[spot % #track.road + 1] - track.road[spot]
        wrong = if self.velocity:dot(ahead:unit()) < -3 then wrong + dt else 0
        tip = if wrong > 1 then "THE OTHER WAY" elseif far > 22 then "[back] BACK ON THE ROAD" else ""
        if self.player:hit("back") or self.at.y < -20 then
            self.at = track.road[spot] + vec(0, 1, 0)
            self.velocity = vec()
        end
        look.own_turn = vec(0, 0, lerp(look.own_turn.z, -self.player.step.x * math.min(v, 20) * 0.4, 0.15))
    else
        -- To a place some way ahead, on its own side of the road.
        local n = track.road[(spot + 2) % #track.road + 1]
        local after = track.road[(spot + 3) % #track.road + 1]
        local across = (after - n):unit():cross(vec(0, 1, 0))
        local to = n + across * side
        for _, other in world.near(self.at, 5, "cars") do
            if other ~= self and (other.at - self.at):dot(self.ahead) > 0 then to += (self.at - other.at):flat():unit() * 2 end
        end
        -- Slower where it bends.
        local bend = self.ahead:dot((to - self.at):flat():unit())
        self.speed = usual * skill * math.clamp(bend, 0.55, 1) * (if off then 0.7 else 1)
        self:walk((to - self.at):flat():unit())
        if chance(0.004) then side = random(-2.6, 2.6) end
    end
end
function touch(other)
    if self.player and other:is("cars") and chance(0.2) then
        sound.play("hit", self.at, 0.5)
        fx.burst(self.at + vec(0, 0.8, 0), "gold", 6, 4)
        self.player:rumble(0.5, 0.1)
    end
end
