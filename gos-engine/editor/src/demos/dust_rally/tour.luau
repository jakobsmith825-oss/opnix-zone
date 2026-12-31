--- (For the test: the player's car driven along the road.)
function start()
    local b = game.bot("DRIVER")
    wait(0.2)
    local track = use("track")
    while true do
        local me = b.node
        local to = track.road[(me.spot + 2) % #track.road + 1] - me.at
        local ahead = me.ahead
        local turn = ahead.x * to.z - ahead.z * to.x
        local steer = math.clamp(turn / to:flat():length() * 3, -1, 1)
        b:push(vec(steer, 0, -1))
        b:press("boost", me.fuel > 0.3 and math.abs(steer) < 0.3)
        wait()
    end
end
