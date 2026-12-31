--- The night: wave after wave, a breath between them, and the morning.
local WAVES = export("waves", 6, "How many there are.", 1, 50)
line, score = "", 0
local over = false

function down(points) score += points end
local function sweep()
    return #world.all("foes")
end
function check()
    if over then return end
    for _, p in players() do
        if p.node and not p.node.fallen then return end
    end
    over = true
    sound.play("lose")
    wait(1.5)
    game.lose(`{score} POINTS`)
end
--- Whoever leaves does not stand any more.
function left()
    wait()
    check()
end
function start()
    line = "LISTEN..."
    wait(3)
    for w = 1, WAVES do
        for _, p in players() do if p.node and p.node.fallen then p.node:rise() end end
        screen.say(`WAVE {w} OF {WAVES}`, "#6ae0ff")
        sound.play("growl", nil, 1)
        sound.heat(0.4 + w / WAVES * 0.6)
        local more = 0.6 + 0.4 * #players()
        local husks, eyes = math.ceil((3 + w * 2) * more), math.floor((w - 1) * 1.2 * more)
        local gates = world.all("gates")
        while husks + eyes > 0 do
            if sweep() < 16 then
                local g = pick(gates)
                if eyes > 0 and (husks == 0 or chance(0.3)) then
                    eyes -= 1
                    world.spawn("eye", vec(g.at.x * 0.9, 3.5, g.at.z * 0.9))
                else
                    husks -= 1
                    local h = world.spawn("husk", vec(g.at.x * 0.93, 0.1, g.at.z * 0.93))
                    h.speed = random(3.2, 3.8 + w * 0.25)
                end
            end
            line = `WAVE {w}   {husks + eyes + sweep()} LEFT`
            wait(random(0.3, 1.1))
        end
        repeat
            line = `WAVE {w}   {sweep()} LEFT`
            wait(0.2)
        until sweep() == 0
        if over then return end
        sound.heat(0.1)
        sound.play("power")
        score += 500
        line = "BREATHE"
        if w < WAVES then wait(5) end
    end
    over = true
    line = "THE SUN IS UP"
    local sky = world.find("Sky")
    sky.look = "dusk"
    sky.sun_height = 8
    sound.play("win")
    wait(2.5)
    if save.best("score", score) then screen.say("A NEW BEST", "gold") end
    game.win(`{score} POINTS`)
end
