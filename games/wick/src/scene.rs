//! What it looks like: the house, a lantern in a hand, candles, and what stands in the dark.
//!
//! The house is built once ([`build`]). All that moves or shines is asked for anew in every
//! frame ([`draw`]). The weather has a file of its own, [`crate::storm`].

use crate::{
    house::{End, News},
    place::{BESIDE, Place, Stuff, TILE, Tile, middle},
    round::Round,
    small::{Small, loudness},
    storm::{self, LINTEL, NIGHT, SILL, Storm},
    walker::{Fall, Fx, LOW, METRES_PER_STEP, Pose},
};
use oz_arcade::{
    easel::{Air, Surface, around},
    prelude::*,
    sparks::Spark,
};
use oz_core::rng::Rng;
use std::f32::consts::PI;

const HIGH: f32 = 3.5;
const EYES: f32 = 1.62;
/// How thick the walls to the outside are.
const OUTER: f32 = 0.4;
const DOOR_HIGH: f32 = 2.55;

const FIRE: Vec3 = Vec3::new(1.0, 0.52, 0.18);
const LANTERN: Vec3 = Vec3::new(1.0, 0.70, 0.40);
/// Cold wicks have a glimmer, so that they are found in the dark.
const COLD: Vec3 = Vec3::new(0.25, 0.5, 0.9);
/// Their eyes. Nothing else in the house has this color.
const EYE: Vec3 = Vec3::new(0.86, 1.0, 0.55);
const SKIN: Vec3 = Vec3::splat(0.0025);

const WOOD: Vec3 = Vec3::new(0.17, 0.085, 0.045);
const BOARDS: Vec3 = Vec3::new(0.24, 0.13, 0.07);
const PLASTER: Vec3 = Vec3::new(0.24, 0.22, 0.19);
const SHEET: Vec3 = Vec3::new(0.42, 0.40, 0.37);
const VELVET: Vec3 = Vec3::new(0.22, 0.02, 0.025);
const BRASS: Vec3 = Vec3::new(0.35, 0.22, 0.08);
const IRON: Vec3 = Vec3::new(0.07, 0.065, 0.06);

/// Candles on one stand: how far from the middle, and how high the flames are.
const ARMS: [(f32, f32); 5] = [(0.0, 1.72), (0.17, 1.6), (-0.17, 1.6), (0.32, 1.48), (-0.32, 1.48)];

/// Built in pieces this many tiles wide, so that what is not in view is not drawn.
const PIECE: i32 = 5;

fn v3(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

/// Wallpaper: each part of the house has its own.
fn paper(x: i32, y: i32) -> Vec3 {
    match (x / 8, y / 8) {
        (0, 0) => Vec3::new(0.16, 0.20, 0.27),
        (1, 0) => Vec3::new(0.36, 0.25, 0.24),
        (2, 0) => Vec3::new(0.13, 0.22, 0.15),
        (0, _) => Vec3::new(0.32, 0.10, 0.08),
        (1, _) => Vec3::new(0.28, 0.22, 0.13),
        _ => Vec3::new(0.12, 0.19, 0.19),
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
                    match place.tile(x, y) {
                        Tile::Outside => {}
                        Tile::Wall => wall(&mut s, place, x, y),
                        Tile::Window => window(&mut s, place, x, y),
                        _ => room(&mut s, place, x, y, &mut rng),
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
        sky: |way| NIGHT * (0.010 + 0.015 * way.y.max(0.0)),
        sun_from: Vec3::Y,
        sun: Vec3::ZERO,
        lux: 0.0,
        fill: 1.0,
        fog: Vec3::new(0.002, 0.0028, 0.004),
        fog_far: 19.0,
        shadow_far: 20.0,
    });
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
        slab(s, place, x, y, (0.0, HIGH), paper(x, y));
    }
}

/// Stands in a tile and looks one way: -Z is there.
fn turned(x: i32, y: i32, (dx, dy): (i32, i32)) -> Transform {
    Transform::from_translation(v3(middle(x, y), 0.0)).looking_to(Vec3::new(dx as f32, 0.0, dy as f32), Vec3::Y)
}

fn window(s: &mut Sculpt, place: &Place, x: i32, y: i32) {
    s.of(Surface::Paper);
    slab(s, place, x, y, (0.0, SILL), paper(x, y));
    slab(s, place, x, y, (LINTEL, HIGH), paper(x, y));
    let Some(out) = BESIDE.into_iter().find(|(dx, dy)| place.tile(x + dx, y + dy) == Tile::Outside) else { return };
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
fn room(s: &mut Sculpt, place: &Place, x: i32, y: i32, rng: &mut Rng) {
    let at = v3(middle(x, y), 0.0);
    let kind = place.tile(x, y);
    if matches!(kind, Tile::Gate | Tile::Exit) {
        // Wet steps, and a small roof on two posts.
        s.wet(Surface::Cobble).block(at - Vec3::Y * 0.12, Vec3::new(TILE * 1.6, 0.2, TILE), PLASTER);
        if kind == Tile::Gate {
            s.of(Surface::Paper).block(at + Vec3::new(0.0, (LINTEL + HIGH) * 0.5, OUTER * 0.5 - TILE * 0.5), Vec3::new(TILE, HIGH - LINTEL, OUTER), paper(x, y));
            s.of(Surface::Grain).block(at + Vec3::new(0.0, LINTEL, -TILE * 0.5 + 0.1), Vec3::new(TILE, 0.14, 0.5), WOOD);
            for side in [-1.0, 1.0] {
                s.block(at + Vec3::new(side * (TILE * 0.5 - 0.06), LINTEL * 0.5, -TILE * 0.5 + 0.1), Vec3::new(0.12, LINTEL, 0.5), WOOD);
            }
        }
        s.plain();
        return;
    }
    // Varnished boards: they mirror every flame, and the lightning.
    s.wet(Surface::Planks).block(at - Vec3::Y * 0.1, Vec3::new(TILE, 0.2, TILE), BOARDS * rng.range(0.9, 1.05));
    s.of(Surface::Plaster).block(at + Vec3::Y * (HIGH + 0.1), Vec3::new(TILE, 0.2, TILE), PLASTER);
    s.of(Surface::Grain).block(at + Vec3::Y * (HIGH - 0.07), Vec3::new(TILE, 0.14, 0.16), WOOD);
    // A runner along the great passage, and to the front door.
    if y == 8 || (kind == Tile::Floor && x == 12 && y > 9) {
        let size = if y == 8 { Vec3::new(TILE, 0.012, 1.3) } else { Vec3::new(1.3, 0.012, TILE) };
        s.of(Surface::Fabric).block(at + Vec3::Y * 0.006, size, VELVET);
        s.block(at + Vec3::Y * 0.004, size + if y == 8 { Vec3::Z } else { Vec3::X } * 0.14, BRASS * 0.7);
    }
    let shut = |(dx, dy): (i32, i32)| matches!(place.tile(x + dx, y + dy), Tile::Wall | Tile::Window);
    for way in BESIDE {
        if shut(way) {
            face(s, turned(x, y, way), place.tile(x + way.0, y + way.1) == Tile::Window, kind == Tile::Floor, rng);
        }
    }
    match kind {
        Tile::Doorway => doorway(s, turned(x, y, if shut((1, 0)) { (0, 1) } else { (1, 0) }), paper(x, y)),
        Tile::Stand => stand(s, at),
        Tile::Stuff(stuff) => furniture(s, stuff, at, rng),
        _ => {}
    }
}

/// What is on a wall: panels, a rail, a cornice, and now and then somebody's portrait.
fn face(s: &mut Sculpt, at: Transform, window: bool, pictures: bool, rng: &mut Rng) {
    let edge = -TILE * 0.5;
    let put = |s: &mut Sculpt, p: Vec3, size: Vec3, ink: Vec3| { s.block_at(at * Transform::from_translation(p), size, ink); };
    let rail = if window { SILL - 0.08 } else { 1.05 };
    s.of(Surface::Grain);
    put(s, Vec3::new(0.0, rail * 0.5, edge + 0.015), Vec3::new(TILE, rail, 0.03), WOOD * 0.85);
    put(s, Vec3::new(0.0, 0.09, edge + 0.035), Vec3::new(TILE, 0.18, 0.07), WOOD);
    put(s, Vec3::new(0.0, rail, edge + 0.035), Vec3::new(TILE, 0.06, 0.07), WOOD);
    put(s, Vec3::new(0.0, HIGH - 0.09, edge + 0.05), Vec3::new(TILE, 0.18, 0.1), WOOD);
    for i in 0..3 {
        put(s, Vec3::new((i as f32 - 1.0) * TILE / 3.0, 0.2 + (rail - 0.25) * 0.5, edge + 0.03), Vec3::new(TILE / 3.0 - 0.16, rail - 0.4, 0.025), WOOD * 1.25);
    }
    if !window && pictures && rng.chance(0.22) {
        let y = rng.range(1.85, 2.05);
        let tilt = at * Transform::from_xyz(0.0, y, edge + 0.03).with_rotation(Quat::from_rotation_z(rng.range(-0.05, 0.05)));
        let on = |x: f32, y: f32, z: f32| tilt * Transform::from_xyz(x, y, z);
        s.of(Surface::Grain).block_at(on(0.0, 0.0, 0.0), Vec3::new(0.82, 1.04, 0.05), BRASS * 0.7);
        s.plain().block_at(on(0.0, 0.0, 0.01), Vec3::new(0.66, 0.88, 0.05), Vec3::new(0.05, 0.04, 0.03));
        // Whoever it was: a pale face, and no eyes any more.
        let skin = Vec3::new(0.26, 0.21, 0.16);
        s.add(Sphere::new(1.0).mesh().uv(16, 10), on(0.0, 0.1, 0.035).with_scale(Vec3::new(0.11, 0.15, 0.012)), skin);
        s.add(Sphere::new(1.0).mesh().uv(16, 10), on(0.0, -0.3, 0.033).with_scale(Vec3::new(0.26, 0.2, 0.01)), Vec3::splat(0.015));
        for side in [-1.0, 1.0] {
            s.add(Sphere::new(1.0).mesh().uv(8, 6), on(side * 0.042, 0.13, 0.046).with_scale(Vec3::new(0.022, 0.03, 0.004)), Vec3::splat(0.002));
        }
    }
    s.plain();
}

/// One goes along Z.
fn doorway(s: &mut Sculpt, at: Transform, ink: Vec3) {
    let put = |s: &mut Sculpt, p: Vec3, size: Vec3, ink: Vec3| { s.block_at(at * Transform::from_translation(p), size, ink); };
    s.of(Surface::Paper);
    put(s, Vec3::new(0.0, (DOOR_HIGH + HIGH) * 0.5, 0.0), Vec3::new(TILE, HIGH - DOOR_HIGH, TILE - 0.02), ink);
    s.of(Surface::Grain);
    for side in [-1.0, 1.0] {
        put(s, Vec3::new(side * (TILE * 0.5 - 0.14), DOOR_HIGH * 0.5, 0.0), Vec3::new(0.28, DOOR_HIGH, TILE + 0.06), WOOD);
    }
    put(s, Vec3::new(0.0, DOOR_HIGH, 0.0), Vec3::new(TILE, 0.16, TILE + 0.08), WOOD);
}

/// A candelabra as tall as a man, without its flames.
fn stand(s: &mut Sculpt, at: Vec3) {
    s.of(Surface::Grime).rod(at, at + Vec3::Y * 0.05, 0.26, 0.2, IRON).rod(at + Vec3::Y * 0.05, at + Vec3::Y * 1.45, 0.03, 0.022, IRON).ball(at + Vec3::Y * 0.8, Vec3::new(0.05, 0.07, 0.05), IRON);
    for (x, y) in ARMS {
        let cup = at + Vec3::new(x, y - 0.2, 0.0);
        s.of(Surface::Grime).rod(at + Vec3::Y * 1.15, cup, 0.014, 0.014, IRON).rod(cup, cup + Vec3::Y * 0.03, 0.03, 0.055, IRON);
        s.plain().rod(cup + Vec3::Y * 0.03, cup + Vec3::Y * 0.165, 0.024, 0.022, Vec3::new(0.5, 0.45, 0.36));
    }
}

fn furniture(s: &mut Sculpt, stuff: Stuff, at: Vec3, rng: &mut Rng) {
    let yaw = rng.range(-0.25, 0.25);
    let place = Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw));
    let on = |x: f32, y: f32, z: f32| place.transform_point(Vec3::new(x, y, z));
    let put = |s: &mut Sculpt, p: Vec3, size: Vec3, ink: Vec3| { s.block_at(place * Transform::from_translation(p), size, ink); };
    match stuff {
        Stuff::Column => {
            s.of(Surface::Marble).block(at + Vec3::Y * 0.15, Vec3::new(0.72, 0.3, 0.72), PLASTER).rod(at + Vec3::Y * 0.3, at + Vec3::Y * 3.1, 0.27, 0.23, PLASTER * 1.2).rod(at + Vec3::Y * 3.05, at + Vec3::Y * 3.3, 0.23, 0.4, PLASTER);
            s.block(at + Vec3::Y * 3.4, Vec3::new(0.86, 0.2, 0.86), PLASTER);
        }
        Stuff::Table => {
            s.of(Surface::Grain).rod(on(0.0, 0.72, 0.0), on(0.0, 0.78, 0.0), 0.72, 0.72, WOOD * 1.2).rod(on(0.0, 0.0, 0.0), on(0.0, 0.72, 0.0), 0.09, 0.07, WOOD);
            for (_, out) in around(3) {
                s.rod(at + out * 0.42, at + Vec3::Y * 0.3, 0.035, 0.05, WOOD);
            }
            // Left in a hurry: a plate, a cup on its side.
            s.of(Surface::Enamel).rod(on(0.25, 0.78, 0.2), on(0.25, 0.795, 0.2), 0.08, 0.13, SHEET).rod(on(-0.2, 0.815, -0.1), on(-0.08, 0.815, -0.18), 0.03, 0.035, SHEET);
        }
        Stuff::Armchair => {
            // Under a sheet, all soft edges. It could be somebody.
            s.of(Surface::Fabric).ball(on(0.0, 0.32, 0.0), Vec3::new(0.52, 0.34, 0.5), SHEET).ball(on(0.0, 0.72, 0.27), Vec3::new(0.42, 0.56, 0.2), SHEET);
            for side in [-1.0, 1.0] {
                s.ball(on(side * 0.42, 0.42, -0.04), Vec3::new(0.14, 0.26, 0.42), SHEET * 0.95);
            }
            for (a, out) in around(9) {
                s.rod(on(out.x * 0.46, 0.4, out.z * 0.44), on(out.x * 0.55, 0.0, out.z * 0.53), 0.12, 0.15 + 0.03 * (a * 4.0).sin(), SHEET * 0.9);
            }
        }
        Stuff::Bookcase => {
            s.of(Surface::Grain);
            for side in [-1.0, 1.0] {
                put(s, Vec3::new(side * 0.62, 1.15, 0.0), Vec3::new(0.05, 2.3, 0.42), WOOD);
            }
            put(s, Vec3::new(0.0, 1.15, 0.0), Vec3::new(1.2, 2.3, 0.03), WOOD * 0.7);
            for i in 0..6 {
                put(s, Vec3::new(0.0, 0.05 + i as f32 * 0.44, 0.0), Vec3::new(1.29, 0.04, 0.44), WOOD);
            }
            s.of(Surface::Fabric);
            for row in 0..5 {
                for side in [-1.0, 1.0] {
                    let mut x = -0.57;
                    while x < 0.52 {
                        let (wide, tall) = (rng.range(0.03, 0.075), rng.range(0.24, 0.35));
                        let ink = [VELVET, Vec3::new(0.05, 0.1, 0.06), Vec3::new(0.05, 0.06, 0.12), WOOD, BRASS * 0.5][rng.below(5)];
                        if rng.chance(0.86) {
                            put(s, Vec3::new(x + wide * 0.5, 0.07 + row as f32 * 0.44 + tall * 0.5, side * 0.1), Vec3::new(wide * 0.93, tall, 0.17), ink);
                        }
                        x += wide;
                    }
                }
            }
        }
        Stuff::Clock => {
            s.of(Surface::Grain).block(at + Vec3::Y * 0.2, Vec3::new(0.56, 0.4, 0.4), WOOD).block(at + Vec3::Y * 1.0, Vec3::new(0.4, 1.3, 0.3), WOOD * 1.1).block(at + Vec3::Y * 1.95, Vec3::new(0.56, 0.6, 0.4), WOOD).block(at + Vec3::Y * 2.28, Vec3::new(0.66, 0.08, 0.48), WOOD);
            for side in [-1.0, 1.0] {
                // It stopped at ten past three.
                let z = side * 0.205;
                s.plain().rod(at + Vec3::new(0.0, 1.95, z * 0.9), at + Vec3::new(0.0, 1.95, z), 0.2, 0.2, SHEET);
                s.rod(at + Vec3::new(0.0, 1.95, z * 1.03), at + Vec3::new(side * 0.11, 1.95, z * 1.03), 0.009, 0.006, IRON).rod(at + Vec3::new(0.0, 1.95, z * 1.03), at + Vec3::new(side * 0.13, 2.04, z * 1.03), 0.007, 0.005, IRON);
                s.rod(at + Vec3::new(0.0, 0.75, z * 0.78), at + Vec3::new(0.0, 0.75, z * 0.82), 0.09, 0.09, BRASS);
            }
        }
        Stuff::Crib => {
            s.of(Surface::Grain);
            for side in [-1.0, 1.0] {
                put(s, Vec3::new(side * 0.52, 0.5, 0.0), Vec3::new(0.05, 1.0, 0.64), SHEET * 0.5);
                put(s, Vec3::new(0.0, 0.9, side * 0.3), Vec3::new(1.04, 0.05, 0.05), SHEET * 0.5);
                for i in 0..8 {
                    // One bar is broken out.
                    if side < 0.0 && (3..5).contains(&i) {
                        continue;
                    }
                    let x = i as f32 * 0.13 - 0.455;
                    s.rod(on(x, 0.35, side * 0.3), on(x, 0.9, side * 0.3), 0.012, 0.012, SHEET * 0.5);
                }
            }
            put(s, Vec3::new(0.0, 0.34, 0.0), Vec3::new(1.0, 0.05, 0.6), WOOD);
            s.of(Surface::Fabric).ball(on(0.12, 0.4, 0.03), Vec3::new(0.38, 0.09, 0.26), SHEET * 0.8);
        }
    }
    s.plain();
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
    // The small ones, looking toward -Z. Hardly more than a hole in the light.
    easel.shape("small body", make(&|s| {
        s.ball(Vec3::new(0.0, 0.50, 0.03), Vec3::new(0.115, 0.2, 0.1), SKIN).ball(Vec3::new(0.0, 0.36, 0.02), Vec3::new(0.13, 0.12, 0.11), SKIN);
        for side in [-1.0, 1.0] {
            s.ball(Vec3::new(side * 0.11, 0.62, 0.0), Vec3::new(0.05, 0.045, 0.05), SKIN);
        }
        s.rod(Vec3::new(0.0, 0.62, 0.0), Vec3::new(0.0, 0.74, -0.04), 0.035, 0.03, SKIN);
    }));
    easel.shape("small head", make(&|s| {
        s.ball(Vec3::new(0.0, 0.1, 0.0), Vec3::new(0.135, 0.15, 0.135), SKIN).ball(Vec3::new(0.0, 0.0, -0.03), Vec3::new(0.08, 0.07, 0.09), SKIN);
        // A few hairs.
        for (a, out) in around(7) {
            s.rod(out * 0.06 + Vec3::Y * 0.23, out * 0.13 + Vec3::new(0.0, 0.28 + 0.03 * (a * 3.0).sin(), 0.02), 0.006, 0.002, SKIN);
        }
    }));
    // From the shoulder down: too long, and with fingers.
    easel.shape("small arm", make(&|s| {
        s.rod(Vec3::ZERO, Vec3::new(0.0, -0.27, 0.03), 0.026, 0.02, SKIN).rod(Vec3::new(0.0, -0.27, 0.03), Vec3::new(0.0, -0.52, -0.05), 0.02, 0.016, SKIN);
        for i in -1..=1 {
            s.rod(Vec3::new(i as f32 * 0.014, -0.52, -0.05), Vec3::new(i as f32 * 0.035, -0.63, -0.08), 0.009, 0.003, SKIN);
        }
    }));
    easel.shape("small leg", make(&|s| {
        s.rod(Vec3::ZERO, Vec3::new(0.0, -0.16, -0.03), 0.035, 0.025, SKIN).rod(Vec3::new(0.0, -0.16, -0.03), Vec3::new(0.0, -0.31, 0.02), 0.025, 0.02, SKIN).ball(Vec3::new(0.0, -0.31, -0.03), Vec3::new(0.03, 0.02, 0.07), SKIN);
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
    storm::draw(&s.storm, &r.place, easel, &mut sparks, s.time, 0.15 + 0.85 * settings.get("flash"));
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
        let small = Small::standing(place.gate + Vec2::new(-3.4, -2.2), 0.35);
        one(easel, &small, 0, 1.0, None);
    }
}

/// How long one looks into its face.
const LUNGE_SECONDS: f32 = 0.9;

/// Where one is that has caught somebody: up from the floor and into the face.
fn lunge(r: &Round, i: usize, eye: Transform) -> Option<Transform> {
    const SECONDS: f32 = 0.35;
    let since = r.me.fallen.filter(|(fall, since)| *fall == Fall::Caught(i) && *since < LUNGE_SECONDS)?.1;
    let k = 1.0 - (1.0 - (since / SECONDS).min(1.0)).powi(3);
    // (Its head hangs forward: closer than this and the eyes are behind one's own.)
    let far = 1.4 - 0.72 * k;
    Some(eye * Transform::from_xyz((since * 47.0).sin() * 0.012, -0.84 + 0.05 * (since * 39.0).sin(), -far).with_rotation(Quat::from_rotation_y(PI)))
}

/// One of the small ones. `held` puts it somewhere else than where it walks.
fn one(easel: &mut Easel, small: &Small, which: usize, time: f32, held: Option<Transform>) {
    let hunts = small.hunts() || held.is_some();
    let stride = small.walked * 5.2;
    // It stoops when it runs, and is never quite still.
    let stoop = if hunts { -0.34 } else { -0.1 };
    let hop = (stride.sin().abs()) * 0.03;
    let at = held.unwrap_or(Transform::from_translation(v3(small.at, hop)).with_rotation(Quat::from_rotation_y(small.yaw)));
    let trunk = at * Transform::from_xyz(0.0, 0.3, 0.0).with_rotation(Quat::from_euler(EulerRot::XYZ, stoop, 0.0, (stride * 0.5).sin() * 0.08)) * Transform::from_xyz(0.0, -0.3, 0.0);
    easel.put("small body", trunk, Paint::Own);
    // Its head hangs to one side and jerks upright now and then.
    let mood = time * 0.7 + which as f32 * 2.1;
    let jerk = if mood.fract() < 0.06 { 0.5 } else { 0.0 };
    let head = trunk * Transform::from_xyz(0.0, 0.76, -0.05).with_rotation(Quat::from_euler(EulerRot::XYZ, -stoop, (time * 0.9 + which as f32).sin() * if hunts { 0.05 } else { 0.5 }, 0.28 * (mood * 0.6).sin() + jerk)).with_scale(Vec3::splat(1.0 + 0.1 * (which % 3) as f32));
    easel.put("small head", head, Paint::Own);
    let reach = if hunts { 0.9 } else { 0.0 };
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        let swing = (stride + i as f32 * PI).sin();
        easel.put("small arm", trunk * Transform::from_xyz(side * 0.14, 0.62, 0.0).with_rotation(Quat::from_euler(EulerRot::XYZ, reach + swing * 0.35 - stoop, 0.0, side * 0.12)), Paint::Own);
        easel.put("small leg", at * Transform::from_xyz(side * 0.06, 0.32, 0.0).with_rotation(Quat::from_rotation_x(-swing * 0.7)), Paint::Own);
        // The eyes. They blink, and are wide open when they have seen somebody.
        let blink = (time * 0.31 + which as f32 * 0.37).fract() < 0.03 && held.is_none();
        let size = if blink { Vec3::new(0.026, 0.002, 0.01) } else if hunts { Vec3::new(0.031, 0.034, 0.012) } else { Vec3::new(0.024, 0.02, 0.01) };
        easel.put_light("ball", head * Transform::from_xyz(side * 0.052, 0.085, -0.127).with_scale(size), Paint::Light(EYE * if hunts { 4.6 } else { 2.4 }));
    }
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
            News::Kindled { which, .. } => {
                let at = v3(r.place.stands[*which as usize], 1.65);
                sparks.flash(at, FIRE * 1.5, 0.7, 0.35);
                sparks.spray(at, Vec3::Y, FIRE * 3.0, 16, 1.6, 0.6);
                hud.flash(FIRE, 0.15);
            }
            News::Taken { which, .. } => sparks.burst(v3(r.place.flasks[*which as usize], 0.3), FIRE * 2.0, 8, 1.2),
            News::Gate => s.shake = 0.8,
            _ => {}
        }
    }
    for fx in r.fx.iter().filter(|_| !paused) {
        match fx {
            Fx::Out => sparks.puff(v3(d.at + d.ahead() * 0.6, EYES - 0.4), Vec3::splat(0.05), 6, 0.12),
            Fx::Fell(Fall::Caught(_)) => s.shake = 3.0,
            _ => {}
        }
    }
}

/// The player's own eyes, and the lantern in hand.
fn look(s: &mut Scene, r: &Round, easel: &mut Easel, settings: &Settings, dt: f32) {
    let d = &r.me;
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
    let hand = easel.eye * Transform::from_translation(hang).with_rotation(Quat::from_euler(EulerRot::XYZ, -d.pitch * 0.7 + stride.sin() * 0.03 * s.going, 0.0, (stride * 0.5).sin() * 0.05 * s.going)).with_scale(Vec3::splat(0.72));
    if !d.down() {
        easel.put_light("lantern", hand, Paint::Own);
    }
    if d.hooded {
        easel.put_light("hood", hand, Paint::Own);
    }
    if !d.burning() {
        // Without a flame the eyes get used to the dark: just enough to grope along a wall.
        const NIGHT_EYES: f32 = 45.0;
        easel.lamp(easel.eye.translation, COLD, NIGHT_EYES * (1.0 - s.glow), 6.0);
    }
    if power > 0.01 {
        let flame = hand.transform_point(Vec3::Y * -0.24);
        easel.put_light("ball", Transform::from_translation(flame).with_scale(Vec3::new(0.012, 0.034, 0.012) * (0.6 + 0.4 * power)), Paint::Light(LANTERN * (1.0 + 5.0 * power)));
        // One light that throws shadows ahead, and a small one for what is close around.
        let ahead = easel.eye.forward();
        easel.spot(flame, flame + *ahead * 5.0 - Vec3::Y * 0.4, LANTERN, 3000.0 * power * near_wall(r), 22.0, 1.15);
        easel.lamp(flame + Vec3::Y * 0.1, LANTERN, 90.0 * power, 5.0);
    }
}

/// Right before a wall or a friend the lantern would blind: eyes get used to it. 0..1.
fn near_wall(r: &Round) -> f32 {
    const FULL_METRES: f32 = 5.0;
    const LEAST: f32 = 0.07;
    let far = (1..=10).map(|i| i as f32 * 0.1 * FULL_METRES).find(|far| !r.place.sees(r.me.at, r.me.at + r.me.ahead() * *far)).unwrap_or(FULL_METRES);
    let ahead = r.me.ahead();
    let friend = r.others.iter().map(|(_, p)| p.at - r.me.at).filter(|off| off.normalize_or_zero().dot(ahead) > 0.6).map(|off| off.length()).fold(FULL_METRES, f32::min);
    let far = far.min(friend);
    (far / FULL_METRES).powf(1.3).max(LEAST)
}

/// Candles, flasks and the front door.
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
    for (i, p) in place.stands.iter().enumerate().take(stands) {
        let at = v3(*p, 0.0);
        if playing && !d.takes_flame(i) {
            continue;
        }
        if !lit(i) {
            let breath = 0.6 + 0.4 * (s.time * 1.3 + i as f32).sin();
            for (x, y) in ARMS {
                easel.put_light("gem", Transform::from_translation(at + Vec3::new(x, y - 0.02, 0.0)).with_scale(Vec3::splat(0.014)), Paint::Light(COLD * (0.7 + breath)));
            }
            easel.lamp(at + Vec3::Y * 1.75, COLD, 60.0 * breath, 5.0);
            continue;
        }
        easel.lamp(at + Vec3::new(0.03 * (s.time * 7.0).sin(), 1.95, 0.03 * (s.time * 8.3).cos()), FIRE.lerp(LANTERN, 0.5), 1500.0 * flicker(s.time, i as f32 + 1.0), 10.0);
        for (k, (x, y)) in ARMS.into_iter().enumerate() {
            let f = flicker(s.time * 1.3, (i * 5 + k) as f32);
            let lean = Vec3::new((s.time * 3.0 + k as f32).sin() * 0.006, 0.03, 0.0);
            easel.put_light("ball", Transform::from_translation(at + Vec3::new(x, y, 0.0) + lean).with_scale(Vec3::new(0.013, 0.04 * f, 0.013)), Paint::Light(LANTERN * 5.0 * f));
        }
        if at.distance(easel.eye.translation) < SPARKS_REACH {
            for _ in 0..new as usize {
                let (x, y) = ARMS[sparks.rng.below(ARMS.len())];
                let ember = Spark { at: at + Vec3::new(x, y + 0.05, 0.0), vel: Vec3::new(sparks.rng.range(-0.1, 0.1), sparks.rng.range(0.3, 0.7), sparks.rng.range(-0.1, 0.1)), color: FIRE * 2.0, size: 0.01, life: sparks.rng.range(0.5, 1.1), fall: -0.2, ..default() };
                sparks.add(ember);
            }
        }
    }
    for (i, p) in place.flasks.iter().enumerate().filter(|(i, _)| !playing || !d.taken[*i]) {
        easel.put("flask", Transform::from_translation(v3(*p, 0.0)), Paint::Own);
        easel.lamp(v3(*p, 0.35), FIRE, 22.0 + 5.0 * (s.time * 2.0 + i as f32).sin(), 3.0);
    }
    // The front door, and over it one light for each candelabra.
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
