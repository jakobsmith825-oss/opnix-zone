--- A way into another scene. A place called "From ..." is where one comes out.
local to = export("to", "crypt", "Where it leads.", "scene")
local from = export("from", "vale", "The name of this side.")
local quest = export("quest", "", "Closed until this quest has begun.")

function enter(who)
    local book = use("book")
    if quest ~= "" and book.data.quests[quest] == nil then
        who.player:say("THE STONES DO NOT MOVE. NOT YET", "#b0b8d0")
        sound.play("no", self.at)
        return
    end
    book.data.came = from
    book.keep()
    sound.play("door")
    screen.flash("black", 1)
    world.go(to)
end
