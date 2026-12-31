--- The race: rivals, the start, places, and the finish.
laps = export("laps", 3, "How often round.", 1, 50)
local rivals = export("rivals", 5, "Cars of the engine's own, less one for every further player.", 0, 12)
local names = { "FERN", "OTTO", "MIRA", "BOLT", "JUNO", "PIP", "RUST", "ODA", "KIP", "LUX", "TAMA", "NOX" }
local inks = { "#4ac8ff", "#8aff5a", "#ff5ac8", "#ffd23c", "#a87aff", "#ff8a4a", "#5affc8", "#e8e8f0", "#4a7aff", "#c8ff4a", "#ff4a5a", "#c8a07a" }
going = false
big = ""
local track = use("track")
local over = false
local list = {}

--- Rivals at the start: how many there are depends on who came.
local function line_up(people)
    for i = 1, math.max(0, rivals - people + 1) do
        local k = (#track.road - 1 - math.floor((i - 1) / 2)) % #track.road + 1
        local at, to = track.road[k], track.road[k % #track.road + 1]
        local across = (to - at):unit():cross(vec(0, 1, 0))
        local car = world.spawn("rival", at + across * (if i % 2 == 0 then 2 else -2) + vec(0, 0.4, 0))
        car.name = names[(i - 1) % #names + 1]
        car:look_at(to)
        car:find("Look").color = color(inks[(i - 1) % #inks + 1])
        car.skill = 0.87 + i * 0.022
    end
end
--- At the desk: as they stand for one who plays alone.
function preview() line_up(1) end

function start()
    while #players() == 0 do wait(0) end
    line_up(#players())
    for i = 3, 1, -1 do
        big = tostring(i)
        sound.play("click", nil, 1, 0.8)
        wait(0.8)
    end
    big = "GO"
    going = true
    sound.play("power")
    sound.heat(1)
    after(1, function() big = "" end)
    local first = nil
    while true do
        wait(0.1)
        list = world.all("cars")
        table.sort(list, function(a, b)
            if a.done and b.done then return a.done < b.done end
            if a.done or b.done then return a.done ~= false end
            return a.along > b.along
        end)
        local racing = 0
        for i, car in list do
            if not car.done and car.along >= laps * #track.road then
                car.done = world.time()
                first = first or car
                if car.player then
                    sound.play("win")
                    car.player:say(`{i}. PLACE`, "gold")
                    fx.burst(car.at + vec(0, 2, 0), "gold", 40, 8)
                end
            end
            car.place = `{i}.`
            if car.player and not car.done then racing += 1 end
        end
        if racing == 0 and #players() > 0 and not over then
            over = true
            wait(2)
            local best = 99
            for i, car in list do if car.alive and car.player then best = math.min(best, i) end end
            local t = world.time() - 2.4
            save.best("wins", if best == 1 then save.get("wins", 0) + 1 else 0)
            if best <= 3 then game.win(`{best}. PLACE`) else game.lose(`{best}. PLACE. THE FIRST THREE COUNT`) end
            return
        end
    end
end
