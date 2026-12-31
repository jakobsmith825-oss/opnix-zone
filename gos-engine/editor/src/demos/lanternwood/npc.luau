--- Somebody who lives here: has matters to talk about, and may have a shop.
local who = export("who", "marn", "Their name in the book of quests.")
local title = export("title", "OLD MARN", "Their name as it is shown.")
local lines = export("lines", "GOOD DAY.", "What they say when there is nothing to do, parted by |.")
local trade = export("trade", "none", "What they sell: `none`, `potions` or `steel`.")
local needs = export("needs", "", "The quest that must be done before they sell.")

local book = use("book")
hint = "TALK TO " .. title
mark = ""

function start()
    self:join("usable")
    -- The mark over their head, and a look at whoever comes near.
    every(0.4, function()
        local _, how = book.matter(who)
        mark = if how == "new" then "!" elseif how == "ready" then "?" else ""
        local guest = world.near(self.at, 5, "players")[1]
        if guest then self:look_at(guest) end
    end)
end

local function sell(name, price, give)
    return { name = name, price = price, give = give }
end
--- What there is to buy today.
local function wares()
    local d = book.data
    local all = {}
    if trade == "potions" then
        table.insert(all, sell("RED POTION", 12, function() d.red += 1 end))
        table.insert(all, sell("BLUE POTION", 14, function() d.blue += 1 end))
    elseif trade == "steel" then
        local s, c = book.SWORDS[d.sword + 1], book.COATS[d.coat + 1]
        if s then table.insert(all, sell(s.name, s.price, function() d.sword += 1 end)) end
        if c then table.insert(all, sell(c.name, c.price, function() d.coat += 1 end)) end
    end
    return all
end
local function shop(hero)
    local words = "WHAT WILL IT BE?"
    while true do
        local all = wares()
        local items = {}
        for _, w in all do table.insert(items, w.name .. "   " .. w.price .. " GOLD") end
        table.insert(items, "THAT IS ALL")
        local i = ask(title, words .. "\nYOU HAVE " .. book.data.gold .. " GOLD.", items)
        local w = all[i]
        if not w then return end
        if book.data.gold < w.price then
            words = "COME BACK WHEN YOUR PURSE IS HEAVIER."
            sound.play("no")
        else
            w.give()
            book.earn(-w.price, 0)
            words = "A GOOD CHOICE."
            sound.play("coin")
        end
    end
end

function used(hero)
    sound.play("talk", self.at)
    local q, how = book.matter(who)
    if how == "new" then
        if ask(title, q.ask, { "I WILL DO IT", "NOT NOW" }) == 1 then
            book.begin(q)
            sound.play("quest")
            screen.say(q.title, "gold")
        end
    elseif how == "ready" then
        ask(title, q.done, { "THANK YOU" })
        sound.play("win")
        fx.ring(self.at, "gold", 4)
        book.finish(q)
        hero.player:say(q.gold .. " GOLD, " .. q.xp .. " XP", "gold")
        if q.id == "king" then world.find("Vale"):shine() end
    elseif trade ~= "none" and (needs == "" or book.data.quests[needs] == true) then
        shop(hero)
    elseif how == "busy" then
        ask(title, q.during, { "I AM ON MY WAY" })
    else
        ask(title, pick(string.split(lines, "|")), { "FAREWELL" })
    end
end
