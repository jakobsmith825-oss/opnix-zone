--- Only for the test: plays the whole story, while somebody hammers on every button.
local book = use("book")
local function hero() return players()[1].node end
local function until_(what, seconds, words)
    for i = 1, seconds * 5 do
        if what() then return end
        wait(0.2)
    end
    error("the story is stuck: " .. words)
end
local function to(at)
    local h = hero()
    if h.fallen then h:rise(1) end
    h.health = 9999
    h.at = at + vec(1.4, 0.4, 0)
    wait(0.3)
end
local function talk(name)
    local who = world.find(name)
    to(who.at)
    who:used(hero())
end
local function slay(kind, words, done)
    local far = 0
    until_(function()
        for _, f in world.all("foes") do
            if f.breed == kind then
                to(f.at)
                f:hurt(80, hero().at, hero())
                return done()
            end
        end
        return done()
    end, 60, words)
end
function start()
    wait(1)
    if world.find("Vale") then
        if book.data.quests.king == 1 then
            talk("marn")
            return
        end
        talk("wick")
        for _, q in book.QUESTS do
            if q.id == "king" then break end
            until_(function() return book.now() == "TALK TO " .. string.upper(q.from) or book.data.quests[q.id] ~= nil end, 5, "nobody offers " .. q.id)
            if book.data.quests[q.id] == nil then talk(q.from) end
            until_(function() return book.data.quests[q.id] ~= nil end, 5, q.id .. " does not begin")
            to(world.find(q.where).at)
            if q.act == "slay" then
                slay(q.what, q.id, function() return book.data.quests[q.id] == q.many or book.data.quests[q.id] == true end)
            else
                for _, c in world.all("usable") do
                    if c.alive and c.what == "glowcap" then
                        to(c.at)
                        if c.alive then c:used(hero()) end
                    end
                end
            end
            until_(function() return book.data.quests[q.id] == q.many or book.data.quests[q.id] == true end, 5, q.id .. " is not done")
            if book.data.quests[q.id] ~= true then talk(q.from) end
            until_(function() return book.data.quests[q.id] == true end, 5, q.id .. " is not thanked for")
        end
        talk("bron")
        wait(1)
        talk("marn")
        until_(function() return book.data.quests.king ~= nil end, 5, "the king")
        to(world.find("Crypt gate").at + vec(-1.4, 0, 0))
    else
        if book.data.quests.king == 1 or book.data.quests.king == true then
            to(world.find("Way out").at + vec(-1.4, 0, 0))
            return
        end
        for _, name in { "Star", "Moon", "Sun", "Star" } do
            local b = world.find(name)
            to(b.at)
            b:used(hero())
            wait(1)
        end
        until_(function() return book.data.got.bowls end, 5, "the bowls")
        wait(2)
        to(world.find("Key chest").at)
        world.find("Key chest"):used(hero())
        for _, f in world.all("foes") do
            if f.breed == "bones" then f:remove() end
        end
        to(world.find("Ambush").at)
        slay("bones", "ambush", function() return book.data.got.ambush end)
        world.find("Storm chest"):used(hero())
        wait(1)
        world.find("King door"):used(hero())
        wait(2)
        local king = world.find("King")
        until_(function()
            if king.alive then
                if hero().fallen or hero():far(king) > 6 then to(king.at) end
                king:hurt(30, hero().at, hero())
            end
            return book.data.quests.king == 1
        end, 60, "the king does not fall")
        wait(1)
        to(world.find("Way out").at + vec(-1.4, 0, 0))
    end
end
