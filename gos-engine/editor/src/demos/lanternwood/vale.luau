--- The land above: the hours of the day, the lanterns, and what the music does.
local book = use("book")
local HOURS = {
    { look = "day", seconds = 150, sun = 1.25, high = 40, lamps = 0 },
    { look = "dusk", seconds = 70, sun = 1, high = 9, lamps = 1 },
    { look = "night", seconds = 110, sun = 1, high = 48, lamps = 1 },
}
local sky = self:find("Sky")

local function lamps(on)
    for _, l in world.all("lanterns") do
        l:find("Light"):tween("power", on * 260, 2)
        l:find("Flame"):tween("glow", on * 5, 2)
        l:find("Flame"):tween("color", color(if on > 0 then "#ffd8a0" else "#4a4650"), 2)
    end
end
function start()
    local lit = book.data.quests.king == true
    lamps(if lit then 1 else 0)
    -- (Somebody may have run off in the middle of the end.)
    if lit and not book.data.got.won then run(shine) end
    if save.get("seen") == nil then
        save.set("seen", true)
        wait(1.5)
        screen.say("LANTERNWOOD", "gold")
        wait(3)
        screen.say("SPEAK TO OLD MARN BY THE WELL", "white")
    end
    run(function()
        while true do
            for _, h in HOURS do
                -- The light goes down, the sky changes, the light comes back.
                sky:tween("sun", 0.15, 3)
                wait(3)
                sky.look, sky.sun_height = h.look, h.high
                sky:tween("sun", h.sun, 4)
                if lit or book.data.quests.king == true then lamps(h.lamps) end
                if h.look == "night" and book.data.quests.king ~= true then
                    screen.say("NIGHT FALLS, AND NO LANTERN BURNS", "#8a9ad0")
                end
                wait(h.seconds)
            end
        end
    end)
    -- The drums come in when somebody is hunted.
    every(0.7, function()
        local danger = 0
        for _, h in world.all("players") do
            danger = math.max(danger, #world.near(h.at, 11, "foes"))
        end
        sound.heat(math.min(1, danger / 3))
    end)
end
--- The end of the story: every lantern, one after the other.
function shine()
    sky.look, sky.sun_height = "night", 48
    for _, l in world.all("lanterns") do
        l:find("Light"):tween("power", 260, 0.6)
        l:find("Flame"):tween("glow", 5, 0.6)
        l:find("Flame"):tween("color", color("#ffd8a0"), 0.6)
        sound.play("bell", l.at)
        fx.burst(l.at + vec(0, 3, 0), "#ffc47a", 40, 4)
        wait(0.3)
    end
    sound.play("win")
    wait(2)
    book.data.got.won = true
    book.keep()
    game.win("THE LANTERNS BURN AGAIN")
end
