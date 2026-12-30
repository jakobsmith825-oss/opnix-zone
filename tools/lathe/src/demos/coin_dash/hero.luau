--- The player: runs, jumps twice, dashes, and starts again where it last stood safely.
local rush = export("rush", 17, "How fast a dash is, in metres a second.", 5, 40)
local rest = export("rest", 0.8, "Seconds until the next dash.", 0, 5)

coins = 0
local ready = 0
local safe = self.at
local steps = 0

function start()
    self.player.coins = 0
end

function tick(dt)
    ready -= dt
    if self.grounded then
        safe = self.at
        -- A step is heard every so many metres.
        steps += self.velocity:flat():length() * dt
        if steps > 2.3 then
            steps = 0
            sound.play("step", self.at, 0.35)
        end
    end
    if self.player:hit("dash") and ready <= 0 then
        ready = rest
        self:push(self.ahead * rush + vec(0, 3, 0))
        sound.play("dash", self.at)
        self.player:rumble(0.4, 0.12)
        self:find("Trail").on = true
        after(0.35, function() self:find("Trail").on = false end)
    end
end

function jumped()
    sound.play("jump", self.at)
    fx.puff(self.at, "white", 5, 0.25)
end

function landed(speed)
    if speed > 6 then
        sound.play("land", self.at, math.min(speed / 20, 1))
        fx.puff(self.at, "#d8c8a0", 8, 0.35)
        self.player:rumble(math.min(speed / 40, 0.6), 0.1)
    end
end

--- Somebody took a coin.
function got()
    coins += 1
    self.player.coins = coins
end

--- A slime has bitten: thrown back, and a few coins are gone.
function hurt(from)
    local away = (self.at - from):flat():unit()
    self.velocity = away * 9 + vec(0, 7, 0)
    coins = math.max(0, coins - 3)
    self.player.coins = coins
    sound.play("hurt", self.at)
    fx.burst(self.at + vec(0, 1, 0), "gold", 18, 5)
    self.player:shake(0.8)
    self.player:flash("red", 0.35)
end

function fell()
    self.at = safe + vec(0, 1.5, 0)
    self.velocity = vec(0, 0, 0)
    sound.play("lose", nil, 0.5)
    self.player:say("OOPS! BACK YOU GO", "white")
end
