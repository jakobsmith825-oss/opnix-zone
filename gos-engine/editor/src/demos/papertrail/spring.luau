--- Throws up whoever lands on it.
function enter(who)
    who.velocity = vec(who.velocity.x, 19, 0)
    sound.play("power", self.at, 0.5, 1.5)
    fx.ring(self.at, "#ff8a7a", 1.5)
    who.player:rumble(0.3, 0.1)
end
