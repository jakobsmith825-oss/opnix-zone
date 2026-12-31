--- The watchman: shoots, reloads, runs, falls, and stands up again with the next wave.
local FULL = export("full", 24, "Shots until it has to be reloaded.", 1, 200)
local hits = export("hits", 14, "How much one shot hurts.", 1, 500)
local rifle = self:find("Rifle")
local rest_at = rifle.own_at

health, rounds, tip = 100, FULL, ""
fallen = false
local ready, loading, steps, kick, hurt_at = 0, false, 0, 0, 0
local usual = self.speed

local function load()
    if loading or rounds == FULL then return end
    loading = true
    rifle.clip = "load"
    sound.play("load", self.at, 0.7)
    wait(1.3)
    rifle.clip = ""
    rounds, loading = FULL, false
end
local function fire()
    rounds -= 1
    ready = 0.11
    kick = 1
    rifle.clip = ""
    rifle.clip = "fire"
    local from = self.at + vec(0, 1.55, 0)
    local wild = if self.velocity:flat():length() > 3 then 0.03 else 0.008
    local way = (self.player.look + vec(random(-wild, wild), random(-wild, wild), random(-wild, wild))):unit()
    local hit = world.ray(from + way * 0.4, way, 70)
    local to = if hit then hit.at else from + way * 70
    -- The barrel is a little to the right of the eye.
    local right = way:cross(vec(0, 1, 0)):unit()
    local mouth = from + way * 1.4 + right * 0.26 - vec(0, 0.2, 0)
    fx.beam(mouth, to, "#a8ecff")
    fx.flash(mouth, "#ffe0a0", 0.35)
    sound.play("rifle", mouth, 0.55, random(0.94, 1.06))
    self.player:rumble(0.35, 0.06)
    self.player:shake(0.07)
    if not hit then return end
    if hit.node and hit.node:is("foes") then
        local head = hit.at.y > hit.node.at.y + 1.42
        hit.node:hurt(if head then hits * 2 else hits, hit.at, head)
        fx.burst(hit.at, "#ff8a3a", 8, 5)
    else
        fx.burst(hit.at, "#d0c8c0", 5, 3)
        fx.puff(hit.at, "#807870", 2, 0.2)
    end
end
function tick(dt)
    ready -= dt
    hurt_at += dt
    kick = approach(kick, 0, dt * 9)
    if fallen then return end
    local going = self.velocity:flat():length()
    steps += going * dt
    -- The rifle swings with the steps and jumps back with a shot.
    rifle.own_at = rest_at + vec(math.sin(steps * 1.5) * 0.012, math.abs(math.cos(steps * 1.5)) * 0.012, kick * 0.07)
    if self.grounded and steps % 2.6 < going * dt then sound.play("step", self.at, 0.3) end
    self.speed = if self.player:held("run") and not self.player:held("fire") then usual * 1.45 else usual
    if self.player:held("fire") and ready <= 0 and not loading then
        if rounds > 0 then fire() else run(load) end
    end
    if self.player:hit("load") then run(load) end
    tip = if loading then "" elseif rounds <= 5 then "[load] RELOAD" else ""
    -- What does not hurt for a while heals.
    if hurt_at > 5 and health < 100 then health = math.min(100, math.ceil(health + dt * 12)) end
end
function landed(speed) if speed > 5 then sound.play("land", self.at, 0.5) end end
function hurt(much, from)
    if fallen then return end
    health = math.max(0, health - much)
    hurt_at = 0
    sound.play("hurt", self.at, 0.7)
    self.player:flash("red", 0.45)
    self.player:shake(0.7)
    self.player:rumble(0.7, 0.2)
    if health <= 0 then
        fallen = true
        tip = "YOU ARE DOWN. YOU STAND UP WITH THE NEXT WAVE"
        self.speed = 0
        rifle.hidden = true
        world.find("Yard"):check()
    end
end
function rise()
    health, rounds = 100, FULL
    fallen = false
    rifle.hidden = false
    self.speed = usual
end
