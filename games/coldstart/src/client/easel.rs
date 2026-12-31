//! Everything that moves is asked for anew every frame: what it is, and where. Whatever was there the
//! frame before is moved, whatever is new is made, and what nobody asked for is gone.

use super::{scene::Stage, shapes::Built};
use bevy::{light::NotShadowCaster, prelude::*};
use oz_core::model::BlockModel;
use oz_engine::{lod::{AsItIs, AtMost}, surfaces::Surfaces};
use std::{collections::HashMap, hash::{Hash, Hasher}};

/// A number for anything that can tell itself from others.
pub fn key(of: impl Hash) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    of.hash(&mut h);
    h.finish()
}

/// The two meshes of a shape: what light falls on, and what glows.
pub type Skins = [Option<Handle<Mesh>>; 2];
/// How many shapes are kept that nobody has asked for lately.
const KEPT: usize = 1400;

struct Shown {
    shape: u64,
    entity: Entity,
    now: bool,
}

struct Ask {
    id: u64,
    shape: u64,
    at: Transform,
    shadow: bool,
    whole: bool,
}

#[derive(Resource, Default)]
pub struct Easel {
    shapes: HashMap<u64, (Skins, u64)>,
    shown: HashMap<u64, Shown>,
    asks: Vec<Ask>,
    frame: u64,
}

impl Easel {
    /// Asks for something: `id` is the one it is, `shape` what it looks like, drawn once.
    pub fn put(&mut self, meshes: &mut Assets<Mesh>, id: u64, shape: u64, at: Transform, model: impl FnOnce() -> BlockModel) {
        self.lay(meshes, id, shape, at, (true, false), model);
    }
    /// The same for what throws no shadow: hands, and small things.
    pub fn light(&mut self, meshes: &mut Assets<Mesh>, id: u64, shape: u64, at: Transform, model: impl FnOnce() -> BlockModel) {
        self.lay(meshes, id, shape, at, (false, false), model);
    }
    /// What is looked at closely: no shadow, and never drawn any coarser than it was made.
    pub fn whole(&mut self, meshes: &mut Assets<Mesh>, id: u64, shape: u64, at: Transform, model: impl FnOnce() -> BlockModel) {
        self.lay(meshes, id, shape, at, (false, true), model);
    }
    /// Takes in a shape that was made somewhere else, before anybody asks for it.
    pub fn has(&mut self, shape: u64, skins: Skins) { self.shapes.insert(shape, (skins, self.frame)); }
    #[cfg(test)]
    pub fn knows(&self, shape: u64) -> bool { self.shapes.contains_key(&shape) }
    fn lay(&mut self, meshes: &mut Assets<Mesh>, id: u64, shape: u64, at: Transform, (shadow, whole): (bool, bool), model: impl FnOnce() -> BlockModel) {
        if !at.translation.is_finite() { return }
        let frame = self.frame;
        self.shapes.entry(shape).or_insert_with(|| {
            let mut b = Built::default();
            b.model(&model());
            (b.meshes().map(|m| m.map(|m| meshes.add(m))), frame)
        }).1 = frame;
        self.asks.push(Ask { id, shape, at, shadow, whole });
    }
}

/// Makes it so.
pub fn hang(mut commands: Commands, mut easel: ResMut<Easel>, stage: Res<Stage>, surfaces: Res<Surfaces>, mut places: Query<&mut Transform>) {
    let e = &mut *easel;
    for a in std::mem::take(&mut e.asks) {
        if let Some(s) = e.shown.get_mut(&a.id) && s.shape == a.shape {
            s.now = true;
            if let Ok(mut t) = places.get_mut(s.entity) && *t != a.at { *t = a.at }
            continue;
        }
        let Some((skins, _)) = e.shapes.get(&a.shape) else { continue };
        let root = commands.spawn((a.at, Visibility::Inherited)).id();
        for (i, m) in skins.iter().enumerate() {
            let Some(m) = m else { continue };
            let mut c = commands.spawn((Mesh3d(m.clone()), ChildOf(root), AtMost(2)));
            if i == 0 { c.insert(MeshMaterial3d(surfaces.moving.clone())); } else { c.insert((MeshMaterial3d(stage.glow.clone()), AsItIs)); }
            if a.whole { c.insert(AsItIs); }
            if i == 1 || !a.shadow { c.insert(NotShadowCaster); }
        }
        if let Some(old) = e.shown.insert(a.id, Shown { shape: a.shape, entity: root, now: true }) { commands.entity(old.entity).despawn() }
    }
    e.shown.retain(|_, s| {
        let keep = std::mem::take(&mut s.now);
        if !keep { commands.entity(s.entity).despawn() }
        keep
    });
    e.frame += 1;
    if e.shapes.len() > KEPT && e.frame.is_multiple_of(600) {
        let old = e.frame - 600;
        let shown: std::collections::HashSet<u64> = e.shown.values().map(|s| s.shape).collect();
        e.shapes.retain(|k, s| s.1 > old || shown.contains(k));
    }
}
