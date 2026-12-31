--- Counts the pages, and knows what the widgets show.
found = 0
all = #world.all("pages")
hearts = 3
words = ""
answer = ""

function take()
    found += 1
    sound.play("coin", nil, 0.5, 1 + found * 0.05)
    -- The book shows a page in as many places as were found.
    local leaves = {}
    for i = 1, found do leaves[i] = "page" end
    world.find("Leaves").items = table.concat(leaves, " | ")
end
