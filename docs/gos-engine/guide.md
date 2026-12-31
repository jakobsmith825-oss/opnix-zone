<!-- Made by `cargo run -p gos-engine -- docs` from the code. Change the code, not this. -->

# Guide

The same as under Help in gos-engine; there every word leads on.

**Begin here**

* [First steps](#first-steps) - A small game in ten steps, and what games are made of
* [Finding your way](#finding-your-way) - How to find anything, and how to get back
* [Coming from Godot](#coming-from-godot) - What it is called here, and what is different
* [When something does not work](#when-something-does-not-work) - Reading errors, stopping a script, and what is usually wrong

**The workspaces**

* [The scene](#the-scene) - Put the world together: the tree, the view and the inspector
* [The screen](#the-screen) - Menus, labels and bars, laid out by hand
* [Scripts](#scripts) - Say what happens: a few words are enough
* [Models](#models) - Build from simple forms, paint, hang on limbs, move
* [Sprites and tiles](#sprites-and-tiles) - Draw with pixels, and lay levels with them
* [Sounds and songs](#sounds-and-songs) - Make noises from waves, and music from notes
* [The game, and giving it away](#the-game-and-giving-it-away) - Its name and buttons, and one file for your friends

**How do I...**

* [Collect coins](#collect-coins) - Something to pick up, and a count of it
* [Show a number on the screen](#show-a-number-on-the-screen) - Score, health and time, without a script for it
* [Make a door with a key](#make-a-door-with-a-key) - Opens for whoever has found the key
* [Make an enemy that hunts](#make-an-enemy-that-hunts) - Walks around walls to the nearest player, and bites
* [Let something be hurt and die](#let-something-be-hurt-and-die) - Health, a hit that is felt, and the end of it
* [Shoot](#shoot) - A shot from a button, that hits at once
* [Send waves of enemies](#send-waves-of-enemies) - More and more of them, with a rest between
* [Make a lift or a moving platform](#make-a-lift-or-a-moving-platform) - A solid that goes its way and carries who stands on it
* [Talk to somebody](#talk-to-somebody) - Words, answers, and a quest that is remembered
* [Make a main menu](#make-a-main-menu) - Begin, settings, and a page to pause at
* [Save and load](#save-and-load) - What is kept for the next time
* [Win, lose and go to the next level](#win-lose-and-go-to-the-next-level) - A goal, an end, and what comes then
* [Let time run out](#let-time-run-out) - A clock that counts down
* [Choose what is seen](#choose-what-is-seen) - From behind, from the side, from above, or out of their eyes
* [Click on the ground](#click-on-the-ground) - A mouse pointer in the world, for building and choosing
* [Dig and build with blocks](#dig-and-build-with-blocks) - A world of cells that can be changed
* [See what a script builds](#see-what-a-script-builds) - A level a script makes, seen before you press Play
* [Let the sun rise and set](#let-the-sun-rise-and-set) - Day and night, and lamps that come on
* [Play together](#play-together) - Friends in the same game: nothing to do for it
* [Make it run fast](#make-it-run-fast) - What costs time, and what does not

## First steps

*A small game in ten steps, and what games are made of.*


### A game in ten steps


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

### Who plays

The player is a scene too: hero, to begin with. `Start` says where they come in and which scene they are, and the one you see there is only shown. Right-click the start, Open the player's scene, to change how they look, run and jump. Take the start away, and nobody comes.


### Nodes

A scene is a tree of nodes, and each does one thing: a `Solid` is a block, a `Lamp` shines, a `Zone` notices who comes in. Choose one and the right side shows everything there is to change about it. Point at a name to read what it does.


### Scenes in scenes

Whatever you want more than once is a scene of its own: a coin, an enemy, a door. Change it, and all of them change.


### While it runs

Change whatever you like while it plays: a color, a number, a script. The game goes on with it at once.


## Finding your way

*How to find anything, and how to get back.*


### Find anything

Ctrl+Shift+P, or the field at the top, finds everything at once: scenes, nodes, scripts and the functions in them, what the program can do, and this manual. Part of a word is enough, and the names of Godot work too. Tab looks only at one sort of thing.


### Where you are

The line at the top shows the way to what is chosen: the scene, then every node it stands in. Click any of them to go there. The two arrows before it go back to where you were, and ahead again: Alt+Left and Alt+Right.


### What is this?


- Point at anything and wait a moment.
- F1 opens the page about what you have in hand: the chosen node, the word in a script, or the workspace.
- The ? beside a node's name does the same.

### Where is that used?

Right-click anything on a shelf, Where it is used: every scene, node and script that has it.


### In a big scene


- The field above the tree finds nodes by name or kind. F shows the chosen one in the view.
- Right-click in the view lists everything under the hand, also what stands behind.
- The scenes you work on stay side by side over the view. Ctrl+Tab goes through them.

### Keys

Ctrl+/ shows all of them, and one can search there too.


## Coming from Godot

*What it is called here, and what is different.*

Much is the same: scenes are trees of nodes and stand in each other, nodes have signals, scripts export values to the inspector, and the keys are the same wherever there is the same to do.


### What is different


- Scripts are Luau, not GDScript. `start` is _ready, `tick` is _physics_process, `wait` is await.
- `export` makes a slider: its name, its usual value, and what it is for.
- A signal needs no connecting: write a function with its name, such as `enter`, in the script of the node.
- Co-op is there from the beginning. Nothing has to be synchronized.
- Models, sprites, sounds and songs are made here, not imported.
- There are no layers and masks: a `Zone` can be told to notice only one group.

### The same thing, by both names


| In Godot | Here |
|---|---|
| Node3D | `Group` |
| PackedScene | `Scene` |
| WorldEnvironment | `Sky` |
| MeshInstance3D + AnimationPlayer | `Model` |
| AnimatedSprite2D / Sprite3D | `Sprite` |
| Label3D | `Words` |
| OmniLight3D | `Lamp` |
| GPUParticles3D | `Sparks` |
| Terrain3D | `Land` |
| AudioStreamPlayer3D | `Sound` |
| StaticBody3D / AnimatableBody3D | `Solid` |
| AnimatableBody3D + PathFollow3D | `Mover` |
| RigidBody3D | `Body` |
| CharacterBody3D | `Walker` |
| Area3D | `Zone` |
| GridMap / TileMapLayer | `Grid` |
| HingeJoint3D, ... | `Joint` |
| MultiplayerSpawner | `Start` |
| Camera3D + SpringArm3D | `Camera` |
| Timer | `Timer` |
| Label | `Label` |
| ProgressBar | `Bar` |
| Panel | `Panel` |
| TextureRect | `Picture` |
| VBoxContainer of Buttons | `Choices` |
| VBoxContainer / HBoxContainer / GridContainer | `Stack` |
| CanvasLayer with Controls | `Menu` |
| Button | `Button` |
| CheckButton | `Switch` |
| HSlider | `Slider` |
| LineEdit | `Field` |
| TabContainer | `Tabs` |
| GridContainer of TextureButtons | `Slots` |
| TextureProgressBar (radial) | `Dial` |
| SubViewport minimap | `Radar` |
| _ready | `start` |
| @tool | `preview` |
| _process, _physics_process | `tick` |
| await | `wait` |
| @export | `export` |
| get_node, $Name | `Node.find` |
| get_parent | `Node.parent` |
| get_children | `Node.kids` |
| add_child, instantiate | `world.spawn` |
| queue_free | `Node.remove` |
| get_nodes_in_group | `world.all` |
| is_in_group | `Node.is` |
| add_to_group | `Node.join` |
| connect | `Node.on` |
| emit_signal, emit | `Node.send` |
| signal | `signal` |
| global_position | `Node.at` |
| position | `Node.own_at` |
| linear_velocity | `Node.velocity` |
| move_and_slide | `Walker.walk` |
| is_on_floor | `Node.grounded` |
| apply_impulse | `Node.push` |
| look_at | `Node.look_at` |
| create_tween, AnimationPlayer | `Node.tween` |
| create_timer | `after` |
| Input.is_action_pressed | `Player.held` |
| Input.is_action_just_pressed | `Player.hit` |
| Input.is_action_just_released | `Player.off` |
| Input.get_vector | `Player.step` |
| intersect_ray, RayCast3D | `world.ray` |
| NavigationAgent3D | `Walker.go` |
| change_scene_to_file | `world.go` |
| reload_current_scene | `world.again` |
| Engine.time_scale | `world.pace` |
| AudioStreamPlayer.play | `sound.play` |
| ConfigFile, FileAccess | `save.set` |
| randf_range, randi_range | `random` |
| pick_random | `pick` |
| move_toward | `approach` |
| lerp | `lerp` |
| FastNoiseLite | `noise` |
| set_cell | `Grid.put` |
| erase_cell | `Grid.take` |
| get_cell_tile_data | `Grid.tile` |
| preload, load, class_name | `use` |
| Vector3 | `vec` |
| Color | `color` |

## When something does not work

*Reading errors, stopping a script, and what is usually wrong.*


### Look at the output

Ctrl+J opens it. What went wrong is red, with the script and the line: click it and you are there. `print` writes into it too.


### Stop it and look

Click left of a line number to put a stop there, or press F9. When the game comes to that line it stands still, and you see what every variable is. F10 goes one line on, F5 goes on.


### What is usually wrong


- Nothing happens: does the script run on that node? The right side says so, under Script.
- `enter` is never called: the `Zone` is too small, or its `only` names a group nobody is in.
- Something falls through the floor: the floor is a `Model`, which is only seen. Make it a `Solid`.
- It is dark: there is no `Sky` in the scene, or no `Lamp` near.
- There is nobody to play: the scene has no `Start`, or it names no scene.
- `wait` cannot be used in `tick`: put it into `every` or `run`.
- Undo goes back as far as you like, and gos-engine, Back to a version even further.

## The scene

*Put the world together: the tree, the view and the inspector.*

On the left is the tree, in the middle the view, on the right everything about what is chosen.


### Look about

Hold the right mouse button and fly with W A S D, or turn with the middle one. The wheel goes nearer. F shows what is chosen; 1, 3 and 7 look from the front, the right and above.


### Put things in

+ Add, or Ctrl+A, has every kind of node. Models and scenes are dragged from the shelf below the tree.


### Move them

W moves, E turns, R sizes. Hold Ctrl for even steps, or Y to have them always. Page Down drops it onto the ground.


### Many at once

Ctrl+D doubles. Arrange repeats in a line, a grid or a ring, and strews trees and stones over the land. Ctrl+G puts what is chosen into a group.


## The screen

*Menus, labels and bars, laid out by hand.*

Press B in Scene, or Screen over the view: now you see what lies on the screen of who plays.


- + Widget puts one in: a `Label`, a `Bar`, a `Button`, a `Menu`, `Slots` for a bag.
- Ready made has whole menus to begin with: a main menu, a talk, a shop.
- Each hangs from a corner, a side or the middle, so that it fits every screen.
- A `Stack` or a `Menu` puts what is in it in order by itself.
- Everything in a `Menu` works with mouse, keys and controller, without a script.

## Scripts

*Say what happens: a few words are enough.*

Right-click a node, New script for it. The script belongs to that node, and `self` is the node.


### When it runs

`start` runs once, `tick` sixty times a second, `joined` for everybody who plays. A signal of the node, such as `enter`, is a function of that name.


### Variables

Without `local` a variable belongs to the node: others read it as `node.name`, and a `Label` shows it. With `export` it gets a slider in the inspector.


### Waiting

`wait` pauses this function, and the rest of the game goes on. `every` does something again and again, `after` later.


### While you write

Everything that fits is offered, with what it does. F12 goes to where something is made, Ctrl+Shift+F finds in all scripts, F1 explains the word.


On a `Group`:

```lua
--- Goes up and down, and turns to whoever is near.
local high = export("high", 0.5, "How far it goes up, in metres.", 0, 5)
local home = self.at

function tick(dt)
    self.at = home + vec(0, math.sin(world.time()) * high, 0)
    local near = world.near(self.at, 6)[1]
    if near then self:look_at(near) end
end
```

## Models

*Build from simple forms, paint, hang on limbs, move.*


### Build

Click a form to put it in, then move, turn and size it. Both sides builds the other half as well. Ready parts has heads, hands and wheels. Clay melts pieces into each other.


### Paint

Choose a color and a surface for each piece, or take the brush and paint on it.


### Make it move

Choose the pieces of an arm, + Hang it on a limb. Then + Movement: walk, run, wave. Pull hands and feet to where they should be at a moment, and that is a key. Space plays, K makes a key, comma and period go from key to key.


### Use it

Drag it into a scene as a `Model`. In a `Walker` idle, walk, run and jump play by themselves; a script plays others with `node.move`.


## Sprites and tiles

*Draw with pixels, and lay levels with them.*


### Sprites

B is the pen, E rubs out, G fills, Alt takes up a color. The row below holds the pictures of a movement: + Copy, change a little, and give the movement a name on the right.


### Tiles

A tile is a block with a form, a color or a sprite, and it may shine, burn or be water. With Joins its edges fit to its neighbors by themselves.


### Lay them

Put a `Grid` into a scene and choose it: the brushes come up over the view. For a game seen from the side, turn on `flat` in the `Sky` and give the `Camera` the view from the side.


## Sounds and songs

*Make noises from waves, and music from notes.*


### Sounds

Start from one that is near, such as Coin or Jump, and press Vary until you like it. Then pull its numbers. Space plays it.


### Songs

Click notes onto the board. Chords, bass and drums play along by themselves. Dream one makes a whole new song.


### Hear them in the game


- `sound.play` in a script, with a place if it comes from somewhere.
- A `Sound` node for a stream or a fire.
- The song of a scene stands in its `Sky`. `sound.heat` says how wild it is.

### You hear nothing?

Look at the speaker at the bottom right, and whether the window is in front: gos-engine is silent when it is not.


## The game, and giving it away

*Its name and buttons, and one file for your friends.*


### The game

Its name, how many play, which scene it begins with, and the levels one can choose.


### Buttons

Each has a name for scripts, such as jump, and a key and a pad button to begin with. Players may change them, and `[jump]` in a `Label` always shows the right one.


### Give it away

gos-engine, Make a program of it: a file for Windows, one for Linux, or one for this computer. It has menus, settings, saving, and rooms friends join with a short code.


### Older versions

gos-engine, Keep this version puts the game aside as it is. Back to a version brings it back, and keeps what you had.


## Collect coins

*Something to pick up, and a count of it.*

A `Zone` with the coin's `Model` in it, and this script on the zone. Make a scene of it, and strew it about.


On a `Zone`:

```lua
--- Taken by whoever walks into it.
function enter(who)
    if not who.player then return end
    who.coins = (who.coins or 0) + 1
    sound.play("coin", self.at)
    fx.burst(self.at, "gold", 14, 4)
    self:remove()
end
```

## Show a number on the screen

*Score, health and time, without a script for it.*

Put a `Label` into the player's scene and write COINS {coins} into its text: it shows the variable `coins` of the script around it, always as it is. A `Bar` does the same for something that is more or less full: give its `shows` the name of the variable.


On a `Walker`:

```lua
--- On the player: what the label and the bar show.
coins = 0
health = 100

function hurt(hard)
    health = math.max(0, health - hard)
end
```

## Make a door with a key

*Opens for whoever has found the key.*

A `Zone` in front, with a `Solid` called Door in it. The key is a `Zone` too, whose script says `who.player.key = true` in `enter`.


On a `Zone`:

```lua
--- Goes up for whoever has the key.
local open = false

function enter(who)
    if open or not who.player then return end
    if not who.player.key then
        who.player:say("YOU NEED A KEY")
        return
    end
    open = true
    sound.play("power", self.at)
    local door = self:find("Door")
    if door then door:tween("own_at", door.own_at + vec(0, 3, 0), 0.8, "bounce") end
end
```

## Make an enemy that hunts

*Walks around walls to the nearest player, and bites.*

A scene with a `Walker` on top and a `Model` in it. Set `moves` to script. `Walker.go` finds the way, around walls and up stairs. Put it into the group enemies, so that others find it.


On a `Walker`:

```lua
--- Hunts whoever is near.
local sees = export("sees", 12, "How far it sees, in metres.", 1, 60)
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
```

## Let something be hurt and die

*Health, a hit that is felt, and the end of it.*

A function without `local` can be called by others: `other:hurt(10)`. This one works for a player and for an enemy.


On a `Walker`:

```lua
--- Has health, and shows when it is hit.
health = 100

function hurt(hard)
    health -= hard
    fx.words(self.at + vec(0, 2, 0), tostring(hard), "red")
    sound.play("hurt", self.at)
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
```

## Shoot

*A shot from a button, that hits at once.*

Make a button called fire in Game. `world.ray` says what a straight line meets first. For shots that fly, put a `Zone` with a small `Model` into a scene of its own and `world.spawn` it.


On a `Walker`:

```lua
--- On the player: shoots where they look.
local ready = 0

function tick(dt)
    ready -= dt
    if not self.player or not self.player:held("fire") or ready > 0 then return end
    ready = 0.2
    local from = self.at + vec(0, 1.4, 0)
    local way = self.player.look
    local hit = world.ray(from, way, 60)
    local to = if hit then hit.at else from + way * 60
    fx.beam(from, to, "gold")
    sound.play("shoot", from)
    if hit then
        fx.burst(hit.at, "#ffd080", 8, 3)
        if hit.node and hit.node.hurt then hit.node:hurt(20) end
    end
end
```

## Send waves of enemies

*More and more of them, with a rest between.*

For a steady stream a `Spawner` is enough, without a script. This one makes waves. It needs a scene called enemy, whose top node is in the group enemies.


On a `Group`:

```lua
--- Sends them in waves around this place.
local comes = export("comes", "enemy", "Who comes.", "scene")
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
        while #world.all("enemies") > 0 do wait(0.5) end
    end
end)
```

## Make a lift or a moving platform

*A solid that goes its way and carries who stands on it.*

A `Mover`: + in its `path` for each place it goes to, counted from where it stands. Whoever stands on it is carried. This script lets it wait until somebody steps on.


On a `Mover`:

```lua
--- Goes when somebody stands on it.
function start()
    self.on = false
end

function touch(other)
    if other.player then self.on = true end
end
```

## Talk to somebody

*Words, answers, and a quest that is remembered.*

A `Zone` around whoever talks. `ask` waits for the answer, right in the middle of the function. For more than that there is a `Menu` with a talk in it, under Ready made.


On a `Zone`:

```lua
--- Asks once, and remembers the answer.
local busy = false

function enter(who)
    if busy or not who.player then return end
    busy = true
    if save.get("helps", false) then
        who.player:say("THANK YOU FOR HELPING")
    elseif ask("OLD MARN", "WILL YOU HELP US?", { "YES", "NO" }) == 1 then
        save.set("helps", true)
        sound.play("power")
    end
    wait(2)
    busy = false
end
```

## Make a main menu

*Begin, settings, and a page to pause at.*

In Scene press B, then Ready made, Main menu. A `Button` can go to a scene, begin again or open another `Menu` by itself: its `does` says what. In Game, turn on Own menu if your scene is what players see first.

A page to pause at, with settings and the way out, is always there: nobody has to make it.


On a `Button`:

```lua
--- What happens when it is pressed.
function press(player)
    sound.play("click")
    screen.flash("white", 0.2)
end
```

## Save and load

*What is kept for the next time.*

`save.set` keeps a number, words, yes and no, or a table of these. `save.get` brings it back, with what it is if there is nothing yet. `save.best` keeps the highest.


On a `Group`:

```lua
--- Counts how often this has been played.
times = save.get("times", 0) + 1
save.set("times", times)

function start()
    if times > 1 then screen.say(`WELCOME BACK. TIME {times}`) end
end
```

## Win, lose and go to the next level

*A goal, an end, and what comes then.*

`game.win` and `game.lose` end it for everybody. `world.go` goes to another scene. List your levels in Game, and players can choose one.


On a `Zone`:

```lua
--- The goal: a moment of joy, then it is won.
local done = false

function enter(who)
    if done or not who.player then return end
    done = true
    fx.ring(self.at, "gold", 6)
    sound.play("win")
    wait(1.5)
    game.win("YOU MADE IT")
end
```

## Let time run out

*A clock that counts down.*

The variable is shown by a `Label` with {clock} in its text. For something that only has to happen again and again a `Timer` or `every` is enough.


On a `Group`:

```lua
--- Counts down, and it is lost at the end.
local seconds = export("seconds", 90, "How long there is.", 5, 600)
clock = ""
local over = false

function tick(dt)
    local left = math.max(0, seconds - world.time())
    clock = string.format("%d:%02d", left // 60, left % 60)
    if left <= 0 and not over then
        over = true
        game.lose("TIME IS UP")
    end
end
```

## Choose what is seen

*From behind, from the side, from above, or out of their eyes.*

Put a `Camera` into the player's scene: then everybody has their own. Its `view` says how it looks: behind, eyes, side, above, or still. `far` is how far away it is, `wide` how much is seen.


- First person: `view` eyes, and `moves` of the `Walker` look.
- From the side: `view` side, `moves` side, and `flat` in the `Sky`.
- Building games: turn on `points`, and the mouse is a pointer: `Click on the ground`.

On a `Camera`:

```lua
--- Comes nearer for a moment when it begins.
function start()
    local far = self.far
    self.far = far * 0.5
    self:tween("far", far, 2, "smooth")
end
```

## Click on the ground

*A mouse pointer in the world, for building and choosing.*

Turn on `points` in the `Camera`. `Player.over` gives the place under the pointer. Somebody with a controller has no pointer: let the stick move the place instead, as `hearthroad` does.


On a `Group`:

```lua
--- Puts a scene where somebody clicks. It needs a button called build.
local built = export("built", "tower", "What is built.", "scene")

function tick(dt)
    for _, p in players() do
        local at = p:over(0)
        if at and p:hit("build") then
            world.spawn(built, at:round())
            sound.play("land", at)
        end
    end
end
```

## Dig and build with blocks

*A world of cells that can be changed.*

A `Grid` holds blocks by whole numbers. `Grid.ray` says which cell somebody looks at, `Grid.take` digs it out, `Grid.put` lays one. For caves that are dark turn on `lit`. `brightholm` is a whole game of it.


On a `Grid`:

```lua
--- Digs where somebody looks. It needs a button called dig.
function tick(dt)
    for _, p in players() do
        if p.node and p:hit("dig") then
            local hit = self:ray(p.node.at + vec(0, 1.5, 0), p.look, 5)
            if hit then
                self:take(hit.cell)
                fx.puff(hit.at)
            end
        end
    end
end
```

## See what a script builds

*A level a script makes, seen before you press Play.*

What you place by hand looks in the view as it does in the game. What a script makes is not there before the game runs, unless the script has a function `preview`: that one runs by itself while you build, whenever something was changed, and what it spawns and lays stands in the view. Nothing of it is saved. Let `start` and `preview` call the same function, and both look the same. View, What scripts build turns it off.


On a `Grid`:

```lua
--- A round tower of blocks.
high = export("high", 8, "How many blocks high.", 1, 60)
local function build()
    for y = 0, high - 1 do
        for i = 0, 23 do
            local at = vec(0, y, -4):turned(vec(0, i * 15, 0))
            self:put(vec(math.round(at.x), y, math.round(at.z)), if y % 3 == 2 then "wood" else "brick")
        end
    end
end
function start() build() end
function preview() build() end
```

## Let the sun rise and set

*Day and night, and lamps that come on.*

Set `look` of the `Sky` to hours, and this script lets the time pass. Warm lamps against a cool night make a place: give every `Lamp` something that seems to shine.


On a `Sky`:

```lua
--- A day passes in so many minutes.
local minutes = export("minutes", 6, "How long a day and a night are.", 0.5, 60)

function tick(dt)
    self.hour = (self.hour + dt * 24 / (minutes * 60)) % 24
    local dark = self.hour < 6.5 or self.hour > 18
    for _, lamp in world.all("lamps") do lamp.hidden = not dark end
end
```

## Play together

*Friends in the same game: nothing to do for it.*

Everybody who plays gets the scene that `Start` names, with a `Camera` of their own. The first one opens a room and tells the others the short code. They need the same version of the program, and no server.


- `players` gives everybody, `player.node` what they are in the world.
- Something for one of them only: `Player.say`, `Player.shake`, `Player.flash`.
- `game.bot` fills empty places.

On a `Group`:

```lua
--- Greets everybody who comes.
function joined(player)
    screen.say(`{player.name} IS HERE`, player.color)
end
```

## Make it run fast

*What costs time, and what does not.*

gos-engine, Numbers shows how long each picture takes while it plays, and what for.


- Blocks that stand still cost next to nothing. Bodies fall asleep.
- Lamps that lie over each other cost most: give each no more `reach` than it needs.
- Do not search in every `tick`: a few times a second is enough, with `every`.
- Long work goes into a loop with `breathe`: it is spread over many steps.
- Many of the same: use the nodes again instead of making new ones, as `hearthroad` does.

On a `Group`:

```lua
--- Looks around four times a second, not sixty.
near = 0
every(0.25, function() near = #world.near(self.at, 10) end)
```
