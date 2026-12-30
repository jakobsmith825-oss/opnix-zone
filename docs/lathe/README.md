<!-- Made by `cargo run -p lathe -- docs` from the code. Change the code, not this. -->

# LATHE: the manual

* [Nodes](nodes.md): every kind, its properties and what it signals
* [Scripts](scripts.md): every function
* [Workshop](workshop.md): models, sprites, sounds, songs and tiles
* [`lathe.d.luau`](lathe.d.luau): the same as types, for editors that know Luau

## Kinds of nodes

**ORDER**

* [Group](nodes.md#group) - Holds other nodes together. Move it and they all move.
* [Scene](nodes.md#scene) - Puts another scene here, as often as you like: a tree, an enemy, a room.
* [Sky](nodes.md#sky) - Air, light and sound of the place, and the rules of its world. One to a scene.

**LOOK**

* [Model](nodes.md#model) - Shows a model, and plays its movements.
* [Sprite](nodes.md#sprite) - Shows a picture made of pixels, standing in the world. Give it thickness and it is a toy.
* [Words](nodes.md#words) - Words that stand in the world.
* [Lamp](nodes.md#lamp) - Light from one place. Put it where something seems to shine.
* [Sparks](nodes.md#sparks) - Sparks, smoke, rain: many small things that come from here.
* [Land](nodes.md#land) - The land: hills from a number, with a flat place in the middle to build on if you like.
* [Sound](nodes.md#sound) - A sound that is heard from here.

**PHYSICS**

* [Solid](nodes.md#solid) - A wall, a floor, a crate that does not move. A script may move it, and then it carries what stands on it.
* [Mover](nodes.md#mover) - A solid that moves along its path by itself: a lift, a platform, a saw.
* [Body](nodes.md#body) - Falls, rolls, tips over and is pushed about.
* [Walker](nodes.md#walker) - Someone who walks, runs and jumps: a player or an enemy. Moves by itself if you say how.
* [Zone](nodes.md#zone) - A place that notices who comes in and goes out: a coin, a door, a finish line.
* [Grid](nodes.md#grid) - A world of cells, painted with tiles: levels from the side, houses, whole block worlds.
* [Joint](nodes.md#joint) - Holds two bodies together, and may be a motor.

**PLAY**

* [Robot](nodes.md#robot) - A jointed robot that runs, jumps and falls by itself when it stands in a walker. Wears its player's color.
* [Start](nodes.md#start) - Where players come in. Each gets the scene, on a place of their own beside the others.
* [Spawner](nodes.md#spawner) - Puts a scene in, again and again: enemies, meteors, customers.
* [Camera](nodes.md#camera) - The eye. One that stands in a player's scene is that player's own.
* [Timer](nodes.md#timer) - Counts down, and says when it is over.

**SCREEN**

* [Label](nodes.md#label) - Words on the screen.
* [Bar](nodes.md#bar) - A bar that is more or less full: health, fuel, time.
* [Panel](nodes.md#panel) - A plain plate behind other things on the screen.
* [Picture](nodes.md#picture) - A sprite on the screen.
* [Choices](nodes.md#choices) - Things to choose from, with a controller, the keys or the mouse. Everybody waits while it is open.

