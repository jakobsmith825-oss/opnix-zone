--- The way out, shut until the keeper is content.
local gone = false
function open()
    local door = self:find("Door")
    sound.play("power", self.at)
    for i = 1, 40 do
        door.at += vec(0, -3.2 / 40, 0)
        wait(0.02)
    end
end
function start()
    self:find("Out"):on("enter", function()
        if gone then return end
        gone = true
        sound.play("win")
        game.win("THE STORY GOES ON")
    end)
end
