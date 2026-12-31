//! What it looks like: the house, a flashlight in a hand, cages, and what stands in the dark.
//!
//! The house is built once ([`build`]). All that moves or shines is asked for anew in every
//! frame ([`draw`]). The weather has a file of its own, [`crate::storm`].

use crate::{
    house::{End, News},
    loose::{self, Body, Loose, Noise, Shove, Sort, Spring},
    place::{BESIDE, Kind, Place, TILE, Tile, Weapon, middle},
    pictures::{self, Picture},
    round::Round,
    stuff::furniture,
    small::{Mood, SPOT_SECONDS, Small, loudness},
    storm::{self, LINTEL, NIGHT, SILL, Storm},
    walker::{Fall, Fx, LOW, LUNGED_SECONDS, METRES_PER_STEP, Pose, SWING_SECONDS, Thing},
};
use oz_arcade::{
    easel::{Air, Surface, around},
    prelude::*,
};
use oz_core::rng::Rng;
use std::{f32::consts::PI, sync::Arc};

pub const HIGH: f32 = 3.5;
const EYES: f32 = 1.62;
/// How thick the walls to the outside are.
const OUTER: f32 = 0.4;
const DOOR_HIGH: f32 = 2.55;

const FIRE: Vec3 = Vec3::new(1.0, 0.52, 0.18);
/// The flashlight, and the lamps on open cages.
pub const BEAM: Vec3 = Vec3::new(1.0, 0.91, 0.76);
pub const LAMP: Vec3 = Vec3::new(1.0, 0.74, 0.42);
/// Half of how wide its beam is, in radians, and how far it reaches.
const BEAM_WIDE: f32 = 0.46;
const BEAM_METRES: f32 = 24.0;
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
/// Where the lock hangs, on the outside of the door.
const LOCK: Vec3 = Vec3::new(0.32, 0.86, CAGE.0 + 0.035);
/// The lamp on the lid, and where its bulb is.
const LID: Vec3 = Vec3::new(-0.26, CAGE.1 + 0.025, 0.26);
const BULB_METRES: f32 = 0.13;
/// What a freed child does, in seconds since the lock fell: it looks up, comes out, hops for joy, and
/// then it runs, and is gone as soon as nobody sees it any more.
const COMES_OUT: (f32, f32) = (0.7, 1.6);
const RUNS: f32 = 2.9;
const RUNS_METRES_PER_SECOND: f32 = 4.0;
/// So far to the side it slips past somebody.
const ASIDE_METRES: f32 = 0.8;
/// Farther away than this it is gone in any case.
const GONE_METRES: f32 = 15.0;
/// How far a freed child comes out, from the middle of its cage. (+Z is the cage's door.)
const OUT_METRES: f32 = 0.85;
/// It waits inside for as long as somebody is this near to where it wants to stand.
const ROOM_METRES: f32 = 1.0;
/// No two children look the same: their skin, their hair, and whether it is long.
const CHILDREN: [(Vec3, Vec3, bool); 5] = [
    (Vec3::new(0.34, 0.235, 0.185), Vec3::new(0.045, 0.024, 0.012), true),
    (Vec3::new(0.155, 0.085, 0.052), Vec3::new(0.008, 0.006, 0.005), false),
    (Vec3::new(0.36, 0.26, 0.21), Vec3::new(0.21, 0.13, 0.055), false),
    (Vec3::new(0.25, 0.155, 0.10), Vec3::new(0.012, 0.009, 0.008), true),
    (Vec3::new(0.36, 0.25, 0.20), Vec3::new(0.17, 0.05, 0.018), true),
];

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
        Kind::Gallery => (Surface::Paper, Vec3::new(0.13, 0.05, 0.09)),
        Kind::Conservatory => (Surface::Chipped, Vec3::new(0.15, 0.21, 0.15)),
        Kind::Chapel => (Surface::Chipped, Vec3::new(0.24, 0.22, 0.20)),
        Kind::Cellar => (Surface::Chipped, Vec3::new(0.15, 0.10, 0.08)),
        Kind::Crypt => (Surface::Chipped, Vec3::new(0.13, 0.14, 0.13)),
        Kind::Ward => (Surface::Tiles, Vec3::new(0.27, 0.30, 0.26)),
    }
}

fn ground(kind: Kind) -> (Surface, Vec3) {
    match kind {
        Kind::Bathroom => (Surface::Tiles, Vec3::new(0.30, 0.31, 0.29)),
        Kind::Kitchen => (Surface::Tiles, Vec3::new(0.22, 0.15, 0.10)),
        Kind::Storeroom => (Surface::Cobble, Vec3::new(0.16, 0.15, 0.13)),
        Kind::Library | Kind::Music => (Surface::Planks, BOARDS * 0.75),
        Kind::Nursery => (Surface::Planks, Vec3::new(0.30, 0.24, 0.19)),
        Kind::Conservatory | Kind::Ward => (Surface::Tiles, Vec3::new(0.21, 0.22, 0.19)),
        Kind::Chapel | Kind::Crypt | Kind::Cellar => (Surface::Cobble, Vec3::new(0.15, 0.145, 0.13)),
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
        sky: Arc::new(|way: Vec3| NIGHT * 0.00035 * (1.0 + way.y.max(0.0))),
        sun_from: Vec3::Y,
        sun: Vec3::ZERO,
        lux: 0.0,
        fill: 1.0,
        fog: Vec3::new(0.0002, 0.00025, 0.0003),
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
    if matches!(kind, Tile::Gate | Tile::Exit) && !place.is_last() {
        // It goes on, and one does not see where to.
        const NARROW: f32 = TILE * 0.5 + 0.1;
        s.wet(Surface::Cobble).block(at - Vec3::Y * 0.1, Vec3::new(TILE * 1.6, 0.2, TILE), PLASTER * 0.6);
        s.of(Surface::Chipped).block(at + Vec3::Y * (HIGH + 0.1), Vec3::new(TILE * 1.6, 0.2, TILE), PLASTER * 0.4);
        for side in [-1.0, 1.0] {
            s.block(at + Vec3::new(side * NARROW, HIGH * 0.5, 0.0), Vec3::new(0.2, HIGH, TILE), PLASTER * 0.4);
        }
        if kind == Tile::Exit {
            s.block(at + Vec3::new(0.0, HIGH * 0.5, TILE * 0.5), Vec3::new(TILE * 1.6, HIGH, 0.2), Vec3::splat(0.001));
        }
    }
    if matches!(kind, Tile::Gate | Tile::Exit) {
        // Wet steps, and a small roof on two posts.
        if place.is_last() {
            s.wet(Surface::Cobble).block(at - Vec3::Y * 0.12, Vec3::new(TILE * 1.6, 0.2, TILE), PLASTER);
        }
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
    if (y == 7 && matches!(house_room, Kind::Passage | Kind::Gallery) && place.level < 2) || (kind == Tile::Floor && x == 13 && house_room == Kind::Hall) {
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

/// One that is out of its cage, or about to be.
#[derive(Default, Clone, Copy)]
struct Freed {
    since: f32,
    /// How far it has stepped out, 0..1.
    out: f32,
    /// And how far to the side, in metres, if somebody stands in the way.
    aside: f32,
    /// 0 stands, 1 runs, and where in its stride it is.
    runs: f32,
    stride: f32,
}

/// A child on its way out of here. Each machine lets it run for its own eyes: it is in nobody's way.
#[derive(Default)]
struct Kid {
    at: Vec2,
    yaw: f32,
    walked: f32,
    since: f32,
    aside: f32,
    way: Vec<Vec2>,
    /// How long nobody has seen it.
    hidden: f32,
    pub gone: bool,
}

impl Kid {
    fn step(&mut self, place: &Place, eye: Vec2, doors: &[bool], rng: &mut Rng, dt: f32) {
        const TURNS: f32 = 9.0;
        const CORNER_METRES: f32 = 0.55;
        self.since += dt;
        while self.way.first().is_some_and(|p| p.distance(self.at) < CORNER_METRES) {
            self.way.remove(0);
        }
        if self.way.is_empty() {
            // Somewhere far from whoever looks, and not past them.
            let floor = |rng: &mut Rng| (0..60).map(|_| (rng.below(place.wide as usize) as i32, rng.below(place.deep as usize) as i32)).find(|(x, y)| place.tile(*x, *y) == Tile::Floor);
            let ways = (0..5).filter_map(|_| place.way(self.at, middle(floor(rng)?.0, floor(rng)?.1), false));
            let near = |way: &Vec<Vec2>| way.iter().take(4).map(|p| p.distance(eye)).fold(f32::MAX, f32::min).min(3.0) + way.len().min(12) as f32 * 0.4;
            self.way = ways.max_by(|a, b| near(a).total_cmp(&near(b))).unwrap_or_default();
            if self.way.len() > 1 {
                self.way.remove(0);
            }
        }
        let Some(to) = self.way.first() else { return };
        let wants = f32::atan2(-(to.x - self.at.x), -(to.y - self.at.y));
        let turn = (wants - self.yaw + PI).rem_euclid(PI * 2.0) - PI;
        self.yaw += turn * (1.0 - (-TURNS * dt).exp());
        // (It gets faster the longer it is followed.)
        let pace = RUNS_METRES_PER_SECOND * (self.since * 2.5).min(1.0) * (1.0 + 0.04 * self.since);
        let by = (*to - self.at).clamp_length_max(pace * dt);
        self.at += by;
        self.walked += by.length();
        let far = self.at.distance(eye);
        self.hidden = if far < 1.5 || place.sees(eye, self.at, doors) { 0.0 } else { self.hidden + dt };
        self.gone = self.hidden > 0.35 || far > GONE_METRES;
    }
}

/// A child in a cage, or one that is free. Just a child: tired, cold, and it has cried for a long time.
/// `at`: on the floor of the cage, or where it runs. `freed`: how it is with one that is out.
fn child(easel: &mut Easel, at: Transform, freed: Option<Freed>, which: usize, time: f32) {
    /// So near it looks up, and takes hold of a bar.
    const HOPES_METRES: f32 = 4.0;
    const SIZE: f32 = 0.92;
    /// (The light comes very close: painted as light as they are, they would be only white.)
    const SHADE: f32 = 0.42;
    let (skin, hair, long) = CHILDREN[which % CHILDREN.len()];
    let (skin, hair) = (skin * SHADE, hair * SHADE);
    let time = time + which as f32 * 2.7;
    let Freed { since, out, aside, runs, stride } = freed.unwrap_or_default();
    let free = since > 0.4;
    let paint = Paint::Tint;
    // For joy it hops, and when it runs it hops more.
    let joy = between(since, (1.4, 1.9));
    let hop = (since * 7.5).sin().abs() * 0.075 * joy * (1.0 - runs) + stride.sin().abs() * 0.06 * runs;
    let on = at * Transform::from_xyz(aside * out.powi(3), hop, out * OUT_METRES);
    let off = easel.eye.translation - on.translation;
    let hope = if free { 1.0 } else { ((HOPES_METRES - off.with_y(0.0).length()) / 1.5).clamp(0.0, 1.0) };
    // It looks at who let it out, and then where it runs to.
    let looks = Quat::from_rotation_y(f32::atan2(-off.x, -off.z) + (since * 3.75).sin() * 0.22 * joy);
    let me = Transform::from_translation(on.translation).with_rotation(looks.slerp(at.rotation * Quat::from_rotation_x(-0.20), runs));
    // It breathes, and every few breaths a sob goes through its shoulders.
    let sob = (time * 0.45).sin().max(0.0).powi(6) * (time * 13.0).sin() * if free { 0.0 } else { 0.011 };
    let breath = (time * 1.4).sin() * 0.004;
    let hip = me * if free { Transform::from_xyz(0.0, 0.38 + breath, 0.0) } else { Transform::from_xyz(0.0, 0.13 + breath + sob, 0.14).with_rotation(Quat::from_rotation_x(-0.22 + 0.14 * hope)) }.with_scale(Vec3::splat(SIZE));
    easel.put("child shirt", hip, Paint::Own);
    if free {
        easel.put("child skirt", hip, Paint::Own);
    }
    // Its head lies on its knees until somebody comes.
    let nod = -0.55 + hope * 0.80;
    let head = Transform::from_translation(hip.transform_point(Vec3::Y * 0.43)).with_rotation(me.rotation * Quat::from_euler(EulerRot::YXZ, 0.0, nod, 0.10 * (time * 0.37).sin() + 0.06 + 0.16 * joy * (since * 7.5).sin())).with_scale(Vec3::splat(SIZE));
    easel.put("child head", head, paint(skin));
    easel.put(if since > 0.6 { "child glad face" } else { "child face" }, head, paint(Vec3::ONE));
    easel.put(if long { "child long hair" } else { "child short hair" }, head, paint(hair));
    // Its eyes are wet, and that is what glimmers from far away. When it blinks, the lids come down.
    let blink = (time * 0.23).fract() < 0.035;
    for side in [-1.0, 1.0] {
        if blink {
            easel.put("ball", head * Transform::from_xyz(side * 0.044, 0.118, -0.103).with_scale(Vec3::new(0.026, 0.021, 0.014)), paint(skin * 0.8));
        } else {
            easel.put_light("ball", head * Transform::from_xyz(side * 0.044 - 0.005, 0.127, -0.1185).with_scale(Vec3::new(0.0045, 0.0045, 0.002)), Paint::Light(Vec3::new(0.75, 0.88, 1.0) * 1.6));
        }
    }
    for side in [-1.0, 1.0] {
        let shoulder = hip.transform_point(Vec3::new(side * 0.10, 0.36, 0.0));
        let hand = me.transform_point(if free {
            // One waves, high up; the other is thrown out.
            let rests = Vec3::new(side * 0.17, 0.36, -0.06);
            let glad = if side > 0.0 { Vec3::new(0.24 + 0.09 * (since * 11.0).sin(), 1.04, -0.10) } else { Vec3::new(-0.36, 0.62 + 0.06 * (since * 7.5).sin(), -0.08) };
            // Running, its arms go like wings.
            let swing = Vec3::new(side * 0.27, 0.66 + 0.05 * stride.cos(), side * 0.20 * stride.sin() - 0.04);
            rests.lerp(glad, joy).lerp(swing, runs)
        } else {
            // Around its knees; one goes to a bar when there is hope.
            let hugs = Vec3::new(side * 0.07, 0.28, -0.27);
            if side > 0.0 { hugs.lerp(Vec3::new(0.16, 0.56, -0.40), hope) } else { hugs }
        });
        let elbow = shoulder.lerp(hand, 0.5) + me.rotation * Vec3::new(side * 0.07, -0.08 * (1.0 - joy), 0.02);
        let step = stride + if side > 0.0 { PI } else { 0.0 };
        let foot = me.transform_point(if free { Vec3::new(side * 0.07, 0.02, 0.0).lerp(Vec3::new(side * 0.07, 0.04 + 0.15 * step.cos().max(0.0), -0.25 * step.sin()), runs) } else { Vec3::new(side * 0.075, 0.08, -0.24) });
        let root = hip.transform_point(Vec3::new(side * 0.06, 0.03, 0.0));
        let knee = if free { root.lerp(foot, 0.5) + me.forward() * 0.09 * runs } else { me.transform_point(Vec3::new(side * 0.085, 0.40, -0.14)) };
        limb(easel, "child sleeve", shoulder, elbow, Paint::Own);
        limb(easel, "child limb", elbow, hand, paint(skin));
        limb(easel, "child sleeve", root, knee, Paint::Own);
        limb(easel, "child limb", knee, foot, paint(skin));
        easel.put("child hand", Transform::from_translation(hand).with_rotation(me.rotation * Quat::from_euler(EulerRot::YXZ, side * 0.5, 0.2, 0.0)).with_scale(Vec3::new(side, 1.0, 1.0)), paint(skin));
        easel.put("ball", Transform::from_translation(foot + me.rotation * Vec3::new(0.0, -0.005, -0.03)).with_rotation(me.rotation).with_scale(Vec3::new(0.03, 0.022, 0.06)), paint(skin * 0.8));
    }
}

/// Something 1 long along +Y, between two points.
fn limb(easel: &mut Easel, shape: &'static str, from: Vec3, to: Vec3, paint: Paint) {
    let way = to - from;
    easel.put(shape, Transform::from_translation(from).with_rotation(Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y))).with_scale(Vec3::new(1.0, way.length(), 1.0)), paint);
}

/// How a cage stands: +Z is where its door is.
fn cage(place: &Place, i: usize) -> Transform {
    let front = place.front(place.stands[i]);
    Transform::from_translation(v3(place.stands[i], 0.0)).with_rotation(Quat::from_rotation_y(f32::atan2(front.x, front.y)))
}

/// 0 before the first, 1 after the second.
fn between(t: f32, (from, to): (f32, f32)) -> f32 {
    ((t - from) / (to - from)).clamp(0.0, 1.0)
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
    // The children. What is white here gets its color where it is put (see `CHILDREN`).
    // They wear nightshirts, once white, that are too big for them.
    let cloth = SHEET * 0.2;
    easel.shape("child shirt", make(&|s| {
        s.of(Surface::Fabric).rod(Vec3::Y * -0.05, Vec3::Y * 0.33, 0.145, 0.105, cloth).ball(Vec3::Y * 0.33, Vec3::new(0.125, 0.06, 0.085), cloth).ring(Vec3::Y * 0.385, Vec3::Y, 0.05, 0.012, cloth * 0.8);
        for i in 0..3 {
            s.ball(Vec3::new(0.0, 0.33 - i as f32 * 0.05, -0.105 - i as f32 * 0.005), Vec3::splat(0.007), WOOD);
        }
    }));
    easel.shape("child skirt", make(&|s| {
        s.of(Surface::Fabric).rod(Vec3::Y * -0.26, Vec3::Y * 0.02, 0.18, 0.14, cloth);
        for (a, out) in around(12) {
            s.rod(out * 0.165 + Vec3::Y * -0.27, out * 0.135 + Vec3::Y * 0.02, 0.018 + 0.005 * (a * 3.0).sin(), 0.008, cloth * 0.85);
        }
    }));
    easel.shape("child sleeve", make(&|s| {
        s.of(Surface::Fabric).rod(Vec3::ZERO, Vec3::Y, 0.044, 0.05, cloth).ball(Vec3::ZERO, Vec3::splat(0.046), cloth).ball(Vec3::Y, Vec3::new(0.05, 0.05, 0.05), cloth);
    }));
    easel.shape("child limb", make(&|s| {
        s.rod(Vec3::ZERO, Vec3::Y, 0.03, 0.021, Vec3::ONE).ball(Vec3::ZERO, Vec3::splat(0.03), Vec3::ONE);
    }));
    easel.shape("child hand", make(&|s| {
        s.ball(Vec3::ZERO, Vec3::new(0.024, 0.028, 0.017), Vec3::ONE).rod(Vec3::new(-0.014, 0.0, -0.005), Vec3::new(-0.034, 0.018, -0.022), 0.009, 0.007, Vec3::ONE);
        for i in 0..4 {
            let x = -0.016 + i as f32 * 0.011;
            s.rod(Vec3::new(x, 0.018, 0.0), Vec3::new(x, 0.045, -0.014), 0.0075, 0.007, Vec3::ONE).ball(Vec3::new(x, 0.045, -0.014), Vec3::splat(0.007), Vec3::ONE);
        }
    }));
    // A face: round cheeks, big eyes, brows that go up in the middle, and a mouth that is about to
    // give way. The neck begins at the origin, and it looks toward -Z.
    const HEAD: Vec3 = Vec3::new(0.118, 0.132, 0.116);
    const MIDDLE: f32 = 0.125;
    // A point on the face, right and up from its middle.
    let on = |x: f32, y: f32| Vec3::new(x, MIDDLE + y, -HEAD.z * (1.0 - (x / HEAD.x).powi(2) - (y / HEAD.y).powi(2)).max(0.0).sqrt());
    easel.shape("child head", make(&|s| {
        s.ball(Vec3::Y * MIDDLE, HEAD, Vec3::ONE).rod(Vec3::Y * -0.06, Vec3::Y * 0.05, 0.042, 0.04, Vec3::ONE);
        s.ball(on(0.0, -0.022) - Vec3::Z * 0.002, Vec3::new(0.013, 0.011, 0.012), Vec3::ONE * 1.05).ball(on(0.0, -0.098) + Vec3::Z * 0.012, Vec3::new(0.034, 0.022, 0.022), Vec3::ONE);
        for side in [-1.0, 1.0] {
            s.ball(on(side * 0.055, -0.045) + Vec3::Z * 0.016, Vec3::new(0.034, 0.030, 0.022), Vec3::new(1.12, 0.92, 0.9)).ball(Vec3::new(side * 0.117, MIDDLE - 0.012, 0.005), Vec3::new(0.012, 0.028, 0.02), Vec3::new(1.05, 0.9, 0.88));
        }
    }));
    // The same face, sad or glad.
    let face = |s: &mut Sculpt, glad: bool| {
        let dark = Vec3::new(0.016, 0.008, 0.006);
        for side in [-1.0, 1.0] {
            let eye = on(side * 0.044, -0.004);
            s.ball(eye + Vec3::Z * 0.002, Vec3::new(0.025, 0.0195, 0.009), Vec3::new(0.27, 0.25, 0.24)).ball(eye - Vec3::Z * 0.0045, Vec3::new(0.0145, 0.0155, 0.0045), Vec3::new(0.02, 0.035, 0.055)).ball(eye - Vec3::Z * 0.0075, Vec3::new(0.0075, 0.008, 0.003), Vec3::splat(0.002));
            // Heavy lids that hang down on the outside, and brows that do it even more.
            let sad = [((0.020, 0.010), (0.044, 0.018), 0.003), ((0.044, 0.018), (0.071, 0.002), 0.0032), ((0.018, 0.050), (0.042, 0.044), 0.0042), ((0.042, 0.044), (0.070, 0.030), 0.0036)];
            let happy = [((0.018, 0.013), (0.044, 0.020), 0.003), ((0.044, 0.020), (0.070, 0.010), 0.0032), ((0.020, 0.046), (0.045, 0.055), 0.0042), ((0.045, 0.055), (0.070, 0.045), 0.0036)];
            for (from, to, thick) in if glad { happy } else { sad } {
                let p = |(x, y): (f32, f32)| on(side * x, y) - Vec3::Z * 0.006;
                s.rod(p(from), p(to), thick, thick * 0.8, dark);
            }
            if glad {
                // Cheeks that push the eyes up.
                s.ball(on(side * 0.052, -0.034) + Vec3::Z * 0.004, Vec3::new(0.022, 0.013, 0.009), Vec3::new(0.13, 0.05, 0.042));
                continue;
            }
            // It has cried: red below the eyes, and two wet ways down.
            s.ball(on(side * 0.044, -0.026) + Vec3::Z * 0.0045, Vec3::new(0.022, 0.007, 0.006), Vec3::new(0.10, 0.038, 0.032));
            s.wet(Surface::Plain);
            let tear = |y: f32| on(side * (0.047 + 0.1 * (-0.02 - y)), y) - Vec3::Z * 0.0075;
            for (from, to) in [(-0.022, -0.045), (-0.045, -0.068)] {
                s.rod(tear(from), tear(to), 0.0028, 0.0032, Vec3::new(0.21, 0.24, 0.27));
            }
            s.ball(tear(-0.070), Vec3::new(0.005, 0.0065, 0.004), Vec3::new(0.24, 0.27, 0.30)).plain();
        }
        if glad {
            // A laugh: open, turned up, with a row of small teeth and one missing.
            for i in -4..=4 {
                let x = i as f32 / 4.0;
                let top = on(x * 0.034, -0.050 + 0.010 * x * x) - Vec3::Z * 0.003;
                let deep = 0.026 * (1.0 - x * x).max(0.0).sqrt();
                s.rod(top, top - Vec3::Y * deep, 0.0052, 0.0045, Vec3::new(0.035, 0.007, 0.008));
                if i != 1 {
                    s.ball(top - Vec3::new(0.0, 0.002, 0.0042), Vec3::new(0.0042, 0.0045, 0.002), Vec3::new(0.24, 0.23, 0.20));
                }
            }
            return;
        }
        // The corners of its mouth go down, and the lower lip comes forward.
        for i in -3..3 {
            let p = |i: i32| { let x = i as f32 / 3.0; on(x * 0.026, -0.062 - 0.012 * x * x) - Vec3::Z * 0.004 };
            s.rod(p(i), p(i + 1), 0.0036, 0.0036, Vec3::new(0.055, 0.016, 0.015));
        }
        s.ball(on(0.0, -0.073) - Vec3::Z * 0.002, Vec3::new(0.015, 0.005, 0.005), Vec3::new(0.11, 0.04, 0.036));
    };
    easel.shape("child face", make(&|s| face(s, false)));
    easel.shape("child glad face", make(&|s| face(s, true)));
    let locks = |s: &mut Sculpt, long: f32| {
        s.of(Surface::Fabric).ball(Vec3::new(0.0, MIDDLE + 0.034, 0.018), Vec3::new(0.131, 0.120, 0.121), Vec3::ONE).ball(Vec3::new(0.0, MIDDLE - 0.02, 0.045), Vec3::new(0.115, 0.11, 0.085), Vec3::ONE);
        // Nobody has combed it.
        for (a, out) in around(22) {
            let front = (-out.z).max(0.0);
            let from = Vec3::new(out.x * 0.10, MIDDLE + 0.095, 0.012 + out.z * 0.095);
            let down = if front > 0.75 { 0.052 + 0.014 * (a * 7.0).sin() } else { long + 0.02 * (a * 5.0).sin() };
            s.rod(from, Vec3::new(out.x * 0.129, MIDDLE + 0.095 - down, 0.010 + out.z * 0.121), 0.022, 0.007, Vec3::ONE);
        }
    };
    easel.shape("child short hair", make(&|s| locks(s, 0.11)));
    easel.shape("child long hair", make(&|s| locks(s, 0.24)));
    // The hand that holds the flashlight, about its barrel along -Z: a leather glove, and a sleeve.
    let leather = Vec3::new(0.12, 0.055, 0.028);
    easel.shape("glove", make(&|s| {
        s.plain().ball(Vec3::new(0.022, -0.026, 0.03), Vec3::new(0.036, 0.034, 0.056), leather);
        for i in 0..4 {
            // From below around the outer side, and over the top.
            let z = -0.030 + i as f32 * 0.025;
            s.rod(Vec3::new(0.030, -0.030, z), Vec3::new(0.037, 0.010, z), 0.0145, 0.0135, leather * 1.2).rod(Vec3::new(0.037, 0.010, z), Vec3::new(0.012, 0.034, z), 0.0135, 0.0125, leather * 1.2).rod(Vec3::new(0.012, 0.034, z), Vec3::new(-0.012, 0.031, z), 0.0125, 0.010, leather);
            s.ball(Vec3::new(0.037, 0.010, z), Vec3::splat(0.0150), leather * 1.5);
        }
        // The thumb lies along it, by the switch.
        s.rod(Vec3::new(-0.012, -0.036, 0.055), Vec3::new(-0.035, -0.008, 0.015), 0.018, 0.015, leather * 1.2).rod(Vec3::new(-0.035, -0.008, 0.015), Vec3::new(-0.026, 0.020, -0.025), 0.015, 0.011, leather * 1.2);
        s.rod(Vec3::new(0.022, -0.032, 0.06), Vec3::new(0.05, -0.075, 0.17), 0.034, 0.042, leather).ring(Vec3::new(0.052, -0.078, 0.18), Vec3::new(0.3, -0.36, 1.0), 0.042, 0.01, leather * 2.0);
        // (Smooth: this close a weave is as coarse as a rope.)
        s.rod(Vec3::new(0.054, -0.080, 0.18), Vec3::new(0.26, -0.40, 0.85), 0.05, 0.085, Vec3::new(0.06, 0.055, 0.07));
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
    // The key: along -Z, as long as a hand, held by its ring.
    easel.shape("key", make(&|s| {
        s.of(Surface::Corroded).ring(Vec3::Z * 0.035, Vec3::X, 0.026, 0.007, BRASS).rod(Vec3::Z * 0.01, Vec3::Z * -0.135, 0.008, 0.0075, BRASS).ring(Vec3::Z * 0.0, Vec3::Z, 0.009, 0.004, BRASS * 1.4);
        for (z, long) in [(-0.108, 0.034), (-0.126, 0.026)] {
            s.block(Vec3::new(0.0, -long * 0.5, z), Vec3::new(0.007, long, 0.010), BRASS);
        }
    }));
    // What burns on a cage once it is open: a miner's lamp, with a wire to charge from.
    easel.shape("cage lamp", make(&|s| {
        s.of(Surface::Corroded).rod(Vec3::ZERO, Vec3::Y * 0.05, 0.075, 0.07, IRON * 2.5).rod(Vec3::Y * 0.205, Vec3::Y * 0.235, 0.072, 0.05, IRON * 2.5).ring(Vec3::Y * 0.27, Vec3::Z, 0.045, 0.006, IRON * 3.0);
        for (_, out) in around(5) {
            s.rod(out * 0.066 + Vec3::Y * 0.05, out * 0.066 + Vec3::Y * 0.205, 0.004, 0.004, IRON * 3.0);
        }
        s.plain();
        for i in 0..9 {
            let at = |i: i32| Vec3::new(0.07 + 0.030 * i as f32, 0.016 + 0.010 * (i as f32 * 1.4).sin(), 0.04 * (i as f32 * 0.9).sin());
            s.rod(at(i), at(i + 1), 0.006, 0.006, Vec3::splat(0.012));
        }
        s.block(Vec3::new(0.35, 0.02, 0.04), Vec3::new(0.04, 0.025, 0.03), VELVET);
    }));
    easel.shape("knife", make(&|s| {
        s.of(Surface::Grain).rod(Vec3::Y * -0.07, Vec3::Y * 0.06, 0.014, 0.012, WOOD);
        s.plain().block(Vec3::Y * 0.065, Vec3::new(0.05, 0.01, 0.02), BRASS);
        s.wet(Surface::Sheet).block(Vec3::Y * 0.15, Vec3::new(0.03, 0.17, 0.004), Vec3::splat(0.4)).plate(&[Vec3::new(-0.015, 0.235, 0.0), Vec3::new(0.015, 0.235, 0.0), Vec3::new(0.015, 0.31, 0.0)], Vec3::splat(0.4));
    }));
    easel.shape("poker", make(&|s| {
        s.of(Surface::Grime).rod(Vec3::Y * -0.1, Vec3::Y * 0.52, 0.011, 0.01, IRON * 2.0).ring(Vec3::Y * -0.13, Vec3::Z, 0.026, 0.008, BRASS).rod(Vec3::Y * 0.42, Vec3::new(0.09, 0.49, 0.0), 0.01, 0.005, IRON * 2.0);
    }));
    // Two fat batteries, taped together. A small light on them says that they are good.
    easel.shape("battery", make(&|s| {
        for side in [-1.0, 1.0] {
            let at = Vec3::X * side * 0.045;
            s.plain().rod(at, at + Vec3::Y * 0.13, 0.043, 0.043, Vec3::new(0.02, 0.02, 0.022)).rod(at + Vec3::Y * 0.13, at + Vec3::Y * 0.16, 0.043, 0.043, BRASS * 1.6).rod(at + Vec3::Y * 0.16, at + Vec3::Y * 0.175, 0.014, 0.014, IRON * 6.0);
        }
        s.of(Surface::Fabric).block(Vec3::Y * 0.07, Vec3::new(0.135, 0.03, 0.09), VELVET);
    }));
    // The flashlight, along -Z.
    easel.shape("torch", make(&|s| {
        let steel = Vec3::splat(0.035);
        s.plain().rod(Vec3::Z * 0.12, Vec3::Z * -0.085, 0.0215, 0.0215, steel).rod(Vec3::Z * -0.085, Vec3::Z * -0.125, 0.0225, 0.037, steel).rod(Vec3::Z * -0.125, Vec3::Z * -0.150, 0.037, 0.037, steel);
        s.ring(Vec3::Z * -0.150, Vec3::Z, 0.035, 0.004, IRON * 5.0).ring(Vec3::Z * -0.128, Vec3::Z, 0.037, 0.003, IRON * 5.0).ring(Vec3::Z * 0.118, Vec3::Z, 0.020, 0.005, IRON * 4.0);
        for i in 0..7 {
            s.ring(Vec3::Z * (0.10 - i as f32 * 0.024), Vec3::Z, 0.0212, 0.0016, IRON * 2.0);
        }
        s.block(Vec3::new(-0.004, 0.022, -0.062), Vec3::new(0.010, 0.007, 0.022), VELVET * 1.6);
    }));
    // The glass at its end, and what one sees of its light in the air, 1 long.
    easel.shape("torch glass", make(&|s| { s.rod(Vec3::Z * -0.1505, Vec3::Z * -0.1515, 0.031, 0.031, Vec3::ONE); }));
    easel.shape("torch beam", make(&|s| { s.shaft(Vec3::ZERO, Vec3::NEG_Z, 0.006, 0.40, Vec3::new(0.030, 0.027, 0.022)); }));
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

/// Her, looking toward -Z: a dress that was black already when it was new, and a china face.
fn shapes_of_her(easel: &mut Easel) {
    let mut make = |name: &str, f: &dyn Fn(&mut Sculpt)| {
        let mut s = Sculpt::new();
        f(&mut s);
        easel.shape(name, s);
    };
    let cloth = Vec3::new(0.012, 0.010, 0.012);
    let china = Vec3::new(0.30, 0.28, 0.24);
    let skin = Vec3::new(0.050, 0.046, 0.040);
    // From the hip down, in rags.
    make("her skirt", &|s| {
        s.of(Surface::Fabric).rod(Vec3::Y * -1.15, Vec3::Y * 0.05, 0.40, 0.15, cloth);
        for (a, out) in around(18) {
            let long = 1.24 + 0.10 * (a * 5.0).sin() * (a * 2.0).cos();
            s.rod(out * 0.145 + Vec3::Y * 0.04, out * (0.42 + 0.03 * (a * 7.0).sin()) - Vec3::Y * long, 0.022, 0.045, cloth * if (a * 9.0).sin() > 0.0 { 1.5 } else { 0.8 });
        }
    });
    // From the hip up: laced so tight that nothing could breathe in there.
    make("her body", &|s| {
        s.of(Surface::Fabric).rod(Vec3::ZERO, Vec3::Y * 0.22, 0.14, 0.095, cloth).rod(Vec3::Y * 0.22, Vec3::Y * 0.78, 0.095, 0.17, cloth).ball(Vec3::Y * 0.78, Vec3::new(0.235, 0.07, 0.11), cloth).ring(Vec3::Y * 0.86, Vec3::Y, 0.055, 0.022, china * 0.35);
        s.plain();
        for i in 0..8 {
            let y = 0.18 + i as f32 * 0.075;
            s.rod(Vec3::new(-0.035, y, -0.098 - y * 0.06), Vec3::new(0.035, y + 0.05, -0.10 - y * 0.06), 0.004, 0.004, china * 0.4).ball(Vec3::new(0.0, y + 0.03, -0.108 - y * 0.06), Vec3::splat(0.007), BRASS);
        }
        s.rod(Vec3::Y * 0.80, Vec3::new(0.0, 1.10, -0.05), 0.040, 0.032, skin);
        for side in [-1.0, 1.0] {
            s.rod(Vec3::new(side * 0.02, 0.82, -0.035), Vec3::new(side * 0.03, 1.10, -0.075), 0.007, 0.006, skin * 1.4);
        }
    });
    make("her face", &|s| {
        s.wet(Surface::Plain).ball(Vec3::new(0.0, 0.13, -0.045), Vec3::new(0.118, 0.172, 0.085), china).ball(Vec3::new(0.0, 0.02, -0.055), Vec3::new(0.068, 0.06, 0.062), china);
        s.plain().ball(Vec3::new(0.0, 0.10, -0.128), Vec3::new(0.012, 0.035, 0.016), china * 1.05);
        let hole = Vec3::splat(0.0015);
        for side in [-1.0, 1.0] {
            // Where eyes were painted there are holes, and what ran out of them.
            s.ball(Vec3::new(side * 0.046, 0.155, -0.112), Vec3::new(0.030, 0.036, 0.020), hole);
            for (x, long) in [(0.036, 0.13), (0.050, 0.19), (0.060, 0.08)] {
                s.rod(Vec3::new(side * x, 0.13, -0.127), Vec3::new(side * (x + 0.004), 0.13 - long * 0.55, -0.121), 0.0042, 0.002, hole);
            }
            s.rod(Vec3::new(side * 0.020, 0.205, -0.121), Vec3::new(side * 0.075, 0.218, -0.098), 0.0035, 0.002, hole);
        }
        // The mouth goes on where a mouth ends. It was sewn once.
        for i in -6..6 {
            let at = |i: i32| { let x = i as f32 * 0.0135; Vec3::new(x, 0.030 + x * x * 7.0, -0.121 + x * x * 5.5) };
            s.rod(at(i), at(i + 1), 0.0065, 0.0065, hole);
            if i % 2 == 0 {
                s.rod(at(i) + Vec3::new(0.0, 0.014, -0.003), at(i) + Vec3::new(0.003, -0.014, -0.003), 0.0016, 0.0016, skin);
            }
        }
        // Cracks.
        for (a, b) in [((0.02, 0.27), (0.05, 0.21)), ((0.05, 0.21), (0.10, 0.17)), ((0.05, 0.21), (0.035, 0.19)), ((-0.09, 0.10), (-0.055, 0.07)), ((-0.055, 0.07), (-0.065, 0.02))] {
            let on = |(x, y): (f32, f32)| Vec3::new(x, y, -0.045 - 0.0865 * (1.0 - (x / 0.118f32).powi(2) - ((y - 0.13) / 0.172f32).powi(2)).max(0.0).sqrt());
            s.rod(on(a), on(b), 0.0024, 0.0014, hole);
        }
        // Hair that was put up, and has come down.
        s.of(Surface::Fabric).ball(Vec3::new(0.0, 0.16, 0.025), Vec3::new(0.128, 0.175, 0.11), cloth).ball(Vec3::new(0.0, 0.33, 0.05), Vec3::new(0.07, 0.06, 0.07), cloth);
        for (a, out) in around(15) {
            if out.z > -0.55 {
                s.rod(Vec3::new(out.x * 0.11, 0.24, 0.02 + out.z * 0.09), Vec3::new(out.x * 0.17, -0.28 - 0.14 * (a * 4.0).sin(), 0.02 + out.z * 0.13), 0.014, 0.003, cloth);
            }
        }
    });
    make("her arm", &|s| {
        s.of(Surface::Fabric).rod(Vec3::ZERO, Vec3::Y, 0.040, 0.026, cloth).ball(Vec3::ZERO, Vec3::new(0.05, 0.05, 0.05), cloth);
    });
    make("her hand", &|s| {
        s.ball(Vec3::ZERO, Vec3::new(0.032, 0.05, 0.018), skin);
        for i in 0..5 {
            let x = (i as f32 - 2.0) * 0.016;
            let long = [0.13, 0.19, 0.21, 0.19, 0.15][i];
            let mid = Vec3::new(x * 1.7, -0.04 - long * 0.5, -0.02);
            s.rod(Vec3::new(x, -0.035, 0.0), mid, 0.0095, 0.008, skin).ball(mid, Vec3::splat(0.0105), skin * 1.3).rod(mid, Vec3::new(x * 1.9, -0.04 - long, 0.012), 0.008, 0.0015, skin);
        }
    });
}

#[derive(Resource, Default)]
pub struct Scene {
    made: bool,
    time: f32,
    pub storm: Storm,
    /// Which part of the mansion is built.
    level: usize,
    began: f32,
    pub loose: Loose,
    /// What the eyes are used to: see [`near_wall`].
    sight: f32,
    /// Where everybody was a frame ago, to know how hard they push.
    was: Vec<(u32, Vec2)>,
    /// The hand with the light, and where one looked before: it comes a little late.
    arm: Spring,
    looked: Vec2,
    /// The freed children, as they run off.
    kids: Vec<Kid>,
    /// Thunder is heard in this frame.
    pub thunder: bool,
    /// How bright the flashlight is now, 0..1.
    glow: f32,
    /// How much of a stride is in the view, 0..1.
    going: f32,
    hung: Vec<Picture>,
    /// What the left hand held last: it is seen to the end of the stroke.
    held: Option<Weapon>,
    /// How far each inner door is open, 0..1, and how fast it goes.
    doors: Vec<(f32, f32)>,
    /// Seconds since each cage was opened.
    freed: Vec<f32>,
    /// 0 looks ahead, 1 looks at the lock.
    unlocks: f32,
    lock: Vec3,
    /// How far each freed child has come out, 0..1.
    out: Vec<f32>,
    walked: f32,
    shake: f32,
}

impl Scene {
    /// Where the feet of running children are, and where in their stride.
    pub fn feet(&self) -> impl Iterator<Item = (usize, Vec2, f32)> {
        self.kids.iter().enumerate().filter(|(_, kid)| kid.since > 0.0 && !kid.gone).map(|(i, kid)| (i, kid.at, kid.walked))
    }
}

/// The unrest of a light, about 1.
fn flicker(time: f32, which: f32) -> f32 {
    let t = time + which * 17.3;
    1.0 + 0.08 * (t * 9.0).sin() + 0.06 * (t * 14.7).sin() + 0.04 * (t * 27.1).sin()
}

pub fn draw(mut s: ResMut<Scene>, r: Res<Round>, room: Res<Room>, mut easel: ResMut<Easel>, mut sparks: ResMut<Sparks>, mut hud: ResMut<Hud>, settings: Res<Settings>, time: Res<Time>) {
    let (s, easel) = (&mut *s, &mut *easel);
    if !s.made || s.level != r.place.level {
        if !s.made {
            shapes(easel);
            shapes_of_her(easel);
            loose::shapes(easel);
        }
        s.hung = build(easel, &r.place);
        (s.made, s.level, s.loose) = (true, r.place.level, Loose::new(&r.place));
        (s.doors, s.freed, s.out, s.kids, s.was) = Default::default();
    }
    // Another night: everything lies as it did.
    if room.playing() && r.me.seconds < 0.1 && r.me.seconds < s.began {
        s.loose = Loose::new(&r.place);
        (s.freed, s.out, s.kids, s.was) = Default::default();
    }
    s.began = r.me.seconds;
    let paused = room.playing() && room.paused;
    let dt = if paused { 0.0 } else { time.delta_secs().min(0.1) };
    s.time += dt;
    s.thunder = s.storm.step(dt);
    if room.playing() {
        feel(s, &r, &mut sparks, &mut hud, paused);
        look(s, &r, easel, &settings, &mut sparks, dt);
        for (id, pose) in &r.others {
            friend(easel, &r.place, &r.house.doors, pose, room.color(*id), s.time + *id as f32 * 3.1);
        }
        for (i, small) in r.house.small.iter().enumerate().filter(|(_, small)| !small.away()) {
            let held = lunge(&r, i, easel.eye);
            if small.tall && held.is_some() {
                // (The flashlight points anywhere now, and some of it at her face.)
                easel.lamp(easel.eye.transform_point(Vec3::new(0.25, -0.35, -0.25)), BEAM, 9.0, 3.0);
            }
            if small.tall { her(easel, small, s.time, held) } else { one(easel, small, i, s.time, held) }
        }
    } else {
        rest(s, &r.place, easel);
    }
    storm::draw(&s.storm, &r.place, &r.house.doors, easel, &mut sparks, s.time, 0.15 + 0.85 * settings.get("flash"));
    // (The third of the lights that throw shadows, if there is no lightning: only two are lit.)
    if room.playing()
        && let Some((_, p)) = r.others.iter().filter(|(_, p)| p.shines() && !p.down).min_by(|a, b| a.1.at.distance(r.me.at).total_cmp(&b.1.at.distance(r.me.at)))
    {
        let hand = torch_of(p);
        easel.spot(hand.transform_point(Vec3::Z * -0.2), hand.transform_point(Vec3::Z * -5.0), BEAM, 2400.0, BEAM_METRES, BEAM_WIDE);
    }
    things(s, &r, room.playing(), easel, &mut sparks, dt);
    tumble(s, &r, room.playing(), easel, &mut sparks, dt);
}

/// What lies loose, and who walks into it.
fn tumble(s: &mut Scene, r: &Round, playing: bool, easel: &mut Easel, sparks: &mut Sparks, dt: f32) {
    if s.thunder {
        s.loose.quake(0.35 * s.storm.near, &mut sparks.rng);
    }
    let mut bodies: Vec<(u32, Vec2, f32, f32)> = Vec::new();
    if playing {
        bodies.push((0, r.me.at, 0.33, if r.me.down() { 0.4 } else { 1.7 }));
        bodies.extend(r.others.iter().map(|(id, p)| (1 + *id as u32, p.at, 0.33, if p.down { 0.4 } else { 1.7 })));
        bodies.extend(r.house.small.iter().enumerate().filter(|(_, small)| !small.away()).map(|(i, small)| (100 + i as u32, small.at, if small.tall { 0.42 } else { 0.32 }, if small.tall { 2.8 } else { 0.7 })));
        bodies.extend(s.kids.iter().enumerate().filter(|(_, kid)| !kid.gone && kid.since > 0.0).map(|(i, kid)| (300 + i as u32, kid.at, 0.2, 1.0)));
    }
    /// Nobody pushes harder than this: farther in one frame they did not walk.
    const FASTEST: f32 = 6.0;
    let shoves: Vec<Shove> = bodies
        .iter()
        .map(|(id, at, wide, high)| {
            let vel = s.was.iter().find(|(other, _)| other == id).filter(|_| dt > 0.0).map_or(Vec2::ZERO, |(_, was)| (*at - *was) / dt);
            Shove { at: *at, vel: if vel.length() > FASTEST * 1.5 { Vec2::ZERO } else { vel.clamp_length_max(FASTEST) }, wide: *wide, high: *high }
        })
        .collect();
    s.was = bodies.iter().map(|(id, at, ..)| (*id, *at)).collect();
    let doors: Vec<bool> = if playing { r.house.doors.clone() } else { vec![false; r.place.doors.len()] };
    s.loose.step(&r.place, &doors, &shoves, ground_of(easel.eye.translation), dt);
    for (at, noise, hard) in &s.loose.heard {
        // Dust where it hits the floor; metal strikes a spark, if it is hit hard.
        if *hard > 0.35 {
            sparks.puff(at.with_y(0.04), Vec3::splat(0.004), 1, 0.06);
        }
        if *noise == Noise::Metal && *hard > 0.6 {
            sparks.spray(*at, Vec3::Y, FIRE * 1.5, 3, 1.2, 0.8);
        }
    }
    s.loose.draw(easel);
}

/// Behind the menus: the hall and the storm. Somebody has lost their flashlight there.
fn rest(s: &mut Scene, place: &Place, easel: &mut Easel) {
    let door = v3(place.gate, 0.0);
    let at = door + Vec3::new(-1.6 + 0.35 * (s.time * 0.09).sin(), 1.35, -6.4);
    easel.eye = Transform::from_translation(at).looking_at(door + Vec3::new(-0.6, 1.45, 0.0), Vec3::Y);
    easel.dim = 1.0;
    s.glow = 0.0;
    let lies = Transform::from_translation(door + Vec3::new(-0.9, 0.045, -4.4)).looking_at(door + Vec3::new(-0.35, 0.6, 0.0), Vec3::Y);
    // (Its batteries are nearly gone.)
    let power = flicker(s.time * 0.7, 2.0) * if (s.time * 0.21).fract() < 0.025 { 0.25 } else { 1.0 };
    easel.put("torch", lies, Paint::Own);
    easel.put_light("torch glass", lies, Paint::Light(BEAM * 6.0 * power));
    easel.spot(lies.transform_point(Vec3::Z * -0.18), lies.transform_point(Vec3::Z * -4.0), BEAM, 5200.0 * power, 18.0, BEAM_WIDE);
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
    if r.house.small.get(i).is_some_and(|small| small.tall) {
        // She bends down to it.
        return Some(eye * Transform::from_xyz((since * 31.0).sin() * 0.008, -2.52 + 0.02 * (since * 27.0).sin(), -(1.7 - 0.62 * k)).with_rotation(Quat::from_rotation_y(PI)));
    }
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

/// The tall one. She glides, bent under the ceiling, with her head on one side; only her hands
/// are never still. When she has seen somebody the head rights itself, all at once.
fn her(easel: &mut Easel, she: &Small, time: f32, held: Option<Transform>) {
    const HIP: f32 = 1.42;
    let tick = (time * 9.0).floor();
    let odd = |k: f32| ((tick * 12.989 + k * 78.233).sin() * 43_758.547).fract();
    let stunned = matches!(she.mood, Mood::Stunned(_));
    let sees = she.hunts() || she.shakes() || held.is_some();
    let at = held.unwrap_or(Transform::from_translation(v3(she.at, 0.0)).with_rotation(Quat::from_rotation_y(she.yaw)));
    let stride = she.walked * 2.6;
    // (Now and then she jerks, as if something in her had come off its cog.)
    let jerk = if (time * 0.7).fract() < 0.12 { 0.05 * odd(3.0) } else { 0.0 };
    let bend = if stunned { 0.75 } else if held.is_some() { 0.10 } else if sees { 0.34 } else { 0.22 + 0.05 * (time * 0.8).sin() };
    let hip = at * Transform::from_xyz(0.03 * stride.sin(), HIP - if stunned { 0.35 } else { 0.03 * stride.cos().abs() }, 0.0);
    let sways = Quat::from_euler(EulerRot::XYZ, 0.05 * stride.sin(), 0.0, 0.045 * (stride * 0.5).sin());
    easel.put("her skirt", hip * Transform::from_rotation(sways), Paint::Own);
    let body = hip * Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -bend, jerk, 0.04 * (time * 1.1).sin()));
    easel.put("her body", body, Paint::Own);
    let tilt = if stunned { 0.2 } else if sees { 0.12 * odd(1.0) } else { 0.62 + 0.12 * (time * 0.5).sin() };
    let shake = if she.shakes() { Vec3::new((time * 41.0).sin() * 0.10, (time * 57.0).sin() * 0.22, 0.0) } else { Vec3::ZERO };
    let neck = body.transform_point(Vec3::new(0.0, 1.08, -0.045));
    let head = Transform::from_translation(neck).with_rotation(at.rotation * Quat::from_euler(EulerRot::YXZ, shake.y + jerk * 2.0, shake.x - if stunned { 0.9 } else { 0.18 }, tilt)).with_scale(Vec3::splat(1.18));
    easel.put("her face", head, Paint::Own);
    if !stunned {
        // Far back in the holes there is something.
        for side in [-1.0, 1.0] {
            easel.put_light("ball", head * Transform::from_xyz(side * 0.046, 0.152, -0.129).with_scale(Vec3::splat(if sees { 0.0068 } else { 0.0042 })), Paint::Light(Vec3::new(1.0, 0.16, 0.06) * if sees { 7.0 } else { 2.5 }));
        }
    }
    for side in [-1.0, 1.0] {
        let shoulder = body.transform_point(Vec3::new(side * 0.21, 0.76, 0.0));
        let swing = (stride + if side > 0.0 { PI } else { 0.0 }).sin();
        // Down to below her knees; and out in front of her when she comes for somebody.
        let hangs = Vec3::new(side * (0.34 + 0.02 * odd(side + 5.0)), 0.72 + 0.02 * odd(side + 8.0), -0.28 + 0.12 * swing);
        let grabs = Vec3::new(side * 0.30 + 0.03 * odd(side + 5.0), 1.62 + 0.10 * swing, -1.05);
        let hand = at.transform_point(if held.is_some() { Vec3::new(side * 0.34, 1.98 + 0.02 * odd(side), -0.62) } else if sees && !stunned { grabs } else { hangs });
        let elbow = shoulder.lerp(hand, 0.5) + at.rotation * Vec3::new(side * 0.20, if sees { -0.05 } else { 0.03 }, 0.16);
        limb(easel, "her arm", shoulder, elbow, Paint::Own);
        limb(easel, "her arm", elbow, hand, Paint::Own);
        let turn = if sees && !stunned { -1.25 } else { -0.15 };
        easel.put("her hand", Transform::from_translation(hand).with_rotation(at.rotation * Quat::from_euler(EulerRot::XYZ, -turn + 0.12 * odd(side + 11.0), 0.0, side * 0.15)).with_scale(Vec3::splat(1.25)), Paint::Own);
    }
}

fn bone(easel: &mut Easel, from: Vec3, to: Vec3) {
    limb(easel, "small bone", from, to, Paint::Own);
}

/// Another player: a long coat, a hat, a scarf in their color, and the flashlight. Or all that on the floor.
fn friend(easel: &mut Easel, place: &Place, doors: &[bool], p: &Pose, color: Vec3, time: f32) {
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
        // The right one holds the light.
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
    let hand = torch_of(p);
    easel.put_light("torch", hand, Paint::Own);
    easel.put_light("glove", hand, Paint::Own);
    if p.shines() {
        let power = strength(p.charge) * flicker(time, 4.0);
        easel.put_light("torch glass", hand, Paint::Light(BEAM * 9.0 * power));
        let far = hit(place, doors, hand.translation, *hand.forward());
        // (From inside, or right beside it, one would see only its edge.)
        let long = far.min(6.0);
        let off = easel.eye.translation - hand.translation;
        let along = off.dot(*hand.forward()).clamp(0.0, long);
        let beside = (off - hand.forward() * along).length() - along * 0.40;
        if beside > 2.2 {
            easel.put_light("torch beam", hand.with_scale(Vec3::splat(long)), Paint::Tint(Vec3::splat(0.4 * power * (beside - 2.2).min(1.0))));
        }
        // (Where it falls there is light, even if it is not one of the two that throw shadows.)
        easel.lamp(hand.translation + hand.forward() * (far - 0.5).max(0.4), BEAM, 130.0 * power, 5.0);
    }
}

/// Where another player holds their flashlight, looking along it.
fn torch_of(p: &Pose) -> Transform {
    Transform::from_translation(v3(p.at, 0.0)).with_rotation(Quat::from_rotation_y(p.yaw)) * Transform::from_xyz(0.27, 1.22, -0.58).with_rotation(Quat::from_rotation_x(p.pitch - 0.04))
}

/// How bright a flashlight is with so much left in it.
fn strength(charge: f32) -> f32 {
    0.45 + 0.55 * (charge / 0.3).min(1.0)
}

/// How far it is from there to what stands in the way.
fn hit(place: &Place, doors: &[bool], from: Vec3, way: Vec3) -> f32 {
    const FAR: f32 = 12.0;
    const STEP: f32 = 0.3;
    let across = if way.y < -0.01 { -from.y / way.y } else if way.y > 0.01 { (HIGH - from.y) / way.y } else { FAR };
    let start = ground_of(from);
    let side = ground_of(way);
    let wall = (1..(FAR / STEP) as i32).map(|i| i as f32 * STEP).find(|far| !place.sees(start + side * (far - STEP).max(0.0), start + side * *far, doors)).unwrap_or(FAR);
    across.min(wall).clamp(0.3, FAR)
}

/// What just happened is seen.
fn feel(s: &mut Scene, r: &Round, sparks: &mut Sparks, hud: &mut Hud, paused: bool) {
    let d = &r.me;
    for news in r.news.iter().filter(|_| !paused) {
        match news {
            News::Freed { which, .. } => {
                let at = cage(&r.place, *which as usize).transform_point(LOCK);
                sparks.flash(at, FIRE, 0.35, 0.25);
                sparks.spray(at, Vec3::Y, FIRE * 3.0, 16, 1.6, 0.6);
                hud.flash(FIRE, 0.1);
                // The lock falls, as locks do.
                let cage = cage(&r.place, *which as usize);
                s.loose.drop(Body::new(Sort::Lock, at, cage.rotation).moving(cage.rotation * Vec3::new(-0.4, 0.5, 0.7), Vec3::new(3.0, 2.0, 5.0)));
            }
            News::Taken { which, .. } => sparks.burst(v3(r.place.batteries[*which as usize], 0.2), BEAM, 5, 0.8),
            News::Struck { small, with, .. } => {
                if let Some(small) = r.house.small.get(*small as usize) {
                    sparks.burst(v3(small.at, 0.6), Vec3::splat(0.012), 14, 1.6);
                    sparks.puff(v3(small.at, 0.5), Vec3::splat(0.02), 5, 0.14);
                    // What is left of the weapon flies on.
                    let sort = match with {
                        Weapon::Knife => Sort::Knife,
                        Weapon::Poker => Sort::Poker,
                    };
                    let way = v3((small.at - d.at).normalize_or(d.ahead()), 0.0);
                    s.loose.drop(Body::new(sort, v3(small.at, 0.9), Quat::from_rotation_z(1.0)).moving(way * 1.8 + Vec3::Y * 2.4 + way.cross(Vec3::Y) * 0.8, Vec3::new(9.0, 4.0, -11.0)));
                }
            }
            News::Gate => {
                s.shake = 0.8;
                s.loose.quake(1.0, &mut sparks.rng);
            }
            News::Tall(true) => s.loose.quake(0.6, &mut sparks.rng),
            _ => {}
        }
    }
    for fx in r.fx.iter().filter(|_| !paused) {
        match fx {
            Fx::Fell(Fall::Caught(_)) | Fx::Grabbed(_) => s.shake = 3.0,
            Fx::Swing => {
                s.shake = 0.4;
                let way = Vec3::new(d.ahead().x * d.pitch.cos(), d.pitch.sin(), d.ahead().y * d.pitch.cos());
                s.loose.struck(v3(d.at, EYES - 0.35), way, 1.35);
            }
            _ => {}
        }
    }
}

/// The player's own eyes, and the flashlight in hand.
fn look(s: &mut Scene, r: &Round, easel: &mut Easel, settings: &Settings, sparks: &mut Sparks, dt: f32) {
    let d = &r.me;
    // (In mid stroke it is still the old one, even if the next is drawn already.)
    if d.swing >= SWING_SECONDS || s.held.is_none() {
        s.held = d.weapon();
    }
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
    // Who turns a key looks at the lock, and bends down to it.
    let lock = (d.lifting > 0.0).then(|| d.reach(&r.place, &r.house, &r.others)).flatten().and_then(|thing| match thing {
        Thing::Caged(i) => Some(cage(&r.place, i)),
        _ => None,
    });
    s.unlocks += (if lock.is_some() { 1.0 } else { 0.0 } - s.unlocks) * (1.0 - (-7.0 * dt).exp());
    s.lock = lock.map_or(s.lock, |cage| cage.transform_point(LOCK));
    // (And comes up again as slowly.)
    if s.unlocks > 0.005 {
        let at = s.lock;
        let to = easel.eye.translation.lerp(at + Vec3::Y * 0.42 + (easel.eye.translation - at).with_y(0.0).normalize_or(Vec3::Z) * 0.62, 0.75);
        let bent = Transform::from_translation(to).looking_at(at - Vec3::Y * 0.02, Vec3::Y);
        easel.eye = Transform::from_translation(easel.eye.translation.lerp(bent.translation, s.unlocks)).with_rotation(easel.eye.rotation.slerp(bent.rotation, s.unlocks));
    }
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
    // The flashlight: weaker and restless when little is left, or when one of them is near.
    let near = r.house.nearest(d.at).map_or(0.0, |(far, _)| loudness(far));
    let tall = r.house.small.iter().filter(|small| small.tall).map(|small| 1.0 - small.at.distance(d.at) / 14.0).fold(0.0, f32::max);
    let wants = if d.shines() { strength(d.charge) } else { 0.0 };
    s.glow += (wants - s.glow) * (1.0 - (-24.0 * dt).exp());
    let restless = if d.charge < LOW { 0.5 } else { (near * 0.45).max(tall * 0.8) };
    // (Slow enough for everybody's eyes: under three times a second.)
    let power = s.glow * (1.0 - restless * ((s.time * 5.0).sin() * (s.time * 13.0).sin()).max(0.0));
    // The hand comes after the eye, a little late and a little too far.
    if dt > 0.0 {
        let turned = Vec2::new((d.yaw - s.looked.x + PI).rem_euclid(PI * 2.0) - PI, d.pitch - s.looked.y) / dt;
        let pull = Vec3::new(turned.x.clamp(-7.0, 7.0) * 0.035, -turned.y.clamp(-7.0, 7.0) * 0.03, 0.0);
        s.arm.step(pull * settings.get("sway").min(1.0), 130.0, 13.0, dt);
        s.looked = Vec2::new(d.yaw, d.pitch);
    }
    let late = s.arm.at;
    let runs = if d.runs { 1.0 } else { 0.0 } * s.going;
    let hang = Vec3::new(0.235 + (stride * 0.5).cos() * (0.010 + 0.02 * runs) * s.going, -0.215 - (stride.cos() * 0.5 + 0.5) * (0.012 + 0.02 * runs) * s.going, -0.47) + late * Vec3::new(0.35, 0.35, 0.0);
    // Before a wall both hands come closer. Smaller by as much, they look the same as ever, but the
    // light is never inside the wall.
    let arms = easel.eye * Transform::from_scale(Vec3::splat(arm_room(r)));
    let aim = Quat::from_euler(EulerRot::YXZ, 0.035 + late.x * 0.9 + 0.012 * (stride * 0.5).cos() * s.going, 0.03 + late.y * 0.9 + 0.010 * stride.sin() * s.going, late.x * 0.5);
    let hand = arms * Transform::from_translation(hang).with_rotation(aim).with_scale(Vec3::splat(0.92));
    if !d.down() {
        easel.put_light("torch", hand, Paint::Own);
        easel.put_light("glove", hand, Paint::Own);
        match lock {
            Some(cage) => key_hand(easel, cage, d.lifting),
            None => other_hand(s, r, easel, arms, stride),
        }
    }
    if power > 0.01 {
        easel.put_light("torch glass", hand, Paint::Light(BEAM * (1.0 + 7.0 * power)));
        let (from, way) = (hand.transform_point(Vec3::Z * -0.17), *hand.forward());
        // Close to a cage one leans back and turns it to where one looks, or it would light only a corner.
        const CLOSE_METRES: f32 = 2.6;
        let cage = r.place.stands.iter().map(|p| *p - d.at).filter(|off| off.normalize_or_zero().dot(d.ahead()) > 0.5).map(|off| off.length()).fold(f32::MAX, f32::min);
        let close = between(cage, (CLOSE_METRES, 1.4));
        let eye = easel.eye;
        let from = from.lerp(eye.transform_point(Vec3::new(0.12, -0.08, -0.50)), close);
        let way = way.lerp(*eye.forward(), close).normalize_or(way);
        s.sight += (near_wall(r, from, way) - s.sight) * (1.0 - (-7.0 * dt).exp());
        easel.spot(from, from + way * 5.0, BEAM, 5200.0 * power * s.sight, BEAM_METRES, BEAM_WIDE + 0.45 * close);
        // What it falls on throws a little back into the room, and onto the hand. Nothing else is lit.
        let far = hit(&r.place, &r.house.doors, from, way);
        easel.lamp(from + way * (far - 0.9).max(0.2), BEAM, 30.0 * power * (far / 4.0).clamp(0.12, 1.5), 6.0);
        easel.lamp(from + easel.eye.back() * 0.10 + Vec3::Y * 0.22, BEAM, 1.1 * power * arms.scale.x.powi(2), 0.9);
        dust(easel.eye.translation, from, way, power, s.time, sparks);
    }
}

/// Dust hangs in the air of this house. One sees it only where the light goes through.
fn dust(eye: Vec3, from: Vec3, way: Vec3, power: f32, time: f32, sparks: &mut Sparks) {
    const MOTES: usize = 260;
    /// They fill a box of this size around the eye, again and again.
    const BOX: Vec3 = Vec3::new(7.0, 3.4, 7.0);
    let part = |seed: f32| (seed.sin() * 43_758.547).fract().abs();
    for i in 0..MOTES {
        let k = i as f32 + 1.0;
        let drift = Vec3::new((time * 0.11 + k).sin() * 0.25, -time * (0.012 + 0.02 * part(k * 5.1)), (time * 0.09 + k * 1.7).cos() * 0.25);
        let at = Vec3::new(part(k * 1.3), part(k * 2.7), part(k * 4.1)) * BOX + drift;
        let at = eye + (at - eye).rem_euclid(BOX) - BOX * 0.5;
        let off = at - from;
        let far = off.length();
        let aside = (off / far.max(0.01)).dot(way).clamp(-1.0, 1.0).acos();
        let lit = (1.0 - aside / (BEAM_WIDE * 0.85)).clamp(0.0, 1.0) * (far * 2.0 - 0.5).clamp(0.0, 1.0) / (1.0 + far * far * 0.25);
        if lit > 0.01 && at.y > 0.02 {
            sparks.line(at, at + Vec3::Y * 0.004, BEAM * lit * power * 0.55, 0.004);
        }
    }
}

/// What the left hand holds: it goes from the left to the middle when it strikes.
fn other_hand(s: &Scene, r: &Round, easel: &mut Easel, arms: Transform, stride: f32) {
    let d = &r.me;
    let k = (d.swing / SWING_SECONDS).min(1.0);
    // (Once it has hit it is gone, but the arm still ends its way.)
    if d.weapon().is_none() && k >= 1.0 {
        return;
    }
    let out = (k * PI).sin();
    let at = s.arm.at * Vec3::new(0.45, 0.45, 0.0) + Vec3::new(-0.33 + 0.30 * out, -0.30 + 0.12 * out - (stride.cos() * 0.5 + 0.5) * 0.02 * s.going, -0.62 - 0.2 * out);
    let fist = arms * Transform::from_translation(at).with_rotation(Quat::from_euler(EulerRot::XYZ, -0.25 * out, 0.25, -0.1));
    easel.put_light("fist", fist, Paint::Own);
    if let Some(weapon) = (if k < 1.0 { s.held } else { None }).or(d.weapon()) {
        // Upright at rest; the wrist throws it forward.
        easel.put_light(weapon_shape(weapon), fist * Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.3 - 0.75 * out, 0.0, -0.12 - 0.35 * out)), Paint::Own);
    }
}

/// The other hand with the key: up to the lock, in, and round in two bites. `k`: 0..1.
fn key_hand(easel: &mut Easel, cage: Transform, k: f32) {
    /// How far the key goes in.
    const DEEP: f32 = 0.055;
    let smooth = |x: f32| x * x * (3.0 - 2.0 * x);
    let comes = smooth(between(k, (0.0, 0.20)));
    let goes_in = smooth(between(k, (0.26, 0.36)));
    let turn = 0.8 * smooth(between(k, (0.46, 0.64))) + 0.8 * smooth(between(k, (0.71, 0.90)));
    // (It looks for the hole first, and the lock is old: it trembles while it turns.)
    let seeks = (1.0 - goes_in) * comes;
    let tremble = Vec3::new((k * 130.0).sin(), (k * 171.0).cos(), 0.0) * 0.003 * seeks;
    let tip = 0.135 + 0.03 - DEEP * goes_in;
    let from = Vec3::new(-0.22, -0.30, 0.34) * (1.0 - comes);
    let key = cage * Transform::from_translation(LOCK + Vec3::new(0.0, -0.01, tip) + from + tremble).with_rotation(Quat::from_rotation_z(-turn));
    easel.put_light("key", key, Paint::Own);
    easel.put_light("fist", key * Transform::from_xyz(0.004, -0.002, 0.062).with_rotation(Quat::from_euler(EulerRot::XYZ, 0.25, -0.25, 0.5)), Paint::Own);
}

/// How much of an arm's length is free ahead, 0..1.
fn arm_room(r: &Round) -> f32 {
    /// From the eye to the far end of the flashlight, and what panels and frames stand out from a wall.
    const ARM_METRES: f32 = 1.0;
    const PANELS_METRES: f32 = 0.12;
    const LEAST: f32 = 0.16;
    const STEPS: i32 = 40;
    let right = Vec2::new(-r.me.ahead().y, r.me.ahead().x);
    // (It is held to the right: near a corner that is what counts.)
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

/// Right before a wall or a friend the light would blind, and down a long hall one would see nothing:
/// eyes get used to it. 1 is a few steps away.
fn near_wall(r: &Round, from: Vec3, way: Vec3) -> f32 {
    const FULL_METRES: f32 = 5.0;
    const LEAST: f32 = 0.006;
    /// So near that the circle is small, its light must not grow with every inch.
    const NEAR: f32 = 0.085;
    let far = hit(&r.place, &r.house.doors, from, way);
    let ahead = r.me.ahead();
    let friend = r.others.iter().map(|(_, p)| p.at - r.me.at).filter(|off| off.normalize_or_zero().dot(ahead) > 0.6).map(|off| off.length()).fold(f32::MAX, f32::min);
    // (And the small ones are to stay dark, even in one's face.)
    const FACE_METRES: f32 = 2.0;
    const HERS_METRES: f32 = 2.4;
    let small = r.house.small.iter().filter(|s| !s.away()).map(|s| (s.at - r.me.at, if s.tall { HERS_METRES } else { FACE_METRES })).filter(|(off, _)| off.normalize_or_zero().dot(ahead) > 0.6).map(|(off, least)| off.length().max(least)).fold(f32::MAX, f32::min);
    let small = if r.me.grab.is_some() { FACE_METRES } else { small };
    // (Nor is a child to be blinded.)
    const CAGE_METRES: f32 = 1.0;
    let cage = r.place.stands.iter().map(|p| *p - r.me.at).filter(|off| off.normalize_or_zero().dot(ahead) > 0.6).map(|off| off.length().max(CAGE_METRES)).fold(f32::MAX, f32::min);
    let far = far.min(friend).min(small).min(cage);
    (far / FULL_METRES).powf(1.3).min(NEAR * far * far).max(LEAST)
}

/// Cages, batteries, weapons and doors.
fn things(s: &mut Scene, r: &Round, playing: bool, easel: &mut Easel, sparks: &mut Sparks, dt: f32) {
    let (d, place) = (&r.house, &r.place);
    let lit = |i: usize| playing && d.lit[i];
    // (The one in the nursery is only there when friends play.)
    let stands = if playing { d.lit.len() } else { place.stands.len() - 1 };
    if playing && d.together {
        easel.put("stand", Transform::from_translation(v3(place.stands[stands - 1], 0.0)), Paint::Own);
    }
    s.out.resize(place.stands.len(), 0.0);
    s.freed.resize(place.stands.len(), 0.0);
    s.kids.resize_with(place.stands.len(), Kid::default);
    for (i, p) in place.stands.iter().enumerate().take(stands) {
        let stand = cage(place, i);
        let since = if lit(i) { s.freed[i] + dt } else { 0.0 };
        s.freed[i] = since;
        // The door: it waits for the lock to fall, and then swings.
        let swing = between(since, (0.25, 1.1));
        let hinge = stand * Transform::from_xyz(-CAGE.0, 0.0, CAGE.0).with_rotation(Quat::from_rotation_y(-2.2 * swing * (2.0 - swing)));
        easel.put("cage door", hinge, Paint::Own);
        if !lit(i) {
            easel.put("lock", stand * Transform::from_translation(LOCK), Paint::Own);
        }
        easel.put("cage lamp", stand * Transform::from_translation(LID), Paint::Own);
        if playing && !d.ready(i) {
            continue;
        }
        if !lit(i) {
            s.out[i] = 0.0;
            s.kids[i] = Kid::default();
            child(easel, stand, None, i, s.time);
            continue;
        }
        // Out of its cage, if nobody stands there; and then off into the house.
        let goal = *p + place.front(*p) * OUT_METRES;
        let crowded = r.others.iter().map(|(_, pose)| pose.at).chain([r.me.at]).any(|body| body.distance(goal) < ROOM_METRES);
        let kid = &mut s.kids[i];
        if s.out[i] == 0.0 {
            // If somebody stands before the door it slips past them, where there is room for it.
            let along = ground_of(stand.rotation * Vec3::X);
            let free = [ASIDE_METRES, -ASIDE_METRES].into_iter().find(|by| place.free(goal + along * *by, false, &d.doors));
            kid.aside = if crowded { free.unwrap_or(0.0) } else { 0.0 };
        }
        if since > COMES_OUT.0 && (!crowded || kid.aside != 0.0 || s.out[i] > 0.0) {
            s.out[i] = (s.out[i] + dt / (COMES_OUT.1 - COMES_OUT.0)).min(1.0);
        }
        if since > RUNS && s.out[i] >= 1.0 && !kid.gone {
            if kid.since == 0.0 {
                (kid.at, kid.yaw) = (goal + ground_of(stand.rotation * Vec3::X) * kid.aside, stand.rotation.to_euler(EulerRot::YXZ).0 + PI);
            }
            kid.step(place, ground_of(easel.eye.translation), &d.doors, &mut sparks.rng, dt);
        }
        // (Whoever joins later finds an empty cage.)
        if !kid.gone && since < 60.0 {
            let runs = (kid.since * 4.0).min(1.0);
            let freed = Freed { since, out: if kid.since > 0.0 { 0.0 } else { s.out[i] }, aside: kid.aside, runs, stride: kid.walked * 5.2 };
            let at = if kid.since > 0.0 { Transform::from_translation(v3(kid.at, 0.0)).with_rotation(Quat::from_rotation_y(kid.yaw)) } else { stand };
            child(easel, at, Some(freed), i, s.time);
        }
        // The lamp on the lid: it comes on by itself, with a stutter.
        let burns = between(since, (0.3, 0.9)) * if (0.45..0.6).contains(&since) { 0.2 } else { 1.0 };
        let bulb = stand.transform_point(LID + Vec3::Y * BULB_METRES);
        let f = flicker(s.time * 0.6, i as f32) * burns;
        easel.put_light("ball", Transform::from_translation(bulb).with_scale(Vec3::new(0.040, 0.058, 0.040)), Paint::Light(LAMP * 4.0 * f));
        // (Higher than the bulb itself, or the lid would be bleached and the room dark.)
        easel.lamp(bulb + Vec3::Y * 0.55, LAMP, 800.0 * f, 9.0);
    }
    for (i, p) in place.batteries.iter().enumerate().filter(|(i, _)| !playing || !d.taken[*i]) {
        let at = Transform::from_translation(v3(*p, 0.0)).with_rotation(Quat::from_rotation_y(i as f32 * 1.3));
        easel.put("battery", at, Paint::Own);
        // The only thing in the house that wants to be found: one small green light.
        let blink = if (s.time * 0.5 + i as f32 * 0.3).fract() < 0.75 { 1.0 } else { 0.1 };
        easel.put_light("ball", at * Transform::from_xyz(0.0, 0.092, -0.046).with_scale(Vec3::splat(0.006)), Paint::Light(Vec3::new(0.2, 1.0, 0.35) * 3.0 * blink));
    }
    for (i, (p, weapon)) in place.weapons.iter().enumerate().filter(|(i, _)| !playing || !d.armed[*i]) {
        // On the floor: it glints when the light finds it.
        easel.put(weapon_shape(*weapon), Transform::from_translation(v3(*p, 0.02)).with_rotation(Quat::from_euler(EulerRot::YXZ, i as f32 * 1.9, PI * 0.5, 0.0)).with_scale(Vec3::splat(1.3)), Paint::Own);
    }
    s.doors.resize(place.doors.len(), (0.0, 0.0));
    let doors = &mut s.doors;
    let kids = &s.kids;
    for (i, (door, (shown, fast))) in place.doors.iter().zip(doors).enumerate() {
        /// It has weight: it goes too far and comes back, and falls shut against its frame.
        const STIFF: f32 = 42.0;
        const DAMP: f32 = 6.0;
        const REBOUND: f32 = 0.3;
        // (A child that runs through leaves it ajar behind it.)
        let open = playing && (d.doors[i] || kids.iter().any(|kid| kid.since > 0.0 && !kid.gone && kid.at.distance(door.at) < 1.5));
        for _ in 0..4 {
            let dt = dt / 4.0;
            *fast += ((if open { 1.0 } else { 0.0 } - *shown) * STIFF - *fast * DAMP) * dt;
            *shown += *fast * dt;
            if *shown < 0.0 {
                (*shown, *fast) = (0.0, -*fast * REBOUND);
            }
        }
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
    if place.is_last() {
        easel.lamp(v3(place.exit, 2.6), NIGHT, 30.0, 5.0);
    }
}
