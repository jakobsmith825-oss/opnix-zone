//! Pictures of models made without a screen: small ones for the shelves and lists, and sprites
//! drawn after a model, movement by movement.

use crate::shapes;
use bevy::prelude::*;
use oz_engine::net::Net;
use oz_lathe::{
    assets::{INKS, Model, Part, Reel, Sprite},

};
use std::f32::consts::FRAC_PI_4;

/// One point of a picture: its color as light, how near it is, and of which piece; nothing if it is empty.
#[derive(Clone, Copy, Default)]
struct Dot {
    ink: Vec3,
    /// How bright the light falls on it.
    lit: f32,
    near: f32,
    seen: bool,
}

/// What of the world a picture shows: seen this way, around this middle, and so many metres from
/// the middle to the top.
#[derive(Clone, Copy)]
struct Frame {
    turn: Quat,
    middle: Vec3,
    tall: f32,
}

/// How bright something is that faces this way, seen from the camera.
fn shine(n: Vec3, metal: bool) -> f32 {
    let key = n.dot(Vec3::new(-0.42, 0.66, 0.62)).max(0.0);
    let fill = n.dot(Vec3::new(0.8, 0.1, 0.4)).max(0.0) * 0.22;
    if metal {
        // Bright above, dark at the horizon, and a hard light.
        let band = oz_arcade::sky::step(-0.15, 0.45, n.y);
        return 0.22 + band * 0.75 + key.powi(12) * 1.1 + fill;
    }
    0.34 + 0.12 * n.y + key * 0.86 + fill
}

fn draw(nets: &[(Part, Net)], f: Frame, w: usize, h: usize) -> Vec<Dot> {
    let mut out = vec![Dot { near: f32::MIN, ..default() }; w * h];
    let back = f.turn.inverse();
    let k = h as f32 * 0.5 / f.tall;
    for (part, net) in nets {
        let at: Vec<Vec3> = net.at.iter().map(|p| { let v = back * (*p - f.middle); Vec3::new(w as f32 * 0.5 + v.x * k, h as f32 * 0.5 - v.y * k, v.z) }).collect();
        for t in &net.index {
            let [a, b, c] = t.map(|i| at[i as usize]);
            let area = (b - a).truncate().perp_dot((c - a).truncate());
            // (y goes down here: what faces the eye is wound the other way.)
            if area >= -1e-9 {
                continue;
            }
            let lo = a.min(b).min(c).truncate().floor().max(Vec2::ZERO).as_usizevec2();
            let hi = a.max(b).max(c).truncate().ceil().min(Vec2::new(w as f32, h as f32)).max(Vec2::ZERO).as_usizevec2();
            for y in lo.y..hi.y {
                for x in lo.x..hi.x {
                    let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let u = (c - b).truncate().perp_dot(p - b.truncate()) / area;
                    let v = (a - c).truncate().perp_dot(p - c.truncate()) / area;
                    let s = 1.0 - u - v;
                    if u < 0.0 || v < 0.0 || s < 0.0 {
                        continue;
                    }
                    let near = a.z * u + b.z * v + c.z * s;
                    let dot = &mut out[y * w + x];
                    if near <= dot.near {
                        continue;
                    }
                    let of = |l: &[Vec3]| l[t[0] as usize] * u + l[t[1] as usize] * v + l[t[2] as usize] * s;
                    let n = (back * of(&net.normal)).normalize_or(Vec3::Z);
                    let lit = if part.glow > 0.0 { 1.0 + part.glow.min(3.0) * 0.12 } else { shine(n, part.metal) };
                    *dot = Dot { ink: of(&net.color), lit, near, seen: true };
                }
            }
        }
    }
    out
}

/// From in front and a little above, which is how things look best.
pub fn best() -> Quat {
    // (Models look along -z: from there.)
    Quat::from_euler(EulerRot::YXZ, std::f32::consts::PI - FRAC_PI_4 * 0.8, -0.38, 0.0)
}

/// From where this one looks best: paper from the side it was cut for.
pub fn nicest(model: &Model) -> Quat {
    if model.flat { Quat::from_rotation_y(std::f32::consts::FRAC_PI_2) } else { best() }
}

/// The same for what is made to be put on a wall: its upper side is +z.
pub fn on_a_wall() -> Quat {
    Quat::from_euler(EulerRot::YXZ, std::f32::consts::PI - 0.35, -1.12, 0.0)
}

fn screen(c: Vec3) -> [u8; 3] {
    c.to_array().map(|v| (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0).round() as u8)
}

/// How far all of it reaches from side to side and up, seen this way: the lowest and highest corner.
fn reach<'a>(nets: impl IntoIterator<Item = &'a Net>, turn: Quat) -> (Vec3, Vec3) {
    let back = turn.inverse();
    let b = nets.into_iter().flat_map(|n| &n.at).map(|p| back * *p).fold((Vec3::MAX, Vec3::MIN), |b, p| (b.0.min(p), b.1.max(p)));
    if b.0.x > b.1.x { (Vec3::splat(-0.5), Vec3::splat(0.5)) } else { b }
}

/// A small picture of a model with nothing behind it: `side` pixels wide and high, red, green, blue
/// and how solid.
pub fn small(model: &Model, side: usize, turn: Quat) -> Vec<[u8; 4]> {
    /// Each pixel is looked at so many times each way.
    const FINE: usize = 3;
    let nets = shapes::posed(model, &model.pose(None, 0.0));
    let (lo, hi) = reach(nets.iter().map(|n| &n.1), turn);
    let frame = Frame { turn, middle: turn * ((lo + hi) * 0.5), tall: ((hi - lo).truncate().max_element() * 0.54).max(0.01) };
    let n = side * FINE;
    let dots = draw(&nets, frame, n, n);
    (0..side * side).map(|i| {
        let (x, y) = (i % side * FINE, i / side * FINE);
        let here = (0..FINE * FINE).map(|k| &dots[(y + k / FINE) * n + x + k % FINE]).filter(|d| d.seen);
        let (sum, many) = here.fold((Vec3::ZERO, 0.0), |(s, m), d| (s + d.ink * d.lit, m + 1.0));
        let [r, g, b] = screen(sum / f32::max(many, 1.0));
        [r, g, b, (many / (FINE * FINE) as f32 * 255.0) as u8]
    }).collect()
}

/// From where a sprite sees its model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    /// From its right, so that it looks to the right of the picture.
    Side,
    /// From in front.
    Front,
    /// Half and half, a little from above.
    Corner,
    /// From behind.
    Back,
    /// From above.
    Above,
}

impl Seen {
    /// All of them.
    pub const ALL: [Seen; 5] = [Seen::Side, Seen::Front, Seen::Corner, Seen::Back, Seen::Above];
    /// What it is called.
    pub fn word(self) -> &'static str {
        match self {
            Seen::Side => "from the side",
            Seen::Front => "from in front",
            Seen::Corner => "from a corner",
            Seen::Back => "from behind",
            Seen::Above => "from above",
        }
    }
    fn turn(self) -> Quat {
        use std::f32::consts::{FRAC_PI_2, PI};
        let (yaw, pitch) = match self {
            Seen::Side => (FRAC_PI_2, -0.12),
            Seen::Front => (PI, -0.12),
            Seen::Corner => (FRAC_PI_2 + FRAC_PI_4, -0.35),
            Seen::Back => (0.0, -0.12),
            Seen::Above => (0.0, -FRAC_PI_2),
        };
        Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0)
    }
}

/// How a sprite is drawn after a model.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drawn {
    /// From where.
    pub from: Seen,
    /// How many pixels high.
    pub tall: usize,
    /// A dark line around it.
    pub line: bool,
    /// In so many steps from dark to light.
    pub steps: usize,
    /// Pictures a second for its movements.
    pub fps: f32,
}

impl Default for Drawn {
    fn default() -> Self {
        Self { from: Seen::Side, tall: 32, line: true, steps: 4, fps: 8.0 }
    }
}

/// The most pixels a sprite has each way, and the most pictures.
const SIDE: usize = 64;
const PICTURES: usize = 48;

/// A sprite drawn after a model: how it stands, or all of its movements, picture by picture.
pub fn sprite(model: &Model, how: Drawn) -> Sprite {
    /// Each pixel is looked at so many times each way.
    const FINE: usize = 4;
    /// Darker than this is what the line around it is, against what it goes around.
    const LINE: f32 = 0.10;
    // Which moments.
    let mut reels = Vec::new();
    let mut moments: Vec<(Option<usize>, f32)> = Vec::new();
    for (i, c) in model.clips.iter().enumerate() {
        let many = ((c.seconds * how.fps).round() as usize).clamp(2, 12);
        if moments.len() + many > PICTURES {
            break;
        }
        let from = moments.len();
        // (What goes round does not show its first moment twice.)
        moments.extend((0..many).map(|k| (Some(i), c.seconds * k as f32 / (many - usize::from(!c.again)) as f32)));
        reels.push(Reel { name: c.name.clone(), from, to: moments.len() - 1, fps: (many as f32 / c.seconds.max(0.05)).clamp(0.5, 30.0) });
    }
    if moments.is_empty() {
        moments.push((None, 0.0));
    }
    let turn = how.from.turn();
    let shots: Vec<Vec<(Part, Net)>> = moments.iter().map(|(c, t)| shapes::posed(model, &model.pose(c.and_then(|c| model.clips.get(c)), *t))).collect();
    let (lo, hi) = reach(shots.iter().flatten().map(|n| &n.1), turn);
    let size = (hi - lo).truncate().max(Vec2::splat(0.01));
    // The line needs a pixel on every side.
    let edge = if how.line { 2 } else { 0 };
    let tall = how.tall.clamp(6, SIDE);
    let mut pixel = size.y / (tall - edge) as f32;
    if size.x / pixel > (SIDE - edge) as f32 {
        pixel = size.x / (SIDE - edge) as f32;
    }
    let count = |s: f32| ((s / pixel - 1e-3).ceil() as usize + edge).clamp(1, SIDE);
    let (w, h) = (count(size.x), count(size.y));
    // It stands on the lowest row (or the one above, if there is a line around it).
    let middle = Vec3::new((lo.x + hi.x) * 0.5, lo.y + (h as f32 * 0.5 - edge as f32 * 0.5) * pixel, 0.0);
    let frame = Frame { turn, middle: turn * middle, tall: h as f32 * 0.5 * pixel };
    let steps = how.steps.clamp(1, 6) as f32;
    let pictures: Vec<Vec<Option<Vec3>>> = shots.iter().map(|nets| {
        let dots = draw(nets, frame, w * FINE, h * FINE);
        let mut out: Vec<Option<Vec3>> = (0..w * h).map(|i| {
            let (x, y) = (i % w * FINE, i / w * FINE);
            let here: Vec<&Dot> = (0..FINE * FINE).map(|k| &dots[(y + k / FINE) * w * FINE + x + k % FINE]).filter(|d| d.seen).collect();
            if here.len() * 5 < FINE * FINE * 2 {
                return None;
            }
            // The color most of it has, not a mixture: edges stay clean.
            let ink = here.iter().max_by_key(|d| here.iter().filter(|o| o.ink.distance_squared(d.ink) < 0.002).count())?.ink;
            let lit = here.iter().map(|d| d.lit).sum::<f32>() / here.len() as f32;
            let step = ((lit.clamp(0.25, 1.2) - 0.25) / 0.95 * (steps - 1.0)).round() / (steps - 1.0).max(1.0);
            // Shadows go to blue, and light to yellow.
            let k = 0.36 + 0.84 * step;
            Some(ink * k * Vec3::new(0.86 + 0.18 * step, 0.92 + 0.09 * step, 1.16 - 0.2 * step))
        }).collect();
        if how.line {
            let was = out.clone();
            let at = |x: isize, y: isize| (x >= 0 && y >= 0 && x < w as isize && y < h as isize).then(|| was[y as usize * w + x as usize]).flatten();
            for i in (0..w * h).filter(|i| was[*i].is_none()) {
                let (x, y) = ((i % w) as isize, (i / w) as isize);
                out[i] = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().find_map(|(a, b)| at(x + a, y + b)).map(|c| c * LINE + Vec3::new(0.004, 0.003, 0.010));
            }
        }
        out
    }).collect();
    let mut inks: Vec<(Vec3, usize)> = Vec::new();
    for c in pictures.iter().flatten().flatten().map(|c| Vec3::from(screen(*c).map(|v| v as f32 / 255.0))) {
        match inks.iter_mut().find(|i| i.0.distance_squared(c) < 1e-5) {
            Some(i) => i.1 += 1,
            None => inks.push((c, 1)),
        }
    }
    // Too many: those most alike become one, the more often used one counting for more.
    while inks.len() > INKS.len() {
        let mut best = (f32::MAX, 0, 1);
        for i in 0..inks.len() {
            for k in i + 1..inks.len() {
                let far = inks[i].0.distance_squared(inks[k].0) * inks[i].1.min(inks[k].1) as f32;
                if far < best.0 {
                    best = (far, i, k);
                }
            }
        }
        let b = inks.remove(best.2);
        let a = &mut inks[best.1];
        *a = ((a.0 * a.1 as f32 + b.0 * b.1 as f32) / (a.1 + b.1) as f32, a.1 + b.1);
    }
    let inks: Vec<Vec3> = inks.into_iter().map(|i| i.0).collect();
    let letter = |c: &Option<Vec3>| c.map_or('.', |c| {
        let c = Vec3::from(screen(c).map(|v| v as f32 / 255.0));
        let i = (0..inks.len()).min_by(|a, b| inks[*a].distance_squared(c).total_cmp(&inks[*b].distance_squared(c))).unwrap_or(0);
        INKS.as_bytes()[i] as char
    });
    let frames = pictures.iter().map(|p| p.chunks(w).map(|r| r.iter().map(letter).collect()).collect()).collect();
    Sprite { inks, frames, reels }.sane()
}

/// A plain ball of some stuff, for lists of them.
pub fn sample(stuff: &Part, side: usize) -> Vec<[u8; 4]> {
    let mut p = stuff.clone();
    p.at = Vec3::ZERO;
    p.size = Vec3::ONE;
    small(&Model::of(vec![p]), side, best())
}

#[cfg(test)]
mod tests {
    use super::*;
    use oz_lathe::assets::Form;

    #[test]
    fn a_small_picture_shows_the_thing_and_nothing_beside_it() {
        let p = small(&Model::of(vec![Part::new(Form::Ball, [3.0, 7.0, 1.0], [2.0; 3], "#ff0000")]), 32, best());
        assert_eq!((p[0][3], p[16 * 32 + 16][3]), (0, 255));
        let m = p[16 * 32 + 16];
        assert!(m[0] > 120 && m[1] < 40, "{m:?}");
    }

    #[test]
    fn a_sprite_has_all_movements_and_not_too_many_colors() {
        let parts = (0..30).map(|i| Part::new(Form::Block, [0.0, i as f32 * 0.1, 0.0], [1.0 - i as f32 * 0.03, 0.1, 0.4], &format!("#{:02x}{:02x}80", i * 8, 255 - i * 8)).on("arm")).collect();
        let m = Model::of(parts).limb("arm", "", [0.0; 3]).clip("run", 0.5, true, &[(0.0, "arm", [0.0; 3]), (0.25, "arm", [40.0, 0.0, 0.0])]).clip("jump", 1.0, false, &[(0.0, "arm", [0.0; 3])]);
        for from in Seen::ALL {
            let s = sprite(&m, Drawn { from, ..Drawn::default() });
            assert_eq!(s.reels.iter().map(|r| (r.name.as_str(), r.from, r.to)).collect::<Vec<_>>(), [("run", 0, 3), ("jump", 4, 11)]);
            assert!(s.inks.len() <= INKS.len() && s.frames.len() == 12);
            let (w, h) = s.size();
            assert!(w <= SIDE && h <= SIDE && (from == Seen::Above || h == 32), "{from:?} {w} {h}");
        }
    }

    #[test]
    fn it_stands_on_the_lowest_row() {
        let m = Model::of(vec![Part::new(Form::Block, [0.0, 0.5, 0.0], [1.0; 3], "#40a040")]);
        let s = sprite(&m, Drawn { tall: 16, line: false, from: Seen::Front, ..Drawn::default() });
        assert!(s.frames[0].last().is_some_and(|r| r.contains(|c| c != '.')), "{:?}", s.frames[0]);
    }
}
