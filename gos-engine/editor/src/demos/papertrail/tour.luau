--- (For the test: a bot that runs to the right and jumps over whatever is there.)
function start()
    local b = game.bot("SCRAP")
    world.find("Main menu").open = false
    wait(0.2)
    local rock = world.find("Ground")
    local held = 0
    local best, since = 0, 0
    while true do
        local me = b.node
        world.find("Talk").open = false
        local at = me.at
        local function tile(x, y) return rock:tile(rock:cell(at + vec(x, y, 0))) end
        local danger = tile(1.1, 0.4) or tile(1.1, 1.4) or not tile(1.0, -0.5)
        for _, s in world.all("crows") do
            local d = s.at - at
            if d.x > 0 and d.x < 2.6 and math.abs(d.y) < 1.6 then danger = true end
        end
        local hit = world.ray(at + vec(0.45, 0.4, 0), vec(1, -0.05, 0), 1.2)
        if hit then danger = true end
        -- Up to a page that hangs above.
        for _, page in world.all("pages") do
            local d = page.at - at
            if d.y > 1 and d.y < 4 and d.x > 0 and d.x < 1.8 then danger = true end
        end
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
