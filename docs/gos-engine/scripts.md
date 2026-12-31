<!-- Made by `cargo run -p gos-engine -- docs` from the code. Change the code, not this. -->

# Scripts

Scripts are [Luau](https://luau.org): Lua with types, `+=` and vectors. Each node that runs one has its own. A variable without `local` belongs to the node: others read it as `node.name`, and a `Label` shows it with `{name}`.

```lua
--- A door that opens for whoever has the key.
local high = export("high", 3, "How far it goes up, in metres.")

function enter(who)
    if who.player.key then
        sound.play("power", self.at)
        self:tween("at", self.at + vec(0, high, 0), 0.6)
    end
end
```

## Called by the engine

* `function start()` - Once, when the node is there. What stands in it has started before.
* `function tick(dt: number)` - Sixty times a second. `dt` is the time that has passed. The only place where `wait` cannot be used.
* `function preview()` - At the desk instead of `start`, whenever something was changed: what it spawns and lays is seen in the view, as it will be when the game runs. It is only shown, never saved.
`function preview() build() end`
* `function joined(player: Player)` - Somebody plays from now on. Called for everybody at the beginning too, on every node that has it.
* `function left(player: Player)` - Somebody is gone. Called on every node that has it.

## Everywhere

**`self: Node`**  
The node this script runs on.

**`wait(seconds: number?)`**  
Pauses here, while everything else goes on. Without a number, until the next step.

**`breathe`**  
For long work, inside its loop: pauses until the next step, but only if there has been enough work in this one. So  
it is done as soon as can be, and the game goes on smoothly, on a slow computer too.  
`for _, c in cells do grow(c) breathe() end`

**`ask(title: string, words: string, choices: {string}?): (number, string, Player)`**  
Shows words and what one can answer, and waits until somebody has. Gives which one, counted from 1, its words, and who. Everybody else waits too.  
`if ask("OLD MARN", "WILL YOU HELP US?", { "YES", "NO" }) == 1 then ... end`

**`export(name: string, usual: any, about: string, low: number?, high: number?): any`**  
A value that is set in the inspector, for each node. It is a variable from then on.  
For names of things say which: `export("drops", "coin", "What it leaves", "scene")`.

**`signal(name: string, about: string, ...)`**  
Says that this script sends a signal, so that others see it listed. Send it with `self:send(name, ...)`.

**`after(seconds: number, what: function)`**  
Calls a function later, unless this node is gone by then.

**`every(seconds: number, what: function)`**  
Calls a function again and again, until it gives `false` or this node is gone.

**`vec(x: number?, y: number?, z: number?): vector`**  
A vector: right, up, and toward the viewer. `v.x`, `v + w`, `v * 2` work as one would think.

**`color(name: any, green: number?, blue: number?): vector`**  
A color from its name or from `#ff8800`; or from red, green and blue, each 0 to 1.

**`random(from: number?, to: number?): number`**  
A number between two, by chance. `random(6)` is a whole one from 1 to 6; `random()` is between 0 and 1.

**`chance(share: number): boolean`**  
True so often: `chance(0.25)` one time in four.

**`pick(list: table): any`**  
One of a list, by chance.

**`lerp(from: any, to: any, share: number): any`**  
Between two numbers or vectors: 0 is the first, 1 the second.

**`approach(from: any, to: any, most: number): any`**  
From one number or vector toward another, by no more than so much. Good in `tick`: `x = approach(x, 10, speed * dt)`.

**`noise(x: number, y: number?, z: number?): number`**  
A soft hilly number from 0 to 1 for a place: near places give near numbers.

**`players(): {Player}`**  
Everyone who plays.

**`run(what: function, with: ...any)`**  
Runs something beside everything else. It may `wait`. What stands behind its name is given to it.  
 `run(open, door)`

**`use(name: string): table`**  
The functions of another script, for what several share: `local tools = use("tools")`.

**`print(things: ...any)`**  
Writes into the OUTPUT below the view, to see what is going on.


## world

**`world.spawn(scene: string, at: vector?, inside: Node?): Node`**  
Puts a scene into the world, or into a node. Gives the new node; its `start` has run.  
 `world.spawn("bullet", self.at + self.ahead)`

**`world.find(name: string): Node?`**  
The first node of that name.

**`world.all(group: string): {Node}`**  
All nodes of a group. `for _, enemy in world.all("enemies") do ... end`

**`world.near(at: vector, far: number, group: string?): {Node}`**  
Walkers and bodies within so many metres of a place, nearest first. If you name a group: all of that group, levers and doors too.

**`world.ray(from: vector, way: vector, far: number?, group: string?): table?`**  
What a straight line first meets: `{node, at, normal, far}`, or nothing. The one who asks is not in the way.  
 `local hit = world.ray(self.at, self.ahead, 50)`

**`world.ground(at: vector): number?`**  
How high the ground is below a place, if there is any within 200 metres.

**`world.time(): number`**  
Seconds since this scene began.

**`world.pace(speed: number)`**  
How fast time goes, for slow motion: 1 is as usual, 0.3 is slow.

**`world.go(scene: string)`**  
Goes to another scene, everybody.

**`world.again()`**  
Begins this scene anew.


## game

**`game.win(words: string?)`**  
Wins the game, for everybody, with some words about it.

**`game.lose(words: string?)`**  
Loses the game, for everybody, with some words about it.

**`game.bot(name: string?, color: color?): Player`**  
A player moved by a script, to fill empty places. Gives them: `bot:push(way)`, `bot:press("jump")`.


## sound

**`sound.play(name: string, at: vector?, volume: number?, pitch: number?)`**  
Plays a sound: from a place, or everywhere if you name none. Volume and pitch are 1 as made.  
 `sound.play("coin", self.at)`

**`sound.song(name: string)`**  
Changes the song. `""` is silence.

**`sound.heat(share: number)`**  
How much of the song's drums and bass is heard: 0 is calm, 1 is a fight.


## fx

**`fx.burst(at: vector, color: color?, many: number?, speed: number?)`**  
Sparks that fly apart.

**`fx.blast(at: vector, size: number?, color: color?)`**  
Fire, smoke and pieces, so many metres large. The view shakes for those who are near.

**`fx.words(at: vector, words: string, color: color?)`**  
Words that rise from a place and fade: how hard a hit was, what was found.

**`fx.puff(at: vector, color: color?, many: number?, size: number?)`**  
A puff of dust or smoke.

**`fx.ring(at: vector, color: color?, far: number?)`**  
A ring of light that runs outward so far.

**`fx.bolt(from: vector, to: vector, color: color?)`**  
Lightning from one place to another.

**`fx.beam(from: vector, to: vector, color: color?)`**  
A straight line of light, there and gone: a shot, a laser.

**`fx.flash(at: vector, color: color?, size: number?)`**  
A ball of light, there and gone.


## screen

**`screen.say(words: string, color: color?)`**  
A line of words in the middle of everybody's screen for a few seconds.

**`screen.shake(hard: number)`**  
The view shakes, for everybody: 0.2 is a knock, 1 is an earthquake.

**`screen.flash(color: color?, strong: number?)`**  
The whole screen lights up for a moment.


## save

**`save.set(name: string, value: any)`**  
Keeps something for the next time this game is played: a number, words, yes and no, or a table of these.  
 `save.set("bag", { gold = 12, things = { "sword", "key" } })`

**`save.get(name: string, usual: any?): any`**  
What was kept, or `usual` if there is nothing yet.

**`save.best(name: string, value: number): boolean`**  
Keeps a number if it is higher than the one kept. True if it was: a new best.


## Node

**`node:find(name: string): Node?`**  
The first node of that name inside this one.

**`node:kids(): {Node}`**  
What stands directly in it.

**`node:is(group: string): boolean`**  
Whether it is of that group.

**`node:join(group: string, yes: boolean?)`**  
Puts it into a group, or takes it out with `false`.

**`node:remove(after: number?)`**  
Takes it out of the world, with everything in it; after so many seconds, if you say.

**`node:far(to: any): number`**  
How far it is to a place or to another node, in metres.

**`node:toward(to: any): vector`**  
The way to a place or another node, 1 long.

**`node:out(place: vector): vector`**  
A place seen from this node, in the world: `self:out(vec(0, 1, -2))` is one up and two ahead of it.

**`node:look_at(to: any, up: boolean?)`**  
Turns it to look at a place or another node; only around, unless `up` is true.

**`node:push(by: vector, at: vector?)`**  
Pushes a walker or a body: metres a second it gets at once. At a place, a body turns with it.

**`node:tween(what: string, to: any, seconds: number, how: string?)`**  
Changes something over time: where it is, a number, a color. `how` is "smooth", "in", "out", "bounce", "spring" or "straight".  
 `door:tween("own_at", vec(0, 3, 0), 0.8, "bounce")`

**`node:after(seconds: number, what: function)`**  
Calls a function after so many seconds, unless this node is gone by then.

**`node:every(seconds: number, what: function)`**  
Calls a function again and again, as long as this node is there. It ends when the function gives `false`.

**`node:on(signal: string, what: function)`**  
Calls a function whenever that happens to this node: a signal of its kind, or one a script sends.  
 `button:on("enter", function(who) ... end)`

**`node:send(signal: string, with: ...any)`**  
Tells whoever listens that something happened to this node.


## Walker

**`walker:walk(way: vector)`**  
Walks that way: at most 1 long, times its speed. It goes on until told otherwise. For enemies, and for `moves = "script"`.

**`walker:go(to: vector): boolean`**  
Finds its own way to a place, around walls and up stairs. `arrived` is called there. False if there is none.

**`walker:stop()`**  
Stands still.

**`walker:jump(high: number?, anyway: boolean?): boolean`**  
Jumps, if it stands or has a jump left; so high, if you say. With `anyway` it jumps in the air as well.


## Model

**`model:play(clip: string, limb: string?, pace: number?)`**  
Plays a movement over the one it makes, once, or until `halt` if it goes round. With a limb only that one  
 and what hangs from it move: an arm strikes while the legs go on walking. Can be asked of anything with a model in it.  
 `self:play("attack", "arm_right")`

**`model:halt(clip: string?)`**  
Stops with what `play` began; with all of it, if none is named.

**`model:reach(limb: string, to: any?)`**  
A hand or a foot goes to a place or another node and stays there, and the arm or leg bends with it. Without a place it lets go.  
 `self:reach("hand_left", lever.at)`

**`model:aim(limb: string, to: any?)`**  
Turns a head or a turret to look at a place or another node, as far as a neck can. Without a place it looks ahead again.  
 `self:aim("head", player.at)`

**`model:bend(limb: string, by: vector?)`**  
Turns a limb further than its movement does, in degrees around x, y and z: a jaw, a tail, a hatch. Without a number it lets go.  
 `self:bend("tail", vec(0, math.sin(time * 6) * 20, 0))`

**`model:limb_at(limb: string): vector`**  
Where the far end of a limb is in the world: the hand of an arm, the end of a barrel.


## Zone

**`zone:inside(): {Node}`**  
Who is in it now.


## Grid

**`grid:put(cell: vector, tile: string, turns: number?)`**  
Lays a tile into a cell, by its name; the cell is counted in whole numbers.

**`grid:take(cell: vector)`**  
Takes away what is in a cell.

**`grid:tile(cell: vector): string?`**  
The name of the tile in a cell, if there is one.

**`grid:turns(cell: vector): number`**  
The quarter turns of the tile in a cell.

**`grid:fill(from: vector, to: vector, tile: string?, over: string?): number`**  
Lays every cell between two corners; without a tile it takes them. With `over` only those that hold  
 that tile; `""` is those that are empty. Gives how many are different now. For whole worlds: what is  
 filled in is solid and lit a moment after the last of it.  
 `grid:fill(vec(0, 0, 0), vec(63, 10, 63), "stone")`

**`grid:vein(from: vector, to: vector, tile: string?, how: table?): number`**  
The same where a soft hilly number is higher than `above`, 0 to 1: caves, veins of ore. Hills are  
 `large` cells wide; with another `seed` they lie elsewhere. `flat` makes them so many times lower than wide.  
 `grid:vein(low, high, "coal", { over = "stone", above = 0.8, large = 5, seed = 3 })`

**`grid:top(x: number, z: number): number?`**  
How high the highest solid cell of a column is; its `y`. Nothing if there is none.

**`grid:light(cell: vector): (number, number)`**  
How bright it is in a cell of a grid that is `lit`, 0 to 1: from lamps and what else shines, and from the sky.  
 (By night the sky is as open as by day; ask it what time it is.)  
 `local lamps, sky = grid:light(cell)`

**`grid:ray(from: vector, way: vector, far: number?): table?`**  
The first cell a straight line meets, water aside: `{cell, before, tile, far, at}`, or nothing. `before` is the empty one  
 in front of it, where something can be laid.  
 `local hit = grid:ray(eye, player.look, 5)`

**`grid:mark()`**  
Remembers all of it as it is now. `pack` then only writes down what has changed since.

**`grid:pack(): string`**  
What is different since `mark`, or since the game was made, in letters: to be kept with `save.set`.

**`grid:unpack(words: string): boolean`**  
Puts back what `pack` has given. False if that is damaged.

**`grid:cell(at: vector): vector`**  
The cell a place of the world is in.

**`grid:middle(cell: vector): vector`**  
The middle of a cell, in the world.

**`grid:all(tile: string, near: vector?, far: number?): {vector}`**  
All cells of a tile. With a cell and how far: only those around it, the nearest first.  
 `local ore = grid:all("iron", grid:cell(self.at), 12)[1]`


## Player

**`player:held(button: string): boolean`**  
Whether a button is down. The buttons are listed under GAME; players may have moved them.

**`player:hit(button: string): boolean`**  
Whether a button has just been pressed.

**`player:off(button: string): boolean`**  
Whether a button has just been let go.

**`player:say(words: string, color: color?)`**  
A line of words on this player's screen only.

**`player:shake(hard: number)`**  
This player's view shakes: 0.2 is a knock, 1 is an earthquake.

**`player:rumble(hard: number, seconds: number?)`**  
This player's controller shakes, 0 to 1, for so many seconds.

**`player:flash(color: color?, strong: number?)`**  
This player's screen lights up for a moment.

**`player:over(height: number?): vector?`**  
The place under this player's mouse pointer, at that height; for a `Camera` that `points`. Nothing  
 while a controller is in hand, or the pointer is on a button or a plate of the screen.  
 `local at = player:over(0)`

**`player:bring(): Node?`**  
Puts them back to their start; brings them back in if they are gone.

**`player:push(way: vector)`**  
For bots: which way they push, in the world.

**`player:press(button: string, down: boolean?)`**  
For bots: presses a button; with `down` it stays down until `down` is false.

**`player:aim(at: vector)`**  
Turns somebody's eyes to a place, once: a bot, or a player who has just been put somewhere.

* `player.name: string` - What they call themselves.
* `player.number: number` - 1 for whoever hosts, 2 for the next...
* `player.color: vector` - The color they chose.
* `player.node: Node?` - What they are in the world. Set it to play something else: a car, a turret.
* `player.team: number` - Their team. 0 is none.
* `player.step: vector` - Which way they push: x is right, z is toward the viewer, at most 1 long. As the camera sees it, not the world.
* `player.way: vector` - The same, turned into the world: where they want to go.
* `player.look: vector` - The way they look, 1 long.
* `player.bot: boolean` - Moved by a script.

## vector

**`vector:length(): number`**  
How long it is.

**`vector:round(): vector`**  
With whole numbers, each the nearest: for cells.

**`vector:floor(): vector`**  
With whole numbers, each the next one down.

**`vector:unit(): vector`**  
The same way, 1 long; zero stays zero.

**`vector:flat(): vector`**  
The same without its height.

**`vector:dot(with: vector): number`**  
How much of it goes the way of another: 0 is across, below 0 is against.

**`vector:cross(with: vector): vector`**  
What stands upright on both.

**`vector:far(to: vector): number`**  
How far it is to another place.

**`vector:limit(most: number): vector`**  
No longer than this.

**`vector:turned(by: vector): vector`**  
Turned by so many degrees around x, y and z.

**`vector:whole(): vector`**  
Each of its numbers made whole.


## From Luau itself

* `math.sin(x: number): number` - A wave between -1 and 1. A whole round is 2 * math.pi.
* `math.cos(x: number): number` - The same wave, a quarter of a round ahead.
* `math.abs(x: number): number` - Without its minus.
* `math.min(a: number, b: number): number` - The smallest.
* `math.max(a: number, b: number): number` - The largest.
* `math.clamp(x: number, low: number, high: number): number` - The nearest between low and high.
* `math.floor(x: number): number` - The next whole number down.
* `math.ceil(x: number): number` - The next whole number up.
* `math.round(x: number): number` - The nearest whole number.
* `math.sqrt(x: number): number` - What times itself is this.
* `math.sign(x: number): number` - -1, 0 or 1.
* `math.atan2(y: number, x: number): number` - The angle to a point, in radians.
* `math.rad(degrees: number): number` - Radians from degrees.
* `math.deg(radians: number): number` - Degrees from radians.
* `math.pi` - Half a round, in radians.
* `math.huge` - More than any number.
* `table.insert(list: table, thing: any)` - Puts something at the end of a list.
* `table.remove(list: table, place: number?): any` - Takes the last, or the one at a place, out of a list and gives it.
* `table.sort(list: table, before: function?)` - Puts a list in order. `before(a, b)` says whether a comes first.
* `table.find(list: table, thing: any): number?` - Where in a list something is.
* `table.clear(list: table)` - Empties it.
* `table.concat(list: table, between: string): string` - All of a list's words as one.
* `string.format(how: string, ...any): string` - Words with numbers in them: `string.format("%d:%02d", 3, 7)` is 3:07.
* `string.upper(text: string): string` - IN CAPITALS.
* `string.sub(text: string, from: number, to: number): string` - A part of it.
* `tostring(thing: any): string` - Anything as words.
* `tonumber(text: string): number?` - Words as a number.
* `ipairs(list: table)` - `for i, thing in ipairs(list) do` goes through a list.
* `pairs(table: table)` - `for name, thing in pairs(t) do` goes through everything in a table.
* `typeof(thing: any): string` - What something is: "number", "string", "vector"...
* `print(...any)` - Writes to the OUTPUT under the view. Nobody who plays sees it.
