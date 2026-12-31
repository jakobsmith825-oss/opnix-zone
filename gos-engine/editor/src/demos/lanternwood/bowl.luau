--- A bowl of oil with a sign on it. The crypt minds the order.
hint = "LIGHT IT"
function start()
    self:join("usable")
end
function burn(yes)
    self:find("Fire").on = yes
    self:find("Glow").power = if yes then 260 else 0
    self:join("usable", not yes)
end
function used(hero)
    burn(true)
    sound.play("fire", self.at, 0.6)
    fx.burst(self.at + vec(0, 1.2, 0), "#ff8a2a", 30, 4)
    world.find("Crypt"):bowl(self.name)
end
