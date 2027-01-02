//! What guns are made of and look like: cut from plates with worn edges, turned barrels, screws, slots and rails.
//! They point to +X, Y is up, and a narrow band on each has the color of its rarity.

use crate::items::{Part, Rarity, gun};
use oz_arcade::prelude::*;
use oz_core::texture::Surface;
use std::{f32::consts::TAU, ops::Mul};

/// Who looks at it: a small picture shows bare colors, the world what things are made of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Seen {
    Picture,
    World,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Finish {
    /// Oiled steel, scratched.
    Steel,
    /// Plastic and rubber: no shine.
    Matte,
    /// Painted over, and the paint is chipped.
    Painted,
    Wood,
    /// The band of its rarity: the plain color.
    Band,
}

/// What a piece is made of, and its color.
#[derive(Clone, Copy, Debug)]
pub struct Coat {
    finish: Finish,
    color: Vec3,
}

impl Mul<f32> for Coat {
    type Output = Coat;
    fn mul(self, by: f32) -> Coat {
        Coat { color: self.color * by, ..self }
    }
}

impl Coat {
    const fn new(finish: Finish, r: f32, g: f32, b: f32) -> Self {
        Self { finish, color: Vec3::new(r, g, b) }
    }
    pub const fn band(color: Vec3) -> Self {
        Self { finish: Finish::Band, color }
    }
}

pub const BLACK: Coat = Coat::new(Finish::Matte, 0.050, 0.052, 0.057);
pub const IRON: Coat = Coat::new(Finish::Steel, 0.17, 0.18, 0.205);
pub const STEEL: Coat = Coat::new(Finish::Steel, 0.44, 0.45, 0.47);
pub const BRASS: Coat = Coat::new(Finish::Steel, 0.72, 0.47, 0.14);
pub const COPPER: Coat = Coat::new(Finish::Steel, 0.62, 0.28, 0.13);
const WOOD: Coat = Coat::new(Finish::Wood, 0.30, 0.125, 0.045);
const OLIVE: Coat = Coat::new(Finish::Painted, 0.135, 0.150, 0.075);
const SAND: Coat = Coat::new(Finish::Painted, 0.36, 0.275, 0.165);
const RED: Coat = Coat::new(Finish::Painted, 0.42, 0.050, 0.030);
/// What one sees in a hole.
const HOLE: Coat = Coat::new(Finish::Matte, 0.008, 0.008, 0.009);

/// Pictures of surfaces are darker than what they show; so much is given back. (Not all: the rest of the city is as dark.)
const LIGHTER: f32 = 1.35;
/// Their grain is so much finer here than on walls.
const FINER: f32 = 2.6;
/// Edges that hands and holsters have rubbed are so much lighter.
const WORN: f32 = 1.9;
/// How far edges are broken, at most, and as a share of how thick a piece is.
const BEVEL: f32 = 0.016;
const BEVEL_SHARE: f32 = 0.20;
/// Edges that turn less than this (as a cosine) are one round edge.
const ROUND: f32 = 0.80;

type At = (f32, f32);

/// Puts a gun together, lying on its side: X is forward, Y up, Z its thickness.
pub struct Smith<'a> {
    pub s: &'a mut Sculpt,
    band: Vec3,
    seen: Seen,
    /// Without the scope it comes with: another sight is on it.
    bare: bool,
}

impl<'a> Smith<'a> {
    pub fn new(s: &'a mut Sculpt, band: Vec3, seen: Seen) -> Self {
        s.finer(FINER);
        Self { s, band, seen, bare: false }
    }

    /// Takes what is next to be worked on, and says the color to give it.
    fn take(&mut self, coat: Coat) -> Vec3 {
        let world = self.seen == Seen::World;
        let light = if world { LIGHTER } else { 1.0 };
        match coat.finish {
            Finish::Band => { self.s.metal(Surface::Plain); return coat.color; }
            Finish::Steel => self.s.metal(if world { Surface::Grime } else { Surface::Plain }),
            Finish::Matte => self.s.of(if world { Surface::Adobe } else { Surface::Plain }),
            Finish::Painted => self.s.of(if world { Surface::Chipped } else { Surface::Plain }),
            Finish::Wood => self.s.of(if world { Surface::Grain } else { Surface::Plain }),
        };
        coat.color * light
    }

    /// A plate cut to this outline, so thick, its edges broken and worn bright.
    pub fn cut(&mut self, outline: &[At], thick: f32, coat: Coat) -> &mut Self {
        self.cut_at(outline, 0.0, thick, coat)
    }
    /// The same, with its middle at `z`.
    fn cut_at(&mut self, outline: &[At], z: f32, thick: f32, coat: Coat) -> &mut Self {
        let color = self.take(coat);
        let mut ring: Vec<Vec2> = outline.iter().map(|p| Vec2::new(p.0, p.1)).collect();
        let n = ring.len();
        if n < 3 {
            return self;
        }
        let twice: f32 = (0..n).map(|i| ring[i].perp_dot(ring[(i + 1) % n])).sum();
        if twice < 0.0 {
            ring.reverse();
        }
        // (`ways[i]` is where the edge from the ith corner looks to.)
        let ways: Vec<Vec2> = (0..n).map(|i| -(ring[(i + 1) % n] - ring[i]).perp().normalize_or(Vec2::Y)).collect();
        // (What is narrow has no room for more.)
        let shortest = (0..n).map(|i| ring[i].distance(ring[(i + 1) % n])).fold(f32::MAX, f32::min);
        let bevel = (thick * BEVEL_SHARE).min(BEVEL).min(shortest * 0.22);
        let inner: Vec<Vec2> = (0..n).map(|i| {
            let (a, b) = (ways[(i + n - 1) % n], ways[i]);
            ring[i] - (a + b) * (bevel / (1.0 + a.dot(b)).max(0.35))
        }).collect();
        let soft = |i: usize, edge: usize| {
            let (a, b) = (ways[(i + n - 1) % n], ways[i]);
            if a.dot(b) > ROUND { (a + b).normalize_or(ways[edge]) } else { ways[edge] }
        };
        let worn = if coat.finish == Finish::Steel || coat.finish == Finish::Painted { color * WORN } else { color * 1.25 };
        let (mut places, mut normals, mut colors, mut index) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let mut face = |corners: [Vec3; 4], looks: [Vec3; 4], color: Vec3| {
            debug_assert!((corners[1] - corners[0]).cross(corners[2] - corners[0]).dot(looks[0]) > -1e-6, "a face that looks inwards");
            let first = places.len() as u32;
            places.extend(corners.map(|c| c.to_array()));
            normals.extend(looks.map(|c| c.to_array()));
            colors.extend([[color.x, color.y, color.z, 1.0]; 4]);
            index.extend([0, 1, 2, 0, 2, 3].map(|k| first + k));
        };
        let (half, edge) = (thick * 0.5, thick * 0.5 - bevel);
        for i in 0..n {
            let j = (i + 1) % n;
            let (na, nb) = (soft(i, i), soft(j, i));
            let out = [na, nb, nb, na].map(|v| v.extend(0.0));
            face([ring[i].extend(z - edge), ring[j].extend(z - edge), ring[j].extend(z + edge), ring[i].extend(z + edge)], out, color);
            let up = [na, nb, nb, na].map(|v| (v.extend(0.0) + Vec3::Z).normalize());
            face([ring[i].extend(z + edge), ring[j].extend(z + edge), inner[j].extend(z + half), inner[i].extend(z + half)], up, worn);
            let down = [nb, na, na, nb].map(|v| (v.extend(0.0) - Vec3::Z).normalize());
            face([ring[j].extend(z - edge), ring[i].extend(z - edge), inner[i].extend(z - half), inner[j].extend(z - half)], down, worn);
        }
        let threes = triangles(&inner);
        for (side, out) in [(half, Vec3::Z), (-half, Vec3::NEG_Z)] {
            let first = places.len() as u32;
            places.extend(inner.iter().map(|p| p.extend(z + side).to_array()));
            normals.extend([out.to_array()].repeat(n));
            colors.extend([[color.x, color.y, color.z, 1.0]].repeat(n));
            for [a, b, c] in &threes {
                index.extend(if side > 0.0 { [a, b, c] } else { [a, c, b] }.map(|k| first + *k));
            }
        }
        self.s.net(places, normals, colors, index);
        self
    }
    /// From here to there, this thick.
    pub fn slab(&mut self, x: At, y: At, thick: f32, coat: Coat) -> &mut Self {
        self.cut(&[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)], thick, coat)
    }
    /// The same, leaning by so much around its own middle. Grips and magazines do.
    pub fn leans(&mut self, at: At, size: At, thick: f32, by: f32, coat: Coat) -> &mut Self {
        let turn = Vec2::from_angle(by);
        let corner = |x: f32, y: f32| {
            let p = Vec2::new(at.0, at.1) + turn.rotate(Vec2::new(x * size.0, y * size.1) * 0.5);
            (p.x, p.y)
        };
        self.cut(&[corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0)], thick, coat)
    }
    /// A strip bent along these points: the bow around a trigger, a wire stock.
    fn bent(&mut self, way: &[At], wide: f32, thick: f32, coat: Coat) -> &mut Self {
        let p: Vec<Vec2> = way.iter().map(|p| Vec2::new(p.0, p.1)).collect();
        let side = |i: usize| {
            let (a, b) = (p[i.saturating_sub(1)], p[(i + 1).min(p.len() - 1)]);
            (b - a).perp().normalize_or(Vec2::Y) * wide * 0.5
        };
        let there = (0..p.len()).map(|i| p[i] - side(i));
        let back = (0..p.len()).rev().map(|i| p[i] + side(i));
        let outline: Vec<At> = there.chain(back).map(|v| (v.x, v.y)).collect();
        self.cut(&outline, thick, coat)
    }
    pub fn cube(&mut self, middle: Vec3, size: Vec3, coat: Coat) -> &mut Self {
        let (x, y) = (size.x * 0.5, size.y * 0.5);
        self.cut_at(&[(middle.x - x, middle.y - y), (middle.x + x, middle.y - y), (middle.x + x, middle.y + y), (middle.x - x, middle.y + y)], middle.z, size.z, coat)
    }
    pub fn rod(&mut self, from: Vec3, to: Vec3, thick: f32, coat: Coat) -> &mut Self {
        let color = self.take(coat);
        self.s.rod(from, to, thick, thick, color);
        self
    }
    pub fn barrel(&mut self, x: At, y: f32, thick: f32, coat: Coat) -> &mut Self {
        self.cone(x, y, (thick, thick), coat)
    }
    pub fn cone(&mut self, x: At, y: f32, thick: At, coat: Coat) -> &mut Self {
        let color = self.take(coat);
        self.s.rod(Vec3::new(x.0, y, 0.0), Vec3::new(x.1, y, 0.0), thick.0, thick.1, color);
        self
    }
    /// A barrel's end: a bright rim where it is worn, and the hole.
    fn bore(&mut self, x: f32, y: f32, thick: f32) -> &mut Self {
        self.barrel((x, x + 0.005), y, thick * 0.92, STEEL).barrel((x + 0.005, x + 0.009), y, thick * 0.60, HOLE)
    }
    /// The color of its rarity, all around.
    pub fn band(&mut self, x: At, y: At, thick: f32) -> &mut Self {
        let coat = Coat::band(self.band);
        // (Its ends are iron: who holds the gun looks at it from behind.)
        self.slab(x, y, thick, coat).slab((x.0 - 0.003, x.1 + 0.003), (y.0 + 0.005, y.1 - 0.005), thick - 0.010, IRON)
    }
    /// The bow around the trigger, and the trigger.
    fn trigger(&mut self, x: f32, y: f32) -> &mut Self {
        self.bent(&[(x - 0.085, y + 0.01), (x - 0.080, y - 0.07), (x - 0.045, y - 0.105), (x + 0.045, y - 0.105), (x + 0.085, y - 0.07), (x + 0.095, y + 0.01)], 0.018, 0.045, IRON)
            .bent(&[(x - 0.005, y + 0.01), (x + 0.006, y - 0.03), (x + 0.004, y - 0.055), (x + 0.018, y - 0.080)], 0.018, 0.026, STEEL)
    }
    /// A handle for one hand, from under a receiver at `at` downwards, leaning back.
    fn grip(&mut self, at: At, coat: Coat) -> &mut Self {
        let (x, y) = at;
        let p = |a: f32, b: f32| (x + a, y + b);
        self.cut(&[p(-0.075, 0.03), p(-0.085, -0.03), p(-0.060, -0.10), p(-0.085, -0.20), p(-0.120, -0.315), p(-0.105, -0.335), p(0.010, -0.335), p(0.020, -0.315), p(0.035, -0.22), p(0.048, -0.15), p(0.045, -0.08), p(0.070, 0.0), p(0.075, 0.03)], 0.105, coat)
            .slots((-0.060 + x, 0.000 + x), 5, (y - 0.25, y - 0.10), 0.109, coat * 0.45, -0.32)
    }
    /// Notches across something, to hold on to: so many, dark, standing out by next to nothing.
    fn slots(&mut self, x: At, many: usize, y: At, thick: f32, coat: Coat, lean: f32) -> &mut Self {
        let step = (x.1 - x.0) / many as f32;
        for i in 0..many {
            let at = x.0 + step * (i as f32 + 0.5);
            self.leans((at, (y.0 + y.1) * 0.5), (step * 0.42, y.1 - y.0), thick, lean, coat);
        }
        self
    }
    /// Notches across something, standing out. Parts have them.
    pub fn ribs(&mut self, x: At, many: usize, y: At, thick: f32, coat: Coat) -> &mut Self {
        self.slots(x, many, y, thick, coat, 0.0)
    }
    /// Screws and pins that go right through.
    fn pins(&mut self, at: &[At], thick: f32) -> &mut Self {
        for (x, y) in at {
            let out = thick * 0.5 + 0.005;
            self.rod(Vec3::new(*x, *y, -out), Vec3::new(*x, *y, out), 0.0145, STEEL);
            self.rod(Vec3::new(*x, *y, -out - 0.002), Vec3::new(*x, *y, out + 0.002), 0.0060, HOLE);
        }
        self
    }
    /// The toothed rail that things are clamped on.
    fn rail(&mut self, x: At, y: f32, wide: f32) -> &mut Self {
        let many = ((x.1 - x.0) / 0.040).round().max(2.0) as usize;
        self.slab(x, (y, y + 0.016), wide * 0.72, IRON * 0.8).ribs((x.0, x.1), many, (y + 0.014, y + 0.034), wide, IRON)
    }
    /// The hole that empty shells fly out of, with the bolt in it, on the right side.
    fn port(&mut self, x: At, y: At, thick: f32) -> &mut Self {
        let (mx, my, z) = ((x.0 + x.1) * 0.5, (y.0 + y.1) * 0.5, thick * 0.5);
        self.cube(Vec3::new(mx, my, z), Vec3::new(x.1 - x.0, y.1 - y.0, 0.010), HOLE).cube(Vec3::new(mx - (x.1 - x.0) * 0.12, my, z + 0.002), Vec3::new((x.1 - x.0) * 0.70, (y.1 - y.0) * 0.62, 0.012), STEEL)
    }
    /// A scope on two feet.
    pub fn scope(&mut self, x: At, y: f32, thick: f32) -> &mut Self {
        let long = x.1 - x.0;
        for k in [0.28, 0.64] {
            let at = x.0 + long * k;
            self.slab((at - long * 0.035, at + long * 0.035), (y - thick - 0.045, y), 0.05, IRON).barrel((at - long * 0.032, at + long * 0.032), y, thick * 1.12, IRON);
        }
        self.barrel((x.0 + long * 0.14, x.1 - long * 0.20), y, thick, BLACK).cone((x.1 - long * 0.27, x.1 - long * 0.17), y, (thick, thick * 1.45), BLACK).barrel((x.1 - long * 0.17, x.1), y, thick * 1.45, BLACK);
        self.cone((x.0 + long * 0.12, x.0 + long * 0.18), y, (thick * 1.25, thick), BLACK).barrel((x.0, x.0 + long * 0.12), y, thick * 1.25, BLACK);
        // (Two drums to set it with.)
        let middle = x.0 + long * 0.46;
        self.rod(Vec3::new(middle, y, 0.0), Vec3::new(middle, y + thick * 1.75, 0.0), thick * 0.52, IRON).rod(Vec3::new(middle, y, 0.0), Vec3::new(middle, y, thick * 1.75), thick * 0.52, IRON);
        for (at, thick) in [(x.1, thick * 1.24), (x.0 - 0.006, thick * 1.02)] {
            self.s.glow(0.35).rod(Vec3::new(at, y, 0.0), Vec3::new(at + 0.006, y, 0.0), thick, thick, Vec3::new(0.20, 0.32, 0.55));
        }
        self
    }
    fn own_scope(&mut self, x: At, y: f32, thick: f32) -> &mut Self {
        if self.bare { self } else { self.scope(x, y, thick) }
    }
    /// Six of something around an axis along X.
    fn six(&mut self, x: At, y: f32, out: f32, thick: f32, from: f32, coat: Coat) -> &mut Self {
        for i in 0..6 {
            let (sin, cos) = (i as f32 * TAU / 6.0 + from).sin_cos();
            self.rod(Vec3::new(x.0, y + sin * out, cos * out), Vec3::new(x.1, y + sin * out, cos * out), thick, coat);
        }
        self
    }
    /// Two legs in front, a little apart.
    fn legs(&mut self, x: f32, y: f32, long: f32) -> &mut Self {
        for side in [-1.0, 1.0] {
            let (from, knee) = (Vec3::new(x, y, side * 0.03), Vec3::new(x - 0.03, y - long * 0.55, side * 0.085));
            let foot = Vec3::new(x - 0.055, y - long, side * 0.125);
            self.rod(from, knee, 0.017, IRON).rod(knee, foot, 0.011, STEEL).cube(foot, Vec3::new(0.045, 0.020, 0.035), BLACK);
        }
        self.cube(Vec3::new(x, y, 0.0), Vec3::new(0.05, 0.045, 0.09), IRON)
    }
}

/// An outline that goes around against the clock, cut into triangles ear by ear.
fn triangles(ring: &[Vec2]) -> Vec<[u32; 3]> {
    let mut left: Vec<usize> = (0..ring.len()).collect();
    let mut made = Vec::new();
    while left.len() > 3 {
        let n = left.len();
        let ear = (0..n).find(|i| {
            let (a, b, c) = (ring[left[(i + n - 1) % n]], ring[left[*i]], ring[left[(i + 1) % n]]);
            (b - a).perp_dot(c - b) > 0.0 && !left.iter().any(|k| {
                let p = ring[*k];
                p != a && p != b && p != c && (b - a).perp_dot(p - a) >= 0.0 && (c - b).perp_dot(p - b) >= 0.0 && (a - c).perp_dot(p - c) >= 0.0
            })
        });
        // (None: it crosses itself. Something is drawn all the same.)
        let i = ear.unwrap_or(0);
        made.push([left[(i + n - 1) % n] as u32, left[i] as u32, left[(i + 1) % n] as u32]);
        left.remove(i);
    }
    if let [a, b, c] = left[..] {
        made.push([a as u32, b as u32, c as u32]);
    }
    made
}

/// The nth of [`crate::items::GUNS`].
/// (`bare`: without the scope it comes with, for it has another sight.)
pub fn weapon(s: &mut Sculpt, n: u8, band: Vec3, seen: Seen, bare: bool) {
    let mut w = Smith::new(s, band, seen);
    w.bare = bare;
    match gun(n).looks() {
        "PISTOL" => {
            // The frame with its handle in one piece, the slide on top.
            w.cut(&[(-0.355, 0.045), (-0.300, -0.010), (-0.285, -0.060), (-0.305, -0.20), (-0.350, -0.435), (-0.340, -0.465), (-0.165, -0.465), (-0.150, -0.44), (-0.115, -0.28), (-0.110, -0.17), (-0.075, -0.075), (0.10, -0.060), (0.335, -0.055), (0.350, -0.035), (0.350, 0.050), (-0.31, 0.055)], 0.112, BLACK);
            w.cut(&[(-0.300, 0.060), (0.400, 0.060), (0.425, 0.085), (0.425, 0.165), (0.400, 0.200), (-0.285, 0.200), (-0.305, 0.180)], 0.128, IRON);
            w.cut(&[(-0.290, -0.10), (-0.317, -0.26), (-0.338, -0.40), (-0.185, -0.40), (-0.150, -0.25), (-0.140, -0.13), (-0.165, -0.095)], 0.128, WOOD).pins(&[(-0.215, -0.13), (-0.262, -0.37)], 0.128);
            w.cut(&[(-0.362, -0.462), (-0.150, -0.462), (-0.140, -0.492), (-0.355, -0.492)], 0.118, IRON).trigger(0.030, -0.060);
            w.slots((-0.280, -0.150), 6, (0.075, 0.185), 0.1315, IRON * 0.35, 0.10).slots((0.270, 0.360), 4, (0.075, 0.185), 0.1315, IRON * 0.35, 0.10).port((-0.020, 0.090), (0.105, 0.198), 0.128);
            w.band((0.165, 0.205), (0.057, 0.203), 0.134).cut(&[(-0.285, 0.198), (-0.225, 0.198), (-0.235, 0.228), (-0.275, 0.228)], 0.075, IRON).cut(&[(0.335, 0.198), (0.380, 0.198), (0.365, 0.226), (0.350, 0.226)], 0.022, IRON);
            w.leans((-0.335, 0.095), (0.055, 0.035), 0.034, 0.7, STEEL).barrel((0.410, 0.440), 0.125, 0.040, STEEL).bore(0.440, 0.125, 0.036).pins(&[(-0.10, 0.02), (0.13, -0.01)], 0.112);
            w.slab((-0.09, 0.02), (0.028, 0.046), 0.128, IRON);
        }
        "REVOLVER" => {
            // A bridge over the drum, a rib on the barrel, and a handle of walnut.
            w.cut(&[(-0.235, 0.155), (-0.255, 0.02), (-0.235, -0.085), (-0.10, -0.085), (0.14, -0.065), (0.160, 0.02), (0.160, 0.205), (0.135, 0.222), (-0.17, 0.222)], 0.080, STEEL);
            w.barrel((0.14, 0.620), 0.130, 0.054, STEEL).cut(&[(0.14, 0.015), (0.560, 0.015), (0.600, 0.045), (0.600, 0.10), (0.14, 0.10)], 0.056, STEEL).cut(&[(0.14, 0.168), (0.61, 0.168), (0.61, 0.196), (0.14, 0.205)], 0.040, STEEL);
            w.slots((0.20, 0.54), 5, (0.172, 0.190), 0.044, HOLE, 0.0).barrel((0.18, 0.54), 0.052, 0.022, IRON).bore(0.620, 0.130, 0.050);
            w.barrel((-0.140, 0.105), 0.085, 0.122, IRON).six((-0.055, 0.110), 0.085, 0.121, 0.030, 0.52, HOLE).six((-0.148, -0.139), 0.085, 0.080, 0.034, 0.0, BRASS);
            w.cut(&[(-0.185, -0.075), (-0.240, 0.060), (-0.275, 0.085), (-0.305, 0.050), (-0.335, -0.06), (-0.395, -0.21), (-0.445, -0.345), (-0.420, -0.385), (-0.300, -0.385), (-0.270, -0.35), (-0.235, -0.22), (-0.175, -0.13)], 0.108, WOOD);
            w.pins(&[(-0.315, -0.19)], 0.108).cut(&[(-0.215, 0.150), (-0.235, 0.245), (-0.300, 0.265), (-0.310, 0.245), (-0.265, 0.215), (-0.255, 0.130)], 0.034, IRON).trigger(0.005, -0.075);
            w.band((0.430, 0.470), (0.010, 0.2000), 0.115).cut(&[(0.530, 0.196), (0.600, 0.196), (0.590, 0.240), (0.570, 0.240)], 0.020, IRON).pins(&[(-0.19, 0.03), (-0.19, 0.17), (0.11, -0.03)], 0.080);
        }
        "MACHINE PISTOL" => {
            w.cut(&[(-0.345, 0.03), (-0.33, 0.0), (0.30, 0.0), (0.345, 0.04), (0.345, 0.185), (0.315, 0.220), (-0.315, 0.220), (-0.345, 0.190)], 0.132, IRON).cut(&[(-0.24, 0.01), (-0.235, -0.10), (-0.245, -0.34), (-0.225, -0.36), (-0.085, -0.36), (-0.065, -0.33), (-0.045, -0.08), (-0.02, 0.01)], 0.112, BLACK);
            w.slots((-0.215, -0.085), 6, (-0.30, -0.08), 0.116, BLACK * 0.4, -0.03).cut(&[(-0.222, -0.35), (-0.235, -0.60), (-0.220, -0.615), (-0.105, -0.615), (-0.095, -0.60), (-0.090, -0.35)], 0.078, IRON).slots((-0.205, -0.115), 2, (-0.57, -0.40), 0.082, HOLE, 0.02);
            w.trigger(0.075, 0.0).cut(&[(0.225, 0.01), (0.235, -0.15), (0.250, -0.215), (0.325, -0.215), (0.330, -0.14), (0.315, 0.01)], 0.078, BLACK).slots((0.240, 0.317), 1, (-0.18, -0.03), 0.082, BLACK * 0.5, 0.0);
            w.barrel((0.34, 0.50), 0.125, 0.040, STEEL).barrel((0.34, 0.40), 0.125, 0.058, IRON).bore(0.500, 0.125, 0.038).band((-0.155, -0.115), (-0.004, 0.224), 0.138).port((-0.03, 0.13), (0.10, 0.185), 0.132);
            w.bent(&[(-0.34, 0.175), (-0.58, 0.175), (-0.615, 0.15), (-0.630, -0.07), (-0.605, -0.09)], 0.024, 0.050, STEEL).slab((-0.30, 0.20), (0.220, 0.232), 0.060, BLACK).cut(&[(-0.27, 0.23), (-0.20, 0.23), (-0.21, 0.262), (-0.26, 0.262)], 0.055, IRON).cut(&[(0.25, 0.22), (0.31, 0.22), (0.29, 0.262), (0.27, 0.262)], 0.020, IRON);
            w.pins(&[(-0.30, 0.05), (0.17, 0.05), (0.29, 0.05)], 0.132).rod(Vec3::new(0.02, 0.235, 0.0), Vec3::new(0.02, 0.268, 0.0), 0.022, STEEL);
        }
        "SMG" => {
            w.cut(&[(-0.305, 0.03), (-0.285, -0.02), (0.300, -0.02), (0.335, 0.02), (0.335, 0.175), (0.300, 0.200), (-0.275, 0.200), (-0.305, 0.170)], 0.128, IRON).cut(&[(-0.26, -0.018), (0.10, -0.018), (0.09, -0.055), (-0.24, -0.055)], 0.105, BLACK);
            w.cut(&[(0.325, 0.015), (0.545, 0.030), (0.560, 0.055), (0.560, 0.150), (0.545, 0.172), (0.325, 0.180)], 0.118, BLACK).slots((0.350, 0.540), 5, (0.065, 0.135), 0.122, HOLE, 0.0).barrel((0.55, 0.64), 0.10, 0.036, STEEL).barrel((0.600, 0.680), 0.10, 0.050, IRON).six((0.615, 0.665), 0.10, 0.046, 0.010, 0.0, HOLE).bore(0.680, 0.10, 0.044);
            w.grip((-0.145, -0.045), BLACK).trigger(0.005, -0.050);
            // (Its magazine is a little bent.)
            w.cut(&[(0.105, -0.01), (0.110, -0.20), (0.130, -0.38), (0.160, -0.520), (0.285, -0.495), (0.255, -0.36), (0.235, -0.20), (0.230, -0.01)], 0.080, IRON).cut(&[(0.150, -0.515), (0.292, -0.487), (0.298, -0.520), (0.152, -0.552)], 0.092, BLACK).slots((0.140, 0.210), 2, (-0.42, -0.10), 0.084, IRON * 0.5, 0.10).slab((0.09, 0.245), (-0.085, -0.01), 0.110, IRON);
            w.cut(&[(-0.305, 0.150), (-0.620, 0.150), (-0.690, 0.165), (-0.712, 0.140), (-0.705, -0.135), (-0.665, -0.145), (-0.630, 0.020), (-0.560, 0.075), (-0.305, 0.085)], 0.078, BLACK).slab((-0.728, -0.700), (-0.14, 0.160), 0.096, BLACK * 0.7).slots((-0.56, -0.36), 3, (0.100, 0.135), 0.082, BLACK * 0.4, 0.4);
            w.band((-0.215, -0.175), (-0.024, 0.204), 0.134).port((-0.035, 0.120), (0.095, 0.165), 0.128).rail((-0.20, 0.26), 0.200, 0.062).pins(&[(-0.26, 0.025), (-0.08, 0.025), (0.28, 0.03)], 0.128).cut(&[(0.485, 0.17), (0.545, 0.17), (0.530, 0.245), (0.505, 0.245)], 0.030, IRON);
            w.rod(Vec3::new(0.20, 0.155, 0.0), Vec3::new(0.20, 0.155, -0.11), 0.016, STEEL);
        }
        "SHOTGUN" => {
            w.cut(&[(-0.275, 0.10), (-0.255, -0.01), (-0.225, -0.035), (0.135, -0.035), (0.165, -0.01), (0.165, 0.155), (0.145, 0.172), (-0.175, 0.172)], 0.122, IRON).barrel((0.14, 0.965), 0.122, 0.044, IRON).barrel((0.14, 0.875), 0.020, 0.040, IRON * 0.85).barrel((0.860, 0.890), 0.020, 0.046, STEEL);
            w.slab((0.16, 0.94), (0.164, 0.178), 0.024, IRON).slots((0.18, 0.92), 15, (0.156, 0.170), 0.018, HOLE, 0.0).slab((0.820, 0.852), (-0.01, 0.15), 0.066, IRON).bore(0.965, 0.122, 0.043);
            w.cut(&[(0.330, 0.045), (0.345, -0.050), (0.375, -0.068), (0.625, -0.068), (0.655, -0.045), (0.665, 0.045), (0.640, 0.062), (0.350, 0.062)], 0.128, WOOD).slots((0.370, 0.630), 9, (-0.050, 0.045), 0.1315, WOOD * 0.35, 0.0);
            // The stock: a narrow wrist behind the trigger, a comb, and a rubber end.
            w.cut(&[(-0.235, 0.110), (-0.235, -0.030), (-0.330, -0.085), (-0.420, -0.120), (-0.600, -0.185), (-0.930, -0.290), (-0.945, -0.075), (-0.930, -0.030), (-0.640, 0.000), (-0.560, 0.005), (-0.480, -0.010), (-0.400, 0.030), (-0.330, 0.085)], 0.092, WOOD).cut(&[(-0.928, -0.292), (-0.942, -0.070), (-0.930, -0.026), (-0.960, -0.030), (-0.974, -0.075), (-0.960, -0.300)], 0.098, BLACK);
            w.slots((-0.43, -0.34), 4, (-0.075, -0.010), 0.096, WOOD * 0.4, 0.5).trigger(-0.120, -0.030).port((-0.060, 0.110), (0.060, 0.135), 0.122).band((-0.190, -0.155), (-0.040, 0.177), 0.128).ball(Vec3::new(0.935, 0.188, 0.0), 0.013, BRASS);
            // Spare shells in loops on its left side.
            w.cube(Vec3::new(0.0, 0.045, -0.070), Vec3::new(0.27, 0.050, 0.022), BLACK);
            for i in 0..5 {
                let x = -0.10 + i as f32 * 0.05;
                w.rod(Vec3::new(x, -0.005, -0.090), Vec3::new(x, 0.105, -0.090), 0.0205, RED).rod(Vec3::new(x, -0.022, -0.090), Vec3::new(x, 0.006, -0.090), 0.0220, BRASS);
            }
            w.pins(&[(-0.14, 0.0), (0.09, 0.0)], 0.122);
        }
        "ASSAULT RIFLE" => {
            w.cut(&[(-0.310, 0.10), (-0.300, -0.02), (0.215, -0.02), (0.225, 0.115), (0.215, 0.135), (-0.290, 0.135)], 0.116, IRON).cut(&[(-0.300, 0.130), (0.060, 0.130), (0.060, 0.175), (0.035, 0.198), (-0.255, 0.198), (-0.295, 0.175)], 0.100, IRON * 1.15).slots((-0.24, 0.04), 7, (0.140, 0.190), 0.104, IRON * 0.5, 0.0);
            w.cut(&[(0.215, 0.110), (0.225, 0.015), (0.260, -0.005), (0.610, 0.010), (0.640, 0.035), (0.640, 0.105)], 0.122, WOOD).cut(&[(0.230, 0.112), (0.620, 0.112), (0.600, 0.172), (0.250, 0.176)], 0.096, WOOD).slots((0.300, 0.580), 3, (0.128, 0.156), 0.100, HOLE, 0.0).barrel((0.06, 0.24), 0.155, 0.036, IRON);
            w.barrel((0.62, 0.940), 0.075, 0.028, IRON).barrel((0.61, 0.760), 0.145, 0.022, IRON).cut(&[(0.735, 0.045), (0.800, 0.045), (0.800, 0.105), (0.775, 0.175), (0.735, 0.175)], 0.052, IRON).cut(&[(0.845, 0.045), (0.900, 0.045), (0.890, 0.155), (0.880, 0.245), (0.868, 0.245), (0.855, 0.155)], 0.026, IRON);
            w.barrel((0.925, 1.015), 0.075, 0.042, IRON).slots((0.940, 1.000), 2, (0.060, 0.090), 0.088, HOLE, 0.0).bore(1.015, 0.075, 0.038).grip((-0.150, -0.030), BLACK).trigger(-0.020, -0.020);
            // The bent magazine, pressed from sheet steel.
            w.cut(&[(0.070, -0.01), (0.078, -0.15), (0.110, -0.290), (0.170, -0.420), (0.240, -0.520), (0.345, -0.440), (0.280, -0.345), (0.235, -0.240), (0.212, -0.130), (0.208, -0.01)], 0.078, IRON * 1.1);
            for (x, y, by) in [(0.142, -0.10, 0.06), (0.162, -0.21, 0.22), (0.202, -0.32, 0.45), (0.257, -0.425, 0.60)] {
                w.leans((x, y), (0.100, 0.020), 0.084, by, IRON * 0.7);
            }
            w.leans((0.300, -0.492), (0.145, 0.026), 0.088, 0.66, IRON);
            w.cut(&[(-0.290, 0.120), (-0.295, 0.0), (-0.360, -0.025), (-0.560, -0.085), (-0.800, -0.165), (-0.830, 0.020), (-0.815, 0.050), (-0.560, 0.075), (-0.400, 0.105)], 0.082, WOOD).cut(&[(-0.798, -0.168), (-0.828, 0.020), (-0.815, 0.054), (-0.845, 0.050), (-0.860, 0.015), (-0.832, -0.180)], 0.086, IRON).pins(&[(-0.340, 0.050), (-0.26, 0.02), (-0.06, 0.02), (0.17, 0.02)], 0.114);
            w.band((-0.225, -0.190), (-0.025, 0.203), 0.122).port((-0.02, 0.120), (0.060, 0.120), 0.116).cut(&[(0.02, 0.18), (0.13, 0.18), (0.12, 0.215), (0.03, 0.225)], 0.045, IRON).rod(Vec3::new(0.095, 0.095, 0.0), Vec3::new(0.095, 0.095, 0.105), 0.013, STEEL);
        }
        "MARKSMAN RIFLE" => {
            w.cut(&[(-0.305, 0.100), (-0.295, 0.050), (0.235, 0.050), (0.245, 0.100), (0.225, 0.150), (-0.270, 0.150)], 0.100, IRON).barrel((0.22, 1.170), 0.095, 0.027, IRON).cone((0.20, 0.50), 0.095, (0.044, 0.030), IRON);
            // One piece of laminate from end to end, with a hole for the thumb.
            w.cut(&[(-0.300, 0.065), (-0.345, 0.045), (-0.400, 0.085), (-0.460, 0.100), (-0.880, 0.080), (-0.895, -0.155), (-0.870, -0.170), (-0.560, -0.095), (-0.440, -0.085), (-0.365, -0.190), (-0.325, -0.310), (-0.215, -0.310), (-0.195, -0.28), (-0.180, -0.15), (-0.145, -0.050), (0.10, -0.045), (0.560, -0.010), (0.640, 0.020), (0.640, 0.085), (0.235, 0.085), (0.220, 0.065)], 0.098, OLIVE);
            w.cut(&[(-0.640, 0.098), (-0.450, 0.108), (-0.460, 0.145), (-0.640, 0.140)], 0.076, BLACK).cut(&[(-0.875, -0.172), (-0.890, 0.082), (-0.920, 0.080), (-0.925, -0.165)], 0.094, BLACK).slots((-0.290, -0.220), 4, (-0.27, -0.14), 0.102, OLIVE * 0.45, -0.2).slots((0.320, 0.580), 4, (0.025, 0.060), 0.102, HOLE, 0.0);
            w.cut(&[(0.00, -0.03), (0.005, -0.185), (0.155, -0.195), (0.165, -0.03)], 0.074, IRON).slab((-0.005, 0.163), (-0.212, -0.188), 0.084, BLACK).trigger(-0.065, -0.045);
            w.barrel((1.150, 1.270), 0.095, 0.045, IRON).slots((1.175, 1.250), 3, (0.075, 0.115), 0.094, HOLE, 0.25).bore(1.270, 0.095, 0.036);
            // The bolt's handle, with a ball at its end.
            w.rod(Vec3::new(-0.205, 0.105, 0.03), Vec3::new(-0.235, 0.045, 0.135), 0.014, STEEL).ball(Vec3::new(-0.238, 0.040, 0.142), 0.026, STEEL).port((-0.10, 0.08), (0.095, 0.138), 0.100).rail((-0.25, 0.22), 0.150, 0.058);
            w.own_scope((-0.26, 0.36), 0.285, 0.048).band((0.285, 0.320), (-0.030, 0.118), 0.108).legs(0.580, -0.015, 0.33).pins(&[(-0.26, 0.030), (0.19, 0.030)], 0.098);
        }
        "BURST CARBINE" => {
            // All of it lies behind the handle: the stock is the housing.
            w.cut(&[(-0.645, 0.150), (-0.640, -0.150), (-0.420, -0.165), (-0.235, -0.110), (-0.100, -0.045), (0.245, -0.045), (0.290, 0.000), (0.290, 0.150), (0.250, 0.190), (-0.600, 0.190)], 0.132, SAND).cut(&[(-0.640, -0.155), (-0.635, 0.188), (-0.670, 0.175), (-0.675, -0.145)], 0.122, BLACK);
            w.cut(&[(-0.540, 0.02), (-0.240, 0.02), (-0.200, 0.060), (-0.200, 0.120), (-0.540, 0.120)], 0.137, BLACK).port((-0.50, -0.37), (0.045, 0.105), 0.138).cut(&[(0.280, 0.005), (0.450, 0.020), (0.465, 0.045), (0.465, 0.140), (0.445, 0.165), (0.280, 0.175)], 0.110, BLACK).slots((0.305, 0.450), 4, (0.060, 0.125), 0.114, HOLE, 0.0);
            w.barrel((0.45, 0.690), 0.092, 0.031, IRON).barrel((0.645, 0.750), 0.092, 0.045, IRON).slots((0.665, 0.735), 2, (0.075, 0.110), 0.094, HOLE, 0.0).bore(0.750, 0.092, 0.040).grip((0.015, -0.050), BLACK).trigger(0.170, -0.045);
            w.cut(&[(-0.395, -0.13), (-0.390, -0.420), (-0.255, -0.440), (-0.245, -0.10)], 0.080, BLACK * 1.5).slots((-0.370, -0.270), 3, (-0.40, -0.18), 0.084, BLACK * 0.6, 0.02).slab((-0.400, -0.245), (-0.455, -0.425), 0.092, BLACK);
            // A carrying handle that carries a rail.
            w.cut(&[(-0.235, 0.185), (-0.175, 0.185), (-0.150, 0.262), (0.145, 0.262), (0.170, 0.185), (0.225, 0.185), (0.205, 0.295), (-0.215, 0.295)], 0.060, BLACK).rail((-0.20, 0.19), 0.295, 0.060).band((-0.470, -0.430), (-0.170, 0.195), 0.142).pins(&[(-0.60, 0.15), (-0.16, 0.0), (0.24, 0.0), (-0.60, -0.11)], 0.132);
        }
        "LMG" => {
            w.cut(&[(-0.375, 0.13), (-0.360, -0.055), (0.270, -0.055), (0.305, -0.02), (0.305, 0.165), (-0.345, 0.165)], 0.150, IRON).cut(&[(-0.250, 0.160), (0.180, 0.160), (0.195, 0.200), (0.160, 0.252), (-0.200, 0.252), (-0.250, 0.215)], 0.138, IRON * 0.8).slots((-0.17, 0.13), 4, (0.175, 0.235), 0.142, IRON * 0.4, 0.0).pins(&[(-0.325, 0.02), (-0.03, -0.02), (0.25, 0.0), (0.155, 0.185)], 0.150);
            w.barrel((0.30, 1.020), 0.090, 0.040, IRON).cut(&[(0.300, 0.010), (0.740, 0.030), (0.755, 0.055), (0.755, 0.130), (0.735, 0.155), (0.300, 0.165)], 0.116, BLACK).slots((0.335, 0.730), 8, (0.060, 0.125), 0.120, HOLE, 0.0).barrel((0.300, 0.900), 0.005, 0.022, IRON).cut(&[(0.860, -0.015), (0.910, -0.015), (0.905, 0.120), (0.895, 0.215), (0.880, 0.215), (0.865, 0.120)], 0.060, IRON);
            w.cone((0.99, 1.06), 0.090, (0.042, 0.055), IRON).barrel((1.06, 1.115), 0.090, 0.055, IRON).bore(1.115, 0.090, 0.050);
            // The box of belt, and the belt going in on top.
            w.cut(&[(-0.095, -0.070), (-0.095, -0.335), (-0.075, -0.355), (0.220, -0.355), (0.240, -0.335), (0.240, -0.070)], 0.215, OLIVE).slab((-0.103, 0.248), (-0.120, -0.085), 0.223, OLIVE * 0.6).slots((-0.05, 0.195), 3, (-0.32, -0.15), 0.221, OLIVE * 0.5, 0.0).grip((-0.265, -0.065), BLACK).trigger(-0.140, -0.055);
            for i in 0..8 {
                let (x, y) = (-0.055 + i as f32 * 0.030, 0.045 + 0.010 * (i as f32 * 1.1).sin());
                w.rod(Vec3::new(x, y, -0.135), Vec3::new(x, y, -0.060), 0.0125, BRASS).rod(Vec3::new(x, y, -0.150), Vec3::new(x, y, -0.135), 0.0080, COPPER);
            }
            w.cut(&[(-0.370, 0.145), (-0.370, -0.030), (-0.560, -0.050), (-0.800, -0.150), (-0.815, 0.165), (-0.560, 0.150)], 0.096, BLACK).slab((-0.845, -0.805), (-0.155, 0.172), 0.108, BLACK * 0.7).slots((-0.74, -0.44), 4, (0.02, 0.10), 0.100, BLACK * 0.4, 0.2);
            w.legs(0.800, 0.000, 0.38).band((-0.315, -0.275), (-0.062, 0.172), 0.157).bent(&[(0.030, 0.245), (0.050, 0.340), (0.085, 0.360), (0.255, 0.360)], 0.030, 0.045, BLACK);
            w.rod(Vec3::new(0.02, 0.06, 0.0), Vec3::new(0.02, 0.06, 0.13), 0.016, STEEL);
        }
        "FLAMETHROWER" => {
            w.cut(&[(-0.320, 0.10), (-0.305, -0.02), (0.170, -0.02), (0.205, 0.02), (0.205, 0.120), (0.175, 0.160), (-0.290, 0.160)], 0.118, IRON).barrel((0.19, 0.800), 0.080, 0.040, IRON).barrel((0.30, 0.640), 0.080, 0.056, STEEL);
            w.six((0.315, 0.625), 0.080, 0.054, 0.009, 0.0, HOLE).cone((0.79, 0.860), 0.080, (0.042, 0.082), IRON).barrel((0.860, 0.965), 0.080, 0.082, IRON).six((0.880, 0.945), 0.080, 0.078, 0.014, 0.3, HOLE).barrel((0.966, 0.970), 0.080, 0.066, HOLE);
            w.grip((-0.145, -0.025), BLACK).cut(&[(0.325, 0.04), (0.315, -0.17), (0.335, -0.215), (0.400, -0.215), (0.415, -0.17), (0.405, 0.04)], 0.084, BLACK).slots((0.330, 0.400), 1, (-0.17, -0.03), 0.088, BLACK * 0.5, 0.0).trigger(-0.020, -0.020);
            // Two bottles at the back, a hose, and a gauge.
            for z in [-0.088, 0.088] {
                w.rod(Vec3::new(-0.90, -0.02, z), Vec3::new(-0.38, -0.02, z), 0.084, RED).ball(Vec3::new(-0.90, -0.02, z), 0.084, RED).ball(Vec3::new(-0.38, -0.02, z), 0.084, RED).rod(Vec3::new(-0.33, -0.02, z), Vec3::new(-0.27, -0.02, z), 0.030, BRASS);
                for x in [-0.76, -0.52] {
                    w.rod(Vec3::new(x, -0.02, z), Vec3::new(x + 0.032, -0.02, z), 0.087, IRON);
                }
            }
            w.slab((-0.80, -0.30), (-0.035, -0.005), 0.10, IRON).rod(Vec3::new(-0.27, -0.02, -0.075), Vec3::new(0.10, -0.05, -0.085), 0.017, BLACK).rod(Vec3::new(0.10, -0.05, -0.085), Vec3::new(0.50, 0.00, -0.055), 0.017, BLACK).rod(Vec3::new(0.50, 0.00, -0.055), Vec3::new(0.82, 0.035, -0.055), 0.010, BRASS);
            w.rod(Vec3::new(-0.05, 0.155, 0.0), Vec3::new(-0.05, 0.205, 0.0), 0.014, BRASS).rod(Vec3::new(-0.05, 0.225, -0.018), Vec3::new(-0.05, 0.225, 0.018), 0.042, BRASS).band((-0.225, -0.185), (-0.025, 0.165), 0.125).pins(&[(-0.27, 0.07), (0.05, 0.05), (0.15, 0.08)], 0.118);
            w.s.glow(1.6).ball(Vec3::new(0.985, 0.045, 0.0), Vec3::new(0.030, 0.014, 0.014), Vec3::new(0.35, 0.55, 1.0));
        }
        "GRENADE LAUNCHER" => {
            w.barrel((0.24, 0.735), 0.100, 0.086, IRON).barrel((0.700, 0.770), 0.100, 0.100, IRON).bore(0.770, 0.100, 0.096).cut(&[(-0.345, 0.170), (0.300, 0.170), (0.300, 0.215), (0.270, 0.240), (-0.320, 0.240), (-0.345, 0.220)], 0.082, IRON).rail((-0.28, 0.26), 0.240, 0.062);
            w.cut(&[(-0.345, 0.22), (-0.335, -0.050), (-0.125, -0.050), (-0.125, 0.220)], 0.128, IRON).barrel((-0.105, 0.225), 0.020, 0.176, OLIVE).barrel((-0.125, -0.105), 0.020, 0.160, IRON).six((-0.090, 0.230), 0.020, 0.1705, 0.030, 0.82, OLIVE * 0.25).six((0.222, 0.230), 0.020, 0.108, 0.056, 0.30, HOLE).six((0.2295, 0.240), 0.020, 0.108, 0.044, 0.30, BRASS).barrel((0.225, 0.255), 0.020, 0.040, STEEL);
            w.grip((-0.270, -0.045), BLACK).trigger(-0.160, -0.045).cut(&[(0.395, 0.03), (0.390, -0.20), (0.410, -0.255), (0.480, -0.255), (0.495, -0.20), (0.490, 0.03)], 0.088, BLACK).slots((0.400, 0.485), 1, (-0.21, -0.03), 0.092, BLACK * 0.5, 0.0);
            w.slab((-0.740, -0.340), (0.100, 0.140), 0.048, IRON).slab((-0.740, -0.340), (0.030, 0.060), 0.040, IRON).cut(&[(-0.800, -0.130), (-0.735, -0.120), (-0.725, 0.165), (-0.790, 0.175)], 0.105, BLACK).band((0.560, 0.600), (0.010, 0.190), 0.186).pins(&[(-0.30, 0.0), (-0.17, 0.17), (-0.30, 0.17)], 0.128);
        }
        "RPG" => {
            w.barrel((-0.790, 0.620), 0.060, 0.070, OLIVE).cone((-0.980, -0.800), 0.060, (0.140, 0.074), IRON).barrel((-0.984, -0.980), 0.060, 0.110, HOLE).barrel((-0.820, -0.780), 0.060, 0.082, IRON).barrel((-0.310, 0.130), 0.060, 0.096, WOOD);
            for x in [-0.325, -0.100, 0.118] {
                w.barrel((x, x + 0.024), 0.060, 0.100, IRON);
            }
            // The grenade: a waist, a belly, a point, and the fuse.
            w.barrel((0.560, 0.600), 0.060, 0.078, IRON).barrel((0.60, 0.700), 0.060, 0.042, IRON).cone((0.690, 0.790), 0.060, (0.046, 0.135), OLIVE * 0.9).barrel((0.790, 0.825), 0.060, 0.135, OLIVE * 0.9).cone((0.825, 1.060), 0.060, (0.135, 0.045), OLIVE * 0.9).barrel((0.795, 0.815), 0.060, 0.137, Coat::new(Finish::Painted, 0.50, 0.36, 0.05)).cone((1.055, 1.120), 0.060, (0.036, 0.018), BRASS);
            w.grip((0.045, -0.020), WOOD).cut(&[(0.265, 0.01), (0.250, -0.20), (0.255, -0.27), (0.345, -0.27), (0.350, -0.19), (0.340, 0.01)], 0.084, WOOD).trigger(0.170, -0.010).slab((0.02, 0.36), (-0.030, 0.012), 0.070, IRON);
            w.cut(&[(0.120, 0.120), (0.175, 0.120), (0.165, 0.290), (0.145, 0.290)], 0.032, IRON).own_scope((-0.150, 0.140), 0.270, 0.037).slab((-0.08, 0.07), (0.150, 0.190), 0.040, IRON).cut(&[(0.440, 0.120), (0.490, 0.120), (0.475, 0.240), (0.458, 0.240)], 0.022, IRON);
            w.barrel((-0.520, -0.475), 0.060, 0.076, Coat::band(band)).pins(&[(0.10, -0.01), (0.30, -0.01)], 0.070);
        }
        "MINIGUN" => {
            w.six((0.10, 0.960), 0.050, 0.092, 0.027, 0.0, IRON).six((0.960, 0.966), 0.050, 0.092, 0.0245, 0.0, STEEL).six((0.966, 0.970), 0.050, 0.092, 0.0150, 0.0, HOLE).barrel((0.10, 0.940), 0.050, 0.024, IRON);
            for x in [0.34, 0.62, 0.885] {
                w.barrel((x, x + 0.034), 0.050, 0.138, IRON).barrel((x + 0.010, x + 0.024), 0.050, 0.1415, STEEL);
            }
            w.barrel((-0.140, 0.140), 0.050, 0.178, IRON).six((-0.110, 0.110), 0.050, 0.172, 0.016, 0.26, IRON * 0.5).barrel((-0.500, -0.130), 0.050, 0.150, BLACK).barrel((-0.160, -0.130), 0.050, 0.186, STEEL).barrel((0.130, 0.150), 0.050, 0.186, STEEL).six((-0.145, -0.122), 0.050, 0.168, 0.014, 0.0, BRASS);
            for i in 0..5 {
                let x = -0.455 + i as f32 * 0.052;
                w.barrel((x, x + 0.022), 0.050, 0.157, IRON);
            }
            w.cone((-0.590, -0.500), 0.050, (0.085, 0.140), IRON).cut(&[(-0.360, -0.110), (-0.360, -0.390), (-0.335, -0.415), (-0.005, -0.415), (0.020, -0.390), (0.020, -0.110)], 0.235, OLIVE).slab((-0.368, 0.028), (-0.195, -0.160), 0.243, OLIVE * 0.6).slots((-0.31, -0.03), 3, (-0.38, -0.22), 0.240, OLIVE * 0.5, 0.0);
            // The belt, from the box up into it, on the left side.
            for i in 0..8 {
                let y = -0.20 + i as f32 * 0.030;
                let z = -0.150 - 0.035 * (i as f32 * 0.42).sin();
                w.rod(Vec3::new(-0.235, y, z), Vec3::new(-0.145, y, z), 0.0135, BRASS).rod(Vec3::new(-0.145, y, z), Vec3::new(-0.125, y, z), 0.0085, COPPER);
            }
            w.bent(&[(-0.330, 0.180), (-0.315, 0.345), (-0.280, 0.375), (0.050, 0.375), (0.085, 0.345), (0.100, 0.200)], 0.038, 0.055, BLACK).slots((-0.27, 0.04), 7, (0.352, 0.398), 0.060, BLACK * 0.5, 0.0).grip((-0.610, 0.060), BLACK).barrel((-0.080, -0.030), 0.050, 0.1825, Coat::band(band));
        }
        // (Whatever is new and has no looks of its own yet.)
        _ => {
            w.slab((-0.30, 0.30), (0.0, 0.18), 0.13, IRON).barrel((0.30, 0.80), 0.10, 0.04, STEEL).grip((-0.15, 0.0), BLACK).band((-0.2, -0.1), (-0.01, 0.19), 0.145);
        }
    }
}

impl Smith<'_> {
    fn ball(&mut self, middle: Vec3, thick: f32, coat: Coat) -> &mut Self {
        let color = self.take(coat);
        self.s.ball(middle, Vec3::splat(thick), color);
        self
    }
}

/// Glass that looks out of a sight: its middle, how large it is each way, and its color.
struct Glass(Vec3, Vec3, Vec3);

impl Smith<'_> {
    fn glass(&mut self, Glass(middle, size, color): Glass) -> &mut Self {
        self.s.glow(0.40).block(middle, size, color);
        self
    }
    /// The clamp under a sight: a dovetail, a lever, and two nuts. `y` is its lower edge.
    fn clamp(&mut self, x: At, y: f32, wide: f32) -> &mut Self {
        let (long, z) = (x.1 - x.0, wide * 0.5);
        self.cut(&[(x.0, y + 0.02), (x.0 + 0.02, y), (x.1 - 0.02, y), (x.1, y + 0.02), (x.1, y + 0.075), (x.0, y + 0.075)], wide, IRON);
        for k in [0.25, 0.75] {
            let at = x.0 + long * k;
            self.rod(Vec3::new(at, y + 0.040, -z - 0.030), Vec3::new(at, y + 0.040, z + 0.022), 0.030, STEEL).rod(Vec3::new(at, y + 0.040, z + 0.020), Vec3::new(at, y + 0.040, z + 0.026), 0.014, HOLE);
        }
        self.cube(Vec3::new(x.0 + long * 0.42, y + 0.040, -z - 0.030), Vec3::new(long * 0.42, 0.034, 0.018), IRON)
    }
    /// A drum to turn, upright or to the side, with notches around it and a cap.
    fn drum(&mut self, from: Vec3, way: Vec3, thick: f32, long: f32) -> &mut Self {
        let (a, b) = way.any_orthonormal_pair();
        self.rod(from, from + way * long, thick * 0.90, IRON);
        for i in 0..14 {
            let (sin, cos) = (i as f32 * TAU / 14.0).sin_cos();
            let at = from + (a * cos + b * sin) * thick * 0.90;
            self.rod(at + way * long * 0.35, at + way * long * 0.92, thick * 0.13, BLACK);
        }
        self.rod(from + way * long * 0.999, from + way * (long + 0.008), thick * 0.62, STEEL)
    }
    /// A tube to look through, in steps: each from where to where and how thick.
    fn tube(&mut self, steps: &[(f32, f32, f32, f32)], y: f32, coat: Coat) -> &mut Self {
        for (from, to, a, b) in steps {
            self.cone((*from, *to), y, (*a, *b), coat);
        }
        self
    }
    /// Grooves across a tube, all around.
    fn rings(&mut self, x: At, many: usize, y: f32, thick: f32, coat: Coat) -> &mut Self {
        let step = (x.1 - x.0) / many as f32;
        for i in 0..many {
            let at = x.0 + step * (i as f32 + 0.25);
            self.barrel((at, at + step * 0.5), y, thick, coat);
        }
        self
    }
}

/// What is put on a gun. Each rarity has a make of its own.
pub fn part(s: &mut Sculpt, which: Part, rarity: Rarity, seen: Seen) {
    let band = Coat::band(rarity.color());
    let mut w = Smith::new(s, rarity.color(), seen);
    match (which, rarity) {
        // Folding irons: a hole between two ears behind, a post under a hood in front.
        (Part::Sight, Rarity::Common) => {
            w.cut(&[(-0.400, -0.150), (0.400, -0.150), (0.400, -0.085), (0.370, -0.060), (-0.370, -0.060), (-0.400, -0.085)], 0.150, IRON).ribs((-0.240, 0.240), 7, (-0.068, -0.040), 0.140, IRON).pins(&[(-0.330, -0.105), (0.330, -0.105)], 0.150);
            for z in [-0.072, 0.072] {
                w.cut_at(&[(-0.370, -0.070), (-0.250, -0.070), (-0.270, 0.100), (-0.300, 0.165), (-0.335, 0.165), (-0.345, 0.100)], z, 0.024, IRON).cut_at(&[(0.255, -0.070), (0.365, -0.070), (0.350, 0.150), (0.325, 0.200), (0.300, 0.200), (0.280, 0.150)], z * 0.85, 0.020, IRON);
            }
            w.s.metal(Surface::Plain).ring(Vec3::new(-0.305, 0.095, 0.0), Vec3::X, 0.040, 0.014, IRON.color);
            w.cut(&[(-0.325, -0.065), (-0.285, -0.065), (-0.290, 0.060), (-0.320, 0.060)], 0.070, IRON).cut(&[(0.290, -0.065), (0.335, -0.065), (0.322, 0.060), (0.305, 0.060)], 0.060, IRON).rod(Vec3::new(0.313, 0.050, 0.0), Vec3::new(0.313, 0.125, 0.0), 0.010, STEEL);
            w.s.glow(1.2).ball(Vec3::new(0.313, 0.128, 0.0), Vec3::splat(0.012), Vec3::new(0.5, 1.0, 0.5));
            w.rod(Vec3::new(-0.305, -0.020, 0.084), Vec3::new(-0.305, -0.020, 0.115), 0.034, STEEL).slab((-0.030, 0.030), (-0.152, -0.055), 0.156, band);
        }
        // A short tube with a red point in it.
        (Part::Sight, Rarity::Uncommon) => {
            w.clamp((-0.230, 0.190), -0.285, 0.170).cut(&[(-0.190, -0.212), (0.150, -0.212), (0.110, -0.090), (-0.150, -0.090)], 0.110, IRON);
            w.tube(&[(-0.330, -0.300, 0.112, 0.125), (-0.300, -0.190, 0.125, 0.125), (-0.190, 0.150, 0.112, 0.112), (0.150, 0.290, 0.128, 0.128), (0.290, 0.320, 0.128, 0.115)], 0.0, BLACK).rings((-0.290, -0.200), 4, 0.0, 0.129, BLACK * 0.5).rings((0.190, 0.280), 3, 0.0, 0.131, BLACK * 0.5);
            w.drum(Vec3::new(-0.030, 0.090, 0.0), Vec3::Y, 0.058, 0.085).drum(Vec3::new(-0.030, 0.0, 0.090), Vec3::Z, 0.058, 0.080).barrel((0.080, 0.115), 0.0, 0.118, band);
            w.s.glow(0.45).rod(Vec3::new(0.321, 0.0, 0.0), Vec3::new(0.325, 0.0, 0.0), 0.100, 0.100, Vec3::new(0.50, 0.10, 0.12)).rod(Vec3::new(-0.335, 0.0, 0.0), Vec3::new(-0.331, 0.0, 0.0), 0.096, 0.096, Vec3::new(0.10, 0.13, 0.20)).glow(3.0).ball(Vec3::new(-0.337, 0.0, 0.0), Vec3::splat(0.012), Vec3::new(1.0, 0.08, 0.05));
        }
        // A pane under a steel hood, and what throws a ring on it behind.
        (Part::Sight, Rarity::Rare) => {
            w.clamp((-0.340, 0.320), -0.285, 0.190).cut(&[(-0.370, -0.215), (0.300, -0.215), (0.320, -0.190), (0.320, -0.100), (0.020, -0.100), (-0.030, -0.070), (-0.330, -0.070), (-0.370, -0.110)], 0.205, BLACK).slots((-0.300, -0.080), 5, (-0.180, -0.100), 0.210, BLACK * 0.45, 0.0);
            for z in [-0.108, 0.108] {
                w.cut_at(&[(-0.020, -0.120), (0.290, -0.120), (0.285, 0.180), (0.255, 0.235), (0.060, 0.235), (0.025, 0.190)], z, 0.022, IRON).cut_at(&[(0.065, -0.060), (0.225, -0.060), (0.222, 0.150), (0.205, 0.175), (0.085, 0.175), (0.072, 0.150)], z * 1.01, 0.024, HOLE);
            }
            w.slab((0.045, 0.270), (0.222, 0.246), 0.226, IRON).slab((0.100, 0.215), (0.240, 0.254), 0.140, IRON * 0.7);
            w.glass(Glass(Vec3::new(0.200, 0.055, 0.0), Vec3::new(0.010, 0.315, 0.192), Vec3::new(0.18, 0.42, 0.50))).glass(Glass(Vec3::new(0.075, 0.055, 0.0), Vec3::new(0.008, 0.315, 0.192), Vec3::new(0.20, 0.24, 0.42)));
            w.s.glow(2.4).ring(Vec3::new(0.068, 0.060, 0.0), Vec3::X, 0.050, 0.006, Vec3::new(1.0, 0.10, 0.05)).ball(Vec3::new(0.068, 0.060, 0.0), Vec3::splat(0.010), Vec3::new(1.0, 0.10, 0.05));
            for y in [-0.165, -0.115] {
                w.rod(Vec3::new(-0.376, y, 0.045), Vec3::new(-0.364, y, 0.045), 0.020, STEEL).rod(Vec3::new(-0.376, y, -0.045), Vec3::new(-0.364, y, -0.045), 0.020, STEEL);
            }
            w.slab((0.235, 0.275), (-0.218, -0.096), 0.212, band).pins(&[(0.160, -0.160), (-0.335, -0.095)], 0.205);
        }
        // Long glass in two rings; the best of them is larger, and measures how far it is.
        (Part::Sight, _) => {
            let best = rarity == Rarity::Exotic;
            let wide = if best { 0.158 } else { 0.138 };
            w.clamp((-0.290, 0.250), -0.285, 0.160);
            for x in [-0.215, 0.165] {
                w.cut(&[(x - 0.045, -0.215), (x + 0.045, -0.215), (x + 0.040, 0.0), (x - 0.040, 0.0)], 0.110, IRON).barrel((x - 0.040, x + 0.040), 0.0, 0.102, IRON);
                for z in [-0.085, 0.085] {
                    w.rod(Vec3::new(x, -0.040, z), Vec3::new(x, 0.050, z), 0.017, STEEL);
                }
            }
            w.tube(&[(-0.560, -0.530, 0.098, 0.112), (-0.530, -0.400, 0.112, 0.112), (-0.400, -0.350, 0.112, 0.080), (-0.350, 0.260, 0.080, 0.080), (0.260, 0.380, 0.080, wide), (0.380, 0.560, wide, wide), (0.560, 0.580, wide, wide * 0.93)], 0.0, BLACK);
            w.rings((-0.510, -0.420), 5, 0.0, 0.117, BLACK * 0.5).rings((0.500, 0.550), 2, 0.0, wide + 0.004, BLACK * 0.5).barrel((0.395, 0.420), 0.0, wide + 0.004, band).barrel((-0.390, -0.370), 0.0, 0.104, STEEL);
            w.cube(Vec3::new(-0.020, 0.0, 0.0), Vec3::new(0.160, 0.170, 0.170), BLACK).drum(Vec3::new(-0.020, 0.080, 0.0), Vec3::Y, 0.056, 0.095).drum(Vec3::new(-0.020, 0.0, 0.080), Vec3::Z, 0.056, 0.090).drum(Vec3::new(-0.020, 0.0, -0.080), Vec3::NEG_Z, 0.050, 0.055);
            w.s.glow(0.45).rod(Vec3::new(0.581, 0.0, 0.0), Vec3::new(0.585, 0.0, 0.0), wide * 0.86, wide * 0.86, if best { Vec3::new(0.55, 0.30, 0.08) } else { Vec3::new(0.16, 0.20, 0.50) }).rod(Vec3::new(-0.566, 0.0, 0.0), Vec3::new(-0.562, 0.0, 0.0), 0.085, 0.085, Vec3::new(0.10, 0.13, 0.22));
            if best {
                w.cut(&[(0.050, 0.095), (0.330, 0.095), (0.345, 0.115), (0.345, 0.205), (0.325, 0.225), (0.070, 0.225), (0.050, 0.205)], 0.130, SAND).slots((0.090, 0.290), 4, (0.120, 0.200), 0.134, SAND * 0.45, 0.0);
                w.s.glow(1.1);
                for (z, color) in [(-0.032, Vec3::new(0.55, 0.05, 0.05)), (0.032, Vec3::new(0.10, 0.35, 0.50))] {
                    w.s.rod(Vec3::new(0.345, 0.160, z), Vec3::new(0.351, 0.160, z), 0.024, 0.024, color);
                }
            }
        }
        (Part::Grip, _) => {
            // What holds it to the rail is the same for all.
            w.cut(&[(-0.250, 0.265), (0.250, 0.265), (0.250, 0.335), (0.225, 0.360), (-0.225, 0.360), (-0.250, 0.335)], 0.170, IRON).pins(&[(-0.180, 0.310), (0.180, 0.310)], 0.170).slots((-0.130, 0.130), 4, (0.330, 0.364), 0.120, HOLE, 0.0);
            match rarity {
                Rarity::Common => {
                    // Wood, and a lot of tape.
                    w.cut(&[(-0.085, 0.270), (0.115, 0.270), (0.095, 0.100), (0.085, -0.100), (0.105, -0.330), (0.080, -0.365), (-0.060, -0.365), (-0.085, -0.330), (-0.065, -0.100), (-0.060, 0.100)], 0.145, WOOD);
                    for (i, lean) in [0.10, -0.14, 0.06, 0.18, -0.05].into_iter().enumerate() {
                        w.leans((0.015, 0.120 - i as f32 * 0.062), (0.172, 0.055), 0.157 + 0.004 * (i % 2) as f32, lean, if i == 2 { band } else { Coat::new(Finish::Matte, 0.20, 0.19, 0.17) });
                    }
                }
                Rarity::Uncommon => {
                    // A wedge the hand lies behind, hollow to save weight.
                    w.cut(&[(-0.240, 0.270), (0.240, 0.270), (0.225, 0.220), (0.060, -0.050), (-0.070, -0.220), (-0.130, -0.245), (-0.170, -0.215), (-0.175, -0.060), (-0.205, 0.140)], 0.140, BLACK).cut(&[(-0.130, 0.205), (0.100, 0.205), (-0.020, 0.010), (-0.120, -0.080)], 0.144, HOLE);
                    for i in 0..6 {
                        let k = i as f32 / 5.0;
                        w.leans((0.205 - k * 0.270, 0.175 - k * 0.345), (0.022, 0.060), 0.148, 0.95, if i == 2 { band } else { BLACK * 0.5 });
                    }
                }
                _ => {
                    let tan = rarity == Rarity::Exotic;
                    let skin = if tan { SAND } else { BLACK };
                    w.cut(&[(-0.090, 0.270), (0.120, 0.270), (0.100, 0.190), (0.112, 0.120), (0.088, 0.055), (0.100, -0.015), (0.078, -0.080), (0.090, -0.150), (0.068, -0.215), (0.080, -0.330), (0.060, -0.370), (-0.075, -0.370), (-0.100, -0.335), (-0.090, -0.150), (-0.072, 0.060), (-0.100, 0.190)], 0.150, skin);
                    w.slots((-0.060, 0.050), 3, (-0.300, 0.190), 0.155, skin * 0.45, 0.0).cut(&[(-0.108, -0.335), (0.088, -0.335), (0.070, -0.385), (-0.085, -0.385)], 0.162, IRON).slab((-0.090, 0.100), (0.205, 0.232), 0.158, band);
                    if rarity >= Rarity::Legendary {
                        // Legs that come out of it.
                        for (x, lean) in [(-0.150, -0.34), (0.165, 0.34)] {
                            w.leans((x, -0.030), (0.040, 0.560), 0.044, lean, IRON).leans((x * 1.50, -0.330), (0.026, 0.240), 0.028, lean, STEEL).leans((x * 1.78, -0.440), (0.090, 0.030), 0.060, lean * 0.4, BLACK);
                            w.rod(Vec3::new(x * 0.45, 0.235, -0.060), Vec3::new(x * 0.45, 0.235, 0.060), 0.026, STEEL);
                        }
                    }
                    if tan {
                        w.rod(Vec3::new(0.0, -0.090, 0.060), Vec3::new(0.0, -0.090, 0.086), 0.030, STEEL).rod(Vec3::new(0.0, -0.090, 0.085), Vec3::new(0.0, -0.090, 0.090), 0.016, band);
                    }
                }
            }
        }
        // One drum or two, with a window to see what is left.
        (Part::Magazine, Rarity::Legendary | Rarity::Exotic) => {
            let many: &[f32] = if rarity == Rarity::Exotic { &[-0.120, 0.120] } else { &[0.0] };
            let half = if rarity == Rarity::Exotic { 0.085 } else { 0.120 };
            for z in many {
                let c = Vec3::new(0.0, -0.140, *z);
                let at = |out: f32, turn: f32| Vec3::new(turn.cos() * out, turn.sin() * out, 0.0);
                w.rod(c - Vec3::Z * half, c + Vec3::Z * half, 0.330, IRON).rod(c - Vec3::Z * (half + 0.012), c + Vec3::Z * (half + 0.012), 0.285, IRON * 0.75).rod(c - Vec3::Z * (half + 0.022), c + Vec3::Z * (half + 0.022), 0.090, STEEL).rod(c - Vec3::Z * (half + 0.026), c + Vec3::Z * (half + 0.026), 0.034, HOLE);
                for i in 0..8 {
                    let turn = i as f32 * TAU / 8.0 + 0.2;
                    w.rod(c + at(0.125, turn) - Vec3::Z * (half + 0.016), c + at(0.255, turn) - Vec3::Z * (half + 0.016), 0.012, STEEL).rod(c + at(0.125, turn) + Vec3::Z * (half + 0.016), c + at(0.255, turn) + Vec3::Z * (half + 0.016), 0.012, STEEL);
                    w.rod(c + at(0.330, turn) - Vec3::Z * half * 0.96, c + at(0.330, turn) + Vec3::Z * half * 0.96, 0.016, IRON * 0.6);
                }
            }
            w.rod(Vec3::new(0.0, -0.140, -0.022), Vec3::new(0.0, -0.140, 0.022), 0.342, band);
            w.cut(&[(-0.115, 0.120), (0.115, 0.120), (0.118, 0.420), (0.060, 0.440), (-0.118, 0.420)], 0.130, IRON).slots((-0.080, 0.080), 2, (0.200, 0.390), 0.134, IRON * 0.5, 0.0).round_on_top(0.445);
        }
        (Part::Magazine, _) => {
            let more = rarity as usize as f32 * 0.055;
            let end = -0.440 - more;
            // (`side` is how far it has bent forward at that height.)
            let side = |y: f32| 0.16 * ((0.36 - y) / 0.90).max(0.0).powi(2);
            let steps: Vec<f32> = (0..=6).map(|i| 0.360 + (end - 0.360) * i as f32 / 6.0).collect();
            let back = steps.iter().map(|y| (side(*y) - 0.135, *y));
            let front = steps.iter().rev().map(|y| (side(*y) + 0.135, *y));
            let skin = if rarity == Rarity::Rare { BLACK } else { IRON };
            w.cut(&back.chain(front).collect::<Vec<At>>(), 0.140, skin);
            for y in (0..6).map(|i| 0.10 - i as f32 * (0.10 - end) / 6.3) {
                let lean = (side(y - 0.05) - side(y + 0.05)) * 10.0;
                match rarity {
                    // Pressed ribs; or small holes one counts rounds through.
                    Rarity::Uncommon => { w.leans((side(y), y), (0.215, 0.026), 0.149, lean * 0.9, IRON * 0.6); }
                    Rarity::Rare => { w.leans((side(y), y), (0.290, 0.030), 0.152, lean * 0.9, BLACK * 0.55); }
                    _ => { w.leans((side(y) + 0.01, y), (0.030, 0.056), 0.145, lean * 0.9, HOLE); }
                }
            }
            if rarity == Rarity::Common {
                // (Somebody's tape, and a strip of it to pull on.)
                for (y, coat) in [(-0.120, Coat::new(Finish::Matte, 0.20, 0.19, 0.17)), (-0.185, band), (-0.250, Coat::new(Finish::Matte, 0.20, 0.19, 0.17))] {
                    w.leans((side(y), y), (0.284, 0.060), 0.154, 0.16, coat);
                }
            } else {
                w.leans((side(0.175), 0.175), (0.282, 0.034), 0.150, 0.04, band);
            }
            w.leans((side(end) + 0.005, end - 0.016), (0.310, 0.058), 0.168, 0.28, BLACK);
            if rarity == Rarity::Rare {
                // A loop to tear it out by.
                let x = side(end) + 0.01;
                w.bent(&[(x - 0.085, end - 0.035), (x - 0.070, end - 0.125), (x - 0.010, end - 0.165), (x + 0.060, end - 0.150), (x + 0.110, end - 0.085), (x + 0.105, end - 0.020)], 0.030, 0.070, BLACK);
            }
            w.slots((-0.060, 0.090), 1, (0.240, 0.330), 0.145, skin * 0.5, 0.0).round_on_top(0.385);
        }
        // Slots cut slantwise through a thick old tube.
        (Part::Muzzle, Rarity::Common) => {
            w.tube(&[(-0.440, -0.300, 0.100, 0.100), (-0.300, -0.260, 0.100, 0.150), (-0.260, 0.380, 0.150, 0.150), (0.380, 0.430, 0.150, 0.125)], 0.0, IRON).rings((-0.420, -0.310), 5, 0.0, 0.106, STEEL).barrel((-0.240, -0.190), 0.0, 0.154, band);
            for i in 0..4 {
                w.leans((-0.080 + i as f32 * 0.115, 0.0), (0.052, 0.215), 0.302, 0.22, HOLE).leans((-0.105 + i as f32 * 0.115, 0.0), (0.014, 0.220), 0.300, 0.22, STEEL);
            }
            w.slab((-0.300, -0.200), (-0.155, 0.155), 0.030, IRON).bore(0.430, 0.0, 0.110);
        }
        // Prongs, open in front.
        (Part::Muzzle, Rarity::Uncommon) => {
            w.tube(&[(-0.440, -0.220, 0.105, 0.105), (-0.220, -0.170, 0.105, 0.135), (-0.170, 0.020, 0.135, 0.135)], 0.0, IRON).rings((-0.420, -0.240), 6, 0.0, 0.111, STEEL).barrel((-0.120, -0.070), 0.0, 0.140, band).barrel((0.0, 0.300), 0.0, 0.062, HOLE).six((-0.060, 0.400), 0.0, 0.106, 0.034, 0.5, IRON).six((0.400, 0.440), 0.0, 0.106, 0.026, 0.5, STEEL);
            w.s.metal(Surface::Plain).ring(Vec3::new(0.330, 0.0, 0.0), Vec3::X, 0.112, 0.026, IRON.color);
            w.cube(Vec3::new(-0.200, 0.0, 0.0), Vec3::new(0.060, 0.235, 0.235), IRON);
        }
        // Cans: the rarer, the thicker; the last one has a sleeve full of holes.
        (Part::Muzzle, _) => {
            let (wide, ghost) = ([0.130, 0.130, 0.130, 0.158, 0.150][rarity as usize], rarity == Rarity::Exotic);
            let skin = if ghost { SAND } else { BLACK };
            w.barrel((-0.620, -0.500), 0.0, 0.078, STEEL).rings((-0.610, -0.510), 6, 0.0, 0.084, IRON);
            w.tube(&[(-0.510, -0.480, wide * 0.82, wide), (-0.480, 0.440, wide, wide), (0.440, 0.480, wide, wide * 0.84)], 0.0, skin).barrel((-0.390, -0.330), 0.0, wide + 0.006, band);
            // (Flats for a wrench, and the seams where it was welded.)
            w.cube(Vec3::new(-0.455, 0.0, 0.0), Vec3::new(0.045, wide * 1.92, wide * 1.92), IRON).barrel((0.395, 0.405), 0.0, wide + 0.003, STEEL).barrel((-0.300, -0.290), 0.0, wide + 0.003, STEEL);
            match rarity {
                Rarity::Legendary => { w.rings((-0.250, 0.370), 9, 0.0, wide + 0.007, BLACK * 0.45); }
                Rarity::Exotic => {
                    for i in 0..6 {
                        w.six((-0.235 + i as f32 * 0.100, -0.185 + i as f32 * 0.100), 0.0, wide - 0.012, 0.021, (i % 2) as f32 * 0.52, HOLE);
                    }
                }
                _ => { w.slots((-0.220, 0.340), 3, (-0.030, 0.030), wide * 2.0 + 0.004, BLACK * 0.4, 0.0); }
            }
            w.bore(0.480, 0.0, wide * 0.55);
        }
    }
}

impl Smith<'_> {
    /// The round that waits on top of a magazine, between its lips.
    fn round_on_top(&mut self, y: f32) -> &mut Self {
        for z in [-0.056, 0.056] {
            self.cut_at(&[(-0.130, y - 0.060), (0.095, y - 0.060), (0.080, y + 0.030), (-0.130, y + 0.030)], z, 0.018, IRON);
        }
        self.cone((-0.125, -0.112), y, (0.044, 0.044), BRASS).barrel((-0.112, 0.050), y, 0.040, BRASS).cone((0.050, 0.075), y, (0.040, 0.029), BRASS).cone((0.075, 0.165), y, (0.027, 0.007), COPPER)
    }
}

/// Where the hand around its handle is, in the measure of the model; and how many metres one of its units is when it is held.
pub fn held(n: u8) -> (Vec2, f32) {
    let (x, y, size) = match gun(n).looks() {
        "PISTOL" => (-0.215, -0.17, 0.40),
        "REVOLVER" => (-0.290, -0.15, 0.40),
        "MACHINE PISTOL" => (-0.145, -0.14, 0.42),
        "SMG" => (-0.165, -0.17, 0.48),
        // (One holds it by the narrow part of its stock.)
        "SHOTGUN" => (-0.360, -0.055, 0.50),
        "ASSAULT RIFLE" => (-0.170, -0.15, 0.50),
        "MARKSMAN RIFLE" => (-0.265, -0.19, 0.50),
        "BURST CARBINE" => (-0.005, -0.17, 0.52),
        "LMG" => (-0.285, -0.19, 0.54),
        "FLAMETHROWER" => (-0.165, -0.15, 0.56),
        "GRENADE LAUNCHER" => (-0.290, -0.17, 0.52),
        "RPG" => (0.025, -0.14, 0.62),
        // (From above, by the bow over it.)
        "MINIGUN" => (-0.630, -0.07, 0.60),
        _ => (-0.170, -0.13, 0.50),
    };
    (Vec2::new(x, y), size)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No gun and no part has a face that looks inwards (`cut_at` says so if one does).
    #[test]
    fn nothing_is_inside_out() {
        for seen in [Seen::Picture, Seen::World] {
            (0..13).for_each(|n| weapon(&mut Sculpt::new(), n, Vec3::ONE, seen, false));
            for which in Part::ALL {
                (0..5).for_each(|r| part(&mut Sculpt::new(), which, Rarity::of(r), seen));
            }
        }
    }

    /// An outline with a dent in it is cut up whole: nothing twice, nothing left out.
    #[test]
    fn plates_are_cut_up_whole() {
        let ring = [(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (2.0, 1.0), (0.0, 3.0)].map(|(x, y)| Vec2::new(x, y));
        let area: f32 = triangles(&ring).iter().map(|t| { let [a, b, c] = t.map(|k| ring[k as usize]); (b - a).perp_dot(c - a) * 0.5 }).sum();
        assert!((area - 8.0).abs() < 1e-4, "{area}");
    }
}
