--- (For the test: a bot that keeps away from the crowd and nobody can hurt.)
function start()
    local b = game.bot("RUNNER")
    wait(0.2)
    while true do
        local t = world.time()
        b.node.health = 100
        b:push(vec(math.cos(t * 0.5), 0, math.sin(t * 0.5)))
        if chance(0.02) then b:press("dash") end
        wait(0.1)
    end
end
