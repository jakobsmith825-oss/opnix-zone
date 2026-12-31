--- What everything is: how hard it is to dig, what it leaves, what can be made of it.

--- Blocks: seconds to dig by hand, the tool that is quicker, how good that has to be to get
--- anything (1 wood, 2 stone, 3 iron, 4 sunstone), what it leaves, how it sounds.
blocks = {
    turf = { hard = 0.8, tool = "spade", drop = "soil", sound = "soil" },
    heath = { hard = 0.8, tool = "spade", drop = "soil", sound = "soil" },
    snow = { hard = 0.8, tool = "spade", drop = "soil", sound = "sand" },
    soil = { hard = 0.7, tool = "spade", sound = "soil" },
    sand = { hard = 0.6, tool = "spade", sound = "sand", falls = true },
    gravel = { hard = 0.8, tool = "spade", sound = "sand", falls = true },
    clay = { hard = 0.9, tool = "spade", sound = "soil" },
    stone = { hard = 3.2, tool = "pick", need = 1, drop = "rubble", sound = "stone" },
    rubble = { hard = 3.0, tool = "pick", need = 1, sound = "stone" },
    smooth = { hard = 3.0, tool = "pick", need = 1, sound = "stone" },
    slab = { hard = 2.4, tool = "pick", need = 1, sound = "stone" },
    brick = { hard = 3.0, tool = "pick", need = 1, sound = "stone" },
    white = { hard = 2.4, tool = "pick", need = 1, sound = "stone" },
    red = { hard = 2.4, tool = "pick", need = 1, sound = "stone" },
    coal_ore = { hard = 3.6, tool = "pick", need = 1, drop = "coal", sound = "stone" },
    copper_ore = { hard = 4.0, tool = "pick", need = 2, drop = "copper", sound = "stone" },
    iron_ore = { hard = 4.4, tool = "pick", need = 2, drop = "iron", sound = "stone" },
    sunstone_ore = { hard = 5.0, tool = "pick", need = 3, drop = "sunstone", sound = "glass" },
    log = { hard = 2.4, tool = "axe", sound = "wood" },
    pine = { hard = 2.4, tool = "axe", sound = "wood" },
    birch = { hard = 2.2, tool = "axe", sound = "wood" },
    planks = { hard = 1.8, tool = "axe", sound = "wood" },
    stairs = { hard = 1.6, tool = "axe", sound = "wood" },
    fence = { hard = 1.4, tool = "axe", sound = "wood" },
    leaves = { hard = 0.3, drop = "", chance = { sapling = 0.10, stick = 0.10 }, sound = "leaf" },
    needles = { hard = 0.3, drop = "", chance = { sapling = 0.10, stick = 0.10 }, sound = "leaf" },
    gold = { hard = 0.3, drop = "", chance = { sapling = 0.10, stick = 0.10 }, sound = "leaf" },
    glass = { hard = 0.5, sound = "glass" },
    moss_block = { hard = 0.6, sound = "leaf" },
    workbench = { hard = 1.6, tool = "axe", sound = "wood", use = "bag" },
    kiln = { hard = 3.0, tool = "pick", sound = "stone", use = "bag" },
    chest = { hard = 1.6, tool = "axe", sound = "wood", use = "chest" },
    bedroll = { hard = 0.5, sound = "leaf", use = "sleep" },
    door_low = { hard = 1.4, tool = "axe", drop = "door", sound = "wood", use = "door", other = 1 },
    door_high = { hard = 1.4, tool = "axe", drop = "door", sound = "wood", use = "door", other = -1 },
    door_low_open = { hard = 1.4, tool = "axe", drop = "door", sound = "wood", use = "door", other = 1 },
    door_high_open = { hard = 1.4, tool = "axe", drop = "door", sound = "wood", use = "door", other = -1 },
    torch = { hard = 0.1, sound = "wood", light = true },
    torch_wall = { hard = 0.1, drop = "torch", sound = "wood", light = true },
    lantern = { hard = 0.3, sound = "glass", light = true },
    great_lamp = { hard = 1.2, sound = "glass" },
    grass = { hard = 0.1, drop = "", chance = { seeds = 0.3 }, sound = "leaf", plant = true },
    flower_red = { hard = 0.1, sound = "leaf", plant = true },
    flower_blue = { hard = 0.1, sound = "leaf", plant = true },
    mushroom = { hard = 0.1, sound = "leaf" },
    sapling = { hard = 0.1, sound = "leaf", plant = true, grows = { 14, 30 } },
    bush = { hard = 0.3, sound = "leaf", plant = true, grows = { 10, 20, "bush_ripe" } },
    bush_ripe = { hard = 0.3, drop = "bush", chance = { berries = 1 }, sound = "leaf", plant = true, use = "pluck" },
    wheat_1 = { hard = 0.1, drop = "seeds", sound = "leaf", plant = true, grows = { 5, 9, "wheat_2" } },
    wheat_2 = { hard = 0.1, drop = "seeds", sound = "leaf", plant = true, grows = { 5, 9, "wheat_3" } },
    wheat_3 = { hard = 0.1, drop = "grain", many = 2, chance = { seeds = 1 }, sound = "leaf", plant = true },
    heartstone = { sound = "stone" },
    socket = { sound = "stone", use = "socket" },
}

--- How much hunger is stilled.
foods = { berries = 3, meat = 3, mushroom = 2, bread = 9, roast = 12 }

--- How good a tool of this is; and how much quicker, and harder a blow.
metals = { wood = 1, stone = 2, iron = 3, sun = 4 }
local QUICK = { 2.2, 3.6, 5.6, 9 }
local BLOWS = { blade = { 5, 7, 9, 13 }, axe = { 4, 5, 7, 9 } }
FIST = 2

--- What can be made, and of what. `at` is what has to stand near.
makes = {
    { "planks", 4, { any_log = 1 } },
    { "stick", 4, { planks = 2 } },
    { "workbench", 1, { planks = 4 } },
    { "torch", 4, { stick = 1, coal = 1 } },
    { "wood_pick", 1, { planks = 3, stick = 2 }, "workbench" },
    { "wood_axe", 1, { planks = 3, stick = 2 }, "workbench" },
    { "wood_spade", 1, { planks = 1, stick = 2 }, "workbench" },
    { "wood_blade", 1, { planks = 2, stick = 1 }, "workbench" },
    { "stone_pick", 1, { rubble = 3, stick = 2 }, "workbench" },
    { "stone_axe", 1, { rubble = 3, stick = 2 }, "workbench" },
    { "stone_spade", 1, { rubble = 1, stick = 2 }, "workbench" },
    { "stone_blade", 1, { rubble = 2, stick = 1 }, "workbench" },
    { "kiln", 1, { rubble = 8 }, "workbench" },
    { "chest", 1, { planks = 8 }, "workbench" },
    { "door", 1, { planks = 6 }, "workbench" },
    { "bedroll", 1, { moss = 3, planks = 3 }, "workbench" },
    { "iron_bar", 2, { iron = 2, coal = 1 }, "kiln" },
    { "copper_bar", 2, { copper = 2, coal = 1 }, "kiln" },
    { "glass", 4, { sand = 4, coal = 1 }, "kiln" },
    { "roast", 2, { meat = 2, coal = 1 }, "kiln" },
    { "bread", 1, { grain = 3 }, "kiln" },
    { "brick", 4, { clay = 4, coal = 1 }, "kiln" },
    { "smooth", 4, { rubble = 4, coal = 1 }, "kiln" },
    { "white", 8, { sand = 4, clay = 4 }, "kiln" },
    { "iron_pick", 1, { iron_bar = 3, stick = 2 }, "workbench" },
    { "iron_axe", 1, { iron_bar = 3, stick = 2 }, "workbench" },
    { "iron_spade", 1, { iron_bar = 1, stick = 2 }, "workbench" },
    { "iron_blade", 1, { iron_bar = 2, stick = 1 }, "workbench" },
    { "lantern", 1, { copper_bar = 2, torch = 1 }, "workbench" },
    { "fence", 4, { planks = 2, stick = 2 }, "workbench" },
    { "stairs", 4, { planks = 6 }, "workbench" },
    { "slab", 4, { smooth = 2 }, "workbench" },
    { "moss_block", 1, { moss = 4 } },
    { "red", 4, { white = 4, flower_red = 1 } },
    { "sun_pick", 1, { sunstone = 3, stick = 2 }, "workbench" },
    { "sun_axe", 1, { sunstone = 3, stick = 2 }, "workbench" },
    { "sun_spade", 1, { sunstone = 1, stick = 2 }, "workbench" },
    { "sun_blade", 1, { sunstone = 2, stick = 1 }, "workbench" },
    { "great_lamp", 1, { sunstone = 3, copper_bar = 4, glass = 4 }, "workbench" },
}

--- What one builds with who builds freely.
palette = {
    "turf", "heath", "snow", "soil", "sand", "gravel", "clay", "stone", "rubble", "smooth", "slab", "brick", "white", "red", "log", "pine", "birch", "planks", "stairs", "fence",
    "leaves", "needles", "gold", "moss_block", "glass", "torch", "lantern", "door", "chest", "bedroll", "workbench", "kiln", "grass", "flower_red", "flower_blue", "mushroom", "sapling", "bush", "seeds", "great_lamp",
}

local WOODS = { log = true, pine = true, birch = true }
--- Whether a thing will do for what a recipe asks.
function fits(item, asked) return item == asked or asked == "any_log" and WOODS[item] == true end

--- What a thing is called.
function called(item)
    if item == "any_log" then return "LOG" end
    local metal, kind = item:match("^(%a+)_(%a+)$")
    if metal and metals[metal] and kind ~= "bar" then return (if metal == "sun" then "SUNSTONE" else metal:upper()) .. " " .. kind:upper() end
    return (item:gsub("_", " ")):upper()
end

--- Of a tool: what kind, and how good. Nothing if it is none.
function tool(item)
    local metal, kind = (item or ""):match("^(%a+)_(%a+)$")
    if metal and metals[metal] and kind ~= "bar" then return kind, metals[metal] end
end

--- How many fit into one place.
function most(item) return if tool(item) or item == "great_lamp" then 1 else 99 end

--- Seconds to dig a block with what is in the hand, and whether it leaves anything.
function digs(tile, item)
    local b = blocks[tile]
    if not b or not b.hard then return nil, false end
    local kind, good = tool(item)
    local right = kind ~= nil and kind == b.tool
    local gives = (b.need or 0) == 0 or right and good >= b.need
    return b.hard / (if right then QUICK[good] else 1) * (if gives then 1 else 2.5), gives
end

--- How hard a blow with it is.
function blow(item)
    local kind, good = tool(item)
    return if kind and BLOWS[kind] then BLOWS[kind][good] else FIST
end
