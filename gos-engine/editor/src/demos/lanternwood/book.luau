--- What the party knows and owns, for every other script: `local book = use("book")`.
--- It is kept, so that one can go on tomorrow.

SWORDS = {
    { name = "RUSTY BLADE", power = 10, price = 0, model = "sword_rusty" },
    { name = "STEEL SWORD", power = 17, price = 60, model = "sword_steel" },
    { name = "EMBER EDGE", power = 27, price = 160, model = "sword_ember" },
}
COATS = {
    { name = "TRAVELLER'S COAT", guard = 0, price = 0 },
    { name = "CHAIN SHIRT", guard = 3, price = 50 },
    { name = "WARDEN'S PLATE", guard = 7, price = 140 },
}
SPELLS = {
    fire = { name = "FIRE", cost = 12, color = "#ff8a2a" },
    frost = { name = "FROST", cost = 14, color = "#6ad8ff" },
    storm = { name = "STORM", cost = 24, color = "#c49aff" },
}
--- The quests, in the order they are offered. `after` must be done first; `where` is the node the
--- arrow at the hero's feet points to.
QUESTS = {
    { id = "mud", from = "marn", title = "MUD IN THE FIELDS", act = "slay", what = "mudling", many = 5, thing = "MUDLINGS", where = "Mudling field", gold = 25, xp = 45,
        ask = "THE LANTERNS WENT OUT THREE NIGHTS AGO, AND THE MUD HAS GROWN LEGS. WILL YOU CLEAR FIVE MUDLINGS FROM THE FIELDS SOUTH OF HERE?",
        during = "THE FIELDS ARE STILL CRAWLING. SOUTH, PAST THE FENCES.",
        done = "YOU FIGHT LIKE THE OLD WARDENS. TAKE THIS, AND TALK TO THE OTHERS. THEY NEED YOU TOO." },
    { id = "caps", from = "isa", title = "LIGHT FROM BELOW", after = "mud", act = "find", what = "glowcap", many = 4, thing = "GLOWCAPS", where = "Glowcap shore", gold = 15, xp = 50, spell = "frost",
        ask = "MY LAMP OIL IS GONE, BUT GLOWCAPS BURN AS WELL. FOUR GROW BY THE LAKE IN THE WEST. BRING THEM, AND I TEACH YOU WHAT COLD CAN DO.",
        during = "BLUE CAPS, BY THE WATER. YOU CANNOT MISS THEM IN THE DARK.",
        done = "BEAUTIFUL. NOW HOLD OUT YOUR HAND... THAT IS FROST. IT SLOWS WHATEVER IT TOUCHES." },
    { id = "hammer", from = "bron", title = "THE STOLEN HAMMER", after = "mud", act = "slay", what = "chief", many = 1, thing = "RAIDER CHIEF", where = "Raider camp", gold = 40, xp = 80,
        ask = "RAIDERS TOOK MY HAMMER. NO HAMMER, NO STEEL. THEIR CAMP IS EAST, BEHIND THE STAKES. THEIR CHIEF WILL NOT GIVE IT BACK FOR ASKING.",
        during = "EAST ALONG THE ROAD. MIND THE ARCHERS.",
        done = "HA! SHE STILL RINGS. FROM NOW ON I MAKE YOU WHAT YOU CAN PAY FOR." },
    { id = "king", from = "marn", title = "THE STOLEN FLAME", after = "hammer", act = "slay", what = "king", many = 1, thing = "THE HOLLOW KING", where = "Crypt gate", gold = 200, xp = 300,
        ask = "NOW THE TRUTH. THE FLAME OF OUR LANTERNS WAS TAKEN BY A KING WHO SHOULD HAVE STAYED DEAD. HE SITS UNDER THE NORTHERN HILL. WILL YOU GO DOWN THERE?",
        during = "NORTH, WHERE THE STONES LEAN. TAKE POTIONS. TAKE A FRIEND.",
        done = "LOOK. ALL OF THEM, BURNING AGAIN." },
}
--- The highest level there is.
TOP_LEVEL = 12

local function fresh()
    return { level = 1, xp = 0, gold = 10, red = 2, blue = 1, sword = 1, coat = 1, spell = "fire", spells = { "fire" }, quests = {}, got = {}, came = "" }
end

data = save.get("book") or fresh()

function keep()
    save.set("book", data)
end
function forget()
    data = fresh()
    keep()
end

--- What it takes to rise from this level to the next.
function need(level)
    return 30 + level * level * 14
end
function most_health()
    return 70 + data.level * 15
end
function most_mana()
    return 40 + data.level * 8
end
function power()
    return SWORDS[data.sword].power + data.level * 2
end
--- What is left of a hit through the coat one wears.
function guarded(hit)
    return math.max(1, hit - COATS[data.coat].guard)
end

function tell()
    for _, h in world.all("players") do
        h:refresh()
    end
end
function earn(gold, xp)
    data.gold += gold
    data.xp += xp
    local rose = false
    while data.level < TOP_LEVEL and data.xp >= need(data.level) do
        data.xp -= need(data.level)
        data.level += 1
        rose = true
    end
    keep()
    tell()
    if rose then
        screen.say("LEVEL " .. data.level .. "!", "gold")
        for _, h in world.all("players") do
            h:grew()
        end
    end
end
function learn(spell)
    if not table.find(data.spells, spell) then
        table.insert(data.spells, spell)
    end
    data.spell = spell
    keep()
    tell()
    screen.say("YOU HAVE LEARNT " .. SPELLS[spell].name, SPELLS[spell].color)
end

-- Quests: a number is how far one is, true is done.
function quest(id)
    for _, q in QUESTS do
        if q.id == id then return q end
    end
end
--- What somebody has to give or to ask: the quest, and "new", "busy" or "ready".
function matter(who)
    for _, q in QUESTS do
        local at = data.quests[q.id]
        if q.from == who and at ~= true and (at or not q.after or data.quests[q.after] == true) then
            return q, if not at then "new" elseif at >= q.many then "ready" else "busy"
        end
    end
    return nil, ""
end
function begin(q)
    data.quests[q.id] = 0
    keep()
    tell()
end
function finish(q)
    data.quests[q.id] = true
    if q.spell then learn(q.spell) end
    earn(q.gold, q.xp)
end
--- Something was slain or found. True if somebody had asked for it.
function happened(act, what)
    for _, q in QUESTS do
        local at = data.quests[q.id]
        if type(at) == "number" and at < q.many and q.act == act and q.what == what then
            data.quests[q.id] = at + 1
            screen.say(q.thing .. "  " .. at + 1 .. " / " .. q.many, "#ffe9a8")
            sound.play("quest")
            keep()
            tell()
            return true
        end
    end
    return false
end
--- What to do now, in one line, and the name of the place.
function now()
    for _, q in QUESTS do
        local at = data.quests[q.id]
        if type(at) == "number" then
            if at >= q.many then
                return q.title .. "\nBACK TO " .. string.upper(q.from), q.from
            end
            return q.title .. "\n" .. q.thing .. "  " .. at .. " / " .. q.many, q.where
        end
    end
    for _, q in QUESTS do
        if data.quests[q.id] == nil and (not q.after or data.quests[q.after] == true) then
            return "TALK TO " .. string.upper(q.from), q.from
        end
    end
    return "THE VALE IS SAFE", ""
end
