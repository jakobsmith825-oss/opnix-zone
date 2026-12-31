--- Plays HEARTHROAD for the tests: builds where most of the road is in reach, a little of
--- everything, and makes it stronger when it can. What it is told: `how` hard, and whether it `builds`.
local how = export("how", "normal", "How hard it is.")
local builds = export("builds", true, "Whether it builds anything.")
won, stars, done = false, 0, false
local over, report = false, ""

local book = use("book")
local track = use("track")
--- What it builds, in this order; "up" makes the weakest of those with the best places stronger.
local PLAN = {
    "bow", "bow", "mortar", "frost", "up", "bow", "storm", "up", "mortar", "up", "glass", "up", "up", "lamp", "storm", "up", "up", "bow", "glass", "up", "up", "frost", "up", "up", "up", "mortar", "up", "up", "storm", "up", "up", "up", "glass", "up", "up", "up",
    "bow", "up", "up", "storm", "up", "up", "mortar", "up", "up", "glass", "up", "up", "bow", "up", "up", "storm", "up", "up",
}

--- The free place from which most of the road is in reach. Beacons go where most towers are.
local function best(keep, kind, mine)
    local reach = book.towers[kind].reach[1]
    local found, most = nil, -1
    for cell in track.free do
        if not keep:open_at(cell) then continue end
        local at, n = track.middle(cell), 0
        if kind == "lamp" then
            for _, c in mine do if track.middle(c):far(at) < reach then n += 1 end end
        else
            for i = 1, #track.way, 4 do if track.way[i]:far(at) < reach then n += 1 end end
        end
        if n > most or (n == most and cell < found) then found, most = cell, n end
    end
    return found
end

function start()
    local keep = world.find("Keep")
    wait(0.5)
    keep:on("done", function(w, s) won, stars, over = w, s, true end)
    keep:begin(how)
    for _ = 1, 2 do keep:faster() end
    local mine, next, lost = {}, 1, keep.lives
    while not over do
        local thing = PLAN[next]
        if builds and thing then
            local did = false
            if thing == "up" then
                local weakest = nil
                for _, c in mine do
                    local t = keep:tower(c)
                    if t.level < 3 and (not weakest or t.level < weakest.level) then weakest = t end
                end
                did = not weakest or keep:upgrade(weakest.cell)
            else
                local c = best(keep, thing, mine)
                did = keep:build(thing, c)
                if did then mine[#mine + 1] = c end
            end
            if did then next += 1 continue end
        end
        if keep.wave == 0 then keep:call() end
        if keep.lives ~= lost then
            report ..= ` wave {keep.wave}: {keep.lives}`
            lost = keep.lives
        end
        wait(0.25)
    end
    print(`{how}: won {won}, {stars} stars, wave {keep.wave}, lives {keep.lives}, coins left {keep.coins}, plan {next - 1} of {#PLAN};{report}`)
    wait(0.1)
    done = true
end
