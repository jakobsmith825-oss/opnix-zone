//! A game that runs: its nodes, what is solid, who plays. [`crate::script`] gives it its mind;
//! without scripts it still walks, falls, rolls and notices.
//!
//! One step is a sixtieth of a second, whatever the machine. What happens is put down in
//! [`Stage::events`] for scripts and in [`Stage::cues`] for eyes and ears.

use crate::{
    doc::Shelf,
    edit::Edit,
    kinds::Kind,
    model::Model,
    laid::{self, At, Laid, Light, Nature, Runs},
    land::Relief,
    project::Project,
    scene::{Id, Node, Place, Spot, degrees, spin},
    stride::{Gait, Strider},
    value::{Cell, Value, tidy},
};
use glam::{IVec3, Quat, Vec2, Vec3};
use oz_core::rng::Rng;
use rapier3d::{
    prelude::{
        Collider, ColliderBuilder, ColliderHandle, FixedJointBuilder, GenericJoint, ImpulseJointHandle, PhysicsWorld, Pose, PrismaticJointBuilder, QueryFilter, Ray, RevoluteJointBuilder, RigidBodyBuilder, RigidBodyHandle,
        RigidBodyType, RopeJointBuilder, Rotation, SharedShape, SphericalJointBuilder, SpringJointBuilder, TriMeshFlags, Vector,
    },
};
use serde::{Deserialize, Serialize};
use std::{cell::RefCell, collections::{BTreeMap, BTreeSet, HashMap, VecDeque}, sync::Arc};

/// Seconds one step takes.
pub const DT: f32 = 1.0 / 60.0;
/// Scenes inside scenes inside scenes: no deeper than this.
const DEEPEST: usize = 12;
/// More nodes than this are not made: something puts them in without end.
pub const MOST_NODES: usize = 12_000;
/// A jump asked for this long before landing, or after walking off an edge, still counts.
const FORGIVING: f32 = 0.11;
/// Letting go of the button early makes a jump this much lower.
const CUT: f32 = 0.45;

fn v(a: Vec3) -> Vector {
    Vector::new(a.x, a.y, a.z)
}
fn g(a: Vector) -> Vec3 {
    Vec3::new(a.x, a.y, a.z)
}
fn pose(at: Vec3, turn: Quat) -> Pose {
    Pose::from_parts(v(at), Rotation::from_xyzw(turn.x, turn.y, turn.z, turn.w))
}
fn turn_of(r: &Rotation) -> Quat {
    Quat::from_xyzw(r.x, r.y, r.z, r.w)
}

/// A cell as grids count them, if it is not beyond the end of the world.
pub fn cell_at(at: IVec3) -> Option<At> {
    let [x, y, z] = at.to_array().map(|v| i16::try_from(v).ok());
    Some([x?, y?, z?])
}

/// Puts a number into an ordered list, or takes it out.
fn list(all: &mut Vec<Id>, id: Id, into: bool) {
    match (all.binary_search(&id), into) {
        (Err(i), true) => all.insert(i, id),
        (Ok(i), false) => {
            all.remove(i);
        }
        _ => {}
    }
}

/// What stands on a collider besides the number of its node.
const ONE_WAY: u128 = 1 << 40;
const SCRIPTED: u128 = 1 << 43;
const GHOST: u128 = 1 << 41;
const PLAYERS: u128 = 1 << 42;

/// What somebody's hands do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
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

impl Hands {
    /// The place under the mouse pointer at that height.
    pub fn over(&self, height: f32) -> Option<Vec3> {
        let (from, way) = self.mouse?;
        let far = (height - from.y) / way.y;
        (far.is_finite() && far > 0.0).then(|| (from + way * far).with_y(height))
    }
}

/// Somebody who plays, or a bot.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

impl Person {
    /// Somebody new.
    pub fn new(id: u8, name: &str, color: Vec3) -> Self {
        Self { id, name: name.into(), color, team: 0, node: 0, bot: false, hands: Hands::default(), before: Hands::default(), led: (0, 0.0, 0.0) }
    }
}

/// Something that happened to a node, for its script.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    /// To whom.
    pub to: Id,
    /// Which signal.
    pub name: String,
    /// What is told with it.
    pub args: Vec<Told>,
}

/// What a signal can tell.
#[derive(Clone, Debug, PartialEq)]
pub enum Told {
    /// A node.
    Node(Id),
    /// Somebody who plays.
    Person(u8),
    /// A number, words, a place.
    Value(Value),
}

/// Something to be seen, heard or felt at once, on every machine or on one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cue {
    /// Only for this one; none is for all.
    pub only: Option<u8>,
    /// What.
    pub what: Show,
}

/// What a [`Cue`] can be.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

/// Where a joint holds two bodies: the place in the world as it took hold, and for each body
/// that place and the axle as it sees them, and how it was turned.
#[derive(Clone, Copy, Debug)]
struct Grip {
    at: Vec3,
    a: (Vec3, Vec3, Quat),
    b: (Vec3, Vec3, Quat),
}

/// How a walker is getting on.
#[derive(Clone, Debug, Default)]
pub struct Walk {
    /// Stands on something.
    pub grounded: bool,
    /// Seconds since it last did.
    pub airborne: f32,
    /// Jumps it has made since then.
    pub jumped: u32,
    /// Seconds since a jump was asked for.
    asked: f32,
    /// Rising from a jump whose button is still down.
    rising: bool,
    /// Is in something one swims in.
    pub swims: bool,
    /// Something is in its way.
    blocked: bool,
    /// The way a script wants it to go, at most 1 long.
    pub push: Vec3,
    /// Where it is going by itself.
    pub path: Vec<Vec3>,
    /// The node it stands on.
    on: Id,
    /// Degrees it looks around, turned to smoothly.
    pub facing: f32,
    /// Speed forward, for those that drive.
    roll: f32,
    /// What it touches, and for how many steps more that is remembered.
    touching: HashMap<Id, u8>,
    /// Steps it has stood still.
    still: u8,
}

/// How far a mover is along its path.
#[derive(Clone, Debug, Default)]
struct Trip {
    /// Where it stood at first; its path is counted from there.
    home: Option<Vec3>,
    /// Between which of its places: this one and the next.
    leg: usize,
    /// On the way back.
    back: bool,
    /// How far between them, 0 to 1.
    along: f32,
    /// Seconds it still waits.
    rest: f32,
}

/// Who is where, so that nobody has to ask everybody. Made anew when it is asked for after
/// somebody has moved.
#[derive(Default)]
struct Crowd {
    fresh: bool,
    cells: HashMap<(i32, i32), Vec<(Id, Vec3)>>,
}
/// How wide a cell of the crowd is, in metres.
const CROWD: f32 = 6.0;

/// What of a grid is solid, piece by piece, and what is still to be done about it.
#[derive(Clone, Debug, Default)]
struct Ground {
    /// What each piece was made into.
    hard: BTreeMap<At, Vec<ColliderHandle>>,
    /// Pieces where a cell has changed.
    rough: BTreeSet<At>,
    /// Cells that were or are whole blocks now: those are changed in what is there, for a piece made
    /// anew costs as much as a whole frame has.
    loose: BTreeSet<At>,
    /// Pieces where many have, at once. They are seen to when that is over.
    filled: BTreeSet<At>,
    /// So many steps until then.
    calm: u8,
}
/// So many steps without anything being filled in, and it is over.
const CALM: u8 = 2;

/// Lands that have been made solid lately: what they were made of, and what came of it.
type Lands = std::sync::Mutex<Vec<(Vec<Value>, Vec3, Collider)>>;
/// The ground of a land. It takes long to make, and is the same whenever a scene begins again or
/// is opened anew, so the last few are kept.
fn ground(n: &Node, size: Vec3) -> Option<Collider> {
    static KEPT: Lands = Lands::new(Vec::new());
    const MOST: usize = 4;
    let of: Vec<Value> = ["wide", "high", "apart", "seed", "flat", "road", "road_wide"].map(|p| n.get(p)).into();
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(i) = kept.iter().position(|k| k.0 == of && k.1 == size) {
        // (The one used last is the last to go.)
        let k = kept.remove(i);
        kept.push(k);
        return kept.last().map(|k| k.2.clone());
    }
    let relief = Relief::of(n);
    let points = (0..relief.points * relief.points).map(|i| v(relief.point(i % relief.points, i / relief.points) * size)).collect();
    let made = ColliderBuilder::trimesh_with_flags(points, relief.triangles().collect(), TriMeshFlags::FIX_INTERNAL_EDGES).ok()?.build();
    if kept.len() >= MOST {
        kept.remove(0);
    }
    kept.push((of, size, made.clone()));
    Some(made)
}

/// A node that is in play.
#[derive(Clone, Debug)]
pub struct Live {
    /// What it is.
    pub node: Node,
    /// What stands in it.
    pub kids: Vec<Id>,
    /// Where it is in the world.
    pub spot: Spot,
    /// The place `spot` was worked out from.
    placed: Option<Place>,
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
    trip: Trip,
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
    ground: Ground,
    /// Goes up when what it looks like has to be made anew.
    pub look: u32,
    inside: Vec<Id>,
    body: Option<RigidBodyHandle>,
    /// With what it holds things together, and the body it is nailed to if that is the world.
    joint: Option<(ImpulseJointHandle, Option<RigidBodyHandle>)>,
    /// Where it took hold of them. It holds there again when it has to be made anew.
    grip: Option<Grip>,
    shape: Option<SharedShape>,
    spawned: Vec<Id>,
    stale: bool,
}

/// How something came to an end.
#[derive(Clone, Debug, PartialEq)]
pub struct End {
    /// Whether it was won.
    pub won: bool,
    /// Words about it.
    pub words: String,
}

/// A game that runs.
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
    next: Id,
    world: PhysicsWorld,
    /// The nodes of each kind, in order.
    kinds: Vec<Vec<Id>>,
    /// And of each group.
    groups: HashMap<String, Vec<Id>>,
    /// Those of a group that neither walk nor fall: a lever, a door. The crowd does not know them.
    still: HashMap<String, Vec<Id>>,
    crowd: RefCell<Crowd>,
    steps: u32,
    /// Kept for its room.
    todo: Vec<(Id, Spot)>,
}

impl Stage {
    /// An empty one for a project; [`Stage::open`] puts a scene on it.
    pub fn new(project: Arc<Project>, seed: u64) -> Self {
        Self {
            project, scene: String::new(), lives: BTreeMap::new(), top: 0, time: 0.0, opened: 0, pace: 1.0, people: Vec::new(), events: VecDeque::new(), cues: Vec::new(), go_to: None, ended: None, dice: Rng::new(seed),
            waiting: false, mirror: false, me: 0, built: 1, gravity: 22.0, flat: false, floor: -30.0, next: 1, world: PhysicsWorld::new(),
            kinds: vec![Vec::new(); Kind::ALL.len()], groups: HashMap::new(), still: HashMap::new(), crowd: RefCell::default(), steps: 0, todo: Vec::new(),
        }
    }

    /// Clears the stage and puts a scene on it; players come in at its starts. Gives the new nodes.
    pub fn open(&mut self, scene: &str) -> Vec<Id> {
        // (Counted from 1 each time: a guest who opens the same scene has the same numbers.)
        self.next = 1;
        self.opened += 1;
        self.lives.clear();
        self.kinds.iter_mut().for_each(Vec::clear);
        self.groups.clear();
        self.still.clear();
        self.crowd.get_mut().fresh = false;
        self.world = PhysicsWorld::new();
        self.events.clear();
        // (What was laid was laid on the grids of the scene before.)
        self.cues.retain(|c| !matches!(c.what, Show::Lay(..) | Show::Pieces(..)));
        (self.time, self.pace, self.waiting, self.scene, self.go_to, self.ended) = (0.0, 1.0, false, scene.into(), None, None);
        self.top = self.grow(scene, Place::default(), 0, None, 0).unwrap_or(0);
        self.built = self.next;
        self.weather(true);
        if !self.mirror {
            for i in 0..self.people.len() {
                self.people[i].node = 0;
                self.bring(self.people[i].id);
            }
        }
        self.settle(self.top, Spot::default());
        self.lives.keys().copied().collect()
    }

    /// Takes over what the sky says of the world.
    fn weather(&mut self, opened: bool) {
        if let Some(sky) = self.lives.values().find(|l| l.node.kind == Kind::Sky) {
            (self.gravity, self.flat, self.floor) = (sky.node.number("gravity"), sky.node.on("flat"), sky.node.number("floor"));
            let (song, heat) = (sky.node.text("song"), sky.node.number("heat"));
            // (Only as it opens: a sun that goes down does not bring back a song a script has changed.)
            if opened && !self.mirror {
                self.tell(None, Show::Heat(heat));
                self.tell(None, Show::Song(song));
            }
        } else {
            (self.gravity, self.flat, self.floor) = (22.0, false, -30.0);
        }
        self.world.gravity = v(Vec3::NEG_Y * self.gravity);
    }

    /// Something to see, hear or feel.
    pub fn tell(&mut self, only: Option<u8>, what: Show) {
        if self.cues.len() < 400 {
            self.cues.push(Cue { only, what });
        }
    }
    /// It is over. Only the first time counts.
    pub fn finish(&mut self, won: bool, words: String) {
        if self.ended.is_none() {
            self.ended = Some(End { won, words: words.clone() });
            // (However much is to be seen in this step, this is not left out.)
            self.cues.push(Cue { only: None, what: Show::End(won, words) });
        }
    }
    /// Something happened to a node.
    pub fn signal(&mut self, to: Id, name: &str, args: Vec<Told>) {
        if self.events.len() < 20_000 {
            self.events.push_back(Event { to, name: name.into(), args });
        }
    }

    // ---- Nodes ------------------------------------------------------------------------------

    /// Puts in a scene: all of its nodes, in `parent`. Gives the one on top.
    pub fn grow(&mut self, scene: &str, place: Place, parent: Id, owner: Option<u8>, deep: usize) -> Option<Id> {
        let project = self.project.clone();
        let made = project.scenes.get(scene)?;
        if deep > DEEPEST || self.lives.len() + made.nodes.len() > MOST_NODES {
            return None;
        }
        let top = made.top()?;
        let mut node = project.made(scene, top.id)?.into_owned();
        node.place = Place { at: place.at + place.spin() * (place.size * node.place.at), turn: degrees(place.spin() * node.place.spin()), size: place.size * node.place.size };
        let id = self.plant(node, parent, (scene.into(), top.id), owner);
        if top.kind == Kind::Scene {
            self.furnish(top.word("scene"), id, owner, deep + 1);
        }
        self.furnish(scene, id, owner, deep);
        Some(id)
    }
    /// Whoever makes a game sees who will play: what each `Start` brings in stands there already. Only
    /// for looking at; a game that runs brings its players in by itself.
    pub fn show_players(&mut self) {
        let home = self.scene.clone();
        for start in self.all_of(&[Kind::Start]) {
            let scene = self.lives[&start].node.text("scene");
            let Some(top) = self.grow(&scene, Place::default(), start, None, 0) else { continue };
            let all = self.branch(top);
            // (A scene that would stand in itself is not shown twice.)
            if all.iter().any(|id| *self.lives[id].from.0 == *home) {
                self.remove(top);
                continue;
            }
            // What only the player sees and hears is not part of the place.
            for id in all {
                if self.lives.get(&id).is_some_and(|l| l.node.kind.flat() || matches!(l.node.kind, Kind::Camera | Kind::Sound | Kind::Timer | Kind::Sky)) {
                    self.remove(id);
                }
            }
        }
    }
    /// Everything in a scene but what stands on top, which is there already.
    fn furnish(&mut self, scene: &str, top: Id, owner: Option<u8>, deep: usize) {
        let project = self.project.clone();
        let Some(made) = project.scenes.get(scene) else { return };
        if deep > DEEPEST || self.lives.len() + made.nodes.len() > MOST_NODES {
            return;
        }
        let from: Arc<str> = scene.into();
        let mut known: HashMap<Id, Id> = HashMap::new();
        for (i, n) in made.nodes.iter().enumerate() {
            if i == 0 {
                known.insert(n.id, top);
                continue;
            }
            let (Some(inside), Some(node)) = (known.get(&n.parent).copied(), project.made(scene, n.id)) else { continue };
            let id = self.plant(node.into_owned(), inside, (from.clone(), n.id), owner);
            known.insert(n.id, id);
            if n.kind == Kind::Scene && n.word("scene") != scene {
                self.furnish(n.word("scene"), id, owner, deep + 1);
            }
        }
    }

    /// Puts in one node.
    pub fn plant(&mut self, node: Node, parent: Id, from: (Arc<str>, Id), owner: Option<u8>) -> Id {
        let id = self.next;
        self.next += 1;
        self.plant_as(id, node, parent, from, owner);
        id
    }

    /// The same with a number somebody else gave it.
    pub fn plant_as(&mut self, id: Id, mut node: Node, parent: Id, from: (Arc<str>, Id), owner: Option<u8>) {
        self.next = self.next.max(id + 1);
        (node.id, node.parent) = (id, parent);
        let on = self.lives.get(&parent).map_or(Spot::default(), |p| p.spot);
        let spot = node.place.upon(&on);
        let laid: Option<Laid> = (node.kind == Kind::Grid).then(|| node.get("cells").cells().iter().map(|c| (c.at, (c.tile, c.turn))).collect());
        let base = laid.clone().unwrap_or_default();
        let walk = Walk { facing: degrees(spot.turn).y, asked: 9.0, airborne: 0.0, ..Walk::default() };
        if let Some(p) = self.lives.get_mut(&parent) {
            p.kids.push(id);
        }
        list(&mut self.kinds[node.kind as usize], id, true);
        for g in &node.groups {
            list(self.groups.entry(g.clone()).or_default(), id, true);
            if !matches!(node.kind, Kind::Walker | Kind::Body) {
                list(self.still.entry(g.clone()).or_default(), id, true);
            }
        }
        self.crowd.get_mut().fresh = false;
        self.lives.insert(id, Live {
            node, kids: Vec::new(), spot, placed: None, was: spot, from, owner, velocity: Vec3::ZERO, clock: 0.0, walk, count: 0.0, trip: Trip::default(), acting: Default::default(), shown: None, laid, light: None, marks: BTreeMap::new(), natures: Arc::new([]), base, ground: Ground::default(), look: 0, inside: Vec::new(), body: None, joint: None, grip: None, shape: None,
            spawned: Vec::new(), stale: true,
        });
    }

    /// Takes a node away, with everything in it.
    pub fn remove(&mut self, id: Id) {
        let Some(parent) = self.lives.get(&id).map(|l| l.node.parent) else { return };
        if let Some(p) = self.lives.get_mut(&parent) {
            p.kids.retain(|k| *k != id);
        }
        for gone in self.branch(id) {
            if let Some(l) = self.lives.remove(&gone) {
                list(&mut self.kinds[l.node.kind as usize], gone, false);
                for g in &l.node.groups {
                    for all in [self.groups.get_mut(g), self.still.get_mut(g)].into_iter().flatten() {
                        list(all, gone, false);
                    }
                }
                self.crowd.get_mut().fresh = false;
                if let Some(b) = l.body {
                    self.world.remove_body(b);
                }
                self.untie(l.joint);
            }
            for p in self.people.iter_mut().filter(|p| p.node == gone) {
                p.node = 0;
            }
        }
    }

    /// A node and everything in it.
    pub fn branch(&self, id: Id) -> Vec<Id> {
        let mut out = vec![id];
        let mut i = 0;
        while i < out.len() {
            if let Some(l) = self.lives.get(&out[i]) {
                out.extend(&l.kids);
            }
            i += 1;
        }
        out
    }

    /// The first of that name in a node, those nearest first; 0 looks everywhere.
    pub fn find(&self, inside: Id, name: &str) -> Option<Id> {
        let top = if inside == 0 { self.top } else { inside };
        self.branch(top).into_iter().skip((inside != 0) as usize).find(|id| self.lives.get(id).is_some_and(|l| l.node.name == name))
    }
    /// The one of that name nearest to a node in the tree: beside it, then further up.
    pub fn near(&self, id: Id, name: &str) -> Option<Id> {
        let mut at = id;
        while at != 0 {
            if let Some(found) = self.find(at, name) {
                return Some(found);
            }
            at = self.lives.get(&at)?.node.parent;
        }
        None
    }
    /// All of a group.
    pub fn group(&self, group: &str) -> Vec<Id> {
        self.groups.get(group).cloned().unwrap_or_default()
    }
    /// Puts a node into a group, or takes it out.
    pub fn enlist(&mut self, id: Id, group: &str, into: bool) {
        let Some(l) = self.lives.get_mut(&id) else { return };
        l.node.groups.retain(|g| g != group);
        if into {
            l.node.groups.push(group.into());
        }
        let moves = matches!(l.node.kind, Kind::Walker | Kind::Body);
        list(self.groups.entry(group.into()).or_default(), id, into);
        if !moves {
            list(self.still.entry(group.into()).or_default(), id, into);
        }
    }
    /// All nodes of a kind, the oldest first.
    pub fn of(&self, kind: Kind) -> &[Id] {
        &self.kinds[kind as usize]
    }
    /// All nodes of some kinds.
    fn all_of(&self, kinds: &[Kind]) -> Vec<Id> {
        kinds.iter().flat_map(|k| self.of(*k)).copied().collect()
    }
    /// Somebody who plays.
    pub fn person(&self, id: u8) -> Option<&Person> {
        self.people.iter().find(|p| p.id == id)
    }
    /// The same, to be changed.
    pub fn person_mut(&mut self, id: u8) -> Option<&mut Person> {
        self.people.iter_mut().find(|p| p.id == id)
    }
    /// The button of that name.
    pub fn action(&self, name: &str) -> Option<usize> {
        self.project.about.actions.iter().position(|a| a.id == name)
    }
    /// Is a button of theirs down; has it just been pressed?
    pub fn button(&self, person: u8, name: &str) -> (bool, bool, bool) {
        let (Some(p), Some(i)) = (self.person(person), self.action(name)) else { return (false, false, false) };
        let held = |h: &Hands| h.held >> i & 1 == 1;
        (held(&p.hands), p.hands.taps[i] != p.before.taps[i], !held(&p.hands) && held(&p.before))
    }

    /// Puts a node somewhere else in the world, at once.
    pub fn put(&mut self, id: Id, at: Option<Vec3>, turn: Option<Quat>) {
        let Some(l) = self.lives.get(&id) else { return };
        let on = self.lives.get(&l.node.parent).map_or(Spot::default(), |p| p.spot);
        let mut place = l.node.place;
        if let Some(at) = at.filter(|a| a.is_finite()) {
            place.at = on.inward(at);
        }
        if let Some(turn) = turn.filter(|t| t.is_finite()) {
            place.turn = degrees(on.turn.inverse() * turn);
        }
        self.place(id, place);
    }

    /// Puts a node somewhere else, seen from what it stands in.
    pub fn place(&mut self, id: Id, place: Place) {
        let Some(l) = self.lives.get_mut(&id) else { return };
        if !(place.at.is_finite() && place.turn.is_finite() && place.size.is_finite()) || l.node.place == place {
            return;
        }
        let (resized, turned) = (l.node.place.size != place.size, l.node.place.turn != place.turn);
        l.node.place = place;
        if turned {
            l.walk.facing = place.turn.y;
        }
        let parent = l.node.parent;
        let on = self.lives.get(&parent).map_or(Spot::default(), |p| p.spot);
        let mut todo = std::mem::take(&mut self.todo);
        todo.push((id, on));
        while let Some((id, on)) = todo.pop() {
            let Some(l) = self.lives.get_mut(&id) else { continue };
            l.spot = l.node.place.upon(&on);
            l.placed = Some(l.node.place);
            l.stale |= resized;
            l.walk.still = 0;
            if matches!(l.node.kind, Kind::Walker | Kind::Body) {
                self.crowd.get_mut().fresh = false;
            }
            if let Some(b) = l.body.and_then(|b| self.world.bodies.get_mut(b)) {
                b.set_position(pose(l.spot.at, l.spot.turn), true);
            }
            let spot = l.spot;
            todo.extend(l.kids.iter().map(|k| (*k, spot)));
        }
        self.todo = todo;
    }

    /// Changes a property. False if there is none like that.
    pub fn set(&mut self, id: Id, name: &str, value: Value) -> bool {
        let Some(l) = self.lives.get_mut(&id) else { return false };
        let was = l.node.props.get(name).cloned();
        if !l.node.set(name, value) {
            return false;
        }
        if l.node.props.get(name) == was.as_ref() {
            return true;
        }
        match (l.node.kind, name) {
            (_, "clip") => l.clock = 0.0,
            (Kind::Timer | Kind::Spawner | Kind::Mover, _) if name == "on" => l.clock = 0.0,
            (Kind::Sky, _) => {
                l.look += 1;
                self.weather(false);
                let told = self.lives.get(&id).and_then(|l| match name {
                    "song" => Some(Show::Song(l.node.text("song"))),
                    "heat" => Some(Show::Heat(l.node.number("heat"))),
                    _ => None,
                });
                if let Some(told) = told.filter(|_| !self.mirror) {
                    self.tell(None, told);
                }
            }
            (Kind::Choices, "open") => {}
            (k, "shape" | "size" | "model" | "grip" | "bounce" | "mass" | "drag" | "turn_drag" | "weight" | "upright" | "quick" | "one_way" | "tall" | "wide" | "ghost") if k.solid() || k == Kind::Walker || k == Kind::Zone => l.stale = true,
            (Kind::Grid | Kind::Land, _) => {
                if name == "cells" {
                    l.laid = Some(l.node.get("cells").cells().iter().map(|c| (c.at, (c.tile, c.turn))).collect());
                    l.marks.values_mut().for_each(|m| *m += 1);
                }
                l.look += 1;
                // (How it looks is no reason to make it solid anew.)
                l.stale |= !matches!(name, "color" | "far" | "lit");
                if name == "lit" && !l.stale {
                    self.brighten(id);
                }
            }
            (Kind::Joint, _) => {
                let tied = l.joint.take();
                // (Another motor or length is no reason to take hold somewhere else.)
                if matches!(name, "a" | "b" | "axis") {
                    l.grip = None;
                }
                self.untie(tied);
            }
            _ => {}
        }
        true
    }

    /// Lays a cell of a grid, or takes it. `None` takes.
    pub fn lay(&mut self, id: Id, at: IVec3, tile: Option<(u8, u8)>) {
        let project = self.project.clone();
        let Some(l) = self.lives.get_mut(&id) else { return };
        let Some(laid) = &mut l.laid else { return };
        let Some(at) = cell_at(at) else { return };
        let was = laid.set(at, tile);
        if was != tile {
            l.look += 1;
            if !l.stale {
                let set = project.tiles_of(l.node.word("tiles"));
                let whole = |c: Option<(u8, u8)>| c.and_then(|c| set.tiles.get(c.0 as usize)).is_none_or(|t| !t.solid || t.form == crate::assets::Lay::Full);
                if whole(was) && whole(tile) { l.ground.loose.insert(at) } else { l.ground.rough.insert(laid::piece(at)) };
            }
            for p in laid::touched(at) {
                *l.marks.entry(p).or_default() += 1;
            }
            // (While much is being filled in, the light is worked out at the end of it.)
            if let Some(light) = l.light.as_mut().filter(|_| l.ground.calm == 0) {
                let (natures, mut seen) = (l.natures.clone(), BTreeSet::new());
                for at in light.mend(laid, &natures, at) {
                    seen.extend(laid::touched(at));
                }
                for p in seen {
                    *l.marks.entry(p).or_default() += 1;
                }
            }
            let (t, turn) = tile.unwrap_or((0, 0));
            let cell = (Cell { at, tile: t, turn }, tile.is_some());
            // (Every one of them counts for those who play along, so none is left out for being many.)
            match self.cues.last_mut() {
                Some(Cue { what: Show::Lay(grid, cells), .. }) if *grid == id => cells.push(cell),
                _ => self.cues.push(Cue { only: None, what: Show::Lay(id, vec![cell]) }),
            }
        }
    }

    /// Lays all cells between two corners, both included, or takes them with `None`; `only` those
    /// that `pick` says, which is asked with the cell and what is in it. Gives how many are
    /// different now. What is filled in like this is solid and lit when no more has come for a moment.
    pub fn fill_cells(&mut self, id: Id, a: IVec3, b: IVec3, tile: Option<(u8, u8)>, pick: impl Fn(IVec3, Option<(u8, u8)>) -> bool) -> usize {
        let Some(l) = self.lives.get_mut(&id) else { return 0 };
        let Some(laid) = &mut l.laid else { return 0 };
        let ends = |v: IVec3| v.clamp(IVec3::splat(i16::MIN as i32), IVec3::splat(i16::MAX as i32));
        let (lo, hi) = (ends(a.min(b)), ends(a.max(b)));
        let mut many = 0;
        for y in lo.y..=hi.y {
            for z in lo.z..=hi.z {
                for x in lo.x..=hi.x {
                    let at = [x as i16, y as i16, z as i16];
                    let there = laid.get(at);
                    if there != tile && pick(IVec3::new(x, y, z), there) {
                        laid.set(at, tile);
                        l.ground.filled.insert(laid::piece(at));
                        many += 1;
                    }
                }
            }
        }
        if many > 0 {
            l.ground.calm = CALM;
        }
        many
    }
    /// Puts whole pieces of a grid in place of what is there.
    pub fn replace(&mut self, id: Id, pieces: Vec<(At, Runs)>) {
        let Some(l) = self.lives.get_mut(&id) else { return };
        let Some(laid) = &mut l.laid else { return };
        for (at, runs) in pieces {
            laid.unpack(at, &runs);
            l.ground.filled.insert(at);
            l.ground.calm = CALM;
        }
    }
    /// Sees to grids where much was filled in, once it is over or at once with `now`.
    pub(crate) fn finish_filling(&mut self, now: bool) {
        for id in self.of(Kind::Grid).to_vec() {
            let Some(l) = self.lives.get_mut(&id).filter(|l| l.ground.calm > 0) else { continue };
            l.ground.calm = if now { 0 } else { l.ground.calm - 1 };
            if l.ground.calm > 0 {
                continue;
            }
            let filled = std::mem::take(&mut l.ground.filled);
            l.look += 1;
            for p in &filled {
                *l.marks.entry(*p).or_default() += 1;
            }
            let Some(laid) = &l.laid else { continue };
            let pieces = filled.iter().map(|p| (*p, laid.pack(*p))).collect();
            l.ground.rough.extend(filled);
            self.brighten(id);
            // (Not left out for being many: those who play along need every one.)
            self.cues.push(Cue { only: None, what: Show::Pieces(id, pieces) });
        }
    }
    /// The last number a node of the scene itself has: what came later was put in while it ran.
    pub(crate) fn built(&self) -> Id {
        self.built - 1
    }
    /// A grid is like this now, and lit like this if somebody has worked it out already.
    pub(crate) fn relay(&mut self, id: Id, laid: Laid, light: Option<Light>) {
        let project = self.project.clone();
        let Some(l) = self.lives.get_mut(&id).filter(|l| l.laid.is_some()) else { return };
        l.ground.rough.extend(l.laid.iter().flat_map(Laid::pieces).chain(laid.pieces()));
        (l.laid, l.look) = (Some(laid), l.look + 1);
        l.natures = laid::natures(project.tiles_of(l.node.word("tiles")), |s| project.sprites.get(s));
        match light {
            Some(light) => {
                l.light = Some(light);
                l.marks.values_mut().for_each(|m| *m += 1);
            }
            None => self.brighten(id),
        }
    }
    /// Works out the light of a grid anew, if it has any.
    fn brighten(&mut self, id: Id) {
        let project = self.project.clone();
        let Some(l) = self.lives.get_mut(&id) else { return };
        let Some(laid) = &l.laid else { return };
        l.natures = laid::natures(project.tiles_of(l.node.word("tiles")), |s| project.sprites.get(s));
        l.light = l.node.on("lit").then(|| Light::of(laid, &l.natures));
        // Everything may look different now, and what it has beside it too.
        let around: BTreeSet<At> = laid.pieces().flat_map(|p| [[0; 3], [1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]].map(|d| std::array::from_fn(|i| p[i].saturating_add(d[i])))).collect();
        for p in around {
            *l.marks.entry(p).or_default() += 1;
        }
    }
    /// The first cell a line meets that is laid and not water: the cell, the one before it, and how
    /// far that is in metres.
    pub fn cell_ray(&self, id: Id, from: Vec3, way: Vec3, far: f32) -> Option<(IVec3, IVec3, f32)> {
        let l = self.lives.get(&id)?;
        let (laid, cell) = (l.laid.as_ref()?, l.node.number("cell"));
        let start = l.spot.inward(from) / cell;
        let way = (l.spot.inward(from + way.normalize_or_zero()) / cell - start).normalize_or_zero();
        if way == Vec3::ZERO || !start.is_finite() || !far.is_finite() {
            return None;
        }
        let far = far / (cell * l.spot.size.max_element());
        let mut at = start.floor().as_ivec3();
        let mut before = at;
        let by = way.signum().as_ivec3();
        // How far it is to the next side each way, and from one to the one after.
        let gap = way.abs().max(Vec3::splat(1e-6)).recip();
        let mut next = (Vec3::select(way.cmpgt(Vec3::ZERO), start.floor() + 1.0 - start, start - start.floor())) * gap;
        let mut gone = 0.0;
        while gone <= far {
            let there = cell_at(at).and_then(|c| laid.get(c)).filter(|c| !l.natures.get(c.0 as usize).is_some_and(|n| n.wet));
            if there.is_some() {
                return Some((at, before, gone * cell * l.spot.size.max_element()));
            }
            before = at;
            let i = if next.x <= next.y && next.x <= next.z { 0 } else if next.y <= next.z { 1 } else { 2 };
            gone = next[i];
            at[i] += by[i];
            next[i] += gap[i];
        }
        None
    }

    /// Whether that place is in something one swims in.
    pub fn wet(&self, at: Vec3) -> bool {
        self.of(Kind::Grid).iter().filter_map(|id| self.lives.get(id)).any(|l| {
            l.natures.iter().any(|n| n.wet) && cell_at((l.spot.inward(at) / l.node.number("cell")).floor().as_ivec3()).and_then(|c| l.laid.as_ref()?.get(c)).and_then(|c| l.natures.get(c.0 as usize)).is_some_and(|n| n.wet)
        })
    }

    /// Works out where a branch is in the world.
    pub fn settle(&mut self, id: Id, on: Spot) {
        let mut todo = vec![(id, on)];
        while let Some((id, on)) = todo.pop() {
            let Some(l) = self.lives.get_mut(&id) else { continue };
            l.spot = l.node.place.upon(&on);
            l.placed = Some(l.node.place);
            let spot = l.spot;
            todo.extend(l.kids.iter().map(|k| (*k, spot)));
        }
    }

    /// Works out where everything is that has moved, or stands in something that has.
    fn settle_all(&mut self) {
        // (Who holds others has a smaller number than they do, so one way through is enough.)
        let mut holders: Vec<(Id, Spot, bool)> = Vec::new();
        for (id, l) in &mut self.lives {
            let (on, moved) = holders.binary_search_by_key(&l.node.parent, |h| h.0).map_or((None, false), |i| (Some(i), holders[i].2));
            let moved = moved || l.placed != Some(l.node.place);
            if moved {
                l.spot = l.node.place.upon(&on.map_or(Spot::default(), |i| holders[i].1));
                l.placed = Some(l.node.place);
            }
            if !l.kids.is_empty() {
                holders.push((*id, l.spot, moved));
            }
        }
    }

    // ---- Players ----------------------------------------------------------------------------

    /// Puts a player into the world at a start, or back there. Gives the node.
    pub fn bring(&mut self, person: u8) -> Option<Id> {
        let p = self.person(person)?;
        let (team, old) = (p.team as f32, p.node);
        let starts: Vec<Id> = self.lives.iter().filter(|(_, l)| l.node.kind == Kind::Start && [0.0, team].contains(&l.node.number("team"))).map(|(id, _)| *id).collect();
        // (By how many are there, not by their number: those of bots begin far up.)
        let turn = self.people.iter().filter(|p| p.id < person).count();
        let start = *starts.get(turn % starts.len().max(1))?;
        let l = &self.lives[&start];
        let (scene, spot, apart) = (l.node.text("scene"), l.spot, l.node.number("apart"));
        // Beside one another: 0, 1, -1, 2, -2...
        let n = (turn / starts.len()) as f32;
        let side = if n % 2.0 == 1.0 { (n + 1.0) * 0.5 } else { -n * 0.5 };
        let at = spot.at + spot.turn * Vec3::X * side * apart;
        if self.lives.contains_key(&old) {
            self.put(old, Some(at), Some(spot.turn));
            if let Some(l) = self.lives.get_mut(&old) {
                (l.velocity, l.walk.airborne, l.walk.on) = (Vec3::ZERO, 0.0, 0);
                l.was = l.spot;
            }
            return Some(old);
        }
        let id = self.grow(&scene, Place { at, turn: degrees(spot.turn), size: Vec3::ONE }, self.top, Some(person), 0)?;
        if let Some(l) = self.lives.get_mut(&id) {
            l.was = l.spot;
        }
        self.person_mut(person)?.node = id;
        Some(id)
    }
    /// Somebody comes in while it runs, or is there from the start.
    pub fn join(&mut self, person: Person) -> Option<Id> {
        let id = person.id;
        self.people.retain(|p| p.id != id);
        self.people.push(person);
        self.people.sort_by_key(|p| p.id);
        if self.top != 0 && !self.mirror { self.bring(id) } else { None }
    }
    /// Somebody goes.
    pub fn leave(&mut self, person: u8) {
        if let Some(node) = self.person(person).map(|p| p.node) {
            self.remove(node);
        }
        self.people.retain(|p| p.id != person);
    }

    // ---- What is solid ----------------------------------------------------------------------

    /// The form of something solid, and where its middle is seen from the node.
    fn form(&self, node: &Node, size: Vec3) -> Option<(SharedShape, Vec3)> {
        let whole = (node.vec("size") * size).abs().max(Vec3::splat(0.01));
        let half = whole * 0.5;
        Some(match node.text("shape").as_str() {
            "ball" => (SharedShape::ball(whole.max_element() * 0.5), Vec3::ZERO),
            "can" => (SharedShape::cylinder(half.y, half.x.max(half.z)), Vec3::ZERO),
            "capsule" => {
                let r = half.x.max(half.z);
                (SharedShape::capsule_y((half.y - r).max(0.01), r), Vec3::ZERO)
            }
            "ramp" => {
                let h = half;
                let corners = [[-h.x, -h.y, -h.z], [h.x, -h.y, -h.z], [-h.x, -h.y, h.z], [h.x, -h.y, h.z], [-h.x, h.y, -h.z], [h.x, h.y, -h.z]].map(|c| v(c.into()));
                (SharedShape::convex_hull(&corners)?, Vec3::ZERO)
            }
            "model" => {
                let (lo, hi) = self.project.models.get(&node.text("model"))?.bounds();
                let half = ((hi - lo) * size * 0.5).abs().max(Vec3::splat(0.01));
                (SharedShape::cuboid(half.x, half.y, half.z), (hi + lo) * 0.5 * size)
            }
            _ => (SharedShape::cuboid(half.x, half.y, half.z), Vec3::ZERO),
        })
    }

    /// Everything solid in a piece of a grid.
    fn tiles(&self, l: &Live, piece: At) -> Vec<Collider> {
        let (set, size) = (self.project.tiles_of(l.node.word("tiles")), l.node.number("cell") * l.spot.size);
        let laid = l.laid.iter().flat_map(|laid| laid.of(piece));
        let middle = |at: &[i16; 3]| (Vec3::new(at[0] as f32, at[1] as f32, at[2] as f32) + 0.5) * size;
        let (mut full, mut out) = (Vec::new(), Vec::new());
        for (at, (tile, turn)) in laid {
            let Some(t) = set.tiles.get(tile as usize).filter(|t| t.solid) else { continue };
            let quarter = Quat::from_rotation_y(turn as f32 * std::f32::consts::FRAC_PI_2);
            match t.form {
                crate::assets::Lay::Full => full.push(rapier3d::math::IVector::new(at[0] as i32, at[1] as i32, at[2] as i32)),
                crate::assets::Lay::Ramp => {
                    let h = size * 0.5;
                    let corners = [[-h.x, -h.y, -h.z], [h.x, -h.y, -h.z], [-h.x, -h.y, h.z], [h.x, -h.y, h.z], [-h.x, h.y, -h.z], [h.x, h.y, -h.z]].map(|c| v(c.into()));
                    out.extend(ColliderBuilder::convex_hull(&corners).map(|c| c.position(pose(middle(&at), quarter)).build()));
                }
                form => {
                    let (mid, fills) = form.fills();
                    let h = fills * size * 0.5;
                    out.push(ColliderBuilder::cuboid(h.x, h.y, h.z).position(pose(middle(&at) + quarter * (mid * size), quarter)).build());
                }
            }
        }
        if !full.is_empty() {
            out.push(ColliderBuilder::voxels(v(size), &full).build());
        }
        out
    }

    /// Makes the pieces of a grid solid anew where something has changed.
    fn mend(&mut self, id: Id) {
        let Some(l) = self.lives.get_mut(&id) else { return };
        let (mut rough, Some(body)) = (std::mem::take(&mut l.ground.rough), l.body) else { return };
        for at in std::mem::take(&mut l.ground.loose) {
            let piece = laid::piece(at);
            if rough.contains(&piece) {
                continue;
            }
            let there = l.laid.as_ref().and_then(|laid| laid.get(at)).and_then(|c| self.project.tiles_of(l.node.word("tiles")).tiles.get(c.0 as usize)).is_some_and(|t| t.solid) && !l.node.on("ghost");
            let hard = l.ground.hard.get(&piece).into_iter().flatten().copied().find(|c| self.world.colliders.get(*c).is_some_and(|c| c.shape().as_voxels().is_some()));
            match hard.and_then(|c| self.world.colliders.get_mut(c)?.shape_mut().as_voxels_mut()) {
                Some(cells) => { cells.set_voxel(rapier3d::math::IVector::new(at[0] as i32, at[1] as i32, at[2] as i32), there); }
                None if there => { rough.insert(piece); }
                None => {}
            }
        }
        for piece in rough {
            let l = &self.lives[&id];
            let parts = if l.node.on("ghost") { Vec::new() } else { self.tiles(l, piece) };
            let old = self.lives.get_mut(&id).and_then(|l| l.ground.hard.remove(&piece));
            for c in old.into_iter().flatten() {
                self.world.remove_collider(c);
            }
            let new: Vec<ColliderHandle> = parts.into_iter().map(|mut c| {
                c.user_data = id as u128;
                // (It never moves. With a weight, the whole world would be weighed anew for every cell.)
                c.set_density(0.0);
                self.world.insert_collider(c, Some(body))
            }).collect();
            if let Some(l) = self.lives.get_mut(&id).filter(|_| !new.is_empty()) {
                l.ground.hard.insert(piece, new);
            }
        }
    }

    /// Makes what is solid about a node anew.
    fn harden(&mut self, id: Id) {
        let Some(l) = self.lives.get_mut(&id) else { return };
        l.stale = false;
        let (old, kind) = (l.body.take(), l.node.kind);
        let was = old.and_then(|b| self.world.remove_body(b));
        let l = &self.lives[&id];
        let (n, spot) = (&l.node, l.spot);
        let mut mark = id as u128;
        let mut shape = None;
        let mut parts: Vec<Collider> = Vec::new();
        let builder = match kind {
            Kind::Solid | Kind::Mover | Kind::Body => {
                let Some((mut form, mid)) = self.form(n, spot.size) else { return };
                // On a grid rapier 0.36 forgets which contacts of a ball it has counted already,
                // and counts them again and again. A capsule that is hardly one is spared that.
                if let Some(ball) = form.as_ball().copied().filter(|_| kind == Kind::Body && !self.of(Kind::Grid).is_empty()) {
                    const HARDLY: f32 = 5e-4;
                    form = SharedShape::capsule_y(HARDLY, ball.radius - HARDLY);
                }
                if n.on("one_way") {
                    mark |= ONE_WAY;
                }
                let mut c = ColliderBuilder::new(form.clone()).translation(v(mid)).friction(n.number("grip")).restitution(n.number("bounce"));
                if kind == Kind::Body {
                    c = c.mass(n.number("mass"));
                }
                parts.push(c.build());
                shape = Some(form);
                match kind {
                    Kind::Body => {
                        let mut b = RigidBodyBuilder::dynamic().linear_damping(n.number("drag")).angular_damping(n.number("turn_drag")).gravity_scale(n.number("weight")).ccd_enabled(n.on("quick"));
                        let (velocity, turning) = was.as_ref().map_or((l.velocity, Vec3::ZERO), |w| (g(w.linvel()), g(w.angvel())));
                        b = b.linvel(v(velocity)).angvel(v(turning));
                        if n.on("upright") {
                            b = b.enabled_rotations(false, true, false);
                        }
                        if self.flat {
                            b = b.enabled_translations(true, true, false).enabled_rotations(false, false, !n.on("upright"));
                        }
                        if self.mirror { RigidBodyBuilder::kinematic_position_based() } else { b }
                    }
                    Kind::Mover => RigidBodyBuilder::kinematic_position_based(),
                    _ => RigidBodyBuilder::fixed(),
                }
            }
            Kind::Walker => {
                let (tall, wide) = ((n.number("tall") * spot.size.y).max(0.05), (n.number("wide") * spot.size.x).max(0.02));
                let r = wide.min(tall * 0.5 - 0.001);
                let form = SharedShape::capsule_y((tall * 0.5 - r).max(0.001), r);
                if n.on("ghost") {
                    mark |= GHOST;
                }
                mark |= if l.owner.is_some() { PLAYERS } else { SCRIPTED };
                parts.push(ColliderBuilder::new(form.clone()).translation(v(Vec3::Y * tall * 0.5)).friction(0.2).build());
                shape = Some(form);
                RigidBodyBuilder::kinematic_position_based()
            }
            Kind::Zone => {
                let form = self.form(n, spot.size).map(|f| f.0);
                if let Some(l) = self.lives.get_mut(&id) {
                    l.shape = form;
                }
                return;
            }
            Kind::Grid => {
                self.brighten(id);
                if let Some(l) = self.lives.get_mut(&id) {
                    l.ground.hard.clear();
                    l.ground.loose.clear();
                    l.ground.rough = l.laid.iter().flat_map(Laid::pieces).collect();
                }
                RigidBodyBuilder::fixed()
            }
            Kind::Land => {
                parts.extend(ground(n, spot.size));
                RigidBodyBuilder::fixed()
            }
            _ => return,
        };
        let body = self.world.insert_body(builder.pose(pose(spot.at, spot.turn)).user_data(mark));
        for mut c in parts {
            c.user_data = mark;
            self.world.insert_collider(c, Some(body));
        }
        if let Some(l) = self.lives.get_mut(&id) {
            (l.body, l.shape) = (Some(body), shape);
        }
        if kind == Kind::Grid {
            self.mend(id);
        }
    }

    /// Bodies are held together once both are there.
    fn tie(&mut self, id: Id) {
        let l = &self.lives[&id];
        let n = &l.node;
        let whom = |name: String, or: Id| if name.is_empty() { Some(or) } else { self.near(id, &name) };
        let (Some(a), Some(b)) = (whom(n.text("a"), n.parent), whom(n.text("b"), 0)) else { return };
        let Some(first) = self.lives.get(&a).and_then(|l| l.body) else { return };
        let second = if b == 0 { None } else { self.lives.get(&b).and_then(|l| l.body) };
        if b != 0 && second.is_none() {
            return;
        }
        let grip = l.grip.unwrap_or_else(|| {
            let (at, axis) = (l.spot.at, l.spot.turn * n.vec("axis").normalize_or(Vec3::Z));
            let on = |s: &Spot| (s.turn.inverse() * (at - s.at), s.turn.inverse() * axis, s.turn);
            Grip { at, a: on(&self.lives[&a].spot), b: on(&if b == 0 { Spot { at, ..Spot::default() } } else { self.lives[&b].spot }) }
        });
        let Grip { at, a: (pa, xa, ta), b: (pb, xb, tb) } = grip;
        let (power, motor, length) = (n.number("power"), n.number("motor"), n.number("length"));
        let unit = |x: Vec3| v(x).normalize();
        let mut joint: GenericJoint = match n.text("how").as_str() {
            "ball" => SphericalJointBuilder::new().local_anchor1(v(pa)).local_anchor2(v(pb)).build().into(),
            "spring" => SpringJointBuilder::new(length, power, power.sqrt()).local_anchor1(v(pa)).local_anchor2(v(pb)).build().into(),
            "slide" => {
                let j = PrismaticJointBuilder::new(unit(xa)).local_anchor1(v(pa)).local_anchor2(v(pb)).limits([-length, length]);
                if motor != 0.0 { j.motor_velocity(motor, power) } else { j }.build().into()
            }
            "rope" => RopeJointBuilder::new(length).local_anchor1(v(pa)).local_anchor2(v(pb)).build().into(),
            "stiff" => FixedJointBuilder::new().local_frame1(pose(pa, ta.inverse())).local_frame2(pose(pb, tb.inverse())).build().into(),
            _ => {
                let j = RevoluteJointBuilder::new(unit(xa)).local_anchor1(v(pa)).local_anchor2(v(pb));
                if motor != 0.0 { j.motor_velocity(motor, power) } else { j }.build().into()
            }
        };
        if n.is("how", "hinge") || n.is("how", "slide") {
            // Each side has its own idea of the axle.
            joint.set_local_axis1(unit(xa));
            joint.set_local_axis2(unit(xb));
        }
        joint.contacts_enabled = false;
        // (Tied to the world: to something that is only there for that.)
        let nail = second.is_none().then(|| self.world.insert_body(RigidBodyBuilder::fixed().translation(v(at))));
        let Some(second) = second.or(nail) else { return };
        let made = self.world.insert_impulse_joint(first, second, joint);
        if let Some(l) = self.lives.get_mut(&id) {
            l.joint = Some((made, nail));
            l.grip = Some(grip);
        }
    }
    /// Undoes what `tie` did.
    fn untie(&mut self, tied: Option<(ImpulseJointHandle, Option<RigidBodyHandle>)>) {
        let Some((joint, nail)) = tied else { return };
        self.world.remove_impulse_joint(joint);
        if let Some(nail) = nail {
            self.world.remove_body(nail);
        }
    }

    /// Whether a walker, whose feet are here and who rises or falls so, passes through that.
    fn passes(&self, me: Id, players: bool, feet: f32, rising: bool, c: &Collider) -> bool {
        let mark = c.user_data;
        let id = mark as u32;
        if id == me || mark & GHOST != 0 || (if players { mark & PLAYERS != 0 } else { mark & SCRIPTED != 0 }) {
            return true;
        }
        if mark & ONE_WAY != 0 {
            let top = c.compute_aabb().maxs.y;
            return rising || feet < top - 0.12;
        }
        false
    }

    /// What a line first meets: the node, how far, and which way that looks.
    pub fn ray(&self, from: Vec3, way: Vec3, far: f32, but: &[Id], only: Option<&str>) -> Option<(Id, f32, Vec3)> {
        let way = way.normalize_or_zero();
        if way == Vec3::ZERO || !from.is_finite() {
            return None;
        }
        let ok = |_, c: &Collider| {
            let id = c.user_data as u32;
            !but.contains(&id) && only.is_none_or(|g| self.lives.get(&id).is_some_and(|l| l.node.groups.iter().any(|x| x == g)))
        };
        let (c, hit) = self.world.cast_ray_and_get_normal(&Ray::new(v(from), v(way)), far, true, QueryFilter::default().predicate(&ok))?;
        Some((self.world.colliders.get(c)?.user_data as u32, hit.time_of_impact, g(hit.normal)))
    }

    /// Walkers and bodies within so far of a place, nearest first; or all of a group, whatever
    /// they are, if one is named.
    pub fn around(&self, at: Vec3, far: f32, group: Option<&str>) -> Vec<Id> {
        let mut out: Vec<(f32, Id)> = Vec::new();
        let mut look = |id: Id| {
            let Some(l) = self.lives.get(&id).filter(|l| group.is_none_or(|g| l.node.groups.iter().any(|x| x == g))) else { return };
            let d = self.middle(l).distance(at);
            if d <= far {
                out.push((d, id));
            }
        };
        let named = group.map(|g| self.groups.get(g).map_or(&[][..], |v| v));
        let many = self.of(Kind::Walker).len() + self.of(Kind::Body).len();
        // (Few are asked one by one, and so is a crowd within a long reach.)
        const FEW: usize = 24;
        if let Some(all) = named.filter(|n| n.len() < FEW) {
            all.iter().for_each(|id| look(*id));
            out.sort_by(|a, b| a.0.total_cmp(&b.0));
            return out.into_iter().map(|(_, id)| id).collect();
        }
        group.and_then(|g| self.still.get(g)).into_iter().flatten().for_each(|id| look(*id));
        if many < FEW || far > CROWD * 12.0 {
            self.of(Kind::Walker).iter().chain(self.of(Kind::Body)).for_each(|id| look(*id));
        } else {
            self.crowded(at, far, |id, _| look(id));
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out.into_iter().map(|(_, id)| id).collect()
    }
    /// Everybody in the cells of the crowd a circle touches.
    fn crowded(&self, at: Vec3, far: f32, mut each: impl FnMut(Id, Vec3)) {
        let mut c = self.crowd.borrow_mut();
        if !c.fresh {
            c.cells.values_mut().for_each(Vec::clear);
            for id in self.of(Kind::Walker).iter().chain(self.of(Kind::Body)) {
                let at = self.lives[id].spot.at;
                c.cells.entry(((at.x / CROWD).floor() as i32, (at.z / CROWD).floor() as i32)).or_default().push((*id, at));
            }
            c.fresh = true;
        }
        let cell = |v: f32| (v / CROWD).floor() as i32;
        for x in cell(at.x - far)..=cell(at.x + far) {
            for z in cell(at.z - far)..=cell(at.z + far) {
                c.cells.get(&(x, z)).into_iter().flatten().for_each(|(id, at)| each(*id, *at));
            }
        }
    }

    /// The middle of something; a walker is measured from its feet.
    pub fn middle(&self, l: &Live) -> Vec3 {
        if l.node.kind == Kind::Walker { l.spot.at + Vec3::Y * l.node.number("tall") * l.spot.size.y * 0.5 } else { l.spot.at }
    }

    /// Pushes a body or a walker: metres a second it gets at once.
    pub fn shove(&mut self, id: Id, push: Vec3, at: Option<Vec3>) {
        let Some(l) = self.lives.get_mut(&id) else { return };
        if !push.is_finite() {
            return;
        }
        l.velocity += push;
        if let Some(b) = l.body.and_then(|b| self.world.bodies.get_mut(b)).filter(|b| b.is_dynamic()) {
            let mass = b.mass();
            match at {
                Some(at) => b.apply_impulse_at_point(v(push * mass), v(at), true),
                None => b.apply_impulse(v(push * mass), true),
            }
        } else if push.y > 0.0 {
            l.walk.grounded = false;
            l.walk.on = 0;
            l.walk.rising = false;
        }
    }
    /// Gives a body or a walker this speed.
    pub fn fling(&mut self, id: Id, velocity: Vec3) {
        let Some(l) = self.lives.get_mut(&id) else { return };
        if !velocity.is_finite() {
            return;
        }
        if velocity.y > 0.0 {
            (l.walk.grounded, l.walk.on, l.walk.rising) = (false, 0, false);
        }
        l.velocity = velocity;
        if let Some(b) = l.body.and_then(|b| self.world.bodies.get_mut(b)).filter(|b| b.is_dynamic()) {
            b.set_linvel(v(velocity), true);
        }
    }
    /// How a body turns, in radians a second; and giving it that.
    pub fn turning(&mut self, id: Id, to: Option<Vec3>) -> Vec3 {
        let Some(b) = self.lives.get(&id).and_then(|l| l.body).and_then(|b| self.world.bodies.get_mut(b)) else { return Vec3::ZERO };
        if let Some(t) = to.filter(|t| t.is_finite() && b.is_dynamic()) {
            b.set_angvel(v(t), true);
        }
        g(b.angvel())
    }
    /// Makes a walker jump, if it has a jump left or `anyway`.
    pub fn jump(&mut self, id: Id, high: Option<f32>, anyway: bool) -> bool {
        let gravity = self.gravity;
        let Some(l) = self.lives.get_mut(&id).filter(|l| l.node.kind == Kind::Walker) else { return false };
        let high = high.unwrap_or_else(|| l.node.number("jump"));
        let left = if l.walk.grounded || l.walk.airborne < FORGIVING && l.walk.jumped == 0 { true } else { l.walk.jumped.max(1) < l.node.number("jumps") as u32 };
        if !(left || anyway) || high <= 0.0 {
            return false;
        }
        let fall = (gravity * l.node.number("weight")).abs().max(1.0);
        l.velocity.y = (2.0 * fall * high).sqrt() * (gravity * l.node.number("weight")).signum();
        let first = l.walk.grounded || l.walk.airborne < FORGIVING && l.walk.jumped == 0;
        l.walk.jumped = if first { 1 } else { l.walk.jumped.max(1) + 1 };
        (l.walk.grounded, l.walk.rising, l.walk.asked, l.walk.on) = (false, true, 9.0, 0);
        self.signal(id, "jumped", vec![]);
        true
    }

    fn harden_all(&mut self) -> bool {
        let stale: Vec<Id> = self.lives.iter().filter(|(_, l)| l.stale).map(|(id, _)| *id).collect();
        stale.iter().for_each(|id| self.harden(*id));
        let rough: Vec<Id> = self.of(Kind::Grid).iter().filter(|id| self.lives.get(id).is_some_and(|l| !l.ground.rough.is_empty() || !l.ground.loose.is_empty())).copied().collect();
        rough.iter().for_each(|id| self.mend(*id));
        !stale.is_empty() || !rough.is_empty()
    }
    /// Gives the project back for as long as it is changed, so that nobody has to copy all of it.
    /// [`Stage::follow`] brings it again.
    pub fn lend(&mut self) {
        self.project = Arc::default();
    }
    /// For a scene that is only looked at: the project is this one now, and has been changed like
    /// this. False if the scene has to be opened anew to show it; then nothing has happened here
    /// but that it has the new project.
    pub fn follow(&mut self, project: Arc<Project>, edits: &[Edit]) -> bool {
        self.project = project.clone();
        // Who it is here, and how it is now.
        let mut all: Vec<(Id, &Node)> = Vec::new();
        for e in edits {
            match e {
                Edit::Thing { shelf: Shelf::Scripts | Shelf::Sounds | Shelf::Songs, .. } | Edit::About(_) => {}
                Edit::Node { scene, node, before: None } if **scene == self.scene => {
                    let Some((id, l)) = self.lives.iter().find(|(_, l)| l.from.1 == node.id && *l.from.0 == **scene) else { return false };
                    let parent = self.lives.get(&l.node.parent).map_or(0, |p| if *p.from.0 == **scene { p.from.1 } else { 0 });
                    let grid = matches!(node.kind, Kind::Grid | Kind::Land);
                    // (The top is another matter, and so is what a scene that is put in is given.)
                    let same = node.kind == l.node.kind && node.parent != 0 && node.parent == parent && node.kind != Kind::Scene && node.groups == l.node.groups
                        && !(grid && (node.on("lit") || node.kind.props().any(|p| p.name != "cells" && node.get(p.name) != l.node.get(p.name))));
                    if !same {
                        return false;
                    }
                    all.push((*id, node));
                }
                _ => return false,
            }
        }
        for (id, node) in all {
            for p in node.kind.props() {
                let new = node.get(p.name);
                if self.lives.get(&id).is_some_and(|l| l.node.get(p.name) != new) {
                    self.set(id, p.name, new);
                }
            }
            self.place(id, node.place);
            if let Some(l) = self.lives.get_mut(&id) {
                l.node.props.clone_from(&node.props);
                l.node.name.clone_from(&node.name);
                l.node.script.clone_from(&node.script);
                l.node.vars.clone_from(&node.vars);
                (l.node.hidden, l.node.locked) = (node.hidden, node.locked);
            }
        }
        true
    }

    /// Makes what is new solid at once, so that it can be asked for before the next step, or in a
    /// scene that is only looked at and never runs.
    pub fn solidify(&mut self) {
        /// So little that nothing moves.
        const NOTHING: f32 = 1e-5;
        self.finish_filling(true);
        if self.harden_all() {
            self.world.integration_parameters.dt = NOTHING;
            self.world.step();
        }
    }

    /// The ones of this group, in the order they came.
    pub fn grouped(&self, group: &str) -> &[Id] {
        self.groups.get(group).map_or(&[], |g| g)
    }
    /// Whether neither it nor anything it stands in is hidden.
    pub fn seen(&self, id: Id) -> bool {
        let mut at = self.lives.get(&id);
        while let Some(l) = at {
            if l.node.hidden {
                return false;
            }
            at = self.lives.get(&l.node.parent);
        }
        true
    }

    /// Menus with a button of their own come up when somebody presses it.
    fn call_menus(&mut self) {
        if self.mirror || self.waiting || self.ended.is_some() {
            return;
        }
        let called = |m: &&Id| self.lives.get(m).is_some_and(|l| {
            let key = l.node.word("key");
            !key.is_empty() && self.people.iter().filter(|p| !p.bot && l.owner.is_none_or(|o| o == p.id)).any(|p| self.button(p.id, key).1)
        });
        let all: Vec<Id> = self.of(Kind::Menu).iter().filter(called).copied().collect();
        for id in all {
            let open = self.lives[&id].node.on("open");
            self.set(id, "open", (!open).into());
        }
    }

    // ---- A step -----------------------------------------------------------------------------

    /// One step of [`DT`].
    pub fn step(&mut self) {
        let dt = DT * self.pace.clamp(0.0, 4.0);
        self.time += dt;
        for l in self.lives.values_mut() {
            l.was = l.spot;
        }
        self.steps = self.steps.wrapping_add(1);
        self.call_menus();
        self.waiting = self.of(Kind::Choices).iter().any(|c| self.lives.get(c).is_some_and(|l| l.node.on("open") && !l.node.hidden)) || self.of(Kind::Menu).iter().any(|c| self.lives.get(c).is_some_and(|l| l.node.on("open") && l.node.is("stops", "everybody")) && self.seen(*c));
        if self.waiting || self.ended.is_some() {
            return;
        }
        self.clocks(dt);
        self.settle_all();
        self.finish_filling(false);
        self.harden_all();
        // What is moved by hand carries its solid along; and it becomes one that can push.
        for l in self.lives.values() {
            let Some(b) = l.body.filter(|_| l.spot != l.was && l.node.kind != Kind::Body && l.node.kind != Kind::Walker).and_then(|b| self.world.bodies.get_mut(b)) else { continue };
            if b.is_fixed() {
                b.set_body_type(RigidBodyType::KinematicPositionBased, true);
            }
            b.set_next_kinematic_position(pose(l.spot.at, l.spot.turn));
        }
        for id in self.of(Kind::Walker).to_vec() {
            self.walk(id, dt);
        }
        if !self.mirror {
            for id in self.of(Kind::Joint).to_vec() {
                // (A body made anew has lost its joints.)
                let lost = |s: &Self| s.lives[&id].joint.filter(|(j, _)| s.world.impulse_joints.get(*j).is_none());
                if lost(self).is_some() {
                    let tied = self.lives.get_mut(&id).and_then(|l| l.joint.take());
                    self.untie(tied);
                }
                if self.lives[&id].joint.is_none() {
                    self.tie(id);
                }
            }
        }
        if dt > 0.0 {
            self.world.integration_parameters.dt = dt;
            self.world.step();
        }
        if !self.mirror {
            self.bodies();
        }
        self.settle_all();
        self.crowd.get_mut().fresh = false;
        if !self.mirror {
            self.notice();
            self.fallen();
        }
    }

    /// The movement a model makes and how far that is: the one it was told, or if it is in a walker
    /// and has movements of those names, it runs, jumps and rests as the walker does.
    pub fn clip_of(&self, id: Id) -> Option<(String, f32)> {
        let l = self.lives.get(&id)?;
        if !l.node.is("clip", "") {
            return Some((l.node.text("clip"), l.clock));
        }
        let m = self.project.models.get(l.node.word("model")).filter(|m| !m.clips.is_empty())?;
        let (name, _) = self.gait(m, l)?;
        let w = self.walker_of(l)?;
        Some((name.to_string(), if name == "jump" { w.walk.airborne } else { l.acting.legs }))
    }
    fn walker_of(&self, l: &Live) -> Option<&Live> {
        let mut up = l.node.parent;
        while let Some(p) = self.lives.get(&up) {
            if p.node.kind == Kind::Walker {
                return Some(p);
            }
            up = p.node.parent;
        }
        None
    }
    /// What the walker it is in makes it do, and how fast that goes.
    fn gait(&self, m: &Model, l: &Live) -> Option<(&'static str, f32)> {
        /// Slower than this it stands, in metres a second; and so long it must be in the air to jump.
        const STANDS: f32 = 0.3;
        const FLIES: f32 = 0.08;
        let w = self.walker_of(l)?;
        let speed = w.velocity.with_y(0.0).length();
        let has = |name: &str| m.clips.iter().any(|c| c.name == name);
        let name = if !w.walk.grounded && w.walk.airborne > FLIES && has("jump") { "jump" } else if speed > STANDS && has("run") { "run" } else if speed > STANDS && has("walk") { "walk" } else { "idle" };
        has(name).then(|| (name, if matches!(name, "run" | "walk") { (speed / w.node.number("speed").max(0.1)).clamp(0.3, 2.0) } else { 1.0 }))
    }
    /// What a model does besides its movement goes on, and scripts are told what happens in it.
    fn act(&mut self, id: Id, dt: f32) {
        let project = self.project.clone();
        let Some(m) = self.lives.get(&id).and_then(|l| project.models.get(l.node.word("model"))) else { return };
        if m.clips.is_empty() && m.limbs.is_empty() {
            return;
        }
        let pace = self.gait(m, &self.lives[&id]).map_or(0.0, |g| g.1);
        if let Some(l) = self.lives.get_mut(&id) {
            l.acting.legs += dt * pace;
        }
        let now = self.clip_of(id).unwrap_or_default();
        let Some(l) = self.lives.get_mut(&id) else { return };
        let (done, mut cues) = l.acting.step(m, &l.node.text("pose"), dt);
        let was = std::mem::replace(&mut l.acting.last, now.clone());
        if let Some(c) = m.clips.iter().find(|c| c.name == now.0) {
            // (One that has just begun is told of what lies at its very beginning.)
            let from = if was.0 == now.0 && was.1 <= now.1 { was.1 } else { -1e-3 };
            cues.extend(c.passed(from.max(now.1 - 1.0), now.1).into_iter().map(|n| (n, now.0.clone())));
        }
        if !self.mirror {
            for (name, clip) in cues {
                self.signal(id, "cue", vec![Told::Value(name.into()), Told::Value(clip.into())]);
            }
            for clip in done {
                self.signal(id, "clip_done", vec![Told::Value(clip.into())]);
            }
        }
    }
    /// How a model stands now: each limb, seen from it. `spot` is where it is.
    pub fn pose_of(&self, id: Id, spot: &Spot) -> Option<crate::act::Pose> {
        let l = self.lives.get(&id)?;
        let m = self.project.models.get(l.node.word("model"))?;
        let (clip, clock) = self.clip_of(id).unwrap_or_default();
        Some(l.acting.pose(m, &clip, clock, spot))
    }
    /// The model a node is, or the first one in it.
    pub fn model_in(&self, id: Id) -> Option<Id> {
        let mut todo = VecDeque::from([id]);
        while let Some(i) = todo.pop_front() {
            let l = self.lives.get(&i)?;
            if l.node.kind == Kind::Model {
                return Some(i);
            }
            todo.extend(&l.kids);
        }
        None
    }
    /// The far end of a limb in the world, or its joint if nothing is on it.
    pub fn limb_at(&self, id: Id, limb: &str) -> Option<Vec3> {
        let l = self.lives.get(&id)?;
        let m = self.project.models.get(l.node.word("model"))?;
        let own = m.tip(limb).or_else(|| m.limbs.iter().find(|l| l.name == limb).map(|l| l.joint))?;
        let (_, turn, at) = self.pose_of(id, &l.spot)?.into_iter().find(|p| p.0 == limb)?;
        Some(l.spot.point(turn * own + at))
    }
    /// A model plays a movement over the one it makes, here and for everybody who watches.
    pub fn play(&mut self, id: Id, clip: &str, limb: &str, pace: f32) {
        if let Some(l) = self.lives.get_mut(&id) {
            l.acting.play(clip, limb, pace);
            self.tell(None, Show::Play(id, clip.into(), limb.into(), pace));
        }
    }
    /// And stops with it.
    pub fn halt(&mut self, id: Id, clip: &str) {
        if let Some(l) = self.lives.get_mut(&id) {
            l.acting.halt(clip);
            self.tell(None, Show::Halt(id, clip.into()));
        }
    }

    /// Timers, spawners, movers and movements.
    fn clocks(&mut self, dt: f32) {
        let ids = self.all_of(&[Kind::Timer, Kind::Spawner, Kind::Mover, Kind::Model, Kind::Sprite, Kind::Picture, Kind::Sound]);
        for id in ids {
            if self.lives.get(&id).is_some_and(|l| l.node.kind == Kind::Model) {
                self.act(id, dt);
            }
            let Some(l) = self.lives.get_mut(&id) else { continue };
            let was = l.clock;
            l.clock += dt * if l.node.kind == Kind::Model { l.node.number("pace") } else { 1.0 };
            let n = &l.node;
            match n.kind {
                Kind::Timer if !self.mirror => {
                    if !n.on("on") {
                        l.clock = 0.0;
                    } else if l.clock >= n.number("seconds") {
                        l.clock -= n.number("seconds");
                        if !n.on("again") {
                            l.node.set("on", false);
                        }
                        self.signal(id, "done", vec![]);
                    }
                }
                Kind::Spawner if !self.mirror => self.spawn(id),
                Kind::Mover if !self.mirror => self.travel(id, dt),
                Kind::Model if !self.mirror && !n.is("clip", "") => {
                    let clip = n.text("clip");
                    let ends = self.project.models.get(n.word("model")).and_then(|m| m.clips.iter().find(|c| c.name == clip)).filter(|c| !c.again).map(|c| c.seconds);
                    if ends.is_some_and(|e| was < e && l.clock >= e) {
                        self.signal(id, "clip_done", vec![Told::Value(clip.into())]);
                    }
                }
                Kind::Sound if !self.mirror => {
                    let (again, now) = (n.number("again"), n.on("now"));
                    if now && !n.hidden && (l.count == 0.0 || again > 0.0 && l.clock >= again) {
                        (l.count, l.clock) = (1.0, 0.0);
                        let (sound, at, volume, pitch) = (n.text("sound"), (!n.on("everywhere")).then_some(l.spot.at), n.number("volume"), n.number("pitch"));
                        self.tell(None, Show::Sound(sound, at, volume, pitch));
                    }
                }
                _ => {}
            }
        }
    }

    fn spawn(&mut self, id: Id) {
        let l = &self.lives[&id];
        let n = &l.node;
        let (total, most, spread, spot, scene) = (n.number("total"), n.number("most") as usize, n.number("spread"), l.spot, n.text("scene"));
        let alive: Vec<Id> = l.spawned.iter().copied().filter(|s| self.lives.contains_key(s)).collect();
        let over = total > 0.0 && l.count >= total;
        let emptied = over && !l.spawned.is_empty() && alive.is_empty();
        let due = n.on("on") && l.clock >= n.number("every") && alive.len() < most && !over;
        let wait = !due && alive.len() >= most;
        if let Some(l) = self.lives.get_mut(&id) {
            l.spawned = alive;
            if due || wait {
                l.clock = 0.0;
            }
        }
        if emptied {
            self.signal(id, "empty", vec![]);
        }
        if due {
            let (a, r) = (self.dice.range(0.0, std::f32::consts::TAU), spread * self.dice.unit().sqrt());
            let off = if self.flat { Vec3::X * self.dice.range(-spread, spread) } else { Vec3::new(a.cos() * r, 0.0, a.sin() * r) };
            if let Some(new) = self.grow(&scene, Place { at: spot.at + off, turn: degrees(spot.turn), size: Vec3::ONE }, self.top, None, 0) {
                if let Some(l) = self.lives.get_mut(&id) {
                    l.spawned.push(new);
                    l.count += 1.0;
                }
                self.signal(id, "spawned", vec![Told::Node(new)]);
            }
        }
    }

    /// Movers go along their paths and turn.
    fn travel(&mut self, id: Id, dt: f32) {
        let Some(l) = self.lives.get_mut(&id).filter(|l| l.node.on("on")) else { return };
        let (n, t) = (&mut l.node, &mut l.trip);
        let turning = n.vec("spin");
        if turning != Vec3::ZERO {
            // Around y or z alone the degrees just go up; else it has to be worked out.
            let simple = turning.x == 0.0 && (turning.y == 0.0 || turning.z == 0.0);
            n.place.turn = if simple { (n.place.turn + turning * dt) % 360.0 } else { degrees(n.place.spin() * spin(turning * dt)) };
        }
        let points = n.get("path").points().to_vec();
        let speed = n.number("speed");
        if points.len() < 2 || speed <= 0.0 {
            return;
        }
        let home = *t.home.get_or_insert(n.place.at);
        if t.rest > 0.0 {
            t.rest -= dt;
            return;
        }
        let round = n.is("way", "round");
        let legs = if round { points.len() } else { points.len() - 1 };
        let (from, to) = if t.back { (t.leg + 1, t.leg) } else { (t.leg, t.leg + 1) };
        let (a, b) = (points[from % points.len()], points[to % points.len()]);
        t.along += dt * speed / a.distance(b).max(1e-3);
        let k = t.along.min(1.0);
        n.place.at = home + a.lerp(b, if n.on("soft") { k * k * (3.0 - 2.0 * k) } else { k });
        if k < 1.0 {
            return;
        }
        (t.along, t.rest) = (0.0, n.number("rest"));
        let mut over = false;
        if t.back {
            if t.leg == 0 { t.back = false } else { t.leg -= 1 }
        } else if t.leg + 1 < legs {
            t.leg += 1;
        } else if round {
            t.leg = 0;
        } else if n.is("way", "once") {
            over = true;
        } else {
            t.back = true;
        }
        if over {
            n.set("on", false);
            *t = Trip::default();
        }
        self.signal(id, "arrive", vec![Told::Value(((to % points.len()) as f32 + 1.0).into())]);
    }

    /// Where a walker's player, its script or its path wants it to go: metres a second.
    fn will(&mut self, id: Id, dt: f32) -> Vec3 {
        let l = &self.lives[&id];
        let n = &l.node;
        let speed = n.number("speed");
        // (Compared a few times; the words themselves stay where they are.)
        let moves = n.word("moves");
        let (flying, scripted, faces) = (moves == "fly", moves == "script", n.on("faces") && moves != "look" && moves != "drive");
        let me = l.owner.and_then(|o| self.person(o)).filter(|p| p.node == id || n.parent == p.node).map(|p| p.hands);
        let mut want = l.walk.push;
        let mut arrived = false;
        let next = l.walk.path.first().copied();
        if let Some(next) = next {
            let mut to = next - l.spot.at;
            if !flying {
                to.y = 0.0;
            }
            if to.length() < (speed * dt * 1.5).max(0.25) {
                arrived = true;
            }
            want = to.normalize_or_zero();
        }
        let mut facing = None;
        let mut roll = l.walk.roll;
        if let Some(h) = me.filter(|_| !scripted) {
            let around = Quat::from_rotation_y(h.yaw);
            let step = h.step.clamp_length_max(1.0);
            want = match moves {
                "side" => Vec3::X * step.x,
                "fly" => {
                    let look = around * Quat::from_rotation_x(h.pitch);
                    let up = self.action(n.word("jump_with")).is_some_and(|i| h.held >> i & 1 == 1);
                    look * Vec3::new(step.x, 0.0, -step.y) + Vec3::Y * up as u32 as f32
                }
                "drive" => {
                    roll += (step.y * speed - roll) * (1.0 - (-n.number("snap") * 0.15 * dt).exp());
                    let hold = (roll / speed.max(0.1)).clamp(-1.0, 1.0);
                    facing = Some(l.walk.facing - step.x * hold.signum() * hold.abs().sqrt() * 130.0 * dt);
                    spin(Vec3::Y * l.walk.facing) * Vec3::NEG_Z * roll / speed.max(0.1)
                }
                _ => around * Vec3::new(step.x, 0.0, -step.y),
            };
            if moves == "look" {
                facing = Some(h.yaw.to_degrees());
            }
        }
        let Some(l) = self.lives.get_mut(&id) else { return Vec3::ZERO };
        if faces && want.with_y(0.0).length() > 0.05 {
            let to = (-want.x).atan2(-want.z).to_degrees();
            let off = (to - l.walk.facing + 180.0).rem_euclid(360.0) - 180.0;
            facing = Some(l.walk.facing + off * (1.0 - (-14.0 * dt).exp()));
        }
        if let Some(f) = facing {
            l.walk.facing = f;
            l.node.place.turn.y = f;
        }
        l.walk.roll = roll;
        if arrived {
            l.walk.path.remove(0);
            arrived = l.walk.path.is_empty();
        }
        if arrived {
            self.signal(id, "arrived", vec![]);
        }
        want.clamp_length_max(1.0) * speed
    }

    /// Moves a walker. This also runs on a guest's own machine for their own walker, so it uses
    /// nothing a guest does not know.
    pub fn walk(&mut self, id: Id, dt: f32) {
        let l = &self.lives[&id];
        if self.mirror && l.owner.is_none_or(|o| o != self.me) {
            return;
        }
        // Who stands still on what stands still is only looked after now and then.
        const STILL: u8 = 12;
        const NOW_AND_THEN: u32 = 8;
        if l.walk.still > STILL && !(self.steps + id).is_multiple_of(NOW_AND_THEN) && l.walk.grounded && l.walk.push == Vec3::ZERO && l.walk.path.is_empty() && l.velocity.with_y(0.0) == Vec3::ZERO && l.velocity.y <= 0.0 && self.lives.get(&l.walk.on).is_none_or(|o| o.spot == o.was) {
            return;
        }
        let (Some(shape), Some(body)) = (l.shape.clone(), l.body) else { return };
        let mine = l.owner.is_some_and(|o| self.person(o).is_some_and(|p| p.node == id));
        // What it stands on takes it along.
        let mut carried = Vec3::ZERO;
        let mut swung = 0.0;
        if let Some(on) = self.lives.get(&l.walk.on).filter(|on| on.spot != on.was) {
            carried = on.spot.point(on.was.inward(l.spot.at)) - l.spot.at;
            swung = degrees(on.spot.turn * on.was.turn.inverse()).y;
        }
        let (held, hit) = match l.owner.filter(|_| mine) {
            Some(o) => {
                let b = self.button(o, l.node.word("jump_with"));
                (b.0, b.1)
            }
            None => (true, false),
        };
        let want = self.will(id, dt);
        let gravity = self.gravity;
        /// So much of somebody has to be under water before they swim, from the feet up.
        const WADES: f32 = 0.45;
        let l = &self.lives[&id];
        let swims = self.wet(l.spot.at + Vec3::Y * l.node.number("tall") * l.spot.size.y * WADES);
        let Some(l) = self.lives.get_mut(&id) else { return };
        l.walk.facing += swung;
        l.node.place.turn.y += swung;
        let n = &l.node;
        let flies = n.is("moves", "fly");
        let hold = 1.0 - (-n.number("snap") * if l.walk.grounded || flies { 1.0 } else { n.number("air") } * dt).exp();
        l.walk.asked = if hit { 0.0 } else { l.walk.asked + dt };
        let weight = n.number("weight");
        let drops = gravity * weight;
        let swam = std::mem::replace(&mut l.walk.swims, swims);
        if flies {
            l.velocity += (want - l.velocity) * hold;
        } else if swims {
            /// How much of the usual speed is left in water; how fast one rises and sinks there, in
            /// metres a second; and how quickly one gets to that.
            const SLOW: f32 = 0.62;
            const RISES: f32 = 3.4;
            const SINKS: f32 = 1.3;
            const DRAG: f32 = 5.0;
            let up = if held { RISES } else { -SINKS } * weight.signum();
            let k = 1.0 - (-DRAG * dt).exp();
            l.velocity += ((want.with_y(0.0) * SLOW).with_y(up) - l.velocity) * k;
            // At a bank one climbs out.
            if held && l.walk.blocked {
                l.velocity.y = l.velocity.y.max(RISES * 1.6);
            }
            (l.walk.jumped, l.walk.rising) = (0, false);
        } else if swam && held && l.walk.blocked {
            /// High enough for a bank of one cell, in metres.
            const BANK: f32 = 1.2;
            l.velocity = want.with_y((2.0 * drops.abs() * BANK).sqrt());
        } else {
            let flat = l.velocity.with_y(0.0);
            l.velocity = (flat + (want.with_y(0.0) - flat) * hold).with_y(l.velocity.y - drops * dt);
            if l.walk.rising && !held && l.velocity.y * drops > 0.0 {
                l.velocity.y *= CUT;
                l.walk.rising = false;
            }
        }
        let (asked, jumps) = (l.walk.asked < FORGIVING, n.number("jump") > 0.0 && !flies && !n.is("moves", "drive"));
        if asked && jumps && mine && !swims {
            self.jump(id, None, false);
        }
        let flat_world = self.flat;
        let Some(l) = self.lives.get(&id) else { return };
        let n = &l.node;
        let tall = n.number("tall") * l.spot.size.y;
        let players = l.owner.is_some();
        let (feet, rising) = (l.spot.at.y, l.velocity.y > 0.1);
        let step = n.number("step");
        let ok = |_, c: &Collider| !self.passes(id, players, feet, rising, c);
        let queries = self.world.query_pipeline_with_filter(QueryFilter::default().exclude_rigid_body(body).predicate(&ok));
        // (Everything solid still is where it was; what carries it is added at the end.)
        let from = l.spot.at;
        // Those that nobody plays do not bump into each other: they make room, as people do.
        let mut room = Vec3::ZERO;
        let mut nudged: Vec<Id> = Vec::new();
        if !players && !n.on("ghost") {
            /// How much of it is made in one step.
            const ROOM: f32 = 0.4;
            /// The widest walker there may be beside this one, in metres.
            const WIDE: f32 = 1.5;
            let wide = n.number("wide") * l.spot.size.x;
            self.crowded(from, wide + WIDE, |other, at| {
                let away = (from - at).with_y(0.0);
                let near = away.length();
                if other == id || near > wide + WIDE {
                    return;
                }
                let Some(o) = self.lives.get(&other).filter(|o| o.node.kind == Kind::Walker && o.owner.is_none() && !o.node.on("ghost")) else { return };
                let least = wide + o.node.number("wide") * o.spot.size.x;
                let (low, high) = (from.y.max(at.y), (from.y + tall).min(at.y + o.node.number("tall") * o.spot.size.y));
                if near < least && low < high {
                    // (Two on the same spot part by their numbers.)
                    let way = if near > 1e-3 { away / near } else { Quat::from_rotation_y(id as f32) * Vec3::X };
                    room += way * (least - near) * ROOM;
                    nudged.push(other);
                }
            });
            if self.flat {
                room = Vec3::X * room.x;
            }
            room = room.clamp_length_max(wide * ROOM);
        }
        let wanted = l.velocity * dt + room;
        let mut met: Vec<(Id, Vec3)> = Vec::new();
        let moved = if n.on("ghost") && n.is("moves", "fly") {
            wanted
        } else {
            let middle = from + Vec3::Y * tall * 0.5;
            let came = Strider { world: queries, shape: shape.clone() }.go(middle, wanted, &Gait { step, grounded: l.walk.grounded, rising, flies });
            met.extend(came.met.iter().filter_map(|(c, n)| Some((self.world.colliders.get(*c)?.user_data as u32, *n))));
            let grounded = came.grounded && !rising;
            let moved = came.at - middle;
            let Some(l) = self.lives.get_mut(&id) else { return };
            let fell = -l.velocity.y;
            if grounded && !l.walk.grounded && l.walk.airborne > 0.06 {
                self.signal(id, "landed", vec![Told::Value(fell.max(0.0).into())]);
            }
            let Some(l) = self.lives.get_mut(&id) else { return };
            if grounded {
                (l.walk.airborne, l.walk.jumped, l.walk.rising) = (0.0, 0, false);
                l.velocity.y = l.velocity.y.max(-1.0);
            } else {
                l.walk.airborne += dt;
                // A head against the ceiling.
                if wanted.y > 1e-4 && moved.y < wanted.y * 0.4 {
                    l.velocity.y = 0.0;
                }
            }
            l.walk.grounded = grounded;
            // Running into a wall takes the speed.
            l.walk.blocked = false;
            for a in [0, 2] {
                if wanted[a].abs() > 1e-4 && (moved[a] / wanted[a]) < 0.25 {
                    l.velocity[a] *= 0.5;
                    l.walk.blocked = true;
                }
            }
            moved
        };
        let mut at = from + moved + carried;
        if flat_world {
            // Nobody leaves their plane.
            at.z = self.lives[&id].spot.at.z;
        }
        // What it stands on: straight below.
        let on = if self.lives[&id].walk.grounded { self.ray(at + Vec3::Y * 0.2, Vec3::NEG_Y, 0.6, &[id], None).map(|h| h.0).filter(|o| self.lives.get(o).is_some_and(|l| l.node.kind != Kind::Body)) } else { None };
        let on = on.or_else(|| self.lives[&id].walk.grounded.then(|| met.iter().map(|m| m.0).find(|m| self.lives.get(m).is_some_and(|l| matches!(l.node.kind, Kind::Mover | Kind::Solid)))).flatten());
        let parent = self.lives[&id].node.parent;
        let base = self.lives.get(&parent).map_or(Spot::default(), |p| p.spot);
        let turn = Quat::from_rotation_y(self.lives[&id].walk.facing.to_radians());
        let push = self.lives[&id].node.number("push");
        if let Some(l) = self.lives.get_mut(&id) {
            l.walk.on = on.unwrap_or(0);
            // (So slow that nobody sees it is still.)
            const CREEP: f32 = 1e-4;
            if !mine && want == Vec3::ZERO && l.walk.grounded && (at - from).length_squared() < CREEP * CREEP {
                l.walk.still = l.walk.still.saturating_add(1);
                (l.velocity.x, l.velocity.z) = (0.0, 0.0);
            } else {
                l.walk.still = 0;
            }
            l.node.place.at = base.inward(at);
            l.spot = Spot { at, turn: if l.node.place.turn.x == 0.0 && l.node.place.turn.z == 0.0 { base.turn * turn } else { base.turn * l.node.place.spin() }, size: l.spot.size };
            if let Some(b) = self.world.bodies.get_mut(body) {
                b.set_next_kinematic_position(pose(l.spot.at, l.spot.turn));
            }
        }
        if self.mirror {
            return;
        }
        for other in nudged {
            self.meet(id, other);
        }
        for (other, normal) in met {
            self.meet(id, other);
            // Bodies in the way are pushed.
            let away = -normal.with_y(normal.y.min(0.0) * 0.2);
            let speed = want.length().max(0.5) * push;
            let Some(b) = self.lives.get(&other).filter(|l| l.node.kind == Kind::Body).and_then(|l| l.body).and_then(|b| self.world.bodies.get_mut(b)) else { continue };
            let already = g(b.linvel()).dot(away.normalize_or_zero());
            if normal.y < 0.7 && already < speed {
                // A person of 70 kg pushes a light thing along and a heavy one hardly.
                let share = 70.0 / (70.0 + b.mass());
                b.apply_impulse(v(away.normalize_or_zero() * (speed - already) * b.mass() * share * 0.35), true);
            }
        }
        if let Some(l) = self.lives.get_mut(&id) {
            l.walk.touching.retain(|_, t| {
                *t -= 1;
                *t > 0
            });
        }
    }

    /// Two that touch hear of it once, not every step.
    fn meet(&mut self, a: Id, b: Id) {
        let Some(l) = self.lives.get_mut(&a) else { return };
        if l.walk.touching.insert(b, 8).is_none() {
            let speed = l.velocity.length();
            self.signal(a, "touch", vec![Told::Node(b), Told::Value(speed.into())]);
            self.signal(b, "touch", vec![Told::Node(a), Told::Value(speed.into())]);
        }
    }

    /// Takes over where the physics has put the bodies.
    fn bodies(&mut self) {
        let mut hits: Vec<(Id, Id, f32)> = Vec::new();
        for id in &self.kinds[Kind::Body as usize] {
            let Some(l) = self.lives.get(id) else { continue };
            let Some((h, b)) = l.body.and_then(|h| Some((h, self.world.bodies.get(h)?))) else { continue };
            // What sleeps is where it was.
            if b.is_sleeping() && l.velocity == Vec3::ZERO && l.spot == l.was {
                continue;
            }
            let (at, turn, velocity) = (g(b.translation()), turn_of(b.rotation()), g(b.linvel()));
            let base = self.lives.get(&l.node.parent).map_or(Spot::default(), |p| p.spot);
            let before = l.velocity;
            let mut now = Vec::new();
            if !b.is_sleeping() {
                for c in self.world.bodies[h].colliders() {
                    for pair in self.world.contact_pairs_with(*c).filter(|p| p.has_any_active_contact()) {
                        let other = if pair.collider1 == *c { pair.collider2 } else { pair.collider1 };
                        now.extend(self.world.colliders.get(other).map(|o| o.user_data as u32));
                    }
                }
            }
            let Some(l) = self.lives.get_mut(id) else { continue };
            l.node.place.at = base.inward(at);
            l.node.place.turn = degrees(base.turn.inverse() * turn);
            l.velocity = velocity;
            let speed = before.distance(velocity);
            for o in now {
                if l.walk.touching.insert(o, 6).is_none() {
                    hits.push((*id, o, speed));
                }
            }
            l.walk.touching.retain(|_, t| {
                *t -= 1;
                *t > 0
            });
        }
        for (a, b, speed) in hits {
            self.signal(a, "touch", vec![Told::Node(b), Told::Value(speed.into())]);
            if self.lives.get(&b).is_some_and(|l| l.node.kind != Kind::Body) {
                self.signal(b, "touch", vec![Told::Node(a), Told::Value(speed.into())]);
            }
        }
    }

    /// Zones see who is in them.
    fn notice(&mut self) {
        for id in &self.of(Kind::Zone).to_vec() {
            let Some(l) = self.lives.get(id).filter(|l| !l.stale) else { continue };
            let Some(shape) = &l.shape else { continue };
            let walls = l.node.on("walls");
            // Most are empty and stay so: without anybody near there is nothing to look for.
            let round = shape.0.compute_local_bounding_sphere();
            let (middle, reach) = (l.spot.at + l.spot.turn * g(round.center()), round.radius());
            if !walls {
                /// The furthest from its place somebody can still reach into a zone.
                const ARMS: f32 = 3.0;
                let mut near = false;
                if reach < CROWD * 4.0 {
                    self.crowded(middle, reach + ARMS, |_, at| near |= at.distance(middle) < reach + ARMS);
                } else {
                    near = true;
                }
                if !near && l.inside.is_empty() {
                    continue;
                }
            }
            let only = l.node.text("only");
            let mut now: Vec<Id> = Vec::new();
            if !l.node.hidden {
                let at = pose(l.spot.at, l.spot.turn);
                let queries = self.world.query_pipeline();
                now = queries.intersect_shape(at, &*shape.0).map(|(_, c)| c.user_data as u32).filter(|o| self.lives.get(o).is_some_and(|o| {
                    (walls || matches!(o.node.kind, Kind::Walker | Kind::Body)) && (only.is_empty() || o.node.groups.contains(&only) || (walls && !matches!(o.node.kind, Kind::Walker | Kind::Body)))
                })).collect();
                now.sort();
                now.dedup();
            }
            let was = l.inside.clone();
            if was == now {
                continue;
            }
            for o in now.iter().filter(|o| !was.contains(o)) {
                self.signal(*id, "enter", vec![Told::Node(*o)]);
            }
            for o in was.iter().filter(|o| !now.contains(o) && self.lives.contains_key(o)).copied().collect::<Vec<_>>() {
                self.signal(*id, "leave", vec![Told::Node(o)]);
            }
            if let Some(l) = self.lives.get_mut(id) {
                l.inside = now;
            }
        }
    }
    /// Who is in a zone.
    pub fn inside(&self, id: Id) -> Vec<Id> {
        self.lives.get(&id).map_or(Vec::new(), |l| l.inside.iter().copied().filter(|i| self.lives.contains_key(i)).collect())
    }

    /// Whoever fell off the world comes back, if somebody plays them, or is gone.
    fn fallen(&mut self) {
        for id in &self.all_of(&[Kind::Walker, Kind::Body]) {
            let Some(l) = self.lives.get(id).filter(|l| l.spot.at.y < self.floor) else { continue };
            let owner = l.owner;
            self.signal(*id, "fell", vec![]);
            match owner {
                Some(p) if self.person(p).is_some_and(|p| p.node == *id) => {
                    self.bring(p);
                }
                // What somebody plays may be a group around what falls: then all of it begins anew.
                Some(p) if self.person(p).and_then(|p| self.lives.get(&p.node).map(|l| (p.node, l.node.kind))).is_some_and(|(top, kind)| kind == Kind::Group && self.branch(top).contains(id)) => {
                    let top = self.person(p).map_or(0, |p| p.node);
                    self.remove(top);
                    self.bring(p);
                }
                _ => {
                    // (Its script hears of it first.)
                    self.signal(*id, "#remove", vec![]);
                }
            }
        }
    }

    /// The way on foot from one place to another, around what is solid. Empty if there is none.
    pub fn path(&self, from: Vec3, to: Vec3, wide: f32, step: f32) -> Vec<Vec3> {
        crate::way::find(self, from, to, wide, step)
    }
    /// The highest ground under a place that is no more than `reach` below it.
    pub fn ground(&self, at: Vec3, reach: f32) -> Option<f32> {
        let still = |_, c: &Collider| self.lives.get(&(c.user_data as u32)).is_some_and(|l| !matches!(l.node.kind, Kind::Walker | Kind::Body));
        self.world.cast_ray(&Ray::new(v(at), v(Vec3::NEG_Y)), reach, true, QueryFilter::default().predicate(&still)).map(|(_, t)| at.y - t)
    }
    /// Whether somebody so wide and tall has room with their feet here.
    pub fn room(&self, feet: Vec3, wide: f32, tall: f32) -> bool {
        let still = |_, c: &Collider| self.lives.get(&(c.user_data as u32)).is_some_and(|l| !matches!(l.node.kind, Kind::Walker | Kind::Body | Kind::Mover)) && c.user_data & ONE_WAY == 0;
        let shape = SharedShape::capsule_y((tall * 0.5 - wide).max(0.01), wide);
        self.world.query_pipeline_with_filter(QueryFilter::default().predicate(&still)).intersect_shape(pose(feet + Vec3::Y * (tall * 0.5 + 0.08), Quat::IDENTITY), &*shape.0).next().is_none()
    }

    /// A node's words with its variables put in: `{score}` becomes what `find` says it is.
    pub fn fill(text: &str, find: impl Fn(&str) -> Option<Value>) -> String {
        let mut out = String::new();
        let mut rest = text;
        while let Some(a) = rest.find('{') {
            let Some(b) = rest[a..].find('}').map(|b| a + b) else { break };
            out.push_str(&rest[..a]);
            match find(rest[a + 1..b].trim()) {
                Some(Value::Number(n)) => out.push_str(&tidy(n)),
                Some(Value::Text(t)) => out.push_str(&t),
                Some(Value::Flag(f)) => out.push_str(if f { "YES" } else { "NO" }),
                Some(Value::Vec(p)) => out.push_str(&format!("{} {} {}", tidy(p.x), tidy(p.y), tidy(p.z))),
                _ => {}
            }
            rest = &rest[b + 1..];
        }
        out + rest
    }
}

