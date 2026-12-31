--- The hero. Runs and jumps by itself (the model has movements of those names); the rest is here.
local bite = export("bite", 6, "How much a strike hurts.", 1, 100)
local reach = export("reach", 1.9, "How far from its middle the sword still meets something.", 0.5, 5)
local look = self:find("Look")

health, tip = 100, ""
fallen = false
local ready, busy = 0, false

--- The nearest lever that is still up.
local function lever()
    for _, l in world.near(self.at, 2.2, "levers") do
        if not l.done then return l end
    end
end

--- Takes hold of a lever and pulls it down. The hand stays on the knob, wherever it goes.
local function pull(l)
    busy = true
    local usual = self.speed
    self.speed = 0
    self.at = l:out(vec(0.17, 0, -0.56))
    self:look_at(l)
    look:aim("head", l.at + vec(0, 1, 0))
    while self.player:held("use") and not l.done do
        l:pulled(1 / 30)
        look:reach("hand_left", l:knob())
        self:look_at(l)
        wait(1 / 30)
    end
    look:reach("hand_left")
    look:aim("head")
    self.speed = usual
    busy = false
end

function start()
    self:find("Sword").hidden = false
    -- Feet and blows are marked in the movements. Here they are heard and felt.
    look:on("cue", function(name, clip)
        if name == "step" then
            sound.play("step", self.at, 0.3)
            fx.puff(self.at, "#8a8278", 2, 0.16)
        elseif name == "hit" then
            local at = self:out(vec(0, 0.9, -1.1))
            for _, foe in world.near(at, reach + 1.4, "foes") do
                foe:hurt(bite, at)
                self.player:rumble(0.6, 0.12)
                self.player:shake(0.25)
            end
        end
    end)
end

function tick(dt)
    ready -= dt
    if fallen or busy then return end
    local l = lever()
    tip = if l then "HOLD [use] TO PULL THE LEVER" else ""
    if l and self.player:hit("use") then run(pull, l) return end
    if self.player:hit("strike") and ready <= 0 then
        ready = 0.42
        -- Only the arm strikes. The legs go on with what they do.
        look:play("attack", "arm_right", 1.35)
        look:bend("arm_left", vec(20, 0, -20))
        after(0.3, function() look:bend("arm_left") end)
        sound.play("swing", self.at, 0.7, random(0.9, 1.1))
    end
    -- The head follows the dragon when it is near.
    local foe = world.near(self.at, 16, "foes")[1]
    if foe and foe.awake then look:aim("head", foe.at + vec(0, 3, 0)) else look:aim("head") end
end

function jumped() sound.play("jump", self.at, 0.5) end
function landed(speed) if speed > 5 then sound.play("land", self.at, 0.5) end end

function hurt(much, from)
    if fallen then return end
    health = math.max(0, health - much)
    look:play("hurt")
    self.velocity = (self.at - from):flat():unit() * 6 + vec(0, 4, 0)
    sound.play("hurt", self.at)
    self.player:flash("red", 0.4)
    self.player:shake(0.8)
    self.player:rumble(0.8, 0.25)
    if health > 0 then return end
    fallen = true
    tip = "YOU ARE DOWN"
    self.speed = 0
    look.clip = "fall"
    world.find("Court"):check()
end
--- A friend still stands: up again.
function rise()
    fallen, health = false, 60
    look.clip = ""
    self.speed = 6.4
end
