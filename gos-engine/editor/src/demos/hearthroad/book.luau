--- All that can be looked up: what towers do, who comes, and in which order. Change a number here
--- and the game is another. Lengths are metres, times are seconds.

--- The towers, by the place they have on the screen. Every list in one holds a number for each size.
towers = {
    bow = { name = "BALLISTA", about = "QUICK. HITS THE ROAD AND THE SKY", price = { 50, 45, 95 }, reach = { 5.6, 6.3, 7.2 }, hits = { 9, 17, 19 }, rest = { 0.75, 0.68, 0.34 }, sky = true, road = true },
    mortar = { name = "MORTAR", about = "HITS MANY AT ONCE. NOTHING THAT FLIES", price = { 85, 75, 150 }, reach = { 6.6, 7.4, 8.4 }, hits = { 20, 38, 70 }, rest = { 2.3, 2.1, 1.8 }, wide = { 1.7, 2.0, 2.5 }, road = true },
    frost = { name = "FROST SPIRE", about = "SLOWS ALL WHO STAND TOGETHER", price = { 70, 60, 110 }, reach = { 5.0, 5.7, 6.4 }, hits = { 4, 8, 16 }, rest = { 1.3, 1.15, 0.95 }, wide = { 1.4, 1.8, 2.3 }, slow = { 0.35, 0.45, 0.55 }, holds = { 1.6, 2.1, 2.6 }, sky = true, road = true },
    storm = { name = "STORM COIL", about = "LIGHTNING THAT LEAPS TO THE NEXT", price = { 120, 100, 190 }, reach = { 5.0, 5.6, 6.4 }, hits = { 17, 28, 46 }, rest = { 1.5, 1.35, 1.15 }, leaps = { 3, 4, 6 }, sky = true, road = true },
    glass = { name = "SUNGLASS", about = "HOTTER THE LONGER IT HOLDS ONE. MELTS PLATES", price = { 140, 120, 220 }, reach = { 5.4, 6.0, 6.8 }, hits = { 11, 20, 36 }, rest = { 0.1, 0.1, 0.1 }, melts = true, sky = true, road = true },
    lamp = { name = "BEACON", about = "TOWERS BESIDE IT HIT HARDER. BRINGS COINS", price = { 90, 80, 150 }, reach = { 4.3, 5.0, 6.2 }, helps = { 0.25, 0.4, 0.6 }, brings = { 8, 14, 24 } },
}
order = { "bow", "mortar", "frost", "storm", "glass", "lamp" }
--- How a tower chooses.
aims = { "FIRST", "STRONGEST", "NEAREST" }
--- So much of what a tower has cost comes back when it is sold.
SELLS = 0.7
--- A sunglass gets so many times as hot, in so many seconds.
HOTTEST, HEATS = 4, 3.5

--- Those who come: `life`, `speed`, what the `plates` keep off each hit, the `coins` they leave, and
--- how much of the hearth they put out (`bite`). `tall` is how high over them their bar is.
foes = {
    shade = { name = "SHADES", life = 34, speed = 1.9, plates = 0, coins = 5, bite = 1, tall = 1.9, wide = 0.45, ink = "#8a5ad0", hint = "THEY JUST WALK" },
    hound = { name = "HOUNDS", life = 26, speed = 3.7, plates = 0, coins = 4, bite = 1, tall = 1.5, wide = 0.45, ink = "#e8603a", hint = "QUICK. FROST HOLDS THEM" },
    mite = { name = "MITES", life = 11, speed = 2.7, plates = 0, coins = 1, bite = 1, tall = 0.9, wide = 0.25, ink = "#9ad83a", hint = "SO MANY. MORTARS AND STORMS LIKE THAT" },
    shell = { name = "SHELLS", life = 105, speed = 1.35, plates = 6, coins = 9, bite = 2, tall = 1.8, wide = 0.6, ink = "#6a8ab8", hint = "PLATES STOP SMALL HITS. BURN OR BOMB THEM" },
    moth = { name = "MOTHS", life = 38, speed = 2.1, plates = 0, coins = 6, bite = 1, tall = 0.9, wide = 0.5, flies = true, ink = "#f8c8f0", hint = "THEY FLY STRAIGHT TO THE FIRE. MORTARS MISS THEM" },
    mender = { name = "MENDERS", life = 80, speed = 1.7, plates = 0, coins = 9, bite = 1, tall = 2.3, wide = 0.45, ink = "#4ae08a", heals = 0.14, hint = "THEY HEAL THE OTHERS. STRONGEST FIRST" },
    brood = { name = "BROODS", life = 110, speed = 1.5, plates = 0, coins = 7, bite = 2, tall = 1.8, wide = 0.6, ink = "#d8a030", splits = { "mite", 5 }, hint = "THEY BURST INTO MITES" },
    giant = { name = "THE GIANT", life = 1050, speed = 0.95, plates = 4, coins = 120, bite = 10, tall = 3.6, wide = 1.1, ink = "#ff7a2a", boss = true, large = 1.05, hint = "EVERY TOWER ON HIM" },
    king = { name = "THE HOLLOW KING", life = 3200, speed = 0.8, plates = 5, coins = 0, bite = 30, tall = 4.2, wide = 1.2, ink = "#ff4ad0", boss = true, large = 1.25, calls = { "shade", 3, 6.5 }, hint = "HE CALLS OTHERS" },
}

--- The waves: who, how many, how long between two of them, and after how long the first comes.
waves = {
    { { "shade", 8, 1.2, 0 } },
    { { "shade", 9, 1.0, 0 }, { "hound", 4, 0.8, 6 } },
    { { "mite", 26, 0.30, 0 } },
    { { "shade", 12, 0.8, 0 }, { "shell", 3, 2.6, 3 } },
    { { "hound", 16, 0.55, 0 }, { "moth", 5, 1.3, 3 } },
    { { "shade", 14, 0.7, 0 }, { "mender", 2, 3.0, 3 }, { "mite", 16, 0.3, 8 } },
    { { "brood", 5, 2.2, 0 }, { "hound", 12, 0.6, 5 } },
    { { "giant", 1, 1, 0 }, { "shade", 16, 0.9, 3 } },
    { { "moth", 16, 0.7, 0 }, { "shell", 7, 1.8, 2 } },
    { { "mite", 60, 0.16, 0 }, { "mender", 4, 2.4, 2 } },
    { { "shell", 13, 1.2, 0 }, { "mender", 3, 3.0, 4 }, { "hound", 16, 0.5, 8 } },
    { { "brood", 11, 1.3, 0 }, { "moth", 14, 0.8, 4 } },
    { { "hound", 40, 0.28, 0 }, { "shade", 24, 0.5, 4 } },
    { { "shell", 18, 0.9, 0 }, { "moth", 20, 0.6, 3 }, { "mender", 6, 2.0, 4 }, { "brood", 6, 2.2, 8 } },
    { { "king", 1, 1, 0 }, { "shade", 26, 0.8, 4 }, { "mite", 50, 0.25, 12 }, { "shell", 10, 1.8, 16 } },
}
--- With every wave they have so much more life than at first, and that grows too.
HARDENS, AND_MORE = 0.09, 0.0075
--- Seconds from the last of a wave to the next one, if nobody calls it; each one left is a coin.
BETWEEN = 24

--- How hard it is.
ways = {
    easy = { title = "EASY", coins = 230, lives = 25, life = 0.75 },
    normal = { title = "NORMAL", coins = 180, lives = 20, life = 1.08 },
    hard = { title = "HARD", coins = 170, lives = 10, life = 1.18 },
}
--- What is to be played as soon as the valley is there: set to play again.
at_once = nil
