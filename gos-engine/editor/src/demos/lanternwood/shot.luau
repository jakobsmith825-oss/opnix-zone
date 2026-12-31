--- Whatever flies and hits: arrows, fire, frost. Who shot it sets `who`, `power` and `prey`.
local magic = export("magic", "arrow", "What it does besides hurting: `fire` hits all around, `frost` slows, `arrow` nothing.")
local ink = export("ink", "white", "The color of its sparks.")
local lasts = export("lasts", 1.6, "Seconds until it is gone.", 0.1, 20)

who, power, prey = nil, 5, "foes"
local done = false

function start()
    self:remove(lasts)
end
function enter(other)
    if done or other == who then return end
    if other:is("players") or other:is("foes") then
        if not other:is(prey) then return end
    end
    done = true
    local at = self.at
    fx.burst(at, ink, 18, 5)
    if magic == "fire" then
        fx.blast(at, 1.2, "#ff8a2a")
        sound.play("boom", at, 0.6)
        for _, foe in world.near(at, 2.8, prey) do foe:hurt(power, at, who) end
    elseif other:is("breaks") then
        other:hurt(1, at, who)
    elseif other:is(prey) then
        other:hurt(power, at - self.velocity:unit(), who)
        if magic == "frost" and prey == "foes" and other.alive then other:chill(3.5) end
    end
    if magic == "frost" then fx.ring(at, ink, 2) end
    self:remove()
end
