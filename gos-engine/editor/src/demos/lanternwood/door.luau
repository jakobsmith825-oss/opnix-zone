--- A slab that goes into the ground. With a key: whoever has it opens it by hand.
local key = export("key", "", "What opens it. Empty: only another script does.")
local begins = export("begins", true, "Whether it is shut at first.")
local up = self.at
hint = "OPEN THE DOOR"

function start()
    if not begins then self.at = up - vec(0, 4.2, 0) end
    if key ~= "" then self:join("usable") end
end
function open()
    self:join("usable", false)
    sound.play("door", self.at)
    fx.puff(self.at, "#8a8498", 20, 0.6)
    self:tween("at", up - vec(0, 4.2, 0), 1.6, "in")
end
function shut()
    sound.play("door", self.at)
    self:tween("at", up, 0.5, "in")
end
function used(hero)
    if use("book").data.got[key] then
        open()
    else
        hero.player:say("IT WANTS A KEY", "#b0b8d0")
        sound.play("no", self.at)
    end
end
