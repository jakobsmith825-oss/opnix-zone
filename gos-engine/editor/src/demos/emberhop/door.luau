--- The way out: on to the next level, or to the end.
local gone = false
function enter(who)
    if gone then return end
    gone = true
    sound.play("win")
    fx.ring(self.at + vec(0, 1, 0), "gold", 5)
    local cave = world.find("Rock").parent
    screen.say(`{cave.found} OF {cave.all} EMBERS`, "#ffd23c")
    wait(1.4)
    if cave.name == "The deep" then
        game.win("OUT OF THE CAVE")
    else
        world.go("level2")
    end
end
