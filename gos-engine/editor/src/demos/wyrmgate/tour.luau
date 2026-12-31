--- (For the test: a bot that pulls every lever and then fights.)
function start()
    local b = game.bot("SCOUT")
    wait(0.3)
    local function go(to, near)
        for i = 1, 400 do
            local way = (to - b.node.at):flat()
            if way:length() < near then break end
            b:push(way:unit())
            wait(0.05)
        end
        b:push(vec())
    end
    for i = 1, 3 do
        local l = world.find(`Lever {i}`)
        go(l:out(vec(0, 0, -5)), 1)
        go(l:out(vec(0, 0, -1.2)), 0.6)
        b:press("use", true)
        wait(2)
        b:press("use", false)
        assert(l.done, "pulled")
    end
    go(vec(0, 0, 4), 1)
    while true do
        local me = b.node
        me.health = 100
        local foe = world.near(me.at, 60, "foes")[1]
        if foe and foe.awake then
            local way = (foe.at - me.at):flat()
            b:push(if way:length() > 2.4 then way:unit() else way:unit() * 0.05)
            b:press("strike", true)
            wait(0.05)
            b:press("strike", false)
        end
        wait(0.1)
    end
end
