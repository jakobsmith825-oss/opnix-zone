--- Lies there, jumps to whoever comes near, and is theirs.
local what = export("what", "gold", "`gold`, or `red` for a potion.")
worth = 1
local book = use("book")
local free = 0.5

function start()
    self:remove(40)
end
function tick(dt)
    free -= dt
    if free > 0 then return end
    local h = world.near(self.at, 3.2, "players")[1]
    if not h or h.fallen then return end
    self.velocity = ((h.at + vec(0, 0.8, 0)) - self.at):unit() * 11
    if self:far(h.at + vec(0, 0.8, 0)) < 0.8 then
        free = 99
        if what == "gold" then
            book.earn(worth, 0)
            sound.play("coin", self.at, 0.6)
        else
            book.data.red += 1
            book.keep()
            book.tell()
            sound.play("pick", self.at)
            h.player:say("A RED POTION", "#ff8a8a")
        end
        self:remove()
    end
end
