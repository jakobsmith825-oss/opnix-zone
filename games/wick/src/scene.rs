//! What it looks like: the house, a lantern in a hand, cages, and what stands in the dark.
//!
//! The house is built once ([`build`]). All that moves or shines is asked for anew in every
//! frame ([`draw`]). The weather has a file of its own, [`crate::storm`].

use crate::{
    house::{End, News},
    place::{BESIDE, Kind, Place, TILE, Tile, Weapon, middle},
    pictures::{self, Picture},
    round::Round,
    stuff::furniture,
    small::{Mood, SPOT_SECONDS, Small, loudness},
    storm::{self, LINTEL, NIGHT, SILL, Storm},
    walker::{Fall, Fx, LOW, LUNGED_SECONDS, METRES_PER_STEP, Pose, SWING_SECONDS},
};
use oz_arcade::{
    easel::{Air, Surface, around},
    prelude::*,
    sparks::Spark,
};
use oz_core::rng::Rng;
use std::{f32::consts::PI, sync::Arc};

pub const HIGH: f32 = 3.5;
const EYES: f32 = 1.62;
/// How thick the walls to the outside are.
const OUTER: f32 = 0.4;
const DOOR_HIGH: f32 = 2.55;

const FIRE: Vec3 = Vec3::new(1.0, 0.52, 0.18);
pub const LANTERN: Vec3 = Vec3::new(1.0, 0.70, 0.40);
/// Where a child is caged there is a glimmer, so that it is found in the dark.
const COLD: Vec3 = Vec3::new(0.25, 0.5, 0.9);
/// Their eyes. Nothing else in the house has this color.
pub const EYE: Vec3 = Vec3::new(0.86, 1.0, 0.55);
const SKIN: Vec3 = Vec3::splat(0.0025);
const TEETH: Vec3 = Vec3::new(0.10, 0.09, 0.055);

pub const WOOD: Vec3 = Vec3::new(0.17, 0.085, 0.045);
const BOARDS: Vec3 = Vec3::new(0.24, 0.13, 0.07);
pub const PLASTER: Vec3 = Vec3::new(0.24, 0.22, 0.19);
pub const SHEET: Vec3 = Vec3::new(0.42, 0.40, 0.37);
pub const VELVET: Vec3 = Vec3::new(0.22, 0.02, 0.025);
pub const BRASS: Vec3 = Vec3::new(0.35, 0.22, 0.08);
pub const IRON: Vec3 = Vec3::new(0.07, 0.065, 0.06);

/// Half of how wide a cage is, and how high, in metres.
const CAGE: (f32, f32) = (0.46, 1.18);
/// How far a freed child comes out, from the middle of its cage. (+Z is the cage's door.)
const OUT_METRES: f32 = 0.85;
/// It waits inside for as long as somebody is this near to where it wants to stand.
const ROOM_METRES: f32 = 1.0;
/// What is in a cage has cold eyes, and warm ones once it is free.
const CHILD_EYE: Vec3 = Vec3::new(0.30, 0.62, 1.0);
const FREED_EYE: Vec3 = Vec3::new(1.0, 0.62, 0.25);

/// Built in pieces this many tiles wide, so that what is not in view is not drawn.
const PIECE: i32 = 5;

fn v3(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

fn ground_of(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}

/// What is on the walls and the floor of a room: each is of its own.
fn paper(kind: Kind) -> (Surface, Vec3) {
    match kind {
        Kind::Library => (Surface::Paper, Vec3::new(0.06, 0.105, 0.08)),
        Kind::Nursery => (Surface::Paper, Vec3::new(0.38, 0.27, 0.27)),
        Kind::Bathroom => (Surface::Tiles, Vec3::new(0.26, 0.32, 0.31)),
        Kind::Bedroom => (Surface::Paper, Vec3::new(0.17, 0.17, 0.28)),
        Kind::Kitchen => (Surface::Tiles, Vec3::new(0.34, 0.31, 0.24)),
        Kind::Dining => (Surface::Paper, Vec3::new(0.32, 0.08, 0.07)),
        Kind::Storeroom => (Surface::Chipped, Vec3::new(0.20, 0.18, 0.15)),
        Kind::Music => (Surface::Paper, Vec3::new(0.30, 0.22, 0.09)),
        Kind::Hall => (Surface::Paper, Vec3::new(0.28, 0.22, 0.13)),
        Kind::Passage => (Surface::Paper, Vec3::new(0.20, 0.13, 0.13)),
    }
}

fn ground(kind: Kind) -> (Surface, Vec3) {
    match kind {
        Kind::Bathroom => (Surface::Tiles, Vec3::new(0.30, 0.31, 0.29)),
        Kind::Kitchen => (Surface::Tiles, Vec3::new(0.22, 0.15, 0.10)),
        Kind::Storeroom => (Surface::Cobble, Vec3::new(0.16, 0.15, 0.13)),
        Kind::Library | Kind::Music => (Surface::Planks, BOARDS * 0.75),
        Kind::Nursery => (Surface::Planks, Vec3::new(0.30, 0.24, 0.19)),
        Kind::Hall => (Surface::Marble, Vec3::new(0.24, 0.21, 0.18)),
        _ => (Surface::Planks, BOARDS),
    }
}

/// All that never moves.
/// Gives back what hangs on the walls: some of it is not always the same.
fn build(easel: &mut Easel, place: &Place) -> Vec<Picture> {
    let mut hung = Vec::new();
    easel.clear();
    let mut rng = Rng::new(11);
    for top in (0..place.deep).step_by(PIECE as usize) {
        for left in (0..place.wide).step_by(PIECE as usize) {
            let mut s = Sculpt::new();
            for y in top..(top + PIECE).min(place.deep) {
                for x in left..(left + PIECE).min(place.wide) {
                    match place.tile(x, y) {
                        Tile::Outside => {}
                        Tile::Wall => wall(&mut s, place, x, y),
                        Tile::Window => window(&mut s, place, x, y),
                        _ => room(&mut s, place, x, y, &mut rng, &mut hung),
                    }
                }
            }
            easel.build(s);
        }
    }
    let mut s = Sculpt::new();
    storm::trees(&mut s, place);
    easel.build(s);
    easel.air = Some(Air {
        name: "mansion".into(),
        sky: Arc::new(|way: Vec3| NIGHT * (0.010 + 0.015 * way.y.max(0.0))),
        sun_from: Vec3::Y,
        sun: Vec3::ZERO,
        lux: 0.0,
        fill: 1.0,
        fog: Vec3::new(0.002, 0.0028, 0.004),
        fog_far: 19.0,
        shadow_far: 20.0,
    });
    hung
}

/// How far a wall reaches from its middle, west and east or north and south. To the outside it is
/// thin, so that windows are no tunnels.
fn thickness(place: &Place, x: i32, y: i32) -> [(f32, f32); 2] {
    let half = TILE * 0.5;
    [(1, 0), (0, 1)].map(|(dx, dy)| {
        let out = |sign: i32| place.tile(x + dx * sign, y + dy * sign) == Tile::Outside;
        if out(-1) { (half - OUTER, half) } else if out(1) { (-half, OUTER - half) } else { (-half, half) }
    })
}

/// A piece of wall from one height to another.
fn slab(s: &mut Sculpt, place: &Place, x: i32, y: i32, (low, high): (f32, f32), ink: Vec3) {
    let [(west, east), (north, south)] = thickness(place, x, y);
    let at = v3(middle(x, y), (low + high) * 0.5) + Vec3::new((west + east) * 0.5, 0.0, (north + south) * 0.5);
    s.block(at, Vec3::new(east - west, high - low, south - north), ink);
}

fn wall(s: &mut Sculpt, place: &Place, x: i32, y: i32) {
    // Only what somebody can see.
    if (-1..=1).any(|i| (-1..=1).any(|j| !matches!(place.tile(x + i, y + j), Tile::Wall | Tile::Window | Tile::Outside))) {
        s.of(Surface::Paper);
        slab(s, place, x, y, (0.0, HIGH), WOOD);
    }
}

/// Stands in a tile and looks one way: -Z is there.
fn turned(x: i32, y: i32, (dx, dy): (i32, i32)) -> Transform {
    Transform::from_translation(v3(middle(x, y), 0.0)).looking_to(Vec3::new(dx as f32, 0.0, dy as f32), Vec3::Y)
}

fn window(s: &mut Sculpt, place: &Place, x: i32, y: i32) {
    let Some(out) = BESIDE.into_iter().find(|(dx, dy)| place.tile(x + dx, y + dy) == Tile::Outside) else { return };
    let (surface, ink) = paper(place.room(x - out.0, y - out.1));
    s.of(surface);
    slab(s, place, x, y, (0.0, SILL), ink);
    slab(s, place, x, y, (LINTEL, HIGH), ink);
    // Its inner side is at +Z.
    let at = turned(x, y, out);
    let put = |s: &mut Sculpt, p: Vec3, size: Vec3, ink: Vec3| { s.block_at(at * Transform::from_translation(p), size, ink); };
    let (inner, tall, mid) = (TILE * 0.5, LINTEL - SILL, (LINTEL + SILL) * 0.5);
    s.of(Surface::Grain);
    put(s, Vec3::new(0.0, SILL, inner - 0.1), Vec3::new(TILE, 0.07, 0.5), WOOD);
    put(s, Vec3::new(0.0, LINTEL, inner - 0.18), Vec3::new(TILE, 0.1, 0.44), WOOD);
    for side in [-1.0, 1.0] {
        put(s, Vec3::new(side * (inner - 0.09), mid, inner - 0.2), Vec3::new(0.18, tall, 0.4), WOOD);
    }
    // Bars between the panes.
    for bar in [-0.52, 0.0, 0.52] {
        put(s, Vec3::new(bar, mid, inner - 0.26), Vec3::new(if bar == 0.0 { 0.08 } else { 0.035 }, tall, 0.05), WOOD * 0.7);
    }
    for k in [0.28, 0.62] {
        put(s, Vec3::new(0.0, SILL + tall * k, inner - 0.26), Vec3::new(TILE, 0.035, 0.05), WOOD * 0.7);
    }
    // Heavy curtains, in folds, on a rod.
    s.of(Surface::Fabric);
    for side in [-1.0, 1.0] {
        for i in 0..5 {
            let p = at.transform_point(Vec3::new(side * (inner - 0.04 - i as f32 * 0.085), 0.0, inner + 0.13 + (i % 2) as f32 * 0.045));
            s.rod(p + Vec3::Y * 0.06, p + Vec3::Y * (LINTEL + 0.16), 0.062, 0.05, VELVET * if i % 2 == 0 { 0.7 } else { 1.0 });
        }
    }
    s.plain().rod(at.transform_point(Vec3::new(-inner, LINTEL + 0.18, inner + 0.15)), at.transform_point(Vec3::new(inner, LINTEL + 0.18, inner + 0.15)), 0.025, 0.025, BRASS);
}

/// Everything about one tile people walk on.
fn room(s: &mut Sculpt, place: &Place, x: i32, y: i32, rng: &mut Rng, hung: &mut Vec<Picture>) {
    let at = v3(middle(x, y), 0.0);
    let house_room = place.room(x, y);
    let ink = paper(house_room);
    let kind = place.tile(x, y);
    if matches!(kind, Tile::Gate | Tile::Exit) {
        // Wet steps, and a small roof on two posts.
        s.wet(Surface::Cobble).block(at - Vec3::Y * 0.12, Vec3::new(TILE * 1.6, 0.2, TILE), PLASTER);
        if kind == Tile::Gate {
            s.of(Surface::Paper).block(at + Vec3::new(0.0, (LINTEL + HIGH) * 0.5, OUTER * 0.5 - TILE * 0.5), Vec3::new(TILE, HIGH - LINTEL, OUTER), ink.1);
            s.of(Surface::Grain).block(at + Vec3::new(0.0, LINTEL, -TILE * 0.5 + 0.1), Vec3::new(TILE, 0.14, 0.5), WOOD);
            for side in [-1.0, 1.0] {
                s.block(at + Vec3::new(side * (TILE * 0.5 - 0.06), LINTEL * 0.5, -TILE * 0.5 + 0.1), Vec3::new(0.12, LINTEL, 0.5), WOOD);
            }
        }
        s.plain();
        return;
    }
    // Varnished, waxed or damp: every floor mirrors the flames, and the lightning.
    let floor = ground(house_room);
    s.wet(floor.0).block(at - Vec3::Y * 0.1, Vec3::new(TILE, 0.2, TILE), floor.1 * rng.range(0.9, 1.05));
    s.of(Surface::Plaster).block(at + Vec3::Y * (HIGH + 0.1), Vec3::new(TILE, 0.2, TILE), PLASTER);
    s.of(Surface::Grain).block(at + Vec3::Y * (HIGH - 0.07), Vec3::new(TILE, 0.14, 0.16), WOOD);
    // A runner along the great passage, and to the front door.
    if y == 7 || (kind == Tile::Floor && x == 13 && y > 8) {
        let size = if y == 7 { Vec3::new(TILE, 0.012, 1.3) } else { Vec3::new(1.3, 0.012, TILE) };
        s.of(Surface::Fabric).block(at + Vec3::Y * 0.006, size, VELVET);
        s.block(at + Vec3::Y * 0.004, size + if y == 7 { Vec3::Z } else { Vec3::X } * 0.14, BRASS * 0.7);
    }
    let shut = |(dx, dy): (i32, i32)| matches!(place.tile(x + dx, y + dy), Tile::Wall | Tile::Window);
    for way in BESIDE {
        if shut(way) {
            face(s, turned(x, y, way), place.tile(x + way.0, y + way.1) == Tile::Window, kind == Tile::Floor, ink, rng, hung);
        }
    }
    match kind {
        Tile::Doorway => {
            let way = if shut((1, 0)) { (0, 1) } else { (1, 0) };
            let at = turned(x, y, way);
            let papers = [1.0, -1.0].map(|side| {
                let (x, y) = Place::under(ground_of(at.transform_point(Vec3::Z * side * TILE)));
                paper(place.room(x, y))
            });
            doorway(s, at, papers);
        },
        Tile::Stand => stand(s, at),
        Tile::Stuff(stuff) => {
            // With its back to a wall, if there is one.
            let back = BESIDE.into_iter().rev().find(|way| shut(*way)).unwrap_or((0, 1));
            furniture(s, stuff, turned(x, y, back), rng);
        }
        _ => {}
    }
}

/// What is on a wall: panels, a rail, a cornice, and now and then somebody's portrait.
fn face(s: &mut Sculpt, at: Transform, window: bool, pictures: bool, paper: (Surface, Vec3), rng: &mut Rng, hung: &mut Vec<Picture>) {
    let edge = -TILE * 0.5;
    let put = |s: &mut Sculpt, p: Vec3, size: Vec3, ink: Vec3| { s.block_at(at * Transform::from_translation(p), size, ink); };
    let rail = if window { SILL - 0.08 } else { 1.05 };
    if !window {
        s.of(paper.0);
        put(s, Vec3::new(0.0, HIGH * 0.5, edge + 0.005), Vec3::new(TILE, HIGH, 0.012), paper.1);
    }
    // (Where the walls are tiled there are no panels.)
    if matches!(paper.0, Surface::Tiles | Surface::Chipped) {
        s.plain();
        return;
    }
    s.of(Surface::Grain);
    put(s, Vec3::new(0.0, rail * 0.5, edge + 0.015), Vec3::new(TILE, rail, 0.03), WOOD * 0.85);
    put(s, Vec3::new(0.0, 0.09, edge + 0.035), Vec3::new(TILE, 0.18, 0.07), WOOD);
    put(s, Vec3::new(0.0, rail, edge + 0.035), Vec3::new(TILE, 0.06, 0.07), WOOD);
    put(s, Vec3::new(0.0, HIGH - 0.09, edge + 0.05), Vec3::new(TILE, 0.18, 0.1), WOOD);
    for i in 0..3 {
        put(s, Vec3::new((i as f32 - 1.0) * TILE / 3.0, 0.2 + (rail - 0.25) * 0.5, edge + 0.03), Vec3::new(TILE / 3.0 - 0.16, rail - 0.4, 0.025), WOOD * 1.25);
    }
    const PICTURES: f32 = 0.42;
    if !window && pictures && rng.chance(PICTURES) {
        hung.push(pictures::hang(s, at * Transform::from_xyz(0.0, 0.0, edge + 0.03), hung.len(), rng));
    }
    s.plain();
}

/// One goes along Z.
/// `papers`: of the rooms before and behind it.
fn doorway(s: &mut Sculpt, at: Transform, papers: [(Surface, Vec3); 2]) {
    let put = |s: &mut Sculpt, p: Vec3, size: Vec3, ink: Vec3| { s.block_at(at * Transform::from_translation(p), size, ink); };
    for (side, (surface, ink)) in [1.0, -1.0].into_iter().zip(papers) {
        s.of(surface);
        put(s, Vec3::new(0.0, (DOOR_HIGH + HIGH) * 0.5, side * TILE * 0.25), Vec3::new(TILE, HIGH - DOOR_HIGH, TILE * 0.5), ink);
    }
    s.of(Surface::Grain);
    for side in [-1.0, 1.0] {
        put(s, Vec3::new(side * (TILE * 0.5 - 0.14), DOOR_HIGH * 0.5, 0.0), Vec3::new(0.28, DOOR_HIGH, TILE + 0.06), WOOD);
    }
    put(s, Vec3::new(0.0, DOOR_HIGH, 0.0), Vec3::new(TILE, 0.16, TILE + 0.08), WOOD);
}

/// A cage without its door: rusty bars, a lid, a ring to hang it from, and rags.
pub fn stand(s: &mut Sculpt, at: Vec3) {
    const BARS: i32 = 6;
    let (half, high) = CAGE;
    let rust = Vec3::new(0.065, 0.034, 0.022);
    s.of(Surface::Corroded);
    for (y, thick) in [(0.03, 0.06), (high, 0.05)] {
        s.block(at + Vec3::Y * y, Vec3::new(half * 2.0 + 0.06, thick, half * 2.0 + 0.06), rust);
    }
    for i in 0..=BARS {
        let k = (i as f32 / BARS as f32 * 2.0 - 1.0) * half;
        for (x, z) in [(k, -half), (-half, k), (half, k)] {
            s.rod(at + Vec3::new(x, 0.0, z), at + Vec3::new(x, high, z), 0.014, 0.014, rust);
        }
    }
    for y in [0.42, 0.82] {
        s.block(at + Vec3::new(0.0, y, -half), Vec3::new(half * 2.0, 0.035, 0.02), rust);
        for side in [-1.0, 1.0] {
            s.block(at + Vec3::new(side * half, y, 0.0), Vec3::new(0.02, 0.035, half * 2.0), rust);
        }
    }
    s.ring(at + Vec3::Y * (high + 0.1), Vec3::X, 0.08, 0.014, rust);
    // What it slept on, and how often it has counted the nights.
    s.of(Surface::Fabric).ball(at + Vec3::new(0.05, 0.07, -0.08), Vec3::new(0.34, 0.045, 0.28), SHEET * 0.35);
    s.plain();
}

/// A child in a cage, or one that is free. It is made like the small ones: it might have become one.
/// `at`: on the floor of the cage. `free`: if it is, how far it has come out, 0..1.
fn child(easel: &mut Easel, at: Transform, free: Option<f32>, which: usize, time: f32) {
    /// So near it comes to the bars, and puts an arm through them.
    const BEGS_METRES: f32 = 3.2;
    let time = time + which as f32 * 2.7;
    let on = at * Transform::from_xyz(0.0, 0.0, free.unwrap_or(0.0) * OUT_METRES);
    let free = free.is_some();
    // It turns after whoever is there.
    let off = easel.eye.translation - on.translation;
    let begs = !free && off.with_y(0.0).length() < BEGS_METRES;
    let me = Transform::from_translation(on.translation).with_rotation(Quat::from_rotation_y(f32::atan2(-off.x, -off.z)));
    let rock = (time * 1.1).sin();
    let hip = me * if free { Transform::from_xyz(0.0, 0.34, 0.0) } else { Transform::from_xyz(0.0, 0.13, 0.1).with_rotation(Quat::from_rotation_x(-0.22 + 0.07 * rock)) }.with_scale(Vec3::splat(0.85));
    easel.put("small body", hip, Paint::Own);
    easel.put("small shirt", hip, Paint::Own);
    let tilt = if free { 0.08 * rock } else { 0.28 * (time * 0.37).sin() };
    let neck = hip.transform_point(Vec3::Y * 0.52);
    let head = Transform::from_translation(neck).with_rotation(me.rotation * Quat::from_euler(EulerRot::YXZ, 0.0, 0.12, tilt)).with_scale(Vec3::splat(0.85)) * Transform::from_xyz(0.0, -0.03, -0.03);
    easel.put("small head", head, Paint::Own);
    easel.put("small jaw", head * Transform::from_xyz(0.0, 0.005, -0.03).with_rotation(Quat::from_rotation_x(-0.05)), Paint::Own);
    let blink = (time * 0.23).fract() < 0.03;
    for side in [-1.0, 1.0] {
        easel.put_light("ball", head * Transform::from_xyz(side * 0.048, 0.085, -0.122).with_scale(Vec3::new(0.021, if blink { 0.002 } else { 0.021 }, 0.011)), Paint::Light(if free { FREED_EYE } else { CHILD_EYE } * 2.6));
    }
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        let shoulder = hip.transform_point(Vec3::new(side * 0.09, 0.38, 0.0));
        let hand = me.transform_point(match (free, begs && i == 1) {
            // Both hands around the flame.
            (true, _) => Vec3::new(side * 0.045, 0.60, -0.27),
            // Out between the bars, and it gropes.
            (_, true) => Vec3::new(0.12 + 0.05 * (time * 2.1).sin(), 0.62 + 0.04 * (time * 2.9).sin(), -0.72),
            _ => Vec3::new(side * 0.2, 0.60 + 0.02 * rock, -0.40),
        });
        let elbow = shoulder.lerp(hand, 0.5) + me.rotation * Vec3::new(side * 0.08, -0.10, 0.02);
        let foot = me.transform_point(if free { Vec3::new(side * 0.08, 0.0, 0.0) } else { Vec3::new(side * 0.13, 0.07, -0.22) });
        let root = hip.transform_point(Vec3::new(side * 0.06, 0.02, 0.0));
        let knee = if free { root.lerp(foot, 0.5) } else { me.transform_point(Vec3::new(side * 0.17, 0.42, -0.12)) };
        for (from, to) in [(shoulder, elbow), (elbow, hand), (root, knee), (knee, foot)] {
            bone(easel, from, to);
        }
        easel.put("small hand", Transform::from_translation(hand).with_rotation(me.rotation * Quat::from_rotation_x(if free { 0.5 } else { 0.0 })).with_scale(Vec3::splat(0.85)), Paint::Own);
        easel.put("small hand", Transform::from_translation(foot).with_rotation(me.rotation).with_scale(Vec3::splat(0.85)), Paint::Own);
    }
}

/// How a cage stands: its door is where the room is.
fn cage(place: &Place, i: usize) -> Transform {
    Transform::from_translation(v3(place.stands[i], 0.0))
}

/// The flame in the hands of a child that is free, for an eye that looks from `eye`.
fn held_flame(place: &Place, i: usize, out: f32, eye: Vec3) -> Vec3 {
    let on = cage(place, i).transform_point(Vec3::Z * out * OUT_METRES);
    on + (eye - on).with_y(0.0).normalize_or(Vec3::Z) * 0.27 + Vec3::Y * 0.70
}

/// What is moved about.
fn shapes(easel: &mut Easel) {
    let make = |f: &dyn Fn(&mut Sculpt)| {
        let mut s = Sculpt::new();
        f(&mut s);
        s
    };
    // Half of the front door, from its hinge along +X.
    easel.shape("leaf", make(&|s| {
        let wide = TILE * 0.5 - 0.12;
        s.of(Surface::Grain).block(Vec3::new(wide * 0.5, LINTEL * 0.5, 0.0), Vec3::new(wide, LINTEL - 0.06, 0.08), WOOD * 1.1);
        for (y, tall) in [(0.6, 0.8), (1.85, 1.3)] {
            s.block(Vec3::new(wide * 0.5, y, 0.0), Vec3::new(wide - 0.3, tall, 0.13), WOOD * 1.5);
        }
        s.plain();
        for side in [-1.0, 1.0] {
            s.ball(Vec3::new(wide - 0.1, 1.1, side * 0.09), Vec3::splat(0.045), BRASS * 2.0);
        }
    }));
    easel.shape("stand", make(&|s| stand(s, Vec3::ZERO)));
    pictures::shapes(easel);
    // Half of an inner door, from its hinge along +X.
    easel.shape("inner leaf", make(&|s| {
        let wide = TILE * 0.5 - 0.29;
        s.of(Surface::Grain).block(Vec3::new(wide * 0.5, DOOR_HIGH * 0.5 - 0.03, 0.0), Vec3::new(wide, DOOR_HIGH - 0.08, 0.07), WOOD * 1.25);
        for (y, tall) in [(0.55, 0.75), (1.65, 1.15)] {
            s.block(Vec3::new(wide * 0.5, y, 0.0), Vec3::new(wide - 0.26, tall, 0.1), WOOD * 1.7);
        }
        s.plain();
        for side in [-1.0, 1.0] {
            s.ball(Vec3::new(wide - 0.08, 1.05, side * 0.08), Vec3::splat(0.035), BRASS * 2.0);
        }
        // Something has scratched at it, low down.
        for i in 0..7 {
            let x = wide * 0.3 + i as f32 * 0.035;
            s.rod(Vec3::new(x, 0.9 - (i % 3) as f32 * 0.08, 0.052), Vec3::new(x + 0.05, 0.25 + (i % 2) as f32 * 0.1, 0.052), 0.004, 0.002, Vec3::new(0.3, 0.2, 0.12));
        }
    }));
    // The door of a cage, from its hinge along +X, with the lock at its end.
    easel.shape("cage door", make(&|s| {
        let (half, high) = CAGE;
        let rust = Vec3::new(0.065, 0.034, 0.022);
        s.of(Surface::Corroded);
        for i in 0..=6 {
            let x = i as f32 / 6.0 * half * 2.0;
            s.rod(Vec3::new(x, 0.07, 0.0), Vec3::new(x, high - 0.04, 0.0), 0.014, 0.014, rust);
        }
        for y in [0.1, 0.42, 0.82, high - 0.06] {
            s.block(Vec3::new(half, y, 0.0), Vec3::new(half * 2.0, 0.035, 0.022), rust);
        }
    }));
    easel.shape("lock", make(&|s| {
        s.of(Surface::Corroded).block(Vec3::ZERO, Vec3::new(0.1, 0.12, 0.045), BRASS * 0.8).ring(Vec3::Y * 0.07, Vec3::Z, 0.035, 0.009, IRON * 2.0).ball(Vec3::new(0.0, -0.01, 0.024), Vec3::new(0.012, 0.02, 0.004), Vec3::ZERO);
    }));
    // What the children wear: it was a nightshirt.
    easel.shape("small shirt", make(&|s| {
        s.of(Surface::Fabric).rod(Vec3::Y * -0.06, Vec3::Y * 0.39, 0.15, 0.10, SHEET * 0.55);
        for (a, out) in around(9) {
            s.rod(out * 0.14 + Vec3::Y * -0.04, out * 0.16 - Vec3::Y * (0.10 + 0.05 * (a * 5.0).sin()), 0.04, 0.012, SHEET * 0.45);
        }
    }));
    // The hand that holds the lantern, in the lantern's own measure: a leather glove, and a sleeve.
    let leather = Vec3::new(0.12, 0.055, 0.028);
    easel.shape("glove", make(&|s| {
        s.plain().ball(Vec3::new(0.012, 0.045, 0.035), Vec3::new(0.05, 0.036, 0.05), leather);
        for i in 0..4 {
            // Over the ring, and closed around it.
            let x = -0.036 + i as f32 * 0.025;
            let far = 0.006 * (i as f32 - 1.5).abs();
            s.rod(Vec3::new(x, 0.062, 0.02), Vec3::new(x - 0.002, 0.052, -0.03 + far), 0.0155, 0.0145, leather * 1.2);
            s.rod(Vec3::new(x - 0.002, 0.052, -0.03 + far), Vec3::new(x - 0.002, 0.012, -0.03 + far), 0.0145, 0.012, leather * 1.2);
            s.rod(Vec3::new(x - 0.002, 0.012, -0.03 + far), Vec3::new(x, 0.004, 0.0), 0.012, 0.01, leather);
            s.ball(Vec3::new(x, 0.063, 0.018), Vec3::splat(0.0165), leather * 1.5);
        }
        s.rod(Vec3::new(-0.03, 0.045, 0.045), Vec3::new(-0.052, 0.02, 0.0), 0.017, 0.013, leather * 1.2);
        s.rod(Vec3::new(0.02, 0.04, 0.07), Vec3::new(0.05, 0.0, 0.17), 0.034, 0.042, leather).ring(Vec3::new(0.052, -0.004, 0.18), Vec3::new(0.3, -0.36, 1.0), 0.042, 0.01, leather * 2.0);
        // (Smooth: this close a weave is as coarse as a rope.)
        s.rod(Vec3::new(0.054, -0.005, 0.18), Vec3::new(0.26, -0.33, 0.85), 0.05, 0.085, Vec3::new(0.06, 0.055, 0.07));
    }));
    // A fist about its own middle, for the other hand; what it holds stands up along +Y.
    easel.shape("fist", make(&|s| {
        s.plain().ball(Vec3::new(0.0, 0.0, 0.02), Vec3::new(0.042, 0.05, 0.045), leather);
        for i in 0..4 {
            let y = 0.034 - i as f32 * 0.023;
            s.rod(Vec3::new(-0.03, y, 0.02), Vec3::new(-0.015, y, -0.036), 0.014, 0.013, leather * 1.2).rod(Vec3::new(-0.015, y, -0.036), Vec3::new(0.026, y, -0.022), 0.013, 0.011, leather * 1.2);
        }
        s.rod(Vec3::new(0.0, -0.02, 0.05), Vec3::new(-0.03, -0.1, 0.16), 0.034, 0.042, leather);
        s.rod(Vec3::new(-0.03, -0.1, 0.16), Vec3::new(-0.16, -0.42, 0.7), 0.05, 0.085, Vec3::new(0.06, 0.055, 0.07));
    }));
    easel.shape("knife", make(&|s| {
        s.of(Surface::Grain).rod(Vec3::Y * -0.07, Vec3::Y * 0.06, 0.014, 0.012, WOOD);
        s.plain().block(Vec3::Y * 0.065, Vec3::new(0.05, 0.01, 0.02), BRASS);
        s.wet(Surface::Sheet).block(Vec3::Y * 0.15, Vec3::new(0.03, 0.17, 0.004), Vec3::splat(0.4)).plate(&[Vec3::new(-0.015, 0.235, 0.0), Vec3::new(0.015, 0.235, 0.0), Vec3::new(0.015, 0.31, 0.0)], Vec3::splat(0.4));
    }));
    easel.shape("poker", make(&|s| {
        s.of(Surface::Grime).rod(Vec3::Y * -0.1, Vec3::Y * 0.52, 0.011, 0.01, IRON * 2.0).ring(Vec3::Y * -0.13, Vec3::Z, 0.026, 0.008, BRASS).rod(Vec3::Y * 0.42, Vec3::new(0.09, 0.49, 0.0), 0.01, 0.005, IRON * 2.0);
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
    // Another player, 1.75 m tall, looking toward -Z.
    let coat = Vec3::new(0.075, 0.06, 0.05);
    easel.shape("friend coat", make(&|s| {
        s.of(Surface::Fabric).rod(Vec3::Y * 0.42, Vec3::Y * 0.95, 0.27, 0.17, coat).rod(Vec3::Y * 0.95, Vec3::Y * 1.4, 0.17, 0.21, coat).ball(Vec3::Y * 1.38, Vec3::new(0.23, 0.1, 0.14), coat);
        s.plain().ring(Vec3::Y * 0.95, Vec3::Y, 0.175, 0.018, IRON * 2.0);
    }));
    easel.shape("friend scarf", make(&|s| {
        s.of(Surface::Fabric).ring(Vec3::Y * 1.47, Vec3::Y, 0.09, 0.045, Vec3::ONE).rod(Vec3::new(0.05, 1.45, 0.12), Vec3::new(0.09, 1.0, 0.2), 0.04, 0.05, Vec3::ONE).rod(Vec3::new(-0.05, 1.45, -0.12), Vec3::new(-0.07, 1.12, -0.2), 0.04, 0.05, Vec3::ONE);
    }));
    easel.shape("friend head", make(&|s| {
        s.ball(Vec3::Y * 0.12, Vec3::new(0.095, 0.125, 0.11), Vec3::new(0.36, 0.24, 0.17));
        for side in [-1.0, 1.0] {
            s.ball(Vec3::new(side * 0.036, 0.13, -0.1), Vec3::new(0.013, 0.016, 0.01), Vec3::splat(0.01));
        }
        s.ball(Vec3::new(0.0, 0.1, -0.112), Vec3::new(0.014, 0.022, 0.02), Vec3::new(0.34, 0.21, 0.15));
        s.of(Surface::Fabric).rod(Vec3::Y * 0.185, Vec3::Y * 0.2, 0.19, 0.18, coat * 0.8).rod(Vec3::Y * 0.2, Vec3::Y * 0.31, 0.115, 0.1, coat * 0.8);
    }));
    easel.shape("friend arm", make(&|s| {
        s.of(Surface::Fabric).rod(Vec3::ZERO, Vec3::Y * -0.5, 0.06, 0.05, coat);
        s.plain().ball(Vec3::Y * -0.55, Vec3::new(0.035, 0.055, 0.04), Vec3::new(0.36, 0.24, 0.17));
    }));
    easel.shape("friend leg", make(&|s| {
        s.of(Surface::Fabric).rod(Vec3::ZERO, Vec3::Y * -0.55, 0.075, 0.055, coat * 0.6);
        s.plain().ball(Vec3::new(0.0, -0.57, -0.05), Vec3::new(0.055, 0.045, 0.12), IRON);
    }));
    // The small ones, looking toward -Z. Hardly more than a hole in the light. Their back, from the
    // hip along +Y: starved, every rib and every knuckle of the spine to be seen.
    easel.shape("small body", make(&|s| {
        s.ball(Vec3::Y * 0.02, Vec3::new(0.085, 0.06, 0.06), SKIN).rod(Vec3::ZERO, Vec3::Y * 0.2, 0.045, 0.04, SKIN).ball(Vec3::Y * 0.3, Vec3::new(0.095, 0.13, 0.075), SKIN);
        for i in 0..5 {
            s.ring(Vec3::Y * (0.2 + i as f32 * 0.045), Vec3::new(0.0, 1.0, 0.25), 0.082 + 0.008 * (i % 3) as f32, 0.008, SKIN * 1.6);
        }
        for i in 0..9 {
            s.ball(Vec3::new(0.0, i as f32 * 0.05, 0.062 + 0.012 * (i as f32 * 0.4).sin()), Vec3::new(0.014, 0.017, 0.022), SKIN * 1.6);
        }
        s.rod(Vec3::Y * 0.4, Vec3::Y * 0.52, 0.026, 0.022, SKIN);
    }));
    easel.shape("small head", make(&|s| {
        s.ball(Vec3::new(0.0, 0.1, 0.0), Vec3::new(0.105, 0.165, 0.13), SKIN).ball(Vec3::new(0.0, 0.03, -0.05), Vec3::new(0.085, 0.05, 0.075), SKIN);
        // (Long rather than round.) Hollows around the eyes, and an upper row of teeth, too many.
        for side in [-1.0, 1.0] {
            s.ring(Vec3::new(side * 0.052, 0.085, -0.122), Vec3::new(side * 0.35, 0.0, -1.0), 0.036, 0.008, SKIN * 0.4);
        }
        for i in 0..11 {
            let a = (i as f32 - 5.0) * 0.24;
            let at = Vec3::new(a.sin() * 0.07, 0.0, -0.05 - a.cos() * 0.062);
            s.rod(at, at - Vec3::Y * (0.022 + 0.012 * (i % 3) as f32), 0.006, 0.001, TEETH);
        }
        for (a, out) in around(9) {
            s.rod(out * 0.07 + Vec3::Y * 0.21, out * 0.15 + Vec3::new(0.0, 0.2 - 0.08 * (a * 3.0).sin(), 0.05), 0.005, 0.001, SKIN);
        }
    }));
    // Its jaw, about its hinge.
    easel.shape("small jaw", make(&|s| {
        s.ball(Vec3::new(0.0, -0.012, -0.075), Vec3::new(0.07, 0.022, 0.062), SKIN);
        for i in 0..9 {
            let a = (i as f32 - 4.0) * 0.27;
            let at = Vec3::new(a.sin() * 0.062, 0.0, -0.075 - a.cos() * 0.052);
            s.rod(at, at + Vec3::Y * (0.02 + 0.01 * (i % 2) as f32), 0.006, 0.001, TEETH);
        }
    }));
    // One bone, 1 long, along +Y; knobs at its ends.
    easel.shape("small bone", make(&|s| {
        s.rod(Vec3::ZERO, Vec3::Y, 0.021, 0.015, SKIN).ball(Vec3::ZERO, Vec3::new(0.03, 0.05, 0.03), SKIN).ball(Vec3::Y, Vec3::new(0.022, 0.04, 0.022), SKIN);
    }));
    easel.shape("small hand", make(&|s| {
        s.ball(Vec3::Y * 0.012, Vec3::new(0.026, 0.014, 0.03), SKIN);
        for i in -2..=2 {
            let way = Vec3::new(i as f32 * 0.35, 0.0, -1.0).normalize();
            s.rod(Vec3::Y * 0.014, way * 0.075 + Vec3::Y * 0.035, 0.008, 0.007, SKIN).rod(way * 0.075 + Vec3::Y * 0.035, way * 0.15, 0.007, 0.001, SKIN);
        }
    }));
}

#[derive(Resource, Default)]
pub struct Scene {
    made: bool,
    time: f32,
    pub storm: Storm,
    /// Thunder is heard in this frame.
    pub thunder: bool,
    /// How bright the lantern is now, 0..1: it follows the flame a little behind.
    glow: f32,
    /// How much of a stride is in the view, 0..1.
    going: f32,
    hung: Vec<Picture>,
    /// What the left hand held last: it is seen to the end of the stroke.
    held: Option<Weapon>,
    /// How far each inner door is open, 0..1.
    doors: Vec<f32>,
    cages: Vec<f32>,
    /// How far each freed child has come out, 0..1.
    out: Vec<f32>,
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
        s.hung = build(easel, &r.place);
    }
    let paused = room.playing() && room.paused;
    let dt = if paused { 0.0 } else { time.delta_secs().min(0.1) };
    s.time += dt;
    s.thunder = s.storm.step(dt);
    if room.playing() {
        feel(s, &r, &mut sparks, &mut hud, paused);
        look(s, &r, easel, &settings, dt);
        for (id, pose) in &r.others {
            friend(easel, pose, room.color(*id), s.time + *id as f32 * 3.1);
        }
        for (i, small) in r.house.small.iter().enumerate() {
            one(easel, small, i, s.time, lunge(&r, i, easel.eye));
        }
    } else {
        rest(s, &r.place, easel);
    }
    storm::draw(&s.storm, &r.place, &r.house.doors, easel, &mut sparks, s.time, 0.15 + 0.85 * settings.get("flash"));
    things(s, &r, room.playing(), easel, &mut sparks, dt);
}

/// Behind the menus: the hall and the storm. When it lightens, somebody stands there.
fn rest(s: &mut Scene, place: &Place, easel: &mut Easel) {
    let door = v3(place.gate, 0.0);
    let at = door + Vec3::new(-1.6 + 0.35 * (s.time * 0.09).sin(), 1.35, -6.4);
    easel.eye = Transform::from_translation(at).looking_at(door + Vec3::new(-0.6, 1.45, 0.0), Vec3::Y);
    easel.dim = 1.0;
    s.glow = 0.0;
    let flash = s.storm.flash();
    if flash > 0.05 {
        let mut small = Small::standing(place.gate + Vec2::new(-3.4, -2.2), 0.35);
        small.mood = Mood::Spot(0.0);
        one(easel, &small, 0, s.time, None);
    }
}

/// How long one looks into its face.
const LUNGE_SECONDS: f32 = 0.9;

/// Where one is that has caught somebody: up from the floor and into the face.
fn lunge(r: &Round, i: usize, eye: Transform) -> Option<Transform> {
    let since = match (r.me.grab, r.me.fallen) {
        (Some((by, since)), _) if by == i => since,
        (_, Some((Fall::Caught(by), since))) if by == i && since < LUNGE_SECONDS => since,
        _ => return None,
    };
    let k = 1.0 - (1.0 - (since / LUNGED_SECONDS).min(1.0)).powi(3);
    // (Its head hangs forward: closer than this and the eyes are behind one's own.)
    let far = 1.4 - 0.5 * k;
    Some(eye * Transform::from_xyz((since * 47.0).sin() * 0.012, -0.93 + 0.03 * (since * 39.0).sin(), -far).with_rotation(Quat::from_rotation_y(PI)))
}

/// One of the small ones. `held` puts it somewhere else than where it walks.
///
/// Nothing about it is smooth: its limbs jump from one pose to the next a few times a second. It
/// crawls with its elbows above its back, and only gets up when it has seen somebody.
fn one(easel: &mut Easel, small: &Small, which: usize, time: f32, held: Option<Transform>) {
    const POSES_PER_SECOND: f32 = 11.0;
    const BACK: f32 = 0.46;
    let tick = ((time + which as f32 * 0.037) * POSES_PER_SECOND).floor();
    // -1..1, another one for each limb and pose.
    let odd = |k: f32| ((tick * 12.989 + k * 78.233 + which as f32 * 37.7).sin() * 43_758.547).fract();
    let stunned = matches!(small.mood, Mood::Stunned(_));
    let shakes = small.shakes() || held.is_some();
    let hunts = small.hunts() || shakes;
    // It gets up at once, as if pulled by a string.
    let rise = match small.mood {
        _ if held.is_some() => 1.0,
        Mood::Spot(left) => ((SPOT_SECONDS - left) / 0.12).clamp(0.0, 1.0),
        _ => 0.0,
    };
    let at = held.unwrap_or(Transform::from_translation(v3(small.at, 0.0)).with_rotation(Quat::from_rotation_y(small.yaw)));
    let low = if stunned { 0.07 } else { 0.27 + 0.02 * odd(1.0) };
    let hip = at * Transform::from_xyz(0.0, low + (0.36 - low) * rise, 0.2 * (1.0 - rise)).with_rotation(Quat::from_euler(EulerRot::XYZ, -1.42 + 1.2 * rise, 0.0, 0.10 * odd(2.0) * (1.0 - rise)));
    easel.put("small body", hip, Paint::Own);

    // The head: turned until it should break, and when it sees somebody it shakes, faster than the eye follows.
    let shake = if shakes { Vec3::new((time * 71.0).sin() * 0.16, (time * 97.0).sin() * if held.is_some() { 0.2 } else { 0.62 }, (time * 83.0).sin() * 0.38) } else { Vec3::ZERO };
    let hang = if stunned { 1.3 } else if hunts { 0.35 * odd((tick / 5.0).floor()) } else { 1.5 * ((tick / 9.0).floor() * 2.3 + which as f32).sin() };
    let neck = hip.transform_point(Vec3::Y * 0.52);
    let head = Transform::from_translation(neck).with_rotation(at.rotation * Quat::from_euler(EulerRot::YXZ, shake.y + if hunts { 0.0 } else { 0.5 * odd((tick / 7.0).floor()) }, shake.x, hang * (1.0 - 0.6 * rise) + shake.z)).with_scale(Vec3::splat(1.0 + 0.1 * (which % 3) as f32)) * Transform::from_xyz(0.0, -0.03, -0.05);
    easel.put("small head", head, Paint::Own);
    let gape = if shakes { 1.0 + 0.2 * (time * 60.0).sin() } else if hunts { 0.55 } else { 0.12 + 0.1 * odd(9.0).abs() };
    easel.put("small jaw", head * Transform::from_xyz(0.0, 0.005, -0.03).with_rotation(Quat::from_rotation_x(-gape)), Paint::Own);

    // Four limbs, each of two bones, and the joint always where it should not be.
    let stride = (small.walked * 7.5 * 2.0).floor() / 2.0;
    for (i, (side, front)) in [(-1.0, true), (1.0, true), (1.0, false), (-1.0, false)].into_iter().enumerate() {
        let phase = stride + i as f32 * PI * 0.5;
        let root = hip.transform_point(Vec3::new(side * if front { 0.09 } else { 0.07 }, if front { 0.38 } else { 0.02 }, 0.0));
        let reach = if front { -0.42 } else { 0.30 };
        let crawl = Vec3::new(side * (0.30 + 0.05 * odd(i as f32 + 20.0)), 0.07 * phase.sin().max(0.0), reach + 0.20 * phase.cos());
        // Up on its feet the arms hang down to them, and twitch.
        let up = if front { Vec3::new(side * (0.26 + 0.06 * odd(i as f32 + 30.0)), 0.13 + 0.10 * odd(i as f32 + 40.0).abs(), -0.16) } else { Vec3::new(side * 0.1, 0.0, 0.02) };
        let end = at.transform_point(if stunned { Vec3::new(side * 0.42, 0.02 + 0.05 * odd(i as f32).max(0.0), reach) } else { crawl.lerp(up, rise) });
        let out = at.rotation * Vec3::new(side * 0.16, if stunned { 0.02 } else { BACK - 0.22 * rise - 0.2 }, if front { 0.05 } else { -0.05 } - 0.12 * rise);
        let joint = root.lerp(end, 0.45) + out;
        bone(easel, root, joint);
        bone(easel, joint, end);
        easel.put("small hand", Transform::from_translation(end).with_rotation(at.rotation * Quat::from_euler(EulerRot::YXZ, -side * 0.5, if front { -1.1 * rise } else { 0.0 }, 0.0)), Paint::Own);
    }
    // The eyes. They blink one after the other, and are wide open when they have seen somebody.
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        let blink = stunned || (time * 0.31 + which as f32 * 0.37 + i as f32 * 0.02).fract() < 0.03 && held.is_none();
        let size = if blink { Vec3::new(0.026, 0.002, 0.01) } else if hunts { Vec3::new(0.019, 0.022, 0.012) } else { Vec3::new(0.017, 0.013, 0.01) };
        easel.put_light("ball", head * Transform::from_xyz(side * 0.048, 0.085, -0.122).with_scale(size), Paint::Light(EYE * if stunned { 0.3 } else if hunts { 4.6 } else { 2.4 }));
    }
}

fn bone(easel: &mut Easel, from: Vec3, to: Vec3) {
    let way = to - from;
    easel.put("small bone", Transform::from_translation(from).with_rotation(Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y))).with_scale(Vec3::new(1.0, way.length(), 1.0)), Paint::Own);
}

/// Another player: a long coat, a hat, a scarf in their color, and the lantern. Or all that on the floor.
fn friend(easel: &mut Easel, p: &Pose, color: Vec3, time: f32) {
    let stride = p.walked / METRES_PER_STEP * PI;
    let stand = Transform::from_translation(v3(p.at, if p.down { 0.18 } else { 0.0 })).with_rotation(Quat::from_rotation_y(p.yaw));
    let at = if p.down { stand * Transform::from_xyz(0.0, 0.0, 0.8).with_rotation(Quat::from_euler(EulerRot::XYZ, -PI * 0.5, 0.35, 0.0)) } else { stand * Transform::from_xyz(0.0, 0.02 * stride.cos().abs(), 0.0) };
    easel.put("friend coat", at, Paint::Own);
    easel.put("friend scarf", at, Paint::Tint(color * 0.7));
    let nod = if p.down { 0.0 } else { p.pitch * 0.7 };
    easel.put("friend head", at * Transform::from_xyz(0.0, 1.5, 0.0).with_rotation(Quat::from_rotation_x(nod)), Paint::Own);
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        let swing = if p.down { 0.2 } else { (stride + i as f32 * PI).sin() * 0.45 };
        easel.put("friend leg", at * Transform::from_xyz(side * 0.1, 0.62, 0.0).with_rotation(Quat::from_rotation_x(swing)), Paint::Own);
        // The right one holds the lantern up.
        let lifts = if side > 0.0 && !p.down { 1.25 } else { -swing * 0.7 };
        easel.put("friend arm", at * Transform::from_xyz(side * 0.22, 1.38, 0.0).with_rotation(Quat::from_euler(EulerRot::XYZ, lifts, 0.0, side * 0.1)), Paint::Own);
    }
    if p.down {
        // Only the color is seen in the dark, so that one is found.
        easel.lamp(v3(p.at, 0.7), color, 160.0 + 50.0 * (time * 2.5).sin(), 3.5);
        return;
    }
    if let Some(weapon) = p.weapon {
        easel.put(weapon_shape(weapon), stand * Transform::from_xyz(-0.26, 0.85, -0.05).with_rotation(Quat::from_rotation_x(-1.2)), Paint::Own);
    }
    let hand = stand * Transform::from_xyz(0.27, 1.22, -0.55);
    easel.put_light("lantern", hand, Paint::Own);
    if p.hooded {
        easel.put_light("hood", hand, Paint::Own);
    }
    if p.oil > 0.0 {
        let power = if p.hooded { 0.09 } else { 0.55 + 0.45 * (p.oil / 0.3).min(1.0) } * flicker(time, 4.0);
        let flame = hand.transform_point(Vec3::Y * -0.24);
        // (The light hangs a little ahead of the flame, or it would bleach the coat.)
        let ahead = hand.forward() * 0.45;
        easel.put_light("ball", Transform::from_translation(flame).with_scale(Vec3::new(0.016, 0.045, 0.016) * (0.6 + 0.4 * power)), Paint::Light(LANTERN * (1.0 + 5.0 * power)));
        easel.lamp(flame + ahead + Vec3::Y * 0.2, LANTERN, 380.0 * power, 8.0);
    }
}

/// What just happened is seen.
fn feel(s: &mut Scene, r: &Round, sparks: &mut Sparks, hud: &mut Hud, paused: bool) {
    let d = &r.me;
    for news in r.news.iter().filter(|_| !paused) {
        match news {
            News::Freed { which, .. } => {
                let at = cage(&r.place, *which as usize).transform_point(Vec3::new(CAGE.0, 0.6, CAGE.0));
                sparks.flash(at, FIRE * 1.5, 0.7, 0.35);
                sparks.spray(at, Vec3::Y, FIRE * 3.0, 16, 1.6, 0.6);
                hud.flash(FIRE, 0.15);
            }
            News::Taken { which, .. } => sparks.burst(v3(r.place.flasks[*which as usize], 0.3), FIRE * 2.0, 8, 1.2),
            News::Struck { small, .. } => {
                if let Some(small) = r.house.small.get(*small as usize) {
                    sparks.burst(v3(small.at, 0.6), Vec3::splat(0.012), 14, 1.6);
                    sparks.puff(v3(small.at, 0.5), Vec3::splat(0.02), 5, 0.14);
                }
            }
            News::Gate => s.shake = 0.8,
            _ => {}
        }
    }
    for fx in r.fx.iter().filter(|_| !paused) {
        match fx {
            Fx::Out => sparks.puff(v3(d.at + d.ahead() * 0.6, EYES - 0.4), Vec3::splat(0.05), 6, 0.12),
            Fx::Fell(Fall::Caught(_)) | Fx::Grabbed(_) => s.shake = 3.0,
            Fx::Swing => s.shake = 0.4,
            _ => {}
        }
    }
}

/// The player's own eyes, and the lantern in hand.
fn look(s: &mut Scene, r: &Round, easel: &mut Easel, settings: &Settings, dt: f32) {
    let d = &r.me;
    s.held = d.weapon.or(s.held.filter(|_| d.swing < SWING_SECONDS));
    let moving = d.walked != s.walked && dt > 0.0;
    s.walked = d.walked;
    s.going += (if moving { 1.0 } else { 0.0 } - s.going) * (1.0 - (-7.0 * dt).exp());
    s.shake *= (-4.0 * dt).exp();
    // One step is half a turn.
    let stride = d.walked / METRES_PER_STEP * PI;
    let sway = settings.get("sway") * s.going;
    let shake = Vec3::new((s.time * 61.0).sin(), (s.time * 73.0).cos(), 0.0) * s.shake * 0.015 * settings.get("shake");
    let turned = Quat::from_euler(EulerRot::YXZ, d.yaw, d.pitch, (stride * 0.5).sin() * 0.004 * sway);
    let bob = Vec3::new((stride * 0.5).cos() * 0.02, -(stride.cos() * 0.5 + 0.5) * 0.045, 0.0) * sway;
    // Who fell looks from the floor, once it has let go.
    let lies = d.fallen.map_or(0.0, |(fall, since)| ((since - if fall == Fall::Dark { 0.0 } else { LUNGE_SECONDS }) / 0.6).clamp(0.0, 1.0));
    let turned = turned * Quat::from_rotation_z(0.9 * lies);
    easel.eye = Transform::from_translation(v3(d.at, EYES + (0.32 - EYES) * lies) + turned * (bob + shake)).with_rotation(turned);
    // From black at the beginning, and back into it, or into the open, at the end.
    let ending = (r.after / 2.4).min(1.0);
    easel.dim = (d.seconds / 1.8).min(1.0) * (1.0 - d.dread * 0.55) * match r.house.end {
        // (Into its face to the last, and then nothing.)
        Some(End::Lost) if matches!(d.fallen, Some((Fall::Caught(_), since)) if since < LUNGE_SECONDS) => 1.0,
        Some(End::Lost) if matches!(d.fallen, Some((Fall::Caught(_), _))) && r.others.is_empty() => 0.0,
        Some(End::Lost) => 1.0 - ending,
        Some(End::Free) => 1.0 - ending * 0.6,
        None => 1.0,
    };
    // The lantern: weaker and restless when little oil is left, or when one of them is near.
    let near = r.house.nearest(d.at).map_or(0.0, |(far, _)| loudness(far));
    let wants = if !d.burning() { 0.0 } else if d.hooded { 0.09 } else { 0.55 + 0.45 * (d.oil / 0.3).min(1.0) };
    s.glow += (wants - s.glow) * (1.0 - (-9.0 * dt).exp());
    let restless = if d.burning() && d.oil < LOW { 0.45 } else { near * 0.55 };
    let power = s.glow * flicker(s.time, 0.0) * (1.0 - restless * ((s.time * 5.0).sin() * (s.time * 13.0).sin()).max(0.0));
    let hang = Vec3::new(0.36 + (stride * 0.5).cos() * 0.012 * s.going, -0.09 - (stride.cos() * 0.5 + 0.5) * 0.015 * s.going, -0.85);
    // Before a wall both hands come closer. Smaller by as much, they look the same as ever, but the
    // flame is never inside the wall.
    let arms = easel.eye * Transform::from_scale(Vec3::splat(arm_room(r)));
    let hand = arms * Transform::from_translation(hang).with_rotation(Quat::from_euler(EulerRot::XYZ, -d.pitch * 0.7 + stride.sin() * 0.03 * s.going, 0.0, (stride * 0.5).sin() * 0.05 * s.going)).with_scale(Vec3::splat(0.72));
    if !d.down() {
        easel.put_light("lantern", hand, Paint::Own);
        easel.put_light("glove", hand, Paint::Own);
        other_hand(s, r, easel, arms, stride);
    }
    if d.hooded {
        easel.put_light("hood", hand, Paint::Own);
    }
    if !d.burning() {
        // Without a flame the eyes get used to the dark: just enough to grope along a wall.
        const NIGHT_EYES: f32 = 45.0;
        // (From behind the head: before it, one's own hand would be all one sees.)
        let behind = easel.eye.translation - *easel.eye.forward() * 0.3 + Vec3::Y * 0.7;
        easel.lamp(behind, COLD, NIGHT_EYES * (1.0 - s.glow), 6.0);
    }
    if power > 0.01 {
        let flame = hand.transform_point(Vec3::Y * -0.24);
        easel.put_light("ball", Transform::from_translation(flame).with_scale(Vec3::new(0.012, 0.034, 0.012) * (0.6 + 0.4 * power) * arms.scale.x), Paint::Light(LANTERN * (1.0 + 5.0 * power)));
        // One light that throws shadows ahead, and a small one for what is close around.
        let ahead = easel.eye.forward();
        easel.spot(flame, flame + *ahead * 5.0 - Vec3::Y * 0.4, LANTERN, 3000.0 * power * near_wall(r), 22.0, 1.15);
        // (Closer to the hand it has to be weaker by as much.)
        easel.lamp(flame + Vec3::Y * 0.1 * arms.scale.x, LANTERN, 90.0 * power * arms.scale.x.powi(2), 5.0);
    }
}

/// What the left hand holds: it goes from the left to the middle when it strikes.
fn other_hand(s: &Scene, r: &Round, easel: &mut Easel, arms: Transform, stride: f32) {
    let d = &r.me;
    let k = (d.swing / SWING_SECONDS).min(1.0);
    // (Once it has hit it is gone, but the arm still ends its way.)
    if d.weapon.is_none() && k >= 1.0 {
        return;
    }
    let out = (k * PI).sin();
    let at = Vec3::new(-0.33 + 0.30 * out, -0.30 + 0.12 * out - (stride.cos() * 0.5 + 0.5) * 0.02 * s.going, -0.62 - 0.2 * out);
    let fist = arms * Transform::from_translation(at).with_rotation(Quat::from_euler(EulerRot::XYZ, -0.25 * out, 0.25, -0.1));
    easel.put_light("fist", fist, Paint::Own);
    if let Some(weapon) = d.weapon.or(s.held) {
        // Upright at rest; the wrist throws it forward.
        easel.put_light(weapon_shape(weapon), fist * Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.3 - 0.75 * out, 0.0, -0.12 - 0.35 * out)), Paint::Own);
    }
}

/// How much of an arm's length is free ahead, 0..1.
fn arm_room(r: &Round) -> f32 {
    /// From the eye to the far side of the lantern, and what panels and frames stand out from a wall.
    const ARM_METRES: f32 = 1.0;
    const PANELS_METRES: f32 = 0.12;
    const LEAST: f32 = 0.16;
    const STEPS: i32 = 40;
    let right = Vec2::new(-r.me.ahead().y, r.me.ahead().x);
    // (The lantern hangs to the right: near a corner that is what counts.)
    let free = |side: f32| {
        let way = r.me.ahead() + right * side;
        (1..=STEPS).map(|i| i as f32 / STEPS as f32 * (ARM_METRES + PANELS_METRES)).find(|far| !r.place.sees(r.me.at, r.me.at + way * *far, &r.house.doors)).unwrap_or(ARM_METRES + PANELS_METRES)
    };
    ((free(0.0).min(free(0.45)) - PANELS_METRES) / ARM_METRES).max(LEAST)
}

fn weapon_shape(weapon: Weapon) -> &'static str {
    match weapon {
        Weapon::Knife => "knife",
        Weapon::Poker => "poker",
    }
}

/// Right before a wall or a friend the lantern would blind: eyes get used to it. 0..1.
fn near_wall(r: &Round) -> f32 {
    const FULL_METRES: f32 = 5.0;
    const LEAST: f32 = 0.07;
    let far = (1..=10).map(|i| i as f32 * 0.1 * FULL_METRES).find(|far| !r.place.sees(r.me.at, r.me.at + r.me.ahead() * *far, &r.house.doors)).unwrap_or(FULL_METRES);
    let ahead = r.me.ahead();
    let friend = r.others.iter().map(|(_, p)| p.at - r.me.at).filter(|off| off.normalize_or_zero().dot(ahead) > 0.6).map(|off| off.length()).fold(FULL_METRES, f32::min);
    // (And the small ones are to stay dark, even in one's face.)
    const FACE_METRES: f32 = 2.0;
    let small = r.house.small.iter().map(|s| s.at - r.me.at).filter(|off| off.normalize_or_zero().dot(ahead) > 0.6).map(|off| off.length().max(FACE_METRES)).fold(FULL_METRES, f32::min);
    let small = if r.me.grab.is_some() { FACE_METRES } else { small };
    let far = far.min(friend).min(small);
    (far / FULL_METRES).powf(1.3).max(LEAST)
}

/// Cages, flasks, weapons and doors.
fn things(s: &mut Scene, r: &Round, playing: bool, easel: &mut Easel, sparks: &mut Sparks, dt: f32) {
    const SPARKS_PER_SECOND: f32 = 5.0;
    /// Flames farther off than this have no sparks.
    const SPARKS_REACH: f32 = 14.0;
    let (d, place) = (&r.house, &r.place);
    s.sparks += dt * SPARKS_PER_SECOND;
    let new = s.sparks.floor();
    s.sparks -= new;
    let lit = |i: usize| playing && d.lit[i];
    // (The one in the nursery is only there when friends play.)
    let stands = if playing { d.lit.len() } else { place.stands.len() - 1 };
    if playing && d.together {
        easel.put("stand", Transform::from_translation(v3(place.stands[stands - 1], 0.0)), Paint::Own);
    }
    s.out.resize(place.stands.len(), 0.0);
    for (i, p) in place.stands.iter().enumerate().take(stands) {
        let at = v3(*p, 0.0);
        if playing && !d.takes_flame(i) {
            continue;
        }
        if !lit(i) {
            let breath = 0.6 + 0.4 * (s.time * 1.3 + i as f32).sin();
            child(easel, cage(place, i), None, i, s.time);
            s.out[i] = 0.0;
            easel.lamp(at + Vec3::Y * 0.8, COLD, 40.0 * breath, 4.0);
            continue;
        }
        let goal = *p + Vec2::Y * OUT_METRES;
        let room = r.others.iter().map(|(_, pose)| pose.at).chain([r.me.at]).all(|body| body.distance(goal) > ROOM_METRES);
        if room {
            s.out[i] = (s.out[i] + dt).min(1.0);
        }
        child(easel, cage(place, i), Some(s.out[i]), i, s.time);
        let flame = held_flame(place, i, s.out[i], easel.eye.translation);
        let f = flicker(s.time * 1.3, i as f32);
        easel.put_light("ball", Transform::from_translation(flame).with_scale(Vec3::new(0.022, 0.06 * f, 0.022)), Paint::Light(LANTERN * 5.0 * f));
        // (Higher than the flame itself, or the floor would be bleached and the room dark.)
        easel.lamp(flame + Vec3::new(0.03 * (s.time * 7.0).sin(), 0.75, 0.03 * (s.time * 8.3).cos()), FIRE.lerp(LANTERN, 0.5), 1100.0 * (0.25 + 0.75 * s.out[i]) * flicker(s.time, i as f32 + 1.0), 10.0);
        if at.distance(easel.eye.translation) < SPARKS_REACH {
            for _ in 0..new as usize {
                let ember = Spark { at: flame, vel: Vec3::new(sparks.rng.range(-0.1, 0.1), sparks.rng.range(0.3, 0.7), sparks.rng.range(-0.1, 0.1)), color: FIRE * 2.0, size: 0.01, life: sparks.rng.range(0.5, 1.1), fall: -0.2, ..default() };
                sparks.add(ember);
            }
        }
    }
    s.cages.resize(place.stands.len(), 0.0);
    for i in 0..stands {
        const PER_SECOND: f32 = 3.0;
        s.cages[i] += (if lit(i) { 1.0 } else { 0.0 } - s.cages[i]) * (1.0 - (-PER_SECOND * dt).exp());
        let hinge = cage(place, i) * Transform::from_xyz(-CAGE.0, 0.0, CAGE.0).with_rotation(Quat::from_rotation_y(-2.2 * s.cages[i]));
        easel.put("cage door", hinge, Paint::Own);
        if !lit(i) {
            easel.put("lock", hinge * Transform::from_xyz(CAGE.0 * 2.0 - 0.03, 0.60, 0.03), Paint::Own);
        }
    }
    for (i, p) in place.flasks.iter().enumerate().filter(|(i, _)| !playing || !d.taken[*i]) {
        easel.put("flask", Transform::from_translation(v3(*p, 0.0)), Paint::Own);
        easel.lamp(v3(*p, 0.35), FIRE, 22.0 + 5.0 * (s.time * 2.0 + i as f32).sin(), 3.0);
    }
    for (i, (p, weapon)) in place.weapons.iter().enumerate().filter(|(i, _)| !playing || !d.armed[*i]) {
        // On the floor, and a glint now and then.
        easel.put(weapon_shape(*weapon), Transform::from_translation(v3(*p, 0.02)).with_rotation(Quat::from_euler(EulerRot::YXZ, i as f32 * 1.9, PI * 0.5, 0.0)).with_scale(Vec3::splat(1.3)), Paint::Own);
        easel.lamp(v3(*p, 0.5), NIGHT, 26.0 + 14.0 * (s.time * 1.7 + i as f32).sin(), 3.0);
    }
    s.doors.resize(place.doors.len(), 0.0);
    for (i, (door, shown)) in place.doors.iter().zip(&mut s.doors).enumerate() {
        const PER_SECOND: f32 = 5.0;
        let open = playing && d.doors[i];
        *shown += (if open { 1.0 } else { 0.0 } - *shown) * (1.0 - (-PER_SECOND * dt).exp());
        let frame = Transform::from_translation(v3(door.at, 0.0)).with_rotation(Quat::from_rotation_y(if door.along.x == 0.0 { 0.0 } else { PI * 0.5 }));
        let swing = *shown * 1.5;
        for side in [-1.0, 1.0] {
            let turn = if side < 0.0 { -swing } else { PI + swing };
            easel.put("inner leaf", frame * Transform::from_xyz(side * (TILE * 0.5 - 0.28), 0.0, 0.0).with_rotation(Quat::from_rotation_y(turn)), Paint::Own);
        }
    }
    pictures::haunt(&s.hung, easel, s.storm.flash(), s.time);
    // The front door, and over it one light for each child.
    let door = v3(place.gate, 0.0) - Vec3::Z * (TILE * 0.5 - 0.2);
    let open = if playing { d.gate } else { 0.0 };
    let swing = (open * open * (3.0 - 2.0 * open)) * 1.75;
    for side in [-1.0, 1.0] {
        let turn = if side < 0.0 { -swing } else { PI + swing };
        let leaf = Transform::from_translation(door + Vec3::X * side * (TILE * 0.5 - 0.12)).with_rotation(Quat::from_rotation_y(turn));
        easel.put("leaf", leaf, Paint::Own);
    }
    for i in 0..stands {
        let at = door + Vec3::new((i as f32 - (stands as f32 - 1.0) * 0.5) * 0.34, LINTEL + 0.24, -0.23);
        easel.put_light("ball", Transform::from_translation(at).with_scale(Vec3::splat(0.04)), Paint::Light(if lit(i) { FIRE * 3.0 } else { COLD * 0.5 }));
    }
    easel.lamp(v3(place.exit, 2.6), NIGHT, 160.0, 7.0);
}
