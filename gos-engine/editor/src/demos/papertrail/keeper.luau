--- Opens the gate for whoever brings pages enough. What is said and answered is a menu of widgets.
local trail = world.find("Trail")
local talk = world.find("Talk")
done = false

function enter(who)
    if done then return end
    local enough = trail.found >= ASKED
    trail.words = if enough then `{trail.found} PAGES! THAT IS A STORY AGAIN.\nGO ON, THE GATE IS OPEN.` else `THE BOOK IS THIN: {trail.found} PAGES.\nBRING ME ASKED, AND I OPEN THE GATE.`
    trail.answer = if enough then "THANK YOU" else "I WILL LOOK FOR THEM"
    talk.open = true
    sound.play("click")
    if enough then
        done = true
        self:find("Look").clip = "dance"
        world.find("Gate"):open()
    end
end
function start()
    talk:find("Yes"):on("press", function() talk.open = false end)
end
