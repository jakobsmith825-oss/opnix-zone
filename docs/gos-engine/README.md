<!-- Made by `cargo run -p gos-engine -- docs` from the code. Change the code, not this. -->

# gos-engine: the manual

* [Guide](guide.md): first steps, the workspaces, and how things are done
* [Nodes](nodes.md): every kind, its properties and what it signals
* [Scripts](scripts.md): every function
* [Workshop](workshop.md): models, sprites, sounds, songs and tiles
* [`gos.d.luau`](gos.d.luau): the same as types, for editors that know Luau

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
* [Stack](nodes.md#stack) - Puts what is in it side by side, under each other or in rows, so that nothing has to be placed by hand.
* [Menu](nodes.md#menu) - A page with buttons and more in it, for a controller, the keys or the mouse: a main menu, a
* [Button](nodes.md#button) - Something to press in a `Menu`.
* [Switch](nodes.md#switch) - On or off, in a `Menu`.
* [Slider](nodes.md#slider) - A number to be pulled up and down, in a `Menu`.
* [Field](nodes.md#field) - A line to write into, in a `Menu`. With a controller up and down go through the letters.
* [Tabs](nodes.md#tabs) - Pages behind each other, in a `Menu`: the first tab shows the first thing in it, the second the second.
* [Slots](nodes.md#slots) - Rows of places with things in them: a bag, a hotbar, a shop. In a `Menu` they can be chosen.
* [Dial](nodes.md#dial) - A ring that is more or less full: a clock, a charge, what is left until it can be used again.
* [Radar](nodes.md#radar) - A small map from above, with a dot for everything of some groups. The player is in the middle.

