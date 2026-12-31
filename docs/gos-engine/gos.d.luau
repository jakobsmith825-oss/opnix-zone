-- Made by `cargo run -p gos-engine -- docs` from the code. For editors that know Luau.

declare class Player
    --- What they call themselves.
    name: string
    --- 1 for whoever hosts, 2 for the next...
    number: number
    --- The color they chose.
    color: vector
    --- What they are in the world. Set it to play something else: a car, a turret.
    node: Node?
    --- Their team. 0 is none.
    team: number
    --- Which way they push: x is right, z is toward the viewer, at most 1 long. As the camera sees it, not the world.
    step: vector
    --- The same, turned into the world: where they want to go.
    way: vector
    --- The way they look, 1 long.
    look: vector
    --- Moved by a script.
    bot: boolean
    --- Whether a button is down. The buttons are listed under GAME; players may have moved them.
    held: (self: Player, button: string) -> boolean
    --- Whether a button has just been pressed.
    hit: (self: Player, button: string) -> boolean
    --- Whether a button has just been let go.
    off: (self: Player, button: string) -> boolean
    --- A line of words on this player's screen only.
    say: (self: Player, words: string, color: (vector | string)?) -> ()
    --- This player's view shakes: 0.2 is a knock, 1 is an earthquake.
    shake: (self: Player, hard: number) -> ()
    --- This player's controller shakes, 0 to 1, for so many seconds.
    rumble: (self: Player, hard: number, seconds: number?) -> ()
    --- This player's screen lights up for a moment.
    flash: (self: Player, color: (vector | string)?, strong: number?) -> ()
    --- The place under this player's mouse pointer, at that height; for a `Camera` that `points`. Nothing
    --- while a controller is in hand, or the pointer is on a button or a plate of the screen.
    --- `local at = player:over(0)`
    over: (self: Player, height: number?) -> vector?
    --- Puts them back to their start; brings them back in if they are gone.
    bring: (self: Player) -> Node?
    --- For bots: which way they push, in the world.
    push: (self: Player, way: vector) -> ()
    --- For bots: presses a button; with `down` it stays down until `down` is false.
    press: (self: Player, button: string, down: boolean?) -> ()
    --- Turns somebody's eyes to a place, once: a bot, or a player who has just been put somewhere.
    aim: (self: Player, at: vector) -> ()
    [string]: any
end

declare class Node
    --- Where it is in the world, in metres. Change it to move it at once.
    at: vector
    --- How it is turned in the world, in degrees around x, y and z.
    turn: vector
    --- How large it is; 1 is as it was made. A single number will do.
    scale: vector
    --- Where it is, seen from the node it stands in.
    own_at: vector
    --- How it is turned, seen from the node it stands in.
    own_turn: vector
    --- How fast a walker or a body goes, in metres a second. Change it to throw it.
    velocity: vector
    --- How a body turns, in degrees a second around x, y and z.
    turning: vector
    --- Not drawn, and nothing in it either. A hidden zone notices nobody.
    hidden: boolean
    --- What it is called.
    name: string
    --- What it is: "Walker", "Zone"... Can only be read.
    kind: string
    --- The node it stands in. Can only be read.
    parent: Node?
    --- Whether it is still there. Nothing else can be asked of one that is gone. Can only be read.
    alive: boolean
    --- Whose it is, for everything in a player's scene. Can only be read.
    player: Player?
    --- For walkers: it stands on something. Can only be read.
    grounded: boolean
    --- For walkers: it is in water, or in another tile that is `wet`. Can only be read.
    swims: boolean
    --- The way it looks, 1 long. Can only be read.
    ahead: vector
    --- The scene it was made from. Can only be read.
    scene: string
    --- Seconds since its movement or its time began. Can only be read.
    clock: number
    --- The first node of that name inside this one.
    find: (self: Node, name: string) -> Node?
    --- What stands directly in it.
    kids: (self: Node) -> { Node }
    --- Whether it is of that group.
    is: (self: Node, group: string) -> boolean
    --- Puts it into a group, or takes it out with `false`.
    join: (self: Node, group: string, yes: boolean?) -> ()
    --- Takes it out of the world, with everything in it; after so many seconds, if you say.
    remove: (self: Node, after: number?) -> ()
    --- How far it is to a place or to another node, in metres.
    far: (self: Node, to: any) -> number
    --- The way to a place or another node, 1 long.
    toward: (self: Node, to: any) -> vector
    --- A place seen from this node, in the world: `self:out(vec(0, 1, -2))` is one up and two ahead of it.
    out: (self: Node, place: vector) -> vector
    --- Turns it to look at a place or another node; only around, unless `up` is true.
    look_at: (self: Node, to: any, up: boolean?) -> ()
    --- Pushes a walker or a body: metres a second it gets at once. At a place, a body turns with it.
    push: (self: Node, by: vector, at: vector?) -> ()
    --- Changes something over time: where it is, a number, a color. `how` is "smooth", "in", "out", "bounce", "spring" or "straight".
    --- `door:tween("own_at", vec(0, 3, 0), 0.8, "bounce")`
    tween: (self: Node, what: string, to: any, seconds: number, how: string?) -> ()
    --- Calls a function after so many seconds, unless this node is gone by then.
    after: (self: Node, seconds: number, what: (...any) -> ...any) -> ()
    --- Calls a function again and again, as long as this node is there. It ends when the function gives `false`.
    every: (self: Node, seconds: number, what: (...any) -> ...any) -> ()
    --- Calls a function whenever that happens to this node: a signal of its kind, or one a script sends.
    --- `button:on("enter", function(who) ... end)`
    on: (self: Node, signal: string, what: (...any) -> ...any) -> ()
    --- Tells whoever listens that something happened to this node.
    send: (self: Node, signal: string, with: ...any) -> ()
    --- Walks that way: at most 1 long, times its speed. It goes on until told otherwise. For enemies, and for `moves = "script"`.
    walk: (self: Node, way: vector) -> ()
    --- Finds its own way to a place, around walls and up stairs. `arrived` is called there. False if there is none.
    go: (self: Node, to: vector) -> boolean
    --- Stands still.
    stop: (self: Node) -> ()
    --- Jumps, if it stands or has a jump left; so high, if you say. With `anyway` it jumps in the air as well.
    jump: (self: Node, high: number?, anyway: boolean?) -> boolean
    --- Who is in it now.
    inside: (self: Node) -> { Node }
    --- Lays a tile into a cell, by its name; the cell is counted in whole numbers.
    put: (self: Node, cell: vector, tile: string, turns: number?) -> ()
    --- Takes away what is in a cell.
    take: (self: Node, cell: vector) -> ()
    --- The name of the tile in a cell, if there is one.
    tile: (self: Node, cell: vector) -> string?
    --- The quarter turns of the tile in a cell.
    turns: (self: Node, cell: vector) -> number
    --- Lays every cell between two corners; without a tile it takes them. With `over` only those that hold
    --- that tile; `""` is those that are empty. Gives how many are different now. For whole worlds: what is
    --- filled in is solid and lit a moment after the last of it.
    --- `grid:fill(vec(0, 0, 0), vec(63, 10, 63), "stone")`
    fill: (self: Node, from: vector, to: vector, tile: string?, over: string?) -> number
    --- The same where a soft hilly number is higher than `above`, 0 to 1: caves, veins of ore. Hills are
    --- `large` cells wide; with another `seed` they lie elsewhere. `flat` makes them so many times lower than wide.
    --- `grid:vein(low, high, "coal", { over = "stone", above = 0.8, large = 5, seed = 3 })`
    vein: (self: Node, from: vector, to: vector, tile: string?, how: { [any]: any }?) -> number
    --- How high the highest solid cell of a column is; its `y`. Nothing if there is none.
    top: (self: Node, x: number, z: number) -> number?
    --- How bright it is in a cell of a grid that is `lit`, 0 to 1: from lamps and what else shines, and from the sky.
    --- (By night the sky is as open as by day; ask it what time it is.)
    --- `local lamps, sky = grid:light(cell)`
    light: (self: Node, cell: vector): (number, number) -> ()
    --- The first cell a straight line meets, water aside: `{cell, before, tile, far, at}`, or nothing. `before` is the empty one
    --- in front of it, where something can be laid.
    --- `local hit = grid:ray(eye, player.look, 5)`
    ray: (self: Node, from: vector, way: vector, far: number?) -> { [any]: any }?
    --- Remembers all of it as it is now. `pack` then only writes down what has changed since.
    mark: (self: Node) -> ()
    --- What is different since `mark`, or since the game was made, in letters: to be kept with `save.set`.
    pack: (self: Node) -> string
    --- Puts back what `pack` has given. False if that is damaged.
    unpack: (self: Node, words: string) -> boolean
    --- The cell a place of the world is in.
    cell: (self: Node, at: vector) -> vector
    --- The middle of a cell, in the world.
    middle: (self: Node, cell: vector) -> vector
    --- All cells of a tile. With a cell and how far: only those around it, the nearest first.
    --- `local ore = grid:all("iron", grid:cell(self.at), 12)[1]`
    all: (self: Node, tile: string, near: vector?, far: number?) -> { vector }
    [string]: any
end

declare fx: {
    --- Sparks that fly apart.
    burst: (at: vector, color: (vector | string)?, many: number?, speed: number?) -> (),
    --- Fire, smoke and pieces, so many metres large. The view shakes for those who are near.
    blast: (at: vector, size: number?, color: (vector | string)?) -> (),
    --- Words that rise from a place and fade: how hard a hit was, what was found.
    words: (at: vector, words: string, color: (vector | string)?) -> (),
    --- A puff of dust or smoke.
    puff: (at: vector, color: (vector | string)?, many: number?, size: number?) -> (),
    --- A ring of light that runs outward so far.
    ring: (at: vector, color: (vector | string)?, far: number?) -> (),
    --- Lightning from one place to another.
    bolt: (from: vector, to: vector, color: (vector | string)?) -> (),
    --- A straight line of light, there and gone: a shot, a laser.
    beam: (from: vector, to: vector, color: (vector | string)?) -> (),
    --- A ball of light, there and gone.
    flash: (at: vector, color: (vector | string)?, size: number?) -> (),
}

declare game: {
    --- Wins the game, for everybody, with some words about it.
    win: (words: string?) -> (),
    --- Loses the game, for everybody, with some words about it.
    lose: (words: string?) -> (),
    --- A player moved by a script, to fill empty places. Gives them: `bot:push(way)`, `bot:press("jump")`.
    bot: (name: string?, color: (vector | string)?) -> Player,
}

declare save: {
    --- Keeps something for the next time this game is played: a number, words, yes and no, or a table of these.
    --- `save.set("bag", { gold = 12, things = { "sword", "key" } })`
    set: (name: string, value: any) -> (),
    --- What was kept, or `usual` if there is nothing yet.
    get: (name: string, usual: any?) -> any,
    --- Keeps a number if it is higher than the one kept. True if it was: a new best.
    best: (name: string, value: number) -> boolean,
}

declare screen: {
    --- A line of words in the middle of everybody's screen for a few seconds.
    say: (words: string, color: (vector | string)?) -> (),
    --- The view shakes, for everybody: 0.2 is a knock, 1 is an earthquake.
    shake: (hard: number) -> (),
    --- The whole screen lights up for a moment.
    flash: (color: (vector | string)?, strong: number?) -> (),
}

declare sound: {
    --- Plays a sound: from a place, or everywhere if you name none. Volume and pitch are 1 as made.
    --- `sound.play("coin", self.at)`
    play: (name: string, at: vector?, volume: number?, pitch: number?) -> (),
    --- Changes the song. `""` is silence.
    song: (name: string) -> (),
    --- How much of the song's drums and bass is heard: 0 is calm, 1 is a fight.
    heat: (share: number) -> (),
}

declare world: {
    --- Puts a scene into the world, or into a node. Gives the new node; its `start` has run.
    --- `world.spawn("bullet", self.at + self.ahead)`
    spawn: (scene: string, at: vector?, inside: Node?) -> Node,
    --- The first node of that name.
    find: (name: string) -> Node?,
    --- All nodes of a group. `for _, enemy in world.all("enemies") do ... end`
    all: (group: string) -> { Node },
    --- Walkers and bodies within so many metres of a place, nearest first. If you name a group: all of that group, levers and doors too.
    near: (at: vector, far: number, group: string?) -> { Node },
    --- What a straight line first meets: `{node, at, normal, far}`, or nothing. The one who asks is not in the way.
    --- `local hit = world.ray(self.at, self.ahead, 50)`
    ray: (from: vector, way: vector, far: number?, group: string?) -> { [any]: any }?,
    --- How high the ground is below a place, if there is any within 200 metres.
    ground: (at: vector) -> number?,
    --- Seconds since this scene began.
    time: () -> number,
    --- How fast time goes, for slow motion: 1 is as usual, 0.3 is slow.
    pace: (speed: number) -> (),
    --- Goes to another scene, everybody.
    go: (scene: string) -> (),
    --- Begins this scene anew.
    again: () -> (),
}

--- The node this script runs on.
declare self: Node
--- Pauses here, while everything else goes on. Without a number, until the next step.
declare wait: (seconds: number?) -> ()
--- For long work, inside its loop: pauses until the next step, but only if there has been enough work in this one. So
--- it is done as soon as can be, and the game goes on smoothly, on a slow computer too.
--- `for _, c in cells do grow(c) breathe() end`
declare breathe: Node
--- Shows words and what one can answer, and waits until somebody has. Gives which one, counted from 1, its words, and who. Everybody else waits too.
--- `if ask("OLD MARN", "WILL YOU HELP US?", { "YES", "NO" }) == 1 then ... end`
declare ask: (title: string, words: string, choices: { string}?): (number }, string, Player) -> ()
--- A value that is set in the inspector, for each node. It is a variable from then on.
--- For names of things say which: `export("drops", "coin", "What it leaves", "scene")`.
declare export: (name: string, usual: any, about: string, low: number?, high: number?) -> any
--- Says that this script sends a signal, so that others see it listed. Send it with `self:send(name, ...)`.
declare signal: (name: string, about: string, ...) -> ()
--- Calls a function later, unless this node is gone by then.
declare after: (seconds: number, what: (...any) -> ...any) -> ()
--- Calls a function again and again, until it gives `false` or this node is gone.
declare every: (seconds: number, what: (...any) -> ...any) -> ()
--- A vector: right, up, and toward the viewer. `v.x`, `v + w`, `v * 2` work as one would think.
declare vec: (x: number?, y: number?, z: number?) -> vector
--- A color from its name or from `#ff8800`; or from red, green and blue, each 0 to 1.
declare color: (name: any, green: number?, blue: number?) -> vector
--- A number between two, by chance. `random(6)` is a whole one from 1 to 6; `random()` is between 0 and 1.
declare random: (from: number?, to: number?) -> number
--- True so often: `chance(0.25)` one time in four.
declare chance: (share: number) -> boolean
--- One of a list, by chance.
declare pick: (list: { [any]: any }) -> any
--- Between two numbers or vectors: 0 is the first, 1 the second.
declare lerp: (from: any, to: any, share: number) -> any
--- From one number or vector toward another, by no more than so much. Good in `tick`: `x = approach(x, 10, speed * dt)`.
declare approach: (from: any, to: any, most: number) -> any
--- A soft hilly number from 0 to 1 for a place: near places give near numbers.
declare noise: (x: number, y: number?, z: number?) -> number
--- Everyone who plays.
declare players: () -> { Player }
--- Runs something beside everything else. It may `wait`. What stands behind its name is given to it.
--- `run(open, door)`
declare run: (what: (...any) -> ...any, with: ...any) -> ()
--- The functions of another script, for what several share: `local tools = use("tools")`.
declare use: (name: string) -> { [any]: any }
--- Writes into the OUTPUT below the view, to see what is going on.
declare print: (things: ...any) -> ()
