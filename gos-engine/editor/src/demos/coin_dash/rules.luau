--- Counts the time and the coins, and says when somebody has reached the flag.
clock = "0:00"
left = 0
local done = false

function tick(dt)
    left = #world.all("coins")
    if not done then
        clock = string.format("%d:%02d", world.time() // 60, world.time() % 60)
    end
end

self:find("Goal"):on("enter", function(who)
    if done then return end
    done = true
    sound.play("win")
    -- (Whoever it was may be gone before this is over.)
    local at = who.at
    fx.ring(at, "gold", 6)
    for i = 1, 5 do
        fx.burst(at + vec(random(-2, 2), random(1, 4), random(-2, 2)), pick({ "gold", "#ff5ab0", "#6ad8ff" }), 40, 8)
        wait(0.15)
    end
    local best = save.get("best", 9999)
    if world.time() < best then
        save.set("best", world.time())
    end
    game.win(if left == 0 then "EVERY SINGLE COIN!" else "MADE IT! " .. left .. " COINS LEFT")
end)
