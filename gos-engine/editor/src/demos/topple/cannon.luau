--- A cannon. Left and right turn it, up and down tilt it; hold, and let go.
local WEAK, STRONG = export("weak", 9, "Metres a second of the weakest shot.", 1, 60), export("strong", 27, "And of the strongest.", 1, 80)
local tilt = self:find("Tilt")
local range = world.all("range")[1]
local across, up = 0, 18
local still = self.at
force = 0
local holds = false

local function mouth() return tilt:out(vec(0, 0, -1.7)) end
local function speed() return tilt.ahead * lerp(WEAK, STRONG, force) end

function tick(dt)
    local me = self.player
    across = math.clamp(across - me.step.x * 34 * dt, -38, 38)
    up = math.clamp(up - me.step.z * 30 * dt, 2, 62)
    self.own_turn = vec(0, across, 0)
    tilt.own_turn = vec(up, 0, 0)
    if range.shots > 0 and me:held("fire") then
        holds = true
        force = math.min(1, force + dt * 0.8)
    elseif holds and range.shots <= 0 then
        -- Somebody else had the last one.
        holds, force = false, 0
    elseif holds then
        holds = false
        local ball = world.spawn("ball", mouth())
        ball.velocity = speed()
        range:shot()
        sound.play("boom", mouth(), 0.9)
        fx.blast(mouth(), 1.1, "#ffb060")
        me:shake(0.8)
        me:rumble(0.8, 0.2)
        tilt.own_at = vec(0, 0.92, 0.6)
        tilt:tween("own_at", vec(0, 0.92, 0), 0.5, "out")
        force = 0
    end
    if me:hit("again") then world.again() end
    -- Where it would go: the same sums the ball does.
    local at, v = mouth(), speed()
    for i = 1, 14 do
        local t = i * 0.11
        self:find("Dot " .. i).at = at + v * t - vec(0, 7 * t * t, 0)
        self:find("Dot " .. i).hidden = not holds
    end
end
