//! The heads of the living. A monster's face may be a lump with a hole in it; a person's
//! is looked at from an arm's length for as long as they care to talk.

use super::{
    fair::noise,
    flesh::{Clay, Shape, Stain, v},
};
use bevy::prelude::*;
use std::f32::consts::PI;

#[derive(Clone, Copy, PartialEq)]
pub enum Cut {
    /// Parted, and falling so far.
    Loose(f32),
    /// Parted, drawn back and tied.
    Tied(f32),
    /// Cut close to the skull with a knife.
    Cropped,
    /// Whatever shows at the front of a hood.
    Under,
}

pub struct Look {
    pub skin: Stain,
    pub dye: Stain,
    pub iris: u32,
    /// Nought is young, one is as old as Hesk.
    pub age: f32,
    /// How wide the jaw is, 1 being most people's.
    pub jaw: f32,
    pub nose: f32,
    pub cut: Cut,
    /// How far a beard falls; nought is none.
    pub beard: f32,
    pub seed: f32,
}

const CROWN: Vec3 = v(0.0, 0.152, 0.018);
const SKULL: Vec3 = v(0.0735, 0.0850, 0.0925);

/// The colour of lips and lids on such skin.
fn raw(skin: Stain, k: f32) -> Stain {
    let part = |s: u32, k: f32| (((skin.0 >> s & 255) as f32 * k) as u32).min(255) << s;
    Stain(part(16, 0.92 * k) | part(8, 0.62 * k) | part(0, 0.62 * k), 0.15)
}

/// A place on the skull, so far down from the top towards a side; straight ahead is nought.
fn scalp(down: f32, round: f32, off: f32) -> Vec3 {
    CROWN + v(round.sin() * down.sin(), down.cos(), -round.cos() * down.sin()) * (SKULL + Vec3::splat(off))
}

pub fn head(l: &Look) -> Shape {
    let s = &mut Shape::default();
    flesh(s, l);
    eyes(s, l);
    mouth(s, l);
    hair(s, l);
    if l.beard > 0.0 {
        beard(s, l);
    }
    std::mem::take(s)
}

fn flesh(s: &mut Shape, l: &Look) {
    let (skin, age, j, n) = (l.skin, l.age, l.jaw, l.nose);
    let mut c = Clay::new(0.020, 0.0006 + age * 0.0009);
    c.ball(CROWN, SKULL, skin).ball(v(0.0, 0.090, -0.026), v(0.054 * j.sqrt(), 0.068, 0.058), skin);
    for x in [-1.0f32, 1.0] {
        // The jaw comes forward from under the ear to the chin.
        c.bone(v(x * 0.056 * j, 0.066, 0.006), v(x * 0.024 * j, 0.014, -0.056), 0.015, 0.014, skin);
    }
    c.ball(v(0.0, 0.013, -0.066), v(0.021 * j, 0.015, 0.016), skin);
    c.bone(v(0.0, -0.045, 0.018), v(0.0, 0.05, 0.010), 0.043 * j.sqrt(), 0.045, skin);
    c.soft(0.013);
    for x in [-1.0f32, 1.0] {
        c.ball(v(x * 0.044, 0.087, -0.057), v(0.017, 0.011, 0.016), skin);
        // The cords of the neck.
        c.bone(v(x * 0.040, 0.040, 0.022), v(x * 0.014, -0.045, -0.018), 0.009, 0.008, skin);
    }
    c.ball(v(0.0, 0.051, -0.076), v(0.027, 0.021, 0.019), skin);
    // Sockets first, and the brow over them.
    c.soft(0.009);
    for x in [-1.0f32, 1.0] {
        c.ball(v(x * 0.0300, 0.1065, -0.0990), v(0.0165, 0.0115, 0.0195), skin.dim(0.62 - age * 0.12)).cut();
        c.ball(v(x * (0.066 + 0.006 * (1.0 - age)), 0.050, -0.052), v(0.017, 0.028, 0.024), skin.dim(0.72)).cut();
        c.bone(v(x * 0.011, 0.1240, -0.0850), v(x * 0.047, 0.1250, -0.0640), 0.0085, 0.0070, skin);
    }
    c.soft(0.006);
    c.bone(v(0.0, 0.1240, -0.0830), v(0.0, 0.0860, -0.0950 - n * 0.010), 0.0068, 0.0082, skin);
    c.ball(v(0.0, 0.0800, -0.0985 - n * 0.011), v(0.0092, 0.0082, 0.0090), skin);
    for x in [-1.0f32, 1.0] {
        c.ball(v(x * 0.0105, 0.0775, -0.0920 - n * 0.004), v(0.0066, 0.0062, 0.0092), skin);
    }
    c.soft(0.002);
    for x in [-1.0f32, 1.0] {
        c.ball(v(x * 0.0056, 0.0725, -0.0975 - n * 0.006), v(0.0034, 0.0030, 0.0048), skin.dim(0.16)).cut();
        // An ear, with some shape to it.
        let at = v(x * 0.0755, 0.103, 0.014);
        c.ball(at, v(0.0075, 0.026, 0.016), skin).ball(at + v(x * 0.006, 0.003, -0.003), v(0.0050, 0.016, 0.0085), skin.dim(0.45)).cut();
        c.ball(at + v(-x * 0.002, -0.022, -0.004), v(0.0060, 0.009, 0.0075), skin);
    }
    c.fire(0.0056, s);
    // What the years have cut into it.
    if age > 0.25 {
        let ink = skin.dim(0.50);
        for x in [-1.0f32, 1.0] {
            s.tube(&[(v(x * 0.0165, 0.0760, -0.0925), 0.0008), (v(x * 0.0275, 0.0600, -0.0885), 0.0020 * age), (v(x * 0.0300, 0.0420, -0.0815), 0.0006)], 4, ink);
            s.tube(&[(v(x * 0.0480, 0.1070, -0.0720), 0.0005), (v(x * 0.0590, 0.1020, -0.0600), 0.0013 * age)], 3, ink);
        }
        for (k, y) in [0.148f32, 0.160, 0.171].into_iter().enumerate() {
            let line: Vec<_> = (0..=6).map(|i| {
                let a = (i as f32 / 6.0 - 0.5) * (1.1 - k as f32 * 0.18);
                let down = ((y - CROWN.y) / SKULL.y).clamp(-1.0, 1.0).acos();
                (scalp(down + a.abs() * 0.05, a, 0.0004), if i == 0 || i == 6 { 0.0003 } else { 0.0014 * age })
            }).collect();
            s.tube(&line, 3, ink);
        }
    }
}

fn eyes(s: &mut Shape, l: &Look) {
    let (skin, age) = (l.skin, l.age);
    let mut c = Clay::new(0.0004, 0.0);
    for x in [-1.0f32, 1.0] {
        let at = v(x * 0.0300, 0.1075, -0.0772);
        c.ball(at, Vec3::splat(0.0118), Stain(0x46_40_3a, 0.12));
        c.ball(at + v(-x * 0.0004, -0.0004, -0.0088), v(0.0060, 0.0060, 0.0040), Stain(l.iris, 0.0).dim(0.32));
        c.ball(at + v(-x * 0.0004, -0.0004, -0.0112), v(0.0040, 0.0040, 0.0027), Stain(0x02_02_03, 0.0));
    }
    c.fire(0.0030, s);
    for x in [-1.0f32, 1.0] {
        let at = v(x * 0.0300, 0.1075, -0.0772);
        // A lid lies on the ball of the eye all along its edge.
        let mut lid = |up: f32, thick: f32, ink: Stain| {
            let line: Vec<_> = (0..=6).map(|i| {
                let t = i as f32 / 3.0 - 1.0;
                let (a, b) = (t * 1.02, up * (1.0 - t * t) + 0.02);
                (at + v(x * a.sin() * b.cos(), b.sin() - x * 0.0 + 0.10 * t * f32::from(u8::from(t > 0.0)) * -1.0, -a.cos() * b.cos()) * 0.0126, thick * (1.0 - 0.55 * t.abs().powi(2)))
            }).collect();
            s.tube(&line, 5, ink);
        };
        lid(0.40 - age * 0.10, 0.0027, skin.dim(0.72));
        lid(0.66 - age * 0.10, 0.0036, skin.dim(0.86));
        lid(0.31 - age * 0.10, 0.0011, Stain(0x08_06_06, 0.1));
        lid(-0.46, 0.0020, raw(skin, 0.80));
        lid(-0.78, 0.0030, skin.dim(0.60));
        // The brow, hair by hair.
        for i in 0..9 {
            let t = i as f32 / 8.0;
            let from = v(x * (0.0125 + 0.034 * t), 0.1245 + (t * PI * 0.8).sin() * 0.0060 - age * 0.001, -0.0935 + 0.0215 * t * t);
            let long = if age > 0.7 { 0.012 } else { 0.0085 };
            s.tube(&[(from, 0.0021), (from + v(x * long, 0.0032 - t * 0.0065, 0.0022 + t * 0.003), 0.0005)], 3, l.dye.dim(0.75));
        }
    }
}

fn mouth(s: &mut Shape, l: &Look) {
    let (skin, wide) = (l.skin, 0.0205 + (l.jaw - 1.0) * 0.010);
    let droop = 0.0012 + l.age * 0.0022;
    let full = 1.0 - l.age * 0.40;
    let at = |t: f32, y: f32, out: f32| v(t * wide, 0.0450 + y - droop * t * t, -0.0962 + 0.0100 * t * t - out);
    let line = |f: &dyn Fn(f32) -> (Vec3, f32)| (0..=10).map(|i| f(i as f32 / 5.0 - 1.0)).collect::<Vec<_>>();
    let (red, dark) = (raw(skin, 0.86), Stain(0x20_0e_0c, 0.0));
    // The upper lip dips in the middle. The lower is fuller, and shorter.
    s.tube(&line(&|t| (at(t, 0.0028 * full + 0.0014 * (1.0 - ((t.abs() - 0.28) * 2.2).powi(2)).max(0.0), 0.0004), (0.0032 * full * (1.0 - t * t).max(0.0).powf(0.6)).max(0.0004))), 6, red.dim(0.86));
    s.tube(&line(&|t| (at(t * 0.82, -0.0036 * full, 0.0002), (0.0042 * full * (1.0 - t * t).max(0.0).powf(0.6)).max(0.0004))), 6, red);
    s.tube(&line(&|t| (at(t * 1.04, 0.0, 0.0022 + 0.0006 * (1.0 - t * t)), 0.0009 * (1.0 - 0.6 * t * t))), 4, dark);
    // Its own small shadow under the lower lip.
    s.tube(&line(&|t| (at(t * 0.52, -0.0108 * (0.6 + 0.4 * full), -0.0052), 0.0018 * (1.0 - 0.8 * t * t))), 4, skin.dim(0.52));
}

/// One lock: over the skull from the parting to `round`, and then down.
#[allow(clippy::too_many_arguments)]
fn lock(s: &mut Shape, root: Vec3, round: f32, down: f32, long: f32, thick: f32, k: f32, ink: Stain, tie: Option<Vec3>) {
    let to_dir = |p: Vec3| ((p - CROWN) / SKULL).normalize();
    let (a, b) = (to_dir(root), to_dir(scalp(down, round, 0.0)));
    let full = a.angle_between(b).max(1e-3);
    let mut path = Vec::new();
    for i in 0..=5 {
        let t = i as f32 / 5.0;
        let d = (a * ((1.0 - t) * full).sin() + b * (t * full).sin()) / full.sin();
        path.push((CROWN + d * (SKULL + Vec3::splat(0.0035 + 0.0030 * (t * PI).sin() + 0.0012 * (k * 7.0).sin())), thick * (0.55 + 0.45 * (t * 2.0).min(1.0))));
    }
    let (end, w) = path[5];
    if let Some(knot) = tie {
        path.push((end.lerp(knot, 0.55) + v(0.0, 0.004, 0.008), w * 0.85));
        path.push((knot, w * 0.5));
    } else if long > 0.004 {
        let out = v(b.x, 0.0, b.z).normalize_or_zero();
        for i in 1..=5 {
            let t = i as f32 / 5.0;
            let wave = v(noise(v(k, t * 1.6, 0.0)), 0.0, noise(v(k, t * 1.6, 9.0))) * 0.022 * t;
            path.push((end + out * (0.010 * (t * PI).sin() - 0.006 * t) + wave - Vec3::Y * long * t, w * (1.0 - t).max(0.06).powf(0.55)));
        }
    }
    s.tube(&path, 5, ink);
}

fn hair(s: &mut Shape, l: &Look) {
    let h = |i: i32| ((i as f32 * 12.9898 + l.seed * 78.233).sin() * 43_758.547).fract().abs();
    let ink = |i: i32| l.dye.dim(0.70 + h(i + 500) * 0.55);
    // Close to the skull, so that no skin shows between the locks. It stops at the brow.
    let mut c = Clay::new(0.004, if l.cut == Cut::Cropped { 0.0022 } else { 0.0012 });
    let near = if l.cut == Cut::Cropped { 0.0020 } else { 0.0032 };
    let back = (1.0 - l.age * 0.35) * 0.010;
    c.ball(CROWN, SKULL + Vec3::splat(near), l.dye.dim(0.62));
    c.soft(0.003);
    c.egg(v(0.0, 0.096 - back, -0.074), v(0.063, 0.093, 0.082), Quat::from_rotation_x(-0.12), l.dye.dim(0.55)).cut();
    c.ball(v(0.0, 0.030, 0.010), v(0.120, 0.058, 0.090), l.dye.dim(0.5)).cut();
    for x in [-1.0f32, 1.0] {
        c.ball(v(x * 0.080, 0.098, 0.006), v(0.020, 0.030, 0.026), l.dye.dim(0.5)).cut();
    }
    c.fire(0.0056, s);
    let part = (h(1) - 0.5) * 0.032;
    let (many, long, tie) = match l.cut {
        Cut::Cropped => return,
        Cut::Loose(long) => (24, long, None),
        Cut::Tied(long) => (24, long, Some(v(0.0, 0.118, 0.122))),
        Cut::Under => (7, 0.10, None),
    };
    for (n, x) in [-1.0f32, 1.0].into_iter().enumerate() {
        for i in 0..many {
            let k = i as f32 / 23.0;
            let id = i + n as i32 * 40;
            // From front to back along the parting, and round from the temple to the nape.
            let root = scalp((k * 1.25 - 0.62 + back * 6.0).abs().max(0.02), if k * 1.25 - 0.62 + back * 6.0 < 0.0 { part * 8.0 } else { PI }, 0.0) + v(part * (1.0 - k), 0.0, 0.0);
            let round = x * (0.98 + k * (PI - 1.02) + (h(id) - 0.5) * 0.10);
            // Shorter where it would hang in the eyes.
            let fall = long * (0.62 + 0.38 * (k * 2.4).min(1.0)) * (0.80 + h(id + 90) * 0.34);
            lock(s, root, round, 1.62 + (h(id + 60) - 0.5) * 0.16, fall, 0.0098 + h(id + 30) * 0.0035, l.seed * 3.0 + id as f32 * 1.37, ink(id), tie);
            if i % 2 == 0 {
                lock(s, root + v(x * 0.004, 0.001, 0.003), round + x * 0.06, 1.25 + h(id + 70) * 0.25, if tie.is_some() { 0.0 } else { fall * 0.55 }, 0.0070, l.seed * 5.0 + id as f32, ink(id + 7).dim(1.12), tie);
            }
        }
    }
    if let Some(knot) = tie {
        s.tube(&[(knot + v(0.0, 0.004, -0.006), 0.015), (knot + v(0.0, -0.004, 0.012), 0.014)], 7, Stain(0x3a_24_18, 0.3));
        for i in 0..9 {
            let a = i as f32 * 0.7;
            let e = knot + v(a.cos() * 0.010, 0.0, 0.010 + a.sin() * 0.007);
            let end = v((h(i + 200) - 0.5) * 0.05, -long * (0.8 + h(i + 210) * 0.3), 0.018);
            s.tube(&[(e, 0.009), (e + end * 0.4 + v(0.0, 0.0, 0.016), 0.011), (e + end * 0.8, 0.007), (e + end, 0.0008)], 5, ink(i + 220));
        }
    }
    // A few that will not lie down.
    for i in 0..10 {
        let (a, x) = ((1.1 + h(i + 300) * 1.9) * if i % 2 == 0 { 1.0 } else { -1.0 }, h(i + 320));
        let p = scalp(0.5 + x * 0.9, a, 0.006);
        let out = (p - CROWN).normalize();
        s.tube(&[(p, 0.0016), (p + out * 0.012 + v(0.0, -0.006, 0.006), 0.0012), (p + out * 0.018 + v(0.0, -0.024 - x * 0.02, 0.012), 0.0003)], 3, ink(i));
    }
}

fn beard(s: &mut Shape, l: &Look) {
    let h = |i: i32| ((i as f32 * 7.131 + l.seed * 31.7).sin() * 9_631.17).fract().abs();
    let ink = |i: i32| l.dye.dim(0.68 + h(i + 50) * 0.60);
    // Along the jaw from one ear to the other, in three courses, the lowest first.
    for row in 0..3 {
        let many = 13 - row;
        for i in 0..many {
            let id = row * 20 + i;
            let t = (i as f32 / (many - 1) as f32 * 2.0 - 1.0) * (1.0 - row as f32 * 0.16);
            let a = t * 1.42;
            let j = l.jaw.sqrt();
            let from = v(a.sin() * 0.0555 * j, 0.008 + row as f32 * 0.010 + (1.0 - a.cos()) * 0.056, 0.004 - a.cos() * 0.082);
            // Not over the mouth.
            let from = if row == 2 && t.abs() < 0.32 { from.with_y(0.0300) } else { from };
            let long = l.beard * (1.0 - 0.58 * t * t) * (0.72 + h(id) * 0.42) * (1.0 - row as f32 * 0.12);
            let out = v(a.sin(), 0.0, -a.cos());
            let sway = v((h(id + 9) - 0.5) * 0.018, 0.0, (h(id + 19) - 0.5) * 0.010);
            s.tube(&[
                (from - out * 0.004, 0.0060), (from + out * 0.005 - Vec3::Y * long * 0.22, 0.0088),
                (v(from.x * 0.78, from.y - long * 0.62, from.z + 0.004) + sway * 0.6, 0.0066), (v(from.x * 0.56, from.y - long, from.z + 0.014) + sway, 0.0006),
            ], 5, ink(id));
        }
    }
    // Over the lip, and down past the corners of it.
    for x in [-1.0f32, 1.0] {
        for i in 0..6 {
            let t = i as f32 / 5.0;
            let from = v(x * (0.0025 + t * 0.012), 0.0630 - t * 0.0015, -0.0985 + t * 0.0030);
            let to = v(x * (0.012 + t * 0.022), 0.0470 - t * 0.0150 - l.beard * 0.10, -0.0985 + t * 0.0130);
            s.tube(&[(from, 0.0024), (from.lerp(to, 0.5) + v(x * 0.002, 0.003, -0.0022), 0.0040), (to, 0.0005)], 4, ink(i + 100));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cut_of_hair_makes_a_head() {
        for cut in [Cut::Loose(0.2), Cut::Tied(0.2), Cut::Cropped, Cut::Under] {
            let l = Look { skin: Stain(0x86_66_50, 0.3), dye: Stain(0x20_18_10, 0.3), iris: 0x30_40_40, age: 0.5, jaw: 1.0, nose: 1.0, cut, beard: 0.08, seed: 2.0 };
            for (p, _) in head(&l).lit.places() {
                assert!(p.is_finite() && p.length() < 0.6, "{p}");
            }
        }
    }
}
