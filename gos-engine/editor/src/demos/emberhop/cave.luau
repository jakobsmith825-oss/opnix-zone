--- Counts the embers.
found = 0
all = #world.all("sparks")
function take()
    found += 1
    sound.play("coin", nil, 0.5, 1 + (found % 8) * 0.06)
end
