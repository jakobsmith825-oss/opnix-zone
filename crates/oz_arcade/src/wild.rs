//! What grows and what lies about: crowns of leaves, firs, bushes, lawns, flowers, boulders and pebbles, each made of many
//! small faces. They are made to be seen from above and from the side +Z looks to, which is where a camera over a scene
//! stands: blades of grass have no backs. Stand many of them with [`Easel::stand`](crate::easel::Easel::stand).

use crate::easel::{Sculpt, Surface};
use bevy::prelude::*;
use oz_core::rng::Rng;
use std::f32::consts::{PI, TAU};

/// Loose triangles with a color at each corner, before they are given to a [`Sculpt`].
#[derive(Default)]
struct Net {
    places: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    index: Vec<u32>,
}

impl Net {
    fn corner(&mut self, at: Vec3, normal: Vec3, color: Vec3) -> u32 {
        self.places.push(at.to_array());
        self.normals.push(normal.normalize_or(Vec3::Y).to_array());
        self.colors.push([color.x, color.y, color.z, 1.0]);
        self.places.len() as u32 - 1
    }
    /// A leaf folded along its middle: from its stalk to its tip, so wide. It is lit as if it looked along `out`.
    fn leaf(&mut self, from: Vec3, to: Vec3, wide: f32, out: Vec3, color: Vec3) {
        let along = to - from;
        let side = along.cross(out).normalize_or(Vec3::X) * wide * 0.5;
        let middle = from + along * 0.45;
        let fold = out.normalize_or(Vec3::Y) * wide * 0.16;
        let a = self.corner(from, out, color * 0.72);
        let tip = self.corner(to, out + along.normalize_or(Vec3::Y) * 0.4, color * 1.15);
        let l = self.corner(middle - side + fold, out - side.normalize_or(Vec3::X) * 0.5, color);
        let r = self.corner(middle + side + fold, out + side.normalize_or(Vec3::X) * 0.5, color * 1.06);
        // (Whichever way around looks outward.)
        let n = (self.at(l) - self.at(a)).cross(self.at(tip) - self.at(a));
        self.index.extend(if n.dot(out) > 0.0 { [a, l, tip, a, tip, r] } else { [a, tip, l, a, r, tip] });
    }
    fn at(&self, i: u32) -> Vec3 {
        self.places[i as usize].into()
    }
    fn onto(self, s: &mut Sculpt) {
        s.net(self.places, self.normals, self.colors, self.index);
    }
}

/// Points spread evenly over a ball.
fn spread(n: usize) -> impl Iterator<Item = Vec3> {
    (0..n).map(move |i| {
        let y = 1.0 - 2.0 * (i as f32 + 0.5) / n as f32;
        let (r, a) = ((1.0 - y * y).sqrt(), i as f32 * 2.399_963);
        Vec3::new(a.cos() * r, y, a.sin() * r)
    })
}

/// A color a little darker, lighter, warmer.
fn near_to(color: Vec3, rng: &mut Rng, by: f32) -> Vec3 {
    color * (1.0 + rng.range(-by, by)) * Vec3::new(1.0 + rng.range(-by, by) * 0.8, 1.0, 1.0 - rng.range(0.0, by) * 0.5)
}

impl Sculpt {
    /// A crown of leaves: balls of foliage around `centre`, dark inside and light where the sky gets to. `many` leaves, each
    /// so long; the crown is as wide as `radii` says.
    pub fn leaves(&mut self, centre: Vec3, radii: Vec3, many: usize, long: f32, color: Vec3, rng: &mut Rng) -> &mut Self {
        const CLUMPS: usize = 9;
        let clumps: Vec<(Vec3, f32)> = (0..CLUMPS).map(|i| {
            if i == 0 {
                return (Vec3::Y * 0.12, 0.66);
            }
            let (a, up) = (i as f32 / (CLUMPS - 1) as f32 * TAU + rng.range(-0.3, 0.3), rng.range(-0.30, 0.42));
            (Vec3::new(a.cos(), 0.0, a.sin()) * rng.range(0.46, 0.66) + Vec3::Y * up, rng.range(0.36, 0.50))
        }).collect();
        let mut net = Net::default();
        for (c, r) in &clumps {
            let hue = near_to(color, rng, 0.16);
            for d in spread((many as f32 * r * r / 2.0) as usize) {
                let d = (d + Vec3::new(rng.range(-0.3, 0.3), rng.range(-0.3, 0.3), rng.range(-0.3, 0.3))).normalize_or(Vec3::Y);
                let p = *c + d * *r * rng.range(0.86, 1.06);
                // What is inside another ball is not seen; and from above hardly what is below.
                if d.y < -0.75 || clumps.iter().any(|(o, s)| o != c && p.distance(*o) < s * 0.80) {
                    continue;
                }
                let light = (0.30 + 0.80 * (p.y * 0.8 + 0.45).clamp(0.0, 1.0)) * (0.66 + 0.34 * d.y);
                let hang = (d + Vec3::new(rng.range(-0.8, 0.8), rng.range(-0.9, 0.3), rng.range(-0.8, 0.8))).reject_from(d).normalize_or(Vec3::X);
                let (at, l) = (centre + p * radii, long * rng.range(0.7, 1.25));
                net.leaf(at - hang * l * 0.5, at + hang * l * 0.5 + d * l * 0.22, l * 0.62, d + p * 0.8, near_to(hue, rng, 0.20) * light);
            }
        }
        self.plain();
        // (What one sees between the leaves.)
        for (c, r) in &clumps {
            self.gem(centre + *c * radii, radii * *r * 0.86, color * 0.22);
        }
        net.onto(self);
        self
    }

    /// A tree with leaves, its foot where one stands it: so high to the top of its crown, which is `wide` across.
    pub fn leafy_tree(&mut self, high: f32, wide: f32, color: Vec3, rng: &mut Rng) -> &mut Self {
        let bark = Vec3::new(0.11, 0.075, 0.05);
        let crown = high - wide * 0.42;
        self.of(Surface::Logs);
        let lean = Vec3::new(rng.range(-0.12, 0.12), 0.0, rng.range(-0.12, 0.12));
        self.rod(Vec3::NEG_Y * 0.05, lean + Vec3::Y * crown * 0.6, 0.20, 0.13, bark);
        for i in 0..4 {
            let a = i as f32 * PI * 0.5 + rng.range(-0.4, 0.4);
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            self.rod(lean + Vec3::Y * crown * rng.range(0.45, 0.6), lean + Vec3::Y * crown + out * wide * 0.3, 0.085, 0.035, bark);
            // Roots.
            self.rod(out * 0.10 + Vec3::Y * 0.16, out * rng.range(0.32, 0.46) - Vec3::Y * 0.03, 0.09, 0.03, bark);
        }
        self.leaves(lean + Vec3::Y * crown, Vec3::new(wide * 0.5, wide * 0.42, wide * 0.5), 2_900, 0.185, color, rng)
    }

    /// A fir: tiers of hanging boughs around a straight trunk.
    pub fn fir(&mut self, high: f32, wide: f32, color: Vec3, rng: &mut Rng) -> &mut Self {
        self.of(Surface::Logs).rod(Vec3::NEG_Y * 0.05, Vec3::Y * high * 0.9, 0.15, 0.03, Vec3::new(0.10, 0.065, 0.045)).plain();
        self.rod(Vec3::Y * high * 0.16, Vec3::Y * high * 0.97, wide * 0.34, 0.02, color * 0.20);
        const TIERS: usize = 12;
        let mut net = Net::default();
        for tier in 0..TIERS {
            let k = tier as f32 / (TIERS - 1) as f32;
            let (y, r) = (high * (0.20 + 0.76 * k), wide * 0.5 * (1.0 - k * 0.90));
            let many = (7.0 + 9.0 * (1.0 - k)) as usize;
            for i in 0..many {
                let a = (i as f32 + rng.range(-0.3, 0.3)) / many as f32 * TAU + tier as f32 * 0.7;
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                let (long, droop) = (r * rng.range(0.82, 1.10), rng.range(0.28, 0.46));
                let hue = near_to(color, rng, 0.2);
                let side = Vec3::new(-out.z, 0.0, out.x);
                // One bough: twigs to both sides of it, lighter toward its tip.
                const TWIGS: usize = 7;
                for t in 0..TWIGS {
                    let along = (t as f32 + 0.5) / TWIGS as f32;
                    let p = Vec3::Y * (y - along * along * long * droop) + out * long * along;
                    for way in [-1.0, 1.0] {
                        let to = p + (side * way * (1.0 - along * 0.6) + out * 0.9 - Vec3::Y * 0.35) * long * 0.27;
                        net.leaf(p - out * 0.02, to, long * 0.085, Vec3::Y * 1.2 + out * 0.8 + side * way * 0.3, near_to(hue, rng, 0.16) * (0.28 + 0.95 * along * along) * (0.75 + 0.35 * k));
                    }
                }
                let tip = Vec3::Y * (y - long * droop) + out * long;
                net.leaf(tip - out * long * 0.25 + Vec3::Y * long * droop * 0.4, tip + out * long * 0.12 - Vec3::Y * 0.04, long * 0.10, Vec3::Y + out, hue * 1.25);
            }
        }
        net.onto(self);
        self
    }

    /// Blades of grass over a field so wide, from its middle: `many` of them, so high, bending over. Every one of them is a
    /// single face that looks to +Z and up.
    pub fn blades(&mut self, field: Vec2, many: usize, high: f32, color: Vec3, rng: &mut Rng) -> &mut Self {
        let mut net = Net::default();
        for _ in 0..many {
            let at = Vec3::new(rng.range(-0.5, 0.5) * field.x, -0.01, rng.range(-0.5, 0.5) * field.y);
            blade(&mut net, at, high * rng.range(0.55, 1.15), near_to(color, rng, 0.22), rng);
        }
        self.plain();
        net.onto(self);
        self
    }

    /// A tuft: blades from one root that fall apart.
    pub fn tuft(&mut self, at: Vec3, many: usize, high: f32, color: Vec3, rng: &mut Rng) -> &mut Self {
        let mut net = Net::default();
        for _ in 0..many {
            let root = at + Vec3::new(rng.range(-1.0, 1.0), 0.0, rng.range(-1.0, 1.0)) * high * 0.18;
            blade(&mut net, root, high * rng.range(0.6, 1.2), near_to(color, rng, 0.25), rng);
        }
        self.plain();
        net.onto(self);
        self
    }

    /// A low bush of small leaves.
    pub fn bush(&mut self, at: Vec3, wide: f32, high: f32, color: Vec3, rng: &mut Rng) -> &mut Self {
        self.leaves(at + Vec3::Y * high * 0.42, Vec3::new(wide * 0.5, high * 0.58, wide * 0.5), 620, wide * 0.15, color, rng)
    }

    /// Flowers on thin stalks around a place, with a few leaves under them.
    pub fn flowers(&mut self, at: Vec3, many: usize, wide: f32, petals: Vec3, rng: &mut Rng) -> &mut Self {
        self.tuft(at, many * 3, 0.16, Vec3::new(0.10, 0.19, 0.04), rng);
        let mut net = Net::default();
        for _ in 0..many {
            let a = rng.range(0.0, TAU);
            let c = at + Vec3::new(a.cos(), 0.0, a.sin()) * wide * 0.5 * rng.unit().sqrt() + Vec3::Y * rng.range(0.12, 0.24);
            let up = (Vec3::Y + Vec3::new(rng.range(-0.4, 0.4), 0.0, rng.range(-0.1, 0.6))).normalize();
            let (x, z) = up.any_orthonormal_pair();
            let (size, hue) = (rng.range(0.045, 0.07), near_to(petals, rng, 0.15));
            for i in 0..5 {
                let a = i as f32 / 5.0 * TAU;
                let out = x * a.cos() + z * a.sin();
                net.leaf(c + out * size * 0.15, c + out * size + up * size * 0.2, size * 0.85, up, hue);
            }
            let out = x * size * 0.3;
            net.leaf(c - out + up * 0.006, c + out + up * 0.006, size * 0.6, up, Vec3::new(0.42, 0.24, 0.03));
        }
        net.onto(self);
        self
    }

    /// A boulder with worn edges, so large; it is sunk a little into the ground.
    pub fn boulder(&mut self, at: Vec3, size: Vec3, color: Vec3, rng: &mut Rng) -> &mut Self {
        // A ball that flat pieces have been knocked off.
        let cuts: Vec<(Vec3, f32)> = spread(11).map(|d| ((d + Vec3::new(rng.range(-0.5, 0.5), rng.range(-0.5, 0.5), rng.range(-0.5, 0.5))).normalize(), rng.range(0.62, 0.88))).collect();
        let shape = |d: Vec3| {
            let mut r = 1.0f32;
            for (n, far) in &cuts {
                let along = d.dot(*n);
                if along > 0.05 {
                    r = r.min(far / along);
                }
            }
            d * r
        };
        let Ok(ball) = Sphere::new(1.0).mesh().ico(if size.max_element() > 0.35 { 7 } else { 2 }) else { return self };
        let (Some(points), Some(index)) = (ball.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|p| p.as_float3()), ball.indices()) else { return self };
        let turn = Quat::from_rotation_y(rng.range(0.0, TAU));
        let mut net = Net::default();
        let index: Vec<usize> = index.iter().collect();
        for t in index.as_chunks::<3>().0 {
            let p = t.map(|i| turn * (shape(Vec3::from(points[i])) * size * 0.5));
            let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y);
            let speck = rng.range(0.86, 1.14);
            let light = 0.45 + 0.55 * (p[0].y / size.y + 0.5).clamp(0.0, 1.0);
            let c = p.map(|p| net.corner(at + Vec3::Y * size.y * 0.28 + p, n * 4.0 + p.normalize_or(Vec3::Y) * 0.3, color * light * speck));
            net.index.extend(c);
        }
        net.onto(self);
        self
    }

    /// A handful of small stones.
    pub fn pebbles(&mut self, at: Vec3, many: usize, wide: f32, color: Vec3, rng: &mut Rng) -> &mut Self {
        for _ in 0..many {
            let (a, r) = (rng.range(0.0, TAU), wide * 0.5 * rng.unit().sqrt());
            let s = rng.range(0.05, 0.15) * (1.3 - r / wide);
            let hue = near_to(color, rng, 0.25);
            self.boulder(at + Vec3::new(a.cos() * r, 0.0, a.sin() * r), Vec3::new(s * rng.range(0.8, 1.4), s * 0.7, s), hue, rng);
        }
        self
    }

    /// Leaves that have fallen, each flat on the ground or nearly.
    pub fn fallen(&mut self, at: Vec3, many: usize, wide: f32, color: Vec3, rng: &mut Rng) -> &mut Self {
        let mut net = Net::default();
        for _ in 0..many {
            let (a, r, turn) = (rng.range(0.0, TAU), wide * 0.5 * rng.unit().sqrt(), rng.range(0.0, TAU));
            let c = at + Vec3::new(a.cos() * r, rng.range(0.008, 0.03), a.sin() * r);
            let along = Vec3::new(turn.cos(), rng.range(-0.06, 0.12), turn.sin()) * rng.range(0.05, 0.10);
            net.leaf(c - along * 0.5, c + along * 0.5, along.length() * 0.7, Vec3::Y, near_to(color, rng, 0.35));
        }
        self.plain();
        net.onto(self);
        self
    }
}

/// One blade of grass: a narrow three-cornered face with a bend.
fn blade(net: &mut Net, root: Vec3, high: f32, color: Vec3, rng: &mut Rng) {
    let lean = Vec3::new(rng.range(-0.75, 0.75), 1.0, rng.range(-0.55, 0.35));
    let (middle, tip) = (root + lean * high * 0.55, root + (lean * Vec3::new(1.5, 0.86, 1.6)) * high);
    let wide = Vec3::X * (0.012 + high * 0.045);
    // (Lit from above, as the whole lawn is: each by itself would glitter.)
    let n = Vec3::new(lean.x * 0.35, 1.0, 0.35);
    let a = net.corner(root - wide, n, color * 0.38);
    let b = net.corner(root + wide, n, color * 0.38);
    let c = net.corner(middle + wide * 0.8, n, color * 0.85);
    let d = net.corner(middle - wide * 0.8, n, color * 0.85);
    let e = net.corner(tip, n, color * 1.35);
    net.index.extend([a, b, c, a, c, d, d, c, e]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_that_grows_has_faces_and_stays_in_its_place() {
        let green = Vec3::new(0.1, 0.2, 0.05);
        let all: [(&str, f32, fn(&mut Sculpt, Vec3, &mut Rng)); 6] = [
            ("tree", 1.8, |s, c, r| { s.leafy_tree(3.6, 2.6, c, r); }),
            ("fir", 1.5, |s, c, r| { s.fir(4.0, 2.2, c, r); }),
            ("bush", 1.0, |s, c, r| { s.bush(Vec3::ZERO, 1.0, 0.7, c, r); }),
            ("lawn", 1.6, |s, c, r| { s.blades(Vec2::splat(2.0), 100, 0.15, c, r); }),
            ("flowers", 0.8, |s, c, r| { s.flowers(Vec3::ZERO, 6, 0.6, c, r); }),
            ("boulder", 1.0, |s, c, r| { s.boulder(Vec3::ZERO, Vec3::ONE, c, r); }),
        ];
        for (name, reach, make) in all {
            for seed in 0..5 {
                let mut s = Sculpt::new();
                make(&mut s, green, &mut Rng::new(seed));
                let facets = s.facets();
                assert!(facets.len() > 20 && facets.len() < 9_000, "{name}: {} faces", facets.len());
                for c in facets.iter().flat_map(|f| &f.corners) {
                    assert!(c.at.is_finite() && c.normal.is_finite() && Vec2::new(c.at.x, c.at.z).abs().max_element() < reach, "{name} reaches {}", c.at);
                }
            }
        }
    }
}
