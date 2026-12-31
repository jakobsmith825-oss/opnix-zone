--- The court: counts the fires, lifts the gate, wakes the dragon, and knows who won.
line, wyrm = "THREE LEVERS OPEN THE GATE", 100
local burning, over = 0, false

function lit()
    burning += 1
    screen.shake(0.4)
    if burning < 3 then
        line = `{3 - burning} MORE`
        return
    end
    line = "THE GATE!"
    sound.heat(0.7)
    local gate = world.find("Gate")
    gate:tween("own_at", gate.own_at + vec(0, 4.1, 0), 2.6, "in")
    for i = 1, 9 do
        sound.play("chain", gate.at, 1, 0.6)
        wait(0.28)
    end
    self:find("Wyrm").hidden = false
    line = "IT IS AWAKE"
    world.find("Dragon"):wake()
end
function check()
    if over then return end
    for _, p in players() do
        if p.node and not p.node.fallen then
            wait(6)
            for _, q in players() do if q.node and q.node.fallen then q.node:rise() end end
            return
        end
    end
    over = true
    sound.play("lose")
    wait(2)
    game.lose("THE DRAGON KEEPS THE COURT")
end
function won()
    if over then return end
    over = true
    line = "IT IS DONE"
    sound.heat(0.1)
    sound.play("win")
    wait(1)
    for _, p in players() do
        if p.node then p.node:find("Look").clip = "dance" end
    end
    wait(3.5)
    game.win("THE COURT IS YOURS")
end
