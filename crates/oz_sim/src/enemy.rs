//! What the horde is made of: the component every enemy has, and putting one into the world.
//! What they do is decided by the mode that brings them (see [`crate::zombies`]).

use crate::{
    combat::Hit,
    net::NetIds,
    player::Health,
    session::{Content, MatchEntity},
    sim_dt,
};
use bevy::prelude::*;

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Enemy {
    pub kind: u16,
    /// Seconds of slow remaining.
    pub slow: f32,
    pub venom: f32,
    pub venom_time: f32,
    pub venom_by: Option<u8>,
    /// Incremented on every attack; replicated so clients can animate it.
    pub attacks: u8,
    /// Horde swipe progress from windup through recovery. Zero means idle.
    pub melee_progress: u8,
    /// What a horde husk is doing, for its animation (see [`pose`]). Replicated.
    pub pose: u8,
    /// Limbs a horde husk has had shot off (the player `limb` bits). Replicated.
    pub limbs: u8,
}

/// Bits of [`Enemy::pose`]: what a husk is busy with, so every client animates it alike.
pub mod pose {
    /// Down on its hands, dragging itself along.
    pub const CRAWL: u8 = 1;
    /// Crouched, coiling for a pounce.
    pub const COIL: u8 = 2;
    /// In the air, mid-pounce.
    pub const LEAP: u8 = 4;
    /// Hauling itself up onto something, or through a window.
    pub const CLIMB: u8 = 8;
    /// Tearing the boards off a window.
    pub const TEAR: u8 = 16;
    /// Its special: a spitter hawking up acid, a shrieker screaming.
    pub const CAST: u8 = 32;
    /// Blinded by a flash: reeling, stars round its head.
    pub const DAZED: u8 = 64;
    /// Whipped into a frenzy by a shriek.
    pub const FRENZY: u8 = 128;
}

pub fn spawn_enemy(commands: &mut Commands, ids: &mut NetIds, content: &Content, kind: u16, at: Vec3, hp_scale: f32) -> Entity {
    let def = &content.enemies[kind as usize];
    commands
        .spawn((
            MatchEntity,
            ids.next(),
            Enemy { kind, ..default() },
            Health::full(def.hp * hp_scale),
            Transform::from_translation(at),
        ))
        .id()
}

/// What frost and venom go on doing after the round that brought them.
pub fn ailments(time: Res<Time>, mut enemies: Query<(Entity, &mut Enemy)>, mut hits: MessageWriter<Hit>) {
    let dt = sim_dt(&time);
    for (entity, mut enemy) in &mut enemies {
        if enemy.slow <= 0.0 && enemy.venom_time <= 0.0 {
            continue;
        }
        if enemy.venom_time > 0.0 {
            enemy.venom_time -= dt;
            hits.write(Hit::plain(entity, enemy.venom * dt, None));
        }
        enemy.slow = (enemy.slow - dt).max(0.0);
    }
}
