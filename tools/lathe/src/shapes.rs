//! Models, sprites, words, tiles and land as shapes the easel can stand somewhere.
//!
//! A shape's name says what it is made from, so the same thing is never made twice, and a thing
//! that was changed is simply another.

use oz_arcade::{easel::Surface, prelude::*};
use oz_engine::sculpt::{Clay, Shape, Stain};
use oz_lathe::{
    assets::{Form, Lay, Model, Part, Sprite, Tiles, SURFACES},
    land::Relief,
    scene::{Node, spin},
    value::light,
};
use std::{
    collections::{BTreeMap, hash_map::DefaultHasher},
    hash::{Hash, Hasher},
};

/// A number that is another when anything about it is.
pub fn mark(of: &impl std::fmt::Debug) -> u64 {
    struct Ink(DefaultHasher);
    impl std::fmt::Write for Ink {
        fn write_str(&mut self, s: &str) -> std::fmt::Result {
            s.hash(&mut self.0);
            Ok(())
        }
    }
    let mut ink = Ink(DefaultHasher::new());
    let _ = std::fmt::Write::write_fmt(&mut ink, format_args!("{of:?}"));
    ink.0.finish()
}

/// By its name in the files.
pub fn surface(name: &str) -> Surface {
    SURFACES.iter().position(|s| *s == name).and_then(|i| Surface::ALL.get(i)).copied().unwrap_or(Surface::Plain)
}

/// A block cut away along its length: full height behind (-z), nothing in front.
fn wedge(sculpt: &mut Sculpt, at: Transform, tint: Vec3) {
    let p = [Vec3::new(-0.5, -0.5, 0.5), Vec3::new(0.5, -0.5, 0.5), Vec3::new(0.5, -0.5, -0.5), Vec3::new(-0.5, -0.5, -0.5), Vec3::new(0.5, 0.5, -0.5), Vec3::new(-0.5, 0.5, -0.5)];
    solid(sculpt, at, tint, &[&[p[0], p[1], p[4], p[5]], &[p[3], p[2], p[1], p[0]], &[p[2], p[3], p[5], p[4]], &[p[1], p[2], p[4]], &[p[3], p[0], p[5]]]);
}
/// A block whose top is this wide against its foot.
fn tower(sculpt: &mut Sculpt, at: Transform, taper: f32, tint: Vec3) {
    let ring = |y: f32, k: f32| [Vec3::new(-0.5 * k, y, 0.5 * k), Vec3::new(0.5 * k, y, 0.5 * k), Vec3::new(0.5 * k, y, -0.5 * k), Vec3::new(-0.5 * k, y, -0.5 * k)];
    let (f, t) = (ring(-0.5, 1.0), ring(0.5, taper.max(0.0)));
    let mut faces: Vec<Vec<Vec3>> = (0..4).map(|i| vec![f[i], f[(i + 1) % 4], t[(i + 1) % 4], t[i]]).collect();
    faces.push(t.to_vec());
    faces.push(f.iter().rev().copied().collect());
    let faces: Vec<&[Vec3]> = faces.iter().map(Vec::as_slice).collect();
    solid(sculpt, at, tint, &faces);
}
/// Flat faces, each with its corners the way round that looks outward.
fn solid(sculpt: &mut Sculpt, at: Transform, tint: Vec3, faces: &[&[Vec3]]) {
    let (mut p, mut n, mut i) = (Vec::new(), Vec::new(), Vec::new());
    let m = at.to_matrix();
    for face in faces {
        let c: Vec<Vec3> = face.iter().map(|c| m.transform_point3(*c)).collect();
        // (A face may have shrunk to a line: take the corners that still span something.)
        let normal = (0..c.len()).map(|k| (c[(k + 1) % c.len()] - c[k]).cross(c[(k + 2) % c.len()] - c[k])).max_by(|a, b| a.length_squared().total_cmp(&b.length_squared())).unwrap_or(Vec3::Y).normalize_or(Vec3::Y);
        let first = p.len() as u32;
        p.extend(c.iter().map(|c| c.to_array()));
        n.extend(c.iter().map(|_| normal.to_array()));
        i.extend((1..c.len() as u32 - 1).flat_map(|k| [first, first + k, first + k + 1]));
    }
    let colors = vec![[tint.x, tint.y, tint.z, 1.0]; p.len()];
    sculpt.net(p, n, colors, i);
}

/// A form of these measures, standing in the middle.
pub fn form(sculpt: &mut Sculpt, form: Form, at: Transform, size: Vec3, taper: f32, tint: Vec3) {
    let whole = at * Transform::from_scale(size);
    match form {
        Form::Block => { sculpt.block_at(at, size, tint); }
        Form::Ball => { sculpt.add(Sphere::new(0.5).mesh().uv(28, 16), whole, tint); }
        Form::Rod | Form::Cone => {
            let top = if form == Form::Cone { 1e-3 } else { taper.max(1e-3) };
            let mesh = ConicalFrustum { radius_top: 0.5 * top, radius_bottom: 0.5, height: 1.0 }.mesh().resolution(if size.x.max(size.z) > 1.5 { 40 } else { 24 }).build();
            sculpt.add(mesh, whole, tint);
        }
        Form::Gem => {
            let was = sculpt.at;
            sculpt.at = was * at;
            sculpt.gem(Vec3::ZERO, size * 0.5, tint);
            sculpt.at = was;
        }
        Form::Ring => {
            // As thick as it is high.
            let thick = (size.y / size.x.max(1e-3) * 0.5).clamp(0.01, 0.24);
            let mesh = Torus { minor_radius: thick, major_radius: 0.5 - thick }.mesh().minor_resolution(12).major_resolution(40).build();
            sculpt.add(mesh, at * Transform::from_scale(Vec3::new(size.x, size.x, size.z)), tint);
        }
        Form::Wedge => wedge(sculpt, whole, tint),
        Form::Tower => tower(sculpt, whole, taper, tint),
    }
}

fn part(sculpt: &mut Sculpt, p: &Part) {
    if p.glow > 0.0 { sculpt.glow(p.glow) } else { sculpt.of(surface(&p.surface)) };
    form(sculpt, p.form, Transform::from_translation(p.at).with_rotation(spin(p.turn)), p.size, p.taper, light(p.color));
}

/// How finely clay is felt through, against the size of the whole.
const CLAY_CELLS: f32 = 44.0;

/// One limb of a model; the body has no name.
pub fn limb(model: &Model, name: &str) -> Sculpt {
    let mut out = Sculpt::new();
    let parts: Vec<Part> = model.all_parts().into_iter().filter(|p| p.limb == name || (name.is_empty() && !model.limbs.iter().any(|l| l.name == p.limb))).collect();
    if model.soft <= 0.0 {
        parts.iter().for_each(|p| part(&mut out, p));
        return out;
    }
    let mut clay = Clay::new(model.soft, 0.0);
    let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
    for p in &parts {
        // What shines, and what has a hole, is put on as it is.
        if p.glow > 0.0 || p.form == Form::Ring {
            part(&mut out, p);
            continue;
        }
        let c = p.color.clamp(Vec3::ZERO, Vec3::ONE) * 255.0;
        let stain = Stain((c.x as u32) << 16 | (c.y as u32) << 8 | c.z as u32, 0.0);
        let turn = spin(p.turn);
        let half = p.size * 0.5;
        let up = turn * Vec3::Y * half.y;
        low = low.min(p.at - half.length());
        high = high.max(p.at + half.length());
        let wide = half.x.min(half.z);
        match p.form {
            Form::Ball | Form::Gem => clay.egg(p.at, half, turn, stain),
            Form::Rod => clay.bone(p.at - up, p.at + up, wide, wide * p.taper.max(0.05), stain),
            Form::Cone => clay.bone(p.at - up, p.at + up, wide, wide * 0.05, stain),
            _ => clay.slab(p.at, half, (model.soft * 0.6).min(half.min_element() * 0.9), turn, stain),
        };
    }
    if low.x <= high.x {
        let cell = ((high - low).max_element() / CLAY_CELLS).max(0.008);
        let mut fired = Shape::default();
        clay.fire(cell, &mut fired);
        out.plain();
        if let Some(mesh) = fired.lit.mesh() {
            out.skin(mesh, Transform::IDENTITY);
        }
    }
    out
}

/// One picture of a sprite, its pixels a metre each, its feet at 0; `thick` in pixels.
pub fn picture(sprite: &Sprite, frame: usize, thick: f32, glow: f32) -> Sculpt {
    let mut out = Sculpt::new();
    if glow > 0.0 { out.glow(glow) } else { out.plain() };
    let (w, h) = sprite.size();
    let deep = thick.max(0.02);
    let mut done = vec![false; w * h];
    for y in 0..h {
        for x in 0..w {
            let Some(ink) = sprite.ink(frame, x, y).filter(|_| !done[y * w + x]) else { continue };
            // As wide as it goes, then as high.
            let same = |x: usize, y: usize, done: &[bool]| !done[y * w + x] && sprite.ink(frame, x, y) == Some(ink);
            let wide = (x..w).take_while(|x| same(*x, y, &done)).count();
            let high = (y..h).take_while(|y| (x..x + wide).all(|x| same(x, *y, &done))).count();
            for row in y..y + high {
                done[row * w + x..row * w + x + wide].fill(true);
            }
            let size = Vec3::new(wide as f32, high as f32, deep);
            let at = Vec3::new(x as f32 + size.x * 0.5 - w as f32 * 0.5, (h - y) as f32 - size.y * 0.5, 0.0);
            out.block(at, size, light(sprite.inks.get(ink).copied().unwrap_or(Vec3::ONE)));
        }
    }
    out
}

/// Words, letters 1 high, standing around the middle.
pub fn words(text: &str) -> Sculpt {
    use oz_core::strokes::{paths, width};
    /// How far letters reach up on their grid, and how far apart they and lines are.
    const TALL: f32 = 6.0;
    const GAP: f32 = 1.6;
    const LINE: f32 = 9.0;
    const THICK: f32 = 0.9;
    let mut out = Sculpt::new();
    let lines: Vec<&str> = text.lines().collect();
    for (row, line) in lines.iter().enumerate() {
        let long: f32 = line.chars().map(|c| width(c) + GAP).sum::<f32>() - GAP;
        let mut x = -long * 0.5;
        let y = (lines.len() as f32 - 1.0 - row as f32) * LINE;
        for c in line.chars() {
            for path in paths(c).into_iter().flatten() {
                for (i, pair) in path.windows(2).enumerate() {
                    let (a, b) = (pair[0], pair[1]);
                    let along = b - a;
                    // (A little less thick at every other stroke: no two sides fall together.)
                    let deep = THICK * if i % 2 == 0 { 1.0 } else { 0.96 };
                    let at = Transform::from_translation(((a + b) * 0.5 + Vec2::new(x, y)).extend(0.0) / TALL).with_rotation(Quat::from_rotation_z(along.to_angle()));
                    out.block_at(at, Vec3::new(along.length() + THICK, THICK, deep) / TALL, Vec3::ONE);
                }
                if path.len() == 1 {
                    out.block((path[0] + Vec2::new(x, y)).extend(0.0) / TALL, Vec3::splat(THICK) / TALL, Vec3::ONE);
                }
            }
            x += width(c) + GAP;
        }
    }
    out
}

/// Cells along each side of a piece of a grid that is made at once.
pub const CHUNK: i32 = 16;

/// The cells of a grid by the piece they are in.
pub fn chunks(laid: &BTreeMap<[i16; 3], (u8, u8)>) -> BTreeMap<[i32; 3], Vec<([i16; 3], (u8, u8))>> {
    let mut out: BTreeMap<[i32; 3], Vec<_>> = BTreeMap::new();
    for (at, cell) in laid {
        out.entry(at.map(|v| (v as i32).div_euclid(CHUNK))).or_default().push((*at, *cell));
    }
    out
}

/// A piece of a grid: only the sides one can see. `model` finds the models tiles show instead.
pub fn tiles<'a>(cells: &[([i16; 3], (u8, u8))], laid: &BTreeMap<[i16; 3], (u8, u8)>, set: &Tiles, cell: f32, model: impl Fn(&str) -> Option<&'a Model>) -> Sculpt {
    let mut out = Sculpt::new();
    let full = |at: [i16; 3]| laid.get(&at).and_then(|c| set.tiles.get(c.0 as usize)).is_some_and(|t| t.form == Lay::Full && t.model.is_empty() && t.glow <= 0.0);
    let sides = [IVec3::X, IVec3::NEG_X, IVec3::Y, IVec3::NEG_Y, IVec3::Z, IVec3::NEG_Z];
    // By tile, so that each has its own surface.
    let mut by: BTreeMap<u8, Vec<([i16; 3], u8)>> = BTreeMap::new();
    cells.iter().for_each(|(at, (tile, turn))| by.entry(*tile).or_default().push((*at, *turn)));
    for (tile, cells) in by {
        let Some(t) = set.tiles.get(tile as usize) else { continue };
        let tint = light(t.color);
        let own = model(&t.model);
        let (mut p, mut n, mut colors, mut i) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        if t.glow > 0.0 { out.glow(t.glow) } else { out.of(surface(&t.surface)) };
        for (at, turn) in cells {
            let middle = (Vec3::from(at.map(f32::from)) + 0.5) * cell;
            let turned = Transform::from_translation(middle).with_rotation(Quat::from_rotation_y(turn as f32 * std::f32::consts::FRAC_PI_2));
            if let Some(m) = own {
                let was = out.at;
                out.at = was * turned * Transform::from_translation(Vec3::NEG_Y * cell * 0.5).with_scale(Vec3::splat(cell));
                m.all_parts().iter().for_each(|q| part(&mut out, q));
                out.at = was;
                if t.glow > 0.0 { out.glow(t.glow) } else { out.of(surface(&t.surface)) };
                continue;
            }
            // No two cells quite alike, or a wall of them is one flat color.
            let speck = 0.93 + 0.07 * oz_arcade::sky::hash(IVec3::from(at.map(i32::from)), 3);
            match t.form {
                Lay::Full => {
                    for side in sides {
                        let next = IVec3::from(at.map(i32::from)) + side;
                        if full(next.to_array().map(|v| v as i16)) {
                            continue;
                        }
                        let s = side.as_vec3();
                        let u = if side.y != 0 { Vec3::X } else { Vec3::Y };
                        let w = s.cross(u);
                        let first = p.len() as u32;
                        for (a, b) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
                            let corner = middle + (s * 0.5 + u * a + w * b) * cell;
                            p.push(corner.to_array());
                            n.push(s.to_array());
                            // Where three meet it is a little darker: blocks sit in each other's corners.
                            let near = |v: Vec3| { let c = IVec3::from(at.map(i32::from)) + side + (v * 2.0).as_ivec3(); full(c.to_array().map(|v| v as i16)) };
                            let dim = 1.0 - 0.16 * (near(u * a) as u8 + near(w * b) as u8) as f32;
                            let c = tint * speck * if t.glow > 0.0 { 1.0 } else { dim };
                            colors.push([c.x, c.y, c.z, 1.0]);
                        }
                        i.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
                    }
                }
                Lay::Ramp => wedge(&mut out, turned * Transform::from_scale(Vec3::splat(cell)), tint * speck),
                form => {
                    let (m, size) = form.fills();
                    out.block_at(turned * Transform::from_translation(m * cell), size * cell, tint * speck);
                }
            }
        }
        if !p.is_empty() {
            out.net(p, n, colors, i);
        }
    }
    out
}

/// The land, painted from low to high; rock where it is steep.
pub fn land(node: &Node) -> Sculpt {
    let relief = Relief::of(node);
    let mut out = Sculpt::new();
    let (low, top, high) = (light(node.vec("low")), light(node.vec("top")), node.number("high").max(0.01));
    let (road, road_wide) = (light(node.vec("road_color")), node.number("road_wide"));
    let places: Vec<Vec3> = (0..relief.points * relief.points).map(|i| relief.point(i % relief.points, i / relief.points)).collect();
    let mut normals = vec![Vec3::ZERO; places.len()];
    let mut index = Vec::new();
    for t in relief.triangles() {
        let [a, b, c] = t.map(|i| places[i as usize]);
        let n = (b - a).cross(c - a);
        t.iter().for_each(|i| normals[*i as usize] += n);
        index.extend(t);
    }
    let colors = places.iter().zip(&normals).map(|(p, n)| {
        let n = n.normalize_or(Vec3::Y);
        let k = oz_arcade::sky::step(0.25, 0.75, p.y / high + oz_arcade::sky::noise(*p * 0.11, 5) * 0.4 - 0.2);
        let steep = oz_arcade::sky::step(0.80, 0.62, n.y);
        let c = low.lerp(top, k).lerp(top * 0.55, steep) * (0.8 + 0.4 * oz_arcade::sky::noise(*p * 0.5, 9));
        // Worn along the edges, so that the road does not look drawn with a ruler.
        let worn = oz_arcade::sky::noise(*p * 0.8, 3) - 0.5;
        let c = oz_lathe::land::road(node, p.x, p.z).map_or(c, |(far, _)| c.lerp(road * (0.8 + 0.4 * oz_arcade::sky::noise(*p * 0.9, 7)), oz_arcade::sky::step(0.65, 0.35, far / road_wide + worn * 0.35)));
        [c.x, c.y, c.z, 1.0]
    }).collect();
    out.of(surface(&node.text("surface")));
    out.net(places.iter().map(|p| p.to_array()).collect(), normals.iter().map(|n| n.normalize_or(Vec3::Y).to_array()).collect(), colors, index);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_tell_things_apart() {
        assert_eq!(mark(&(1, "a")), mark(&(1, "a")));
        assert_ne!(mark(&(1, "a")), mark(&(1, "b")));
    }

    #[test]
    fn every_form_can_be_made() {
        for f in Form::ALL {
            let mut s = Sculpt::new();
            form(&mut s, f, Transform::IDENTITY, Vec3::new(1.0, 2.0, 3.0), 0.5, Vec3::ONE);
        }
        let m = Model::of(Form::ALL.iter().enumerate().map(|(i, f)| Part::new(*f, [i as f32, 0.0, 0.0], [1.0; 3], "red")).collect());
        limb(&m, "");
        limb(&m.soft(0.2), "");
        words("HELLO, WORLD!\n{TWO} .");
    }
}
