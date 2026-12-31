--- The rules of the crypt: the three bowls, the ambush, and the door of the king.
local book = use("book")
local ORDER = { "Moon", "Sun", "Star" }
local lit = {}

function start()
    sound.heat(0.35)
    if book.data.quests.king == nil then book.data.quests.king = 0 end
    if book.data.got.bowls then
        for _, name in ORDER do world.find(name):burn(true) end
        self:find("Bowl door"):open()
    end
end
--- Somebody has lit a bowl.
function bowl(name)
    table.insert(lit, name)
    if ORDER[#lit] ~= name then
        wait(0.6)
        for _, n in ORDER do world.find(n):burn(false) end
        lit = {}
        sound.play("roar", nil, 0.5)
        screen.say("THE DEAD DO NOT LIKE THAT ORDER", "#ff9a7a")
        for i = 1, 3 do world.spawn("bones", self:find("Bowl room").at + vec(i * 2 - 4, 0.3, 4)) end
    elseif #lit == #ORDER then
        book.data.got.bowls = true
        book.keep()
        sound.play("win")
        self:find("Bowl door"):open()
    end
end

--- Whether anybody is still on their feet in there.
local function fights()
    -- (As far as its corners.)
    for _, h in world.near(self:find("Ambush").at, 6.5, "players") do
        if not h.fallen then return true end
    end
    return false
end
self:find("Ambush"):on("enter", function()
    if book.data.got.ambush or self:find("Ambush").sprung then return end
    self:find("Ambush").sprung = true
    self:find("Ambush door"):shut()
    screen.say("IT IS A TRAP", "#ff6a5a")
    sound.heat(1)
    for wave = 1, 2 do
        local all = {}
        for i = 1, 2 + wave do
            local at = self:find("Ambush").at + vec(random(-3, 3), 0.3, random(-4, 4))
            fx.ring(at, "#c49aff", 1.5)
            table.insert(all, world.spawn(if wave == 2 and i == 1 then "bones_archer" else "bones", at))
        end
        repeat
            wait(0.4)
            if not fights() then
                -- They have won. It waits for the next who dares.
                for _, f in all do
                    if f.alive then f:remove() end
                end
                sound.heat(0.35)
                self:find("Ambush door"):open()
                self:find("Ambush").sprung = false
                return
            end
            local left = 0
            for _, f in all do
                if f.alive then left += 1 end
            end
        until left == 0
    end
    book.data.got.ambush = true
    book.keep()
    sound.heat(0.35)
    sound.play("win")
    self:find("Ambush door"):open()
end)
