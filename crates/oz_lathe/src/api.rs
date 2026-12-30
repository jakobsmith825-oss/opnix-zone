//! Every function a script can call. **A new one is one entry here**: its `///` lines, its
//! arguments and what it gives, in Rust's own types, and what it does. The manual, the help in
//! the editor and completion while typing are made of the same entries.

use crate::{
    act::{self, Hold},
    doc::{Deed, Word},
    props,
    scene::{Id, Place, degrees, spin},
    script::{Cx, Said, cx, told_of, value_of},
    stage::{Person, Show, Stage, Told, cell_at},
    value::{Value, color},
};
use glam::{IVec3, Quat, Vec2, Vec3};
use mlua::{ObjectLike, FromLua, Function, IntoLua, Lua, MultiValue, Table, Value as L};

/// A node, as scripts hold it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeRef(pub Id);
/// Somebody who plays, as scripts hold them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerRef(pub u8);
/// What stands before a table that is kept as words.
const TABLE: &str = "\u{1}table:";
/// No file has a number for these.
const ENDLESS: &str = "a number that is endless, or none at all, cannot be kept";
const UNKEPT: &str = "only numbers, words, true or false, and tables of these can be kept";

/// A table as JSON. Lists stay lists.
fn packed(v: &L, deep: usize) -> mlua::Result<serde_json::Value> {
    use serde_json::Value as J;
    /// Tables in tables no deeper than this: one that holds itself would never end.
    const DEEP: usize = 12;
    if deep > DEEP {
        return wrong("this table holds itself, or too many others in each other");
    }
    Ok(match v {
        L::Boolean(b) => J::Bool(*b),
        L::Integer(n) => J::from(*n),
        L::Number(n) if !n.is_finite() => return wrong(ENDLESS),
        L::Number(n) => J::from(*n),
        L::String(s) => J::String(s.to_string_lossy()),
        L::Table(t) => {
            let long = t.raw_len();
            let pairs: Vec<(L, L)> = t.pairs::<L, L>().flatten().collect();
            if long > 0 && pairs.len() == long {
                J::Array((1..=long).map(|i| packed(&t.raw_get::<L>(i)?, deep + 1)).collect::<mlua::Result<_>>()?)
            } else {
                let mut all = serde_json::Map::new();
                for (k, v) in pairs {
                    let L::String(k) = k else { return wrong("the names in a table that is kept must be words, or it must be a list without gaps") };
                    all.insert(k.to_string_lossy(), packed(&v, deep + 1)?);
                }
                J::Object(all)
            }
        }
        _ => return wrong(UNKEPT),
    })
}
fn unpacked(lua: &Lua, v: &serde_json::Value) -> mlua::Result<L> {
    use serde_json::Value as J;
    Ok(match v {
        J::Null => L::Nil,
        J::Bool(b) => L::Boolean(*b),
        J::Number(n) => L::Number(n.as_f64().unwrap_or(0.0)),
        J::String(s) => L::String(lua.create_string(s)?),
        J::Array(all) => L::Table(lua.create_sequence_from(all.iter().map(|v| unpacked(lua, v)).collect::<mlua::Result<Vec<_>>>()?)?),
        J::Object(all) => {
            let t = lua.create_table()?;
            for (k, v) in all {
                t.raw_set(k.as_str(), unpacked(lua, v)?)?;
            }
            L::Table(t)
        }
    })
}

/// A vector, as scripts hold it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct V(pub Vec3);
/// A color: a vector, or its name or `#ff8800`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ink(pub Vec3);

impl Word for NodeRef {
    fn word() -> String {
        "Node".into()
    }
}
impl Word for PlayerRef {
    fn word() -> String {
        "Player".into()
    }
}
impl Word for V {
    fn word() -> String {
        "vector".into()
    }
}
impl Word for Ink {
    fn word() -> String {
        "color".into()
    }
}

impl IntoLua for V {
    fn into_lua(self, _: &Lua) -> mlua::Result<L> {
        Ok(L::Vector(mlua::Vector::new(self.0.x, self.0.y, self.0.z)))
    }
}
impl FromLua for V {
    fn from_lua(value: L, _: &Lua) -> mlua::Result<Self> {
        match value {
            L::Vector(v) => Ok(V(Vec3::new(v.x(), v.y(), v.z()))),
            other => Err(mlua::Error::runtime(format!("a vector is needed here, not a {}: write vec(1, 2, 3)", other.type_name()))),
        }
    }
}
impl FromLua for Ink {
    fn from_lua(value: L, lua: &Lua) -> mlua::Result<Self> {
        match &value {
            L::String(s) => {
                let s = s.to_string_lossy();
                color(&s).map(Ink).ok_or_else(|| mlua::Error::runtime(format!("there is no color {s:?}: use a name like \"gold\", or \"#ff8800\"")))
            }
            _ => V::from_lua(value, lua).map(|v| Ink(v.0)),
        }
    }
}
impl IntoLua for NodeRef {
    fn into_lua(self, lua: &Lua) -> mlua::Result<L> {
        cx(lua).handle(lua, self.0)
    }
}
impl FromLua for NodeRef {
    fn from_lua(value: L, _: &Lua) -> mlua::Result<Self> {
        if let L::UserData(u) = &value
            && let Ok(n) = u.borrow::<crate::script::Handle>()
        {
            return Ok(NodeRef(n.0));
        }
        Err(mlua::Error::runtime(format!("a node is needed here, not a {}{}", value.type_name(), if value.is_nil() { ". Was it found? Did you write `:` before the function's name?" } else { "" })))
    }
}
impl IntoLua for PlayerRef {
    fn into_lua(self, lua: &Lua) -> mlua::Result<L> {
        cx(lua).player(lua, self.0)
    }
}
impl FromLua for PlayerRef {
    fn from_lua(value: L, _: &Lua) -> mlua::Result<Self> {
        if let L::UserData(u) = &value
            && let Ok(p) = u.borrow::<crate::script::Face>()
        {
            return Ok(PlayerRef(p.0));
        }
        Err(mlua::Error::runtime(format!("a player is needed here, not a {}", value.type_name())))
    }
}

/// What every node has besides the properties of its kind. (`usual` means nothing here.)
pub const FIELDS: &[crate::doc::Prop] = props! {
    /// Where it is in the world, in metres. Change it to move it at once.
    at: crate::doc::Sort::Vec => Vec3::ZERO,
    /// How it is turned in the world, in degrees around x, y and z.
    turn: crate::doc::Sort::Vec => Vec3::ZERO,
    /// How large it is; 1 is as it was made. A single number will do.
    scale: crate::doc::Sort::Vec => Vec3::ONE,
    /// Where it is, seen from the node it stands in.
    own_at: crate::doc::Sort::Vec => Vec3::ZERO,
    /// How it is turned, seen from the node it stands in.
    own_turn: crate::doc::Sort::Vec => Vec3::ZERO,
    /// How fast a walker or a body goes, in metres a second. Change it to throw it.
    velocity: crate::doc::Sort::Vec => Vec3::ZERO,
    /// How a body turns, in degrees a second around x, y and z.
    turning: crate::doc::Sort::Vec => Vec3::ZERO,
    /// Not drawn, and nothing in it either. A hidden zone notices nobody.
    hidden: crate::doc::Sort::Flag => false,
    /// What it is called.
    name: crate::doc::Sort::Text => "",
};

/// The same, for what can only be read: name, type, what it is.
pub const READ_ONLY: &[(&str, &str, &str)] = &[
    ("kind", "string", "What it is: \"Walker\", \"Zone\"..."),
    ("parent", "Node?", "The node it stands in."),
    ("alive", "boolean", "Whether it is still there. Nothing else can be asked of one that is gone."),
    ("player", "Player?", "Whose it is, for everything in a player's scene."),
    ("grounded", "boolean", "For walkers: it stands on something."),
    ("swims", "boolean", "For walkers: it is in water, or in another tile that is `wet`."),
    ("ahead", "vector", "The way it looks, 1 long."),
    ("scene", "string", "The scene it was made from."),
    ("clock", "number", "Seconds since its movement or its time began."),
];

/// What a player has. Anything else you give one (`player.score = 3`) stays with them until the game ends.
pub const PLAYER_FIELDS: &[(&str, &str, &str)] = &[
    ("name", "string", "What they call themselves."),
    ("number", "number", "1 for whoever hosts, 2 for the next..."),
    ("color", "vector", "The color they chose."),
    ("node", "Node?", "What they are in the world. Set it to play something else: a car, a turret."),
    ("team", "number", "Their team. 0 is none."),
    ("step", "vector", "Which way they push: x is right, z is toward the viewer, at most 1 long. As the camera sees it, not the world."),
    ("way", "vector", "The same, turned into the world: where they want to go."),
    ("look", "vector", "The way they look, 1 long."),
    ("bot", "boolean", "Moved by a script."),
];

/// A function, and how it is made for a new engine.
pub struct Made {
    /// What the manual says of it.
    pub deed: Deed,
    /// Makes it.
    pub make: fn(&Lua) -> mlua::Result<Function>,
}

macro_rules! deeds {
    ($lua:ident, $cx:ident; $($home:literal $method:literal { $($(#[doc = $about:literal])+ fn $name:ident($($arg:ident: $t:ty),* $(,)?) -> $gives:ty $body:block)* })*) => {
        vec![$($(Made {
            deed: Deed {
                home: $home, name: stringify!($name).trim_start_matches("r#"), about: concat!($($about, "\n"),+).trim_ascii(), gives: <$gives as Word>::word(), method: $method,
                args: { let all: Vec<(&'static str, String)> = vec![$((stringify!($arg), <$t as Word>::word())),*]; all.into_iter().skip($method as usize).collect() },
            },
            make: |lua| lua.create_function(#[allow(unused_variables)] |$lua: &Lua, ($($arg,)*): ($($t,)*)| -> mlua::Result<$gives> { let $cx = cx($lua); $body }),
        }),*),*]
    };
}

fn wrong<T>(text: impl Into<String>) -> mlua::Result<T> {
    Err(mlua::Error::runtime(text.into()))
}

/// Runs something with one node; an error if it is gone.
/// The model a node is, or has in it.
fn modeled(cx: &Cx, node: NodeRef) -> mlua::Result<crate::scene::Id> {
    let s = cx.stage.borrow();
    if !s.lives.contains_key(&node.0) { return wrong("this node is gone (ask node.alive first)") }
    s.model_in(node.0).ok_or_else(|| mlua::Error::runtime("there is no Model in this node"))
}
/// Whether a model has a limb of this name; none is all of it.
fn limbed(m: &crate::model::Model, name: &str, limb: &str) -> mlua::Result<()> {
    if limb.is_empty() || m.limbs.iter().any(|l| l.name == limb) { return Ok(()) }
    wrong(format!("the model {name:?} has no limb {limb:?}. It has: {}", m.limbs.iter().map(|l| l.name.as_str()).collect::<Vec<_>>().join(", ")))
}
/// A place, or where a node is.
fn place_of(cx: &Cx, lua: &Lua, to: Option<L>) -> mlua::Result<Option<Vec3>> {
    match to {
        None | Some(L::Nil) => Ok(None),
        Some(v @ L::Vector(_)) => Ok(Some(V::from_lua(v, lua)?.0)),
        Some(v) => of(cx, NodeRef::from_lua(v, lua)?, |l| Some(l.spot.at)),
    }
}
/// A limb of a model is held like this from now on, or let go.
fn hold(cx: &Cx, model: NodeRef, limb: &str, how: &str, new: Option<Hold>) -> mlua::Result<()> {
    let id = modeled(cx, model)?;
    let mut s = cx.stage.borrow_mut();
    let name = s.lives[&id].node.text("model");
    if let Some(m) = s.project.models.get(&name) { limbed(m, &name, limb)? }
    let mut all = act::holds(&s.lives[&id].node.text("pose"));
    all.retain(|(l, h)| l != limb || h.word() != how);
    all.extend(new.map(|h| (limb.to_string(), h)));
    s.set(id, "pose", act::written(&all).into());
    Ok(())
}
fn of<T>(cx: &Cx, n: NodeRef, f: impl FnOnce(&crate::stage::Live) -> T) -> mlua::Result<T> {
    let stage = cx.stage.borrow();
    stage.lives.get(&n.0).map(f).ok_or_else(|| mlua::Error::runtime("this node is gone (ask node.alive first)"))
}

/// A scene has to be there before it is asked for.
fn known(cx: &Cx, scene: &str) -> mlua::Result<()> {
    if cx.stage.borrow().project.scenes.contains_key(scene) { Ok(()) } else { wrong(format!("there is no scene {scene:?}")) }
}

/// All of them. Called once for each engine, and by the manual.
pub fn all() -> Vec<Made> {
    deeds! { lua, cx;
        "" false {
            /// A vector: right, up, and toward the viewer. `v.x`, `v + w`, `v * 2` work as one would think.
            fn vec(x: Option<f32>, y: Option<f32>, z: Option<f32>) -> V { Ok(V(Vec3::new(x.unwrap_or(0.0), y.unwrap_or(0.0), z.unwrap_or(0.0)))) }
            /// A color from its name or from `#ff8800`; or from red, green and blue, each 0 to 1.
            fn color(name: L, green: Option<f32>, blue: Option<f32>) -> V {
                Ok(V(match (&name, green, blue) {
                    (L::Number(_) | L::Integer(_), Some(g), Some(b)) => Vec3::new(name.as_f32().unwrap_or(0.0), g, b),
                    _ => Ink::from_lua(name, lua)?.0,
                }))
            }
            /// A number between two, by chance. `random(6)` is a whole one from 1 to 6; `random()` is between 0 and 1.
            fn random(from: Option<f32>, to: Option<f32>) -> f32 {
                let mut stage = cx.stage.borrow_mut();
                Ok(match (from, to) {
                    (Some(a), Some(b)) => stage.dice.range(a.min(b), a.max(b)),
                    (Some(n), None) => stage.dice.below(n.clamp(1.0, 1e9) as usize) as f32 + 1.0,
                    _ => stage.dice.unit(),
                })
            }
            /// True so often: `chance(0.25)` one time in four.
            fn chance(share: f32) -> bool { Ok(cx.stage.borrow_mut().dice.chance(share)) }
            /// One of a list, by chance.
            fn pick(list: Table) -> L {
                let n = list.raw_len();
                if n == 0 { return Ok(L::Nil) }
                let i = cx.stage.borrow_mut().dice.below(n);
                list.raw_get(i + 1)
            }
            /// Between two numbers or vectors: 0 is the first, 1 the second.
            fn lerp(from: L, to: L, share: f32) -> L {
                match (&from, &to) {
                    (L::Vector(_), L::Vector(_)) => V(V::from_lua(from, lua)?.0.lerp(V::from_lua(to, lua)?.0, share)).into_lua(lua),
                    _ => { let (a, b) = (f32::from_lua(from, lua)?, f32::from_lua(to, lua)?); (a + (b - a) * share).into_lua(lua) }
                }
            }
            /// From one number or vector toward another, by no more than so much. Good in `tick`: `x = approach(x, 10, speed * dt)`.
            fn approach(from: L, to: L, most: f32) -> L {
                match (&from, &to) {
                    (L::Vector(_), L::Vector(_)) => { let (a, b) = (V::from_lua(from, lua)?.0, V::from_lua(to, lua)?.0); V(a.move_towards(b, most.max(0.0))).into_lua(lua) }
                    _ => { let (a, b) = (f32::from_lua(from, lua)?, f32::from_lua(to, lua)?); (a + (b - a).clamp(-most.abs(), most.abs())).into_lua(lua) }
                }
            }
            /// A soft hilly number from 0 to 1 for a place: near places give near numbers.
            fn noise(x: f32, y: Option<f32>, z: Option<f32>) -> f32 { Ok(oz_core::noise::value3(Vec3::new(x, y.unwrap_or(0.0), z.unwrap_or(0.0))) * 0.5 + 0.5) }
            /// Everyone who plays.
            fn players() -> Vec<PlayerRef> { Ok(cx.stage.borrow().people.iter().map(|p| PlayerRef(p.id)).collect()) }
            /// Runs something beside everything else. It may `wait`. What stands behind its name is given to it.
            /// `run(open, door)`
            fn run(what: Function, with: MultiValue) -> () { let me = cx.now.get(); cx.launch(lua, me, what, with); Ok(()) }
            /// The functions of another script, for what several share: `local tools = use("tools")`.
            fn r#use(name: String) -> Table { cx.library(lua, &name) }
            /// Writes into the OUTPUT below the view, to see what is going on.
            fn print(things: MultiValue) -> () {
                let words = things.iter().map(|t| match t { L::Vector(v) => format!("({}, {}, {})", crate::value::tidy(v.x()), crate::value::tidy(v.y()), crate::value::tidy(v.z())), t => t.to_string().unwrap_or_else(|_| "?".into()) }).collect::<Vec<_>>().join(" ");
                cx.say(Said::plain(words));
                Ok(())
            }
        }
        "world" false {
            /// Puts a scene into the world, or into a node. Gives the new node; its `start` has run.
            /// `world.spawn("bullet", self.at + self.ahead)`
            fn spawn(scene: String, at: Option<V>, inside: Option<NodeRef>) -> NodeRef {
                known(&cx, &scene)?;
                if at.as_ref().is_some_and(|a| !a.0.is_finite()) { return wrong("that is no place: one of its numbers is endless, or none at all") }
                if inside.as_ref().is_some_and(|n| !cx.stage.borrow().lives.contains_key(&n.0)) { return wrong("what it should be put into is gone") }
                let new = { let mut s = cx.stage.borrow_mut(); let top = inside.map_or(s.top, |n| n.0); s.grow(&scene, Place { at: at.map_or(Vec3::ZERO, |a| a.0), ..Place::default() }, top, None, 0) };
                let Some(new) = new else { return wrong("there are too many nodes already") };
                cx.born(lua);
                Ok(NodeRef(new))
            }
            /// The first node of that name.
            fn find(name: String) -> Option<NodeRef> { Ok(cx.stage.borrow().find(0, &name).map(NodeRef)) }
            /// All nodes of a group. `for _, enemy in world.all("enemies") do ... end`
            fn all(group: String) -> Vec<NodeRef> { Ok(cx.stage.borrow().group(&group).into_iter().map(NodeRef).collect()) }
            /// Walkers and bodies within so many metres of a place, nearest first. If you name a group: all of that group, levers and doors too.
            fn near(at: V, far: f32, group: Option<String>) -> Vec<NodeRef> {
                let s = cx.stage.borrow();
                Ok(s.around(at.0, far, group.as_deref()).into_iter().map(NodeRef).collect())
            }
            /// What a straight line first meets: `{node, at, normal, far}`, or nothing. The one who asks is not in the way.
            /// `local hit = world.ray(self.at, self.ahead, 50)`
            fn ray(from: V, way: V, far: Option<f32>, group: Option<String>) -> Option<Table> {
                let s = cx.stage.borrow();
                // Neither the one who asks nor whatever it is part of.
                let me = cx.now.get();
                let root = s.lives.get(&me).and_then(|l| l.owner).and_then(|o| s.person(o)).map_or(me, |p| p.node);
                let Some((id, d, normal)) = s.ray(from.0, way.0, far.unwrap_or(1000.0), &s.branch(root), group.as_deref()) else { return Ok(None) };
                drop(s);
                let t = lua.create_table()?;
                t.set("node", NodeRef(id))?;
                t.set("at", V(from.0 + way.0.normalize_or_zero() * d))?;
                t.set("normal", V(normal))?;
                t.set("far", d)?;
                Ok(Some(t))
            }
            /// How high the ground is below a place, if there is any within 200 metres.
            fn ground(at: V) -> Option<f32> { Ok(cx.stage.borrow().ground(at.0, 200.0)) }
            /// Seconds since this scene began.
            fn time() -> f32 { Ok(cx.stage.borrow().time) }
            /// How fast time goes, for slow motion: 1 is as usual, 0.3 is slow.
            fn pace(speed: f32) -> () { cx.stage.borrow_mut().pace = speed.clamp(0.0, 4.0); Ok(()) }
            /// Goes to another scene, everybody.
            fn go(scene: String) -> () { known(&cx, &scene)?; cx.stage.borrow_mut().go_to = Some(scene); Ok(()) }
            /// Begins this scene anew.
            fn again() -> () { let mut s = cx.stage.borrow_mut(); s.go_to = Some(s.scene.clone()); Ok(()) }
        }
        "game" false {
            /// Wins the game, for everybody, with some words about it.
            fn win(words: Option<String>) -> () { cx.stage.borrow_mut().finish(true, words.unwrap_or_else(|| "YOU MADE IT".into())); Ok(()) }
            /// Loses the game, for everybody, with some words about it.
            fn lose(words: Option<String>) -> () { cx.stage.borrow_mut().finish(false, words.unwrap_or_else(|| "NOT THIS TIME".into())); Ok(()) }
            /// A player moved by a script, to fill empty places. Gives them: `bot:push(way)`, `bot:press("jump")`.
            fn bot(name: Option<String>, color: Option<Ink>) -> PlayerRef {
                let id = {
                    let mut s = cx.stage.borrow_mut();
                    let Some(id) = (64..=250u8).find(|i| s.person(*i).is_none()) else { return wrong("there are too many players") };
                    let mut p = Person::new(id, &name.unwrap_or_else(|| format!("BOT {}", id - 63)), color.map_or(Vec3::new(0.6, 0.65, 0.75), |c| c.0));
                    p.bot = true;
                    s.join(p);
                    id
                };
                cx.born(lua);
                Ok(PlayerRef(id))
            }
        }
        "sound" false {
            /// Plays a sound: from a place, or everywhere if you name none. Volume and pitch are 1 as made.
            /// `sound.play("coin", self.at)`
            fn play(name: String, at: Option<V>, volume: Option<f32>, pitch: Option<f32>) -> () {
                let mut s = cx.stage.borrow_mut();
                if !s.project.sounds.contains_key(&name) { return wrong(format!("there is no sound {name:?}")) }
                s.tell(None, Show::Sound(name, at.map(|a| a.0), volume.unwrap_or(1.0), pitch.unwrap_or(1.0)));
                Ok(())
            }
            /// Changes the song. `""` is silence.
            fn song(name: String) -> () {
                let mut s = cx.stage.borrow_mut();
                if !name.is_empty() && !s.project.songs.contains_key(&name) { return wrong(format!("there is no song {name:?}")) }
                s.tell(None, Show::Song(name));
                Ok(())
            }
            /// How much of the song's drums and bass is heard: 0 is calm, 1 is a fight.
            fn heat(share: f32) -> () { cx.stage.borrow_mut().tell(None, Show::Heat(share.clamp(0.0, 1.0))); Ok(()) }
        }
        "fx" false {
            /// Sparks that fly apart.
            fn burst(at: V, color: Option<Ink>, many: Option<f32>, speed: Option<f32>) -> () { cx.stage.borrow_mut().tell(None, Show::Burst(at.0, color.map_or(Vec3::new(1.0, 0.8, 0.4), |c| c.0), many.unwrap_or(24.0).clamp(0.0, 300.0) as u16, speed.unwrap_or(5.0))); Ok(()) }
            /// Fire, smoke and pieces, so many metres large. The view shakes for those who are near.
            fn blast(at: V, size: Option<f32>, color: Option<Ink>) -> () { cx.stage.borrow_mut().tell(None, Show::Blast(at.0, color.map_or(Vec3::new(1.0, 0.55, 0.2), |c| c.0), size.unwrap_or(2.0).clamp(0.1, 40.0))); Ok(()) }
            /// Words that rise from a place and fade: how hard a hit was, what was found.
            fn words(at: V, words: String, color: Option<Ink>) -> () { cx.stage.borrow_mut().tell(None, Show::Words(at.0, words.chars().take(60).collect(), color.map_or(Vec3::ONE, |c| c.0))); Ok(()) }
            /// A puff of dust or smoke.
            fn puff(at: V, color: Option<Ink>, many: Option<f32>, size: Option<f32>) -> () { cx.stage.borrow_mut().tell(None, Show::Puff(at.0, color.map_or(Vec3::splat(0.6), |c| c.0), many.unwrap_or(8.0).clamp(0.0, 100.0) as u16, size.unwrap_or(0.4))); Ok(()) }
            /// A ring of light that runs outward so far.
            fn ring(at: V, color: Option<Ink>, far: Option<f32>) -> () { cx.stage.borrow_mut().tell(None, Show::Hoop(at.0, color.map_or(Vec3::ONE, |c| c.0), far.unwrap_or(2.0))); Ok(()) }
            /// Lightning from one place to another.
            fn bolt(from: V, to: V, color: Option<Ink>) -> () { cx.stage.borrow_mut().tell(None, Show::Bolt(from.0, to.0, color.map_or(Vec3::new(0.5, 0.8, 1.0), |c| c.0), true)); Ok(()) }
            /// A straight line of light, there and gone: a shot, a laser.
            fn beam(from: V, to: V, color: Option<Ink>) -> () { cx.stage.borrow_mut().tell(None, Show::Bolt(from.0, to.0, color.map_or(Vec3::new(1.0, 0.8, 0.4), |c| c.0), false)); Ok(()) }
            /// A ball of light, there and gone.
            fn flash(at: V, color: Option<Ink>, size: Option<f32>) -> () { cx.stage.borrow_mut().tell(None, Show::Flare(at.0, color.map_or(Vec3::ONE, |c| c.0), size.unwrap_or(1.0))); Ok(()) }
        }
        "screen" false {
            /// A line of words in the middle of everybody's screen for a few seconds.
            fn say(words: String, color: Option<Ink>) -> () { cx.stage.borrow_mut().tell(None, Show::Toast(words, color.map_or(Vec3::ONE, |c| c.0))); Ok(()) }
            /// The view shakes, for everybody: 0.2 is a knock, 1 is an earthquake.
            fn shake(hard: f32) -> () { cx.stage.borrow_mut().tell(None, Show::Shake(hard.clamp(0.0, 2.0))); Ok(()) }
            /// The whole screen lights up for a moment.
            fn flash(color: Option<Ink>, strong: Option<f32>) -> () { cx.stage.borrow_mut().tell(None, Show::Flash(color.map_or(Vec3::ONE, |c| c.0), strong.unwrap_or(0.4).clamp(0.0, 0.8))); Ok(()) }
        }
        "save" false {
            /// Keeps something for the next time this game is played: a number, words, yes and no, or a table of these.
            /// `save.set("bag", { gold = 12, things = { "sword", "key" } })`
            fn set(name: String, value: L) -> () {
                let v = match &value {
                    L::Nil => None,
                    L::Table(_) => Some(Value::Text(format!("{TABLE}{}", packed(&value, 0)?))),
                    v => Some(value_of(v).filter(|v| matches!(v, Value::Number(_) | Value::Text(_) | Value::Flag(_))).ok_or_else(|| mlua::Error::runtime(UNKEPT))?),
                };
                if matches!(v, Some(Value::Number(n)) if !n.is_finite()) { return wrong(ENDLESS) }
                let mut saves = cx.saves.borrow_mut();
                match v { Some(v) => saves.0.insert(name, v), None => saves.0.remove(&name) };
                saves.1 = true;
                Ok(())
            }
            /// What was kept, or `usual` if there is nothing yet.
            fn get(name: String, usual: Option<L>) -> L {
                let v = cx.saves.borrow().0.get(&name).cloned();
                match v {
                    Some(Value::Text(t)) if t.starts_with(TABLE) => unpacked(lua, &serde_json::from_str(&t[TABLE.len()..]).unwrap_or_default()),
                    Some(v) => told_of(lua, v),
                    None => Ok(usual.unwrap_or(L::Nil)),
                }
            }
            /// Keeps a number if it is higher than the one kept. True if it was: a new best.
            fn best(name: String, value: f32) -> bool {
                if !value.is_finite() { return wrong(ENDLESS) }
                let mut saves = cx.saves.borrow_mut();
                let better = saves.0.get(&name).is_none_or(|v| v.number() < value);
                if better { saves.0.insert(name, value.into()); saves.1 = true; }
                Ok(better)
            }
        }
        "Node" true {
            /// The first node of that name inside this one.
            fn find(node: NodeRef, name: String) -> Option<NodeRef> { Ok(cx.stage.borrow().find(node.0, &name).map(NodeRef)) }
            /// What stands directly in it.
            fn kids(node: NodeRef) -> Vec<NodeRef> { of(&cx, node, |l| l.kids.iter().map(|k| NodeRef(*k)).collect()) }
            /// Whether it is of that group.
            fn is(node: NodeRef, group: String) -> bool { Ok(cx.stage.borrow().lives.get(&node.0).is_some_and(|l| l.node.groups.contains(&group))) }
            /// Puts it into a group, or takes it out with `false`.
            fn join(node: NodeRef, group: String, yes: Option<bool>) -> () {
                cx.stage.borrow_mut().enlist(node.0, &group, yes.unwrap_or(true));
                Ok(())
            }
            /// Takes it out of the world, with everything in it; after so many seconds, if you say.
            fn remove(node: NodeRef, after: Option<f32>) -> () {
                match after.filter(|a| *a > 0.0) {
                    Some(a) => cx.later(a, node.0, true, None),
                    None => cx.stage.borrow_mut().remove(node.0),
                }
                Ok(())
            }
            /// How far it is to a place or to another node, in metres.
            fn far(node: NodeRef, to: L) -> f32 {
                let to = match &to { L::Vector(_) => V::from_lua(to, lua)?.0, _ => of(&cx, NodeRef::from_lua(to, lua)?, |l| l.spot.at)? };
                of(&cx, node, |l| l.spot.at.distance(to))
            }
            /// The way to a place or another node, 1 long.
            fn toward(node: NodeRef, to: L) -> V {
                let to = match &to { L::Vector(_) => V::from_lua(to, lua)?.0, _ => of(&cx, NodeRef::from_lua(to, lua)?, |l| l.spot.at)? };
                of(&cx, node, |l| V((to - l.spot.at).normalize_or_zero()))
            }
            /// A place seen from this node, in the world: `self:out(vec(0, 1, -2))` is one up and two ahead of it.
            fn out(node: NodeRef, place: V) -> V { of(&cx, node, |l| V(l.spot.point(place.0))) }
            /// Turns it to look at a place or another node; only around, unless `up` is true.
            fn look_at(node: NodeRef, to: L, up: Option<bool>) -> () {
                let to = match &to { L::Vector(_) => V::from_lua(to, lua)?.0, _ => of(&cx, NodeRef::from_lua(to, lua)?, |l| l.spot.at)? };
                let way = to - of(&cx, node, |l| l.spot.at)?;
                let yaw = (-way.x).atan2(-way.z);
                let pitch = if up.unwrap_or(false) { way.y.atan2(way.with_y(0.0).length()) } else { 0.0 };
                if way.length() > 1e-4 { cx.stage.borrow_mut().put(node.0, None, Some(Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch))); }
                Ok(())
            }
            /// Pushes a walker or a body: metres a second it gets at once. At a place, a body turns with it.
            fn push(node: NodeRef, by: V, at: Option<V>) -> () { cx.stage.borrow_mut().shove(node.0, by.0, at.map(|a| a.0)); Ok(()) }
            /// Changes something over time: where it is, a number, a color. `how` is "smooth", "in", "out", "bounce", "spring" or "straight".
            /// `door:tween("own_at", vec(0, 3, 0), 0.8, "bounce")`
            fn tween(node: NodeRef, what: String, to: L, seconds: f32, how: Option<String>) -> () {
                let from = node.into_lua(lua)?.as_userdata().ok_or_else(|| mlua::Error::runtime("gone"))?.get::<L>(what.as_str())?;
                let to = match (&from, &to) { (L::Vector(_), L::String(_)) => V(Ink::from_lua(to, lua)?.0).into_lua(lua)?, _ => to };
                let (Some(a), Some(b)) = (value_of(&from), value_of(&to)) else { return wrong(format!("{what} cannot be changed bit by bit")) };
                if std::mem::discriminant(&a) != std::mem::discriminant(&b) || !matches!(a, Value::Number(_) | Value::Vec(_)) { return wrong(format!("{what} is a {}, and that is a {}", from.type_name(), to.type_name())) }
                let how = how.unwrap_or_else(|| "smooth".into());
                if !["smooth", "in", "out", "bounce", "spring", "straight"].contains(&how.as_str()) { return wrong(format!("nothing moves like {how:?}")) }
                cx.glide(node.0, what, a, b, seconds, how);
                Ok(())
            }
            /// Calls a function after so many seconds, unless this node is gone by then.
            fn after(node: NodeRef, seconds: f32, what: Function) -> () { cx.later(seconds, node.0, false, Some((what, 0.0))); Ok(()) }
            /// Calls a function again and again, as long as this node is there. It ends when the function gives `false`.
            fn every(node: NodeRef, seconds: f32, what: Function) -> () { cx.later(seconds, node.0, false, Some((what, seconds.max(1.0 / 60.0)))); Ok(()) }
            /// Calls a function whenever that happens to this node: a signal of its kind, or one a script sends.
            /// `button:on("enter", function(who) ... end)`
            fn on(node: NodeRef, signal: String, what: Function) -> () { cx.hears.borrow_mut().entry((node.0, signal)).or_default().push((cx.now.get(), what)); Ok(()) }
            /// Tells whoever listens that something happened to this node.
            fn send(node: NodeRef, signal: String, with: MultiValue) -> () { cx.dispatch(lua, node.0, &signal, with); Ok(()) }
        }
        "Walker" true {
            /// Walks that way: at most 1 long, times its speed. It goes on until told otherwise. For enemies, and for `moves = "script"`.
            fn walk(walker: NodeRef, way: V) -> () { if let Some(l) = cx.stage.borrow_mut().lives.get_mut(&walker.0) { l.walk.push = if way.0.is_finite() { way.0.clamp_length_max(1.0) } else { Vec3::ZERO }; l.walk.path.clear(); } Ok(()) }
            /// Finds its own way to a place, around walls and up stairs. `arrived` is called there. False if there is none.
            fn go(walker: NodeRef, to: V) -> bool {
                let mut s = cx.stage.borrow_mut();
                let Some(l) = s.lives.get(&walker.0) else { return Ok(false) };
                let path = if l.node.is("moves", "fly") { vec![to.0] } else { s.path(l.spot.at, to.0, l.node.number("wide"), l.node.number("step")) };
                let found = path.last().is_some_and(|p| p.distance(to.0) < 2.0);
                if let Some(l) = s.lives.get_mut(&walker.0) { l.walk.path = path; l.walk.push = Vec3::ZERO; }
                Ok(found)
            }
            /// Stands still.
            fn stop(walker: NodeRef) -> () { if let Some(l) = cx.stage.borrow_mut().lives.get_mut(&walker.0) { l.walk.path.clear(); l.walk.push = Vec3::ZERO; } Ok(()) }
            /// Jumps, if it stands or has a jump left; so high, if you say. With `anyway` it jumps in the air as well.
            fn jump(walker: NodeRef, high: Option<f32>, anyway: Option<bool>) -> bool { Ok(cx.stage.borrow_mut().jump(walker.0, high, anyway.unwrap_or(false))) }
        }
        "Model" true {
            /// Plays a movement over the one it makes, once, or until `halt` if it goes round. With a limb only that one
            /// and what hangs from it move: an arm strikes while the legs go on walking. Can be asked of anything with a model in it.
            /// `self:play("attack", "arm_right")`
            fn play(model: NodeRef, clip: String, limb: Option<String>, pace: Option<f32>) -> () {
                let (id, limb) = (modeled(&cx, model)?, limb.unwrap_or_default());
                let mut s = cx.stage.borrow_mut();
                let name = s.lives[&id].node.text("model");
                if let Some(m) = s.project.models.get(&name) {
                    if !m.clips.iter().any(|c| c.name == clip) { return wrong(format!("the model {name:?} has no movement {clip:?}. It has: {}", m.clips.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", "))) }
                    limbed(m, &name, &limb)?;
                }
                s.play(id, &clip, &limb, pace.unwrap_or(1.0).clamp(0.01, 20.0));
                Ok(())
            }
            /// Stops with what `play` began; with all of it, if none is named.
            fn halt(model: NodeRef, clip: Option<String>) -> () { let id = modeled(&cx, model)?; cx.stage.borrow_mut().halt(id, &clip.unwrap_or_default()); Ok(()) }
            /// A hand or a foot goes to a place or another node and stays there, and the arm or leg bends with it. Without a place it lets go.
            /// `self:reach("hand_left", lever.at)`
            fn reach(model: NodeRef, limb: String, to: Option<L>) -> () { let to = place_of(&cx, lua, to)?; hold(&cx, model, &limb, "reach", to.map(Hold::Reach)) }
            /// Turns a head or a turret to look at a place or another node, as far as a neck can. Without a place it looks ahead again.
            /// `self:aim("head", player.at)`
            fn aim(model: NodeRef, limb: String, to: Option<L>) -> () { let to = place_of(&cx, lua, to)?; hold(&cx, model, &limb, "look", to.map(Hold::Look)) }
            /// Turns a limb further than its movement does, in degrees around x, y and z: a jaw, a tail, a hatch. Without a number it lets go.
            /// `self:bend("tail", vec(0, math.sin(time * 6) * 20, 0))`
            fn bend(model: NodeRef, limb: String, by: Option<V>) -> () { hold(&cx, model, &limb, "turn", by.map(|t| Hold::Turn(t.0))) }
            /// Where the far end of a limb is in the world: the hand of an arm, the end of a barrel.
            fn limb_at(model: NodeRef, limb: String) -> V {
                let id = modeled(&cx, model)?;
                let s = cx.stage.borrow();
                let name = s.lives[&id].node.text("model");
                if let Some(m) = s.project.models.get(&name) { limbed(m, &name, &limb)? }
                Ok(V(s.limb_at(id, &limb).unwrap_or(s.lives[&id].spot.at)))
            }
        }
        "Zone" true {
            /// Who is in it now.
            fn inside(zone: NodeRef) -> Vec<NodeRef> { Ok(cx.stage.borrow().inside(zone.0).into_iter().map(NodeRef).collect()) }
        }
        "Grid" true {
            /// Lays a tile into a cell, by its name; the cell is counted in whole numbers.
            fn put(grid: NodeRef, cell: V, tile: String, turns: Option<f32>) -> () {
                let mut s = cx.stage.borrow_mut();
                let Some(l) = s.lives.get(&grid.0) else { return Ok(()) };
                let i = tile_of(&s, l, &tile)?;
                s.lay(grid.0, whole(cell.0), Some((i, turns.unwrap_or(0.0) as i32 as u8 & 3)));
                Ok(())
            }
            /// Takes away what is in a cell.
            fn take(grid: NodeRef, cell: V) -> () { cx.stage.borrow_mut().lay(grid.0, whole(cell.0), None); Ok(()) }
            /// The name of the tile in a cell, if there is one.
            fn tile(grid: NodeRef, cell: V) -> Option<String> {
                let s = cx.stage.borrow();
                let at = whole(cell.0);
                Ok(s.lives.get(&grid.0).and_then(|l| { let t = l.laid.as_ref()?.get(cell_at(at)?)?; s.project.tiles_of(&l.node.text("tiles")).tiles.get(t.0 as usize).map(|t| t.name.clone()) }))
            }
            /// The quarter turns of the tile in a cell.
            fn turns(grid: NodeRef, cell: V) -> f32 { of(&cx, grid, |l| cell_at(whole(cell.0)).and_then(|c| l.laid.as_ref()?.get(c)).map_or(0.0, |t| t.1 as f32)) }
            /// Lays every cell between two corners; without a tile it takes them. With `over` only those that hold
            /// that tile; `""` is those that are empty. Gives how many are different now. For whole worlds: what is
            /// filled in is solid and lit a moment after the last of it.
            /// `grid:fill(vec(0, 0, 0), vec(63, 10, 63), "stone")`
            fn fill(grid: NodeRef, from: V, to: V, tile: Option<String>, over: Option<String>) -> f32 {
                let mut s = cx.stage.borrow_mut();
                let Some(l) = s.lives.get(&grid.0) else { return Ok(0.0) };
                let tile = tile.map(|t| tile_of(&s, l, &t)).transpose()?.map(|t| (t, 0));
                let over = over.map(|t| if t.is_empty() { Ok(None) } else { tile_of(&s, l, &t).map(Some) }).transpose()?;
                Ok(s.fill_cells(grid.0, whole(from.0), whole(to.0), tile, |_, there| over.is_none_or(|o| there.map(|t| t.0) == o)) as f32)
            }
            /// The same where a soft hilly number is higher than `above`, 0 to 1: caves, veins of ore. Hills are
            /// `large` cells wide; with another `seed` they lie elsewhere. `flat` makes them so many times lower than wide.
            /// `grid:vein(low, high, "coal", { over = "stone", above = 0.8, large = 5, seed = 3 })`
            fn vein(grid: NodeRef, from: V, to: V, tile: Option<String>, how: Option<mlua::Table>) -> f32 {
                let ask = |name: &str| how.as_ref().map(|h| h.get::<Option<f32>>(name)).transpose().map(Option::flatten);
                let (above, large, seed, flat) = (ask("above")?.unwrap_or(0.7), ask("large")?.unwrap_or(8.0).max(0.5), ask("seed")?.unwrap_or(0.0), ask("flat")?.unwrap_or(1.0).max(0.01));
                let over = how.as_ref().map(|h| h.get::<Option<String>>("over")).transpose()?.flatten();
                let mut s = cx.stage.borrow_mut();
                let Some(l) = s.lives.get(&grid.0) else { return Ok(0.0) };
                let tile = tile.map(|t| tile_of(&s, l, &t)).transpose()?.map(|t| (t, 0));
                let over = over.map(|t| if t.is_empty() { Ok(None) } else { tile_of(&s, l, &t).map(Some) }).transpose()?;
                // (Far apart, so that two seeds have nothing in common.)
                let off = Vec3::new(seed * 131.7, seed * 57.3, seed * 211.9);
                Ok(s.fill_cells(grid.0, whole(from.0), whole(to.0), tile, |at, there| over.is_none_or(|o| there.map(|t| t.0) == o) && {
                    let p = at.as_vec3() * Vec3::new(1.0, flat, 1.0) / large + off;
                    oz_core::noise::value3(p) * 0.35 + oz_core::noise::value3(p * 2.1 + 17.0) * 0.15 + 0.5 > above
                }) as f32)
            }
            /// How high the highest solid cell of a column is; its `y`. Nothing if there is none.
            fn top(grid: NodeRef, x: f32, z: f32) -> Option<f32> {
                let s = cx.stage.borrow();
                let Some(l) = s.lives.get(&grid.0) else { return Ok(None) };
                let set = s.project.tiles_of(l.node.word("tiles"));
                Ok(cell_at(whole(Vec3::new(x, 0.0, z))).and_then(|c| l.laid.as_ref()?.top(c[0], c[2], |t| set.tiles.get(t as usize).is_some_and(|t| t.solid))).map(|y| y as f32))
            }
            /// How bright it is in a cell of a grid that is `lit`, 0 to 1: from lamps and what else shines, and from the sky.
            /// (By night the sky is as open as by day; ask it what time it is.)
            /// `local lamps, sky = grid:light(cell)`
            fn light(grid: NodeRef, cell: V) -> (f32, f32) { of(&cx, grid, |l| cell_at(whole(cell.0)).zip(l.light.as_ref()).map_or((0.0, 1.0), |(c, light)| { let (lamps, sky) = light.seen(c); (lamps.max_element(), sky) })) }
            /// The first cell a straight line meets, water aside: `{cell, before, tile, far, at}`, or nothing. `before` is the empty one
            /// in front of it, where something can be laid.
            /// `local hit = grid:ray(eye, player.look, 5)`
            fn ray(grid: NodeRef, from: V, way: V, far: Option<f32>) -> Option<mlua::Table> {
                let s = cx.stage.borrow();
                let Some((cell, before, far)) = s.cell_ray(grid.0, from.0, way.0, far.unwrap_or(100.0).min(1000.0)) else { return Ok(None) };
                let l = &s.lives[&grid.0];
                let t = lua.create_table()?;
                t.set("cell", V(cell.as_vec3()))?;
                t.set("before", V(before.as_vec3()))?;
                t.set("far", far)?;
                t.set("at", V(from.0 + way.0.normalize_or_zero() * far))?;
                t.set("tile", cell_at(cell).and_then(|c| l.laid.as_ref()?.get(c)).and_then(|c| s.project.tiles_of(l.node.word("tiles")).tiles.get(c.0 as usize).map(|t| t.name.clone())))?;
                Ok(Some(t))
            }
            /// Remembers all of it as it is now. `pack` then only writes down what has changed since.
            fn mark(grid: NodeRef) -> () { if let Some(l) = cx.stage.borrow_mut().lives.get_mut(&grid.0) { l.base = l.laid.clone().unwrap_or_default() } Ok(()) }
            /// What is different since `mark`, or since the game was made, in letters: to be kept with `save.set`.
            fn pack(grid: NodeRef) -> String { of(&cx, grid, |l| l.laid.as_ref().map_or(String::new(), |now| crate::laid::write(now, now.unlike(&l.base)))) }
            /// Puts back what `pack` has given. False if that is damaged.
            fn unpack(grid: NodeRef, words: String) -> bool {
                let Some(pieces) = crate::laid::parse(&words) else { return Ok(false) };
                cx.stage.borrow_mut().replace(grid.0, pieces);
                Ok(true)
            }
            /// The cell a place of the world is in.
            fn cell(grid: NodeRef, at: V) -> V { of(&cx, grid, |l| V((l.spot.inward(at.0) / l.node.number("cell")).floor())) }
            /// The middle of a cell, in the world.
            fn middle(grid: NodeRef, cell: V) -> V { of(&cx, grid, |l| V(l.spot.point((cell.0 + 0.5) * l.node.number("cell")))) }
            /// All cells of a tile. With a cell and how far: only those around it, the nearest first.
            /// `local ore = grid:all("iron", grid:cell(self.at), 12)[1]`
            fn all(grid: NodeRef, tile: String, near: Option<V>, far: Option<f32>) -> Vec<V> {
                let s = cx.stage.borrow();
                let Some(l) = s.lives.get(&grid.0) else { return Ok(Vec::new()) };
                let i = s.project.tiles_of(&l.node.text("tiles")).tiles.iter().position(|t| t.name == tile);
                let Some(laid) = &l.laid else { return Ok(Vec::new()) };
                let place = |at: crate::laid::At| Vec3::from(at.map(f32::from));
                let far = far.unwrap_or(f32::MAX);
                // (Half a piece from corner to corner: whole pieces are passed over.)
                let half = crate::laid::PIECE as f32 * 0.5;
                let pieces = laid.pieces().filter(|p| near.is_none_or(|n| ((place(*p) * 2.0 + 1.0) * half - n.0).length() < far + half * 1.8));
                let mut all: Vec<Vec3> = pieces.flat_map(|p| laid.of(p)).filter(|(_, t)| Some(t.0 as usize) == i).map(|(at, _)| place(at)).filter(|c| near.is_none_or(|n| c.distance(n.0) <= far)).collect();
                if let Some(n) = near {
                    all.sort_by(|a, b| a.distance_squared(n.0).total_cmp(&b.distance_squared(n.0)));
                }
                Ok(all.into_iter().map(V).collect())
            }
        }
        "Player" true {
            /// Whether a button is down. The buttons are listed under GAME; players may have moved them.
            fn held(player: PlayerRef, button: String) -> bool { action(&cx, &button)?; Ok(cx.stage.borrow().button(player.0, &button).0) }
            /// Whether a button has just been pressed.
            fn hit(player: PlayerRef, button: String) -> bool { action(&cx, &button)?; Ok(cx.stage.borrow().button(player.0, &button).1) }
            /// Whether a button has just been let go.
            fn off(player: PlayerRef, button: String) -> bool { action(&cx, &button)?; Ok(cx.stage.borrow().button(player.0, &button).2) }
            /// A line of words on this player's screen only.
            fn say(player: PlayerRef, words: String, color: Option<Ink>) -> () { cx.stage.borrow_mut().tell(Some(player.0), Show::Toast(words, color.map_or(Vec3::ONE, |c| c.0))); Ok(()) }
            /// This player's view shakes: 0.2 is a knock, 1 is an earthquake.
            fn shake(player: PlayerRef, hard: f32) -> () { cx.stage.borrow_mut().tell(Some(player.0), Show::Shake(hard.clamp(0.0, 2.0))); Ok(()) }
            /// This player's controller shakes, 0 to 1, for so many seconds.
            fn rumble(player: PlayerRef, hard: f32, seconds: Option<f32>) -> () { cx.stage.borrow_mut().tell(Some(player.0), Show::Rumble(hard.clamp(0.0, 1.0), seconds.unwrap_or(0.2).clamp(0.0, 3.0))); Ok(()) }
            /// This player's screen lights up for a moment.
            fn flash(player: PlayerRef, color: Option<Ink>, strong: Option<f32>) -> () { cx.stage.borrow_mut().tell(Some(player.0), Show::Flash(color.map_or(Vec3::ONE, |c| c.0), strong.unwrap_or(0.4).clamp(0.0, 0.8))); Ok(()) }
            /// The place under this player's mouse pointer, at that height; for a `Camera` that `points`. Nothing
            /// while a controller is in hand, or the pointer is on a button or a plate of the screen.
            /// `local at = player:over(0)`
            fn over(player: PlayerRef, height: Option<f32>) -> Option<V> { Ok(cx.stage.borrow().person(player.0).and_then(|p| p.hands.over(height.unwrap_or(0.0))).map(V)) }
            /// Puts them back to their start; brings them back in if they are gone.
            fn bring(player: PlayerRef) -> Option<NodeRef> { let n = cx.stage.borrow_mut().bring(player.0); cx.born(lua); Ok(n.map(NodeRef)) }
            /// For bots: which way they push, in the world.
            fn push(player: PlayerRef, way: V) -> () {
                if let Some(p) = cx.stage.borrow_mut().person_mut(player.0).filter(|p| p.bot) {
                    // (Forward is where they look, as for everybody else.)
                    let w = Quat::from_rotation_y(-p.hands.yaw) * way.0;
                    p.hands.step = Vec2::new(w.x, -w.z).clamp_length_max(1.0);
                }
                Ok(())
            }
            /// For bots: presses a button; with `down` it stays down until `down` is false.
            fn press(player: PlayerRef, button: String, down: Option<bool>) -> () {
                let i = action(&cx, &button)?;
                if let Some(p) = cx.stage.borrow_mut().person_mut(player.0).filter(|p| p.bot) {
                    let was = p.hands.held >> i & 1 == 1;
                    if down == Some(false) { p.hands.held &= !(1 << i) } else if down == Some(true) { p.hands.held |= 1 << i }
                    if down.is_none() || down == Some(true) && !was { p.hands.taps[i] = p.hands.taps[i].wrapping_add(1) }
                }
                Ok(())
            }
            /// Turns somebody's eyes to a place, once: a bot, or a player who has just been put somewhere.
            fn aim(player: PlayerRef, at: V) -> () {
                let mut s = cx.stage.borrow_mut();
                let node = s.person(player.0).map_or(0, |p| p.node);
                // (From their eyes, if they look out of them.)
                let eyes = s.of(crate::kinds::Kind::Camera).iter().filter_map(|c| s.lives.get(c)).find(|c| c.owner == Some(player.0) && c.node.is("view", "eyes")).map(|c| c.node.number("lift"));
                let from = s.lives.get(&node).map_or(Vec3::ZERO, |l| eyes.map_or_else(|| s.middle(l), |up| l.spot.at + Vec3::Y * up));
                let w = at.0 - from;
                if let Some(p) = s.person_mut(player.0) {
                    let (yaw, pitch) = ((-w.x).atan2(-w.z), w.y.atan2(w.with_y(0.0).length()));
                    (p.hands.yaw, p.hands.pitch) = (yaw, pitch);
                    p.led = (p.led.0.wrapping_add(1), yaw, pitch);
                }
                Ok(())
            }
        }
        "vector" true {
            /// How long it is.
            fn length(v: V) -> f32 { Ok(v.0.length()) }
            /// With whole numbers, each the nearest: for cells.
            fn round(v: V) -> V { Ok(V(v.0.round())) }
            /// With whole numbers, each the next one down.
            fn floor(v: V) -> V { Ok(V(v.0.floor())) }
            /// The same way, 1 long; zero stays zero.
            fn unit(v: V) -> V { Ok(V(v.0.normalize_or_zero())) }
            /// The same without its height.
            fn flat(v: V) -> V { Ok(V(v.0.with_y(0.0))) }
            /// How much of it goes the way of another: 0 is across, below 0 is against.
            fn dot(v: V, with: V) -> f32 { Ok(v.0.dot(with.0)) }
            /// What stands upright on both.
            fn cross(v: V, with: V) -> V { Ok(V(v.0.cross(with.0))) }
            /// How far it is to another place.
            fn far(v: V, to: V) -> f32 { Ok(v.0.distance(to.0)) }
            /// No longer than this.
            fn limit(v: V, most: f32) -> V { Ok(V(v.0.clamp_length_max(most.max(0.0)))) }
            /// Turned by so many degrees around x, y and z.
            fn turned(v: V, by: V) -> V { Ok(V(spin(by.0) * v.0)) }
            /// Each of its numbers made whole.
            fn whole(v: V) -> V { Ok(V(v.0.round())) }
        }
    }
}

/// The number of a tile in the set of a grid.
fn tile_of(s: &Stage, l: &crate::stage::Live, tile: &str) -> mlua::Result<u8> {
    let set = s.project.tiles_of(l.node.word("tiles"));
    set.tiles.iter().position(|t| t.name == tile).map(|i| i as u8).ok_or_else(|| mlua::Error::runtime(format!("there is no tile {tile:?} in this grid's set")))
}

fn whole(v: Vec3) -> IVec3 {
    v.floor().as_ivec3()
}

fn action(cx: &Cx, name: &str) -> mlua::Result<usize> {
    let s = cx.stage.borrow();
    s.action(name).ok_or_else(|| mlua::Error::runtime(format!("this game has no button {name:?}. It has: {}", s.project.about.actions.iter().map(|a| a.id.as_str()).collect::<Vec<_>>().join(", "))))
}

/// Reads one of the things every node has. `None`: it has none of that name.
pub fn field(lua: &Lua, cx: &Cx, id: Id, name: &str) -> mlua::Result<Option<L>> {
    let mut s = cx.stage.borrow_mut();
    if name == "alive" {
        return Ok(Some(L::Boolean(s.lives.contains_key(&id))));
    }
    if name == "turning" {
        return V(s.turning(id, None) * 180.0 / std::f32::consts::PI).into_lua(lua).map(Some);
    }
    let Some(l) = s.lives.get(&id) else { return wrong(format!("this node is gone, so it has no {name} (ask node.alive first)")) };
    let v = |v: Vec3| V(v).into_lua(lua).map(Some);
    match name {
        // (What lies on the screen has no place in the world; its `at` is which one of it is chosen.)
        "at" if l.node.kind.prop("at").is_some() => Ok(None),
        "at" => v(l.spot.at),
        "turn" => v(degrees(l.spot.turn)),
        "scale" => v(l.node.place.size),
        "own_at" => v(l.node.place.at),
        "own_turn" => v(l.node.place.turn),
        "velocity" => v(l.velocity),
        "hidden" => Ok(Some(L::Boolean(l.node.hidden))),
        "name" => l.node.name.as_str().into_lua(lua).map(Some),
        "kind" => l.node.kind.facts().name.into_lua(lua).map(Some),
        "grounded" => Ok(Some(L::Boolean(l.walk.grounded))),
        "swims" => Ok(Some(L::Boolean(l.walk.swims))),
        "ahead" => {
            let eyes = l.owner.and_then(|o| s.person(o)).filter(|_| l.node.is("moves", "look"));
            v(eyes.map_or(l.spot.ahead(), |p| Quat::from_rotation_y(p.hands.yaw) * Quat::from_rotation_x(p.hands.pitch) * Vec3::NEG_Z))
        }
        "scene" => l.from.0.to_string().into_lua(lua).map(Some),
        "clock" => l.clock.into_lua(lua).map(Some),
        "parent" => {
            let p = l.node.parent;
            drop(s);
            if p == 0 { Ok(Some(L::Nil)) } else { NodeRef(p).into_lua(lua).map(Some) }
        }
        "player" => {
            let o = l.owner;
            drop(s);
            o.map(PlayerRef).into_lua(lua).map(Some)
        }
        _ => Ok(None),
    }
}

/// Changes one of those things. False: it has none of that name that can be changed.
pub fn set_field(lua: &Lua, cx: &Cx, id: Id, name: &str, value: &L) -> mlua::Result<bool> {
    let vector = || match value {
        L::Number(_) | L::Integer(_) if name == "scale" => Ok(Vec3::splat(value.as_f32().unwrap_or(1.0))),
        _ => V::from_lua(value.clone(), lua).map(|v| v.0),
    };
    let mut s = cx.stage.borrow_mut();
    let Some((place, own)) = s.lives.get(&id).map(|l| (l.node.place, l.node.kind.prop(name).is_some())) else { return wrong(format!("this node is gone, so its {name} cannot be changed")) };
    if own {
        return Ok(false);
    }
    match name {
        "at" => s.put(id, Some(vector()?), None),
        "turn" => s.put(id, None, Some(spin(vector()?))),
        "scale" => s.place(id, Place { size: vector()?, ..place }),
        "own_at" => s.place(id, Place { at: vector()?, ..place }),
        "own_turn" => s.place(id, Place { turn: vector()?, ..place }),
        "velocity" => s.fling(id, vector()?),
        "turning" => { s.turning(id, Some(vector()? * std::f32::consts::PI / 180.0)); }
        "hidden" => { if let Some(l) = s.lives.get_mut(&id) { l.node.hidden = value.as_boolean().unwrap_or(false); } }
        "name" => { if let Some(l) = s.lives.get_mut(&id) { l.node.name = String::from_lua(value.clone(), lua)?; } }
        n if READ_ONLY.iter().any(|r| r.0 == n) => return wrong(format!("{n} can be read, but not changed")),
        _ => return Ok(false),
    }
    Ok(true)
}

/// Reads something of a player.
pub fn player_field(lua: &Lua, cx: &Cx, id: u8, name: &str) -> mlua::Result<Option<L>> {
    let s = cx.stage.borrow();
    let Some(p) = s.person(id) else { return if name == "name" { "SOMEONE".into_lua(lua).map(Some) } else { Ok(Some(L::Nil)) } };
    let h = p.hands;
    let step = Vec3::new(h.step.x, 0.0, -h.step.y);
    match name {
        "name" => p.name.as_str().into_lua(lua).map(Some),
        "number" => (s.people.iter().position(|q| q.id == id).unwrap_or(0) as f32 + 1.0).into_lua(lua).map(Some),
        "color" => V(p.color).into_lua(lua).map(Some),
        "team" => (p.team as f32).into_lua(lua).map(Some),
        "bot" => Ok(Some(L::Boolean(p.bot))),
        "step" => V(step).into_lua(lua).map(Some),
        "way" => V(Quat::from_rotation_y(h.yaw) * step).into_lua(lua).map(Some),
        "look" => V(Quat::from_rotation_y(h.yaw) * Quat::from_rotation_x(h.pitch) * Vec3::NEG_Z).into_lua(lua).map(Some),
        "node" => {
            let node = p.node;
            drop(s);
            if node == 0 { Ok(Some(L::Nil)) } else { NodeRef(node).into_lua(lua).map(Some) }
        }
        _ => Ok(None),
    }
}

/// Changes something of a player.
pub fn set_player_field(lua: &Lua, cx: &Cx, id: u8, name: &str, value: &L) -> mlua::Result<bool> {
    match name {
        "team" => {
            if let Some(p) = cx.stage.borrow_mut().person_mut(id) {
                p.team = value.as_f32().unwrap_or(0.0).clamp(0.0, 8.0) as u8;
            }
        }
        "color" => {
            let c = Ink::from_lua(value.clone(), lua)?.0;
            if let Some(p) = cx.stage.borrow_mut().person_mut(id) {
                p.color = c;
            }
        }
        "node" => {
            let node = NodeRef::from_lua(value.clone(), lua)?;
            let mut s = cx.stage.borrow_mut();
            for i in s.branch(node.0) {
                if let Some(l) = s.lives.get_mut(&i) {
                    l.owner = Some(id);
                }
            }
            if let Some(p) = s.person_mut(id) {
                p.node = node.0;
            }
        }
        n if PLAYER_FIELDS.iter().any(|f| f.0 == n) => return wrong(format!("{n} can be read, but not changed")),
        _ => return Ok(false),
    }
    Ok(true)
}

/// What a signal tells, for scripts.
pub fn told(lua: &Lua, t: Told) -> mlua::Result<L> {
    match t {
        Told::Node(id) => NodeRef(id).into_lua(lua),
        Told::Person(id) => PlayerRef(id).into_lua(lua),
        Told::Value(v) => told_of(lua, v),
    }
}
