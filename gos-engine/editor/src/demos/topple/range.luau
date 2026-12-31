--- Counts shots and idols, and says when it is over.
local ALL = export("all", 5, "How many shots there are for each player.", 1, 50)
local order = { "arch", "tower", "castle" }
shots, idols = ALL, #world.all("idols")
local over = false

function start()
    -- (Everybody has to have come in first.)
    wait()
    shots = ALL * math.max(1, #players())
end
function fell_one()
    idols = #world.all("idols")
    if idols > 0 or over then return end
    over = true
    sound.play("win")
    screen.say(`ALL DOWN WITH {shots} SHOTS TO SPARE`, "gold")
    wait(2.2)
    local next = order[(table.find(order, self.scene) or 3) + 1]
    if next then world.go(next) else game.win("NOT ONE STANDS") end
end
function shot()
    shots -= 1
    if shots > 0 then return end
    wait(7)
    if over then return end
    over = true
    sound.play("lose")
    game.lose(`{idols} STILL STAND`)
end
