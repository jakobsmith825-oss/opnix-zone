--- Something that lies about, and goes to whoever comes near.
local isle = world.find("Isle")
local ground = isle:find("Ground")
local cube, card = self:find("Cube"), self:find("Card")
local item, many, age, falls = nil, 1, 0, 0

--- Says what it is.
function show(what, how_many)
    item, many = what, how_many
    local block = isle:is_cube(what)
    cube.hidden, card.hidden = not block, block
    if block then cube.model = "cube_" .. what else card.sprite = what end
    self.at += vec(random(-0.2, 0.2), 0, random(-0.2, 0.2))
    falls = 2.4
end
function tick(dt)
    if not item then return end
    age += dt
    local look = self:find("Look")
    look.own_turn = vec(0, age * 70, 0)
    look.own_at = vec(0, 0.06 + math.sin(age * 2.4) * 0.05, 0)
    local near = if age > 0.45 then world.near(self.at, 2.0, "players")[1] else nil
    if near and near.here and not near.fallen then
        local to = near.at + vec(0, 0.9, 0)
        self.at = approach(self.at, to, dt * (6 + age))
        if self.at:far(to) < 0.5 then
            local left = near:gain(item, many)
            if left < many then sound.play("pop", self.at, 0.5, random(0.9, 1.3)) end
            many = left
            if left == 0 then self:remove() item = nil return end
            age = -2
        end
        return
    end
    falls -= 16 * dt
    local to = self.at + vec(0, falls * dt, 0)
    local below = ground:tile(ground:cell(to - vec(0, 0.05, 0)))
    if below == "water" then falls = math.min(falls + 24 * dt, 0.8) end
    if falls < 0 and below and below ~= "water" and isle:solid(below) then
        falls = 0
    else self.at = to end
    if age > 240 or self.at.y < -5 then self:remove() end
end
