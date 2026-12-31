//! The part of the manual that is told rather than listed: how to begin, what each workspace is
//! for, and how things are done that nearly every game needs. Its examples are run by a test, so
//! what stands here works.
//!
//! In the text a line that begins with `# ` is a heading and one with `- ` a point. A word between
//! backticks that is a node, a function or a chapter leads there.

use crate::kinds::Kind;

/// Where a chapter stands in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// For whoever is new.
    Begin,
    /// One for each workspace of the desk.
    Places,
    /// How something is done that games need.
    How,
}

impl Part {
    /// All, in order.
    pub const ALL: [Self; 3] = [Self::Begin, Self::Places, Self::How];
    /// What stands above them.
    pub fn title(self) -> &'static str {
        ["Begin here", "The workspaces", "How do I..."][self as usize]
    }
}

/// One page.
pub struct Chapter {
    /// Its name.
    pub title: &'static str,
    /// Where it stands.
    pub part: Part,
    /// What it is about, in one line.
    pub brief: &'static str,
    /// Other words somebody may look for.
    pub also: &'static str,
    /// The workspace it is about, by the name on its button; or empty.
    pub place: &'static str,
    /// What it says.
    pub text: &'static str,
    /// A script to take along; or empty.
    pub code: &'static str,
    /// The kind of node that script is for.
    pub on: Kind,
}

impl Chapter {
    /// Its script does something on a node of its own, and not only on what is there already: the
    /// player, the sky, a button in a menu.
    pub fn alone(&self) -> bool {
        matches!(self.on, Kind::Zone | Kind::Group | Kind::Mover) || self.on == Kind::Walker && self.code.contains(":go(")
    }
}

const PAGE: Chapter = Chapter { title: "", part: Part::How, brief: "", also: "", place: "", text: "", code: "", on: Kind::Group };

/// The first page.
pub const FIRST: &str = "First steps";
/// Where the names of Godot stand beside ours; the list is made from the kinds of nodes.
pub const GODOT: &str = "Coming from Godot";

/// The chapter of that name.
pub fn chapter(title: &str) -> Option<&'static Chapter> {
    CHAPTERS.iter().find(|c| c.title.eq_ignore_ascii_case(title))
}

/// What the words of Godot's scripts are called here.
pub const GODOT_WORDS: &[(&str, &str)] = &[
    ("_ready", "start"), ("@tool", "preview"), ("_process, _physics_process", "tick"), ("await", "wait"), ("@export", "export"),
    ("get_node, $Name", "Node.find"), ("get_parent", "Node.parent"), ("get_children", "Node.kids"),
    ("add_child, instantiate", "world.spawn"), ("queue_free", "Node.remove"),
    ("get_nodes_in_group", "world.all"), ("is_in_group", "Node.is"), ("add_to_group", "Node.join"),
    ("connect", "Node.on"), ("emit_signal, emit", "Node.send"), ("signal", "signal"),
    ("global_position", "Node.at"), ("position", "Node.own_at"), ("linear_velocity", "Node.velocity"),
    ("move_and_slide", "Walker.walk"), ("is_on_floor", "Node.grounded"), ("apply_impulse", "Node.push"), ("look_at", "Node.look_at"),
    ("create_tween, AnimationPlayer", "Node.tween"), ("create_timer", "after"),
    ("Input.is_action_pressed", "Player.held"), ("Input.is_action_just_pressed", "Player.hit"), ("Input.is_action_just_released", "Player.off"), ("Input.get_vector", "Player.step"),
    ("intersect_ray, RayCast3D", "world.ray"), ("NavigationAgent3D", "Walker.go"),
    ("change_scene_to_file", "world.go"), ("reload_current_scene", "world.again"), ("Engine.time_scale", "world.pace"),
    ("AudioStreamPlayer.play", "sound.play"), ("ConfigFile, FileAccess", "save.set"),
    ("randf_range, randi_range", "random"), ("pick_random", "pick"), ("move_toward", "approach"), ("lerp", "lerp"), ("FastNoiseLite", "noise"),
    ("set_cell", "Grid.put"), ("erase_cell", "Grid.take"), ("get_cell_tile_data", "Grid.tile"),
    ("preload, load, class_name", "use"), ("Vector3", "vec"), ("Color", "color"),
];

/// The chapters that speak of a page of the manual: a kind of node, or a home of functions.
pub fn about(page: &str) -> impl Iterator<Item = &'static Chapter> + '_ {
    CHAPTERS.iter().filter(move |c| c.part != Part::Begin && (!c.code.is_empty() && c.on.facts().name == page || c.text.split('`').skip(1).step_by(2).any(|w| w == page || w.split_once('.').is_some_and(|w| w.0 == page))))
}

/// All of them, in the order they are read.
pub const CHAPTERS: &[Chapter] = &[
    // ---- Begin here ----
    Chapter {
        title: FIRST, part: Part::Begin, brief: "A small game in ten steps, and what games are made of", also: "tutorial start beginner learn intro new game", place: "Scene",
        text: "# A game in ten steps
- Press Play, walk about, press Stop. That is the whole loop: change something, play, change it again.
- In Scene, press + Add and take a `Solid`. Pull it up with its green arrow: something to jump onto.
- Add a `Lamp`, pull it over the block, and give it a color on the right.
- Open Model and press + New: build a coin from a flat round piece. Drag it from the shelf into the view.
- Add a `Zone`, and drag the coin into it in the tree, so that both move together.
- Right-click the zone, New script for it, and take the script from `Collect coins`.
- Play. Walk into the coin.
- Right-click the zone, Make a scene of it. Now drag that scene from the shelf as often as you like.
- Add a `Label` to have words on the screen: `Show a number on the screen`.
- gos-engine, Make a program of it: one file to give to your friends.
# Who plays
The player is a scene too: hero, to begin with. `Start` says where they come in and which scene they are, and the one you see there is only shown. Right-click the start, Open the player's scene, to change how they look, run and jump. Take the start away, and nobody comes.
# Nodes
A scene is a tree of nodes, and each does one thing: a `Solid` is a block, a `Lamp` shines, a `Zone` notices who comes in. Choose one and the right side shows everything there is to change about it. Point at a name to read what it does.
# Scenes in scenes
Whatever you want more than once is a scene of its own: a coin, an enemy, a door. Change it, and all of them change.
# While it runs
Change whatever you like while it plays: a color, a number, a script. The game goes on with it at once.",
        ..PAGE
    },
    Chapter {
        title: "Finding your way", part: Part::Begin, brief: "How to find anything, and how to get back", also: "search lost navigate back forward shortcuts keys help where am i find", place: "",
        text: "# Find anything
Ctrl+Shift+P, or the field at the top, finds everything at once: scenes, nodes, scripts and the functions in them, what the program can do, and this manual. Part of a word is enough, and the names of Godot work too. Tab looks only at one sort of thing.
# Where you are
The line at the top shows the way to what is chosen: the scene, then every node it stands in. Click any of them to go there. The two arrows before it go back to where you were, and ahead again: Alt+Left and Alt+Right.
# What is this?
- Point at anything and wait a moment.
- F1 opens the page about what you have in hand: the chosen node, the word in a script, or the workspace.
- The ? beside a node's name does the same.
# Where is that used?
Right-click anything on a shelf, Where it is used: every scene, node and script that has it.
# In a big scene
- The field above the tree finds nodes by name or kind. F shows the chosen one in the view.
- Right-click in the view lists everything under the hand, also what stands behind.
- The scenes you work on stay side by side over the view. Ctrl+Tab goes through them.
# Keys
Ctrl+/ shows all of them, and one can search there too.",
        ..PAGE
    },
    Chapter {
        title: GODOT, part: Part::Begin, brief: "What it is called here, and what is different", also: "godot unity gdscript migrate differences autoload tscn names", place: "",
        text: "Much is the same: scenes are trees of nodes and stand in each other, nodes have signals, scripts export values to the inspector, and the keys are the same wherever there is the same to do.
# What is different
- Scripts are Luau, not GDScript. `start` is _ready, `tick` is _physics_process, `wait` is await.
- `export` makes a slider: its name, its usual value, and what it is for.
- A signal needs no connecting: write a function with its name, such as `enter`, in the script of the node.
- Co-op is there from the beginning. Nothing has to be synchronized.
- Models, sprites, sounds and songs are made here, not imported.
- There are no layers and masks: a `Zone` can be told to notice only one group.
# The same thing, by both names",
        ..PAGE
    },
    Chapter {
        title: "When something does not work", part: Part::Begin, brief: "Reading errors, stopping a script, and what is usually wrong", also: "error bug broken debug crash problem fix nothing happens fall through floor", place: "Script",
        text: "# Look at the output
Ctrl+J opens it. What went wrong is red, with the script and the line: click it and you are there. `print` writes into it too.
# Stop it and look
Click left of a line number to put a stop there, or press F9. When the game comes to that line it stands still, and you see what every variable is. F10 goes one line on, F5 goes on.
# What is usually wrong
- Nothing happens: does the script run on that node? The right side says so, under Script.
- `enter` is never called: the `Zone` is too small, or its `only` names a group nobody is in.
- Something falls through the floor: the floor is a `Model`, which is only seen. Make it a `Solid`.
- It is dark: there is no `Sky` in the scene, or no `Lamp` near.
- There is nobody to play: the scene has no `Start`, or it names no scene.
- `wait` cannot be used in `tick`: put it into `every` or `run`.
- Undo goes back as far as you like, and gos-engine, Back to a version even further.",
        ..PAGE
    },
    // ---- The workspaces ----
    Chapter {
        title: "The scene", part: Part::Places, brief: "Put the world together: the tree, the view and the inspector", also: "editor viewport move rotate scale gizmo place snap duplicate group inspector tree", place: "Scene",
        text: "On the left is the tree, in the middle the view, on the right everything about what is chosen.
# Look about
Hold the right mouse button and fly with W A S D, or turn with the middle one. The wheel goes nearer. F shows what is chosen; 1, 3 and 7 look from the front, the right and above.
# Put things in
+ Add, or Ctrl+A, has every kind of node. Models and scenes are dragged from the shelf below the tree.
# Move them
W moves, E turns, R sizes. Hold Ctrl for even steps, or Y to have them always. Page Down drops it onto the ground.
# Many at once
Ctrl+D doubles. Arrange repeats in a line, a grid or a ring, and strews trees and stones over the land. Ctrl+G puts what is chosen into a group.",
        ..PAGE
    },
    Chapter {
        title: "The screen", part: Part::Places, brief: "Menus, labels and bars, laid out by hand", also: "ui gui hud control canvas menu widget layout anchor button interface", place: "Scene",
        text: "Press B in Scene, or Screen over the view: now you see what lies on the screen of who plays.
- + Widget puts one in: a `Label`, a `Bar`, a `Button`, a `Menu`, `Slots` for a bag.
- Ready made has whole menus to begin with: a main menu, a talk, a shop.
- Each hangs from a corner, a side or the middle, so that it fits every screen.
- A `Stack` or a `Menu` puts what is in it in order by itself.
- Everything in a `Menu` works with mouse, keys and controller, without a script.",
        ..PAGE
    },
    Chapter {
        title: "Scripts", part: Part::Places, brief: "Say what happens: a few words are enough", also: "code luau lua programming function variable signal script language", place: "Script",
        text: "Right-click a node, New script for it. The script belongs to that node, and `self` is the node.
# When it runs
`start` runs once, `tick` sixty times a second, `joined` for everybody who plays. A signal of the node, such as `enter`, is a function of that name.
# Variables
Without `local` a variable belongs to the node: others read it as `node.name`, and a `Label` shows it. With `export` it gets a slider in the inspector.
# Waiting
`wait` pauses this function, and the rest of the game goes on. `every` does something again and again, `after` later.
# While you write
Everything that fits is offered, with what it does. F12 goes to where something is made, Ctrl+Shift+F finds in all scripts, F1 explains the word.",
        code: "--- Goes up and down, and turns to whoever is near.
local high = export(\"high\", 0.5, \"How far it goes up, in metres.\", 0, 5)
local home = self.at

function tick(dt)
    self.at = home + vec(0, math.sin(world.time()) * high, 0)
    local near = world.near(self.at, 6)[1]
    if near then self:look_at(near) end
end
", ..PAGE
    },
    Chapter {
        title: "Models", part: Part::Places, brief: "Build from simple forms, paint, hang on limbs, move", also: "3d mesh modeling rig bone skeleton animation keyframe blender sculpt paint texture", place: "Model",
        text: "# Build
Click a form to put it in, then move, turn and size it. Both sides builds the other half as well. Ready parts has heads, hands and wheels. Clay melts pieces into each other.
# Paint
Choose a color and a surface for each piece, or take the brush and paint on it.
# Make it move
Choose the pieces of an arm, + Hang it on a limb. Then + Movement: walk, run, wave. Pull hands and feet to where they should be at a moment, and that is a key. Space plays, K makes a key, comma and period go from key to key.
# Use it
Drag it into a scene as a `Model`. In a `Walker` idle, walk, run and jump play by themselves; a script plays others with `node.move`.",
        ..PAGE
    },
    Chapter {
        title: "Sprites and tiles", part: Part::Places, brief: "Draw with pixels, and lay levels with them", also: "2d pixel art tilemap tileset sprite animation draw level platformer", place: "Sprite",
        text: "# Sprites
B is the pen, E rubs out, G fills, Alt takes up a color. The row below holds the pictures of a movement: + Copy, change a little, and give the movement a name on the right.
# Tiles
A tile is a block with a form, a color or a sprite, and it may shine, burn or be water. With Joins its edges fit to its neighbors by themselves.
# Lay them
Put a `Grid` into a scene and choose it: the brushes come up over the view. For a game seen from the side, turn on `flat` in the `Sky` and give the `Camera` the view from the side.",
        ..PAGE
    },
    Chapter {
        title: "Sounds and songs", part: Part::Places, brief: "Make noises from waves, and music from notes", also: "audio music sfx effect noise synth volume melody", place: "Sound",
        text: "# Sounds
Start from one that is near, such as Coin or Jump, and press Vary until you like it. Then pull its numbers. Space plays it.
# Songs
Click notes onto the board. Chords, bass and drums play along by themselves. Dream one makes a whole new song.
# Hear them in the game
- `sound.play` in a script, with a place if it comes from somewhere.
- A `Sound` node for a stream or a fire.
- The song of a scene stands in its `Sky`. `sound.heat` says how wild it is.
# You hear nothing?
Look at the speaker at the bottom right, and whether the window is in front: gos-engine is silent when it is not.",
        ..PAGE
    },
    Chapter {
        title: "The game, and giving it away", part: Part::Places, brief: "Its name and buttons, and one file for your friends", also: "export build exe appimage windows linux release publish settings input map keys project", place: "Game",
        text: "# The game
Its name, how many play, which scene it begins with, and the levels one can choose.
# Buttons
Each has a name for scripts, such as jump, and a key and a pad button to begin with. Players may change them, and `[jump]` in a `Label` always shows the right one.
# Give it away
gos-engine, Make a program of it: a file for Windows, one for Linux, or one for this computer. It has menus, settings, saving, and rooms friends join with a short code.
# Older versions
gos-engine, Keep this version puts the game aside as it is. Back to a version brings it back, and keeps what you had.",
        ..PAGE
    },
    // ---- How do I ----
    Chapter {
        title: "Collect coins", brief: "Something to pick up, and a count of it", also: "pickup item collect coin gem score enter area", on: Kind::Zone,
        text: "A `Zone` with the coin's `Model` in it, and this script on the zone. Make a scene of it, and strew it about.",
        code: "--- Taken by whoever walks into it.
function enter(who)
    if not who.player then return end
    who.coins = (who.coins or 0) + 1
    sound.play(\"coin\", self.at)
    fx.burst(self.at, \"gold\", 14, 4)
    self:remove()
end
", ..PAGE
    },
    Chapter {
        title: "Show a number on the screen", brief: "Score, health and time, without a script for it", also: "hud score label health bar ui text counter progressbar", on: Kind::Walker, place: "Scene",
        text: "Put a `Label` into the player's scene and write COINS {coins} into its text: it shows the variable `coins` of the script around it, always as it is. A `Bar` does the same for something that is more or less full: give its `shows` the name of the variable.",
        code: "--- On the player: what the label and the bar show.
coins = 0
health = 100

function hurt(hard)
    health = math.max(0, health - hard)
end
", ..PAGE
    },
    Chapter {
        title: "Make a door with a key", brief: "Opens for whoever has found the key", also: "door key open lock unlock tween animate", on: Kind::Zone,
        text: "A `Zone` in front, with a `Solid` called Door in it. The key is a `Zone` too, whose script says `who.player.key = true` in `enter`.",
        code: "--- Goes up for whoever has the key.
local open = false

function enter(who)
    if open or not who.player then return end
    if not who.player.key then
        who.player:say(\"YOU NEED A KEY\")
        return
    end
    open = true
    sound.play(\"power\", self.at)
    local door = self:find(\"Door\")
    if door then door:tween(\"own_at\", door.own_at + vec(0, 3, 0), 0.8, \"bounce\") end
end
", ..PAGE
    },
    Chapter {
        title: "Make an enemy that hunts", brief: "Walks around walls to the nearest player, and bites", also: "enemy ai chase follow pathfinding navigation monster zombie attack navigationagent", on: Kind::Walker,
        text: "A scene with a `Walker` on top and a `Model` in it. Set `moves` to script. `Walker.go` finds the way, around walls and up stairs. Put it into the group enemies, so that others find it.",
        code: "--- Hunts whoever is near.
local sees = export(\"sees\", 12, \"How far it sees, in metres.\", 1, 60)
local ready = 0

every(0.4, function()
    local best, near = nil, sees
    for _, p in players() do
        if p.node and self:far(p.node) < near then best, near = p.node, self:far(p.node) end
    end
    if best then self:go(best.at) else self:stop() end
end)

function touch(other)
    if other.player and world.time() > ready then
        ready = world.time() + 1
        if other.hurt then other:hurt(10) end
        other:push(self:toward(other) * 6 + vec(0, 4, 0))
    end
end
", ..PAGE
    },
    Chapter {
        title: "Let something be hurt and die", brief: "Health, a hit that is felt, and the end of it", also: "health damage die death hp hurt kill respawn", on: Kind::Walker,
        text: "A function without `local` can be called by others: `other:hurt(10)`. This one works for a player and for an enemy.",
        code: "--- Has health, and shows when it is hit.
health = 100

function hurt(hard)
    health -= hard
    fx.words(self.at + vec(0, 2, 0), tostring(hard), \"red\")
    sound.play(\"hurt\", self.at)
    if self.player then
        self.player:shake(0.4)
        self.player:rumble(0.6, 0.15)
    end
    if health > 0 then return end
    fx.blast(self.at, 1.5)
    if self.player then
        health = 100
        self.player:bring()
    else
        self:remove()
    end
end
", ..PAGE
    },
    Chapter {
        title: "Shoot", brief: "A shot from a button, that hits at once", also: "gun shoot bullet projectile raycast weapon fire fps aim", on: Kind::Walker,
        text: "Make a button called fire in Game. `world.ray` says what a straight line meets first. For shots that fly, put a `Zone` with a small `Model` into a scene of its own and `world.spawn` it.",
        code: "--- On the player: shoots where they look.
local ready = 0

function tick(dt)
    ready -= dt
    if not self.player or not self.player:held(\"fire\") or ready > 0 then return end
    ready = 0.2
    local from = self.at + vec(0, 1.4, 0)
    local way = self.player.look
    local hit = world.ray(from, way, 60)
    local to = if hit then hit.at else from + way * 60
    fx.beam(from, to, \"gold\")
    sound.play(\"shoot\", from)
    if hit then
        fx.burst(hit.at, \"#ffd080\", 8, 3)
        if hit.node and hit.node.hurt then hit.node:hurt(20) end
    end
end
", ..PAGE
    },
    Chapter {
        title: "Send waves of enemies", brief: "More and more of them, with a rest between", also: "wave spawn spawner horde tower defense survival round", on: Kind::Group,
        text: "For a steady stream a `Spawner` is enough, without a script. This one makes waves. It needs a scene called enemy, whose top node is in the group enemies.",
        code: "--- Sends them in waves around this place.
local comes = export(\"comes\", \"enemy\", \"Who comes.\", \"scene\")
wave = 0

run(function()
    while true do
        wait(3)
        wave += 1
        screen.say(`WAVE {wave}`)
        for i = 1, 3 + wave * 2 do
            world.spawn(comes, self.at + vec(random(-8, 8), 1, random(-8, 8)))
            wait(0.4)
        end
        while #world.all(\"enemies\") > 0 do wait(0.5) end
    end
end)
", ..PAGE
    },
    Chapter {
        title: "Make a lift or a moving platform", brief: "A solid that goes its way and carries who stands on it", also: "platform elevator lift moving animatable path mover", on: Kind::Mover,
        text: "A `Mover`: + in its `path` for each place it goes to, counted from where it stands. Whoever stands on it is carried. This script lets it wait until somebody steps on.",
        code: "--- Goes when somebody stands on it.
function start()
    self.on = false
end

function touch(other)
    if other.player then self.on = true end
end
", ..PAGE
    },
    Chapter {
        title: "Talk to somebody", brief: "Words, answers, and a quest that is remembered", also: "dialog dialogue npc talk quest conversation choice", on: Kind::Zone,
        text: "A `Zone` around whoever talks. `ask` waits for the answer, right in the middle of the function. For more than that there is a `Menu` with a talk in it, under Ready made.",
        code: "--- Asks once, and remembers the answer.
local busy = false

function enter(who)
    if busy or not who.player then return end
    busy = true
    if save.get(\"helps\", false) then
        who.player:say(\"THANK YOU FOR HELPING\")
    elseif ask(\"OLD MARN\", \"WILL YOU HELP US?\", { \"YES\", \"NO\" }) == 1 then
        save.set(\"helps\", true)
        sound.play(\"power\")
    end
    wait(2)
    busy = false
end
", ..PAGE
    },
    Chapter {
        title: "Make a main menu", brief: "Begin, settings, and a page to pause at", also: "menu title pause start screen button settings main", on: Kind::Button, place: "Scene",
        text: "In Scene press B, then Ready made, Main menu. A `Button` can go to a scene, begin again or open another `Menu` by itself: its `does` says what. In Game, turn on Own menu if your scene is what players see first.
A page to pause at, with settings and the way out, is always there: nobody has to make it.",
        code: "--- What happens when it is pressed.
function press(player)
    sound.play(\"click\")
    screen.flash(\"white\", 0.2)
end
", ..PAGE
    },
    Chapter {
        title: "Save and load", brief: "What is kept for the next time", also: "save load persist progress store highscore checkpoint file", on: Kind::Group,
        text: "`save.set` keeps a number, words, yes and no, or a table of these. `save.get` brings it back, with what it is if there is nothing yet. `save.best` keeps the highest.",
        code: "--- Counts how often this has been played.
times = save.get(\"times\", 0) + 1
save.set(\"times\", times)

function start()
    if times > 1 then screen.say(`WELCOME BACK. TIME {times}`) end
end
", ..PAGE
    },
    Chapter {
        title: "Win, lose and go to the next level", brief: "A goal, an end, and what comes then", also: "win lose level goal finish end next scene change checkpoint gameover", on: Kind::Zone,
        text: "`game.win` and `game.lose` end it for everybody. `world.go` goes to another scene. List your levels in Game, and players can choose one.",
        code: "--- The goal: a moment of joy, then it is won.
local done = false

function enter(who)
    if done or not who.player then return end
    done = true
    fx.ring(self.at, \"gold\", 6)
    sound.play(\"win\")
    wait(1.5)
    game.win(\"YOU MADE IT\")
end
", ..PAGE
    },
    Chapter {
        title: "Let time run out", brief: "A clock that counts down", also: "timer countdown clock race time limit", on: Kind::Group,
        text: "The variable is shown by a `Label` with {clock} in its text. For something that only has to happen again and again a `Timer` or `every` is enough.",
        code: "--- Counts down, and it is lost at the end.
local seconds = export(\"seconds\", 90, \"How long there is.\", 5, 600)
clock = \"\"
local over = false

function tick(dt)
    local left = math.max(0, seconds - world.time())
    clock = string.format(\"%d:%02d\", left // 60, left % 60)
    if left <= 0 and not over then
        over = true
        game.lose(\"TIME IS UP\")
    end
end
", ..PAGE
    },
    Chapter {
        title: "Choose what is seen", brief: "From behind, from the side, from above, or out of their eyes", also: "camera follow third person first person side scroller top down view", on: Kind::Camera,
        text: "Put a `Camera` into the player's scene: then everybody has their own. Its `view` says how it looks: behind, eyes, side, above, or still. `far` is how far away it is, `wide` how much is seen.
- First person: `view` eyes, and `moves` of the `Walker` look.
- From the side: `view` side, `moves` side, and `flat` in the `Sky`.
- Building games: turn on `points`, and the mouse is a pointer: `Click on the ground`.",
        code: "--- Comes nearer for a moment when it begins.
function start()
    local far = self.far
    self.far = far * 0.5
    self:tween(\"far\", far, 2, \"smooth\")
end
", ..PAGE
    },
    Chapter {
        title: "Click on the ground", brief: "A mouse pointer in the world, for building and choosing", also: "mouse click build place strategy tower defense rts point cursor select", on: Kind::Group,
        text: "Turn on `points` in the `Camera`. `Player.over` gives the place under the pointer. Somebody with a controller has no pointer: let the stick move the place instead, as `hearthroad` does.",
        code: "--- Puts a scene where somebody clicks. It needs a button called build.
local built = export(\"built\", \"tower\", \"What is built.\", \"scene\")

function tick(dt)
    for _, p in players() do
        local at = p:over(0)
        if at and p:hit(\"build\") then
            world.spawn(built, at:round())
            sound.play(\"land\", at)
        end
    end
end
", ..PAGE
    },
    Chapter {
        title: "Dig and build with blocks", brief: "A world of cells that can be changed", also: "voxel minecraft block dig mine place grid terrain", on: Kind::Grid,
        text: "A `Grid` holds blocks by whole numbers. `Grid.ray` says which cell somebody looks at, `Grid.take` digs it out, `Grid.put` lays one. For caves that are dark turn on `lit`. `brightholm` is a whole game of it.",
        code: "--- Digs where somebody looks. It needs a button called dig.
function tick(dt)
    for _, p in players() do
        if p.node and p:hit(\"dig\") then
            local hit = self:ray(p.node.at + vec(0, 1.5, 0), p.look, 5)
            if hit then
                self:take(hit.cell)
                fx.puff(hit.at)
            end
        end
    end
end
", ..PAGE
    },
    Chapter {
        title: "See what a script builds", brief: "A level a script makes, seen before you press Play", also: "tool @tool editor preview procedural generate generated world empty invisible missing not there wysiwyg", on: Kind::Grid,
        text: "What you place by hand looks in the view as it does in the game. What a script makes is not there before the game runs, unless the script has a function `preview`: that one runs by itself while you build, whenever something was changed, and what it spawns and lays stands in the view. Nothing of it is saved. Let `start` and `preview` call the same function, and both look the same. View, What scripts build turns it off.",
        code: "\
--- A round tower of blocks.
high = export(\"high\", 8, \"How many blocks high.\", 1, 60)
local function build()
    for y = 0, high - 1 do
        for i = 0, 23 do
            local at = vec(0, y, -4):turned(vec(0, i * 15, 0))
            self:put(vec(math.round(at.x), y, math.round(at.z)), if y % 3 == 2 then \"wood\" else \"brick\")
        end
    end
end
function start() build() end
function preview() build() end
", ..PAGE
    },
    Chapter {
        title: "Let the sun rise and set", brief: "Day and night, and lamps that come on", also: "day night cycle sun light time weather sky mood atmosphere", on: Kind::Sky,
        text: "Set `look` of the `Sky` to hours, and this script lets the time pass. Warm lamps against a cool night make a place: give every `Lamp` something that seems to shine.",
        code: "--- A day passes in so many minutes.
local minutes = export(\"minutes\", 6, \"How long a day and a night are.\", 0.5, 60)

function tick(dt)
    self.hour = (self.hour + dt * 24 / (minutes * 60)) % 24
    local dark = self.hour < 6.5 or self.hour > 18
    for _, lamp in world.all(\"lamps\") do lamp.hidden = not dark end
end
", ..PAGE
    },
    Chapter {
        title: "Play together", brief: "Friends in the same game: nothing to do for it", also: "multiplayer coop co-op network online friends join split screen host lan bot", on: Kind::Group,
        text: "Everybody who plays gets the scene that `Start` names, with a `Camera` of their own. The first one opens a room and tells the others the short code. They need the same version of the program, and no server.
- `players` gives everybody, `player.node` what they are in the world.
- Something for one of them only: `Player.say`, `Player.shake`, `Player.flash`.
- `game.bot` fills empty places.",
        code: "--- Greets everybody who comes.
function joined(player)
    screen.say(`{player.name} IS HERE`, player.color)
end
", ..PAGE
    },
    Chapter {
        title: "Make it run fast", brief: "What costs time, and what does not", also: "performance optimize fps slow lag speed profiler", on: Kind::Group,
        text: "gos-engine, Numbers shows how long each picture takes while it plays, and what for.
- Blocks that stand still cost next to nothing. Bodies fall asleep.
- Lamps that lie over each other cost most: give each no more `reach` than it needs.
- Do not search in every `tick`: a few times a second is enough, with `every`.
- Long work goes into a loop with `breathe`: it is spread over many steps.
- Many of the same: use the nodes again instead of making new ones, as `hearthroad` does.",
        code: "--- Looks around four times a second, not sixty.
near = 0
every(0.25, function() near = #world.near(self.at, 10) end)
", ..PAGE
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book;

    #[test]
    fn every_word_that_leads_somewhere_does() {
        for c in CHAPTERS {
            assert!(!c.brief.is_empty() && !c.text.is_empty(), "{}", c.title);
            assert_eq!(c.text.matches('`').count() % 2, 0, "{}", c.title);
            for w in c.text.split('`').skip(1).step_by(2).filter(|w| !w.contains(' ') || w.starts_with(char::is_uppercase)) {
                // (Small words may be variables or properties; these are meant to lead on.)
                let meant = w.starts_with(char::is_uppercase) || w.contains('.') && !w.starts_with("node.") && !w.contains('=');
                assert!(!meant || book::place(w).is_some(), "{}: `{w}` leads nowhere", c.title);
            }
        }
        for (_, ours) in GODOT_WORDS {
            assert!(book::place(ours).is_some(), "{ours}");
        }
    }

    #[test]
    fn chapters_have_names_of_their_own() {
        let mut names: Vec<_> = CHAPTERS.iter().map(|c| c.title).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), CHAPTERS.len());
        assert!(chapter(FIRST).is_some() && chapter(GODOT).is_some());
        assert!(about("Walker").count() > 3 && about("world").count() > 1);
    }
}
