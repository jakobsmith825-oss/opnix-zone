--- One player's hand over the land. It goes from place to place with a stick or keys, or is where the
--- mouse points; it shows what would stand there and how far that reaches. The card tells of the tower
--- it is on: with the mouse the one that was clicked, otherwise the one under the hand.
local book = use("book")
local track = use("track")
local keep = world.find("Keep")

shelf, about, name, numbers, after_next = "", "", "", "", ""
upgrade_words, sell_words, aim_words = "", "", ""
--- The place it is on, and the number of the tower it holds, or nothing.
cell = track.number(8, 2)
holds = 1
-- The tower the card tells of when the mouse has chosen one.
local picked = nil
local by_mouse, last = false, nil
local first, again = true, 0
local sure = 0
local shown = ""
local beat = 0
local dressed = ""

-- How long a direction is held until it repeats, and how often then.
local WAITS, REPEATS = 0.26, 0.085
local GREEN, RED, BLUE = "#5aff9a", "#ff4a4a", "#7ac8ff"

local tile, ring, disc, ghost, tag = self:find("Tile"), self:find("Ring"), self:find("Disc"), self:find("Ghost"), self:find("Tag")
local base, head = ghost:find("Base"), ghost:find("Head")
local screen_of, bar, card = self:find("Screen"), self:find("Bar"), self:find("Card")
local at = track.middle(cell)

--- The place the card is about, if a tower is there.
function on()
    local c = if by_mouse then picked else cell
    return if c and keep:tower(c) then c else nil
end
local function no(why)
    sound.play("no", nil, 0.6)
    self.player:rumble(0.2, 0.08)
    if why and why ~= "" then self.player:say(why, "#ff9a8a") end
end
local function hold(i)
    holds = i
    picked = nil
    bar.at = i or 0
    if i then sound.play("move", nil, 0.7, 1.2) end
end
local function act()
    if keep:tower(cell) then
        if by_mouse then picked = cell end
        sound.play("click", nil, 0.6)
        return
    end
    if by_mouse and picked then
        picked = nil
        sound.play("move", nil, 0.7)
        return
    end
    if not holds then return no("CHOOSE A TOWER FIRST") end
    local done, why = keep:build(book.order[holds], cell)
    if not done then return no(why) end
    self.player:rumble(0.4, 0.12)
end
local function upgrade()
    local c = on()
    if not c then return no("NO TOWER HERE") end
    local done, why = keep:upgrade(c)
    if not done then return no(why) end
    self.player:rumble(0.5, 0.15)
end
local function sell()
    local c = on()
    if not c then return no("NO TOWER HERE") end
    if sure <= 0 then
        sure = 2.5
        sound.play("click", nil, 0.6, 0.8)
        return
    end
    sure = 0
    picked = nil
    keep:sell(c)
end
local function aim()
    local c = on()
    if c then keep:aim(c) end
end

function start()
    bar:on("choose", function(i) hold(i) end)
    bar:on("look", function(i)
        local k = book.towers[book.order[i]]
        about = `{k.name}   {k.about}`
        shown = "look"
        beat = 0.8
    end)
    self:find("Upgrade"):on("press", upgrade)
    self:find("Aim"):on("press", aim)
    self:find("Sell"):on("press", sell)
    bar.at = holds
end

local function move(dt)
    local p = self.player
    local over = p:over(0)
    if over and (not last or over:far(last) > 0.02) then
        by_mouse = true
        last = over
    end
    if by_mouse and over then
        local c = track.under(over)
        if c and c ~= cell then cell = c end
    end
    local step = p.step
    local x = if math.abs(step.x) > 0.45 then math.sign(step.x) else 0
    local z = if math.abs(step.z) > 0.45 then math.sign(step.z) else 0
    if x == 0 and z == 0 then
        first, again = true, 0
        return
    end
    by_mouse, picked = false, nil
    again -= dt
    if again > 0 then return end
    again = if first then WAITS else REPEATS
    first = false
    local across = math.clamp(cell % track.across + x, 0, track.across - 1)
    local down = math.clamp(cell // track.across + z, 0, track.down - 1)
    local to = track.number(across, down)
    if to ~= cell then
        cell = to
        sound.play("move", nil, 0.5)
    end
end
local function show(dt)
    local p = self.player
    local t = keep:tower(cell)
    local mine = on()
    local can = holds and not t and keep:open_at(cell)
    local pays = holds and keep.coins >= book.towers[book.order[holds]].price[1]
    local to = track.middle(cell)
    at = if at:far(to) > 9 then to else lerp(at, to, 1 - math.exp(-26 * dt))
    tile.at = at + vec(0, 0.08, 0)
    tile.color = if t then BLUE elseif can and pays then GREEN else RED
    tile.scale = vec(1, 1, 1) * (1 + 0.03 * math.sin(world.time() * 6))
    -- What would stand there.
    ghost.hidden = not holds or t ~= nil or (by_mouse and picked ~= nil)
    if holds then
        local kind = book.order[holds]
        if dressed ~= kind then
            dressed = kind
            base.model, head.model = kind .. "_base_1", kind .. "_head_1"
            base.scale, head.scale = vec(1.06, keep.TALL, 1.06), vec(1, 1, 1) * keep.TALL
            head.own_at = vec(0, track.necks[kind][1] * keep.TALL, 0)
        end
        ghost.at = at
        local ink = if can and pays then "#4ac87a" else "#c83a3a"
        base.color, head.color = ink, ink
    end
    -- How far it reaches: the one the card is about, the one under the hand, or the one in it.
    local about_whom = if mine then keep:tower(mine) else t
    local reach, mid = nil, at
    if about_whom then
        reach, mid = book.towers[about_whom.kind].reach[about_whom.level], about_whom.at
    elseif holds and can then
        reach = book.towers[book.order[holds]].reach[1]
    end
    ring.hidden, disc.hidden = not reach, not reach
    if reach then
        local ink = if about_whom then BLUE elseif pays then GREEN else RED
        ring.at, disc.at = mid + vec(0, 0.14, 0), mid + vec(0, 0.10, 0)
        ring.scale, disc.scale = vec(reach, 1, reach), vec(reach, 1, reach)
        ring.color = ink
        disc.color = lerp(vec(0, 0, 0), color(ink), 0.10)
    end
    tag.hidden = #players() < 2
    if not tag.hidden then
        tag.text = p.name .. (if holds then "  " .. book.towers[book.order[holds]].name else "")
        tag.color = p.color
        tag.at = at + vec(0, 3.4, 0)
    end
end
local function each(k, name, level, how)
    return if k[name] then how(k[name][level]) else ""
end
local function read(k, level, boost)
    local out = {}
    if k.hits then
        local much = k.hits[level] * (1 + boost)
        out[#out + 1] = if k.melts then `BURNS {math.round(much)} TO {math.round(much * book.HOTTEST)} A SECOND` else `HITS {math.round(much)}, {string.format("%.1f", 1 / k.rest[level])} TIMES A SECOND`
    end
    if k.wide then out[#out + 1] = `{k.wide[level]} M AROUND` end
    if k.slow then out[#out + 1] = `SLOWS {math.round(k.slow[level] * 100)} IN 100` end
    if k.leaps then out[#out + 1] = `{k.leaps[level]} AT ONCE` end
    if k.helps then
        out[#out + 1] = `TOWERS NEAR IT HIT {math.round(k.helps[level] * 100)} IN 100 HARDER`
        out[#out + 1] = `{k.brings[level]} COINS A WAVE`
    end
    out[#out + 1] = `REACHES {k.reach[level]} M`
    -- Two to a line.
    local lines = {}
    for i = 1, #out, 2 do lines[#lines + 1] = if out[i + 1] and #out[i] + #out[i + 1] < 34 then `{out[i]}, {out[i + 1]}` elseif out[i + 1] then `{out[i]}\n{out[i + 1]}` else out[i] end
    return table.concat(lines, "\n")
end
local function words()
    local list = {}
    for i, kind in book.order do
        local price = book.towers[kind].price[1]
        list[i] = `{if keep.coins < price then "-" else ""}{kind}*{price}`
    end
    shelf = table.concat(list, " | ")
    if shown == "look" then shown = "" elseif holds then
        local k = book.towers[book.order[holds]]
        about = `{k.name}   {k.about}`
    else
        about = "CHOOSE A TOWER"
    end
    local c = on()
    card.hidden = not c
    if not c then return end
    local t = keep:tower(c)
    local k = book.towers[t.kind]
    name = k.name .. " " .. string.rep("I", t.level)
    numbers = read(k, t.level, t.boost) .. (if t.boost > 0 then "\nA BEACON HELPS IT" else "")
    local price = k.price[t.level + 1]
    after_next = if price then "THEN: " .. read(k, t.level + 1, t.boost) else "AS STRONG AS IT GETS"
    upgrade_words = if price then `STRONGER  {price}   [upgrade]` else "STRONGEST"
    self:find("Upgrade").on = price ~= nil and keep.coins >= price
    self:find("Aim").hidden = t.kind == "lamp"
    aim_words = book.aims[t.aim]
    sell_words = if sure > 0 then `REALLY SELL?   [sell]` else `SELL  +{keep:worth(t)}   [sell]`
end

function tick(dt)
    local plays = keep.playing and not keep.over
    screen_of.hidden = not plays
    for _, n in { tile, ring, disc, ghost, tag } do if not plays then n.hidden = true end end
    if not plays then return end
    tile.hidden = false
    sure -= dt
    move(dt)
    local p = self.player
    for i = 1, #book.order do
        if p:hit("tower_" .. i) then hold(i) end
    end
    if p:hit("build") then act() end
    if p:hit("point") and p:over(0) then
        by_mouse = true
        act()
    end
    if p:hit("away") then
        if picked then picked = nil else hold(nil) end
        sound.play("move", nil, 0.7, 0.8)
    end
    if p:hit("upgrade") then upgrade() end
    if p:hit("sell") then sell() end
    if p:hit("aim") then aim() end
    if p:hit("next") then
        local done, why = keep:call()
        if not done then no(why) end
    end
    if p:hit("speed") then keep:faster() end
    if p:hit("hold") then keep:stop() end
    show(dt)
    beat -= dt
    if beat <= 0 then
        beat = 0.1
        words()
    end
end
