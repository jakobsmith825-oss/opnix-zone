//! What it looks like: stone, fire, a lantern in a hand, and the night behind the gate.
//!
//! The walls are built once ([`build`]). All that moves or shines is asked for anew in every
//! frame ([`draw`]).

use crate::{
    delve::{Delve, End, Fx},
    place::{BOWL, PILLAR, Place, TILE, Tile, middle},
    round::Round,
};
use oz_arcade::{
    easel::{Air, Surface, around},
    prelude::*,
    sparks::Spark,
};
use oz_core::rng::Rng;
use std::f32::consts::{PI, TAU};

const HIGH: f32 = 3.4;
const EYES: f32 = 1.62;
/// Where the fire of a brazier sits.
const FLAME: f32 = 1.12;

const FIRE: Vec3 = Vec3::new(1.0, 0.52, 0.18);
const LANTERN: Vec3 = Vec3::new(1.0, 0.70, 0.40);
/// Cold things have a glimmer of their own, so that they are found in the dark.
const COLD: Vec3 = Vec3::new(0.25, 0.5, 0.9);
const MOON: Vec3 = Vec3::new(0.55, 0.72, 1.0);

const WALL: Vec3 = Vec3::new(0.36, 0.33, 0.30);
const FLOOR: Vec3 = Vec3::new(0.26, 0.25, 0.24);
const VAULT: Vec3 = Vec3::new(0.24, 0.22, 0.21);
const IRON: Vec3 = Vec3::new(0.07, 0.065, 0.06);

/// Built in pieces this many tiles wide, so that what is not in view is not drawn.
const PIECE: i32 = 5;

fn v3(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

fn pillar(s: &mut Sculpt, at: Vec3) {
    s.of(Surface::Stone).block(at + Vec3::Y * 0.15, Vec3::new(PILLAR * 2.3, 0.3, PILLAR * 2.3), WALL * 0.9);
    s.rod(at + Vec3::Y * 0.3, at + Vec3::Y * 2.6, PILLAR * 0.8, PILLAR * 0.72, WALL);
    s.rod(at + Vec3::Y * 2.6, at + Vec3::Y * 3.0, PILLAR * 0.72, PILLAR * 1.3, WALL);
    s.block(at + Vec3::Y * 3.2, Vec3::new(PILLAR * 2.9, 0.4, PILLAR * 2.9), WALL * 0.9);
}

fn rubble(s: &mut Sculpt, at: Vec3, rng: &mut Rng) {
    s.of(Surface::Stone);
    for _ in 0..rng.below(4) {
        let size = rng.range(0.06, 0.2);
        let off = Vec3::new(rng.range(-1.0, 1.0), size * 0.3, rng.range(-1.0, 1.0));
        s.block_at(Transform::from_translation(at + off).with_rotation(Quat::from_euler(EulerRot::XYZ, rng.unit(), rng.unit() * TAU, rng.unit())), Vec3::new(size * 1.6, size, size * 1.2), WALL * rng.range(0.6, 1.0));
    }
}

/// All that never moves.
fn build(easel: &mut Easel, place: &Place) {
    easel.clear();
    let mut rng = Rng::new(11);
    for top in (0..place.deep).step_by(PIECE as usize) {
        for left in (0..place.wide).step_by(PIECE as usize) {
            let mut s = Sculpt::new();
            for y in top..(top + PIECE).min(place.deep) {
                for x in left..(left + PIECE).min(place.wide) {
                    tile(&mut s, place, x, y, &mut rng);
                }
            }
            easel.build(s);
        }
    }
    easel.air = Some(Air {
        name: "undercroft".into(),
        // Only what little comes back from the stone; there is no sky to be seen but behind the gate.
        sky: |way| MOON * (0.012 + 0.02 * way.y.max(0.0)),
        sun_from: Vec3::Y,
        sun: Vec3::ZERO,
        lux: 0.0,
        fill: 1.0,
        fog: Vec3::new(0.002, 0.0028, 0.004),
        fog_far: 17.0,
        shadow_far: 20.0,
    });
}

fn tile(s: &mut Sculpt, place: &Place, x: i32, y: i32, rng: &mut Rng) {
    let at = v3(middle(x, y), 0.0);
    let kind = place.tile(x, y);
    if kind == Tile::Stone {
        // Only the stone somebody can see.
        if (-1..=1).any(|i| (-1..=1).any(|j| place.tile(x + i, y + j) != Tile::Stone)) {
            s.of(Surface::Stone).block(at + Vec3::Y * HIGH * 0.5, Vec3::new(TILE, HIGH, TILE), WALL * rng.range(0.85, 1.1));
        }
        return;
    }
    // Wet stones underfoot: they mirror every flame.
    s.wet(Surface::Cobble).block(at - Vec3::Y * 0.1, Vec3::new(TILE, 0.2, TILE), FLOOR);
    if kind == Tile::Exit {
        // Open above: the moon stands in it.
        s.plain().shaft(at + Vec3::Y * HIGH * 1.4, at, 0.5, 1.1, MOON * 0.16).pool(at + Vec3::Y * 0.02, Vec3::Y, Vec3::Z * 1.1, 1.1, MOON * 0.25);
        return;
    }
    s.of(Surface::Stone).block(at + Vec3::Y * (HIGH + 0.1), Vec3::new(TILE, 0.2, TILE), VAULT);
    let stone = |dx: i32, dy: i32| place.tile(x + dx, y + dy) == Tile::Stone;
    // A rib across every second tile of a passage.
    if (x + y) % 2 == 0 {
        for (across, size) in [(stone(-1, 0) && stone(1, 0), Vec3::new(TILE, 0.3, 0.36)), (stone(0, -1) && stone(0, 1), Vec3::new(0.36, 0.3, TILE))] {
            if across {
                s.block(at + Vec3::Y * (HIGH - 0.15), size, WALL * 0.8);
                let along = if size.x > size.z { Vec3::X } else { Vec3::Z };
                for side in [-1.0, 1.0] {
                    s.block(at + along * side * (TILE * 0.5 - 0.09) + Vec3::Y * HIGH * 0.5, Vec3::new(if along.x > 0.0 { 0.18 } else { 0.36 }, HIGH, if along.x > 0.0 { 0.36 } else { 0.18 }), WALL * 0.8);
                }
            }
        }
    }
    match kind {
        Tile::Pillar => pillar(s, at),
        Tile::Brazier => brazier(s, at),
        Tile::Floor => rubble(s, at, rng),
        _ => {}
    }
}

fn brazier(s: &mut Sculpt, at: Vec3) {
    s.plain();
    for (_, out) in around(3) {
        s.rod(at + out * BOWL * 0.9, at + out * 0.16 + Vec3::Y * 0.8, 0.035, 0.035, IRON);
    }
    s.of(Surface::Grime).rod(at + Vec3::Y * 0.75, at + Vec3::Y * 1.05, 0.18, BOWL * 0.8, IRON * 0.7);
    s.plain().ring(at + Vec3::Y * 1.05, Vec3::Y, BOWL * 0.8, 0.035, IRON * 0.6);
}

/// What is moved about.
fn shapes(easel: &mut Easel) {
    let make = |f: &dyn Fn(&mut Sculpt)| {
        let mut s = Sculpt::new();
        f(&mut s);
        s
    };
    easel.shape("bars", make(&|s| {
        for i in -4..=4 {
            s.rod(Vec3::new(i as f32 * 0.27, 0.0, 0.0), Vec3::new(i as f32 * 0.27, HIGH, 0.0), 0.035, 0.035, IRON * 2.0);
        }
        for y in [0.5, 1.4, 2.3, 3.2] {
            s.block(Vec3::Y * y, Vec3::new(TILE, 0.09, 0.06), IRON * 2.0);
        }
    }));
    easel.shape("coals", make(&|s| {
        for (a, out) in around(7) {
            s.gem(out * 0.2 - Vec3::Y * 0.04, Vec3::splat(0.1 + 0.02 * (a * 5.0).sin()), Vec3::splat(0.02));
        }
    }));
    easel.shape("flask", make(&|s| {
        s.glow(0.5).ball(Vec3::Y * 0.13, Vec3::new(0.1, 0.13, 0.1), Vec3::new(1.0, 0.6, 0.15));
        s.plain().rod(Vec3::Y * 0.24, Vec3::Y * 0.36, 0.035, 0.03, Vec3::new(0.2, 0.14, 0.06)).ring(Vec3::Y * 0.13, Vec3::Y, 0.1, 0.012, IRON * 2.0);
    }));
    // The lantern, about its handle.
    easel.shape("lantern", make(&|s| {
        s.ring(Vec3::Y * -0.03, Vec3::Z, 0.05, 0.006, IRON * 3.0);
        s.rod(Vec3::Y * -0.13, Vec3::Y * -0.08, 0.075, 0.02, IRON * 2.0).rod(Vec3::Y * -0.33, Vec3::Y * -0.30, 0.08, 0.075, IRON * 2.0);
        for (_, out) in around(4) {
            s.rod(out * 0.065 + Vec3::Y * -0.31, out * 0.065 + Vec3::Y * -0.12, 0.006, 0.006, IRON * 2.0);
        }
    }));
    easel.shape("hood", make(&|s| {
        s.rod(Vec3::Y * -0.27, Vec3::Y * -0.12, 0.078, 0.078, IRON * 2.0);
    }));
}

#[derive(Resource, Default)]
pub struct Scene {
    made: bool,
    time: f32,
    /// How bright the lantern is now, 0..1: it follows the flame a little behind.
    glow: f32,
    /// How much of a stride is in the view, 0..1.
    going: f32,
    walked: f32,
    shake: f32,
    /// What the flames owe since the last frame.
    sparks: f32,
}

/// The unrest of a flame, about 1.
fn flicker(time: f32, which: f32) -> f32 {
    let t = time + which * 17.3;
    1.0 + 0.08 * (t * 9.0).sin() + 0.06 * (t * 14.7).sin() + 0.04 * (t * 27.1).sin()
}

pub fn draw(mut s: ResMut<Scene>, r: Res<Round>, room: Res<Room>, mut easel: ResMut<Easel>, mut sparks: ResMut<Sparks>, mut hud: ResMut<Hud>, settings: Res<Settings>, time: Res<Time>) {
    let (s, easel) = (&mut *s, &mut *easel);
    if !s.made {
        s.made = true;
        shapes(easel);
        build(easel, &r.place);
    }
    let paused = room.playing() && room.paused;
    let dt = if paused { 0.0 } else { time.delta_secs().min(0.1) };
    s.time += dt;
    if room.playing() {
        feel(s, &r, &mut sparks, &mut hud, paused);
        look(s, &r, easel, &settings, dt);
    } else {
        rest(s, &r.place, easel);
    }
    things(s, &r, room.playing(), easel, &mut sparks, dt);
}

/// Behind the menus: the hall, slowly, with all fires burning.
fn rest(s: &mut Scene, place: &Place, easel: &mut Easel) {
    let bowl = v3(place.braziers[place.braziers.len() - 1], 0.0);
    let turn = 0.5 * (s.time * 0.07).sin();
    let at = bowl + Quat::from_rotation_y(turn) * Vec3::new(1.0, 1.5, 4.0);
    easel.eye = Transform::from_translation(at).looking_at(bowl + Vec3::new(-1.6, 1.3, 0.0), Vec3::Y);
    easel.dim = 1.0;
    s.glow = 0.0;
}

/// What just happened is seen.
fn feel(s: &mut Scene, r: &Round, sparks: &mut Sparks, hud: &mut Hud, paused: bool) {
    for fx in r.fx.iter().filter(|_| !paused) {
        match fx {
            Fx::Kindled(i) => {
                let at = v3(r.place.braziers[*i], FLAME);
                sparks.flash(at, FIRE * 2.0, 1.1, 0.35);
                sparks.spray(at, Vec3::Y, FIRE * 3.0, 40, 4.0, 0.5);
                hud.flash(FIRE, 0.25);
                s.shake = 0.5;
            }
            Fx::Flask(i) => sparks.burst(v3(r.place.flasks[*i], 0.3), FIRE * 2.0, 10, 1.5),
            Fx::Out => sparks.puff(hand_of(&r.delve), Vec3::splat(0.05), 6, 0.12),
            Fx::Gate => s.shake = 1.0,
            _ => {}
        }
    }
}

/// About where the lantern hangs.
fn hand_of(d: &Delve) -> Vec3 {
    v3(d.at + d.ahead() * 0.6, EYES - 0.4)
}

/// The player's own eyes, and the lantern in hand.
fn look(s: &mut Scene, r: &Round, easel: &mut Easel, settings: &Settings, dt: f32) {
    let d = &r.delve;
    let moving = d.walked != s.walked && dt > 0.0;
    s.walked = d.walked;
    s.going += (if moving { 1.0 } else { 0.0 } - s.going) * (1.0 - (-7.0 * dt).exp());
    s.shake *= (-4.0 * dt).exp();
    // One step is half a turn.
    let stride = d.walked / 1.35 * PI;
    let sway = settings.get("sway") * s.going;
    let shake = Vec3::new((s.time * 61.0).sin(), (s.time * 73.0).cos(), 0.0) * s.shake * 0.015 * settings.get("shake");
    let turned = Quat::from_euler(EulerRot::YXZ, d.yaw, d.pitch, (stride * 0.5).sin() * 0.004 * sway);
    let bob = Vec3::new((stride * 0.5).cos() * 0.02, -(stride.cos() * 0.5 + 0.5) * 0.045, 0.0) * sway;
    easel.eye = Transform::from_translation(v3(d.at, EYES) + turned * (bob + shake)).with_rotation(turned);
    // From black at the beginning, and back into it, or into the light, at the end.
    let ending = (r.after / 2.4).min(1.0);
    let fear = 1.0 - d.dread * 0.55;
    easel.dim = (d.seconds / 1.8).min(1.0) * fear * match d.end {
        Some(End::Lost) => 1.0 - ending,
        Some(End::Free) => 1.0 + ending,
        None => 1.0,
    };
    // The lantern: weaker and restless when little oil is left.
    let wants = if !d.burning() { 0.0 } else if d.hooded { 0.12 } else { 0.55 + 0.45 * (d.oil / 0.3).min(1.0) };
    s.glow += (wants - s.glow) * (1.0 - (-9.0 * dt).exp());
    let restless = if d.burning() && d.oil < crate::delve::LOW { 1.0 - 0.45 * ((s.time * 5.0).sin() * (s.time * 13.0).sin()).max(0.0) } else { 1.0 };
    let power = s.glow * flicker(s.time, 0.0) * restless;
    let hang = Vec3::new(0.36 + (stride * 0.5).cos() * 0.012 * s.going, -0.09 - (stride.cos() * 0.5 + 0.5) * 0.015 * s.going, -0.85);
    let hand = easel.eye * Transform::from_translation(hang).with_rotation(Quat::from_euler(EulerRot::XYZ, -d.pitch * 0.7 + stride.sin() * 0.03 * s.going, 0.0, (stride * 0.5).sin() * 0.05 * s.going)).with_scale(Vec3::splat(0.72));
    easel.put_light("lantern", hand, Paint::Own);
    if d.hooded {
        easel.put_light("hood", hand, Paint::Own);
    }
    if !d.burning() {
        easel.lamp(easel.eye.translation, COLD, NIGHT_EYES * (1.0 - s.glow), 6.0);
    }
    if power > 0.01 {
        let flame = hand.transform_point(Vec3::Y * -0.24);
        easel.put_light("ball", Transform::from_translation(flame).with_scale(Vec3::new(0.012, 0.034, 0.012) * (0.6 + 0.4 * power)), Paint::Light(LANTERN * (1.0 + 5.0 * power)));
        // One light that throws shadows ahead, and a small one for what is close around.
        let ahead = easel.eye.forward();
        easel.spot(flame, flame + *ahead * 5.0 - Vec3::Y * 0.4, LANTERN, 1700.0 * power, 22.0, 1.15);
        easel.lamp(flame + Vec3::Y * 0.1, LANTERN, 90.0 * power, 5.0);
    }
}

/// Without a flame the eyes get used to the dark: just enough to grope along a wall.
const NIGHT_EYES: f32 = 45.0;

/// Braziers, flasks and the gate.
fn things(s: &mut Scene, r: &Round, playing: bool, easel: &mut Easel, sparks: &mut Sparks, dt: f32) {
    const SPARKS_PER_SECOND: f32 = 44.0;
    /// Fires farther off than this are only a glow.
    const SPARKS_REACH: f32 = 22.0;
    let (d, place) = (&r.delve, &r.place);
    s.sparks += dt * SPARKS_PER_SECOND;
    let new = s.sparks.floor();
    s.sparks -= new;
    let lit = |i: usize| !playing || d.lit[i];
    for (i, p) in place.braziers.iter().enumerate() {
        let at = v3(*p, FLAME);
        if !lit(i) {
            easel.put_light("coals", Transform::from_translation(at), Paint::Own);
            let breath = 0.6 + 0.4 * (s.time * 1.3 + i as f32).sin();
            easel.put_light("gem", Transform::from_translation(at).with_scale(Vec3::splat(0.07)), Paint::Light(COLD * (0.7 + breath)));
            easel.lamp(at + Vec3::Y * 0.3, COLD, 70.0 * breath, 5.5);
            continue;
        }
        let power = flicker(s.time, i as f32 + 1.0);
        easel.lamp(at + Vec3::new(0.05 * (s.time * 7.0).sin(), 0.55, 0.05 * (s.time * 8.3).cos()), FIRE, 1300.0 * power, 10.5);
        // Coals, each with a glow of its own.
        for (a, out) in around(9) {
            let heat = 1.2 + 1.6 * flicker(s.time * 0.4, a * 3.0 + i as f32).powi(4);
            easel.put_light("gem", Transform::from_translation(at + out * (0.13 + 0.13 * (a * 4.0).sin().abs()) - Vec3::Y * 0.02).with_rotation(Quat::from_rotation_y(a * 2.0)).with_scale(Vec3::new(0.12, 0.07, 0.1)), Paint::Light(FIRE * heat));
        }
        if at.distance(easel.eye.translation) > SPARKS_REACH {
            continue;
        }
        for _ in 0..new as usize {
            let (x, z) = (sparks.rng.range(-0.2, 0.2), sparks.rng.range(-0.2, 0.2));
            let tall = 1.0 - (x * x + z * z).sqrt() * 2.6;
            let flame = Spark { at: at + Vec3::new(x, 0.08, z), vel: Vec3::new(-x * 1.2, sparks.rng.range(0.7, 1.5) * tall, -z * 1.2), color: FIRE * sparks.rng.range(0.7, 1.5), size: sparks.rng.range(0.12, 0.2), grow: -0.7, life: sparks.rng.range(0.35, 0.65), fall: -0.8, drag: 0.4, ..default() };
            sparks.add(flame);
            if sparks.rng.chance(0.08) {
                let ember = Spark { at, vel: Vec3::new(x * 2.0, sparks.rng.range(1.2, 2.4), z * 2.0), color: FIRE * 3.0, size: 0.022, life: sparks.rng.range(0.8, 1.6), fall: -0.3, drag: 0.6, ..default() };
                sparks.add(ember);
            }
        }
    }
    for (i, p) in place.flasks.iter().enumerate().filter(|(i, _)| !playing || !d.taken[*i]) {
        easel.put("flask", Transform::from_translation(v3(*p, 0.0)), Paint::Own);
        easel.lamp(v3(*p, 0.35), FIRE, 22.0 + 5.0 * (s.time * 2.0 + i as f32).sin(), 3.0);
    }
    // The gate, and over it one stud for each brazier.
    let gate = v3(place.gate, 0.0);
    let open = if playing { d.gate } else { 0.0 };
    let rattle = if open > 0.0 && open < 1.0 { (s.time * 50.0).sin() * 0.006 } else { 0.0 };
    easel.put("bars", Transform::from_translation(gate + Vec3::new(rattle, open * (HIGH - 0.5), 0.0)), Paint::Own);
    for i in 0..place.braziers.len() {
        let at = gate + Vec3::new((i as f32 - (place.braziers.len() as f32 - 1.0) * 0.5) * 0.42, HIGH - 0.28, -TILE * 0.5 - 0.02);
        easel.put_light("ball", Transform::from_translation(at).with_scale(Vec3::splat(0.045)), Paint::Light(if lit(i) { FIRE * 3.0 } else { COLD * 0.5 }));
    }
    easel.lamp(v3(place.exit, HIGH * 0.8), MOON, 120.0, 8.0);
}
