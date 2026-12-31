--- All of the game: who comes along the road, what the towers do, coins, lives and waves. Foes,
--- towers and shots are plain tables; nodes only show them and are used again when they are done.
--- Hands of players call `build`, `upgrade`, `sell`, `aim`, `call`, `faster` and `stop`.
local book = use("book")
local track = use("track")

coins, lives, wave, speed = 0, 0, 0, 1
playing, held, over = false, false, false
wave_words, next_words, hold_words, hint, tip, coming = "", "", "STOP TIME", "", "", ""
boss_name, boss_life = "", 0
end_title, end_how, end_count, end_time = "", "", "", ""
easy_best, normal_best, hard_best = "", "", ""
-- For whoever looks on: how many fell, and how many towers there are.
fallen, built = 0, 0

local STEP = 1 / 60
--- Towers are shown so many times as large as they are made.
TALL = 1.3
--- They and those who come shine a little by themselves, so that they stand out at night.
SHINE = 0.16
local SKY = 2.7            -- how high moths fly
local NEAR = 0.35          -- a shot this near has hit
local TILT = -52           -- how the eye looks down; bars over heads lie the same way
local way, level = book.ways.normal, "normal"
local foes, shots, towers, places = {}, {}, {}, {}
local queue = {}           -- those of a wave who are not out yet
local alive = {}           -- how many of each wave are left
local paid = {}
local next_in = -1         -- seconds to the next wave; below 0: it is not counted
local took, called = 0, 0
local met = {}             -- kinds that have been here
local pools = {}
local turn, noise_left = 0, 0
local boss = nil
local gate, fire = track.way[1], track.way[#track.way]
local sky_long = gate:far(fire)
local eye, hearth, glow = self:find("Eye"), self:find("Hearth"), self:find("Hearth"):find("Glow")
local swirl = self:find("Swirl")
local glow_usual = glow.power

---- What is used again ----

local function take(scene)
    local pool = pools[scene]
    if not pool then
        pool = {}
        pools[scene] = pool
    end
    local node = table.remove(pool)
    if node then return node end
    return world.spawn(scene, vec(0, -50, 0), self)
end
local function give(scene, node)
    node.hidden = true
    table.insert(pools[scene], node)
end
local function take_bar(wide)
    local pool = pools.bars or {}
    pools.bars = pool
    local bar = table.remove(pool)
    if not bar then
        local node = world.spawn("bar", vec(0, -50, 0), self)
        bar = { node = node, back = node:find("Back"), fill = node:find("Fill") }
        node.turn = vec(TILT, 0, 0)
    end
    bar.wide = wide
    bar.back.scale = vec(wide + 0.08, 0.17, 0.02)
    bar.node.hidden = false
    return bar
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
--- A crowd makes no more noise and sparks than one can hear and see.
local function heard(cost)
    if noise_left < cost then return false end
    noise_left -= cost
    return true
end

---- Those who come ----

local function come(kind, number, far, more)
    met[kind] = true
    local k = book.foes[kind]
    local life = k.life * way.life * (1 + book.HARDENS * (number - 1) + book.AND_MORE * (number - 1) ^ 2) * (more or 1)
    local node = take(kind)
    local f = {
        kind = kind, k = k, node = node, life = life, most = life, far = far or 0, side = random(-0.62, 0.62), slow = 0, slow_left = 0, lit = 0, wave = number,
        beat = random(0, 2), long = if k.flies then sky_long else track.long, yaw = nil, at = gate,
    }
    if k.boss then
        f.side = 0
        boss = f
        boss_name = k.name
        self:find("Boss").hidden = false
        sound.play("roar", gate, 1)
        sound.song("siege")
        screen.shake(0.5)
    end
    node.scale = vec(1, 1, 1) * (k.large or random(1.06, 1.22))
    node.color = "#ffffff"
    node.glow = SHINE
    node.pace = random(0.9, 1.1)
    foes[#foes + 1] = f
    alive[number] = (alive[number] or 0) + 1
    return f
end
local function gone(f)
    f.gone = true
    give(f.kind, f.node)
    if f.bar then
        f.bar.node.hidden = true
        table.insert(pools.bars, f.bar)
        f.bar = nil
    end
    alive[f.wave] -= 1
    if f == boss then
        boss = nil
        self:find("Boss").hidden = true
        if not over then sound.song("dusk") end
    end
end
local function die(f)
    local k = f.k
    fallen += 1
    coins += k.coins
    local mid = f.at + vec(0, k.tall * 0.45, 0)
    if k.boss then
        fx.blast(mid, 3.4, k.ink)
        fx.ring(f.at + vec(0, 0.2, 0), k.ink, 7)
        sound.play("fall", f.at)
        screen.shake(1)
        for _, p in players() do p:rumble(0.8, 0.6) end
    else
        if heard(1) then
            fx.burst(mid, k.ink, if k.wide > 0.5 then 16 else 9, 4)
            fx.puff(f.at + vec(0, 0.3, 0), k.ink, 4, 0.5)
            sound.play("die", f.at, 0.35, random(0.8, 1.3) / (0.6 + k.wide))
        end
    end
    if k.coins >= 4 and heard(1) then fx.words(f.at + vec(0, k.tall, 0), "+" .. k.coins, "#ffd86a") end
    gone(f)
    if k.splits then
        for i = 1, k.splits[2] do
            local m = come(k.splits[1], f.wave, math.max(0, f.far - 0.9 + i * 0.35))
            m.at = f.at
        end
    end
end
--- Hurts one. `melts`: plates do not help. Nobody is hurt less than by 1.
local function hurt(f, much, melts)
    if f.gone then return end
    if f.k.plates > 0 and not melts then
        local left = math.max(1, much - f.k.plates)
        if left < much * 0.6 and heard(1) then
            sound.play("clank", f.at, 0.25, random(0.9, 1.2))
            fx.burst(f.at + vec(0, 0.9, 0), "#d8e0f0", 3, 3)
        end
        much = left
    end
    f.life -= much
    f.lit = 0.08
    if f.life <= 0 then die(f) end
end
local function slow(f, share, seconds)
    -- (The great ones feel half of it.)
    if f.k.boss then share *= 0.5 end
    if share >= f.slow or f.slow_left <= 0 then f.slow = share end
    f.slow_left = math.max(f.slow_left, seconds)
end
local function arrive(f)
    lives = math.max(0, lives - f.k.bite)
    fx.blast(hearth.at + vec(0, 1.6, 0), 1.3, "#ff8a3a")
    sound.play("ouch", hearth.at)
    screen.shake(0.45)
    screen.flash("#ff3a2a", 0.22)
    glow.power = glow_usual * 0.3
    glow:tween("power", glow_usual, 1.2)
    for _, p in players() do p:rumble(0.7, 0.3) end
    gone(f)
    if lives <= 0 then finish(false) end
end
local function place(f)
    if f.k.flies then
        local k = f.far / f.long
        local at = lerp(gate, fire, k)
        return at + vec(0, SKY - (1 - math.min(1, (1 - k) * 8)) * 1.2, f.side * 3 * math.sin(k * 9)), fire - gate
    end
    local at, ahead = track.along(f.far)
    local long = math.sqrt(ahead.x * ahead.x + ahead.z * ahead.z)
    return at + vec(-ahead.z, 0, ahead.x) * (f.side / long), ahead
end
local function walk(dt)
    for i = 1, #foes do
        local f = foes[i]
        if f.gone then continue end
        local pace = f.k.speed
        if f.slow_left > 0 then
            f.slow_left -= dt
            pace *= 1 - f.slow
        end
        f.far += pace * dt
        if f.far >= f.long then
            arrive(f)
            if over then return end
            continue
        end
        f.at, f.ahead = place(f)
        f.beat += dt
        local k = f.k
        if k.heals and f.beat > 2.2 then
            f.beat = 0
            local any = false
            for _, o in foes do
                if not o.gone and o.life < o.most and o.at:far(f.at) < 3.6 then
                    o.life = math.min(o.most, o.life + (if o.k.boss then 25 else o.most * k.heals))
                    any = true
                end
            end
            if any and heard(1) then
                fx.ring(f.at + vec(0, 0.2, 0), "#5affa0", 3.4)
                sound.play("heal", f.at, 0.4)
            end
        elseif k.calls and f.beat > k.calls[3] then
            f.beat = 0
            fx.ring(f.at + vec(0, 0.2, 0), "#ff4ad0", 5)
            sound.play("roar", f.at, 0.7, 1.2)
            for j = 1, k.calls[2] do come(k.calls[1], f.wave, f.far + 1 + j * 0.6) end
        end
    end
end

---- Towers ----

local function reach_of(t)
    return book.towers[t.kind].reach[t.level]
end
--- Who is to be hit, by how this tower chooses.
local function target(t, reach)
    local k = book.towers[t.kind]
    local best, most = nil, -1e9
    local x, z = t.at.x, t.at.z
    for i = 1, #foes do
        local f = foes[i]
        if f.gone or (f.k.flies and not k.sky) then continue end
        local dx, dz = f.at.x - x, f.at.z - z
        local far = dx * dx + dz * dz
        if far > reach * reach then continue end
        local worth = if t.aim == 1 then f.far / f.long elseif t.aim == 2 then f.life else -far
        if worth > most then best, most = f, worth end
    end
    return best
end
local function muzzle(t)
    return t.at + vec(0, t.neck, 0)
end
local function middle(f)
    return f.at + vec(0, f.k.tall * 0.42, 0)
end
local function shoot(kind, from, f, more)
    local node = take(kind)
    local s = more
    s.kind, s.node, s.at, s.f, s.to = kind, node, from, f, middle(f)
    node.at = from
    node.hidden = false
    shots[#shots + 1] = s
    return s
end
local fires = {
    bow = function(t, k, f, much)
        shoot("arrow", muzzle(t) + f.at:unit() * 0, f, { speed = 24, much = much })
        if heard(1) then sound.play("bow", t.at, 0.35, random(0.9, 1.15) + t.level * 0.06) end
    end,
    mortar = function(t, k, f, much)
        -- It flies for a while, so it is thrown to where they will be.
        local time = 0.55 + f.at:far(t.at) * 0.055
        local pace = f.k.speed * (if f.slow_left > 0 then 1 - f.slow else 1)
        local to = track.along(math.min(f.far + pace * time, track.long))
        local s = shoot("bomb", muzzle(t) + vec(0, 0.5, 0), f, { much = much, wide = k.wide[t.level], time = time, gone_for = 0 })
        s.from, s.to = s.at, to
        s.node.scale = vec(1, 1, 1) * (0.8 + t.level * 0.2)
        fx.puff(s.at, "#c8a890", 5, 0.5)
        fx.flash(s.at, "#ff9a4a", 60)
        sound.play("mortar", t.at, 0.55, random(0.9, 1.05))
    end,
    frost = function(t, k, f, much)
        shoot("shard", muzzle(t), f, { speed = 17, much = much, wide = k.wide[t.level], slow = k.slow[t.level], holds = k.holds[t.level] })
        if heard(1) then sound.play("frost", t.at, 0.35, random(0.9, 1.15)) end
    end,
    storm = function(t, k, f, much)
        local from, met = muzzle(t), {}
        fx.flash(from, "#c8a0ff", 90)
        sound.play("storm", t.at, 0.4, random(0.9, 1.15))
        for leap = 1, k.leaps[t.level] do
            local to = middle(f)
            fx.bolt(from, to, "#b48aff")
            met[f] = true
            local at = f.at
            hurt(f, much, false)
            much *= 0.86
            from = to
            local best, near = nil, 3.4
            for _, o in foes do
                if not o.gone and not met[o] then
                    local d = o.at:far(at)
                    if d < near then best, near = o, d end
                end
            end
            if not best then break end
            f = best
        end
    end,
}
local function put_out(t)
    if t.ray then
        give("ray", t.ray)
        t.ray = nil
    end
    t.burns, t.heat = nil, 0
end
--- The sunglass: one beam that stays on one of them and gets hotter.
local function burn(t, k, dt)
    local f = t.burns
    local reach = reach_of(t)
    if not f or f.gone or (f.at - t.at):flat():length() > reach then
        put_out(t)
        f = target(t, reach)
        if not f then return end
        t.burns = f
        t.ray = take("ray")
        t.ray.hidden = false
    end
    t.f = f
    t.heat = math.min(1, t.heat + dt / book.HEATS)
    hurt(f, k.hits[t.level] * (1 + t.boost) * (1 + (book.HOTTEST - 1) * t.heat) * dt, true)
    if f.gone then put_out(t) end
end
local function guard(dt)
    for _, t in towers do
        local k = book.towers[t.kind]
        if t.kind == "lamp" then continue end
        if t.kind == "glass" then
            burn(t, k, dt)
            continue
        end
        t.rest -= dt
        if t.rest > 0 then continue end
        local f = target(t, reach_of(t))
        t.f = f
        if not f then
            -- (Whoever has nobody to shoot at looks again a little later.)
            t.rest = 0.08
            continue
        end
        t.rest = k.rest[t.level]
        t.kick = 1
        fires[t.kind](t, k, f, k.hits[t.level] * (1 + t.boost))
    end
end
local function fly(dt)
    for i = 1, #shots do
        local s = shots[i]
        if s.kind == "bomb" then
            s.gone_for += dt
            local k = math.min(1, s.gone_for / s.time)
            s.at = lerp(s.from, s.to, k) + vec(0, 4 * 2.6 * k * (1 - k), 0)
            if k >= 1 then
                s.gone = true
                fx.blast(s.to + vec(0, 0.4, 0), s.wide * 0.62, "#ff9a4a")
                fx.ring(s.to + vec(0, 0.15, 0), "#ffb46a", s.wide)
                sound.play("boom", s.to, 0.45, random(0.95, 1.25))
                screen.shake(0.05)
                for _, f in foes do
                    if not f.gone and not f.k.flies then
                        local d = f.at:far(s.to) - f.k.wide
                        if d < s.wide then hurt(f, s.much * (1 - 0.4 * math.max(0, d) / s.wide), false) end
                    end
                end
            end
        else
            if not s.f.gone then s.to = middle(s.f) end
            local way = s.to - s.at
            local far, step = way:length(), s.speed * dt
            if far > step + NEAR then
                s.at += way * (step / far)
                continue
            end
            s.gone = true
            if s.kind == "arrow" then
                if not s.f.gone then
                    if heard(1) then
                        fx.burst(s.to, "#ffe8a0", 4, 3)
                        sound.play("hit", s.to, 0.16, random(1, 1.5))
                    end
                    hurt(s.f, s.much, false)
                end
            else
                fx.ring(s.to:flat() + vec(0, 0.2, 0), "#8ae8ff", s.wide)
                fx.burst(s.to, "#bff4ff", 8, 3)
                for _, f in foes do
                    if not f.gone and f.at:far(s.f.at) < s.wide + f.k.wide then
                        slow(f, s.slow, s.holds)
                        hurt(f, s.much, false)
                    end
                end
            end
        end
    end
end

--- Beacons help the towers near them; the strongest counts.
local function shine()
    for _, t in towers do
        t.boost = 0
        if t.kind == "lamp" then continue end
        for _, o in towers do
            if o.kind == "lamp" and (o.at - t.at):length() <= reach_of(o) then t.boost = math.max(t.boost, book.towers.lamp.helps[o.level]) end
        end
    end
end
local function dress(t)
    t.neck = track.necks[t.kind][t.level]
    t.base.scale, t.head.scale = vec(1.06, TALL, 1.06), vec(1, 1, 1) * TALL
    t.base.glow, t.head.glow = SHINE, SHINE
    t.neck *= TALL
    t.base.model = `{t.kind}_base_{t.level}`
    t.head.model = `{t.kind}_head_{t.level}`
    t.head.own_at = vec(0, t.neck, 0)
end

---- What hands do. All of these say whether it was done, and if not, why ----

--- The tower in a place, if there is one.
function tower(cell)
    return places[cell]
end
--- Whether one can build there at all.
function open_at(cell)
    return track.free[cell] and not places[cell]
end
function build(kind, cell)
    if not playing or over then return false, "" end
    if not track.free[cell] then return false, "NOBODY CAN BUILD THERE" end
    if places[cell] then return false, "THERE IS A TOWER ALREADY" end
    local price = book.towers[kind].price[1]
    if coins < price then return false, `{price - coins} COINS ARE MISSING` end
    coins -= price
    built += 1
    local at = track.middle(cell)
    local node = world.spawn("tower", at, self)
    local t = { kind = kind, level = 1, cell = cell, at = at, node = node, base = node:find("Base"), head = node:find("Head"), rest = 0.3, aim = 1, boost = 0, yaw = random(0, 360), kick = 0, spent = price, heat = 0 }
    dress(t)
    towers[#towers + 1] = t
    places[cell] = t
    shine()
    -- It comes out of the ground and settles.
    node.scale = vec(1.25, 0.2, 1.25)
    node:tween("scale", vec(1, 1, 1), 0.45, "spring")
    fx.puff(at + vec(0, 0.2, 0), "#c8b8a0", 14, 0.8)
    fx.ring(at + vec(0, 0.1, 0), "#ffe0a0", 1.8)
    sound.play("build", at, 0.9)
    screen.shake(0.08)
    return true
end
function upgrade(cell)
    local t = places[cell]
    if not t or over then return false, "" end
    local k = book.towers[t.kind]
    local price = k.price[t.level + 1]
    if not price then return false, "IT CANNOT BE STRONGER" end
    if coins < price then return false, `{price - coins} COINS ARE MISSING` end
    coins -= price
    t.spent += price
    t.level += 1
    dress(t)
    shine()
    t.node.scale = vec(0.8, 1.3, 0.8)
    t.node:tween("scale", vec(1, 1, 1), 0.5, "spring")
    fx.burst(t.at + vec(0, 1.4, 0), "#ffe08a", 26, 5)
    fx.ring(t.at + vec(0, 0.15, 0), "#ffe08a", 2.4)
    fx.flash(t.at + vec(0, 1.5, 0), "#ffd080", 160)
    sound.play("raise", t.at, 0.9)
    return true
end
function worth(t)
    return math.floor(t.spent * book.SELLS)
end
function sell(cell)
    local t = places[cell]
    if not t or over then return false, "" end
    coins += worth(t)
    put_out(t)
    places[cell] = nil
    t.gone = true
    sweep(towers)
    shine()
    fx.puff(t.at + vec(0, 0.6, 0), "#b8a890", 18, 1)
    fx.words(t.at + vec(0, 1.6, 0), "+" .. worth(t), "#ffd86a")
    sound.play("sell", t.at, 0.9)
    t.node:remove()
    return true
end
function aim(cell)
    local t = places[cell]
    if not t or t.kind == "lamp" then return false, "" end
    t.aim = t.aim % #book.aims + 1
    if t.kind == "glass" then put_out(t) end
    sound.play("click", nil, 0.5, 0.9 + t.aim * 0.12)
    return true
end
--- Whether the next wave can be called now.
function ready()
    return playing and not over and #queue == 0 and wave < #book.waves
end
function call()
    if not ready() then return false, if wave >= #book.waves then "THIS IS THE LAST WAVE" else "THIS WAVE IS STILL COMING" end
    if next_in > 1 then
        local bonus = math.floor(next_in)
        coins += bonus
        called += 1
        fx.words(gate + vec(3, 3, 0), "+" .. bonus, "#ffd86a")
        sound.play("coin", nil, 0.5)
    end
    wave += 1
    next_in = -1
    local boss_comes = false
    for _, g in book.waves[wave] do
        queue[#queue + 1] = { kind = g[1], left = g[2], gap = g[3], due = g[4], wave = wave }
        boss_comes = boss_comes or book.foes[g[1]].boss
    end
    alive[wave] = 0
    sound.play("horn", nil, 0.6, if boss_comes then 0.75 else 1)
    screen.say(if boss_comes then "THE GROUND SHAKES" else `WAVE {wave}`, if boss_comes then "#ff8ad0" else "#ffd86a")
    return true
end
function faster()
    speed = speed % 3 + 1
    sound.play("click", nil, 0.5, 0.8 + speed * 0.15)
end
function stop()
    held = not held
    hold_words = if held then "GO ON" else "STOP TIME"
    sound.play("click", nil, 0.5, if held then 0.7 else 1.1)
end

---- Begin and end ----

local function stars_of()
    if lives >= way.lives then return 3 end
    return if lives * 2 >= way.lives then 2 else 1
end
function finish(won)
    if over then return end
    over = true
    sound.play(if won then "win" else "lose")
    sound.song(if won then "dusk" else "")
    local stars = if won then stars_of() else 0
    local best = save.get("best", {})
    if stars > (best[level] or 0) then
        best[level] = stars
        save.set("best", best)
    end
    save.best("fallen", fallen)
    run(function()
        if won then
            for i = 1, 12 do
                fx.burst(hearth.at + vec(random(-6, 4), random(3, 7), random(-5, 5)), pick({ "#ffd86a", "#ff8a5a", "#8affc8", "#c08aff" }), 40, 6)
                sound.play("boom", hearth.at, 0.2, random(1.4, 2))
                wait(0.22)
            end
        else
            hearth:find("Flames").on = false
            glow:tween("power", 40, 1.5)
            wait(2)
        end
        end_title = if won then "THE FIRE STILL BURNS" else "THE FIRE HAS GONE OUT"
        end_how = `{way.title}   WAVE {wave} OF {#book.waves}`
        end_count = `{fallen} FELL, {built} TOWERS, {called} WAVES CALLED EARLY`
        end_time = `{math.floor(took / 60)} MIN {math.floor(took % 60)} S`
        for i = 1, 3 do self:find("Star " .. i).sprite = if i <= stars then "star" else "no_star" end
        self:find("End").open = true
        self:find("Screen").hidden = true
    end)
    -- (Whoever watches from outside is told too.)
    self:send("done", won, stars)
end
--- Begins a game: "easy", "normal" or "hard".
function begin(how)
    if playing then return end
    level, way = how, book.ways[how]
    coins, lives, wave, speed, held = way.coins, way.lives, 0, 1, false
    self:find("Main menu").open = false
    self:find("Screen").hidden = false
    self:find("Plots").hidden = false
    playing = true
    next_in = -1
    screen.say("BUILD, THEN LET THEM COME", "#ffd86a")
end
signal("done", "The game is over: whether it is won, and how many stars it is worth.")

function start()
    local best = save.get("best", {})
    local function words(id) return if best[id] then `{best[id]} OF 3 STARS` else "" end
    easy_best, normal_best, hard_best = words("easy"), words("normal"), words("hard")
    for name, id in { Easy = "easy", Normal = "normal", Hard = "hard" } do
        self:find(name):on("press", function() begin(id) end)
    end
    self:find("Again"):on("press", function()
        book.at_once = level
        world.again()
    end)
    self:find("Menu"):on("press", function() world.again() end)
    self:find("Next"):on("press", function() call() end)
    self:find("Speed"):on("press", function() faster() end)
    self:find("Hold"):on("press", function() stop() end)
    if book.at_once then
        local how = book.at_once
        book.at_once = nil
        begin(how)
    end
end

---- Every step ----

local function waves(dt)
    took += dt
    local out = #queue > 0
    for _, q in queue do
        q.due -= dt
        if q.due <= 0 then
            q.due = q.gap
            q.left -= 1
            come(q.kind, q.wave)
            if q.left <= 0 then q.gone = true end
        end
    end
    sweep(queue)
    if out and #queue == 0 and wave < #book.waves then next_in = book.BETWEEN end
    if next_in > 0 then
        next_in -= dt
        if next_in <= 0 then call() end
    end
    -- A wave of which nobody is left is paid for.
    for n = 1, wave do
        if paid[n] or alive[n] ~= 0 or (n == wave and #queue > 0) then continue end
        paid[n] = true
        local bonus = 18 + n * 3
        for _, t in towers do
            if t.kind == "lamp" then
                local brings = book.towers.lamp.brings[t.level]
                bonus += brings
                fx.words(t.at + vec(0, 3, 0), "+" .. brings, "#ffd86a")
            end
        end
        coins += bonus
        if n < #book.waves then screen.say(`WAVE {n} IS OVER   +{bonus} COINS`, "#8affb0") end
        sound.play("coin", nil, 0.6)
    end
    if wave == #book.waves and #queue == 0 and #foes == 0 then finish(true) end
end
local function near_angle(from, to, most)
    local off = (to - from + 180) % 360 - 180
    return from + math.clamp(off, -most, most)
end
--- Nodes show what the numbers have become.
local function show(dt)
    local fast = dt * speed
    for _, f in foes do
        local node, at = f.node, f.at
        if f.ahead then
            local want = math.deg(math.atan2(-f.ahead.x, -f.ahead.z))
            f.yaw = if f.yaw then near_angle(f.yaw, want, 420 * fast) else want
            node.turn = vec(0, f.yaw, 0)
            node.at = at
            node.hidden = false
        end
        -- White for a moment when hit, blue while slowed.
        local look = if f.lit > 0 then 2 elseif f.slow_left > 0 then 1 else 0
        if look ~= f.look then
            f.look = look
            node.glow = if look == 2 then 1.3 else SHINE
            node.color = if look == 1 then "#8ad0ff" else "#ffffff"
        end
        f.lit -= dt
        if f.life < f.most and not f.k.boss then
            local bar = f.bar
            if not bar then
                bar = take_bar(0.5 + f.k.wide)
                f.bar = bar
            end
            if f.shown ~= f.life then
                f.shown = f.life
                local k = math.max(0.02, f.life / f.most)
                bar.fill.scale = vec(bar.wide * k, 0.11, 0.02)
                bar.fill.own_at = vec(-bar.wide * (1 - k) / 2, 0, 0.03)
                bar.fill.color = if k > 0.6 then "#6ae05a" elseif k > 0.3 then "#ffc83a" else "#ff4a3a"
            end
            bar.node.at = at + vec(0, f.k.tall + 0.25, 0)
        end
    end
    for _, s in shots do
        if s.gone then continue end
        s.node.at = s.at
        if s.kind ~= "bomb" then s.node:look_at(s.to, true) end
    end
    turn += fast
    for _, t in towers do
        local head = t.head
        if t.kick > 0 then
            t.kick = math.max(0, t.kick - fast * 5)
            local back = t.kick * t.kick
            head.own_at = vec(0, t.neck - (if t.kind == "mortar" then 0.22 * back else 0), 0) + (if t.kind == "bow" then vec(math.sin(math.rad(t.yaw)), 0, math.cos(math.rad(t.yaw))) * (0.24 * back) else vec(0, 0, 0))
            if t.kind == "frost" or t.kind == "storm" then head.scale = vec(1, 1, 1) * TALL * (1 + 0.25 * back) end
        end
        if t.kind == "frost" or t.kind == "storm" or t.kind == "lamp" then
            t.yaw += fast * (if t.kind == "storm" then 90 else 34)
            head.turn = vec(0, t.yaw, 0)
            if t.kick <= 0 then head.own_at = vec(0, t.neck + math.sin(turn * 2 + t.cell) * 0.05, 0) end
        elseif t.f and not t.f.gone then
            local way = t.f.at - t.at
            t.yaw = near_angle(t.yaw, math.deg(math.atan2(-way.x, -way.z)), 540 * fast)
            head.turn = vec(0, t.yaw, 0)
        end
        if t.ray and t.burns and not t.burns.gone then
            local from, to = muzzle(t), middle(t.burns)
            local thick = (0.05 + 0.13 * t.heat) * (0.9 + 0.2 * math.sin(turn * 40)) * (0.8 + t.level * 0.2)
            t.ray.at = from
            t.ray:look_at(to, true)
            t.ray.scale = vec(thick, thick, from:far(to))
            t.ray.color = lerp(color("#ffd23a"), color("#ff5a2a"), t.heat)
            t.ray.glow = 1.5 + t.heat * 4
            t.sparks = (t.sparks or 0) - dt
            if t.sparks <= 0 then
                t.sparks = 0.16
                if heard(1) then fx.burst(to, "#ffc04a", 2 + math.floor(t.heat * 5), 3) end
                if heard(2) then sound.play("glass", t.at, 0.14 + 0.14 * t.heat, 0.8 + t.heat * 0.6) end
            end
        end
    end
end
local function words()
    local out = #queue > 0
    wave_words = if wave == 0 then "WAVE 1 COMES" elseif wave >= #book.waves then "THE LAST WAVE" else `WAVE {wave} OF {#book.waves}`
    local comes = book.waves[math.min(#book.waves, wave + 1)]
    local list, who = {}, self:find("Who")
    for i, g in comes do list[i] = `{g[1]}*{g[2]}` end
    who.many = #list
    who.hidden = wave >= #book.waves
    coming = table.concat(list, " | ")
    -- (What is said of them is about somebody who has not been here yet, if there is one.)
    local news = comes[#comes][1]
    for i = #comes, 1, -1 do if not met[comes[i][1]] then news = comes[i][1] end end
    hint = if wave >= #book.waves then "" else `NEXT: {book.foes[news].name}. {book.foes[news].hint}`
    next_words = if wave == 0 then "BEGIN" elseif out then "THEY COME" elseif next_in > 0 then `CALL +{math.floor(next_in)}` else "NO MORE"
    self:find("Next").on = ready()
    tip = if held then "TIME STANDS STILL. YOU CAN BUILD" elseif wave == 0 and built == 0 then "BUILD BESIDE THE ROAD" elseif wave == 0 then "PRESS [next] WHEN YOU ARE READY" else ""
    if boss then boss_life = boss.life / boss.most end
    sound.heat(math.clamp(0.15 + #foes / 45 + (if boss then 0.4 else 0), 0, 1))
end

-- Where the eye is: low and near the hall behind the menu, over all of it in the game.
local view, beat = 0, 0
local LOW, HIGH = { vec(9, 9, 22), vec(8, 0.5, 0) }, { vec(0.8, 31.5, 24.6), vec(0.8, 0, 1.2) }
local function look(dt)
    view = if playing then math.min(1, view + dt / 1.8) else 0
    local k = view * view * (3 - 2 * view)
    local t = world.time()
    local low = LOW[1] + vec(math.sin(t * 0.11) * 5, math.sin(t * 0.17), math.cos(t * 0.13) * 2)
    eye.at = lerp(low, HIGH[1], k)
    eye:look_at(lerp(LOW[2], HIGH[2], k), true)
end
function tick(dt)
    if view < 1 or not playing then look(dt) end
    swirl.turn = vec(world.time() * 70, 0, 0)
    noise_left = math.min(14, noise_left + dt * 160)
    if not playing then return end
    if not held then
        for _ = 1, if over then 1 else speed do
            if not over then waves(STEP) end
            if over and lives <= 0 then break end
            walk(STEP)
            guard(STEP)
            fly(STEP)
            for _, s in shots do if s.gone then give(s.kind, s.node) end end
            sweep(shots)
            sweep(foes)
        end
        show(dt)
    end
    beat -= dt
    if beat <= 0 then
        beat = 0.1
        words()
    end
end
