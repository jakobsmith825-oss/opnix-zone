--- (For the test: a bot that aims with sums and shoots until all are down.)
function start()
    local b = game.bot("GUNNER")
    wait(1.5)
    local range = world.all("range")[1]
    while true do
        range.shots = 5
        local idol = world.all("idols")[1]
        if not idol then wait(0.5) continue end
        local c = b.node
        local tilt = c:find("Tilt")
        -- Turn to it.
        for i = 1, 240 do
            if not idol.alive then break end
            local to = idol.at - c.at
            local want = math.deg(math.atan2(-to.x, -to.z))
            local off = want - c.own_turn.y
            b:push(vec(math.clamp(-off / 4, -1, 1), 0, math.clamp((tilt.own_turn.x - 16) / 4, -1, 1)))
            if math.abs(off) < 0.4 and math.abs(tilt.own_turn.x - 16) < 0.6 then break end
            wait()
        end
        b:push(vec())
        b:press("fire", true)
        local need = 0
        for i = 1, 90 do
            wait()
            if not idol.alive then break end
            local from = tilt:out(vec(0, 0, -1.7))
            local v = tilt.ahead * lerp(9, 27, c.force)
            local far = (idol.at - from):flat():length()
            local t = far / v:flat():length()
            if from.y + v.y * t - 7 * t * t > idol.at.y - 0.2 then break end
        end
        b:press("fire", false)
        wait(2.2)
    end
end
