--- (For the test: a bot that aims at the nearest and fires.)
function start()
    local b = game.bot("SCOUT")
    wait(0.2)
    while true do
        local me = b.node
        me.health = 100
        local foe = world.near(me.at, 60, "foes")[1]
        if foe then
            b:aim(foe.at + vec(0, if foe.name == "Eye" then 0.35 - 0.7 else 1.1 - 0.7, 0))
            b:press("fire", true)
            b:push(vec(math.sin(world.time() * 0.7), 0, math.cos(world.time() * 0.9)) * 0.7)
        else
            b:press("fire", false)
            b:push(vec())
        end
        wait(0.1)
    end
end
