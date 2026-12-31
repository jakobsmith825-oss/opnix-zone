//! Nodes, and the trees they stand in.

use crate::{kinds::Kind, value::Value};
use glam::{EulerRot, Quat, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

/// The number of a node within its scene, or within a stage. 0 is none.
pub type Id = u32;

/// Where something is, how it is turned and how large it is, seen from what it stands in.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Place {
    /// Metres right, up and toward the viewer.
    pub at: Vec3,
    /// Degrees around x, y and z; y is applied first.
    pub turn: Vec3,
    /// 1 is as it was made.
    pub size: Vec3,
}

impl Default for Place {
    fn default() -> Self {
        Self { at: Vec3::ZERO, turn: Vec3::ZERO, size: Vec3::ONE }
    }
}

impl Place {
    /// At this place, not turned.
    pub fn at(at: impl Into<Vec3>) -> Self {
        Self { at: at.into(), ..Self::default() }
    }
    /// The turn as a rotation.
    pub fn spin(&self) -> Quat {
        spin(self.turn)
    }
    /// Where this is in the world, if what it stands in is at `on`.
    pub fn upon(&self, on: &Spot) -> Spot {
        Spot { at: on.at + on.turn * (on.size * self.at), turn: (on.turn * self.spin()).normalize(), size: on.size * self.size }
    }
}

/// Degrees around x, y, z as a rotation.
pub fn spin(turn: Vec3) -> Quat {
    let r = turn * std::f32::consts::PI / 180.0;
    Quat::from_euler(EulerRot::YXZ, r.y, r.x, r.z)
}

/// A rotation as degrees around x, y, z.
pub fn degrees(turn: Quat) -> Vec3 {
    let (y, x, z) = turn.to_euler(EulerRot::YXZ);
    Vec3::new(x, y, z) * 180.0 / std::f32::consts::PI
}

/// Where something is in the world.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    /// In metres.
    pub at: Vec3,
    /// As a rotation.
    pub turn: Quat,
    /// 1 is as it was made.
    pub size: Vec3,
}

impl Default for Spot {
    fn default() -> Self {
        Self { at: Vec3::ZERO, turn: Quat::IDENTITY, size: Vec3::ONE }
    }
}

impl Spot {
    /// A point seen from here, in the world.
    pub fn point(&self, p: Vec3) -> Vec3 {
        self.at + self.turn * (self.size * p)
    }
    /// A point of the world, seen from here.
    pub fn inward(&self, p: Vec3) -> Vec3 {
        let size = self.size.map(|s| if s.abs() < 1e-6 { 1e-6 } else { s });
        self.turn.inverse() * (p - self.at) / size
    }
    /// The way it looks.
    pub fn ahead(&self) -> Vec3 {
        self.turn * Vec3::NEG_Z
    }
    /// Somewhere between this and another.
    pub fn toward(&self, to: &Spot, k: f32) -> Spot {
        Spot { at: self.at.lerp(to.at, k), turn: self.turn.slerp(to.turn, k), size: self.size.lerp(to.size, k) }
    }
}

/// One node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Node {
    /// Its number in the scene.
    pub id: Id,
    /// The node it stands in; 0 for the one on top.
    #[serde(rename = "in")]
    pub parent: Id,
    /// What people call it.
    pub name: String,
    /// What it is.
    pub kind: Kind,
    /// Where it is.
    #[serde(default)]
    pub place: Place,
    /// Not drawn, and nothing in it either.
    #[serde(default)]
    pub hidden: bool,
    /// It cannot be taken hold of in gos-engine's view, nor what is in it. The game knows nothing of it.
    #[serde(default)]
    pub locked: bool,
    /// Properties that are not as usual.
    #[serde(default)]
    pub props: BTreeMap<String, Value>,
    /// The script it runs; empty for none.
    #[serde(default)]
    pub script: String,
    /// Values for what its script exports.
    #[serde(default)]
    pub vars: BTreeMap<String, Value>,
    /// Words it can be found by, with others.
    #[serde(default)]
    pub groups: Vec<String>,
}

impl Node {
    /// One as it comes.
    pub fn new(kind: Kind, name: impl Into<String>) -> Self {
        Self { id: 0, parent: 0, name: name.into(), kind, place: Place::default(), hidden: false, locked: false, props: BTreeMap::new(), script: String::new(), vars: BTreeMap::new(), groups: Vec::new() }
    }
    /// A property as it is, or as it usually is, to look at.
    pub fn look(&self, name: &str) -> &Value {
        self.props.get(name).unwrap_or_else(|| self.kind.usual(name))
    }
    /// A property as it is, or as it usually is, to keep.
    pub fn get(&self, name: &str) -> Value {
        self.look(name).clone()
    }
    /// Is that flag on?
    pub fn on(&self, name: &str) -> bool {
        self.look(name).on()
    }
    /// That number.
    pub fn number(&self, name: &str) -> f32 {
        self.look(name).number()
    }
    /// That vector or color.
    pub fn vec(&self, name: &str) -> Vec3 {
        self.look(name).vec()
    }
    /// Those words.
    pub fn text(&self, name: &str) -> String {
        self.word(name).to_string()
    }
    /// Those words, to look at.
    pub fn word(&self, name: &str) -> &str {
        self.look(name).text()
    }
    /// Are the words of that property these?
    pub fn is(&self, name: &str, word: &str) -> bool {
        self.word(name) == word
    }
    /// Sets a property; what is as usual is not kept. False if it has none of that name, or it
    /// cannot be that.
    pub fn set(&mut self, name: &str, value: impl Into<Value>) -> bool {
        let Some(p) = self.kind.prop(name) else { return false };
        let Some(v) = value.into().fit(p.sort) else { return false };
        if v == *self.kind.usual(name) {
            self.props.remove(name);
        } else {
            self.props.insert(name.into(), v);
        }
        true
    }

    // ---- For building scenes in Rust, as the demos do ----

    /// With this property. Panics on one there is not: this is for scenes written in Rust.
    #[track_caller]
    pub fn with(mut self, name: &str, value: impl Into<Value>) -> Self {
        assert!(self.set(name, value), "{:?} has no {name} like that", self.kind);
        self
    }
    /// Standing here.
    pub fn put(mut self, x: f32, y: f32, z: f32) -> Self {
        self.place.at = Vec3::new(x, y, z);
        self
    }
    /// Turned by these degrees.
    pub fn turned(mut self, x: f32, y: f32, z: f32) -> Self {
        self.place.turn = Vec3::new(x, y, z);
        self
    }
    /// So many times as large.
    pub fn sized(mut self, x: f32, y: f32, z: f32) -> Self {
        self.place.size = Vec3::new(x, y, z);
        self
    }
    /// Running this script.
    pub fn runs(mut self, script: &str) -> Self {
        self.script = script.into();
        self
    }
    /// With this value for something its script exports.
    pub fn var(mut self, name: &str, value: impl Into<Value>) -> Self {
        self.vars.insert(name.into(), value.into());
        self
    }
    /// One of this group.
    pub fn of(mut self, group: &str) -> Self {
        self.groups.push(group.into());
        self
    }
    /// Not to be seen.
    pub fn hide(mut self) -> Self {
        self.hidden = true;
        self
    }
}

/// A tree of nodes. They stand in a list in which what is on top comes before what is in it, and
/// the order among those side by side is the order of the list.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    /// All of them; the first is the one on top.
    pub nodes: Vec<Node>,
}

impl Scene {
    /// A scene with this on top.
    pub fn new(top: Node) -> Self {
        Self { nodes: vec![Node { id: 1, parent: 0, ..top }] }
    }
    /// The one on top.
    pub fn top(&self) -> Option<&Node> {
        self.nodes.first()
    }
    /// A node by its number.
    pub fn node(&self, id: Id) -> Option<&Node> {
        // (They are mostly numbered in a row.)
        self.nodes.get((id as usize).wrapping_sub(1)).filter(|n| n.id == id).or_else(|| self.nodes.iter().find(|n| n.id == id))
    }
    /// The same, to be changed.
    pub fn node_mut(&mut self, id: Id) -> Option<&mut Node> {
        self.nodes.iter_mut().find(|n| n.id == id)
    }
    /// What stands directly in a node.
    pub fn kids(&self, id: Id) -> impl Iterator<Item = &Node> {
        self.nodes.iter().filter(move |n| n.parent == id && n.id != id)
    }
    /// A number nobody has.
    pub fn free(&self) -> Id {
        self.nodes.iter().map(|n| n.id).max().unwrap_or(0) + 1
    }
    /// A name nobody has among what stands in `parent`.
    pub fn free_name(&self, parent: Id, name: &str) -> String {
        let taken: HashSet<&str> = self.kids(parent).map(|k| k.name.as_str()).collect();
        if !taken.contains(name) {
            return name.into();
        }
        let stem = name.trim_end_matches(|c: char| c.is_ascii_digit());
        // (Usually they are numbered without a gap.)
        let many = taken.iter().filter(|n| n.trim_end_matches(|c: char| c.is_ascii_digit()) == stem).count();
        (many.max(1) + 1..).chain(2..).map(|i| format!("{stem}{i}")).find(|n| !taken.contains(n.as_str())).unwrap_or_default()
    }
    /// Puts a node into another and gives its number. (For scenes written in Rust.)
    pub fn add(&mut self, parent: Id, node: Node) -> Id {
        let (id, name) = (self.free(), self.free_name(parent, &node.name));
        self.nodes.push(Node { id, parent, name, ..node });
        id
    }
    /// A node and everything in it, those on top first.
    pub fn branch(&self, id: Id) -> Vec<Id> {
        let mut out = vec![id];
        let mut i = 0;
        while i < out.len() {
            out.extend(self.kids(out[i]).map(|n| n.id));
            i += 1;
        }
        out
    }
    /// Is one node the other, or inside it?
    pub fn within(&self, id: Id, of: Id) -> bool {
        let (mut at, mut steps) = (id, 0);
        while at != 0 && steps < 1000 {
            if at == of {
                return true;
            }
            at = self.node(at).map_or(0, |n| n.parent);
            steps += 1;
        }
        false
    }
    /// Where a node is in the world.
    pub fn spot(&self, id: Id) -> Spot {
        let mut chain = Vec::new();
        let mut at = id;
        while let Some(n) = self.node(at).filter(|_| chain.len() < 1000) {
            chain.push(n.place);
            at = n.parent;
        }
        chain.iter().rev().fold(Spot::default(), |on, p| p.upon(&on))
    }

    /// Made safe to use, whoever wrote it: one node on top, nobody inside themselves, numbers
    /// that differ, values that fit.
    pub fn sane(mut self) -> Self {
        let mut seen = std::collections::HashSet::new();
        self.nodes.retain(|n| n.id != 0 && seen.insert(n.id));
        self.nodes.truncate(20_000);
        let mut done: std::collections::HashSet<Id> = std::collections::HashSet::new();
        let mut out: Vec<Node> = Vec::new();
        let top = self.nodes.iter().position(|n| n.parent == 0).unwrap_or(0);
        if self.nodes.is_empty() {
            return Self::new(Node::new(Kind::Group, "Scene"));
        }
        let mut first = self.nodes.remove(top);
        first.parent = 0;
        done.insert(first.id);
        out.push(first);
        // Those whose parents are there come after them; whoever is left hangs in the air and goes.
        loop {
            let (ready, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.nodes).into_iter().partition(|n| done.contains(&n.parent));
            if ready.is_empty() {
                break;
            }
            done.extend(ready.iter().map(|n| n.id));
            out.extend(ready);
            self.nodes = rest;
        }
        for n in &mut out {
            for (name, v) in std::mem::take(&mut n.props) {
                n.set(&name, v);
            }
            if !(n.place.at.is_finite() && n.place.turn.is_finite() && n.place.size.is_finite()) {
                n.place = Place::default();
            }
        }
        Self { nodes: out }
    }
}
