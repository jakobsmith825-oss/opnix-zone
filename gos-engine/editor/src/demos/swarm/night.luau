--- All of the game: who comes when, how they move, what is shot, what grows. Bugs, gems and
--- bolts are plain numbers here, and one loop goes through them: hundreds cost next to nothing.
local LONG = export("seconds", 240, "How long the night is.", 10, 1200)
local MOST = export("most", 260, "The most bugs at once.", 10, 500)
local kinds = {
    mite = { life = 10, speed = 3.0, bite = 7, gems = 1 },
    runner = { life = 6, speed = 5.4, bite = 5, gems = 1 },
    brute = { life = 120, speed = 2.1, bite = 22, gems = 8 },
}
-- What the lamp can do so far.
local lamp = { hits = 10, rest = 0.55, bolts = 1, through = 0, pull = 2.6, ring = 0, speed = 1 }
local grows = {
    { "BRIGHTER", "HITS HALF AS HARD AGAIN", function() lamp.hits *= 1.5 end },
    { "QUICKER", "SHOOTS A QUARTER MORE OFTEN", function() lamp.rest *= 0.78 end },
    { "ONE MORE BOLT", "TO THE NEXT NEAREST", function() lamp.bolts += 1 end },
    { "SHARPER", "GOES THROUGH TWO MORE", function() lamp.through += 2 end },
    { "MAGNET", "GEMS COME FROM FARTHER", function() lamp.pull *= 1.7 end },
    { "RING OF FIRE", "BURNS ALL AROUND YOU, WIDER EACH TIME", function() lamp.ring += 1 end },
    { "LIGHT FEET", "YOU ALL WALK FASTER", function() for _, p in players() do if p.node then p.node.speed *= 1.12 end end end },
    { "HEAL", "EVERYBODY IS WHOLE AGAIN", function() for _, p in players() do if p.node then p.node.health = 100 end end end },
}

kills, level, clock = 0, 1, "4:00"
local bugs, bolts, gems = {}, {}, {}
local got, need = 0, 6
local over = false
local due, beat, burn, turn = 0, 0, 0, 0

local function heroes()
    local all = {}
    for _, p in players() do
        if p.node and not p.node.fallen then all[#all + 1] = p.node end
    end
    return all
end
local function come(kind, all)
    if #bugs >= MOST then return end
    local a = random(0, 6.283)
    local at = pick(all).at + vec(math.cos(a), 0, math.sin(a)) * random(17, 21)
    at = vec(math.clamp(at.x, -32, 32), 0.05, math.clamp(at.z, -32, 32))
    local hard = 1 + world.time() / 90
    bugs[#bugs + 1] = { node = world.spawn(kind, at), kind = kinds[kind], life = kinds[kind].life * hard, burnt = 0 }
end
local function hurt(b, much, from)
    b.life -= much
    if b.life > 0 then
        b.node:push((b.node.at - from):flat():unit() * 5)
        return
    end
    kills += 1
    local at = b.node.at
    fx.burst(at + vec(0, 0.4, 0), "#a06aff", 6, 4)
    if kills % 3 == 0 then sound.play("hit", at, 0.35, random(0.8, 1.3)) end
    for i = 1, b.kind.gems do
        gems[#gems + 1] = { node = world.spawn("gem", at + vec(random(-0.5, 0.5), 0, random(-0.5, 0.5))) }
    end
    b.node:remove()
    b.gone = true
end
local function sweep(list)
    local kept = 0
    for i = 1, #list do
        local x = list[i]
        if not x.gone then
            kept += 1
            list[kept] = x
        end
    end
    for i = #list, kept + 1, -1 do list[i] = nil end
end
local function shoot(all)
    for _, h in all do
        local at, near = h.at, {}
        for _, b in bugs do
            if not b.node.alive then b.gone = true continue end
            local d = b.node.at:far(at)
            if d < 14 then near[#near + 1] = { b, d } end
        end
        table.sort(near, function(x, y) return x[2] < y[2] end)
        for i = 1, math.min(lamp.bolts, #near) do
            local from = at + vec(0, 0.9, 0)
            local way = (near[i][1].node.at + vec(0, 0.4, 0) - from):flat():unit()
            local node = world.spawn("bolt", from + way * 0.6)
            node:look_at(from + way * 5)
            bolts[#bolts + 1] = { node = node, way = way * 20, left = 0.9, through = lamp.through, met = {} }
        end
        if #near > 0 then sound.play("shoot", at, 0.22, random(0.9, 1.2)) end
    end
end
local function grow()
    level += 1
    got -= need
    need = math.floor(need * 1.28 + 4)
    sound.play("power")
    local offer = {}
    while #offer < 3 do
        local g = pick(grows)
        if not table.find(offer, g) then offer[#offer + 1] = g end
    end
    local words = {}
    for i, g in offer do words[i] = `{g[1]}: {g[2]}` end
    local i = ask(`LEVEL {level}`, "YOUR LAMP GROWS. WHAT WILL IT BE?", words)
    offer[i][3]()
end

function check()
    if over or #heroes() > 0 then return end
    over = true
    sound.play("lose")
    wait(1.2)
    game.lose(`{kills} BUGS`)
end
--- Whoever leaves does not stand any more.
function left()
    wait()
    check()
end
function start()
    wait(0.1)
    while not over do
        if got >= need then grow() end
        wait()
    end
end
function tick(dt)
    if over then return end
    local all = heroes()
    if #all == 0 then return end
    local t = world.time()
    local left = math.max(0, LONG - t)
    clock = string.format("%d:%02d", left // 60, math.floor(left % 60))
    if left <= 0 then
        over = true
        for _, b in bugs do
            if b.node.alive then fx.burst(b.node.at, "#a06aff", 5, 5) b.node:remove() end
        end
        sound.play("win")
        game.win(`{kills} BUGS, LEVEL {level}`)
        return
    end
    sound.heat(math.min(1, 0.3 + #bugs / 200))
    -- More and more of them; a brute now and then.
    due -= dt
    if due <= 0 then
        due = math.max(0.1, 0.8 - t / 260)
        for i = 1, 1 + t // 40 do come(if t > 35 and chance(0.25) then "runner" else "mite", all) end
        if t > 50 and chance(0.04) then come("brute", all) end
    end
    -- Each thinks one step in four; in between it goes on as it was going.
    turn = (turn + 1) % 4
    for i = turn + 1, #bugs, 4 do
        local b = bugs[i]
        -- (Pushed over the wall, it is no longer our business.)
        if b.gone or not b.node.alive then b.gone = true continue end
        local at, best, far = b.node.at, nil, 1e9
        for _, h in all do
            local d = h.at:far(at)
            if d < far then best, far = h, d end
        end
        local way = (best.at - at):flat():unit()
        -- They do not walk in one line: each has a side it likes.
        local side = math.sin(i * 1.7 + t) * 0.35
        b.node.speed = b.kind.speed
        b.node:walk(vec(way.x - way.z * side, 0, way.z + way.x * side))
        if far < 0.75 + b.node.wide then best:hurt(b.kind.bite) end
    end
    -- Bolts.
    beat -= dt
    if beat <= 0 then
        beat = lamp.rest
        shoot(all)
    end
    for _, s in bolts do
        local at = s.node.at + s.way * dt
        s.node.at = at
        s.left -= dt
        for _, b in bugs do
            if not b.gone and not s.met[b] and b.node.alive then
                local d = b.node.at - at
                local wide = b.node.wide + 0.3
                if d.x * d.x + d.z * d.z < wide * wide then
                    s.met[b] = true
                    s.through -= 1
                    fx.burst(at, "#ffe08a", 4, 3)
                    hurt(b, lamp.hits, at)
                    if s.through < 0 then s.left = 0 break end
                end
            end
        end
        if s.left <= 0 then
            s.gone = true
            s.node:remove()
        end
    end
    burn -= dt
    if lamp.ring > 0 and burn <= 0 then
        burn = 0.8
        for _, h in all do
            local far = 1.8 + lamp.ring * 0.7
            fx.ring(h.at + vec(0, 0.2, 0), "#ff8a3a", far)
            for _, b in bugs do
                if not b.gone and b.node.alive and b.node.at:far(h.at) < far then hurt(b, lamp.hits * 0.7, h.at) end
            end
        end
    end
    for _, g in gems do
        for _, h in all do
            local at = g.node.at
            local d = h.at:far(at)
            if d < 0.8 then
                g.gone = true
                got += 1
                sound.play("coin", nil, 0.18, 1 + got / need)
                g.node:remove()
                break
            elseif d < lamp.pull then
                g.node.at = at + (h.at - at):flat():unit() * 11 * dt
            end
        end
    end
    for _, p in players() do if p.node then p.node.growth = got / need end end
    sweep(bugs) sweep(bolts) sweep(gems)
end
