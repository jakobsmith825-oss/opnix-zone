//! Worlds of blocks: the pieces of a grid that is `lit` as walls with their own light. Only sides
//! that can be seen are made. A few pieces are made each frame, on all cores, those nearest to the
//! eye first, so that a cell that is dug out is gone in the next picture and a new world is there
//! in a second.

use crate::shapes;
use oz_arcade::{
    bricks::{Bricks, Corner, Sheets, Through},
    prelude::*,
    sky::hash,
};
use gos_core::{
    assets::{Lay, Model, Sprite, Tile, Tiles},
    laid::{At, Laid, Light, Nature, PIECE},
    project::Project,
    value::light,
};
use std::{collections::HashMap, sync::Arc};

/// How light the pictures of tiles are against what they were drawn as: white would burn out.
const PAPER: f32 = 0.72;
/// So much darker is a corner for each block that sits in it.
const CORNER: [f32; 4] = [1.0, 0.78, 0.62, 0.48];
/// How high water stands in its cell where nothing is over it.
const LEVEL: f32 = 0.88;

/// The set of a grid, made ready for drawing.
pub struct Kit {
    set: Tiles,
    natures: Arc<[Nature]>,
    sheets: Arc<Sheets>,
    /// Of each tile: the numbers of its pictures around, above and below, how many metres each is
    /// wide (0: as wide as the cell), and whether it has holes.
    faces: Vec<([usize; 3], f32, bool)>,
    /// Those that are shown as models: triangles with a color, and how they shine.
    models: HashMap<u8, Vec<Facet>>,
    cell: f32,
}

/// A triangle of a model: where, which way it looks, its color, how brightly it shines.
struct Facet {
    at: [Vec3; 3],
    normal: Vec3,
    color: Vec3,
    glow: f32,
}

fn pixels(color: Vec3) -> [u8; 4] {
    Color::linear_rgb(color.x, color.y, color.z).to_srgba().to_u8_array()
}

/// A sprite as a square picture of this side.
fn sheet(s: &Sprite, side: usize) -> Vec<[u8; 4]> {
    let (w, h) = s.size();
    (0..side * side).map(|i| {
        let (x, y) = (i % side * w / side, i / side * h / side);
        s.ink(0, x, y).and_then(|k| s.inks.get(k)).map_or([0; 4], |c| pixels(light(*c) * PAPER))
    }).collect()
}

/// A surface in a color as a square picture of this side.
fn grained(t: &Tile, side: usize) -> Vec<[u8; 4]> {
    let color = light(t.color) * PAPER;
    let surface = shapes::surface(&t.surface);
    if surface == oz_arcade::easel::Surface::Plain {
        return vec![pixels(color); side * side];
    }
    let mut detail = oz_core::texture::generate(surface).detail;
    let mut now = oz_core::texture::SIZE;
    while now > side {
        detail = oz_core::texture::downsample(&detail, now, false);
        now /= 2;
    }
    let mean = detail.iter().map(|p| p[1] as f32).sum::<f32>() / detail.len() as f32;
    detail.iter().map(|p| pixels((color * Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32) / mean.max(1.0)).min(Vec3::ONE))).collect()
}

impl Kit {
    /// Of a set of tiles.
    pub fn of(project: &Project, set: &Tiles, natures: Arc<[Nature]>, cell: f32) -> Self {
        /// Pixels along a side of a surface; sprites that are smaller become as large.
        const GRAINED: usize = 64;
        const MOST: usize = 128;
        let sprite = |name: &str| project.sprites.get(name);
        let named: Vec<&str> = set.tiles.iter().flat_map(|t| [t.sprite.as_str(), &t.top, &t.under]).collect();
        let grains = set.tiles.iter().any(|t| sprite(&t.sprite).is_none() && t.surface != "plain" && t.model.is_empty());
        let side = named.iter().filter_map(|n| sprite(n)).map(|s| s.size().0.max(s.size().1)).max().unwrap_or(1).max(if grains { GRAINED } else { 1 }).next_power_of_two().min(MOST);
        let mut sheets = vec![vec![[255; 4]; side * side]];
        let mut known: HashMap<&str, usize> = HashMap::new();
        let mut faces = Vec::new();
        for t in &set.tiles {
            let mut own = None;
            let mut metres = 0.0;
            let mut find = |name: &'_ str, sheets: &mut Vec<Vec<[u8; 4]>>| -> usize {
                let key = named.iter().find(|n| **n == name).copied().unwrap_or("");
                if let Some(s) = sprite(key) {
                    return *known.entry(key).or_insert_with(|| {
                        sheets.push(sheet(s, side).into_iter().map(|p| [p[0], p[1], p[2], (p[3] as f32 * (1.0 - t.sheer)) as u8]).collect());
                        sheets.len() - 1
                    });
                }
                *own.get_or_insert_with(|| {
                    metres = shapes::surface(&t.surface).tile();
                    sheets.push(grained(t, side).into_iter().map(|p| [p[0], p[1], p[2], (p[3] as f32 * (1.0 - t.sheer)) as u8]).collect());
                    sheets.len() - 1
                })
            };
            let around = find(&t.sprite, &mut sheets);
            let top = if t.top.is_empty() { around } else { find(&t.top, &mut sheets) };
            let under = if t.under.is_empty() { around } else { find(&t.under, &mut sheets) };
            faces.push(([around, top, under], metres, [&t.sprite, &t.top, &t.under].iter().any(|n| sprite(n).is_some_and(Sprite::holed))));
        }
        let mut models = HashMap::new();
        for (i, t) in set.tiles.iter().enumerate() {
            if let Some(m) = project.models.get(&t.model) {
                models.insert(i as u8, facets(m));
            }
        }
        Self { set: set.clone(), natures, sheets: Arc::new(Sheets { side, sheets }), faces, models, cell }
    }

    /// A piece of a grid. Gives also what in it shines, by its cell.
    pub fn build(&self, laid: &Laid, light: &Light, piece: At) -> (Sculpt, Vec<(At, u8)>) {
        let near = Near::of(self, laid, light, piece);
        let mut walls = [Bricks::default(), Bricks::default(), Bricks::default()];
        let mut lamps = Vec::new();
        for (at, (tile, turn)) in laid.of(piece) {
            let (Some(t), Some((sheets, metres, holes))) = (self.set.tiles.get(tile as usize), self.faces.get(tile as usize)) else { continue };
            let here = IVec3::from(at.map(i32::from));
            if t.casts > 0.0 {
                lamps.push((at, tile));
            }
            let through = if t.sheer > 0.0 { Through::Sheer } else if *holes { Through::Holes } else { Through::Solid };
            let wall = &mut walls[through as usize];
            if let Some(m) = self.models.get(&tile) {
                self.model(&mut walls[0], m, here, turn, &near);
            } else if t.form == Lay::Full {
                self.cube(wall, t, tile, here, (sheets, *metres), &near);
            } else if t.form == Lay::Cross {
                self.cross(wall, here, sheets[0], &near);
            } else {
                self.part(wall, t, here, turn, (sheets, *metres), &near);
            }
        }
        let mut out = Sculpt::new();
        for (through, wall) in Through::ALL.into_iter().zip(walls) {
            out.wall(&self.sheets, through, wall);
        }
        (out, lamps)
    }

    fn cube(&self, wall: &mut Bricks, t: &Tile, tile: u8, here: IVec3, (sheets, metres): (&[usize; 3], f32), near: &Near) {
        let alone = t.wet && near.tile(here + IVec3::Y) != Some(tile);
        for side in [IVec3::X, IVec3::NEG_X, IVec3::Y, IVec3::NEG_Y, IVec3::Z, IVec3::NEG_Z] {
            let next = here + side;
            let low = alone && side == IVec3::Y;
            if near.dense(next) && !low || near.tile(next) == Some(tile) {
                continue;
            }
            // As one looks at that side.
            let up = if side.y != 0 { IVec3::NEG_Z } else { IVec3::Y };
            let right = up.cross(side);
            let (s, r, u) = (side.as_vec3(), right.as_vec3(), up.as_vec3());
            let sheet = sheets[match side.y { 1 => 1, -1 => 2, _ => 0 }];
            let corners = [(-1, -1), (1, -1), (1, 1), (-1, 1)].map(|(a, b)| {
                let mut at = here.as_vec3() + 0.5 + (s + r * a as f32 + u * b as f32) * 0.5;
                let uv = if metres > 0.0 { Vec2::new(at.dot(r), -at.dot(u)) * self.cell / metres } else { Vec2::new((a + 1) as f32, (1 - b) as f32) * 0.5 };
                if alone && at.y > here.y as f32 + 0.5 {
                    at.y -= 1.0 - LEVEL;
                }
                let (shade, lamps, sky) = near.corner(next, right * a, up * b);
                Corner { at: at * self.cell, uv, shade: if t.glow > 0.0 { 1.0 + t.glow } else { shade }, lamps, sky }
            });
            wall.face(sheet, s, corners);
            // Out of the water one sees its surface from below.
            if low {
                wall.face(sheet, -s, [corners[3], corners[2], corners[1], corners[0]]);
            }
        }
    }

    /// A tile that does not fill its cell.
    fn part(&self, wall: &mut Bricks, t: &Tile, here: IVec3, turn: u8, (sheets, metres): (&[usize; 3], f32), near: &Near) {
        let (middle, size) = t.form.fills();
        let turned = Quat::from_rotation_y(turn as f32 * std::f32::consts::FRAC_PI_2);
        let (lamps, sky) = near.light(here);
        let ramp = t.form == Lay::Ramp;
        for side in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z] {
            let up = if side.y != 0.0 { Vec3::NEG_Z } else { Vec3::Y };
            let right = up.cross(side);
            let sheet = sheets[if side.y > 0.0 { 1 } else if side.y < 0.0 { 2 } else { 0 }];
            let places = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| {
                let mut p = middle + (side + right * a + up * b) * 0.5 * size;
                // A ramp is a block whose front has sunk in.
                if ramp && p.y > 0.0 && p.z > 0.0 {
                    p.y = -0.5;
                }
                p
            });
            let normal = (places[1] - places[0]).cross(places[2] - places[0]).normalize_or((places[2] - places[0]).cross(places[3] - places[0]).normalize_or_zero());
            if normal == Vec3::ZERO {
                continue;
            }
            let corners = places.map(|p| {
                // (What it shows is cut out of the picture where it is, not squeezed into it.)
                let uv = Vec2::new(p.dot(right), -p.dot(up)) + 0.5;
                Corner { at: (here.as_vec3() + 0.5 + turned * p) * self.cell, uv: if metres > 0.0 { uv * self.cell / metres } else { uv }, shade: if t.glow > 0.0 { 1.0 + t.glow } else { 1.0 }, lamps, sky }
            });
            wall.face(sheet, turned * normal, corners);
        }
    }

    /// What grows: two pictures crossed, each not quite where the next one stands.
    fn cross(&self, wall: &mut Bricks, here: IVec3, sheet: usize, near: &Near) {
        /// How far from the middle it may stand, in cells, and how much lower it may be.
        const OFF: f32 = 0.18;
        const LOW: f32 = 0.2;
        let dice = |n| hash(here, n);
        let foot = here.as_vec3() + Vec3::new(0.5 + (dice(21) - 0.5) * 2.0 * OFF, 0.0, 0.5 + (dice(22) - 0.5) * 2.0 * OFF);
        let tall = 1.0 - dice(23) * LOW;
        let (lamps, sky) = near.light(here);
        for way in [Vec3::new(1.0, 0.0, 1.0), Vec3::new(1.0, 0.0, -1.0)] {
            let half = way.normalize() * 0.5;
            for half in [half, -half] {
                let corner = |at: Vec3, uv: Vec2| Corner { at: (foot + at) * self.cell, uv, shade: 1.0, lamps, sky };
                // (Lit like the ground it stands on, from whichever side one looks.)
                wall.face(sheet, Vec3::Y, [corner(-half, Vec2::Y), corner(half, Vec2::ONE), corner(half + Vec3::Y * tall, Vec2::X), corner(-half + Vec3::Y * tall, Vec2::ZERO)]);
            }
        }
    }

    fn model(&self, wall: &mut Bricks, facets: &[Facet], here: IVec3, turn: u8, near: &Near) {
        let turned = Quat::from_rotation_y(turn as f32 * std::f32::consts::FRAC_PI_2);
        let foot = here.as_vec3() + Vec3::new(0.5, 0.0, 0.5);
        let (lamps, sky) = near.light(here);
        for f in facets {
            let uv = Bricks::plain(f.color);
            wall.triangle(0, turned * f.normal, f.at.map(|p| Corner { at: (foot + turned * p) * self.cell, uv, shade: 1.0 + f.glow, lamps, sky }));
        }
    }

    /// The light of a tile that casts some: its color, and how far it reaches in metres.
    pub fn lamp(&self, tile: u8) -> Option<(Vec3, f32)> {
        self.set.tiles.get(tile as usize).map(|t| (light(t.color), t.casts * self.cell))
    }
}

/// The triangles of a model as it rests.
fn facets(m: &Model) -> Vec<Facet> {
    let mut out = Vec::new();
    for (part, net) in shapes::posed(m, &m.pose(None, 0.0)) {
        for t in &net.index {
            let at = t.map(|i| net.at[i as usize]);
            let normal = (at[1] - at[0]).cross(at[2] - at[0]).normalize_or(Vec3::Y);
            out.push(Facet { at, normal, color: net.color.get(t[0] as usize).copied().unwrap_or(Vec3::ONE) * if part.glow > 0.0 { 1.0 } else { PAPER }, glow: part.glow });
        }
    }
    out
}

/// A piece with one row of cells more all around it, for quick looks to the side.
struct Near<'a> {
    kit: &'a Kit,
    first: IVec3,
    cells: Vec<u8>,
    light: Vec<(Vec3, f32)>,
}

/// Cells along a side of that.
const WIDE: i32 = PIECE + 2;
/// Nothing is there.
const NONE: u8 = 255;

impl<'a> Near<'a> {
    fn of(kit: &'a Kit, laid: &Laid, light: &Light, piece: At) -> Self {
        let first = IVec3::from(piece.map(i32::from)) * PIECE - 1;
        let many = (WIDE * WIDE * WIDE) as usize;
        let (mut cells, mut lights) = (vec![NONE; many], vec![(Vec3::ZERO, 1.0); many]);
        for i in 0..WIDE * WIDE * WIDE {
            let at = first + IVec3::new(i % WIDE, i / (WIDE * WIDE), i / WIDE % WIDE);
            let Some(at) = gos_core::stage::cell_at(at) else { continue };
            cells[i as usize] = laid.get(at).map_or(NONE, |c| c.0);
            lights[i as usize] = light.seen(at);
        }
        Self { kit, first, cells, light: lights }
    }
    fn index(&self, at: IVec3) -> usize {
        let p = at - self.first;
        (p.y * WIDE * WIDE + p.z * WIDE + p.x) as usize
    }
    fn tile(&self, at: IVec3) -> Option<u8> {
        self.cells.get(self.index(at)).copied().filter(|t| *t != NONE)
    }
    fn dense(&self, at: IVec3) -> bool {
        self.tile(at).and_then(|t| self.kit.natures.get(t as usize)).is_some_and(|n| n.dense)
    }
    fn light(&self, at: IVec3) -> (Vec3, f32) {
        self.light.get(self.index(at)).copied().unwrap_or((Vec3::ZERO, 1.0))
    }
    /// The corner of a side that looks into the cell `at`: how dark it is, and its light, which is
    /// that of all open cells that meet there.
    fn corner(&self, at: IVec3, a: IVec3, b: IVec3) -> (f32, Vec3, f32) {
        let (x, y) = (self.dense(at + a), self.dense(at + b));
        let across = self.dense(at + a + b);
        let shut = if x && y { 3 } else { x as usize + y as usize + across as usize };
        let (mut lamps, mut sky) = self.light(at);
        let mut many = 1.0;
        for (open, at) in [(!x, at + a), (!y, at + b), (!across && !(x && y), at + a + b)] {
            if open {
                let (l, s) = self.light(at);
                (lamps, sky, many) = (lamps + l, sky + s, many + 1.0);
            }
        }
        (CORNER[shut], lamps / many, sky / many)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gos_core::laid::natures;

    /// Only the shell of a hill is made, and what stands on the border of two pieces hides both ways.
    #[test]
    fn what_nobody_sees_is_not_made() {
        let project = Project::fresh("");
        let set = Tiles::default();
        let natures = natures(&set, |_| None);
        let laid: Laid = (0..32).flat_map(|x| (0..16).flat_map(move |y| (0..16).map(move |z| ([x, y, z], (2, 0))))).collect();
        let light = Light::of(&laid, &natures);
        let kit = Kit::of(&project, &set, natures, 1.0);
        let (near, _) = kit.build(&laid, &light, [0, 0, 0]);
        // Five sides of the first piece are open; the sixth leans on the second.
        assert_eq!(near.faces_of_walls(), 5 * 16 * 16);
    }
}
