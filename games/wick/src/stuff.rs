//! Furniture. Most of it is as it was left, and that is the worst of it.

use crate::{
    place::{Stuff, TILE},
    scene::{BRASS, HIGH, IRON, PLASTER, SHEET, VELVET, WOOD},
};
use oz_arcade::{
    easel::{Surface, around},
    prelude::*,
};
use oz_core::rng::Rng;

/// `place`: on the floor, with the wall behind it toward -Z.
pub fn furniture(s: &mut Sculpt, stuff: Stuff, place: Transform, rng: &mut Rng) {
    // What was pushed about stands a little askew; what is heavy does not.
    let askew = if matches!(stuff, Stuff::Table | Stuff::Armchair | Stuff::Crib | Stuff::RockingHorse | Stuff::Mannequin) { rng.range(-0.5, 0.5) } else { 0.0 };
    let place = place * Transform::from_rotation(Quat::from_rotation_y(askew));
    let at = place.translation;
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
            // Its back to the wall. (See `Place::foot`.)
            let tall = place * Transform::from_xyz(0.0, 0.0, 0.26 - TILE * 0.5);
            s.of(Surface::Grain).block_at(tall * Transform::from_translation(Vec3::Y * 0.2), Vec3::new(0.56, 0.4, 0.4), WOOD).block_at(tall * Transform::from_translation(Vec3::Y * 1.0), Vec3::new(0.4, 1.3, 0.3), WOOD * 1.1).block_at(tall * Transform::from_translation(Vec3::Y * 1.95), Vec3::new(0.56, 0.6, 0.4), WOOD).block_at(tall * Transform::from_translation(Vec3::Y * 2.28), Vec3::new(0.66, 0.08, 0.48), WOOD);
            for side in [-1.0, 1.0] {
                // It stopped at ten past three.
                let z = side * 0.205;
                s.plain().rod(tall.transform_point(Vec3::new(0.0, 1.95, z * 0.9)), tall.transform_point(Vec3::new(0.0, 1.95, z)), 0.2, 0.2, SHEET);
                s.rod(tall.transform_point(Vec3::new(0.0, 1.95, z * 1.03)), tall.transform_point(Vec3::new(side * 0.11, 1.95, z * 1.03)), 0.009, 0.006, IRON).rod(tall.transform_point(Vec3::new(0.0, 1.95, z * 1.03)), tall.transform_point(Vec3::new(side * 0.13, 2.04, z * 1.03)), 0.007, 0.005, IRON);
                s.rod(tall.transform_point(Vec3::new(0.0, 0.75, z * 0.78)), tall.transform_point(Vec3::new(0.0, 0.75, z * 0.82)), 0.09, 0.09, BRASS);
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
        Stuff::LongTable => {
            // Tiles of it stand side by side. Everything is still laid for dinner.
            s.of(Surface::Fabric).block(at + Vec3::Y * 0.74, Vec3::new(TILE, 0.05, 1.15), SHEET * 0.7);
            for z in [-0.58, 0.58] {
                s.block(at + Vec3::new(0.0, 0.6, z), Vec3::new(TILE, 0.28, 0.02), SHEET * 0.62);
            }
            s.of(Surface::Grain).rod(at, at + Vec3::Y * 0.7, 0.12, 0.09, WOOD);
            for side in [-1.0, 1.0] {
                for x in [-0.6, 0.6] {
                    let seat = at + Vec3::new(x + rng.range(-0.05, 0.05), 0.0, side * rng.range(0.72, 0.82));
                    s.of(Surface::Grain).block(seat + Vec3::Y * 0.45, Vec3::new(0.42, 0.05, 0.36), WOOD).block(seat + Vec3::new(0.0, 0.85, side * 0.17), Vec3::new(0.40, 0.75, 0.04), WOOD);
                    for (a, b) in [(-0.17, -0.14), (0.17, -0.14), (-0.17, 0.14), (0.17, 0.14)] {
                        s.rod(seat + Vec3::new(a, 0.0, b), seat + Vec3::new(a, 0.45, b), 0.02, 0.02, WOOD);
                    }
                    let plate = at + Vec3::new(x, 0.765, side * 0.36);
                    s.of(Surface::Enamel).rod(plate, plate + Vec3::Y * 0.014, 0.08, 0.13, SHEET);
                    // It has long been bad.
                    s.of(Surface::Grime).ball(plate + Vec3::Y * 0.03, Vec3::new(0.06, 0.03, 0.05), Vec3::new(0.05, 0.02, 0.012));
                }
            }
        }
        Stuff::Bed => {
            s.of(Surface::Grain);
            put(s, Vec3::new(0.0, 0.75, -1.05), Vec3::new(1.5, 1.5, 0.08), WOOD);
            put(s, Vec3::new(0.0, 0.3, -0.1), Vec3::new(1.45, 0.25, 1.9), WOOD);
            for (x, z) in [(-0.7, -1.02), (0.7, -1.02), (-0.7, 0.85), (0.7, 0.85)] {
                s.rod(on(x, 0.0, z), on(x, 2.25, z), 0.05, 0.035, WOOD).ball(on(x, 2.28, z), Vec3::splat(0.06), WOOD);
            }
            s.of(Surface::Fabric);
            put(s, Vec3::new(0.0, 2.2, -0.08), Vec3::new(1.5, 0.05, 1.95), VELVET * 0.6);
            put(s, Vec3::new(0.0, 0.5, -0.1), Vec3::new(1.36, 0.2, 1.84), SHEET);
            for side in [-1.0, 1.0] {
                s.ball(on(side * 0.33, 0.66, -0.78), Vec3::new(0.28, 0.1, 0.18), SHEET * 1.1);
                for i in 0..4 {
                    s.rod(on(side * 0.74, 0.4, -0.95 + i as f32 * 0.09), on(side * 0.72, 2.2, -0.95 + i as f32 * 0.09), 0.05, 0.03, VELVET * 0.6);
                }
            }
            // The blanket is not flat. Somebody small, or a few of them.
            s.ball(on(0.12, 0.6, 0.1), Vec3::new(0.24, 0.17, 0.42), VELVET).ball(on(0.16, 0.63, -0.42), Vec3::new(0.14, 0.13, 0.14), VELVET).ball(on(-0.35, 0.58, 0.3), Vec3::new(0.17, 0.12, 0.3), VELVET);
        }
        Stuff::Fireplace => {
            s.of(Surface::Marble);
            for side in [-1.0, 1.0] {
                put(s, Vec3::new(side * 0.72, 0.6, -0.95), Vec3::new(0.32, 1.2, 0.5), PLASTER);
            }
            put(s, Vec3::new(0.0, 1.27, -0.92), Vec3::new(1.95, 0.14, 0.62), PLASTER * 1.2);
            put(s, Vec3::new(0.0, 1.05, -0.95), Vec3::new(1.2, 0.3, 0.46), PLASTER);
            s.of(Surface::Brick);
            put(s, Vec3::new(0.0, 0.5, -1.14), Vec3::new(1.2, 1.0, 0.06), IRON);
            put(s, Vec3::new(0.0, 2.4, -1.02), Vec3::new(1.5, 2.2, 0.32), PLASTER * 0.6);
            s.of(Surface::Grime);
            put(s, Vec3::new(0.0, 0.03, -0.7), Vec3::new(1.8, 0.06, 0.95), IRON);
            // Ashes, and what did not burn.
            s.ball(on(0.0, 0.08, -0.95), Vec3::new(0.42, 0.09, 0.16), Vec3::splat(0.05)).rod(on(-0.2, 0.16, -0.95), on(0.24, 0.2, -0.9), 0.025, 0.02, SHEET * 0.6).ball(on(0.26, 0.2, -0.9), Vec3::new(0.04, 0.035, 0.04), SHEET * 0.6);
            for (x, tall) in [(-0.6, 0.2), (0.62, 0.13)] {
                s.plain().rod(on(x, 1.34, -0.9), on(x, 1.34 + tall, -0.9), 0.025, 0.022, SHEET * 1.2);
            }
        }
        Stuff::Piano => {
            s.of(Surface::Grain);
            put(s, Vec3::new(0.0, 0.62, -0.88), Vec3::new(1.5, 1.24, 0.42), Vec3::splat(0.014));
            put(s, Vec3::new(0.0, 0.7, -0.55), Vec3::new(1.5, 0.12, 0.32), Vec3::splat(0.014));
            for side in [-1.0, 1.0] {
                put(s, Vec3::new(side * 0.68, 0.33, -0.44), Vec3::new(0.09, 0.66, 0.09), Vec3::splat(0.014));
            }
            put(s, Vec3::new(0.05, 0.46, 0.1), Vec3::new(0.8, 0.07, 0.34), VELVET);
            for (x, z) in [(-0.3, 0.0), (0.4, 0.0), (-0.3, 0.22), (0.4, 0.22)] {
                s.rod(on(x, 0.0, z), on(x, 0.45, z), 0.025, 0.025, WOOD);
            }
            s.of(Surface::Enamel);
            for i in 0..34 {
                // Like teeth: some are missing.
                if rng.chance(0.88) {
                    put(s, Vec3::new(-0.68 + i as f32 * 0.041, 0.77, -0.52), Vec3::new(0.036, 0.025, 0.2), SHEET);
                }
                if [1, 2, 4, 5, 6].contains(&(i % 7)) {
                    put(s, Vec3::new(-0.70 + i as f32 * 0.041, 0.79, -0.56), Vec3::new(0.018, 0.03, 0.12), Vec3::splat(0.01));
                }
            }
        }
        Stuff::Bathtub => {
            let enamel = Vec3::new(0.42, 0.42, 0.38);
            s.of(Surface::Enamel);
            put(s, Vec3::new(0.0, 0.26, -0.1), Vec3::new(0.72, 0.06, 1.6), enamel);
            for side in [-1.0, 1.0] {
                put(s, Vec3::new(side * 0.38, 0.46, -0.1), Vec3::new(0.06, 0.42, 1.66), enamel);
                put(s, Vec3::new(0.0, 0.46, -0.1 + side * 0.82), Vec3::new(0.78, 0.42, 0.06), enamel);
                s.rod(on(side * 0.4, 0.68, -0.95), on(side * 0.4, 0.68, 0.75), 0.04, 0.04, enamel).rod(on(-0.4, 0.68, -0.1 + side * 0.85), on(0.4, 0.68, -0.1 + side * 0.85), 0.04, 0.04, enamel);
                for z in [-0.8, 0.6] {
                    s.ball(on(side * 0.32, 0.1, z), Vec3::new(0.06, 0.12, 0.08), BRASS);
                }
            }
            // It is full to the brim, and not with water. There is hair in it.
            s.wet(Surface::Plain);
            put(s, Vec3::new(0.0, 0.58, -0.1), Vec3::new(0.72, 0.02, 1.6), Vec3::new(0.035, 0.004, 0.003));
            s.plain().rod(on(0.0, 0.62, -1.02), on(0.0, 0.95, -1.02), 0.025, 0.025, BRASS).rod(on(0.0, 0.95, -1.02), on(0.0, 0.88, -0.82), 0.022, 0.02, BRASS);
            for i in 0..14 {
                let a = i as f32 * 0.45;
                s.rod(on(0.05, 0.594, 0.2), on(0.05 + a.cos() * 0.26, 0.594, 0.2 + a.sin() * 0.3), 0.005, 0.001, Vec3::splat(0.004));
            }
        }
        Stuff::Stove => {
            s.of(Surface::Corroded);
            put(s, Vec3::new(0.0, 0.48, -0.75), Vec3::new(1.3, 0.8, 0.75), IRON * 1.3);
            s.of(Surface::Grime);
            put(s, Vec3::new(0.0, 0.9, -0.75), Vec3::new(1.4, 0.05, 0.84), IRON);
            put(s, Vec3::new(-0.3, 0.5, -0.36), Vec3::new(0.52, 0.42, 0.04), IRON * 0.6);
            put(s, Vec3::new(0.33, 0.5, -0.36), Vec3::new(0.46, 0.42, 0.04), IRON * 0.6);
            s.rod(on(-0.45, 0.92, -1.0), on(-0.45, HIGH, -1.0), 0.09, 0.09, IRON);
            s.plain().rod(on(-0.5, 0.68, -0.32), on(-0.1, 0.68, -0.32), 0.012, 0.012, BRASS);
            // A pot, and something that looks over its rim.
            s.of(Surface::Corroded).rod(on(0.3, 0.93, -0.72), on(0.3, 1.17, -0.72), 0.17, 0.19, IRON * 2.0);
            s.plain().rod(on(0.3, 1.16, -0.72), on(0.3, 1.172, -0.72), 0.17, 0.17, Vec3::new(0.03, 0.008, 0.005));
            for i in 0..4 {
                s.rod(on(0.36 + i as f32 * 0.025, 1.15, -0.55), on(0.37 + i as f32 * 0.03, 1.2, -0.53), 0.01, 0.009, SHEET * 0.5);
            }
            // Knives' places on the wall, all of them empty; and hooks.
            for i in 0..5 {
                let x = -0.1 + i as f32 * 0.18;
                s.rod(on(x, 1.85, -1.17), on(x, 1.85, -1.06), 0.008, 0.008, IRON * 2.0).rod(on(x, 1.85, -1.06), on(x, 1.92, -1.05), 0.008, 0.003, IRON * 2.0);
            }
        }
        Stuff::Mirror => {
            s.of(Surface::Grain);
            put(s, Vec3::new(0.0, 0.74, -0.9), Vec3::new(1.1, 0.08, 0.5), WOOD * 1.2);
            for (x, z) in [(-0.5, -1.1), (0.5, -1.1), (-0.5, -0.7), (0.5, -0.7)] {
                s.rod(on(x, 0.0, z), on(x, 0.72, z), 0.025, 0.035, WOOD);
            }
            put(s, Vec3::new(0.0, 1.5, -1.12), Vec3::new(0.86, 1.2, 0.05), BRASS * 0.7);
            // Blind, and broken from the inside.
            s.wet(Surface::Plain);
            put(s, Vec3::new(0.0, 1.5, -1.1), Vec3::new(0.74, 1.08, 0.04), Vec3::new(0.05, 0.06, 0.065));
            s.plain();
            for i in 0..9 {
                let a = i as f32 * 0.72 + 0.3;
                let long = rng.range(0.16, 0.34);
                s.rod(on(0.06, 1.58, -1.078), on(0.06 + a.cos() * long, 1.58 + a.sin() * long * 1.3, -1.078), 0.004, 0.001, SHEET);
            }
            s.of(Surface::Enamel).rod(on(-0.35, 0.78, -0.85), on(-0.35, 0.9, -0.85), 0.03, 0.02, SHEET).ball(on(0.3, 0.83, -0.85), Vec3::new(0.05, 0.05, 0.05), SHEET);
        }
        Stuff::RockingHorse => {
            let paint = SHEET * 0.7;
            s.of(Surface::Chipped);
            for side in [-1.0, 1.0] {
                for i in 0..8 {
                    let a = |i: i32| (i as f32 / 8.0 - 0.5) * 1.5;
                    let p = |t: f32| on(side * 0.17, 0.75 - 0.72 * t.cos(), t.sin() * 0.85);
                    s.rod(p(a(i)), p(a(i + 1)), 0.022, 0.022, VELVET);
                }
                for z in [-0.28, 0.3] {
                    s.rod(on(side * 0.16, 0.1, z * 1.35), on(side * 0.1, 0.5, z), 0.028, 0.04, paint);
                }
            }
            s.ball(on(0.0, 0.58, 0.0), Vec3::new(0.14, 0.15, 0.36), paint).rod(on(0.0, 0.62, -0.26), on(0.0, 0.95, -0.42), 0.1, 0.065, paint).ball(on(0.0, 0.95, -0.52), Vec3::new(0.06, 0.075, 0.16), paint);
            s.plain();
            for side in [-1.0, 1.0] {
                s.ball(on(side * 0.055, 0.98, -0.52), Vec3::new(0.012, 0.02, 0.02), Vec3::splat(0.003)).rod(on(side * 0.03, 1.02, -0.44), on(side * 0.045, 1.1, -0.43), 0.02, 0.004, paint);
            }
            for i in 0..9 {
                let k = i as f32 / 8.0;
                s.rod(on(0.0, 0.68 + 0.36 * k, -0.20 - 0.17 * k), on(0.04, 0.6 + 0.3 * k, -0.08 - 0.15 * k), 0.012, 0.003, Vec3::splat(0.01));
            }
        }
        Stuff::Statue => {
            // An angel that covers its face. It is not clear from what.
            let stone = PLASTER * 0.8;
            s.of(Surface::Stone).block_at(place * Transform::from_xyz(0.0, 0.25, 0.0), Vec3::new(0.62, 0.5, 0.62), stone * 0.7);
            s.rod(on(0.0, 0.5, 0.0), on(0.0, 1.35, 0.0), 0.25, 0.13, stone).rod(on(0.0, 1.35, 0.0), on(0.0, 1.72, 0.0), 0.13, 0.19, stone).ball(on(0.0, 1.98, -0.04), Vec3::new(0.095, 0.125, 0.105), stone).ball(on(0.0, 2.02, 0.02), Vec3::new(0.11, 0.12, 0.10), stone * 0.9);
            for side in [-1.0, 1.0] {
                s.rod(on(side * 0.19, 1.68, 0.0), on(side * 0.24, 1.48, -0.20), 0.05, 0.042, stone).rod(on(side * 0.24, 1.48, -0.20), on(side * 0.045, 1.95, -0.15), 0.042, 0.03, stone).ball(on(side * 0.04, 1.99, -0.145), Vec3::new(0.035, 0.055, 0.02), stone);
                for i in 0..6 {
                    let k = i as f32;
                    s.rod(on(side * 0.08, 1.62, 0.13), on(side * (0.30 + 0.05 * k), 2.15 - 0.22 * k, 0.24), 0.03, 0.045, stone * (1.0 - 0.05 * k));
                }
            }
            for (a, out) in around(9) {
                s.rod(at + out * 0.25 + Vec3::Y * 0.5, at + out * (0.13 + 0.02 * (a * 3.0).sin()) + Vec3::Y * 1.3, 0.035, 0.02, stone * 0.92);
            }
        }
        Stuff::Pew => {
            s.of(Surface::Grain);
            for z in [-0.6, 0.35] {
                put(s, Vec3::new(0.0, 0.46, z), Vec3::new(TILE - 0.1, 0.05, 0.38), WOOD);
                put(s, Vec3::new(0.0, 0.72, z + 0.2), Vec3::new(TILE - 0.1, 0.56, 0.04), WOOD * 0.9);
                for side in [-1.0, 1.0] {
                    put(s, Vec3::new(side * (TILE * 0.5 - 0.06), 0.5, z + 0.02), Vec3::new(0.06, 1.0, 0.44), WOOD * 1.1);
                }
            }
        }
        Stuff::Barrel => {
            for (x, z) in [(-0.05, -0.2), (0.12, 0.42)] {
                let foot = on(x, 0.0, z);
                let k = if z < 0.0 { 1.0 } else { 0.72 };
                s.of(Surface::Grain).rod(foot, foot + Vec3::Y * 0.47 * k, 0.27 * k, 0.34 * k, WOOD).rod(foot + Vec3::Y * 0.47 * k, foot + Vec3::Y * 0.94 * k, 0.34 * k, 0.27 * k, WOOD);
                s.of(Surface::Corroded);
                for y in [0.12, 0.32, 0.62, 0.82] {
                    s.ring(foot + Vec3::Y * y * k, Vec3::Y, (0.35 - (y - 0.47f32).abs() * 0.15) * k, 0.012, IRON * 2.0);
                }
            }
        }
        Stuff::Crates => {
            for (x, y, z, size, turn) in [(-0.32, 0.31, 0.0, 0.62, 0.1), (0.36, 0.26, 0.1, 0.52, -0.3), (-0.22, 0.85, 0.02, 0.44, 0.5)] {
                let crate_ = place * Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_y(turn));
                s.of(Surface::Planks).block_at(crate_, Vec3::splat(size), WOOD * 1.1);
                s.of(Surface::Grain);
                for (a, b) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                    let half = size * 0.5;
                    s.block_at(crate_ * Transform::from_xyz(a * half, 0.0, b * half), Vec3::new(0.06, size + 0.03, 0.06), WOOD * 0.8);
                    s.block_at(crate_ * Transform::from_xyz(0.0, a * half, b * half), Vec3::new(size + 0.03, 0.06, 0.06), WOOD * 0.8);
                }
            }
        }
        Stuff::Mannequin => {
            // Made for dresses. From the corner of an eye it is a woman without a head.
            s.of(Surface::Grain).rod(at, at + Vec3::Y * 0.9, 0.025, 0.025, WOOD);
            for (_, out) in around(3) {
                s.rod(at + out * 0.26, at + Vec3::Y * 0.16, 0.02, 0.025, WOOD);
            }
            let cloth = Vec3::new(0.26, 0.22, 0.17);
            s.of(Surface::Fabric).rod(at + Vec3::Y * 0.55, at + Vec3::Y * 1.05, 0.33, 0.13, cloth * 0.6).rod(at + Vec3::Y * 1.05, at + Vec3::Y * 1.32, 0.12, 0.165, cloth).ball(on(0.0, 1.34, 0.0), Vec3::new(0.18, 0.13, 0.12), cloth).rod(at + Vec3::Y * 1.42, at + Vec3::Y * 1.54, 0.055, 0.05, cloth);
            s.plain().ball(at + Vec3::Y * 1.55, Vec3::new(0.05, 0.02, 0.05), WOOD);
            // Pins, all where the heart is.
            for _ in 0..12 {
                let p = Vec3::new(-0.06 + rng.range(-0.04, 0.04), 1.32 + rng.range(-0.05, 0.05), -0.11);
                s.rod(on(p.x, p.y, p.z), on(p.x * 1.2, p.y + 0.01, p.z - 0.05), 0.002, 0.002, SHEET);
            }
        }
    }
    s.plain();
}
