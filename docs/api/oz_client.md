# `oz_client`

Generated from the source by `cargo run -p api_docs`; do not edit by hand.

## `oz_client`

`oz_client` - everything a player sees, hears and touches.

The client never changes gameplay state directly. It reads the simulation
(`oz_sim`), draws it, and turns keyboard / mouse / gamepad input into
`PlayerInput` and `PlayerCommand`s. Because host and client simulate the
same components, this crate does not care which side of the network it is on.

* [`settings`] - persistent options.
* [`input`] - one `Controls` resource fed by keyboard, mouse and gamepad.
* [`art`] - bakes block models into batched, vertex-coloured meshes.
* [`scene`] - terrain, water, props, sky and the day/night lighting.
* [`actors`] - visuals for enemies, structures, ore, projectiles, players.
* [`view`] - first-person camera, low-resolution render target, viewmodel.
* [`fx`] - tracers, particles and explosions.
* [`punch`] - heavy combat feedback: hit-stop, kill confirms, damage numbers, big blasts.
* [`ui`] - a small widget kit with mouse, keyboard and gamepad focus.
* [`avatar`] - the TV-headed robot operators and their animation rig.
* [`showroom`] - an off-screen stage behind menus, lobby and gunsmith.
* [`objectives`] - domination flags, search and destroy's bomb, rounds and markers.
* [`menu`], [`lobby`], [`naming`], [`loadout`], [`gunsmith`], [`stations`], [`hud`] - the screens.
* [`retro`] - the ordered-dither post-process.
* [`audio`] - procedural sound playback.

```rust
pub enum ClientSet {
    /// Read devices, drive menus, write `PlayerInput`.
    Input,
    /// Spawn and animate visuals from simulation state.
    Present,
}
```

Client-side frame ordering, all of it after the simulation has run.

```rust
pub struct ClientPlugin {
    pub title: String,
}
```

```rust
pub struct GameTitle(pub String);
```


## `oz_client::actors`

Visuals for simulated entities.

The simulation spawns bare gameplay components; this module notices them
(`Added<T>`) and attaches baked models. Because clients reconstruct the
same components from snapshots, the code is identical for host and client.

```rust
pub struct Models { /* private fields */ }
```

Per-match baked models, indexed like the catalog.

```rust
pub struct Motion { /* private fields */ }
```

Animation state on a model root.

```rust
pub struct ActorsPlugin;
```


## `oz_client::ambient`

The living parts of a map that are only for the eyes: grass, the
fountain's spray, flags rippling on the rooftops, clouds drifting across
the sky, and the weather - rain streaking past the camera, grey light for
overcast days, thick fog.

```rust
pub struct AmbientPlugin;
```


## `oz_client::announcer`

The announcer's voice, if this machine has one.

Nothing ships with the game - it is all code, no recordings - so the voice is
optional: install [Piper](https://github.com/rhasspy/piper) and a voice model and
the announcer reads out callouts ("Enemy radar plane spotted", "Incoming
artillery", "Mission complete"...). It is found by:

* the `piper` program: `OPNIX_PIPER=/path/to/piper`, or `piper` on the `PATH`;
* a voice model: `OPNIX_PIPER_MODEL=/path/to/voice.onnx`, or the first `.onnx`
  file in the game's config folder under `voice/`.

Lines are rendered on a background thread the first time they are needed (the
common ones while the game starts) and kept, so later calls play at once.
Without Piper the callouts still show on screen and the alarm still sounds.

```rust
pub struct AnnouncerPlugin;
```


## `oz_client::art`

Turns block models into GPU meshes.

Performance is the point of this module. A model with thirty parts is
*baked* into at most four meshes (lit body, unlit glow, and two leg
groups), all vertex-coloured so the entire game shares two materials.
Identical models share mesh handles, which lets the renderer batch a horde
of a thousand enemies into a handful of instanced draw calls.

```rust
pub struct MeshBuilder { /* private fields */ }
```

Accumulates painted primitives into one vertex-coloured mesh.

* `pub fn is_empty(&self) -> bool`
* `pub fn corner(&mut self, at: Vec3, normal: Vec3, paint: Paint, tint: f32)` - One corner as it is, for whoever shapes a mesh by hand: every three make a triangle, wound counter-clockwise from the front. `tint` darkens or lightens the paint.
* `pub fn build(self) -> Mesh`
* `pub fn build_parts(self) -> Vec<Mesh>` - A thing as big as a house, in several pieces (see [`crate::lod::split`]).

```rust
pub const KEEP_FOR_BOUNDS: RenderAssetUsages = RenderAssetUsages::all();
```

Meshes keep their vertex data on the CPU as well as the GPU. Bevy can only
compute a mesh's bounding box (used for culling) while that data exists,
and shared meshes are spawned long after they are built: without it,
robots and props were culled while in plain view and flickered in and out.

```rust
pub fn seated(part: &Part) -> Part
```

A model's box grown a fraction of a millimetre, the thinner the more (never more than
a third of its thickness), so a plate or stripe laid flush on a casing is drawn just in
front of it instead of flickering against it. The model-sized cousin of
[`oz_core::worldgen::draw_margin`].

```rust
pub fn linear(paint: Paint) -> [f32; 4]
```

```rust
pub struct Baked {
    pub lit: Option<Handle<Mesh>>,
    pub unlit: Option<Handle<Mesh>>,
    /// Leg parts, split by gait phase so each group swings as one entity.
    pub legs: [Option<Handle<Mesh>>; 2],
    pub extras: Vec<Part>,
}
```

A model ready to spawn: shared mesh handles plus the few parts that animate on their own.

```rust
pub struct LegGroup(pub usize);
```

One half of an enemy's legs. Animated by `actors`.

```rust
pub struct AnimPart {
    pub anim: Anim,
    pub base: Transform,
}
```

A part that animates on its own (spinning drill bit, pulsing core).

```rust
pub struct Art {
    /// White materials: vertex colours carry all the colour.
    pub lit: Handle<StandardMaterial>,
    pub unlit: Handle<StandardMaterial>,
    // and private fields
}
```

* `pub fn glowing(&self) -> impl Iterator<Item = (Paint, &Handle<StandardMaterial>)>` - The self-lit paints' materials, with their paints.
* `pub fn primitive(&self, shape: Shape) -> Handle<Mesh>`
* `pub fn paint(&self, paint: Paint) -> Handle<StandardMaterial>` - Solid-colour material for stand-alone primitives (particles, tracers, animated parts).
* `pub fn add_part(&self, builder: &mut MeshBuilder, part: &Part, offset: Transform)`
* `pub fn add_triangle(&self, builder: &mut MeshBuilder, [a, b, c, ]: [Vec3; 3], paint: Paint)` - One flat triangle, facing the way it winds (counter-clockwise from the front).
* `pub fn add_hull(&self, builder: &mut MeshBuilder, hull: &Hull, offset: Transform)` - A fused solid: its convex hull, faceted.
* `pub fn add_model(&self, lit: &mut MeshBuilder, unlit: &mut MeshBuilder, model: &BlockModel, offset: Transform)` - Merges a whole model (any paints) into lit and unlit builders at `offset`.
* `pub fn bake(&self, model: &BlockModel, meshes: &mut Assets<Mesh>) -> Baked`
* `pub fn spawn(&self, commands: &mut Commands, root: Entity, baked: &Baked)` - Attaches a baked model's meshes as children of `root`.

```rust
pub struct ArtPlugin;
```


## `oz_client::audio`

Sound playback. Every sound is synthesised at startup by `oz_core::synth`.

* **Spatial:** sounds with a position are panned between the ears and fade
  with distance (full volume within ~12 m, inverse-square beyond).
* **Acoustic space:** each positional sound picks a take rendered for where
  it happens - open air, a room (short reverb) or far away (dull, with a
  long tail). A wall between it and you muffles it further.
* **Variety:** busy sounds have several takes plus a little random pitch.
* **Ears:** a flashbang leaves everything muffled under a ringing tone.
* **Ambience:** surf, wind, rain (thunder now and then), birds by day, a
  machine drone at night - mixed by weather, time of day and whether you
  are indoors.
* **Sound packs:** any sound can be replaced by recordings. Put WAV files
  in a `sounds` folder (next to the game, in the working directory, or in
  the settings folder) named after the sound - `shot_3.wav`, `step.wav`,
  `step_wood.wav`, `explosion.wav`... - and add `_2`, `_3` for extra takes.
  See [`file_name`] for the names.

```rust
pub struct Engine;
```

A looping sound attached to a moving thing (a rocket's motor, a drone's rotors).

```rust
pub struct AudioFxPlugin;
```

```rust
pub fn file_name(sfx: Sfx) -> String
```

The file name a sound pack uses for a sound: `Shot(3)` -> `shot_3`, `StepWood` -> `step_wood`.


## `oz_client::avatar`

Robot operators with television heads.

Every player is a jointed robot: hips, two-part legs, torso, an aiming
rig carrying arms and the gun, and a boxy CRT head whose screen shows a
face. The rig is animated procedurally from a [`Pose`] - run cycles,
crouching, going prone, looking up and down, reloading, sprinting and
falling over - and the face changes with what the robot is doing.

The same rig is used in the world (other players and bots) and in the
showroom (menus, lobby, model lineup).

```rust
pub const HIP: f32 = 0.92;
```

```rust
pub fn team_paint(team: u8) -> Paint
```

Team colours for the robot's casing and plates; 2 = neutral (menus).

```rust
pub struct RobotParts { /* private fields */ }
```

```rust
pub struct Pose {
    /// Signed ground speed along the facing direction, m/s.
    pub speed: f32,
    pub stance: u8,
    pub pitch: f32,
    pub aiming: bool,
    pub reloading: bool,
    pub sprinting: bool,
    /// On a ladder, and how fast it is climbing (m/s).
    pub climbing: bool,
    pub climb_rate: f32,
    pub dead: bool,
    /// Leaning around cover, -1 (left) to 1 (right), smoothed.
    pub lean: f32,
    /// In cover: how far to turn the body (radians, relative to where the player looks)
    /// so its back is to the wall.
    pub cover: Option<f32>,
    /// Firing blind from cover: the gun held up over the top (or round the edge).
    pub blind: bool,
    /// Force a face (showroom); otherwise the face follows events.
    pub face: Option<usize>,
    /// Holding a rocket tube: carried up on the shoulder instead of at the hip.
    pub shoulder: bool,
}
```

What a robot should be doing. Filled from gameplay for players, or set directly in the showroom.

```rust
pub struct Rig {
    /// Parts not drawn: limbs shot off, or blown away on death (see `HIDE_*`).
    pub hidden: u8,
    pub dazed: f32,
    pub angry: f32,
    pub hurt: f32,
    // and private fields
}
```

Joint handles and animation state for one robot.

```rust
pub struct PlayerRobot;
```

Marks a robot that belongs to a player in the world.

```rust
pub struct AvatarPlugin;
```

```rust
pub struct AnimateRigs;
```

Label for the system that poses every robot.

```rust
pub fn team_light(team: u8) -> Paint
```

The glowing team colour: unlit, so it reads in shade, at dusk and at range.

```rust
pub fn spawn_robot(
    commands: &mut Commands,
    art: &Art,
    parts: &RobotParts,
    root: Entity,
    team: u8,
    gun: Option<&Baked>,
) -> Rig
```

Builds a robot under `root` and returns its rig. `gun` is placed in its hands.

```rust
pub struct GunCache(HashMap<(u8, [u8; SLOT_COUNT], u8, Mods), Baked>);
```

Third-person gun meshes, baked once per (weapon, parts) combination.

* `pub fn get(&mut self, art: &Art, meshes: &mut Assets<Mesh>, content: &Content, weapon: u8, parts: [u8; SLOT_COUNT]) -> Option<Baked>`
* `pub fn clear(&mut self)`

```rust
pub struct Torch { /* private fields */ }
```

A robot's shoulder lamp: the beam other players see coming round a corner at night.

```rust
pub fn animate_rigs(
    time: Res<Time>,
    mut rigs: Query<(&mut Rig, &Pose)>,
    mut transforms: Query<&mut Transform, Without<Rig>>,
    mut visibility: Query<&mut Visibility, Without<Rig>>,
)
```

Drives every joint from the pose.

Everything is procedural: stance changes blend through weights that ease
in, the hips ride a spring so crouching and popping up have weight, gait
cycles scale with speed, the reload is a sequence of offsets driven by a
timer, and recoil is an impulse on a bouncy spring.


## `oz_client::avatar::face`

Facial expressions, in the order they are baked.

```rust
pub const SMILE: usize = 0;
```

```rust
pub const ANGRY: usize = 1;
```

```rust
pub const HURT: usize = 2;
```

```rust
pub const DEAD: usize = 3;
```

```rust
pub const BLINK: usize = 4;
```

```rust
pub const DIZZY: usize = 5;
```

Knocked silly by a flash: spiral eyes and a wobbly mouth.

```rust
pub const COUNT: usize = 6;
```


## `oz_client::avatar::death`

The ways a robot can go down.

```rust
pub const CRUMPLE: u8 = 0;
```

Body shot: the knees buckle, then it pitches forward onto its face.

```rust
pub const SLUMP: u8 = 1;
```

Headshot: a stiff jolt, knees go, then it slumps over the way it was hit.

```rust
pub const KNOCKBACK: u8 = 2;
```

Close-range blast or shotgun: thrown back off its feet, twisting as it goes.

```rust
pub const PRONE: u8 = 3;
```

Already down on the ground (downed, or shot while prone): a last shudder, then it
rolls half over and goes still. It never gets up first.

```rust
pub const SPIN: u8 = 4;
```

Body shot from the side: spun round by the hit, staggers a step and topples sideways.

```rust
pub const STAGGER: u8 = 5;
```

Stumbles back two steps, arms flailing, and lands flat on its back.


## `oz_client::bindings`

Remappable keyboard, mouse and gamepad controls.

Every gameplay action reads its key through [`Bindings`], which lives in
the settings file as `bind.<action>=<key>` lines. The CONTROLS screen
(from SETTINGS) lists them; pick one and press the new key or mouse
button. A key already used elsewhere swaps places, so nothing is lost.
Weapon number keys, Escape and the menu keys stay fixed.

```rust
pub enum Action {
    Forward,
    Back,
    Left,
    Right,
    Fire,
    Aim,
    Reload,
    Interact,
    Jump,
    Sprint,
    Crouch,
    Prone,
    Cover,
    Gear,
    Inspect,
    Loadout,
    Scoreboard,
    Chat,
    Killstreak,
    TeamComms,
    Melee,
    Suppressor,
    Flashlight,
    ScopeZoom,
}
```

Everything a player can rebind.

* `pub const ALL: [Action; 24]`
* `pub fn title(self) -> &'static str` - Shown on the controls screen.

```rust
pub struct Bindings(pub [Bind; Action::ALL.len()]);
```

The current key for every [`Action`], in [`Action::ALL`] order.

* `pub fn get(&self, action: Action) -> Bind`
* `pub fn label(&self, action: Action) -> String` - Short name of an action's key, for on-screen prompts.
* `pub fn set(&mut self, action: Action, bind: Bind)` - Binds `action` to `bind`; whatever held that key takes the old one.
* `pub fn load_line(&mut self, key: &str, value: &str)` - Reads a `bind.<id>` line from the settings file.
* `pub fn save_lines(&self) -> String`

```rust
pub struct Capture {
    pub action: Option<Action>,
    /// The gamepad job waiting for a new button (index into [`PAD_ROLES`]).
    pub pad: Option<usize>,
    /// The gamepad page is open.
    pub pad_page: bool,
    // and private fields
}
```

The action waiting for a new key, if any.

```rust
pub const PAD_ROLES: [(GamepadButton, &str); 14];
```

What each gamepad button does, by its place on an untouched pad.

```rust
pub struct BindingsPlugin;
```

```rust
pub fn build_controls(
    mut commands: Commands,
    dirty: Res<UiDirty>,
    screen: Res<Screen>,
    settings: Res<Settings>,
    capture: Res<Capture>,
    controls: Res<Controls>,
    phase: Res<State<MatchPhase>>,
)
```

The CONTROLS screen: two columns of actions and their keys.


## `oz_client::bushes`

Bushes: the one piece of cover you can walk into. They hide you, but they
give you away: anyone moving through one makes it shake and rustle loudly
enough to be heard across the street. (They stop no bullets.)

```rust
pub struct Bush {
    /// The bush's resting turn.
    pub yaw: f32,
    pub radius: f32,
    /// How hard it is shaking (decays to 0).
    pub shake: f32,
    /// Seconds until it can rustle again.
    pub heard: f32,
}
```

```rust
pub struct BushesPlugin;
```


## `oz_client::career`

Career: levels, unlocks and rank, kept on this machine.

* **Experience** comes from kills (more for headshots), match wins and clearing a
  terrorist hunt. Levels unlock guns: everyone starts with the basics, the rest
  open up level by level.
* **Weapon mastery**: kills with a gun unlock its attachments, slot by slot - the
  first option in each slot is free, every next one needs more kills with that gun.
* **Rank**: ranked matches move rank points up on a win and down on a loss, through
  bronze, silver, gold, platinum and diamond.

The armory shows what is locked and what it takes; classes only ever use what is
unlocked. Saved next to the settings as `career.txt`.

```rust
pub const XP_KILL: u32 = 100;
```

Experience for each thing you do.

```rust
pub const XP_HEADSHOT: u32 = 50;
```

```rust
pub const XP_WIN: u32 = 500;
```

```rust
pub const XP_MATCH: u32 = 150;
```

```rust
pub const KILLS_PER_PART: u32 = 12;
```

Kills with a gun for each further attachment in a slot.

```rust
pub const DIVISIONS: [&str; 5] = ["BRONZE", "SILVER", "GOLD", "PLATINUM", "DIAMOND"];
```

```rust
pub struct Career {
    pub xp: u32,
    /// Kills with each catalog weapon.
    pub kills: Vec<u32>,
    pub wins: u32,
    pub matches: u32,
    /// Ranked points (0 = bottom of bronze).
    pub rank: u32,
}
```

* `pub fn level(&self) -> u32`
* `pub fn progress(&self) -> f32` - 0..1 through the current level.
* `pub fn kills_with(&self, weapon: u8) -> u32`
* `pub fn gun_unlocked(&self, weapon: u8) -> bool`
* `pub fn part_unlocked(&self, def: &WeaponDef, content: &Content, weapon: u8, slot: usize, variant: u8) -> bool` - Is this attachment (an index in the slot's option list) unlocked on this gun?
* `pub fn part_kills(rank: usize) -> u32` - Kills needed with `weapon` for the option at position `rank` in a slot.
* `pub fn division(&self) -> (&'static str, u32)` - Division name and points into it.
* `pub fn enforce(&self, loadout: &mut Loadout, content: &Content)` - Replaces anything locked in a class with what this career can use.
* `pub fn load() -> Self`
* `pub fn save(&self)`

```rust
pub fn xp_for(level: u32) -> u32
```

Total experience needed to reach `level` (level 1 is free).

```rust
pub fn gun_level(weapon: u8) -> u32
```

The level that unlocks a catalog weapon. The four basics are there from the start;
the rest open one every couple of levels, in catalog order.

```rust
pub struct CareerPlugin;
```


## `oz_client::chat`

Text chat: press T, type, Enter to send, Esc to cancel. Messages travel as
commands to the host, which relays them to everyone; the last few lines
show in the lower left and fade after a while.

```rust
pub struct ChatLog { /* private fields */ }
```

```rust
pub struct ChatPlugin;
```


## `oz_client::clipboard`

The system clipboard (copy the lobby code, paste it into JOIN). Never fatal: with no
clipboard to talk to (a headless box, a sandbox) copying reports failure and pasting
finds nothing.

```rust
pub fn copy(text: &str) -> bool
```

Puts `text` on the clipboard; false if there is none.

```rust
pub fn paste() -> Option<String>
```

The clipboard's text, trimmed of whitespace and line breaks (`None` if empty or missing).

```rust
pub fn clean(text: &str) -> String
```

Pasted text on one line: no surrounding whitespace, inner line breaks dropped.


## `oz_client::cover`

Snap-to-cover, in the style of the third-person cover shooters.

Press **Take cover** facing a wall within a couple of metres and you snap
onto it, back to the wall, with the camera pulled out over your shoulder.
Left / right moves you along the wall and stops you at its edge. Behind
low cover you crouch. Press it again, or pull away from the wall, to snap off.

Aiming from cover goes back to first person: behind low cover you pop up
over it; at a corner you lean out around it. Let go and you are back behind
the wall. Firing *without* aiming is blind fire: only the gun goes over
the top or round the corner - your head stays safe, your aim does not.
Jump behind low cover (or a window sill) to vault over it.

All of this only shapes the local player's [`PlayerInput`] - movement,
stance and the peek offset (`lean`) - which the simulation already
replicates and uses for hitboxes, so whatever you show of yourself can be
shot, online included.

```rust
pub struct Wall {
    /// Out of the wall, toward the player (horizontal, unit length).
    pub normal: Vec3,
    pub low: bool,
}
```

```rust
pub struct Cover {
    /// Behind this wall right now.
    pub wall: Option<Wall>,
    /// A wall is close enough to take cover against (for the prompt).
    pub available: bool,
    /// Aiming out of cover (first-person view while it lasts).
    pub aiming: bool,
    /// Which edges of the wall are within reach: -1 left, 1 right (along the wall, facing out).
    pub edges: [bool; 2],
    // and private fields
}
```

* `pub fn third_person(&self) -> bool` - The camera should be over the shoulder.

```rust
pub struct CoverPlugin;
```


## `oz_client::debuglog`

A debug log the player can send back when something goes wrong.

Every run writes `debug.log` in the game's config folder (the previous run's log is kept
as `debug.old.log`):

* a header: build, launch arguments, operating system, graphics adapter, settings;
* each match: mode, map, seed and rules;
* warnings and errors from the engine and the game;
* kills, deaths and kill cams as they happen;
* twice a second, a one-line status (frame rate, your position, stance, health, gun, ammo,
  cover, camera) kept in memory for the last 20 seconds.

Press **F8** the moment something looks wrong: an `ISSUE #n` block goes into the log
with the last 20 seconds of status lines, a full snapshot of every player and bot (where
they are, what they are doing, what they are aiming at) and the frame-time history. A
note on screen confirms it and says where the file is. Then describe what you saw
alongside the log.

```rust
pub fn log_path() -> Option<PathBuf>
```

Where this run's log is written.

```rust
pub fn write(text: &str)
```

Appends lines to the log.

```rust
pub fn log_layer(_app: &mut App) -> Option<BoxedLayer>
```

For `LogPlugin::custom_layer`: engine and game warnings and errors (and the game's own
info lines) also go to the debug log.

```rust
pub struct DebugLogPlugin;
```


## `oz_client::devshots`

Developer test hooks driven by environment variables. None of this runs unless asked for.

* `OPNIX_AUTOSTART=1` starts the match from the lobby straight away (host / offline).
* `OPNIX_KILLCAM_TEST=dir` checks the kill cam against the truth: while you are alive a
  second camera rides in the nearest enemy's real eye (their live position, stance, lean
  and aim) and saves what it sees as `dir/live_<t>.png`; when the kill cam plays, each
  replayed moment is saved as `dir/replay_<t>.png` with `t` on the same clock, and both
  are logged to `dir/views.csv` so the camera numbers can be compared too. Quits after
  the first kill cam.
* `OPNIX_ADS=weapon[:o,m,b,u,g,s,a]` holds the local player down the sights of that catalog
  weapon, fitted with those parts (slot variants), looking level (`OPNIX_ADS_PITCH` radians),
  to photograph the sight picture with `OPNIX_SHOTS` (`OPNIX_ADS_HIP=1`: held at rest;
  `OPNIX_ADS_FIRE=1`: trigger held).
* `OPNIX_SHATTER_CARS=secs`: (offline host) every car's windows shatter that many seconds
  into the live match, for photographing the glass going.
* `OPNIX_DOWN_TEST=1`: (offline host, a mode with revives) the nearest other robot is
  brought 5 m in front of you, shot down at 4 s and finished off at 7 s, for checking that
  a robot already down dies where it lies.

```rust
pub struct DevShotsPlugin;
```

```rust
pub fn save_ppm(path: String) -> impl FnMut(On<ScreenshotCaptured>)
```

Saves a screenshot as a plain PPM (no image encoders needed); `path` ends in `.png` for
readability and is written as `.ppm` beside it.


## `oz_client::dizzy`

Little things shared by every rig's animation: the ring of stars that spins over a head
knocked silly by a flash, and the springs that rock a body when it is hit.

```rust
pub const STARS: usize = 4;
```

How many stars circle a dazed head.

```rust
pub fn star_model() -> BlockModel
```

One four-pointed sparkle, flat, facing every way at once (two crossed sheets).

```rust
pub fn spawn_stars(
    commands: &mut Commands,
    art: &crate::art::Art,
    star: &Baked,
    parent: Entity,
    height: f32,
) -> Entity
```

A hidden ring of stars over a head (a child of `parent`, `height` above it), and its stars.

```rust
pub fn spin_stars(
    ring: Entity,
    dazed: f32,
    t: f32,
    transforms: &mut Query<&mut Transform, impl bevy::ecs::query::QueryFilter>,
    visibility: &mut Query<&mut Visibility, impl bevy::ecs::query::QueryFilter>,
)
```

Spins and bobs a ring of stars, shown while `dazed` (seconds left) is above zero; the
ring shrinks away over the last half second.

```rust
pub struct Jolt {
    pub value: f32,
    pub velocity: f32,
}
```

A damped spring toward zero, for the jolt of a hit: kick its velocity, it swings and settles.

* `pub fn kick(&mut self, by: f32)`
* `pub fn update(&mut self, stiffness: f32, damping: f32, dt: f32) -> f32`

```rust
pub fn flash_daze(
    eye: Vec3,
    look: Vec3,
    at: Vec3,
    radius: f32,
    seconds: f32,
    statics: &oz_sim::prelude::Statics,
) -> Option<f32>
```

How dazed a robot or husk at `eye`, looking along `look`, is left by a flash at `at`
(seconds), or none if it was out of range or behind a wall. The same rule the server
uses for bots, so everyone sees stars over the same heads.

```rust
pub struct DizzyPlugin;
```

Stars circling the top of your own screen after a flashbang, fading with the daze.


## `oz_client::extraction_hud`

Extraction on screen: the round, district and contract in the corner, the city's alert
meter, your bag (slots and value), your ability and its cooldown, the three pickups and
where they stand, markers over the pads and the high-value target, and the helicopters
themselves. Between rounds `shop_screen` draws the shop (or the run's summary) in place of
the results.

Everything is read from `MatchState::extract`, so it is the same on a host and on a client.
The ability goes out as `PlayerCommand::Mode(act::ABILITY)` on the killstreak key, and the
shop's buttons as `PlayerCommand::Mode(shop code)`.

```rust
pub struct ExtractionHudPlugin;
```

```rust
pub struct ShopTab(pub usize);
```

Which page of the shop is open.


## `oz_client::frametime`

`OPNIX_FRAMETIME=secs`: a developer's frame-cost probe. Once the match is live it counts
frames for that many seconds (after a 3 s settle) and prints the mean and worst frame time
and the number of meshes drawn in the world, for comparing art passes.
`OPNIX_SIZE=3440x1440` opens the window at that size.

```rust
pub struct FrameTimePlugin;
```

```rust
pub fn window_size() -> (u32, u32)
```


## `oz_client::fx`

One-shot effects: tracers, beams, sparks, gibs and explosions.

All particles are unit primitives sharing the palette materials, so even a
full burst batches into a few draw calls. A hard cap keeps worst-case
fights cheap.

```rust
pub struct BulletHole;
```

A bullet hole left in a wall (the oldest are cleared past a cap).

```rust
pub fn fragment(
    commands: &mut Commands,
    art: &Art,
    shape: Shape,
    paint: Paint,
    at: Vec3,
    size: Vec3,
    velocity: Vec3,
    life: f32,
)
```

A loose fragment for other modules (glass, splinters, rubble): flies, falls and shrinks away.

```rust
pub struct Particle { /* private fields */ }
```

```rust
pub struct DeathInfo {
    pub killer: Option<u8>,
}
```

Who last took the local player down, for the death screen and kill-cam.

```rust
pub struct PlaySfx {
    pub sfx: Sfx,
    pub at: Option<Vec3>,
    pub volume: f32,
    /// Seconds to wait before playing (casings landing, a reload's second click).
    pub delay: f32,
    /// Playback speed: above 1 is higher (hit ticks climb as a burst lands).
    pub pitch: f32,
    // and private fields
}
```

Request to play a sound. Consumed by the audio module when it is enabled.

* `pub fn new(sfx: Sfx, at: Option<Vec3>) -> Self`
* `pub fn ui(sfx: Sfx) -> Self` - A non-positional interface sound.
* `pub fn later(self, delay: f32) -> Self`
* `pub fn quiet(self, volume: f32) -> Self`
* `pub fn pitched(self, pitch: f32) -> Self`

```rust
pub struct FxPlugin;
```


## `oz_client::gunsmith`

The gunsmith: customise a weapon slot by slot while it turns on the
showroom stage. Hovering (or focusing with a pad) any part previews it on
the 3D model and in the stat bars before you commit; picking it sends an
ordinary `EquipPart` command, so the host still validates and charges.

```rust
pub const BARS: [&str; 8];
```

```rust
pub const WEIGHT_BAR: usize = 6;
```

The one bar where longer is worse: weight slows you down.

```rust
pub fn better(index: usize, now: f32, then: f32) -> bool
```

Is going from `now` to `then` on bar `index` an improvement (drawn green)?

```rust
pub struct GunsmithPlugin;
```

```rust
pub fn bars(stats: &Resolved) -> [f32; 8]
```

Each stat as 0..1 for the bars.

```rust
pub fn build_gunsmith(
    mut commands: Commands,
    dirty: Res<UiDirty>,
    screen: Res<Screen>,
    controls: Res<crate::input::Controls>,
    content: Option<Res<Content>>,
    rules: Option<Res<Rules>>,
    state: Option<Res<MatchState>>,
    players: Query<&Arsenal, With<LocalPlayer>>,
)
```


## `oz_client::hud`

The heads-up display, drawn as shapes rather than sentences.

Health and beacon integrity are segmented bars, ammunition is a row of
rounds, the day/night cycle is a sun sliding along a track, hostiles and
team scores are bars, and a radar shows what is around you. Numbers only
appear where a count genuinely matters. Every element is a plain coloured
rectangle, updated only when its value changes.

```rust
pub struct Notices(Vec<(String, f32)>);
```

Messages shown mid-screen for a few seconds.

* `pub fn push(&mut self, text: String)`

```rust
pub struct HudPlugin;
```

```rust
pub const STRIP_ROWS: usize = 4;
```

What you can do right now, as key chips stacked bottom left above your health: out of
the middle of the screen, where they used to cover what you were shooting at.

```rust
pub struct HandActions(pub Vec<(String, String)>);
```

Context actions other systems offer this frame (vault, cook, stabilize, swap).


## `oz_client::input`

Device input. Keyboard, mouse and gamepad all feed one [`Controls`]
resource; nothing else in the client reads devices directly, so rebinding
or adding a device only ever touches this file.

| Action          | Keyboard / mouse        | Gamepad                     |
|-----------------|-------------------------|-----------------------------|
| Move / look     | WASD / mouse            | left / right stick          |
| Fire / aim      | LMB / RMB               | RT / LT                     |
| Reload / use    | R / F                   | X                           |
| Jump / vault    | Space                   | A                           |
| Sprint          | Shift                   | click left stick            |
| Crouch / prone  | C tap / C hold, Z       | B tap / B hold              |
| Stabilize scope | Shift while scoped      | click left stick while scoped |
| Melee           | E                       | click right stick           |
| Weapons         | 1-9, wheel              | Y                           |
| Take / leave cover | Q (near a wall)      | LB                          |
| Gear            | hold G to cook, release to throw, R puts the pin back | hold RB |
| Killstreak      | 8                       | D-pad right                 |
| Inspect weapon  | I                       | D-pad up                    |
| Class / scores  | L / hold Tab            | D-pad down / hold Back      |
| Chat / spectate | T / V                   | -                           |
| Pause / back    | Esc                     | Start / B                   |
| Menus           | arrows, Enter, mouse    | D-pad or stick, A, LB / RB for tabs |

Everything can be changed in SETTINGS > CONTROLS (see `bindings`). The table lists an Xbox
pad as it comes; `oz_input` remaps buttons and names them for the pad in use.

```rust
pub struct Controls {
    pub movement: Vec2,
    /// Yaw / pitch change for this frame, in radians.
    pub look: Vec2,
    pub fire: bool,
    pub fire_pressed: bool,
    pub aim: bool,
    pub aim_pressed: bool,
    pub zoom_pressed: bool,
    pub reload: bool,
    pub reload_pressed: bool,
    pub jump: bool,
    pub jump_pressed: bool,
    pub sprint: bool,
    pub sprint_pressed: bool,
    /// Crouch button (C / pad B) held: tap and hold mean different things (see `drive_player`).
    pub crouch_held: bool,
    /// Gun-butt strike this frame.
    pub melee: bool,
    /// Take-cover button held.
    pub cover_held: bool,
    /// Screw the suppressor on or off (tap D-pad up / U).
    pub suppressor: bool,
    /// Switch the flashlight (D-pad down / H).
    pub flashlight: bool,
    pub use_target: crate::use_action::UseTarget,
    pub give_up: bool,
    pub give_up_progress: f32,
    pub interact: bool,
    /// Use held down (planting or defusing a bomb).
    pub interact_held: bool,
    /// Toggle crouch this frame.
    pub crouch: bool,
    /// Toggle prone this frame.
    pub prone: bool,
    /// Throw / use equipment (held).
    pub gear: bool,
    pub inspect: bool,
    /// Open the loadout screen (versus modes).
    pub loadout: bool,
    /// Show the scoreboard (held).
    pub scoreboard: bool,
    /// Open text chat.
    pub chat: bool,
    /// Take or leave cover this frame.
    pub cover: bool,
    /// Call in a killstreak reward this frame.
    pub killstreak: bool,
    pub comms_pressed: bool,
    pub comms_held: bool,
    pub weapon_step: i32,
    pub weapon_slot: Option<u8>,
    pub pause: bool,
    pub ui: UiNav,
    /// The most recently used device, so prompts can show the right button names.
    pub gamepad: bool,
    // and private fields
}
```

* `pub fn pad(&self, role: GamepadButton) -> String` - What the button doing the job of `role` is called on the pad in the player's hands, remapping included. Prompts always go through this.
* `pub fn menu_pad(&self, button: GamepadButton) -> &'static str` - The same for menus, which no remapping touches.

```rust
pub struct ReadDevices;
```

Label for the system that fills [`Controls`]; UI systems run after it.

```rust
pub struct DrivePlayer;
```

Label for the system that turns controls into the local `PlayerInput`.

```rust
pub struct InputPlugin;
```

```rust
pub struct Steady {
    /// Seconds of lock left right now (0 = not stabilizing).
    pub left: f32,
    /// How long this lock lasts in total.
    pub total: f32,
    /// Seconds until the servos can lock again.
    pub cooldown: f32,
    /// 0 = swaying freely, 1 = locked still.
    pub hold: f32,
}
```

Scope stabilizing, for the HUD: a robot locks its servos and the sway slows to a stop.

* `pub fn duration(stance_now: u8) -> f32` - How long a lock lasts: longer braced low.


## `oz_client::use_action`

Resolve the shared use button once, when the press begins.

```rust
pub const GIVE_UP_SECONDS: f32 = 2.0;
```

```rust
pub enum UseTarget {
    None,
    Door(usize),
    Station(Entity),
    Horde(Interact),
    Reforge,
    ModBench,
    Help,
    Revive(u8),
    Bomb,
    Supply(u32),
    Pickup(Entity),
}
```

```rust
pub struct UseContext {
    pub player: Option<Entity>,
    pub target: UseTarget,
    pub injured: bool,
}
```

```rust
pub fn find(
    mut context: ResMut<UseContext>,
    screen: Res<Screen>,
    rules: Res<Rules>,
    state: Res<MatchState>,
    me: Query<(Entity, &Player, &Transform, &Health, &Arsenal), With<LocalPlayer>>,
    mates: Query<(&Player, &Transform), Without<LocalPlayer>>,
    items: Query<(Entity, &Transform, &Pickup, Option<&oz_sim::net::NetId>)>,
    door: Res<DoorPrompt>,
    station: Res<Nearby>,
    horde: Option<Res<Prompt>>,
    content: Res<Content>,
    placing: Res<crate::stations::Placement>,
    cam: Res<crate::killcam::KillCam>,
    map: Res<Map>,
    statics: Res<Statics>,
    solids: Query<(&Transform, &oz_sim::combat::Solid)>,
)
```

```rust
pub struct UsePress { /* private fields */ }
```

* `pub fn route(&mut self, held: bool, pressed: bool, context: &UseContext, pad: bool, zoom: bool, dt: f32, controls: &mut Controls)`


## `oz_client::juice`

Feel-good feedback on top of the plain effects: medal banners for your
kills (double kill, headshot, revenge, first blood...), killstreak
fanfares and call-in announcements, a heartbeat when you are nearly
dead, and a little punch of the view on every kill. Also sends the
killstreak call-in controls and targeting overlay.

```rust
pub struct Banners { /* private fields */ }
```

* `pub fn push(&mut self, title: impl Into<String>, subtitle: impl Into<String>, color: Color)`

```rust
pub struct JuicePlugin;
```

```rust
pub struct Announce(pub String);
```

A line for the announcer to say (see `announcer`; silent without a voice installed).


## `oz_client::killcam`

Kill-cam: after you go down, watch how it happened.

Every machine keeps a short rolling recording of what it saw: every
robot's position, facing, aim, stance and gun, every shot fired and every
kill. When the local player dies to another player, a moment later the last
few seconds play back at full speed through the killer's eyes: stand-in
robots re-enact the moves, the shots fly and sound again, hits flash the
killer's hit marker, and it runs on a beat past the kill. The respawn waits
for it (the host holds it while [`PlayerInput::watching`] is set), so it is
never cut short; Jump / (A) skips it and spawns at once. Nothing else is
sent over the network: it replays what this machine already saw, so it works
the same offline, hosting and joined.

It also keeps score of the match for the end screen: every kill is rated
(headshots, multi-kills, long shots, streaks) and the best one is kept as a
clip that plays behind the awards as the play of the match.

```rust
pub struct Tally {
    pub id: u8,
    pub kills: u32,
    pub heads: u32,
    pub deaths: u32,
    pub longest: f32,
    pub streak: u32,
    pub best_streak: u32,
    pub best_chain: u32,
    pub blasts: u32,
    // and private fields
}
```

One player's match, as this machine saw it.

```rust
pub struct KillCam {
    /// Everyone's match so far.
    pub tallies: Vec<Tally>,
    pub first_blood: Option<u8>,
    /// The replay is looking down a scope of this kind (0 = none): the HUD draws its glass.
    pub scope: u8,
    /// While a replay runs: the killer's first-person state, which the view draws instead
    /// of the local player's.
    pub pov: Option<Pov>,
    // and private fields
}
```

* `pub fn playing(&self) -> bool` - A replay is on screen.
* `pub fn holds_input(&self) -> bool` - A kill cam (not the play of the match behind the results) is on screen: menus wait.
* `pub fn holds_respawn(&self) -> bool` - We are down and a kill cam is coming or playing: the respawn should wait for it.
* `pub fn replay_subject(&self) -> Option<(u8, f32)>` - Who the replay follows, and when the death was.
* `pub fn track(&self, id: u8) -> Vec<(f32, Vec3, f32, f32)>` - Recorded positions and aim of one robot (for checking the replay against the truth).
* `pub fn replay_clock(&self) -> Option<f32>` - The recorded time the replay is showing.
* `pub fn awards(&self) -> Vec<(&'static str, u8, String)>` - The end-of-match awards: (award, player id, why).
* `pub fn best_play(&self) -> Option<(u8, &str)>` - The play of the match: who made it and what it was.

```rust
pub struct Pov {
    pub at: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub stance: u8,
    pub lean: i8,
    pub aiming: bool,
    pub reloading: bool,
    pub weapon: u8,
    pub parts: [u8; SLOT_COUNT],
    pub shots: u32,
    pub speed: f32,
}
```

One frame of someone's first-person view, from a recording.

* `pub fn stand_in(&self, base_arsenal: &Arsenal, base_player: &Player) -> (Transform, PlayerInput, Arsenal, oz_sim::player::Mover, Health, Player)` - Stand-in components shaped like a live player, for the view code to read.

```rust
pub struct KillCamPlugin;
```


## `oz_client::launch`

Command-line shortcuts past the menu, shared by every game binary.

```text
game                      open the main menu
game --solo [--mode N]    jump straight into an offline match
game --host [--mode N]    host a match on the default port
game --join ADDRESS       join a host
```
`--seed N` fixes the map and `--teams N` sets the team size in versus modes.
`--map NAME` picks a map by name (`CROSSROADS`, `SUBURBS`, `SMALLTOWN`, a horde map...)
and `--size small|medium|large` the random town of that size.

```rust
pub fn launch_from_args(
    mut commands: Commands,
    modes: Res<Modes>,
    settings: Res<Settings>,
    mut pending: ResMut<PendingMatch>,
)
```

Add as a `Startup` system.


## `oz_client::lighting`

The renderer's side of [`oz_core::lighting`]: every map light is spawned from the map's
data, flickers the way its fixture does, comes on at dusk if it is a street lamp, and is
budgeted against the camera so only the lights that matter are lit (fading, never
popping) and only the nearest key lights cast shadows.

```rust
pub struct LightingPlugin;
```


## `oz_client::loadout`

The armory: five classes, each with two weapons and their attachments, a
perk and a piece of gear, edited on one screen with the gun turning
beside the lists.

* **In the lobby** every class can be edited. Pick a class on the left,
  a tab (primary, secondary, perk, gear) along the top - LB / RB or
  PgUp / PgDn step through them - then a weapon from the list. The
  attachment rows step through the parts that fit with left / right
  (d-pad, stick or arrow keys), and the gun on the stage and the stat
  bars update as you browse, before you commit. B / Esc backs out one
  column at a time.
* **During a match** the classes are locked: you can only choose which
  one to spawn with next (L / D-pad down opens the picker).

Classes are saved in the settings file. The chosen class goes to the
authority as an ordinary `Loadout` command, attachments included, so
the host validates it like any other order.

```rust
pub const CLASS_COUNT: usize = 5;
```

```rust
pub const CLASS_NAMES: [&str; CLASS_COUNT];
```

```rust
pub struct Class {
    pub slots: [Loadout; CLASS_COUNT],
    /// The class to spawn with.
    pub active: usize,
    /// The armory's open tab: 0 primary, 1 secondary, 2 perk, 3 gear, 4 killstreaks.
    pub tab: u8,
    /// Which page of the armory is showing.
    pub page: Page,
    /// The kind of gun being browsed (`GunClass` as a number).
    pub kind: u8,
    // and private fields
}
```

The player's five classes: which one they spawn with, and the armory's place.

* `pub fn current(&self) -> Loadout` - The class this player spawns with.

```rust
pub enum Page {
    Classes,
    Class,
    /// For a gun slot: pistols, SMGs, rifles... then the guns of that kind.
    Kind,
    Pick,
    Parts,
}
```

The armory shows one thing at a time and drills down: pick a class, then one of its
slots, then what goes in it, then (for a gun) its attachments. B / Esc goes back up.

```rust
pub struct LoadoutInput;
```

Label for loadout input; the gunsmith runs after it.

```rust
pub struct LoadoutPlugin;
```

```rust
pub fn class_load(content: &Content, loadout: &Loadout) -> (f32, f32)
```

What a class carries in kilograms, and the movement speed that leaves (perks included).


## `oz_client::lobby`

The versus lobby and the scoreboard.

The lobby is where every game choice is made (the main menu only hosts, joins
and names you). The lobby code sits at the top right, big, a click to copy; under it
both teams side by side as roster cards. The list on the left starts with the MODE and
everything under it follows from it: the map type (a RANDOM TOWN by size and theme,
with NEW MAP to roll another, or a SET MAP by name; co-op modes play their own set
maps), the team size and a MATCH SETTINGS page with only the settings that mode uses.
Then your own rows: start (host) / ready (guests), class, team, name, leave. Guests see
the host's values read-only. A co-op pick (horde) starts its own match from here and
everyone comes back here afterwards, as after every match. Everything is a `LobbyAction` command,
so it works the same for the host, for guests and offline. Holding Tab
(Back on a pad) during a match shows the scoreboard.

```rust
pub fn hosting_info(host: &oz_sim::net::HostLink) -> String
```

What to tell friends: the LAN address, and the internet address if the router opened the port.

```rust
pub fn host_address(host: &oz_sim::net::HostLink) -> String
```

The host's addresses (the lobby shows its code on its own, big).

```rust
pub const TEAM_NAMES: [&str; 2] = ["TEAL", "CORAL"];
```

```rust
pub const TEAM_COLORS: [Color; 2];
```

```rust
pub struct LobbyPage(pub u8);
```

Which page of the lobby is open: 0 the main list, 1 the match settings.

```rust
pub struct Copied(pub Option<(bool, f32)>);
```

The last click on the lobby code: whether it reached the clipboard, and when.

```rust
pub fn lobby_code(link: &NetLink) -> Option<String>
```

The code friends join this lobby with: the host's own, or the one a guest joined with.

```rust
pub fn spaced_code(code: &str) -> String
```

The host's join code as the lobby shows it: spaced out for reading aloud.

```rust
pub struct LobbyPlugin;
```

```rust
pub fn build_lobby(
    mut commands: Commands,
    dirty: Res<UiDirty>,
    screen: Res<Screen>,
    controls: Res<Controls>,
    role: Res<NetRole>,
    link: Res<NetLink>,
    rules: Option<Res<Rules>>,
    state: Option<Res<MatchState>>,
    modes: Res<Modes>,
    players: Query<&Player, With<LocalPlayer>>,
    (observer, observers): (Option<Res<LocalObserver>>, Res<oz_sim::net::ObserverList>),
    page: Res<LobbyPage>,
    copied: Res<Copied>,
)
```


## `oz_client::lean`

The light on everything, for as little as it can be had.

Bevy's own shader can do glass, clear coats and brushed metal, and asks every pixel about all
of them. Nothing here is made of those, and on a small graphics card the light is most of a
frame. So `lean.wesl` works out what is left, the same to look at, and takes the place of
Bevy's under every `StandardMaterial` ([`LeanPlugin`]) and under [`crate::surfaces`].
A material of one's own imports `oz_client::lean::painted` for its light.

A lamp's `radius` is how soft its middle is: nothing nearer than that gets much brighter.

What it leaves out: normal, roughness, glow and occlusion pictures on a `StandardMaterial`,
transmission, clear coat, anisotropy, light maps and environment maps. Irradiance volumes it has.

```rust
pub struct LeanPlugin;
```


## `oz_client::lod`

Drawing no more than can be seen.

Things are sculpted as finely as they look from arm's length, and most of them are never
that near. So each mesh gets coarser versions of itself, made on other threads the first
time it is used; every few frames each thing takes the one that suits how many pixels it
covers, and what the fog has or what is smaller than a pixel is not drawn at all.

Add [`LodPlugin`], and run [`make`] and then [`choose`] each frame, after everything has been
put in its place. [`crate::pace`] says how generous to be.

```rust
pub struct LodPlugin;
```

```rust
pub struct Reach(pub f32);
```

Not drawn at all from further off than this.

```rust
pub struct Fine { /* private fields */ }
```

The versions of one thing, finest first.

```rust
pub struct AtMost(pub usize);
```

No coarser than this one of its versions, however far off.

```rust
pub struct Closely(pub f32);
```

Looked at this many times more closely than the rest: for what is made of thin pieces, which
come apart sooner than round things do.

```rust
pub struct AsItIs;
```

Leaves things as they are.

```rust
pub struct Looked {
    pub at: Vec3,
    /// How wide one pixel is, a metre away.
    pub pixel: f32,
    /// Nothing is seen beyond this.
    pub end: f32,
    /// How much of its [`Reach`] each thing is given.
    pub reach: f32,
    /// What is further off than this is on some other stage, and is left alone.
    pub other: f32,
}
```

From where, and how closely, everything is looked at. The game says so each frame.

```rust
pub struct Elsewhere;
```

Of what is not looked at from [`Looked`], and is no business of this.

```rust
pub struct Works { /* private fields */ }
```

* `pub fn busy(&self) -> bool`
* `pub fn keep(&mut self, all: [&Handle<Mesh>; CELLS.len() + 1])` - Versions made by hand, finest first: one of them for each of [`CELLS`], and one before.

```rust
pub fn make(
    mut commands: Commands,
    mut works: ResMut<Works>,
    mut meshes: ResMut<Assets<Mesh>>,
    fresh: Query<(Entity, &Mesh3d), (Without<Fine>, Without<AsItIs>)>,
    all: Query<&Fine>,
    mut since: Local<u32>,
)
```

Whatever has appeared gets its coarser versions, as soon as there are any.

```rust
pub fn choose(
    eye: Res<Looked>,
    mut turn: Local<u32>,
    mut all: Query<
        (
            Entity,
            &GlobalTransform,
            &Aabb,
            &mut RenderLayers,
            Option<(&mut Fine, &mut Mesh3d)>,
            Option<&Reach>,
            Has<SkinnedMesh>,
            Option<&AtMost>,
            Option<&Closely>,
        ),
        (Without<Camera>, Without<Elsewhere>),
    >,
)
```

Each thing as fine as it needs to be from here.

```rust
pub fn joined(mesh: &Mesh) -> Mesh
```

The same mesh with no corner in it twice.

```rust
pub fn split(mesh: &Mesh, most: usize, least: f32) -> Vec<Mesh>
```

One big mesh as several, each of no more than so many triangles or no more than `least` metres
long: what is behind one's back is then not drawn, and what is far off is drawn coarser, which
it never is while the eye stands inside the box around all of it.

```rust
pub fn coarser(mesh: &Mesh, cell: f32) -> Option<Mesh>
```

Corners that share a cell and face the same way become one.


## `oz_client::menu`

Front end: main menu, join screen, settings, pause and game over.

The main menu only gets you into a game - PLAY SOLO, HOST GAME, JOIN GAME - and
holds what is yours (name, settings, the model viewer). Both PLAY SOLO and HOST
GAME open the lobby (see `lobby`), where the mode, map and every match setting
are chosen. A game with no versus mode has no lobby, so its main menu keeps a
small GAME section (mode, map, weather, threat) instead.

```rust
pub struct LobbyFirstMenu;
```

Keep the main menu focused on hosting or joining. A game opts in at startup.

```rust
pub struct MenuState {
    pub mode: usize,
    pub biome: usize,
    /// 0 = the map's own weather, then each `Weather` in turn.
    pub weather: usize,
    /// Versus: index into `Layout::VERSUS` (random town or a fixed map).
    pub layout: usize,
    pub threat: usize,
    pub team_size: u8,
    // and private fields
}
```

```rust
pub struct EnterMatch;
```

Label for the system that resets the screen when a match starts.

```rust
pub struct MenuActions;
```

Label for the menu's input systems; station input runs before them.

```rust
pub struct BuildScreens;
```

Label for the systems that rebuild screens.

```rust
pub struct MenuPlugin;
```


## `oz_client::naming`

Choosing your name.

EDIT NAME (main menu, settings, join screen and the lobby) opens a small editor: type
on the keyboard, or walk an on-screen keyboard with the d-pad and press (A) on each
letter. DONE keeps it: the name is saved as the callsign and, in a match, sent to the
host, which cleans it up, makes it unique and shows it to everyone.

```rust
pub struct NameEdit {
    pub draft: String,
    // and private fields
}
```

The name being written and the screen to go back to.

```rust
pub struct NamingPlugin;
```

```rust
pub fn build_name(
    mut commands: Commands,
    dirty: Res<UiDirty>,
    screen: Res<Screen>,
    edit: Res<NameEdit>,
    controls: Res<Controls>,
)
```


## `oz_client::objectives`

Objective modes on screen (see `oz_sim::objective`).

* Domination: the A / B / C flags under the score bar in their holders' colours, with
  a capture gauge; a ring and a flag pole at each point in the world.
* Search and destroy: the round clock, who is still standing on each side, what the
  bomb is doing; the bomb itself in the world, ticking once planted.
* Both: markers over every point (letter, colour and distance, seen through walls and
  pinned to the screen edge when off screen), icons on the radar, a plant / defuse /
  capture gauge under the crosshair and the key to hold.

```rust
pub struct ObjectivesPlugin;
```


## `oz_client::particles`

Draws `oz_core::particles` and feeds it from the game.

Every live particle becomes one camera-facing quad; all of them go into two meshes rebuilt
each frame (glowing ones added on top, plain ones blended), so a screen full of sparks is
two draw calls. The effects come from [`FxEvent`]s (explosions, husks coming apart, bullet
impacts, beams, arcs), from projectiles in flight (trails) and from the map itself (fire
licking up off every brazier).

```rust
pub struct Sparks(pub Particles);
```

The particle pool, for anything in the client that wants to throw some.

```rust
pub struct ParticlesPlugin;
```


## `oz_client::pace`

How much a machine can be asked to draw, found out by watching it.

[`Worth::watch`] is told how long each frame took. A machine that cannot keep up is asked
for less: first for less detail, and when that is not enough, for larger pixels. One that
has kept up easily for a good while is asked for more, more warily each time it was wrong.

```rust
pub struct Worth {
    pub level: usize,
    // and private fields
}
```

How much is worth drawing just now: nought is least and two is most.

* `pub fn at(level: usize) -> Self` - One that begins there.
* `pub fn screens<'a>(&mut self, all: impl Iterator<Item = &'a Monitor>)` - A screen that shows fifty pictures a second is not a machine that cannot keep up.
* `pub fn coarser(&self) -> u32`
* `pub fn lights(&self) -> usize`
* `pub fn moon_shadows(&self) -> bool`
* `pub fn lamp_shadows(&self) -> bool` - The hand lamp's shadows are what makes a corridor frightening. They go last.
* `pub fn mist(&self) -> usize`
* `pub fn watch(&mut self, ask: Option<usize>, dt: f32) -> bool` - `ask` is what somebody has chosen, 0 to 2; with nothing chosen the frame decides. Says whether anything is different.


## `oz_client::profile`

Where a frame's time goes: `cargo run -p hush --features profile` with `OPNIX_PROFILE=5`
prints, every five seconds, what each system, render pass and wait took of each frame.

Bevy marks these for itself when it is built with `trace`; this adds them up, so nothing
else has to be installed. Times are of the wall clock, and systems run beside one another:
they do not add up to a frame.

```rust
pub fn layer(app: &mut App) -> Option<BoxedLayer>
```

For `LogPlugin::custom_layer`.


## `oz_client::predict`

Client-side shot prediction.

Online, the host decides what a shot hits, but waiting a round trip to
*see* your own gun fire feels awful. When this machine is a client, this
module runs the trigger, fire-rate and burst rules locally and plays the
shot at once: recoil, muzzle flash, sound and tracer, and the ammo counter
drops immediately. The host's echo of your own shot is then ignored (see
`fx`), and the host's shot counter tells us which predictions it has
confirmed, so the ammo display never drifts.

Offline and on the host nothing is predicted: the real simulation runs
right here, so its own effects are already instant.

```rust
pub struct Prediction {
    /// Shots fired locally (predicted), as a running total in the host's numbering.
    pub total: u32,
    /// Predicted shots the host has not confirmed yet; the HUD subtracts these from the magazine.
    pub pending: u16,
    // and private fields
}
```

```rust
pub struct PredictPlugin;
```

```rust
pub struct Ghost;
```

A locally predicted projectile: pure visuals, flown until it would land.


## `oz_client::present`

What is drawn small is shown large, in one go.

Add [`PresentPlugin`], draw the world to a small image ([`fit`] says how small,
`view::target_image` makes one), put that in [`Picture`], and [`Picture::lay`] whatever is
drawn over it. No other camera should look at the window.

The world, the sheet of words and whatever is inset are each a small picture. Laid out as a page
by the engine they would be painted over one another at the full size of the screen and
then copied, four or five times over every pixel there is; on a wide screen that costs
more than the world does. Here every pixel of the screen is written once, straight to it.

A game whose words are Bevy's own UI lays no sheet: it puts [`Over`] on the 2D camera the UI
belongs to ([`over`] makes one), and what that camera draws is the sheet.

```rust
pub struct Over;
```

On a 2D camera whose picture is laid over the world, and which puts nothing on the screen by itself.

```rust
pub fn over(order: isize) -> impl Bundle
```

A camera for the UI, with the world under it.

```rust
pub struct Picture {
    /// The world, drawn small, and how many of the window's pixels each of its own covers.
    /// While it is no image at all there is only `ClearColor`.
    pub world: Handle<Image>,
    pub each: u32,
    /// The same for the sheet over it.
    pub sheet_each: u32,
    /// One more small picture over both, and where in the window: left, top, width, height.
    pub inset: Option<(Handle<Image>, [i32; 4])>,
    // and private fields
}
```

Everything there is to show. All of it belongs to the game; this only puts it on the screen.

* `pub fn lay(&mut self, wide: u32, data: &[u8])` - Lays a sheet of straight-alpha sRGB pixels, `wide` across, over the world. Only the rows that are not as they were are sent to the graphics card; a sheet that is the same costs nothing at all.

```rust
pub fn fit(window: UVec2, rows: u32, coarser: u32) -> (u32, UVec2)
```

How large to draw the world for about so many `rows` (0: every one there is), so that each
of its pixels covers the same whole number of the window's. Gives that number, and the size.

```rust
pub struct PresentPlugin;
```

```rust
pub struct PresentOverPlugin;
```

The same, for a game with an [`Over`] camera and no sheet.


## `oz_client::qol`

Small things that make the game easier to read:

* **Limb health:** a little robot by the health bar - head, body, arms and legs
  tinted from green through amber to red as they take damage, dark once shot off.
* **Hit direction:** red marks round the crosshair pointing at whoever just hit you
  (or the blast that did), fading over a second.
* **Ammo warning:** the round counter turns amber when the magazine runs low and red
  when it is empty.
* **Aim assist (controller only):** with the crosshair on or just beside a visible enemy
  the stick turns 40% slower, and while you steer or move the aim drifts gently with
  them. Modest by design: it helps a thumbstick track, it never aims for you.

```rust
pub struct QolPlugin;
```


## `oz_client::props`

How the breakable parts of a map look: doors on their hinges, window
glass, and street clutter - and what it looks like when they break.
The simulation (`oz_sim::breakables`) decides what breaks; this module
dresses the pieces and plays the moment they go.

```rust
pub struct DoorPrompt(pub Option<(usize, bool)>);
```

The door the player could work right now, for the prompt.

```rust
pub struct PropsPlugin;
```

```rust
pub fn car_paint(index: usize) -> Paint
```

A car's paint, by its place in the map's clutter: every street gets a mix.

```rust
pub fn car_model(body: Paint) -> BlockModel
```

A parked car: a body with a bonnet and boot, a cabin of pillars and roof round open window
openings (the glass is its own breakable pane, see `oz_core::worldgen::CAR_WINDOWS`), seats,
dash and wheel inside, wheels with hubs, bumpers, lights, plates and mirrors.


## `oz_client::punch`

Combat punch: the loud, chunky layer of feedback on top of [`crate::fx`]
and [`crate::juice`]. Everything here is client-side and cosmetic: it only
reads `FxEvent`s and replicated components, so it works the same for the
host, offline and online clients, and never touches the simulation.

* **Hits you land:** a pitched tick that climbs through a burst, sparks and
  scrap in the target's team colours, a soft edge flash, and damage numbers
  that float off the target (rapid hits on one robot add up in one number).
* **Robots flinch:** the torso and head recoil away from each hit, and a
  limb that is hit is knocked back on a spring.
* **Kills:** a short hit-stop (the world view holds for a few frames while
  the game runs on), a big kill-confirm X with a burst and a skull, an XP
  ticker that counts up, sparks, oil smoke and a shockwave ring off the body.
* **Explosions:** an additive fireball that cools from white to red, a black
  smoke column that lingers and drifts, debris trailing smoke and bouncing,
  sparks, a ground shockwave and dust skirt, a flickering light, colour
  fringing up close, and a rumble and crack that arrive at the speed of sound.
* **Guns:** a flash star at every muzzle, short muzzle lights, brass from
  other robots' guns, soft dust puffs where rounds land.

The `EFFECTS` setting picks FULL or REDUCED: reduced spawns about a third
of the particles, never holds the frame, and shakes and flashes less.
Particles are capped (and lights too), so a street full of explosions
stays smooth.

Dev aid: `OZ_JUICE_DEMO=1` sets off explosions in front of the camera and
fakes hits and kills on the nearest robot in view, and logs the frame
rate, so the effects can be checked without aiming.

```rust
pub struct PunchPlugin;
```


## `oz_client::reconnect`

Getting back into a match after the connection drops.

When the host vanishes (not when you choose to leave), the simulation
records a [`LostHost`]. Back on the main menu this module retries the
same address a few times, a couple of seconds apart, with the same
reconnect token, so the host can hand back your seat, team, score and
weapons. If every attempt fails a RECONNECT button stays on the menu.

```rust
pub struct Reconnect { /* private fields */ }
```

* `pub fn status(&self) -> Option<String>` - A line for the main menu while retrying.
* `pub fn gave_up(&self) -> bool`

```rust
pub struct ReconnectPlugin;
```


## `oz_client::retro`

Full-screen ordered colour quantisation, after tonemapping and before UI.

The world camera renders to a low-resolution target (see `view`), so this
pass runs on very few pixels and the chunky look is nearly free.

```rust
pub struct Retro {
    pub enabled: f32,
    pub levels: f32,
    pub strength: f32,
    /// Colour fringing at the screen edges, 0..1 (a big hit or a blast nearby; see `punch`).
    pub aberration: f32,
    /// A coloured glow washing in from the screen edges (`edge_a` = strength).
    pub edge_r: f32,
    pub edge_g: f32,
    pub edge_b: f32,
    pub edge_a: f32,
    /// The colour grade (see `oz_core::lighting::Grade`): shadow and highlight tints,
    /// saturation, contrast, film grain, and the clock that moves the grain.
    pub shadows: Vec3,
    pub saturation: f32,
    pub highlights: Vec3,
    pub contrast: f32,
    pub grain: f32,
    pub time: f32,
    /// How many of `palette` are in use; none leaves the even steps of `levels`.
    pub colours: f32,
    /// How closely it keeps to them, 0..1.
    pub keep: f32,
    /// Brightness, 1 being as it was made.
    pub lift: f32,
    pub _pad: Vec3,
}
```

Add to a 3D camera to enable the retro pass.

```rust
pub struct Palette(pub &'static [u32]);
```

The only colours the picture may have (`0xRRGGBB`), while [`Retro::colours`] is not nothing.
Dithered between, like an old card. One palette for all cameras.

```rust
pub struct RetroPlugin;
```


## `oz_client::scene`

The static world: terrain, sea, props, sky, and the day/night lighting.

Everything here is built once per match from the map recipe. Terrain is
split into chunks and props are merged into one mesh per 64 m region, so
the whole island costs a few dozen draw calls and culls well.

```rust
pub struct Sky {
    pub day: Handle<Image>,
    pub night: Handle<Image>,
    // and private fields
}
```

```rust
pub struct ScenePlugin;
```

```rust
pub struct BuildScene;
```

Label for building the static world at match start.


## `oz_client::settings`

Persistent player options, stored as `key=value` lines in the user's config folder.

```rust
pub struct Settings {
    pub sensitivity: f32,
    /// Look speed multiplier while aiming down sights.
    pub ads_sensitivity: f32,
    /// Horizontal-ish field of view in degrees.
    pub fov: f32,
    /// Show frame rate and ping in the corner.
    pub net_stats: bool,
    pub invert_y: bool,
    /// Size of one rendered pixel on screen. Higher = chunkier and much cheaper to render.
    pub pixel_size: u32,
    pub dither: bool,
    /// How much is drawn: 0 follows the frame rate, 1 to 3 are low to high.
    pub detail: u8,
    pub shadows: bool,
    /// Bloom: lamps, beams, screens and plasma glow into the air around them.
    pub glow: bool,
    pub camera_shake: f32,
    pub head_bob: f32,
    pub dark_flashbangs: bool,
    pub fullscreen: bool,
    pub vsync: bool,
    pub volume: f32,
    pub effects_volume: f32,
    pub ambience_volume: f32,
    pub announcer_volume: f32,
    pub quiet_mix: bool,
    pub sound_captions: bool,
    /// Combat effects: full (hit-stop, big shakes, every particle) or reduced (calmer, cheaper).
    pub full_effects: bool,
    /// Controller aim assist (slowdown over targets and a gentle pull while moving).
    pub aim_assist: bool,
    /// Right-stick response: dynamic (fine near the centre, quick at the edge) or standard.
    pub dynamic_curve: bool,
    pub move_deadzone: f32,
    pub look_deadzone: f32,
    pub toggle_aim: bool,
    pub reload_mode: ReloadMode,
    pub auto_swap: bool,
    pub vibration: f32,
    pub ui_scale: f32,
    pub hud_inset: u8,
    pub blue_gold_markers: bool,
    pub minimap_size: u8,
    pub minimap_zoom: u8,
    pub minimap_heading: bool,
    pub reduced_debris: bool,
    pub crosshair: u8,
    pub callsign: String,
    pub last_address: String,
    pub bindings: crate::bindings::Bindings,
    /// Gamepad buttons moved around by the player.
    pub pad: oz_input::pad::Remap,
    /// Identifies this install to hosts, so a dropped connection can take its seat back.
    pub token: u64,
    /// The five saved classes, encoded by `loadout` (empty = defaults).
    pub classes: Vec<String>,
    /// The last lobby this player hosted: its mode and map choice (`versus::MAPS`), so
    /// PLAY SOLO and HOST GAME open on the same game again.
    pub lobby_mode: u8,
    pub lobby_map: u8,
}
```

* `pub fn load() -> Self`
* `pub fn save(&self)`
* `pub const RELOAD_MODES: [(ReloadMode, &'static str, &'static str); 3]`
* `pub const CROSSHAIRS: [(&'static str, Color); 4]`

```rust
pub fn config_dir() -> Option<PathBuf>
```

The game's folder in the user's config directory.

```rust
pub fn sanitize(text: &str, max: usize) -> String
```


## `oz_client::shop_ui`

The look every shop and upgrade menu shares: one window with a header band (what this is,
a line under it, your money on the right), optional tabs, and a list of full-width rows,
each reading name and what it does on the left, its level as pips, and the price on the
right. No boxes inside boxes: rows are separated by hairlines and light up when focused.

```rust
pub const GOLD: Color = Color::srgb(1.0, 0.82, 0.25);
```

```rust
pub enum Price {
    /// A price: gold when you can afford it, red when you can't.
    Cost { amount: u32, unit: &'static str, afford: bool },
    /// A word instead (OWNED, EQUIPPED, MAXED...).
    Tag(String, Color),
}
```

What the right-hand column of a row says.

* `pub fn cost(amount: u32, unit: &'static str, wallet: u32) -> Self`

```rust
pub struct Item {
    pub name: String,
    /// A dim word on the same line as the name (a class, a cooldown).
    pub tag: String,
    /// What it does, under the name. Empty for a one-line row.
    pub detail: String,
    /// Level pips: (have, out of).
    pub level: Option<(u8, u8)>,
    pub price: Price,
    pub act: Act,
}
```

One row of a list.

* `pub fn new(name: impl Into<String>, price: Price, act: Act) -> Self`
* `pub fn tag(mut self, tag: impl Into<String>) -> Self`
* `pub fn detail(mut self, detail: impl Into<String>) -> Self`
* `pub fn level(mut self, have: u8, of: u8) -> Self`

```rust
pub fn window(
    commands: &mut Commands,
    width: f32,
    title: &str,
    subtitle: &str,
    wallet: &str,
    body: impl FnOnce(&mut ChildSpawnerCommands),
)
```

The window: a dimmed screen, one sheet `width` wide with the header band, and `body`
filling it.

```rust
pub fn tabs(
    parent: &mut ChildSpawnerCommands,
    order: &mut Order,
    names: &[&str],
    active: usize,
    act: impl Fn(usize) -> Act,
)
```

Tabs across the top of the body: `act(i)` switches to tab `i`.

```rust
pub fn section(parent: &mut ChildSpawnerCommands, title: impl Into<String>)
```

A small heading inside the list.

```rust
pub fn row(parent: &mut ChildSpawnerCommands, order: &mut Order, item: Item)
```

A list row.

```rust
pub fn note(parent: &mut ChildSpawnerCommands, text: impl Into<String>, color: Color)
```

A plain line of text under the list (a hint, a status).

```rust
pub fn pips(parent: &mut ChildSpawnerCommands, have: u8, of: u8)
```

Level pips: filled up to `have`, out of `of`.

```rust
pub fn choice_row(
    parent: &mut ChildSpawnerCommands,
    order: &mut Order,
    name: &str,
    detail: &str,
    level: Option<(u8, u8)>,
    choices: Vec<(String, Price, Act)>,
)
```

A row that is not one button but a label with a few choices on the right (+1 / +5).


## `oz_client::showroom`

The showroom: a small lit stage, far above the world, that menus use as
a backdrop. It shows your robot in the main menu, your squad in the lobby,
your class in the loadout screen, a rotating gun in the gunsmith, and a
lineup of every pose for model previews.

It renders to its own low-resolution texture behind the UI. While it is
up, the world camera is switched off, so menus cost no more than the game.

```rust
pub enum Stage {
    Hidden,
    /// One robot, standing to the right of a left-hand menu panel. `weapon` uses the match catalog.
    Operator { team: u8, weapon: Option<(u8, [u8; SLOT_COUNT])> },
    /// A row of robots (lobby). `me` is drawn in the middle.
    Squad { team: u8, count: u8 },
    /// One gun, centred and turning.
    Gun { weapon: u8, parts: [u8; SLOT_COUNT] },
    /// One gun turning in the upper right, beside the armory's lists.
    Armory { weapon: u8, parts: [u8; SLOT_COUNT] },
    /// Every pose side by side, for model previews.
    Lineup,
}
```

What the stage is showing.

```rust
pub struct Turn {
    pub yaw: f32,
    /// Armory inspection: tilt, zoom (0 = whole gun, 1 = right up close) and seconds since
    /// the player last handled it (it turns on its own again after a while).
    pub pitch: f32,
    pub zoom: f32,
    // and private fields
}
```

Current turntable angle and the stage last built.

```rust
pub struct ShowroomPlugin;
```


## `oz_client::spectate`

Spectator camera: watch other players over the shoulder.

Toggle with V (Select on a pad is taken, so V or `--spectate` at launch).
B switches between over the shoulder and through their own eyes
(`--spectate-fp` starts in first person): their gun, recoil, aiming and
reloads, exactly as they see it.
The camera cuts to whoever is in a firefight, holds each shot for a few
seconds, and never clips through walls. Useful for watching bots play,
recording matches, and as the base for kill-cams later.

```rust
pub struct Spectate {
    pub enabled: bool,
    pub target: Option<Entity>,
    pub name: String,
    pub observing: bool,
    /// Through the subject's eyes instead of over the shoulder.
    pub first_person: bool,
    // and private fields
}
```

```rust
pub struct Spectating;
```

Label for the spectator camera; name tags run after it.

```rust
pub struct SpectatePlugin;
```


## `oz_client::dread`

Horde atmosphere: the things that make the dark feel occupied without getting in the way.

* **Ground mist**: big, faint, slow particles breathed out low over open ground around you,
  fading in and out so nothing ever pops. Never thick enough to block aim.
* **Motes**: embers rising off the foundry, spores in the fen, dust over the dunes,
  floating through the light round the camera.
* **Distant sounds**: every so often, far off in the dark, a husk moans, metal creaks or
  something heavy drops. Quiet, spaced out, and never on top of you.

The fog colour and depth for each horde map live in `scene::day_night`.

```rust
pub struct DreadPlugin;
```

```rust
pub fn air(layout: Layout) -> (Vec3, f32, Paint, bool)
```

What each horde map's air carries: (mist tint, mist strength, mote paint, motes rise?).

```rust
pub fn fog(layout: Layout) -> (Vec3, f32, f32)
```

Distance fog on each horde map: colour (linear RGB), and where it starts and goes solid.
Close enough to hide the far walls and make windows loom, never so close it hides a husk
in reach.


## `oz_client::stations`

Walk-up stations and build placement.

Stand next to a station, press interact, and a window opens. The window is
generated from the catalog: each [`StationPage`] kind knows how to list
its wares, and every button simply sends a `PlayerCommand` to the
authority. Works identically offline, as host, and as a remote client.

```rust
pub struct Nearby(pub Option<(Entity, u16)>);
```

The station the local player can currently use, as (entity, kind).

```rust
pub struct Placement {
    pub kind: Option<u16>,
    /// True for the frame placement was cancelled, so the same key does not also pause.
    pub just_closed: bool,
    // and private fields
}
```

Build mode: a structure ghost follows the crosshair until placed or cancelled.

```rust
pub struct Bench { /* private fields */ }
```

Which weapon the attachment and mod pages are showing.

```rust
pub struct StationInput;
```

Label for station input; the gunsmith runs after it so one click is handled once.

```rust
pub struct StationsPlugin;
```

```rust
pub fn build_station(
    mut commands: Commands,
    dirty: Res<UiDirty>,
    screen: Res<Screen>,
    controls: Res<Controls>,
    content: Option<Res<Content>>,
    state: Option<Res<MatchState>>,
    mut bench: ResMut<Bench>,
    players: Query<&Arsenal, With<LocalPlayer>>,
)
```


## `oz_client::surfaces`

Textured surfaces: every [`oz_core::texture::Surface`] baked into two texture arrays
(colour detail and normals, with mipmaps) and drawn by one material.

The static world is still vertex-coloured and merged into a few big meshes. Each vertex
also carries its surface in its first UV channel (`x` = array layer, `y` = tiles per
metre, see [`surface_uv`]); the shader (`surfaces.wesl`) projects that layer onto the
geometry in world space from all three axes and blends by the normal, so boxes, hulls
and terrain need no unwrapping. The paint stays the colour, the texture adds the
brickwork, the rust and the relief. Layer 0 is plain: no texture.

```rust
pub type Textured = ExtendedMaterial<StandardMaterial, SurfaceMaps>;
```

The textured world material: the standard PBR material plus the surface arrays.

```rust
pub struct SurfaceMaps {
    pub detail: Handle<Image>,
    pub normal: Handle<Image>,
    /// x: how strongly the colour detail shows (0..1), y: relief strength, z: how far (m)
    /// the detail stays at full strength before fading toward the plain paint.
    pub strength: Vec4,
}
```

```rust
pub struct Surfaces {
    pub material: Handle<Textured>,
}
```

The world material, for anything static built from painted parts.

```rust
pub fn surface_uv(paint: Paint) -> [f32; 2]
```

UV that selects `paint`'s surface for a vertex (see the module docs).

```rust
pub fn ground_uv(layout: oz_core::worldgen::Layout) -> [f32; 2]
```

UV for a terrain vertex: rippled sand in the desert, earth everywhere else.

```rust
pub struct SurfacesPlugin;
```


## `oz_client::theater`

Isolated, disk-backed presentation of an authoritative match archive.

```rust
pub enum TheaterAction {
    Toggle,
    Seek(i8),
    Speed,
    Subject(i8),
    Camera,
}
```

```rust
pub struct Theater { /* private fields */ }
```

* `pub fn open(path: impl AsRef<Path>) -> io::Result<Self>`

```rust
pub struct TheaterPlugin;
```


## `oz_client::tactical`

Tactical HUD and hand state.

* The killstreak stack (bottom right, above the ammo): up to three earned
  rewards, newest on top - that is the one the call-in button uses - and
  how many more kills the next one needs.
* The grenade in your hand: a fuse meter while it cooks, with the keys to
  throw it or put the pin back. The same state drives the first-person
  throwing arm (`view`).
* The scope's stabilizer (servo lock) meter.
* A vault prompt when there is a wall, sill or crate in front to go over.
* Terrorist hunt: hostiles left and the squad's lives.

```rust
pub struct Hands {
    /// Seconds the grenade in hand has been cooking, and its fuse.
    pub cooking: Option<f32>,
    pub fuse: f32,
    /// Whether the held gear goes off when the fuse runs out (frags do, knives do not).
    pub live: bool,
    /// Seconds since the last throw, pin-back or melee (for the arm animations).
    pub since_throw: f32,
    pub since_cancel: f32,
    pub since_melee: f32,
}
```

What the local player's hands are doing besides holding the gun.

```rust
pub struct MinimapPivot;
```

The map scrolls and rotates around the center of the radar.

```rust
pub struct RadarArrow;
```

Your marker in the middle of the radar, turned to where you face.

```rust
pub struct TacticalPlugin;
```

```rust
pub fn held_gear(content: &Content, player: &Player) -> Option<(f32, bool)>
```

The fuse of the local player's gear, if it is something thrown and held.

```rust
pub struct LootSpin;
```

Turns a loot pickup's model slowly (the pickup itself is placed by the network).

```rust
pub struct Lamp {
    pub on: bool,
}
```

The helmet flashlight: on by default (it only matters in the dark).


## `oz_client::tags`

Name tags: teammates' names float over their heads, and an enemy's name
shows when your crosshair is on them and nothing is in the way.

```rust
pub struct TagsPlugin;
```


## `oz_client::typeface`

The game's own typeface, built in code like everything else.

Each glyph is drawn below as a 7-row pixel grid (`#` = ink). At startup the
grids are turned into a real TrueType font - square pixels merged into
runs, one rectangle contour per run - and swapped in as Bevy's default
font, so every label in every screen uses it without naming it.
Lower-case letters share the capitals: the game speaks in capitals.

```rust
pub fn rows(letter: char) -> Option<&'static [&'static str]>
```

The rows of a letter (`#` is ink), for whoever draws them on pixels of their own.

```rust
pub fn build() -> Vec<u8>
```

A TrueType file for the glyphs above.

```rust
pub struct TypefacePlugin;
```


## `oz_client::ui`

A tiny widget kit: panels, labels and buttons that work the same with a
mouse, a keyboard or a gamepad.

Screens are rebuilt from scratch whenever [`Screen`] changes or
[`UiDirty`] is set, which keeps every screen a plain function of state.
Buttons carry an [`Act`]; activating one (click, Enter, or A) emits an
[`ActEvent`] that the owning module handles.

```rust
pub struct Button;
```

What can be clicked: nothing under it is.

```rust
pub const TEXT: Color = Color::srgb(1.0, 0.92, 0.72);
```

```rust
pub const DIM: Color = Color::srgb(0.56, 0.63, 0.62);
```

```rust
pub const ACCENT: Color = Color::srgb(0.45, 0.88, 0.95);
```

```rust
pub const WARN: Color = Color::srgb(1.0, 0.45, 0.36);
```

```rust
pub const GOOD: Color = Color::srgb(0.55, 1.0, 0.65);
```

```rust
pub enum Screen {
    Main,
    HostSetup,
    Join,
    Settings,
    Display,
    Aim,
    HudOptions,
    Audio,
    Accessibility,
    WeaponHandling,
    /// Key bindings.
    Controls,
    None,
    Pause,
    Station { kind: u16, page: usize },
    Reforge,
    /// Horde: the mod bench (fit and level up mods on the gun in hand).
    ModBench,
    /// Versus class editor.
    Loadout,
    /// Versus pre-match lobby.
    Lobby,
    /// Weapon customisation with a 3D preview.
    Gunsmith { weapon: u8, slot: u8, from: Back },
    /// Every robot pose side by side.
    Lineup,
    /// Typing a chat message (the game keeps running behind it).
    Chat,
    Comms,
    GameOver,
    Theater,
    /// Choosing your name: type it, or pick letters with the pad (see `naming`).
    Name,
}
```

Which full-screen UI is open. `None` means "playing".

```rust
pub enum Back {
    Loadout,
    Station { kind: u16, page: usize },
}
```

Where the gunsmith returns to.

```rust
pub enum Setting {
    Sensitivity,
    AdsSensitivity,
    Fov,
    NetStats,
    InvertY,
    PixelSize,
    Dither,
    Shadows,
    Glow,
    Detail,
    Fullscreen,
    Vsync,
    Volume,
    EffectsVolume,
    AmbienceVolume,
    AnnouncerVolume,
    DynamicRange,
    SoundCaptions,
    Effects,
    CameraShake,
    HeadBob,
    DarkFlashbangs,
    AimAssist,
    AimCurve,
    MoveDeadzone,
    LookDeadzone,
    AimToggle,
    ReloadMode,
    AutoSwap,
    Vibration,
    UiScale,
    HudInset,
    MarkerPalette,
    MinimapSize,
    MinimapZoom,
    MinimapHeading,
    ReducedDebris,
    Crosshair,
}
```

```rust
pub enum Field {
    Address,
}
```

```rust
pub enum Act {
    Go(Screen),
    Back,
    /// Previous / next tab (bumpers, PageUp / PageDown).
    Tab(i32),
    Solo,
    Host,
    Signal(oz_sim::comms::Signal),
    Connect,
    ConnectSpectator,
    Mode(i32),
    Biome(i32),
    /// Weather choice (0 = the map's own).
    Weather(i32),
    /// Versus map layout choice.
    Layout(i32),
    Difficulty(i32),
    TeamSize(i32),
    Set(Setting, i32),
    Edit(Field),
    Quit,
    Leave,
    /// Pause menu: destroy your own robot (stuck in the map).
    SelfDestruct,
    Order(PlayerCommand),
    Place(u16),
    Page(usize),
    Weapon(i32),
    Class(u8, i32),
    Deploy,
    /// Choose which of the five classes to edit (lobby) or spawn with (in a match).
    ClassPick(u8),
    /// Primary, secondary, perk or gear.
    ArmoryTab(u8),
    /// Open the guns of one kind (`GunClass` as a number) for the current gun slot.
    ArmoryKind(u8),
    /// Put this weapon / perk / gear (catalog index) in the current tab's slot.
    ArmoryItem(u8),
    /// Step the attachment in this slot of the current tab's weapon.
    ArmoryPart(u8, i32),
    OpenGunsmith(u8, Back),
    GunSlot(u8),
    Part(u8, u8),
    Lobby(LobbyAction),
    /// Lobby page: 0 the main list, 1 the match settings.
    LobbyPage(u8),
    /// Open the name editor (from the menu, settings or the lobby).
    EditName,
    /// Name editor: add this character / delete the last / keep the name.
    NameKey(char),
    NameDel,
    NameDone,
    /// Join a game found on the local network (index into the finder's list).
    JoinFound(usize),
    FindGames,
    ToggleSpectate,
    /// Wait for a new key for this action (index into `bindings::Action::ALL`).
    Rebind(u8),
    ResetBindings,
    /// Controls screen: switch between keys and gamepad buttons.
    PadPage(bool),
    /// Wait for a new gamepad button for this job (index into `bindings::PAD_ROLES`).
    RebindPad(u8),
    SwapSticks,
    /// Try the host we lost again.
    Reconnect,
    /// Lobby: copy the join code to the clipboard.
    CopyCode,
    /// Join screen: fill the code / address field from the clipboard.
    Paste,
    Theater(crate::theater::TheaterAction),
}
```

Everything a button can do.

```rust
pub struct FocusRequest(pub Option<Act>);
```

Ask for focus to land on the button with this action once it exists (screens use
it to move the cursor between columns, e.g. back to a list with B).

```rust
pub struct GridPos(pub IVec2);
```

Where a button sits on a screen's grid (column, row), for d-pad / arrow navigation.

```rust
pub struct Editing(pub Option<u32>);
```

The value button being edited (its layout order), if any.

```rust
pub struct Focused(pub Option<Act>);
```

The action of the button that currently has focus (hover, keyboard or pad).

```rust
pub struct ActEvent(pub Act);
```

```rust
pub struct Clickable {
    pub act: Act,
    /// Action for the left arrow on a value button. The right arrow and the row use `act`.
    pub left: Option<Act>,
    // and private fields
}
```

```rust
pub struct ScreenRoot;
```

```rust
pub struct UiInteract;
```

Label for the widget kit's focus and activation system; text entry runs before it.

```rust
pub struct UiDirty(pub bool);
```

Set to rebuild the current screen next frame.

```rust
pub struct Focus(pub usize);
```

Index of the focused button, in layout order.

```rust
pub struct Order(u32);
```

Hands out layout order to buttons as a screen is built.

```rust
pub struct UiKitPlugin;
```

```rust
pub fn clear_screen(
    mut commands: Commands,
    dirty: Res<UiDirty>,
    roots: Query<Entity, With<ScreenRoot>>,
)
```

Removes the old screen. Screen builders run right after this when dirty.

```rust
pub fn finish_rebuild(mut dirty: ResMut<UiDirty>)
```

```rust
pub fn root<'a>(commands: &'a mut Commands, dim: f32) -> EntityCommands<'a>
```

Full-screen centred container. `dim` darkens the game behind it.

```rust
pub fn root_left<'a>(commands: &'a mut Commands, dim: f32) -> EntityCommands<'a>
```

Full-screen container with its content on the left, leaving the right for the showroom.

```rust
pub fn panel(width: f32) -> impl Bundle
```

```rust
pub fn row(gap: f32) -> impl Bundle
```

```rust
pub fn column(gap: f32) -> impl Bundle
```

```rust
pub fn label(
    parent: &mut ChildSpawnerCommands,
    text: impl Into<String>,
    size: f32,
    color: Color,
)
```

```rust
pub fn button(
    parent: &mut ChildSpawnerCommands,
    order: &mut Order,
    text: impl Into<String>,
    act: Act,
)
```

A full-width button.

```rust
pub fn stepper(
    parent: &mut ChildSpawnerCommands,
    order: &mut Order,
    text: impl Into<String>,
    left: Act,
    right: Act,
)
```

A value row with separate mouse targets for both arrows and one controller focus stop.

```rust
pub fn sized_button(
    parent: &mut ChildSpawnerCommands,
    order: &mut Order,
    text: impl Into<String>,
    act: Act,
    left: Option<Act>,
    width: Val,
)
```

```rust
pub fn code_button(
    parent: &mut ChildSpawnerCommands,
    order: &mut Order,
    act: Act,
    title: &str,
    code: &str,
    hint: &str,
    hint_color: Color,
    width: Val,
    cell: IVec2,
)
```

A big button holding a code to read out or copy: a small title, the code in large
high-contrast type, and a hint (e.g. "CLICK TO COPY") under it.

```rust
pub struct StepArrow {
    pub forward: bool,
}
```

One of the two arrows on a value button: the mouse clicks `<` to step back and `>` to
step forward (clicking anywhere else on the row steps forward too).

```rust
pub fn chip(
    parent: &mut ChildSpawnerCommands,
    order: &mut Order,
    text: impl Into<String>,
    act: Act,
    selected: bool,
    width: Val,
)
```

A button that keeps its place in the focus order but paints itself as selected.

```rust
pub struct FlatRow;
```

A row of a shop list: no box of its own, just a hairline under it, and the focus
highlight across its whole width. `build` lays out what it shows.

```rust
pub fn list_row(
    parent: &mut ChildSpawnerCommands,
    order: &mut Order,
    act: Act,
    build: impl FnOnce(&mut ChildSpawnerCommands),
)
```

```rust
pub fn flat_button(
    parent: &mut ChildSpawnerCommands,
    order: &mut Order,
    act: Act,
    width: Val,
    build: impl FnOnce(&mut ChildSpawnerCommands),
)
```

A button drawn like a list row (no box until focused), `width` wide.

```rust
pub fn grid_button(
    parent: &mut ChildSpawnerCommands,
    order: &mut Order,
    text: impl Into<String>,
    act: Act,
    left: Option<Act>,
    width: Val,
    col: i32,
    row: i32,
)
```

A button at a place on the screen's grid (`col`, `row`): the d-pad moves along rows and
between them. `left` makes it a value button (A to edit, then left / right).

```rust
pub fn slim(
    parent: &mut ChildSpawnerCommands,
    order: &mut Order,
    text: impl Into<String>,
    act: Act,
    left: Option<Act>,
    selected: bool,
    width: Val,
)
```

A slim button for long lists (the armory): less padding, smaller type.

```rust
pub fn slim_at(
    parent: &mut ChildSpawnerCommands,
    order: &mut Order,
    text: impl Into<String>,
    act: Act,
    left: Option<Act>,
    selected: bool,
    width: Val,
    cell: Option<IVec2>,
)
```

[`slim`] at a place on the screen's grid (`col`, `row`).

```rust
pub fn disabled(parent: &mut ChildSpawnerCommands, text: impl Into<String>, width: Val)
```

A greyed-out row that cannot be focused.


## `oz_client::view`

The first-person view: cameras, the low-resolution render target and the viewmodel.

The 3D world is rendered into a small texture (window size divided by the
`pixel_size` setting) and shown large by [`crate::present`], under the UI. That
is where both the chunky look and most of the frame rate come from: at
pixel size 3 the GPU shades one ninth of the pixels.

```rust
pub const BASE_FOV: f32 = 70.0;
```

```rust
pub struct WorldCamera;
```

The 3D camera rendering the match into the low-resolution target.

```rust
pub struct UiCamera;
```

The UI camera; it also presents the world texture.

```rust
pub struct Flashlight;
```

```rust
pub struct WorldTarget(pub Handle<Image>);
```

```rust
pub struct ViewState {
    pub ads: f32,
    pub recoil: f32,
    pub flash: f32,
    pub bob: f32,
    pub hurt: f32,
    /// Flashbang whiteout, in seconds (above 1 is fully white).
    pub blind: f32,
    pub hit: f32,
    pub kill: bool,
    /// Camera shake energy; explosions, hits and recoil add to it.
    pub shake: f32,
    /// 0 = first person, 1 = over the shoulder (in cover).
    pub third: f32,
    /// Which shoulder the cover camera is over: -1 left, 1 right (eased), and how far
    /// out past a wall's end it leans to see round the corner (0..1).
    pub shoulder: f32,
    pub round: f32,
    /// A quick zoom-in on a kill, decaying from 1.
    pub punch: f32,
    /// The last hit marker was a headshot.
    pub head_hit: bool,
    /// Seconds left of the "limb off" marker flare.
    pub limb_hit: f32,
    /// Where the gun's muzzle is, in camera space (tracers start here).
    pub muzzle: Vec3,
    /// Seconds left of the weapon inspect animation.
    pub inspect: f32,
    /// 0..1: how far the gun is pulled back from a wall right in front of you.
    pub tuck: f32,
    /// 0..1: on a ladder (gun slung, hand-over-hand rhythm).
    pub climb: f32,
    /// Scope overlay strength, 0..1 (0 = none, the HUD draws it).
    pub scoped: f32,
    pub scope_kind: u8,
    pub scope_power: Option<u8>,
    // and private fields
}
```

Transient first-person feel: recoil, aim blend, damage flash.

* `pub fn for_replay(weapon: u8, shots: u32, eye: f32, aiming: bool) -> Self` - A clean slate for looking through someone else's recorded eyes (a kill cam): none of our own sway, recoil, eye height or damage carries over, and their gun and shot count are taken as already seen, so cutting to them is not a weapon swap or a shot.
* `pub fn after_replay(saved: Self) -> Self` - Back to our own view after a replay: as it was, with the gun in the hands rebuilt.

```rust
pub struct FollowPlayer;
```

Label for the first-person camera; the spectator camera runs after it.

```rust
pub struct ViewPlugin;
```

```rust
pub fn target_image(width: u32, height: u32) -> Image
```

A small texture a camera can draw to, shown again with hard-edged pixels.

```rust
pub fn spawn_camera(
    mut commands: Commands,
    target: Res<WorldTarget>,
    sky: Res<Sky>,
    art: Res<Art>,
    settings: Res<Settings>,
    mut view: ResMut<ViewState>,
    mut meshes: ResMut<Assets<Mesh>>,
)
```

Spawned by `scene` once the sky exists.

```rust
pub struct ViewSubject(pub Option<Entity>);
```

Whose eyes the first-person view uses: a spectated player, or (None) the local one.

```rust
pub fn held_weapon(input: &PlayerInput, arsenal: &Arsenal) -> u8
```

The weapon to show in the hands: the one the player asked for if they own it
(instant online), otherwise whatever the host says they hold.

```rust
pub fn eye_relief(model: &BlockModel, sight: &SightLine) -> f32
```

How far ahead of the eye a gun's rear sight (or optic) sits when aimed: as close as
[`EYE_RELIEF`] wants unless some part of it (a stock's comb, a carry handle, a charging
handle) would then come nearer the eye than [`NEAR_CLEAR`] inside the view; then just
far enough out that it does not. A stock passes below and behind the eye; on screen it
must not be cut off by the near plane.

```rust
pub fn ads_pose(sight: &SightLine, relief: f32) -> Transform
```

Where the gun sits fully aimed, in camera space: its sight line (the rear notch and the
front post, or the optic's axis) along the camera's forward axis, so the post's tip, the
dot or the lens centre is on the screen centre and the barrel runs straight away from
the eye, with the rear sight `relief` metres ahead of it (see [`eye_relief`]).


## `oz_client::warmup`

Whether the renderer has everything it needs. Bevy compiles its pipelines on other
threads and draws nothing with one that is not finished, so for the first moments (longer
on a slow machine) the picture is black or has holes in it.

Add [`WarmupPlugin`] and ask [`Warmup::is_done`] before a loading screen goes away, a
picture is taken or a frame is timed.

```rust
pub struct Warmup { /* private fields */ }
```

Shared between the game and the renderer, which runs on its own schedule.

* `pub fn is_done(&self) -> bool` - Everything asked for so far can be drawn.

```rust
pub struct WarmupPlugin;
```


## `oz_client::wreck`

Robots coming apart.

* A limb shot off ([`FxEvent::LimbLost`]) drops from the robot as a loose
  part, with sparks; the robot carries on without it.
* A normal kill knocks the robot over the way the shot pushed it and
  throws one more limb off.
* A headshot kill pops the TV head clean off.
* An explosion kill blows the whole robot into tumbling pieces.

Loose parts are cheap debris: they fly, spin, bounce on the ground and
walls with friction, settle, and are cleared after a while. Everything
grows back on respawn.

```rust
pub const HIDE_HEAD: u8 = 16;
```

```rust
pub const HIDE_ALL: u8 = 32;
```

```rust
pub struct Debris { /* private fields */ }
```

```rust
pub struct WreckPlugin;
```


## `oz_client::zombies_hud`

Horde mode on screen: the husks' shambling rigs, the map's furniture (chalk wall buys,
perk machines, the salvage crate, the reforge, the generator, arc grates, relay beacons,
doors and boards), power-ups,
and the HUD - the round in the corner, everyone's points with +10 popups, perk badges,
what Use would do here, and the down / revive bars.

Everything is read from `MatchState::horde` and the map's `HordeLayout`, so it is the same
on a host and on a client. Use is sent as `PlayerCommand::Mode(act::USE)` on the press and
`act::HOLD` while held.

```rust
pub struct HordeHudPlugin;
```

```rust
pub struct Prompt(pub Option<Interact>);
```

What Use would do right now for the local player (shared by the sender and the HUD).

```rust
pub fn game_over(state: &MatchState) -> (String, String)
```

The game-over summary for the horde: rounds survived, and everyone's kills and points.

