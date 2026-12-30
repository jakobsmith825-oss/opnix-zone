--- Something to use once: a chest, a glowcap, a sign, a flame to rest at.
local what = export("what", "chest", "`chest`, `glowcap`, `sign`, `flame` or `stone`, which forgets everything.")
local id = export("id", "", "A name of its own, so that a chest stays open. Empty: it is full again next time.")
local words = export("words", "", "What a sign says.")
local gold = export("gold", 20, "The gold in a chest.", 0, 1000)
local gives = export("gives", "", "What else is in a chest: a spell, `red`, `blue` or `key`.")

local book = use("book")
local HINTS = { chest = "OPEN", glowcap = "PICK", sign = "READ", flame = "REST AT THE FLAME", stone = "TOUCH THE STONE" }
hint = HINTS[what]

local function opened()
    self:join("usable", false)
    if what == "chest" then self:find("Look").clip = "opened" end
end
function start()
    if id ~= "" and book.data.got[id] then opened() else self:join("usable") end
end
function used(hero)
    if what == "sign" then
        ask("", words, { "GO ON" })
    elseif what == "stone" then
        if ask("THE FIRST STONE", "IT IS COLD, AND IT REMEMBERS EVERYTHING. LET IT FORGET, AND BEGIN ANEW?", { "KEEP WALKING", "FORGET EVERYTHING" }) == 2 then
            book.forget()
            world.go("vale")
        end
    elseif what == "flame" then
        for _, h in world.all("players") do
            if h.fallen then h:rise(1) end
            h:heal(999)
            h.mana = book.most_mana()
        end
        book.keep()
        fx.ring(self.at, "#ffc47a", 5)
        hero.player:say("RESTED, AND WRITTEN DOWN", "#ffc47a")
    elseif what == "glowcap" then
        opened()
        sound.play("pick", self.at)
        fx.burst(self.at + vec(0, 0.4, 0), "#6ad8ff", 24, 3)
        hero.mana = math.min(book.most_mana(), hero.mana + 20)
        if book.happened("find", "glowcap") then
            self:remove()
        else
            -- Nobody has asked for it yet, so it grows again for when somebody does.
            hero.player:say("IT TINGLES. A LITTLE MANA", "#6ad8ff")
            self.hidden = true
            self:after(30, function()
                self.hidden = false
                self:join("usable")
            end)
        end
    else
        opened()
        if id ~= "" then book.data.got[id] = true end
        sound.play("chest", self.at)
        fx.burst(self.at + vec(0, 0.8, 0), "gold", 40, 5)
        fx.flash(self.at + vec(0, 1, 0), "gold", 1)
        fx.words(self.at + vec(0, 1.4, 0), gold .. " GOLD", "gold")
        -- (All of it at once: whoever leaves now has either everything or a shut chest.)
        if book.SPELLS[gives] then
            book.learn(gives)
        elseif gives == "key" then
            book.data.got.key = true
            screen.say("THE KEY OF THE KING", "gold")
        elseif gives ~= "" then
            book.data[gives] += 2
            hero.player:say("TWO " .. string.upper(gives) .. " POTIONS", "white")
        end
        book.earn(gold, 0)
    end
end
