--- A place where enemies live. It wakes when somebody comes near, and fills again when nobody has
--- been there for a while: a big land stays cheap that way.
local dweller = export("dweller", "mudling", "Who lives here.", "scene")
local many = export("many", 4, "How many.", 1, 30)
local wide = export("wide", 7, "How far around, in metres.", 0, 50)
local once = export("once", "", "For somebody who does not come back: the quest that ends with them.")
local WAKES = 45

local here = {}
function start()
    while true do
        local near = #world.near(self.at, WAKES, "players") > 0
        local alive = {}
        for _, f in here do
            if f.alive then table.insert(alive, f) end
        end
        here = alive
        if not near then
            for _, f in here do f:remove() end
            here = {}
        elseif #here == 0 then
            local gone = once ~= "" and (use("book").data.quests[once] == true or use("book").data.quests[once] == 1)
            if not gone then
                for i = 1, many do
                    local a = i / many * 6.28 + random(0, 0.6)
                    local at = self.at + vec(math.cos(a), 0, math.sin(a)) * random(0.3, 1) * (if many == 1 then 0 else wide)
                    table.insert(here, world.spawn(dweller, vec(at.x, (world.ground(at + vec(0, 12, 0)) or at.y) + 0.2, at.z), self))
                end
            end
            -- Cleared camps stay empty until everybody has gone.
            while #world.near(self.at, WAKES * 1.4, "players") > 0 do wait(2) end
            continue
        end
        wait(1)
    end
end
