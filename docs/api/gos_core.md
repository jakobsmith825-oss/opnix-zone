# `gos_core`

Generated from the source by `cargo run -p api_docs`; do not edit by hand.

## `gos_core`

`gos_core` - the heart of gos-engine, the program games are made with: projects, nodes, physics,
scripts and co-op, without a screen. The design is in `docs/GOS_ENGINE.md`.

* [`doc`], [`value`] - what a documented thing is, and what a property can hold.
* [`kinds`], [`scene`] - every kind of node, and the trees they stand in.
* [`assets`], [`project`] - models, sprites, sounds, songs, tiles; a whole game and its folder.
* [`edit`] - changes as messages: undo, and building together.
* [`stage`], [`stride`], [`land`], [`way`] - a game that runs, how walkers go, its ground, and
  finding the way over it.
* [`eye`] - what each player sees it from.
* [`api`], [`script`] - what scripts can call, and the engine that runs them.
* [`preview`] - what scripts build at the desk already, before anybody plays.
* [`debug`] - stopping a game in the middle of a line, and looking around in it.
* [`net`] - what goes between the host and guests.
* [`guide`], [`book`] - the manual: what is told, and what is listed, made from all of the above.


## `gos_core::api`

Every function a script can call. **A new one is one entry here**: its `///` lines, its
arguments and what it gives, in Rust's own types, and what it does. The manual, the help in
the editor and completion while typing are made of the same entries.

```rust
pub struct NodeRef(pub Id);
```

A node, as scripts hold it.

```rust
pub struct PlayerRef(pub u8);
```

Somebody who plays, as scripts hold them.

```rust
pub struct V(pub Vec3);
```

A vector, as scripts hold it.

```rust
pub struct Ink(pub Vec3);
```

A color: a vector, or its name or `#ff8800`.

```rust
pub const FIELDS: &[crate::doc::Prop];
```

What every node has besides the properties of its kind. (`usual` means nothing here.)

```rust
pub const READ_ONLY: &[(&str, &str, &str)];
```

The same, for what can only be read: name, type, what it is.

```rust
pub const PLAYER_FIELDS: &[(&str, &str, &str)];
```

What a player has. Anything else you give one (`player.score = 3`) stays with them until the game ends.

```rust
pub struct Made {
    /// What the manual says of it.
    pub deed: Deed,
    /// Makes it.
    pub make: fn(&Lua) -> mlua::Result<Function>,
}
```

A function, and how it is made for a new engine.

```rust
pub fn all() -> Vec<Made>
```

All of them. Called once for each engine, and by the manual.

```rust
pub fn field(lua: &Lua, cx: &Cx, id: Id, name: &str) -> mlua::Result<Option<L>>
```

Reads one of the things every node has. `None`: it has none of that name.

```rust
pub fn set_field(
    lua: &Lua,
    cx: &Cx,
    id: Id,
    name: &str,
    value: &L,
) -> mlua::Result<bool>
```

Changes one of those things. False: it has none of that name that can be changed.

```rust
pub fn player_field(lua: &Lua, cx: &Cx, id: u8, name: &str) -> mlua::Result<Option<L>>
```

Reads something of a player.

```rust
pub fn set_player_field(
    lua: &Lua,
    cx: &Cx,
    id: u8,
    name: &str,
    value: &L,
) -> mlua::Result<bool>
```

Changes something of a player.

```rust
pub fn told(lua: &Lua, t: Told) -> mlua::Result<L>
```

What a signal tells, for scripts.


## `gos_core::assets`

What is made besides nodes, as data: sprites, sounds, songs and tiles; models are in
[`crate::model`]. How they are drawn and played is the program's business; how they move and
what they measure is here.

```rust
pub const SURFACES: &[&str];
```

What things can be made of, in the order of `oz_core::texture::Surface::ALL`.

```rust
pub const INKS: &str = "0123456789abcdefghijklmnopqrstuvwxyz";
```

The letters pixels are written with; a dot is nothing.

```rust
pub struct Reel {
    /// Its name.
    pub name: String,
    /// The first picture.
    pub from: usize,
    /// The last one.
    pub to: usize,
    /// How many a second.
    pub fps: f32,
}
```

A movement of a sprite: its name, first and last picture, and pictures a second.

```rust
pub struct Sprite {
    /// The colors, up to 36.
    pub inks: Vec<Vec3>,
    /// Each picture is rows of [`INKS`], from the top down; all are as large as the first.
    pub frames: Vec<Vec<String>>,
    /// Its movements.
    pub reels: Vec<Reel>,
}
```

Pictures made of pixels.

* `pub fn sane(mut self) -> Self` - Made safe to use, whoever wrote it: there is at least one picture.
* `pub fn draw(frames: &[&[&str]]) -> Self` - From rows of letters, one picture after another. (For sprites written in Rust.)
* `pub fn inks(mut self, inks: &[&str]) -> Self` - With other colors.
* `pub fn reel(mut self, name: &str, from: usize, to: usize, fps: f32) -> Self` - With a movement.
* `pub fn pieces(&self) -> Vec<(Sprite, (usize, usize))>` - What stands by itself in its first picture, each as a sprite of its own with the place of its upper left pixel: a head, an arm, a leg drawn beside one another are three pieces. From the top down. All pictures are cut in the same places.
* `pub fn holed(&self) -> bool` - Whether something is seen through its first picture.
* `pub fn size(&self) -> (usize, usize)` - How many pixels wide and high.
* `pub fn ink(&self, frame: usize, x: usize, y: usize) -> Option<usize>` - The number of the ink of one pixel; none where there is nothing.
* `pub fn frame(&self, clip: &str, seconds: f32) -> usize` - Which picture is shown so many seconds into a movement.

```rust
pub const USUAL_INKS: [&str; 16];
```

The colors a new sprite has.

```rust
pub const TONE: &[Prop];
```

What a layer of a sound is made with. The editor's sliders, the files and the manual are this list.

```rust
pub type Tone = BTreeMap<String, Value>;
```

A layer of a sound: values for [`TONE`]; those not named are as usual.

```rust
pub struct Sound {
    /// What is heard together.
    pub tones: Vec<Tone>,
    /// How much the place answers, 0 to 1.
    pub echo: f32,
}
```

A short sound.

* `pub fn of(layers: &[(&str, f32, &[(&str, f32)])]) -> Self` - Of these layers: each a wave, a pitch, and more values by name.
* `pub fn echo(mut self, echo: f32) -> Self` - With so much of an answer from the place.
* `pub fn seconds(&self) -> f32` - How long it is.
* `pub fn preset(name: &str, dice: u64) -> Self` - One of [`PRESETS`]; another number is another of its kind.
* `pub fn shaken(&self, dice: u64) -> Self` - The same, a little different everywhere.

```rust
pub fn tone(t: &Tone, name: &str) -> Value
```

One value of a layer.

```rust
pub const PRESETS: [&str; 12];
```

Sounds to begin with.

```rust
pub const SCALES: [&str; 7];
```

The scales songs can be in.

```rust
pub const LEADS: [&str; 10];
```

Who plays the tune.

```rust
pub const BEATS: [&str; 11];
```

How the drums go.

```rust
pub const PADS: [&str; 4] = ["warm", "choir", "organ", "glass"];
```

What lies under it all.

```rust
pub struct Song {
    /// Beats a minute.
    pub bpm: f32,
    /// The key, as a MIDI note: 48 is C.
    pub key: i32,
    /// One of [`SCALES`].
    pub scale: String,
    /// The step of the scale each of the eight bars stands on, 1 to 7.
    pub chords: [i32; 8],
    /// Eight bars of eighth notes: 1 to 7, a to g an octave up, `-` holds, `.` rests.
    pub tune: Vec<String>,
    /// One of [`LEADS`].
    pub lead: String,
    /// The steps the quick notes under the tune go through, 0 to 5.
    pub arp: [usize; 8],
    /// One of [`LEADS`].
    pub arp_voice: String,
    /// One of [`BEATS`].
    pub beat: String,
    /// One of [`PADS`].
    pub pad: String,
    /// How hard the bass bites, 0 to 1.
    pub grit: f32,
    /// The bass between the beats instead of on all of them.
    pub pump: bool,
    /// How late the notes between the beats come, 0 to 1.
    pub swing: f32,
}
```

A piece of music: a tune, chords and a way of playing.

* `pub fn new(bpm: f32, key: i32, scale: &str, chords: [i32; 8], tune: [&str; 8], lead: &str, beat: &str) -> Self` - From its tune, chords and drums.
* `pub fn sane(mut self) -> Self` - Made safe to play: eight bars of eight, and only what there is.
* `pub fn dream(dice: u64) -> Self` - A new one nobody has heard: chords that go well together and a tune that ends at home.

```rust
pub struct Tile {
    /// Its name; scripts ask for it.
    pub name: String,
    /// Its form.
    pub form: Lay,
    /// Its color, as on the screen.
    pub color: Vec3,
    /// What it is made of; one of [`SURFACES`].
    pub surface: String,
    /// How brightly it shines by itself.
    pub glow: f32,
    /// A model shown instead, one cell large.
    pub model: String,
    /// A sprite on its sides instead of the plain color. Only for full tiles, unless the grid is `lit`.
    pub sprite: String,
    /// In a grid that is `lit`: another sprite for its upper side. Empty is the same as all around.
    pub top: String,
    /// And one for its lower side.
    pub under: String,
    /// In a grid that is `lit`: how much is seen through it, 0 to 1. For water and glass. (What a sprite
    /// leaves empty is seen through too: leaves, a window.)
    pub sheer: f32,
    /// In a grid that is `lit`: how many cells far its light reaches, up to 15. It has the tile's color.
    pub casts: f32,
    /// Walkers swim in it: they sink slowly, and rise as long as the jump is held.
    pub wet: bool,
    /// It grows together with others that do: where none stands beside it, it gets an edge. A sprite
    /// with 16 pictures says itself what each looks like: 1 for one to the right, 2 left, 4 above, 8 below, added up.
    pub joins: bool,
    /// Whether one bumps into it.
    pub solid: bool,
}
```

What fills a cell.

* `pub fn new(name: &str, form: Lay, paint: &str, surface: &str) -> Self` - One of this form and color.
* `pub fn lit(mut self, glow: f32) -> Self` - Shining so much.
* `pub fn drawn(mut self, sprite: &str) -> Self` - With this sprite on its sides, and edges where it ends.
* `pub fn faced(mut self, sprite: &str) -> Self` - With this sprite on all of its sides, as it is.
* `pub fn capped(mut self, top: &str, under: &str) -> Self` - With other sprites above and below.
* `pub fn sheer(mut self, much: f32) -> Self` - So much is seen through it.
* `pub fn casts(mut self, cells: f32) -> Self` - Its light reaches so many cells.
* `pub fn shaped(mut self, model: &str) -> Self` - Shown as this model.
* `pub fn wet(mut self) -> Self` - One swims in it.
* `pub fn air(mut self) -> Self` - Nobody bumps into it.

```rust
pub enum Lay {
    /// The whole cell.
    Full,
    /// Its lower half.
    Half,
    /// A thin plate at the bottom.
    Plate,
    /// Rises from one side to the other.
    Ramp,
    /// A post in the middle.
    Post,
    /// A thin wall in the middle.
    Fence,
    /// Two pictures crossed, for what grows. Needs a sprite, and a grid that is `lit`.
    Cross,
}
```

The forms of tiles.

* `pub const ALL: [Lay; 7]` - All of them.
* `pub fn fills(self) -> (Vec3, Vec3)` - The middle and the size of what it fills, in cells.

```rust
pub struct Tiles {
    /// Cells know their tiles by number, so new ones go to the end.
    pub tiles: Vec<Tile>,
}
```

What a grid is laid with.


## `gos_core::book`

The manual, made from the same entries the program runs on: every kind of node with its
properties and signals, every function, and what a script can hold. Hovering, F1, the HELP
tab, completion while typing and `docs/gos-engine` are all views of [`entries`].

```rust
pub enum What {
    /// A kind of node.
    Kind,
    /// A property of one.
    Property,
    /// Something that happens to one.
    Signal,
    /// A function.
    Function,
    /// Something every node or player has.
    Field,
    /// A function the engine calls, if a script has it.
    Hook,
    /// A word of the language's own.
    Luau,
}
```

What an entry is about.

```rust
pub struct Entry {
    /// What it is about.
    pub what: What,
    /// Whose it is: `world`, `Node`, `Player`, a kind; empty for what stands alone.
    pub home: String,
    /// Its name.
    pub name: String,
    /// How it is written.
    pub line: String,
    /// What it does.
    pub about: String,
}
```

Everything there is to say of one thing.

* `pub fn brief(&self) -> &str` - Its first line.

```rust
pub fn entries() -> &'static [Entry]
```

All of them. Made once.

```rust
pub fn find(word: &str) -> Vec<&'static Entry>
```

Everything called that, the most general first. `world.ray` asks for one of a home.

```rust
pub fn place(word: &str) -> Option<(String, Option<String>)>
```

The page something is explained on, and its name on that page if it is only a part of it. Pages
are the chapters of the [`guide`], every kind of node, every home of functions, and
"Everywhere" for what stands alone. A kind is found by its name in Godot as well.

```rust
pub const EVERYWHERE: &str = "Everywhere";
```

The page of what stands alone.

```rust
pub fn libraries() -> Vec<&'static str>
```

The names of the homes that are written with a dot.

```rust
pub fn pages() -> Vec<(&'static str, String)>
```

The written manual: files and what is in them.

```rust
pub fn types() -> String
```

The same as types: for luau-lsp and other editors.


## `gos_core::debug`

Stopping a game in the middle of a line and looking around in it: where to stop, going on line
by line, who called whom, and what everything is right there.

The engine runs on a stack of its own while somebody watches. When a line is reached that is to
be stopped at, that stack is left as it is and whoever asked for the step goes on: the picture,
the desk, friends. Later it is entered again, right where it was left.

```rust
pub struct Stop {
    /// Its number, counted from 1.
    pub line: u32,
    /// Only when this is true there. Empty is always.
    pub when: String,
    /// Says what this is there, and goes on instead of stopping. Empty stops.
    pub tell: String,
    /// Not used now.
    pub off: bool,
}
```

A line where the game stops.

* `pub fn at(line: u32) -> Self` - One that always stops.

```rust
pub type Stops = BTreeMap<String, Vec<Stop>>;
```

Where to stop: for each script its lines.

```rust
pub enum Why {
    /// A line with a [`Stop`] was reached.
    Stop,
    /// It was told to go so far.
    Step,
    /// Somebody wanted it to stop at the next line that runs.
    Asked,
    /// Something went wrong here. This function ends when it goes on.
    Wrong(String),
}
```

Why it stands still.

```rust
pub enum Go {
    /// Until something stops it.
    On,
    /// To the next line, and into what this one calls.
    Into,
    /// To the next line of this function.
    Over,
    /// Until this function is done.
    Out,
}
```

How to go on.

```rust
pub struct Frame {
    /// The script.
    pub script: String,
    /// The line it is on.
    pub line: u32,
    /// The line it begins on.
    pub from: u32,
    /// Its name; empty is one without, `*` the script itself as it is read.
    pub function: String,
    /// The node it runs for.
    pub who: Id,
    // and private fields
}
```

One function that has begun and is not done.

```rust
pub struct Halt {
    /// Why.
    pub why: Why,
    /// Who called whom; the one that runs is first.
    pub frames: Vec<Frame>,
    /// How often it has stopped. Another number is another stop.
    pub count: u32,
}
```

A game that stands still in the middle of a line.

```rust
pub enum From {
    /// Of this function.
    Here,
    /// Local, but of the function or script around.
    Around,
    /// The node's own; others see it too.
    Node,
    /// It is in something else.
    Inside,
}
```

Where a variable comes from.

```rust
pub struct Seen {
    /// Its name.
    pub name: String,
    /// What it is, on one line.
    pub text: String,
    /// What kind of thing it is: `number`, `text`, `node` and so on.
    pub sort: &'static str,
    /// Whether something is inside.
    pub deep: bool,
    /// Where it comes from.
    pub from: From,
    // and private fields
}
```

A value to be shown, and opened if there is more in it.

```rust
pub fn stop_line(text: &str, line: u32) -> Option<u32>
```

The first line from this one on where the game can stop: remarks and empty lines do nothing.
None if there is none, or the script cannot be read.


## `gos_core::doc`

What a documented thing is. Nothing a maker of games can use exists without its line of
explanation: the macros that declare properties, signals and functions ask for one.

```rust
pub struct Prop {
    /// Its name, in the inspector and in scripts.
    pub name: &'static str,
    /// What it is for.
    pub about: &'static str,
    /// What it can hold.
    pub sort: Sort,
    /// What it is unless somebody changes it.
    pub usual: fn() -> Value,
}
```

One property of a kind of node: what the inspector shows, files keep and scripts read.

```rust
pub enum Sort {
    /// On or off.
    Flag,
    /// A number: lowest, highest, and one step of the slider.
    Number(f32, f32, f32),
    /// Three numbers.
    Vec,
    /// Red, green and blue, each 0 to 1.
    Color,
    /// Words.
    Text,
    /// One of these words.
    Pick(&'static [&'static str]),
    /// The name of one of the project's things.
    Of(Shelf),
    /// The name of another node in the scene.
    Node,
    /// Places, one after another.
    Points,
    /// The filled cells of a grid.
    Cells,
}
```

What a property can hold, and how it is edited.

* `pub fn word(self) -> String` - What scripts and the manual call it.

```rust
pub enum Shelf {
    /// Trees of nodes.
    Scenes,
    /// Luau.
    Scripts,
    /// Things in 3D.
    Models,
    /// Pictures of pixels.
    Sprites,
    /// Short sounds.
    Sounds,
    /// Music.
    Songs,
    /// What grids are laid with.
    Tiles,
}
```

The shelves of a project: what can be made besides nodes.

* `pub const ALL: [Shelf; 7]` - All of them, in the order they are listed.
* `pub fn folder(self) -> &'static str` - The folder it is kept in, and its name on the screen.
* `pub fn one(self) -> &'static str` - One thing on it.

```rust
pub struct Signal {
    /// Its name.
    pub name: &'static str,
    /// When it happens.
    pub about: &'static str,
    /// What is told with it: a name and a type each.
    pub args: &'static [(&'static str, &'static str)],
}
```

Something that happens to a node. A function of the same name in its script is called.

```rust
pub struct Deed {
    /// Whose it is: `world`, `sound`, a kind of node, or nothing for one that stands alone.
    pub home: &'static str,
    /// Its name.
    pub name: &'static str,
    /// What it does. The first line says it all; the rest may show an example.
    pub about: &'static str,
    /// What it takes: a name and a type each.
    pub args: Vec<(&'static str, String)>,
    /// The type of what it gives back; empty for nothing.
    pub gives: String,
    /// Written `home:name()`, on one thing, rather than `home.name()`.
    pub method: bool,
}
```

A function scripts can call.

* `pub fn line(&self) -> String` - How it is written: `world.spawn(scene: string, at: vector?): Node`.
* `pub fn brief(&self) -> &'static str` - Its first line.

```rust
pub trait Word {
    /// That name.
    fn word() -> String;
}
```

A Rust type that scripts know under a name of theirs. The manual gets its types from here, so
they are what the compiler checked and not what somebody wrote down.


## `gos_core::edit`

Changes to a project, as messages. Making one gives the ones that take it back, which is
undo; sending them to friends is building together.

```rust
pub enum Edit {
    /// A node is now like this: a new one, or one there was. `before` is the number of the one
    /// it comes before among those it stands with; none is last, or where it was.
    Node {
        /// Which scene.
        scene: String,
        /// All of it.
        node: Box<Node>,
        /// Whom it comes before.
        before: Option<Id>,
    },
    /// A node goes, and all that is in it.
    Cut {
        /// Which scene.
        scene: String,
        /// Its number.
        id: Id,
    },
    /// Something on a shelf is now like this, in the words of its file; none is gone.
    Thing {
        /// Which shelf.
        shelf: Shelf,
        /// Its name there.
        name: String,
        /// Its file.
        text: Option<String>,
    },
    /// What the game says about itself.
    About(Box<About>),
}
```

One change.

```rust
pub const LAST: Id = 0;
```

In place of a brother: behind all of them.

```rust
pub struct History { /* private fields */ }
```

What can be taken back, and made again.

* `pub fn keep(&mut self, back: Vec<Edit>, more: bool)` - Remembers what takes a change back. `more`: it belongs to the one before, as while a slider is pulled.
* `pub fn join(&mut self, mut back: Vec<Edit>, more: bool)` - The same for a pull of a brush: whatever it does until the hand is lifted is one step.
* `pub fn name(&mut self, words: impl FnOnce() -> String)` - Says what the last step was, if that has not been said.
* `pub fn names(&self) -> (impl Iterator<Item = &String>, impl Iterator<Item = &String>)` - The steps that can be taken back and those that can be made again, in words, the nearest first.
* `pub fn close(&mut self)` - What comes next is a step of its own: the slider was let go.
* `pub fn undo(&mut self) -> Option<Vec<Edit>>` - The changes that take the last step back. They have to be made with [`History::undid`].
* `pub fn redo(&mut self) -> Option<Vec<Edit>>` - The changes that make the last one taken back again.
* `pub fn undid(&mut self, back: Vec<Edit>)` - What takes back what was just taken back.
* `pub fn redid(&mut self, back: Vec<Edit>)` - What takes back what was made again.
* `pub fn depth(&self) -> (usize, usize)` - How much there is to take back, and to make again.


## `gos_core::eye`

What each player sees the world from: follows whoever a camera follows, softly, and never
from inside a wall.

```rust
pub struct View {
    /// Where the eye is.
    pub at: Vec3,
    /// How it is turned; it looks along -z.
    pub turn: Quat,
    /// Degrees seen from side to side.
    pub wide: f32,
    /// Metres seen from top to bottom, if nothing gets smaller with distance.
    pub flat: Option<f32>,
    /// The player turns it by hand; otherwise forward is wherever it looks.
    pub steered: bool,
    /// Whose eyes these are: they do not see themselves.
    pub inside: Id,
    /// What must be seen: whatever stands between the eye and this place is to be drawn
    /// see-through.
    pub clear: Option<Vec3>,
}
```

A view of the world.

* `pub fn yaw(&self) -> f32` - Radians to the left it looks.

```rust
pub struct Eye {
    /// The mouse is a pointer in what it saw last, not a head that turns.
    pub points: bool,
    // and private fields
}
```

One player's eye, which remembers where it was.

* `pub fn see(&mut self, stage: &Stage, person: u8, yaw: f32, pitch: f32, k: f32, dt: f32) -> View` - What somebody sees now, with their hands turned this way. `k` is how far between the last step and this one it is shown.


## `gos_core::guide`

The part of the manual that is told rather than listed: how to begin, what each workspace is
for, and how things are done that nearly every game needs. Its examples are run by a test, so
what stands here works.

In the text a line that begins with `# ` is a heading and one with `- ` a point. A word between
backticks that is a node, a function or a chapter leads there.

```rust
pub enum Part {
    /// For whoever is new.
    Begin,
    /// One for each workspace of the desk.
    Places,
    /// How something is done that games need.
    How,
}
```

Where a chapter stands in the list.

* `pub const ALL: [Self; 3]` - All, in order.
* `pub fn title(self) -> &'static str` - What stands above them.

```rust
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
```

One page.

* `pub fn alone(&self) -> bool` - Its script does something on a node of its own, and not only on what is there already: the player, the sky, a button in a menu.

```rust
pub const FIRST: &str = "First steps";
```

The first page.

```rust
pub const GODOT: &str = "Coming from Godot";
```

Where the names of Godot stand beside ours; the list is made from the kinds of nodes.

```rust
pub fn chapter(title: &str) -> Option<&'static Chapter>
```

The chapter of that name.

```rust
pub const GODOT_WORDS: &[(&str, &str)];
```

What the words of Godot's scripts are called here.

```rust
pub fn about(page: &str) -> impl Iterator<Item = &'static Chapter> + '_
```

The chapters that speak of a page of the manual: a kind of node, or a home of functions.

```rust
pub const CHAPTERS: &[Chapter];
```

All of them, in the order they are read.


## `gos_core::kinds`

Every kind of node there is. **A new kind is one entry here**, and code in [`crate::stage`]
or in the drawing that does something with it: the inspector, the files, the scripts, the
network and the manual read the entry.

```rust
pub struct Facts {
    /// Its name.
    pub name: &'static str,
    /// What it is for.
    pub about: &'static str,
    /// Which part of the list it is found in.
    pub group: Group,
    /// What it is called in Godot, for whoever comes from there.
    pub godot: &'static str,
    /// Its properties, in sets that several kinds may share.
    pub props: &'static [&'static [Prop]],
    /// What happens to it.
    pub signals: &'static [Signal],
}
```

What there is to know of a kind.

```rust
pub enum Group {
    /// What holds a scene together.
    Order,
    /// What is seen.
    Look,
    /// What is solid, moves and falls.
    Physics,
    /// What makes a game out of it.
    Play,
    /// What lies flat over the picture.
    Screen,
}
```

The parts of the list of kinds.

* `pub const ALL: [Group; 5]` - All, in order.
* `pub fn title(self) -> &'static str` - Its heading.


## `gos_core::land`

The shape of the land, the same for whoever draws it and whoever walks on it.

```rust
pub struct Relief {
    /// Points along each side.
    pub points: usize,
    /// How far it reaches from one side to the other.
    pub wide: f32,
    /// The heights, row after row along x.
    pub heights: Vec<f32>,
}
```

A net of heights.

* `pub fn of(node: &Node) -> Self` - Of a `Land` node.
* `pub fn point(&self, i: usize, k: usize) -> Vec3` - One of its points, seen from the node.
* `pub fn triangles(&self) -> impl Iterator<Item = [u32; 3]> + '_` - Its triangles, by the numbers of their points; they look up.
* `pub fn height(&self, x: f32, z: f32) -> f32` - How high it is at a place, seen from the node.

```rust
pub fn road(node: &Node, x: f32, z: f32) -> Option<(f32, f32)>
```

How far a place is from the road, and how high the road is there.


## `gos_core::act`

How a model stands at a moment of a game: the movement it makes, others played over it on some
of its limbs, and limbs that are held by scripts.

```rust
pub type Pose = Vec<(String, Quat, Vec3)>;
```

Each limb by name, how it is turned and where it is, seen from the model.

```rust
pub struct Act {
    /// Which.
    pub clip: String,
    /// Only this limb and what hangs from it; empty is all of it.
    pub limb: String,
    /// How far it is, in its own seconds.
    pub clock: f32,
    /// How fast it goes.
    pub pace: f32,
    /// Seconds since it was called off.
    pub off: Option<f32>,
}
```

A movement that is played over the one the model makes anyway.

```rust
pub enum Hold {
    /// Turned further by so many degrees.
    Turn(Vec3),
    /// Its front looks at this place in the world.
    Look(Vec3),
    /// Its far end is at this place in the world, and what it hangs from bends with it.
    Reach(Vec3),
}
```

What a script does with a limb.

* `pub fn word(self) -> &'static str` - What it is called in the text of a node.

```rust
pub fn holds(text: &str) -> Vec<(String, Hold)>
```

Holds as they are kept in the `pose` of a node: `hand_right reach 1 2 3 | head look 0 1 5`.

```rust
pub fn written(holds: &[(String, Hold)]) -> String
```

And back.

```rust
pub struct Acting {
    /// What is played over its movement, the last one on top.
    pub acts: Vec<Act>,
    /// The limbs that are held, and how far they have come, 0 to 1.
    pub holds: Vec<(String, Hold, f32)>,
    /// How far its legs are, for movements that go with its steps.
    pub legs: f32,
    /// The movement it made last by itself or by order, and how far that was.
    pub last: (String, f32),
    // and private fields
}
```

All of it for one model in play.

* `pub fn play(&mut self, clip: &str, limb: &str, pace: f32)` - Plays a movement over the others. The same once more begins anew.
* `pub fn halt(&mut self, clip: &str)` - Calls it off; all of them, if none is named.
* `pub fn step(&mut self, m: &Model, pose: &str, dt: f32) -> (Vec<String>, Vec<(String, String)>)` - Time passes. Gives the movements that came to their end, and the cues that were passed.
* `pub fn picture(&self, m: &Model, clip: &str, clock: f32, limb: &str) -> Option<u32>` - Which picture the sheets on a limb show, if a movement says so; what is played over it first.
* `pub fn pose(&self, m: &Model, clip: &str, clock: f32, spot: &Spot) -> Pose` - How the model stands, that is `clock` into the movement `clip` and is itself at `spot`.


## `gos_core::model`

Models, as data: pieces of simple form that are shaped, repeated, painted and cut into one
another, hung on limbs, and moved along a line of time.

```rust
pub enum Form {
    /// Six sides.
    Block,
    /// Round all over.
    Ball,
    /// A round bar, standing. `taper` makes its top wider or thinner.
    Rod,
    /// Comes to a point on top.
    Cone,
    /// Eight sides, pointed on top and below.
    Gem,
    /// A ring, lying.
    Ring,
    /// A block cut away along its length: a ramp, a roof.
    Wedge,
    /// A block that gets smaller to the top by `taper`.
    Tower,
    /// A line turned on a lathe: vases, wheels, domes, rockets.
    Spun,
    /// An outline cut out of a sheet: stars, wings, blades, gears.
    Outline,
    /// A tube through any places: horns, tails, vines, pipes.
    Tube,
    /// A thin sheet with a sprite on it, cut out along its pixels: paper puppets, signs, leaves.
    Sheet,
}
```

The simple forms models are put together from.

* `pub const ALL: [Form; 12]` - All of them.
* `pub fn lined(self) -> bool` - Whether it is made from a line of its own.
* `pub fn edged(self) -> bool` - Whether its edges can be rounded.
* `pub fn line(self) -> Vec<Vec3>` - The line it begins with, inside a box one metre wide. For what is spun the first number is how far from the middle, the second how high.

```rust
pub const LATHED: &[(&str, &[(f32, f32)])];
```

Lines to begin with at the lathe: (how far from the middle, how high), from the foot up.

```rust
pub fn star(points: usize, deep: f32) -> Vec<Vec3>
```

A star of so many points, as an outline; `deep` is where its dents are.

```rust
pub fn gear(teeth: usize) -> Vec<Vec3>
```

A gear of so many teeth, as an outline.

```rust
pub fn outlines() -> Vec<(&'static str, Vec<Vec3>, bool)>
```

Outlines to begin with, and whether each is round between its corners.

```rust
pub struct Part {
    /// Its form.
    pub form: Form,
    /// Its middle, in metres.
    pub at: Vec3,
    /// Degrees around x, y, z.
    pub turn: Vec3,
    /// How large it is, from side to side.
    pub size: Vec3,
    /// Its color, as on the screen.
    pub color: Vec3,
    /// What it is made of; one of [`SURFACES`].
    pub surface: String,
    /// How brightly it shines by itself.
    pub glow: f32,
    /// Rods and towers: how wide the top is against the foot.
    pub taper: f32,
    /// The limb it belongs to; empty is the body.
    pub limb: String,
    /// Stands on the other side as well. In a limb called `x_left`, that is `x_right`.
    pub mirror: bool,
    /// What it is called, for whoever builds with it.
    pub name: String,
    /// The line it is made from, in a box one metre wide: of what is spun, how far from the middle
    /// and how high; an outline; or the places a tube goes through.
    pub line: Vec<Vec3>,
    /// That line runs softly from point to point instead of in corners.
    pub curved: bool,
    /// Tubes: how thick, in metres; `taper` says how thick the far end is against that.
    pub thick: f32,
    /// Blocks and outlines: how round their edges are, 0 to 1.
    pub round: f32,
    /// How far its top is turned against its foot, in degrees.
    pub twist: f32,
    /// How far it is bent over to its right (+x) from foot to top, in degrees.
    pub bend: f32,
    /// How many there are of it, one after another.
    pub many: u32,
    /// How far each is from the one before, in metres.
    pub step: Vec3,
    /// How far each is turned around `hub` from the one before, in degrees around x, y, z.
    pub swing: Vec3,
    /// The point those that are turned go around.
    pub hub: Vec3,
    /// How large each is against the one before.
    pub grow: f32,
    /// It is not there itself but takes away what is inside of it from the pieces before it in the
    /// list, of the same limb: a hole. What comes after it stays: a door in a doorway.
    pub carve: bool,
    /// In a model of clay it stays as it is: teeth, buttons, armour.
    pub hard: bool,
    /// Shines like polished metal.
    pub metal: bool,
    /// The color at its top, if it is another than at its foot.
    pub fade: Option<Vec3>,
    /// Those with the same number are chosen together; 0 is alone.
    pub group: u32,
    /// Sheets: the sprite that is on them.
    pub sprite: String,
    /// Sheets: which of its pictures, from 0. A key of a movement may show another.
    pub picture: u32,
    /// That sprite itself; [`crate::project::Project::dress`] finds it.
    pub look: Option<std::sync::Arc<crate::assets::Sprite>>,
}
```

One piece of a model.

* `pub fn meets(&self, from: Vec3, to: Vec3) -> bool` - Whether a line from one place to another goes through it. Rings are holes with an edge, and are looked through.
* `pub fn new(form: Form, at: [f32; 3], size: [f32; 3], paint: &str) -> Self` - A piece as it comes.
* `pub fn tube(places: &[[f32; 3]], thick: f32, taper: f32, paint: &str) -> Self` - A tube through these places, in metres.
* `pub fn sheet(name: &str, sprite: &crate::assets::Sprite, at: [f32; 3], pixel: f32) -> Self` - A sheet with this sprite on it, seen from the side its model faces along: the right of the sprite is in front. So large is one of its pixels, in metres.
* `pub fn lined(mut self, line: &[(f32, f32)], curved: bool) -> Self` - Turned on a lathe from this line, or cut out along it: in a box one metre wide.
* `pub fn like(mut self, name: &str) -> Self` - The line of the preset with this name, for what is spun or an outline.
* `pub fn named(mut self, name: &str) -> Self` - Called this.
* `pub fn round(mut self, round: f32) -> Self` - Its edges rounded so much.
* `pub fn bent(mut self, bend: f32, twist: f32) -> Self` - Bent over by so many degrees, and wrung by so many.
* `pub fn row(mut self, many: u32, step: [f32; 3]) -> Self` - So many of it, each so far from the last.
* `pub fn ring(mut self, many: u32, axis: usize, hub: [f32; 3]) -> Self` - So many of it, all the way around a point: `axis` 0 to 2 is x, y or z.
* `pub fn hole(mut self) -> Self` - A hole instead of a thing.
* `pub fn hard(mut self) -> Self` - Not of clay, in a model that is.
* `pub fn metal(mut self) -> Self` - Of polished metal.
* `pub fn fade(mut self, paint: &str) -> Self` - This color at its top.
* `pub fn fit(&mut self)` - A tube's box is laid closely around its places again, which stay where they are.
* `pub fn shaped(&self, p: Vec3) -> Vec3` - Where a place in it goes when it is made narrower, wrung and bent. In metres, seen from its middle, before it is turned.
* `pub fn is_shaped(&self) -> bool` - Whether [`Part::shaped`] changes anything.
* `pub fn copies(&self) -> Vec<Part>` - All there are of it on its own side.
* `pub fn turned(mut self, x: f32, y: f32, z: f32) -> Self` - Turned by these degrees.
* `pub fn of(mut self, surface: &str) -> Self` - Made of this.
* `pub fn lit(mut self, glow: f32) -> Self` - Shining so much.
* `pub fn taper(mut self, taper: f32) -> Self` - Its top so wide against its foot.
* `pub fn on(mut self, limb: &str) -> Self` - A piece of this limb.
* `pub fn both(mut self) -> Self` - On both sides.
* `pub fn bounds(&self) -> (Vec3, Vec3)` - The lowest and the highest corner of the box around it, those there are many of left out.
* `pub fn other_side(&self) -> Part` - The same on the other side.

```rust
pub const PAPER: f32 = 0.012;
```

How thick paper is, in metres; and how far one layer of it lies from the next.

```rust
pub const MOST_COPIES: u32 = 64;
```

The most there can be of one piece.

```rust
pub fn across(limb: &str) -> String
```

The limb on the other side: `arm_left` for `arm_right`, and the other way round.

```rust
pub struct Stroke {
    /// The limb it was painted on; empty is the body.
    pub limb: String,
    /// Where the brush went, in metres.
    pub line: Vec<Vec3>,
    /// How far from there it reaches.
    pub wide: f32,
    /// How soft its edge is, 0 to 1.
    pub soft: f32,
    /// The color, as on the screen.
    pub color: Vec3,
    /// On the other side as well.
    pub mirror: bool,
}
```

A stroke of color over whatever is there.

* `pub fn on(&self, p: Vec3) -> f32` - How much of its color is on a place, 0 to 1.
* `pub fn other_side(&self) -> Stroke` - The same on the other side.

```rust
pub struct Limb {
    /// Its name; those in `_left` and `_right` belong together.
    pub name: String,
    /// The limb it hangs from; empty is the body.
    pub from: String,
    /// The point it turns around, in metres.
    pub joint: Vec3,
}
```

Something that turns around a point, with all pieces and limbs that belong to it.

```rust
pub struct Key {
    /// When, in seconds from its beginning.
    pub at: f32,
    /// Which limb; empty is all of it.
    pub limb: String,
    /// Degrees around x, y, z.
    pub turn: Vec3,
    /// Metres away from where it usually is.
    pub shift: Vec3,
    /// How it goes on from here to the next one.
    pub ease: Ease,
    /// Which picture the sheets on this limb show from here on: another mouth, closed eyes.
    pub picture: Option<u32>,
}
```

How a limb stands at one moment of a movement.

```rust
pub enum Ease {
    /// Starts and ends softly.
    Soft,
    /// At one speed, as a wheel goes round.
    Even,
    /// Slowly at first, then faster and faster: something heavy that falls, a blow.
    In,
    /// Fast at first, then slower: something that is thrown.
    Out,
    /// A little too far, and back.
    Over,
    /// Stays until the next one, and then jumps.
    Hold,
}
```

How a limb goes from one key to the next.

* `pub const ALL: [Ease; 6]` - All of them.
* `pub fn at(self, k: f32) -> f32` - How far on the way it is after this share of the time.

```rust
pub struct Cue {
    /// When, in seconds from its beginning.
    pub at: f32,
    /// What scripts are told.
    pub name: String,
}
```

A moment in a movement that scripts are told of: a foot comes down, a blow lands.

```rust
pub struct Clip {
    /// Its name.
    pub name: String,
    /// How long it takes.
    pub seconds: f32,
    /// Begins again when it is over.
    pub again: bool,
    /// How the limbs stand when; in between they are on the way.
    pub keys: Vec<Key>,
    /// Moments scripts are told of.
    pub cues: Vec<Cue>,
}
```

A movement.

* `pub fn passed(&self, was: f32, now: f32) -> Vec<String>` - The cues between two moments of a clock that runs on, which goes round if the movement does.
* `pub fn picture(&self, limb: &str, at: f32) -> Option<u32>` - Which picture the sheets on a limb show at a moment, if its keys say so.
* `pub fn pose(&self, limb: &str, at: f32) -> (Quat, Vec3)` - How a limb is turned and shifted at a moment. Eased, so that nothing jerks.

```rust
pub struct Model {
    /// What it is put together from.
    pub parts: Vec<Part>,
    /// What can move.
    pub limbs: Vec<Limb>,
    /// How it moves.
    pub clips: Vec<Clip>,
    /// Pieces melt into each other over this many metres, like clay. 0 leaves them as they are.
    pub soft: f32,
    /// Clay of all limbs is one skin that bends at the joints.
    pub skin: bool,
    /// How finely clay is worked: 1 is as usual, 2 twice as fine.
    pub fine: f32,
    /// What was painted on, one stroke over another.
    pub paint: Vec<Stroke>,
    /// A puppet of paper: worked on from the side, one flat piece in front of another.
    pub flat: bool,
}
```

A thing in 3D: pieces, limbs and movements.

* `pub fn sane(mut self) -> Self` - Made safe to use, whoever wrote it: movements take some time, and limbs hang from one another without going round in a ring.
* `pub fn hangs(&self, limb: &str, from: &str) -> bool` - Whether a limb is another one, or hangs from it over any number of others.
* `pub fn showing(&self, limb: &str, picture: u32) -> Model` - The same with other pictures on the sheets of one limb.
* `pub fn of(parts: Vec<Part>) -> Self` - Of these pieces.
* `pub fn all_parts(&self) -> Vec<Part>` - All pieces, with those there are many of and those on the other side too; holes as well.
* `pub fn limb(mut self, name: &str, from: &str, joint: [f32; 3]) -> Self` - With a limb.
* `pub fn clip(mut self, name: &str, seconds: f32, again: bool, keys: &[(f32, &str, [f32; 3])]) -> Self` - With a movement; its keys are (when, limb, degrees).
* `pub fn soft(mut self, soft: f32) -> Self` - Melting together.
* `pub fn skin(mut self) -> Self` - Its clay is one skin that bends at the joints.
* `pub fn bounds(&self) -> (Vec3, Vec3)` - The lowest and the highest corner of the box around it.
* `pub fn center(&mut self)` - All of it on the ground, in the middle it turns around: pieces, joints and paint alike. What is the same on both sides, and what is flat, stays where it is from side to side.
* `pub fn meets(&self, from: Vec3, to: Vec3) -> bool` - Whether a line from one place to another, both seen from the model, goes through any of its parts as they stand at rest.
* `pub fn hanging(&self, limb: &str) -> Vec<String>` - Everything that hangs from a limb over any number of others, and the limb itself.
* `pub fn tip(&self, limb: &str) -> Option<Vec3>` - The far end of a limb: a hand of an arm, the foot of a leg. In metres, at rest.
* `pub fn reach(&self, pose: &mut [(String, Quat, Vec3)], limb: &str, to: Vec3) -> Vec<String>` - Bends a limb and what it hangs from so that its far end is at a place, seen from the model, or as near as it can be. `pose` is changed. Gives the limbs that were turned.
* `pub fn pull(&self, pose: &mut [(String, Quat, Vec3)], limb: &str, tip: Vec3, to: Vec3) -> Vec<String>` - The same with any place of the limb, given as it is at rest: what the hand has hold of.
* `pub fn own_turn(&self, pose: &[(String, Quat, Vec3)], limb: &str) -> Vec3` - How far a limb is turned against what it hangs from, in a pose: what a key would say.
* `pub fn pose(&self, clip: Option<&Clip>, at: f32) -> Vec<(String, Quat, Vec3)>` - How each limb stands at a moment of a movement: its name, how it is turned and where it is, seen from the model. The body, which has no name, comes first.
* `pub fn stand(&self, own: impl Fn(&str) -> (Quat, Vec3)) -> Vec<(String, Quat, Vec3)>` - The same, for whoever knows how each limb is turned against what it hangs from.


## `gos_core::kit`

What models are put together from besides plain forms: stuffs to make a piece of, ready parts
such as eyes, legs, wheels and windows, and whole models to begin with. All of it is made of
ordinary pieces and limbs, and can be changed like anything else.

```rust
pub struct Stuff {
    /// What it is called.
    pub name: &'static str,
    /// Its color.
    pub color: &'static str,
    /// Its surface; one of [`crate::assets::SURFACES`].
    pub surface: &'static str,
    /// Whether it is polished metal.
    pub metal: bool,
    /// How brightly it shines by itself.
    pub glow: f32,
}
```

Something to make a piece of.

* `pub fn on(&self, p: &mut Part)` - Makes a piece of it.

```rust
pub const STUFFS: &[Stuff];
```

The stuffs there are.

```rust
pub struct Piece {
    /// What it is called.
    pub name: &'static str,
    /// It is laid flat on what it is put on; otherwise it stands upright, or hangs.
    pub leans: bool,
    /// Makes it.
    pub make: fn() -> Model,
}
```

A ready part. It is made standing on 0, with +y away from what it is put on; what is meant for
a wall has its upper side toward +z.

```rust
pub struct Drawer {
    /// What they are for.
    pub name: &'static str,
    /// The parts.
    pub pieces: &'static [Piece],
}
```

Ready parts of one sort.

```rust
pub const KIT: &[Drawer];
```

All ready parts.

```rust
pub fn piece(name: &str) -> Option<&'static Piece>
```

A ready part by its name.

```rust
pub const STARTERS: &[(&str, fn() -> Model)];
```

Models to begin with.

```rust
pub fn put(
    into: &mut Model,
    piece: Model,
    at: [f32; 3],
    turn: [f32; 3],
    size: f32,
    limb: &str,
    both: bool,
)
```

Puts a ready part into a model: its foot at a place, turned so many degrees, so large. What it
has on its right is there on the left as well if `both`.

```rust
pub fn place(
    into: &mut Model,
    piece: Model,
    at: glam::Vec3,
    turn: glam::Quat,
    size: f32,
    limb: &str,
    both: bool,
) -> std::ops::Range<usize>
```

The same, turned any way. Gives the numbers of the new pieces.


## `gos_core::laid`

What a grid is laid with: cells in pieces of 16 to a side, so that a world of a million of
them can change in one place without anybody looking at the rest. And the light in it, which
falls from the sky and from what shines, around corners and into caves, and gets less with
every cell.

```rust
pub const PIECE: i32 = 16;
```

Cells along each side of a piece.

```rust
pub const BRIGHT: u8 = 15;
```

The brightest there is; light gets one less with every cell.

```rust
pub type At = [i16; 3];
```

Where a cell is, or a piece, counted in whole ones.

```rust
pub fn piece(at: At) -> At
```

The piece a cell is in.

```rust
pub fn touched(at: At) -> impl Iterator<Item = At>
```

All pieces that can see a cell: its own, and those it touches.

```rust
pub type Runs = Vec<(u16, u16)>;
```

A piece as runs of the same: how many, and of what.

```rust
pub struct Laid { /* private fields */ }
```

Every cell that is laid. Cheap to copy: pieces are shared until one of them changes.

* `pub fn get(&self, at: At) -> Option<(u8, u8)>` - What is in a cell: the number of its tile and its quarter turns.
* `pub fn set(&mut self, at: At, cell: Option<(u8, u8)>) -> Option<(u8, u8)>` - Lays a cell or takes it. Gives what was there.
* `pub fn len(&self) -> usize` - How many cells are laid.
* `pub fn is_empty(&self) -> bool` - Whether nothing is.
* `pub fn pieces(&self) -> impl Iterator<Item = At> + '_` - The pieces there are, in order. One that was emptied is still there.
* `pub fn of(&self, key: At) -> impl Iterator<Item = (At, (u8, u8))> + '_` - All cells of a piece.
* `pub fn iter(&self) -> impl Iterator<Item = (At, (u8, u8))> + '_` - All cells.
* `pub fn top(&self, x: i16, z: i16, wanted: impl Fn(u8) -> bool) -> Option<i16>` - The highest cell of a column that has something `wanted` in it.
* `pub fn pack(&self, key: At) -> Runs` - A piece in few numbers.
* `pub fn unpack(&mut self, key: At, runs: &[(u16, u16)])` - Puts a whole piece in place of what is there.
* `pub fn unlike<'a>(&'a self, other: &'a Laid) -> impl Iterator<Item = At> + 'a` - The pieces that are not as they are in another.

```rust
pub struct Nature {
    /// Light does not get through, and what is behind it is not seen.
    pub dense: bool,
    /// So much light is lost in it, besides what every cell takes.
    pub dims: u8,
    /// The light it gives: red, green and blue, each up to [`BRIGHT`].
    pub gives: [u8; 3],
    /// One swims in it.
    pub wet: bool,
}
```

How a tile stands to light and to whoever goes through it.

```rust
pub fn natures<'a>(
    set: &Tiles,
    sprite: impl Fn(&str) -> Option<&'a Sprite>,
) -> Arc<[Nature]>
```

The natures of a set of tiles.

```rust
pub struct Light { /* private fields */ }
```

How bright it is in every cell of a grid.

* `pub fn at(&self, at: At) -> [u8; 4]` - Red, green, blue, and how much of the sky's: each up to [`BRIGHT`].
* `pub fn of(laid: &Laid, natures: &[Nature]) -> Self` - All of it, worked out from nothing.
* `pub fn mend(&mut self, laid: &Laid, natures: &[Nature], at: At) -> Vec<At>` - One cell has become another. Gives the cells where the light is different now.
* `pub fn seen(&self, at: At) -> (Vec3, f32)` - As one sees it: the color of what lamps give, and the share of the sky, 0 to 1.

```rust
pub fn write(laid: &Laid, pieces: impl Iterator<Item = At>) -> String
```

Some pieces as letters, for a file.

```rust
pub fn parse(words: &str) -> Option<Vec<(At, Runs)>>
```

And back. None if it is not whole.


## `gos_core::moves`

Movements that make themselves: a model's limbs are known by their names, so it can be made to
walk, fly or strike without a single key set by hand. What comes out are keys like any others.

```rust
pub enum Role {
    /// Carries: `leg`, and `fore` and `hind` of what has four.
    Leg,
    /// The lower half of one: `shin`, `foot`.
    Shin,
    /// Swings: `arm`.
    Arm,
    /// The lower half of one: `hand`, `elbow`.
    Hand,
    /// Nods: `head`, `neck`.
    Head,
    /// Opens: `jaw`.
    Jaw,
    /// Wags: `tail`.
    Tail,
    /// Beats: `wing`, `ear`, `fin`.
    Wing,
    /// Goes round: `wheel`, `gear`.
    Wheel,
    /// Goes round and stands up: `spinner`, `rotor`.
    Rotor,
}
```

What a limb is, as its name says.

```rust
pub fn role(limb: &str) -> Option<Role>
```

What a limb is; nothing if its name does not say.

```rust
pub const MOVES: &[(&str, f32, bool)];
```

The movements that can be made: their names, how many seconds each takes, and whether it goes
on and on.

```rust
pub fn can_move(m: &Model) -> bool
```

Whether anything of a model has a name that says how it moves.

```rust
pub fn make(m: &Model, name: &str) -> Clip
```

A movement for the limbs a model has.


## `gos_core::net`

What goes between the host and guests: a guest's hands one way, and the other way a report of
everything that is no longer as the scene was made. A guest opens the same scene, so what never
moved is never sent.

What moves is shown a moment late and smoothly in between. A guest's own walker is not: it
goes at once, by the same rules as on the host, and is put right gently when the host saw it
end up elsewhere.

```rust
pub struct Sent {
    /// Counts up with every step.
    pub step: u32,
    /// One for each controller there.
    pub hands: Vec<Hands>,
}
```

What a guest sends: the step they are at, and what the hands of everyone at their machine do.

```rust
pub struct Shot { /* private fields */ }
```

One node that is not as it was made.

```rust
pub struct Report {
    /// Counts the scenes there have been: a new one is opened first.
    pub act: u32,
    /// Which scene.
    pub scene: String,
    /// The last step the host had from each guest: their seat and the step.
    pub steps: Vec<(u8, u32)>,
    // and private fields
}
```

Everything a guest needs to show the same as the host.

```rust
pub fn report(stage: &Stage, act: u32, steps: Vec<(u8, u32)>) -> Report
```

What the host tells everybody.

```rust
pub fn laid(stage: &Stage) -> Vec<Cue>
```

The grids as they have become, for somebody who comes later.

```rust
pub struct Mirror {
    /// The scene now shown, counted as the host does.
    pub act: u32,
    // and private fields
}
```

A guest's side: shows what the host reports.

* `pub fn hear(&mut self, stage: &mut Stage, seat: u8, when: f64, news: Report)` - The host's news, and when that was by its clock.
* `pub fn show(&mut self, stage: &mut Stage, seat: u8, now: f64)` - Shows the world as it was a moment ago by the host's clock. Then the stage may step.
* `pub fn stepped(&mut self, stage: &mut Stage, seat: u8, step: u32)` - After a step of my own walker: where it is now is remembered, and put right a little.


## `gos_core::preview`

What scripts build before a game begins, for whoever makes it: a script that has a function
`preview` runs it at the desk, by itself and beside everything else, and what it spawned and laid
stands in the view. It is only shown: nothing of it gets into the project.

```rust
pub const HOOK: &str = "preview";
```

The function that builds what is shown.

```rust
pub struct Preview {
    /// Nodes that were spawned, those they stand in first.
    pub nodes: Vec<Node>,
    /// Grids, as they were laid.
    pub laid: Vec<(Id, Laid, Option<Light>)>,
    /// How models hold their limbs.
    pub acting: Vec<(Id, Acting)>,
    /// Words in the world with variables in them, as they are with those. (Often that is nothing yet.)
    pub words: Vec<(Id, String)>,
    /// What went wrong, and what was printed.
    pub said: Vec<Said>,
    // and private fields
}
```

What a scene's scripts have built.

* `pub fn like(&self, other: &Self) -> bool` - Whether it looks the same as another one.

```rust
pub fn builds(text: &str) -> bool
```

Whether a script builds something at the desk.

```rust
pub fn wanted(project: &Project, scene: &str) -> bool
```

Whether there is anything to run for this scene.

```rust
pub fn make(project: Arc<Project>, scene: &str, stop: &AtomicBool) -> Preview
```

Runs it. It may take seconds, so not where somebody waits for a picture; `stop` ends it early.


## `gos_core::project`

A whole game as data, and the folder it is kept in: one readable file for each scene, model,
sound and script, so that other editors and version control get on with it.

```rust
pub const VERSION: u16 = 3;
```

Goes up when files of before, or players with the last version, would not be understood.

```rust
pub const MOST_ACTIONS: usize = 16;
```

The most buttons a game can have of its own.

```rust
pub struct Action {
    /// What scripts call it.
    pub id: String,
    /// What it is called on the screen.
    pub title: String,
    /// What it is good for, on the page that teaches the game.
    pub about: String,
    /// Up to two keys or mouse buttons, by the names in the settings: `SPACE`, `MOUSE_LEFT`.
    pub keys: Vec<String>,
    /// The controller's button: `south`, `right_trigger`... Empty: none.
    pub pad: String,
}
```

Something players can do with a button. They can move it to another in the settings.

* `pub fn new(id: &str, title: &str, about: &str, keys: &[&str], pad: &str) -> Self` - One with a key and a button.

```rust
pub struct About {
    /// The version of these files.
    pub version: u16,
    /// Its name.
    pub title: String,
    /// One line about it.
    pub tagline: String,
    /// The color of its menus, as on the screen.
    pub accent: Vec3,
    /// The most players.
    pub most: u8,
    /// The scene it begins with.
    pub start: String,
    /// The scenes that can be chosen before playing. Empty: it always begins at the start.
    pub levels: Vec<String>,
    /// The song of its menus.
    pub song: String,
    /// It has a main menu of its own: it begins at once. The usual menu comes when one leaves.
    pub own_menu: bool,
    /// What the buttons do.
    pub actions: Vec<Action>,
}
```

What a game says about itself.

```rust
pub struct Project {
    /// What it says about itself.
    pub about: About,
    /// Trees of nodes.
    pub scenes: BTreeMap<String, Scene>,
    /// Luau.
    pub scripts: BTreeMap<String, String>,
    /// Things in 3D.
    pub models: BTreeMap<String, Model>,
    /// Pictures of pixels.
    pub sprites: BTreeMap<String, Sprite>,
    /// Short sounds.
    pub sounds: BTreeMap<String, Sound>,
    /// Music.
    pub songs: BTreeMap<String, Song>,
    /// What grids are laid with.
    pub tiles: BTreeMap<String, Tiles>,
}
```

Everything a game consists of.

* `pub fn made(&self, scene: &str, id: Id) -> Option<Cow<'_, Node>>` - A node of a scene as it goes into the world. Another scene that is put in is there what stands on its top, with the name, the place, the groups and the variables it was given.
* `pub fn fresh(title: &str) -> Self` - Something to begin with: ground, light and somebody to walk about.
* `pub fn names(&self, shelf: Shelf) -> Vec<String>` - The names on a shelf.
* `pub fn free_name(&self, shelf: Shelf, name: &str) -> String` - A name nobody has on that shelf.
* `pub fn text(&self, shelf: Shelf, name: &str) -> Option<String>` - One thing as the text of its file.
* `pub fn put(&mut self, shelf: Shelf, name: &str, text: Option<&str>) -> Result<(), String>` - Puts one thing on its shelf, from the text of its file; none takes it away. Says what is wrong with it if it cannot be read, and then changes nothing.
* `pub fn sane(mut self) -> Self` - Made safe to use, whoever wrote it.
* `pub fn dress(&mut self)` - Gives every sheet of a model the sprite it names.
* `pub fn load(folder: &Path) -> io::Result<(Self, Vec<String>)>` - Reads a project's folder. What cannot be read is left out and said.
* `pub fn save(&self, folder: &Path) -> io::Result<()>` - Writes a project's folder: only the files that are different, each replaced whole.
* `pub fn pack(&self) -> Vec<u8>` - All of it in one short piece: for a friend, or for a file.
* `pub fn unpack(bytes: &[u8]) -> Option<Self>` - And back; nothing if that is not one. It may come from anybody.
* `pub fn tiles_of(&self, name: &str) -> &Tiles` - The tiles of a grid.

```rust
pub fn clean(name: &str) -> String
```

Names become file names: small letters, digits and `_`.


## `gos_core::scene`

Nodes, and the trees they stand in.

```rust
pub type Id = u32;
```

The number of a node within its scene, or within a stage. 0 is none.

```rust
pub struct Place {
    /// Metres right, up and toward the viewer.
    pub at: Vec3,
    /// Degrees around x, y and z; y is applied first.
    pub turn: Vec3,
    /// 1 is as it was made.
    pub size: Vec3,
}
```

Where something is, how it is turned and how large it is, seen from what it stands in.

* `pub fn at(at: impl Into<Vec3>) -> Self` - At this place, not turned.
* `pub fn spin(&self) -> Quat` - The turn as a rotation.
* `pub fn upon(&self, on: &Spot) -> Spot` - Where this is in the world, if what it stands in is at `on`.

```rust
pub fn spin(turn: Vec3) -> Quat
```

Degrees around x, y, z as a rotation.

```rust
pub fn degrees(turn: Quat) -> Vec3
```

A rotation as degrees around x, y, z.

```rust
pub struct Spot {
    /// In metres.
    pub at: Vec3,
    /// As a rotation.
    pub turn: Quat,
    /// 1 is as it was made.
    pub size: Vec3,
}
```

Where something is in the world.

* `pub fn point(&self, p: Vec3) -> Vec3` - A point seen from here, in the world.
* `pub fn inward(&self, p: Vec3) -> Vec3` - A point of the world, seen from here.
* `pub fn ahead(&self) -> Vec3` - The way it looks.
* `pub fn toward(&self, to: &Spot, k: f32) -> Spot` - Somewhere between this and another.

```rust
pub struct Node {
    /// Its number in the scene.
    pub id: Id,
    /// The node it stands in; 0 for the one on top.
    pub parent: Id,
    /// What people call it.
    pub name: String,
    /// What it is.
    pub kind: Kind,
    /// Where it is.
    pub place: Place,
    /// Not drawn, and nothing in it either.
    pub hidden: bool,
    /// It cannot be taken hold of in gos-engine's view, nor what is in it. The game knows nothing of it.
    pub locked: bool,
    /// Properties that are not as usual.
    pub props: BTreeMap<String, Value>,
    /// The script it runs; empty for none.
    pub script: String,
    /// Values for what its script exports.
    pub vars: BTreeMap<String, Value>,
    /// Words it can be found by, with others.
    pub groups: Vec<String>,
}
```

One node.

* `pub fn new(kind: Kind, name: impl Into<String>) -> Self` - One as it comes.
* `pub fn look(&self, name: &str) -> &Value` - A property as it is, or as it usually is, to look at.
* `pub fn get(&self, name: &str) -> Value` - A property as it is, or as it usually is, to keep.
* `pub fn on(&self, name: &str) -> bool` - Is that flag on?
* `pub fn number(&self, name: &str) -> f32` - That number.
* `pub fn vec(&self, name: &str) -> Vec3` - That vector or color.
* `pub fn text(&self, name: &str) -> String` - Those words.
* `pub fn word(&self, name: &str) -> &str` - Those words, to look at.
* `pub fn is(&self, name: &str, word: &str) -> bool` - Are the words of that property these?
* `pub fn set(&mut self, name: &str, value: impl Into<Value>) -> bool` - Sets a property; what is as usual is not kept. False if it has none of that name, or it cannot be that.
* `pub fn with(mut self, name: &str, value: impl Into<Value>) -> Self` - With this property. Panics on one there is not: this is for scenes written in Rust.
* `pub fn put(mut self, x: f32, y: f32, z: f32) -> Self` - Standing here.
* `pub fn turned(mut self, x: f32, y: f32, z: f32) -> Self` - Turned by these degrees.
* `pub fn sized(mut self, x: f32, y: f32, z: f32) -> Self` - So many times as large.
* `pub fn runs(mut self, script: &str) -> Self` - Running this script.
* `pub fn var(mut self, name: &str, value: impl Into<Value>) -> Self` - With this value for something its script exports.
* `pub fn of(mut self, group: &str) -> Self` - One of this group.
* `pub fn hide(mut self) -> Self` - Not to be seen.

```rust
pub struct Scene {
    /// All of them; the first is the one on top.
    pub nodes: Vec<Node>,
}
```

A tree of nodes. They stand in a list in which what is on top comes before what is in it, and
the order among those side by side is the order of the list.

* `pub fn new(top: Node) -> Self` - A scene with this on top.
* `pub fn top(&self) -> Option<&Node>` - The one on top.
* `pub fn node(&self, id: Id) -> Option<&Node>` - A node by its number.
* `pub fn node_mut(&mut self, id: Id) -> Option<&mut Node>` - The same, to be changed.
* `pub fn kids(&self, id: Id) -> impl Iterator<Item = &Node>` - What stands directly in a node.
* `pub fn free(&self) -> Id` - A number nobody has.
* `pub fn free_name(&self, parent: Id, name: &str) -> String` - A name nobody has among what stands in `parent`.
* `pub fn add(&mut self, parent: Id, node: Node) -> Id` - Puts a node into another and gives its number. (For scenes written in Rust.)
* `pub fn branch(&self, id: Id) -> Vec<Id>` - A node and everything in it, those on top first.
* `pub fn within(&self, id: Id, of: Id) -> bool` - Is one node the other, or inside it?
* `pub fn spot(&self, id: Id) -> Spot` - Where a node is in the world.
* `pub fn sane(mut self) -> Self` - Made safe to use, whoever wrote it: one node on top, nobody inside themselves, numbers that differ, values that fit.


## `gos_core::script`

The engine that gives a stage its mind. Each node with a script has a world of its own in
which the script runs: `self` is the node, and what it writes without `local` can be read and
called by others as `node.name` and `node:name()`.

It is a sandbox: no files, no network, no end to memory, and no script that never ends.
Whatever goes wrong is said with its script and line, and the rest goes on.

```rust
pub const HOOKS: &[(&str, &str, &str)];
```

Functions of a script that are called by themselves, besides those named like a signal:
name, what they are told, when.

```rust
pub const WORDS: &[(&str, &str, &str, &str)];
```

What scripts can use besides [`crate::api`]: name, arguments, what it gives, what it does.

```rust
pub struct Said {
    /// The words.
    pub text: String,
    /// Something is wrong, rather than printed.
    pub wrong: bool,
    /// The script and its line, if known.
    pub place: Option<(String, u32)>,
    /// How often in a row.
    pub times: u32,
}
```

Something a script said, or something that went wrong in one.

* `pub fn plain(text: String) -> Self` - Something printed.
* `pub fn error(text: &str) -> Self` - Something wrong. Its place is read from the words of the engine: `name:12: ...`.

```rust
pub struct Cx {
    /// The game.
    pub stage: RefCell<Stage>,
    /// The node whose script runs now.
    pub now: Cell<Id>,
    /// Who listens to what.
    pub hears: RefCell<HashMap<(Id, String), Vec<(Id, Function)>>>,
    /// What the game keeps, and whether it has changed since it was last written.
    pub saves: RefCell<(BTreeMap<String, Value>, bool)>,
    // and private fields
}
```

What the functions of the engine work with.

* `pub fn say(&self, said: Said)` - Puts down what somebody said.
* `pub fn handle(&self, lua: &Lua, id: Id) -> mlua::Result<L>` - The one handle of a node: the same each time, so that it can be a key.
* `pub fn player(&self, lua: &Lua, id: u8) -> mlua::Result<L>` - The one handle of a player.
* `pub fn launch(&self, lua: &Lua, who: Id, what: Function, args: MultiValue) -> Option<MultiValue>` - Runs a function beside everything else: it may wait. Gives its results if it is done.
* `pub fn later(&self, seconds: f32, who: Id, remove: bool, what: Option<(Function, f32)>)` - Does something later: takes the node away, or calls a function, again and again if a time is given.
* `pub fn glide(&self, who: Id, what: String, from: Value, to: Value, seconds: f32, how: String)` - Changes something of a node bit by bit.
* `pub fn library(&self, lua: &Lua, name: &str) -> mlua::Result<Table>` - The functions of a script that belongs to no node.
* `pub fn born(&self, lua: &Lua)` - Gives every new node its mind, then starts them: what stands in a node before the node.
* `pub fn dispatch(&self, lua: &Lua, id: Id, signal: &str, args: MultiValue)` - Something happened to a node: its own function of that name, and whoever listens.

```rust
pub fn cx(lua: &Lua) -> Rc<Cx>
```

The one that belongs to an engine.

```rust
pub fn told_of(lua: &Lua, v: Value) -> mlua::Result<L>
```

A property's value for scripts.

```rust
pub fn value_of(v: &L) -> Option<Value>
```

And back, if it can be one.

```rust
pub struct Handle(pub Id);
```

What stands for a node inside the engine.

```rust
pub struct Face(pub u8);
```

What stands for a player.

```rust
pub struct Engine { /* private fields */ }
```

A game with its scripts: open a scene and step.

* `pub fn new(project: Arc<Project>, seed: u64, saves: BTreeMap<String, Value>) -> Self` - One for a project. `saves` is what the game kept before.
* `pub fn watched(project: Arc<Project>, seed: u64, saves: BTreeMap<String, Value>, stops: &Stops) -> Self` - One that can be stopped and looked into: at these lines, and where something goes wrong. It is a little slower.
* `pub fn halted(&self) -> Option<Rc<Halt>>` - What it stands still at, if it does. Then nothing goes on until [`Self::go`]; what is asked of it meanwhile is done after that, and steps are left out.
* `pub fn go(&mut self, how: Go)` - Goes on from there.
* `pub fn halt_next(&self)` - Stops at the next line of any script.
* `pub fn set_stops(&self, stops: &Stops)` - Where it stops from now on.
* `pub fn stop_at_errors(&self, on: bool)` - Whether it stops where something goes wrong. It does unless told otherwise.
* `pub fn seen(&self, frame: usize) -> Vec<Seen>` - The variables of one of the frames it stands still in: those of the function, those around it, then the node's.
* `pub fn inside(&self, of: &Seen) -> Vec<Seen>` - What is inside one of these.
* `pub fn answer(&self, frame: usize, words: &str) -> Result<Seen, String>` - What some words of Luau are in one of the frames, as if they stood there. `hp = 5` changes it.
* `pub fn stage(&self) -> std::cell::Ref<'_, Stage>` - The game itself. Not to be held while the engine steps.
* `pub fn stage_mut(&self) -> std::cell::RefMut<'_, Stage>` - The same, to be changed.
* `pub fn said(&self) -> Vec<Said>` - What scripts said since the last time.
* `pub fn to_save(&self) -> Option<BTreeMap<String, Value>>` - What is to be kept, if it has changed.
* `pub fn open(&mut self, scene: &str)` - Begins a scene.
* `pub fn join(&mut self, person: Person)` - Somebody plays from now on.
* `pub fn leave(&mut self, person: u8)` - Somebody is gone.
* `pub fn hands(&mut self, person: u8, mut hands: crate::stage::Hands)` - What somebody's hands do from now on.
* `pub fn choose(&mut self, node: Id, index: usize, person: u8)` - Somebody chose something from a node with `Choices`.
* `pub fn handle(&mut self, node: Id, value: Value, person: u8)` - Somebody did something with a widget in a `Menu`: a switch, a slider or a field is like this now, that tab or slot was chosen (counted from 1), a button was pressed, or the menu left.
* `pub fn step(&mut self)` - One step of the game, for the host. None is made while it stands still.
* `pub fn renew(&mut self, project: Arc<Project>, edits: &[Edit])` - The project has been changed while it runs: scripts are read again and keep their variables, properties change at once. New nodes come with the next start.
* `pub fn variables(&self, id: Id) -> Vec<(String, String)>` - The variables of a node, for whoever looks on.
* `pub fn run(&mut self, node: Id, line: &str) -> Result<String, String>` - Runs a line in the game as it is, as if it stood in the script of a node: to try things out.

```rust
pub fn globals() -> &'static std::collections::BTreeSet<String>
```

Every name a script can use without making it first: functions, libraries, what Luau brings.

```rust
pub fn check(name: &str, text: &str) -> Option<Said>
```

What is wrong with how a script is written, if anything: the first thing, with its line.

```rust
pub struct Export {
    /// Its name.
    pub name: String,
    /// What it is for.
    pub about: String,
    /// What it can hold.
    pub sort: Sort,
    /// What it is unless somebody changes it.
    pub usual: Value,
}
```

A value a script asks for in the inspector.

```rust
pub struct Facts {
    /// The `---` lines at its top.
    pub about: String,
    /// What it asks for in the inspector.
    pub exports: Vec<Export>,
    /// What it sends: name, what is told with it, when.
    pub signals: Vec<(String, String, String)>,
    /// Its functions: name, arguments, the `---` lines above. And the line it is on.
    pub functions: Vec<(String, String, String, usize)>,
    /// The same of its `local` functions, which nobody else can call.
    pub helpers: Vec<(String, String, String, usize)>,
}
```

What can be read from a script without running it. It works while the script is half written.

```rust
pub fn facts(text: &str) -> Facts
```

Reads them.


## `gos_core::stage`

A game that runs: its nodes, what is solid, who plays. [`crate::script`] gives it its mind;
without scripts it still walks, falls, rolls and notices.

One step is a sixtieth of a second, whatever the machine. What happens is put down in
[`Stage::events`] for scripts and in [`Stage::cues`] for eyes and ears.

```rust
pub const DT: f32 = 1.0 / 60.0;
```

Seconds one step takes.

```rust
pub const MOST_NODES: usize = 12_000;
```

More nodes than this are not made: something puts them in without end.

```rust
pub fn cell_at(at: IVec3) -> Option<At>
```

A cell as grids count them, if it is not beyond the end of the world.

```rust
pub struct Hands {
    /// Right and forward, at most 1 long.
    pub step: Vec2,
    /// Where they look: radians to the left, and up.
    pub yaw: f32,
    /// Radians up.
    pub pitch: f32,
    /// The buttons that are down, a bit each in the order of the project's actions.
    pub held: u16,
    /// How often each has been pressed, going round at 256: none is lost on the way.
    pub taps: [u8; crate::project::MOST_ACTIONS],
    /// The line under their mouse pointer, where a camera has one: from where, and which way, 1 long.
    pub mouse: Option<(Vec3, Vec3)>,
}
```

What somebody's hands do.

* `pub fn over(&self, height: f32) -> Option<Vec3>` - The place under the mouse pointer at that height.

```rust
pub struct Person {
    /// Their number: 0 is the host.
    pub id: u8,
    /// Their name.
    pub name: String,
    /// Their color, as on the screen.
    pub color: Vec3,
    /// Which team, if there are any.
    pub team: u8,
    /// What they are in the world, if anything.
    pub node: Id,
    /// Moved by a script.
    pub bot: bool,
    /// What their hands do.
    pub hands: Hands,
    /// The hands of the step before.
    pub before: Hands,
    /// Where a script last turned their eyes: how often it did so, around and up, in radians.
    pub led: (u8, f32, f32),
}
```

Somebody who plays, or a bot.

* `pub fn new(id: u8, name: &str, color: Vec3) -> Self` - Somebody new.

```rust
pub struct Event {
    /// To whom.
    pub to: Id,
    /// Which signal.
    pub name: String,
    /// What is told with it.
    pub args: Vec<Told>,
}
```

Something that happened to a node, for its script.

```rust
pub enum Told {
    /// A node.
    Node(Id),
    /// Somebody who plays.
    Person(u8),
    /// A number, words, a place.
    Value(Value),
}
```

What a signal can tell.

```rust
pub struct Cue {
    /// Only for this one; none is for all.
    pub only: Option<u8>,
    /// What.
    pub what: Show,
}
```

Something to be seen, heard or felt at once, on every machine or on one.

```rust
pub enum Show {
    /// A sound, from a place or from everywhere.
    Sound(String, Option<Vec3>, f32, f32),
    /// Flies apart: where, what color, how many, how fast.
    Burst(Vec3, Vec3, u16, f32),
    /// Fire, smoke and pieces: where, what color, how large.
    Blast(Vec3, Vec3, f32),
    /// Smoke or dust.
    Puff(Vec3, Vec3, u16, f32),
    /// A ring running outward.
    Hoop(Vec3, Vec3, f32),
    /// Lightning, or a straight line of light: from, to, color, crooked.
    Bolt(Vec3, Vec3, Vec3, bool),
    /// A light, there and gone.
    Flare(Vec3, Vec3, f32),
    /// A line of words for a few seconds.
    Toast(String, Vec3),
    /// Words that rise from a place and are gone.
    Words(Vec3, String, Vec3),
    /// The view shakes.
    Shake(f32),
    /// The controller shakes: how hard, how long.
    Rumble(f32, f32),
    /// The whole screen lights up.
    Flash(Vec3, f32),
    /// Another song.
    Song(String),
    /// How much of its drums is heard.
    Heat(f32),
    /// A model plays a movement over the one it makes: which, on which limb, how fast.
    Play(Id, String, String, f32),
    /// And stops with it.
    Halt(Id, String),
    /// Cells of a grid are laid, or taken.
    Lay(Id, Vec<(Cell, bool)>),
    /// Whole pieces of a grid are different.
    Pieces(Id, Vec<(At, Runs)>),
    /// It is over: whether it was won, and words about it.
    End(bool, String),
}
```

What a [`Cue`] can be.

```rust
pub struct Walk {
    /// Stands on something.
    pub grounded: bool,
    /// Seconds since it last did.
    pub airborne: f32,
    /// Jumps it has made since then.
    pub jumped: u32,
    /// Is in something one swims in.
    pub swims: bool,
    /// The way a script wants it to go, at most 1 long.
    pub push: Vec3,
    /// Where it is going by itself.
    pub path: Vec<Vec3>,
    /// Degrees it looks around, turned to smoothly.
    pub facing: f32,
    // and private fields
}
```

How a walker is getting on.

```rust
pub struct Live {
    /// What it is.
    pub node: Node,
    /// What stands in it.
    pub kids: Vec<Id>,
    /// Where it is in the world.
    pub spot: Spot,
    /// Where it was one step ago.
    pub was: Spot,
    /// The scene it came from, and its number there.
    pub from: (Arc<str>, Id),
    /// Whose it is, if it is part of a player.
    pub owner: Option<u8>,
    /// Metres a second.
    pub velocity: Vec3,
    /// Seconds since its movement began, or since its timer did.
    pub clock: f32,
    /// How it walks, if it does.
    pub walk: Walk,
    /// How many of a spawner's have come so far; whether a sound has been heard.
    pub count: f32,
    /// Models: what their limbs do besides their movement.
    pub acting: crate::act::Acting,
    /// Labels and bars: what their variables make of them.
    pub shown: Option<String>,
    /// Grids: every cell that is laid now.
    pub laid: Option<Laid>,
    /// Grids that are lit: how bright it is where.
    pub light: Option<Light>,
    /// Grids: goes up for each piece that looks different now.
    pub marks: BTreeMap<At, u32>,
    /// Grids: how their tiles stand to light and water.
    pub natures: Arc<[Nature]>,
    /// Grids: as they were when a script asked to remember them.
    pub base: Laid,
    /// Goes up when what it looks like has to be made anew.
    pub look: u32,
    // and private fields
}
```

A node that is in play.

```rust
pub struct End {
    /// Whether it was won.
    pub won: bool,
    /// Words about it.
    pub words: String,
}
```

How something came to an end.

```rust
pub struct Stage {
    /// What it is made from.
    pub project: Arc<Project>,
    /// The scene it is in.
    pub scene: String,
    /// All nodes in play.
    pub lives: BTreeMap<Id, Live>,
    /// The one on top.
    pub top: Id,
    /// Seconds since this scene began.
    pub time: f32,
    /// How many scenes have been put on so far.
    pub opened: u32,
    /// How fast time goes; 1 is as usual.
    pub pace: f32,
    /// Who plays.
    pub people: Vec<Person>,
    /// What happened, for scripts.
    pub events: VecDeque<Event>,
    /// What there is to see, hear and feel.
    pub cues: Vec<Cue>,
    /// Another scene is wanted.
    pub go_to: Option<String>,
    /// It is over.
    pub ended: Option<End>,
    /// Chance.
    pub dice: Rng,
    /// Something is open that everybody waits for.
    pub waiting: bool,
    /// Shows what another machine worked out: nothing here decides anything.
    pub mirror: bool,
    /// With `mirror`: who sits here. Their own walker moves at once.
    pub me: u8,
    /// Nodes with smaller numbers belong to the scene as it was made; the rest came later.
    pub built: Id,
    /// How strongly things fall.
    pub gravity: f32,
    /// Nothing leaves the plane it stands on.
    pub flat: bool,
    /// Below this, things are gone.
    pub floor: f32,
    // and private fields
}
```

A game that runs.

* `pub fn new(project: Arc<Project>, seed: u64) -> Self` - An empty one for a project; [`Stage::open`] puts a scene on it.
* `pub fn open(&mut self, scene: &str) -> Vec<Id>` - Clears the stage and puts a scene on it; players come in at its starts. Gives the new nodes.
* `pub fn tell(&mut self, only: Option<u8>, what: Show)` - Something to see, hear or feel.
* `pub fn finish(&mut self, won: bool, words: String)` - It is over. Only the first time counts.
* `pub fn signal(&mut self, to: Id, name: &str, args: Vec<Told>)` - Something happened to a node.
* `pub fn grow(&mut self, scene: &str, place: Place, parent: Id, owner: Option<u8>, deep: usize) -> Option<Id>` - Puts in a scene: all of its nodes, in `parent`. Gives the one on top.
* `pub fn show_players(&mut self)` - Whoever makes a game sees who will play: what each `Start` brings in stands there already. Only for looking at; a game that runs brings its players in by itself.
* `pub fn plant(&mut self, node: Node, parent: Id, from: (Arc<str>, Id), owner: Option<u8>) -> Id` - Puts in one node.
* `pub fn plant_as(&mut self, id: Id, mut node: Node, parent: Id, from: (Arc<str>, Id), owner: Option<u8>)` - The same with a number somebody else gave it.
* `pub fn remove(&mut self, id: Id)` - Takes a node away, with everything in it.
* `pub fn branch(&self, id: Id) -> Vec<Id>` - A node and everything in it.
* `pub fn find(&self, inside: Id, name: &str) -> Option<Id>` - The first of that name in a node, those nearest first; 0 looks everywhere.
* `pub fn near(&self, id: Id, name: &str) -> Option<Id>` - The one of that name nearest to a node in the tree: beside it, then further up.
* `pub fn group(&self, group: &str) -> Vec<Id>` - All of a group.
* `pub fn enlist(&mut self, id: Id, group: &str, into: bool)` - Puts a node into a group, or takes it out.
* `pub fn of(&self, kind: Kind) -> &[Id]` - All nodes of a kind, the oldest first.
* `pub fn person(&self, id: u8) -> Option<&Person>` - Somebody who plays.
* `pub fn person_mut(&mut self, id: u8) -> Option<&mut Person>` - The same, to be changed.
* `pub fn action(&self, name: &str) -> Option<usize>` - The button of that name.
* `pub fn button(&self, person: u8, name: &str) -> (bool, bool, bool)` - Is a button of theirs down; has it just been pressed?
* `pub fn put(&mut self, id: Id, at: Option<Vec3>, turn: Option<Quat>)` - Puts a node somewhere else in the world, at once.
* `pub fn place(&mut self, id: Id, place: Place)` - Puts a node somewhere else, seen from what it stands in.
* `pub fn set(&mut self, id: Id, name: &str, value: Value) -> bool` - Changes a property. False if there is none like that.
* `pub fn lay(&mut self, id: Id, at: IVec3, tile: Option<(u8, u8)>)` - Lays a cell of a grid, or takes it. `None` takes.
* `pub fn fill_cells(&mut self, id: Id, a: IVec3, b: IVec3, tile: Option<(u8, u8)>, pick: impl Fn(IVec3, Option<(u8, u8)>) -> bool) -> usize` - Lays all cells between two corners, both included, or takes them with `None`; `only` those that `pick` says, which is asked with the cell and what is in it. Gives how many are different now. What is filled in like this is solid and lit when no more has come for a moment.
* `pub fn replace(&mut self, id: Id, pieces: Vec<(At, Runs)>)` - Puts whole pieces of a grid in place of what is there.
* `pub fn cell_ray(&self, id: Id, from: Vec3, way: Vec3, far: f32) -> Option<(IVec3, IVec3, f32)>` - The first cell a line meets that is laid and not water: the cell, the one before it, and how far that is in metres.
* `pub fn wet(&self, at: Vec3) -> bool` - Whether that place is in something one swims in.
* `pub fn settle(&mut self, id: Id, on: Spot)` - Works out where a branch is in the world.
* `pub fn bring(&mut self, person: u8) -> Option<Id>` - Puts a player into the world at a start, or back there. Gives the node.
* `pub fn join(&mut self, person: Person) -> Option<Id>` - Somebody comes in while it runs, or is there from the start.
* `pub fn leave(&mut self, person: u8)` - Somebody goes.
* `pub fn ray(&self, from: Vec3, way: Vec3, far: f32, but: &[Id], only: Option<&str>) -> Option<(Id, f32, Vec3)>` - What a line first meets: the node, how far, and which way that looks.
* `pub fn around(&self, at: Vec3, far: f32, group: Option<&str>) -> Vec<Id>` - Walkers and bodies within so far of a place, nearest first; or all of a group, whatever they are, if one is named.
* `pub fn middle(&self, l: &Live) -> Vec3` - The middle of something; a walker is measured from its feet.
* `pub fn shove(&mut self, id: Id, push: Vec3, at: Option<Vec3>)` - Pushes a body or a walker: metres a second it gets at once.
* `pub fn fling(&mut self, id: Id, velocity: Vec3)` - Gives a body or a walker this speed.
* `pub fn turning(&mut self, id: Id, to: Option<Vec3>) -> Vec3` - How a body turns, in radians a second; and giving it that.
* `pub fn jump(&mut self, id: Id, high: Option<f32>, anyway: bool) -> bool` - Makes a walker jump, if it has a jump left or `anyway`.
* `pub fn lend(&mut self)` - Gives the project back for as long as it is changed, so that nobody has to copy all of it. [`Stage::follow`] brings it again.
* `pub fn follow(&mut self, project: Arc<Project>, edits: &[Edit]) -> bool` - For a scene that is only looked at: the project is this one now, and has been changed like this. False if the scene has to be opened anew to show it; then nothing has happened here but that it has the new project.
* `pub fn solidify(&mut self)` - Makes what is new solid at once, so that it can be asked for before the next step, or in a scene that is only looked at and never runs.
* `pub fn grouped(&self, group: &str) -> &[Id]` - The ones of this group, in the order they came.
* `pub fn seen(&self, id: Id) -> bool` - Whether neither it nor anything it stands in is hidden.
* `pub fn step(&mut self)` - One step of [`DT`].
* `pub fn clip_of(&self, id: Id) -> Option<(String, f32)>` - The movement a model makes and how far that is: the one it was told, or if it is in a walker and has movements of those names, it runs, jumps and rests as the walker does.
* `pub fn pose_of(&self, id: Id, spot: &Spot) -> Option<crate::act::Pose>` - How a model stands now: each limb, seen from it. `spot` is where it is.
* `pub fn model_in(&self, id: Id) -> Option<Id>` - The model a node is, or the first one in it.
* `pub fn limb_at(&self, id: Id, limb: &str) -> Option<Vec3>` - The far end of a limb in the world, or its joint if nothing is on it.
* `pub fn play(&mut self, id: Id, clip: &str, limb: &str, pace: f32)` - A model plays a movement over the one it makes, here and for everybody who watches.
* `pub fn halt(&mut self, id: Id, clip: &str)` - And stops with it.
* `pub fn walk(&mut self, id: Id, dt: f32)` - Moves a walker. This also runs on a guest's own machine for their own walker, so it uses nothing a guest does not know.
* `pub fn inside(&self, id: Id) -> Vec<Id>` - Who is in a zone.
* `pub fn path(&self, from: Vec3, to: Vec3, wide: f32, step: f32) -> Vec<Vec3>` - The way on foot from one place to another, around what is solid. Empty if there is none.
* `pub fn ground(&self, at: Vec3, reach: f32) -> Option<f32>` - The highest ground under a place that is no more than `reach` below it.
* `pub fn room(&self, feet: Vec3, wide: f32, tall: f32) -> bool` - Whether somebody so wide and tall has room with their feet here.
* `pub fn fill(text: &str, find: impl Fn(&str) -> Option<Value>) -> String` - A node's words with its variables put in: `{score}` becomes what `find` says it is.


## `gos_core::stride`

How a walker gets from one place to the next: slides along walls, goes up steps and slopes,
stays on the ground downhill. It keeps a hair's breadth from everything ([`SKIN`]), because
whoever touches the ground exactly is caught by it.

```rust
pub const SKIN: f32 = 0.015;
```

How far walkers keep from what is solid, in metres.

```rust
pub struct Gait {
    /// The highest step.
    pub step: f32,
    /// Stood on the ground before.
    pub grounded: bool,
    /// Is on the way up, and must not be held down.
    pub rising: bool,
    /// Does not care for ground.
    pub flies: bool,
}
```

How somebody goes.

```rust
pub struct Came {
    /// The middle of them.
    pub at: Vec3,
    /// Stands on something.
    pub grounded: bool,
    /// What was in the way, and which way it looks.
    pub met: Vec<(ColliderHandle, Vec3)>,
}
```

Where they came to.

```rust
pub struct Strider<'a> {
    /// What is solid for them.
    pub world: QueryPipeline<'a>,
    /// Their shape, around their middle.
    pub shape: SharedShape,
}
```

Somebody with a shape among solid things.

* `pub fn go(&self, from: Vec3, way: Vec3, gait: &Gait) -> Came` - One stride.


## `gos_core::value`

What a property can hold.

```rust
pub struct Cell {
    /// Where, counted in cells.
    pub at: [i16; 3],
    /// Which tile of the grid's set.
    pub tile: u8,
    /// Quarter turns to the left.
    pub turn: u8,
}
```

One filled cell of a grid.

* `pub fn place(&self) -> IVec3` - Where, for counting with.

```rust
pub enum Value {
    /// On or off.
    Flag(bool),
    /// A number.
    Number(f32),
    /// Three numbers; a color is one too, as it looks on the screen (sRGB, 0 to 1).
    Vec(Vec3),
    /// Words, and names of things.
    Text(String),
    /// Places, one after another.
    Points(Vec<Vec3>),
    /// The filled cells of a grid. Shared, because there may be thousands.
    Cells(Arc<Vec<Cell>>),
}
```

The value of a property.

* `pub fn on(&self) -> bool` - True for a flag that is on.
* `pub fn number(&self) -> f32` - The number, or 0.
* `pub fn vec(&self) -> Vec3` - The vector, or zero.
* `pub fn text(&self) -> &str` - The words, or none.
* `pub fn points(&self) -> &[Vec3]` - The places, or none.
* `pub fn cells(&self) -> &[Cell]` - The cells, or none.
* `pub fn fit(self, sort: Sort) -> Option<Value>` - This value made fit for a property: the right kind, within its range. Projects come from strangers and scripts write anything; `None` if nothing can be made of it.

```rust
pub fn tidy(n: f32) -> String
```

A number as people write it: `3`, not `3.0`.

```rust
pub const COLORS: &[(&str, u32)];
```

Names for colors, for whoever does not think in numbers.

```rust
pub fn color(text: &str) -> Option<Vec3>
```

Reads a color: `#ff8800`, or one of [`COLORS`].

```rust
pub fn hex(c: Vec3) -> String
```

Writes a color as `#ff8800`.

```rust
pub fn light(c: Vec3) -> Vec3
```

A color of the screen as light, for whatever works things out in light.


## `gos_core::way`

Finding the way on foot: a search over half-metre squares, each as high as the ground there.
It looks at the world while it searches, so doors that opened and walls that were built are
simply so.

```rust
pub fn find(stage: &Stage, from: Vec3, to: Vec3, wide: f32, step: f32) -> Vec<Vec3>
```

The way from one place to another, or as near as one gets.

