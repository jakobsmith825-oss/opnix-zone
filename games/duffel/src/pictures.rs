//! What guns and parts look like in the stash: stouter than in the city, so that one tells them apart at the
//! size of a thumb. They point to +X, and a band on each has the color of its rarity.

use crate::items::{Arm, Class, GUNS, Part, Rarity, gun};
use oz_arcade::{prelude::*, snap::snap, tiles::LARGE};
use oz_core::texture::Surface;

const BLACK: Vec3 = Vec3::new(0.055, 0.058, 0.068);
const IRON: Vec3 = Vec3::new(0.14, 0.15, 0.17);
const STEEL: Vec3 = Vec3::new(0.38, 0.40, 0.43);
const WOOD: Vec3 = Vec3::new(0.36, 0.15, 0.045);
const OLIVE: Vec3 = Vec3::new(0.15, 0.18, 0.07);
const SAND: Vec3 = Vec3::new(0.42, 0.30, 0.15);
const BRASS: Vec3 = Vec3::new(0.70, 0.45, 0.10);
const RED: Vec3 = Vec3::new(0.55, 0.06, 0.03);

/// Puts a gun together, lying on its side: X is forward, Y up, Z its thickness.
struct Smith<'a> {
    s: &'a mut Sculpt,
    band: Vec3,
}

impl Smith<'_> {
    /// From here to there, this thick.
    fn slab(&mut self, x: (f32, f32), y: (f32, f32), thick: f32, color: Vec3) -> &mut Self {
        self.s.metal(Surface::Plain).block(Vec3::new((x.0 + x.1) * 0.5, (y.0 + y.1) * 0.5, 0.0), Vec3::new(x.1 - x.0, y.1 - y.0, thick), color);
        self
    }
    /// The same, leaning by so much around its own middle. Grips and magazines do.
    fn leans(&mut self, at: (f32, f32), size: (f32, f32), thick: f32, by: f32, color: Vec3) -> &mut Self {
        self.s.metal(Surface::Plain).block_at(Transform::from_xyz(at.0, at.1, 0.0).with_rotation(Quat::from_rotation_z(by)), Vec3::new(size.0, size.1, thick), color);
        self
    }
    fn barrel(&mut self, x: (f32, f32), y: f32, thick: f32, color: Vec3) -> &mut Self {
        self.cone(x, y, (thick, thick), color)
    }
    fn cone(&mut self, x: (f32, f32), y: f32, thick: (f32, f32), color: Vec3) -> &mut Self {
        self.s.metal(Surface::Plain).rod(Vec3::new(x.0, y, 0.0), Vec3::new(x.1, y, 0.0), thick.0, thick.1, color);
        self
    }
    /// The color of its rarity, all around.
    fn band(&mut self, x: (f32, f32), y: (f32, f32), thick: f32) -> &mut Self {
        let color = self.band;
        self.s.plain().block(Vec3::new((x.0 + x.1) * 0.5, (y.0 + y.1) * 0.5, 0.0), Vec3::new(x.1 - x.0, y.1 - y.0, thick), color);
        self
    }
    /// The bow around the trigger, and the trigger.
    fn trigger(&mut self, x: f32, y: f32) -> &mut Self {
        self.slab((x - 0.09, x + 0.09), (y - 0.115, y - 0.09), 0.05, IRON).slab((x + 0.07, x + 0.09), (y - 0.10, y), 0.05, IRON).leans((x, y - 0.045), (0.022, 0.08), 0.03, 0.25, STEEL)
    }
    /// Notches across something, to hold on to.
    fn ribs(&mut self, x: (f32, f32), many: usize, y: (f32, f32), thick: f32, color: Vec3) -> &mut Self {
        let step = (x.1 - x.0) / many as f32;
        for i in 0..many {
            let from = x.0 + step * (i as f32 + 0.25);
            self.slab((from, from + step * 0.5), y, thick, color);
        }
        self
    }
    /// A scope on two feet.
    fn scope(&mut self, x: (f32, f32), y: f32, thick: f32) -> &mut Self {
        let long = x.1 - x.0;
        self.slab((x.0 + long * 0.25, x.0 + long * 0.32), (y - thick - 0.05, y), 0.05, IRON).slab((x.0 + long * 0.62, x.0 + long * 0.69), (y - thick - 0.05, y), 0.05, IRON);
        self.barrel(x, y, thick, BLACK).cone((x.1 - long * 0.25, x.1), y, (thick, thick * 1.5), BLACK).cone((x.0, x.0 + long * 0.15), y, (thick * 1.3, thick), BLACK);
        self.s.glow(1.2).rod(Vec3::new(x.1 - 0.004, y, 0.0), Vec3::new(x.1 + 0.006, y, 0.0), thick * 1.25, thick * 1.25, Vec3::new(0.25, 0.55, 0.95));
        self
    }
}

/// The nth of [`GUNS`].
fn weapon(s: &mut Sculpt, n: u8, band: Vec3) {
    let mut w = Smith { s, band };
    match gun(n).name {
        "PISTOL" => {
            w.slab((-0.30, 0.42), (0.02, 0.20), 0.13, IRON).slab((-0.26, 0.34), (-0.07, 0.03), 0.11, BLACK).barrel((0.40, 0.46), 0.11, 0.045, STEEL);
            w.leans((-0.20, -0.25), (0.20, 0.42), 0.12, -0.20, BLACK).leans((-0.20, -0.26), (0.15, 0.28), 0.14, -0.20, WOOD).trigger(0.03, -0.06);
            w.ribs((-0.28, -0.10), 4, (0.04, 0.18), 0.15, BLACK).band((0.10, 0.18), (0.015, 0.21), 0.145).slab((-0.27, -0.22), (0.20, 0.235), 0.05, BLACK).slab((0.36, 0.40), (0.20, 0.23), 0.03, BLACK);
        }
        "REVOLVER" => {
            w.barrel((0.10, 0.62), 0.12, 0.055, STEEL).slab((0.10, 0.60), (0.02, 0.10), 0.05, STEEL).slab((-0.22, 0.14), (-0.05, 0.22), 0.09, STEEL).barrel((-0.14, 0.10), 0.08, 0.125, IRON);
            for i in 0..6 {
                let a = i as f32 * 1.047;
                w.s.metal(Surface::Plain).rod(Vec3::new(-0.15, 0.08 + a.sin() * 0.095, a.cos() * 0.095), Vec3::new(0.11, 0.08 + a.sin() * 0.095, a.cos() * 0.095), 0.036, 0.036, STEEL);
            }
            w.leans((-0.31, -0.18), (0.17, 0.42), 0.11, -0.45, WOOD).leans((-0.25, 0.22), (0.05, 0.12), 0.04, 0.5, IRON).trigger(0.0, -0.05).band((0.42, 0.48), (0.0, 0.185), 0.125).slab((0.54, 0.59), (0.17, 0.22), 0.03, BLACK);
        }
        "MACHINE PISTOL" => {
            w.slab((-0.34, 0.34), (0.0, 0.22), 0.14, BLACK).barrel((0.34, 0.52), 0.12, 0.05, STEEL).leans((-0.12, -0.20), (0.17, 0.42), 0.12, -0.10, IRON).leans((-0.155, -0.47), (0.12, 0.24), 0.09, -0.10, STEEL);
            w.trigger(0.09, 0.0).leans((0.27, -0.10), (0.09, 0.24), 0.08, 0.15, IRON).band((-0.02, 0.06), (-0.01, 0.23), 0.155).slab((-0.58, -0.34), (0.15, 0.19), 0.04, STEEL).slab((-0.60, -0.56), (-0.06, 0.19), 0.06, STEEL).slab((-0.26, -0.20), (0.22, 0.26), 0.04, IRON);
        }
        "SMG" => {
            w.slab((-0.30, 0.34), (-0.02, 0.20), 0.14, IRON).barrel((0.32, 0.62), 0.10, 0.045, STEEL).ribs((0.34, 0.56), 4, (0.03, 0.17), 0.13, BLACK).barrel((0.60, 0.68), 0.10, 0.06, BLACK);
            w.leans((-0.14, -0.20), (0.14, 0.34), 0.11, -0.22, BLACK).leans((0.17, -0.27), (0.13, 0.52), 0.09, 0.12, BLACK).trigger(0.01, -0.02);
            w.slab((-0.66, -0.30), (0.08, 0.15), 0.08, BLACK).slab((-0.72, -0.64), (-0.12, 0.17), 0.12, BLACK).band((-0.20, -0.10), (-0.03, 0.21), 0.155).slab((-0.06, 0.22), (0.20, 0.235), 0.06, BLACK).slab((0.50, 0.53), (0.16, 0.25), 0.04, IRON);
        }
        "SHOTGUN" => {
            w.slab((-0.26, 0.16), (-0.03, 0.17), 0.13, IRON).barrel((0.14, 0.98), 0.12, 0.048, STEEL).barrel((0.14, 0.86), 0.01, 0.042, IRON).slab((0.34, 0.66), (-0.07, 0.07), 0.14, WOOD).ribs((0.36, 0.64), 5, (-0.08, 0.08), 0.15, WOOD * 0.5);
            w.leans((-0.37, -0.03), (0.34, 0.13), 0.10, 0.35, WOOD).leans((-0.72, -0.16), (0.46, 0.22), 0.11, 0.10, WOOD).slab((-0.97, -0.93), (-0.29, -0.05), 0.12, BLACK).trigger(-0.10, -0.03);
            w.band((-0.24, -0.17), (-0.04, 0.18), 0.145).slab((0.94, 0.97), (0.16, 0.20), 0.03, BRASS);
            for i in 0..3 {
                w.s.plain().block(Vec3::new(-0.08 + i as f32 * 0.07, 0.08, 0.075), Vec3::new(0.05, 0.12, 0.03), RED);
            }
        }
        "ASSAULT RIFLE" => {
            w.slab((-0.30, 0.22), (-0.02, 0.19), 0.13, IRON).slab((0.20, 0.64), (0.01, 0.17), 0.13, WOOD).ribs((0.26, 0.60), 4, (0.04, 0.14), 0.145, WOOD * 0.4).barrel((0.62, 0.98), 0.08, 0.034, STEEL).barrel((0.90, 1.02), 0.08, 0.052, BLACK);
            w.leans((-0.17, -0.20), (0.13, 0.34), 0.10, -0.28, BLACK).leans((0.10, -0.20), (0.16, 0.26), 0.09, 0.15, BLACK).leans((0.17, -0.39), (0.16, 0.20), 0.09, 0.45, BLACK).trigger(-0.04, -0.02);
            w.leans((-0.56, 0.0), (0.54, 0.17), 0.10, 0.12, WOOD).slab((-0.86, -0.80), (-0.16, 0.08), 0.11, BLACK).band((-0.27, -0.18), (-0.03, 0.20), 0.145).slab((-0.20, 0.16), (0.19, 0.225), 0.07, BLACK).slab((0.78, 0.82), (0.08, 0.24), 0.04, IRON).slab((-0.06, 0.0), (0.22, 0.27), 0.05, IRON);
        }
        "MARKSMAN RIFLE" => {
            w.slab((-0.30, 0.24), (-0.02, 0.15), 0.12, OLIVE).slab((0.22, 0.62), (0.0, 0.12), 0.11, OLIVE).barrel((0.60, 1.22), 0.08, 0.030, STEEL).barrel((1.16, 1.28), 0.08, 0.052, BLACK);
            w.leans((-0.20, -0.17), (0.12, 0.30), 0.10, -0.25, BLACK).leans((0.08, -0.12), (0.17, 0.22), 0.08, 0.05, BLACK).trigger(-0.07, -0.02).leans((-0.60, -0.01), (0.60, 0.17), 0.10, 0.08, OLIVE).slab((-0.66, -0.42), (0.09, 0.15), 0.09, BLACK).slab((-0.92, -0.87), (-0.16, 0.08), 0.11, BLACK);
            w.scope((-0.26, 0.36), 0.28, 0.052).band((0.30, 0.38), (-0.01, 0.13), 0.125).leans((0.62, -0.16), (0.035, 0.36), 0.03, 0.35, IRON).leans((0.50, -0.16), (0.035, 0.36), 0.03, -0.30, IRON);
        }
        "BURST CARBINE" => {
            w.slab((-0.62, 0.28), (-0.04, 0.19), 0.15, SAND).slab((-0.62, -0.30), (-0.16, 0.0), 0.13, SAND * 0.7).barrel((0.28, 0.70), 0.09, 0.040, STEEL).barrel((0.62, 0.76), 0.09, 0.058, BLACK).slab((0.28, 0.46), (0.0, 0.17), 0.12, BLACK);
            w.leans((0.02, -0.20), (0.13, 0.32), 0.10, -0.20, BLACK).leans((-0.32, -0.27), (0.15, 0.32), 0.09, 0.10, BLACK).trigger(0.15, -0.04).slab((-0.22, 0.22), (0.27, 0.31), 0.06, BLACK).slab((-0.20, -0.15), (0.18, 0.29), 0.05, BLACK).slab((0.15, 0.20), (0.18, 0.29), 0.05, BLACK);
            w.band((-0.52, -0.43), (-0.17, 0.20), 0.165).slab((-0.66, -0.61), (-0.17, 0.20), 0.14, BLACK);
        }
        "LMG" => {
            w.slab((-0.36, 0.30), (-0.05, 0.20), 0.17, IRON).slab((-0.20, 0.18), (0.20, 0.26), 0.15, BLACK).barrel((0.28, 1.06), 0.09, 0.050, BLACK).ribs((0.32, 0.78), 6, (0.02, 0.16), 0.14, IRON).barrel((1.00, 1.12), 0.09, 0.07, STEEL);
            w.slab((-0.10, 0.24), (-0.36, -0.06), 0.24, OLIVE).slab((-0.11, 0.25), (-0.13, -0.09), 0.25, OLIVE * 0.5).leans((-0.28, -0.22), (0.13, 0.32), 0.11, -0.28, BLACK).slab((-0.80, -0.36), (-0.03, 0.15), 0.12, OLIVE).slab((-0.86, -0.79), (-0.16, 0.18), 0.13, BLACK);
            w.leans((0.84, -0.17), (0.04, 0.46), 0.03, 0.40, STEEL).leans((0.68, -0.17), (0.04, 0.46), 0.03, -0.35, STEEL).band((-0.34, -0.26), (-0.06, 0.21), 0.185).slab((0.02, 0.28), (0.33, 0.37), 0.05, BLACK).slab((0.02, 0.06), (0.25, 0.35), 0.05, BLACK);
            for i in 0..5 {
                w.barrel((-0.06 + i as f32 * 0.055, -0.03 + i as f32 * 0.055), 0.0, 0.10, BRASS);
            }
        }
        "FLAMETHROWER" => {
            w.slab((-0.30, 0.20), (-0.02, 0.16), 0.13, IRON).barrel((0.18, 0.82), 0.08, 0.050, STEEL).cone((0.80, 0.98), 0.08, (0.055, 0.10), BLACK).leans((-0.16, -0.18), (0.13, 0.32), 0.10, -0.22, BLACK).leans((0.36, -0.10), (0.10, 0.26), 0.09, 0.05, BLACK).trigger(-0.03, -0.02);
            w.cone((-0.92, -0.34), -0.02, (0.17, 0.17), RED).cone((-0.98, -0.92), -0.02, (0.08, 0.17), RED).cone((-0.34, -0.28), -0.02, (0.17, 0.06), RED).barrel((-0.70, -0.60), -0.02, 0.178, STEEL).barrel((0.10, 0.60), -0.04, 0.025, BRASS).band((-0.22, -0.13), (-0.03, 0.17), 0.145);
            w.s.glow(1.5).ball(Vec3::new(1.03, 0.08, 0.0), Vec3::new(0.10, 0.065, 0.065), Vec3::new(1.0, 0.45, 0.08)).ball(Vec3::new(1.12, 0.10, 0.0), Vec3::new(0.06, 0.035, 0.035), Vec3::new(1.0, 0.75, 0.2));
        }
        "GRENADE LAUNCHER" => {
            w.barrel((0.26, 0.74), 0.10, 0.10, IRON).barrel((0.68, 0.78), 0.10, 0.118, BLACK).slab((-0.34, 0.28), (0.16, 0.24), 0.10, BLACK).slab((-0.34, -0.12), (-0.05, 0.22), 0.14, IRON);
            w.barrel((-0.10, 0.24), 0.02, 0.19, OLIVE);
            for i in 0..6 {
                let a = i as f32 * 1.047 + 0.3;
                w.s.metal(Surface::Plain).rod(Vec3::new(-0.11, 0.02 + a.sin() * 0.14, a.cos() * 0.14), Vec3::new(0.25, 0.02 + a.sin() * 0.14, a.cos() * 0.14), 0.066, 0.066, BLACK);
            }
            w.leans((-0.28, -0.20), (0.14, 0.34), 0.11, -0.25, BLACK).leans((0.44, -0.12), (0.11, 0.28), 0.10, 0.0, BLACK).slab((-0.76, -0.34), (0.04, 0.14), 0.09, BLACK).slab((-0.83, -0.75), (-0.13, 0.17), 0.13, BLACK).band((0.54, 0.62), (-0.01, 0.21), 0.215);
        }
        "RPG" => {
            w.barrel((-0.80, 0.62), 0.06, 0.082, OLIVE).cone((-0.98, -0.80), 0.06, (0.15, 0.085), IRON).barrel((-0.30, 0.16), 0.06, 0.105, WOOD).cone((0.62, 0.74), 0.06, (0.05, 0.15), OLIVE * 1.4).cone((0.74, 1.12), 0.06, (0.15, 0.03), RED);
            w.leans((0.04, -0.16), (0.12, 0.32), 0.09, -0.20, BLACK).leans((0.32, -0.15), (0.11, 0.30), 0.09, -0.10, WOOD).trigger(0.17, -0.01).slab((0.14, 0.19), (0.13, 0.30), 0.04, IRON).scope((-0.12, 0.16), 0.27, 0.04).barrel((0.44, 0.52), 0.06, 0.09, BLACK);
            w.barrel((-0.55, -0.45), 0.06, 0.092, band);
        }
        "MINIGUN" => {
            for i in 0..6 {
                let a = i as f32 * 1.047;
                let c = Vec3::new(0.0, 0.05 + a.sin() * 0.095, a.cos() * 0.095);
                w.s.metal(Surface::Plain).rod(c + Vec3::X * 0.10, c + Vec3::X * 0.98, 0.036, 0.036, STEEL);
            }
            w.barrel((0.42, 0.48), 0.05, 0.155, BLACK).barrel((0.86, 0.93), 0.05, 0.155, BLACK).barrel((-0.14, 0.14), 0.05, 0.20, IRON).barrel((-0.52, -0.12), 0.05, 0.17, BLACK).barrel((-0.60, -0.50), 0.05, 0.12, IRON);
            w.slab((-0.36, 0.02), (-0.42, -0.12), 0.26, OLIVE).slab((-0.37, 0.03), (-0.20, -0.16), 0.27, OLIVE * 0.5).slab((-0.36, 0.14), (0.34, 0.40), 0.07, BLACK).slab((-0.34, -0.28), (0.18, 0.38), 0.06, BLACK).slab((0.06, 0.12), (0.18, 0.38), 0.06, BLACK).leans((-0.66, -0.10), (0.10, 0.34), 0.10, -0.15, BLACK).barrel((-0.08, 0.0), 0.05, 0.208, band);
        }
        // (Whatever is new and has no picture of its own yet.)
        _ => {
            w.slab((-0.30, 0.30), (0.0, 0.18), 0.13, IRON).barrel((0.30, 0.80), 0.10, 0.04, STEEL).leans((-0.15, -0.18), (0.13, 0.32), 0.10, -0.2, BLACK).band((-0.2, -0.1), (-0.01, 0.19), 0.145);
        }
    }
}

/// What is put on a gun. The rarer, the more of it there is.
fn part(s: &mut Sculpt, which: Part, rarity: Rarity) {
    let band = rarity.color();
    let more = rarity as usize as f32 / 4.0;
    let mut w = Smith { s, band };
    match which {
        Part::Sight if rarity >= Rarity::Legendary => {
            w.slab((-0.30, 0.26), (-0.26, -0.18), 0.16, IRON).scope((-0.52, 0.52), 0.0, 0.11).barrel((-0.08, 0.06), 0.0, 0.125, band);
            w.s.metal(Surface::Plain).rod(Vec3::new(-0.01, 0.10, 0.0), Vec3::new(-0.01, 0.22, 0.0), 0.06, 0.06, IRON);
        }
        Part::Sight if rarity == Rarity::Common => {
            w.slab((-0.40, 0.40), (-0.16, -0.06), 0.16, IRON).slab((0.28, 0.36), (-0.06, 0.22), 0.05, STEEL).slab((-0.36, -0.26), (-0.06, 0.12), 0.20, BLACK).band((-0.05, 0.08), (-0.17, -0.05), 0.17);
        }
        Part::Sight => {
            w.slab((-0.36, 0.34), (-0.28, -0.18), 0.22, IRON).slab((-0.30, 0.28), (-0.18, -0.08), 0.20, BLACK).band((-0.10, 0.02), (-0.19, -0.07), 0.21);
            for z in [-0.13, 0.13] {
                w.s.metal(Surface::Plain).block(Vec3::new(0.16, 0.10, z), Vec3::new(0.12, 0.38, 0.03), BLACK);
            }
            w.slab((0.10, 0.22), (0.28, 0.32), 0.29, BLACK);
            w.s.glow(0.9).block(Vec3::new(0.16, 0.10, 0.0), Vec3::new(0.012, 0.34, 0.23), Vec3::new(0.12, 0.34, 0.55)).glow(2.0).ball(Vec3::new(0.145, 0.10, 0.0), Vec3::splat(0.035), Vec3::new(1.0, 0.08, 0.05));
        }
        Part::Grip => {
            w.slab((-0.24, 0.24), (0.26, 0.36), 0.18, IRON).leans((0.02, -0.06), (0.20, 0.62), 0.17, -0.16 - 0.20 * (rarity == Rarity::Uncommon) as u8 as f32, BLACK);
            for i in 0..5 {
                w.leans((0.055 - i as f32 * 0.016 + 0.02, 0.14 - i as f32 * 0.10), (0.23, 0.035), 0.19, -0.16, if i == 2 { band } else { IRON });
            }
            if rarity >= Rarity::Legendary {
                w.leans((-0.22, -0.20), (0.045, 0.60), 0.04, -0.45, STEEL).leans((0.26, -0.20), (0.045, 0.60), 0.04, 0.45, STEEL);
            }
        }
        Part::Magazine if rarity >= Rarity::Legendary => {
            for z in [-0.11, 0.11] {
                w.s.metal(Surface::Plain).rod(Vec3::new(0.0, -0.12, z - 0.09), Vec3::new(0.0, -0.12, z + 0.09), 0.34, 0.34, BLACK).rod(Vec3::new(0.0, -0.12, z - 0.10), Vec3::new(0.0, -0.12, z + 0.10), 0.12, 0.12, IRON);
            }
            w.s.plain().rod(Vec3::new(0.0, -0.12, -0.03), Vec3::new(0.0, -0.12, 0.03), 0.355, 0.355, band);
            w.slab((-0.11, 0.11), (0.12, 0.44), 0.14, IRON).leans((0.02, 0.47), (0.24, 0.06), 0.07, 0.1, BRASS);
        }
        Part::Magazine => {
            let long = 0.10 * more;
            w.leans((0.0, 0.14), (0.27, 0.40), 0.15, 0.08, IRON).leans((0.06, -0.20 - long * 0.5), (0.27, 0.40 + long), 0.15, 0.28, IRON).leans((0.115, -0.40 - long), (0.31, 0.06), 0.18, 0.28, BLACK).leans((0.035, -0.06), (0.285, 0.06), 0.165, 0.2, band);
            w.s.metal(Surface::Plain).rod(Vec3::new(-0.12, 0.38, 0.0), Vec3::new(0.07, 0.39, 0.0), 0.05, 0.05, BRASS).rod(Vec3::new(0.07, 0.39, 0.0), Vec3::new(0.17, 0.395, 0.0), 0.045, 0.012, WOOD);
        }
        Part::Muzzle if rarity >= Rarity::Rare => {
            w.barrel((-0.50, 0.46), 0.0, 0.13 + 0.03 * more, BLACK).barrel((-0.60, -0.50), 0.0, 0.08, STEEL).barrel((-0.34, -0.24), 0.0, 0.142 + 0.03 * more, band).barrel((0.46, 0.50), 0.0, 0.11, IRON).barrel((0.495, 0.506), 0.0, 0.05, BLACK * 0.2);
            for i in 0..3 {
                w.barrel((0.02 + i as f32 * 0.12, 0.05 + i as f32 * 0.12), 0.0, 0.138 + 0.03 * more, IRON);
            }
        }
        Part::Muzzle => {
            w.barrel((-0.44, -0.10), 0.0, 0.11, STEEL).barrel((-0.10, 0.02), 0.0, 0.16, band).barrel((0.02, 0.36), 0.0, 0.10, BLACK).barrel((0.34, 0.44), 0.0, 0.16, IRON);
            for i in 0..2 {
                w.barrel((0.08 + i as f32 * 0.13, 0.14 + i as f32 * 0.13), 0.0, 0.16, IRON);
            }
        }
    }
}

/// Where parts sit on the nth gun, as x and y in its own measure: the top its sight stands on, what its grip hangs
/// from, where its magazine is, and the end of its barrel.
fn mounts(n: u8) -> [Vec2; 4] {
    let at = |p: [(f32, f32); 4]| p.map(|(x, y)| Vec2::new(x, y));
    at(match gun(n).name {
        "PISTOL" => [(0.05, 0.20), (0.22, -0.07), (-0.24, -0.44), (0.44, 0.11)],
        "REVOLVER" => [(0.0, 0.22), (0.36, 0.02), (-0.02, -0.14), (0.62, 0.12)],
        "MACHINE PISTOL" => [(0.05, 0.22), (0.27, 0.0), (-0.155, -0.46), (0.52, 0.12)],
        "SMG" => [(0.05, 0.235), (0.44, 0.03), (0.17, -0.33), (0.68, 0.10)],
        "SHOTGUN" => [(-0.05, 0.17), (0.52, -0.07), (0.05, -0.14), (0.98, 0.12)],
        "ASSAULT RIFLE" => [(-0.02, 0.225), (0.46, 0.01), (0.13, -0.28), (1.02, 0.08)],
        "MARKSMAN RIFLE" => [(0.05, 0.33), (0.40, 0.0), (0.08, -0.18), (1.28, 0.08)],
        "BURST CARBINE" => [(0.0, 0.31), (0.37, 0.0), (-0.32, -0.33), (0.76, 0.09)],
        "LMG" => [(-0.05, 0.26), (0.50, 0.02), (0.07, -0.30), (1.12, 0.09)],
        "FLAMETHROWER" => [(-0.05, 0.16), (0.58, -0.06), (0.02, -0.16), (0.98, 0.08)],
        "GRENADE LAUNCHER" => [(-0.05, 0.24), (0.62, 0.0), (0.07, -0.18), (0.78, 0.10)],
        "RPG" => [(0.0, 0.32), (0.48, -0.03), (-0.14, -0.16), (0.60, 0.06)],
        "MINIGUN" => [(-0.10, 0.40), (0.30, -0.12), (-0.17, -0.42), (0.98, 0.05)],
        _ => [(0.0, 0.18), (0.30, 0.0), (0.10, -0.20), (0.80, 0.10)],
    })
}

/// A gun with all that is on it, as large as life and as fine as its picture, on two feet. It points to +X of `at`.
pub fn on_bench(easel: &mut Easel, arm: &Arm, at: Transform) {
    let mut put = |name: String, make: &dyn Fn(&mut Sculpt), at: Transform| {
        // (Made when it is first looked at: nobody has them all.)
        if !easel.knows(&name) {
            let mut s = Sculpt::new();
            make(&mut s);
            easel.shape(name.clone(), s);
        }
        easel.put(&name, at, Paint::Own);
    };
    put(format!("bench {}", of_gun(arm.gun, arm.rarity)), &|s| weapon(s, arm.gun, arm.rarity.color()), at);
    for (part, on) in Part::ALL.into_iter().zip(mounts(arm.gun)) {
        let Some(rarity) = arm.parts[part as usize] else { continue };
        // (Their pictures are as large as those of guns; and each hangs by another end.)
        let (off, size) = match part {
            Part::Sight => (Vec2::new(0.0, if rarity == Rarity::Common { 0.06 } else { 0.105 }), Vec3::splat(0.40)),
            Part::Grip => (Vec2::new(0.0, -0.13), Vec3::new(0.38, 0.38, 0.50)),
            Part::Magazine => (Vec2::new(0.0, 0.02), Vec3::new(0.58, 0.58, 0.85)),
            Part::Muzzle => (Vec2::new(0.14, 0.0), Vec3::new(0.34, 0.46, 0.46)),
        };
        put(format!("bench {}", of_part(part, rarity)), &|s| self::part(s, part, rarity), at * Transform::from_translation((on + off).extend(0.0)).with_scale(size));
    }
}

/// What the picture of a gun is called.
pub fn of_gun(n: u8, rarity: Rarity) -> String {
    format!("gun{n}/{}", rarity as usize)
}
pub fn of_part(which: Part, rarity: Rarity) -> String {
    format!("part{}/{}", which as usize, rarity as usize)
}
pub fn of_bag(rarity: Rarity) -> String {
    format!("bag/{}", rarity as usize)
}
pub const OF_KEY: &str = "key";

/// Draws all of them, each small and large: see [`oz_arcade::snap::develop`].
pub fn all() -> Vec<(String, Image)> {
    const TILE_PIXELS: usize = 128;
    const LARGE_PIXELS: usize = 288;
    let mut made = Vec::new();
    let mut take = |name: String, sculpt: &Sculpt, turn: Quat, tint: Vec3| {
        made.push((format!("{name}{LARGE}"), snap(sculpt, turn, tint, LARGE_PIXELS)));
        made.push((name, snap(sculpt, turn, tint, TILE_PIXELS)));
    };
    // (As one would lay them out: pointing up to the right, seen a little from above and from the front.)
    let lies = |up: f32, round: f32| Quat::from_rotation_z(up) * Quat::from_rotation_x(0.32) * Quat::from_rotation_y(round);
    for rarity in Rarity::ALL {
        for n in (0..GUNS.len() as u8).filter(|n| gun(*n).from <= rarity) {
            let mut s = Sculpt::new();
            weapon(&mut s, n, rarity.color());
            // (What is long fills its square better the steeper it lies.)
            let up = if gun(n).class == Class::Sidearm { 0.32 } else { 0.62 };
            take(of_gun(n, rarity), &s, lies(up, -0.38), Vec3::ONE);
        }
        for which in Part::ALL {
            let mut s = Sculpt::new();
            part(&mut s, which, rarity);
            take(of_part(which, rarity), &s, lies(0.18, -0.60), Vec3::ONE);
        }
    }
    let mut easel = Easel::default();
    crate::art::shapes(&mut easel);
    if let Some(bag) = easel.take("duffel") {
        Rarity::ALL.iter().for_each(|r| take(of_bag(*r), &bag, Quat::from_rotation_x(0.45) * Quat::from_rotation_y(0.45), r.color() * 0.7 + 0.03));
    }
    if let Some(key) = easel.take("key") {
        take(OF_KEY.into(), &key, Quat::from_rotation_z(-0.6) * Quat::from_rotation_x(0.3) * Quat::from_rotation_y(0.3), Vec3::ONE);
    }
    made
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever can lie in the stash has a picture, and there is something on it.
    #[test]
    fn everything_has_a_picture() {
        let made = all();
        let seen = |name: String| made.iter().find(|m| m.0 == name).and_then(|m| m.1.data.as_ref()).is_some_and(|d| d.as_chunks::<4>().0.iter().filter(|p| p[3] > 128).count() > 1200);
        for rarity in Rarity::ALL {
            for n in (0..GUNS.len() as u8).filter(|n| gun(*n).from <= rarity) {
                assert!(seen(of_gun(n, rarity)) && seen(format!("{}{LARGE}", of_gun(n, rarity))), "{}", gun(n).name);
            }
            assert!(Part::ALL.iter().all(|p| seen(of_part(*p, rarity))) && seen(of_bag(rarity)));
        }
        assert!(seen(OF_KEY.into()));
    }

    /// `PICTURES=dir cargo test -p duffel sheet` writes all of them side by side, to look at.
    #[test]
    fn sheet() {
        let Ok(dir) = std::env::var("PICTURES") else { return };
        const WIDE: usize = 9;
        const SIDE: usize = 128;
        let small: Vec<_> = all().into_iter().filter(|m| !m.0.ends_with(LARGE)).collect();
        let high = small.len().div_ceil(WIDE) * SIDE;
        let mut out = vec![[50u8, 54, 66]; WIDE * SIDE * high];
        for (i, (_, image)) in small.iter().enumerate() {
            for (k, p) in image.data.as_ref().unwrap().as_chunks::<4>().0.iter().enumerate() {
                let to = &mut out[(i / WIDE * SIDE + k / SIDE) * WIDE * SIDE + i % WIDE * SIDE + k % SIDE];
                (0..3).for_each(|c| to[c] = ((to[c] as u32 * (255 - p[3] as u32) + p[c] as u32 * p[3] as u32) / 255) as u8);
            }
        }
        let mut file = format!("P6 {} {high} 255\n", WIDE * SIDE).into_bytes();
        file.extend(out.into_flattened());
        std::fs::write(format!("{dir}/sheet.ppm"), file).unwrap();
    }
}
