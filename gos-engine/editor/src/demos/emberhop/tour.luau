--- (For the test: a bot that runs to the right and jumps over whatever is there.)
function start()
    local b = game.bot("HOPPER")
    wait(0.2)
    local rock = world.find("Rock")
    local held = 0
    local best, since = 0, 0
    while true do
        local me = b.node
        local at = me.at
        local function tile(x, y) return rock:tile(rock:cell(at + vec(x, y, 0))) end
        local danger = tile(1.1, 0.4) or not tile(1.0, -0.5) or tile(1.0, -0.5) == "lava"
        for _, s in world.all("beetles") do
            local d = s.at - at
            if d.x > 0 and d.x < 2.6 and math.abs(d.y) < 1 then danger = true end
        end
        local hit = world.ray(at + vec(0.45, 0.4, 0), vec(1, -0.05, 0), 1.2)
        if hit then danger = true end
        for x = 1, 2 do if world.find("Spikes") then
            for _, s in world.find("Rock").parent:kids() do
                if s.name == "Spikes" and s.at.x - at.x > 0 and s.at.x - at.x < 1.5 and math.abs(s.at.y - at.y) < 1.2 then danger = true end
            end
        end end
        if danger and me.grounded then b:press("jump", true) held = 0.42 end
        held -= 1 / 60
        if held < 0 then b:press("jump", false) end
        if at.x < best - 4 then best = at.x end
        if at.x > best + 0.5 then best, since = at.x, 0 end
        since += 1 / 60
        -- Stuck: a step back, and again.
        b:push(vec(if since > 3 and since < 3.6 then -1 else 1, 0, 0))
        if since > 4 then since = 0 end
        wait()
    end
end
