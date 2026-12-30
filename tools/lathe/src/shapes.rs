//! Models, sprites, words, tiles and land as shapes the easel can stand somewhere.
//!
//! A shape's name says what it is made from, so the same thing is never made twice, and a thing
//! that was changed is simply another.

use oz_arcade::{easel::{Holders, Picture, Surface}, prelude::*};
use oz_engine::{net::{self, Net}, sculpt::{Clay, Shape, Stain}};
use oz_lathe::{
    assets::{Form, Lay, Model, Part, Sprite, Stroke, Tiles, SURFACES},
    land::Relief,
    scene::{Node, spin},
    value::light,
};
use std::{
    collections::{BTreeMap, hash_map::DefaultHasher},
    hash::{Hash, Hasher},
    sync::Arc,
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

/// Its line with as many places as it needs to look soft, in metres. Of a tube each has the share
/// of its length that is behind it.
fn line(p: &Part) -> Vec<Vec3> {
    /// Steps between two points of a soft line.
    const STEPS: usize = 6;
    let fine = if p.curved { net::curve(&p.line, p.form == Form::Outline, STEPS) } else { p.line.clone() };
    // (What is spun stays on its own side of the middle, however far a curve swings out.)
    fine.into_iter().map(|v| if p.form == Form::Spun { v.max(Vec3::new(0.0, f32::MIN, f32::MIN)) } else { v * p.size }).collect()
}
/// The places of a tube and how thick it is at each, from its middle.
fn tube(p: &Part) -> Vec<(Vec3, f32)> {
    let line = line(p);
    let mut far = vec![0.0];
    line.windows(2).for_each(|w| far.push(far[far.len() - 1] + w[0].distance(w[1])));
    let whole = far[far.len() - 1].max(1e-6);
    line.iter().zip(far).map(|(v, f)| (*v, (p.thick * 0.5 * (1.0 + (p.taper - 1.0) * f / whole)).max(1e-3))).collect()
}

/// How far round edges go in, in metres, on something whose shortest side is so long.
fn rounding(p: &Part, side: f32) -> f32 {
    p.round.clamp(0.0, 1.0) * side * 0.5
}

/// A piece as a net, standing around its own middle.
fn made(p: &Part) -> Net {
    let size = p.size.max(Vec3::splat(1e-3));
    let half = Vec3::splat(0.5);
    // More sides for what is large.
    let sides = if size.x.max(size.z) > 1.5 { 48 } else { 28 };
    match p.form {
        Form::Block => Net::block(size, rounding(p, size.min_element())),
        Form::Ball => Net::ball(size),
        Form::Rod | Form::Cone => {
            let top = if p.form == Form::Cone { 0.0 } else { p.taper.max(0.0) };
            Net::spun(&[Vec2::new(0.5, -0.5), Vec2::new(0.5 * top, 0.5)], sides).scaled(size)
        }
        Form::Gem => {
            let tips = [Vec3::X, Vec3::NEG_Z, Vec3::NEG_X, Vec3::Z];
            let faces: Vec<Vec<Vec3>> = (0..4).flat_map(|i| { let (a, b) = (tips[i], tips[(i + 1) % 4]); [vec![a, b, Vec3::Y], vec![b, a, Vec3::NEG_Y]] }).collect();
            Net::solid(&faces).scaled(size * 0.5)
        }
        Form::Ring => Net::ring(size),
        // Full height behind (-z), nothing in front.
        Form::Wedge => {
            let p = [Vec3::new(-0.5, -0.5, 0.5), Vec3::new(0.5, -0.5, 0.5), Vec3::new(0.5, -0.5, -0.5), -half, Vec3::new(0.5, 0.5, -0.5), Vec3::new(-0.5, 0.5, -0.5)];
            Net::solid(&[vec![p[0], p[1], p[4], p[5]], vec![p[3], p[2], p[1], p[0]], vec![p[2], p[3], p[5], p[4]], vec![p[1], p[2], p[4]], vec![p[3], p[0], p[5]]]).scaled(size)
        }
        Form::Tower => {
            let ring = |y: f32, k: f32| [Vec3::new(-0.5 * k, y, 0.5 * k), Vec3::new(0.5 * k, y, 0.5 * k), Vec3::new(0.5 * k, y, -0.5 * k), Vec3::new(-0.5 * k, y, -0.5 * k)];
            let (f, t) = (ring(-0.5, 1.0), ring(0.5, p.taper.max(0.0)));
            let mut faces: Vec<Vec<Vec3>> = (0..4).map(|i| vec![f[i], f[(i + 1) % 4], t[(i + 1) % 4], t[i]]).collect();
            faces.push(t.to_vec());
            faces.push(f.iter().rev().copied().collect());
            Net::solid(&faces).scaled(size)
        }
        Form::Spun => Net::spun(&line(p).iter().map(|v| v.truncate()).collect::<Vec<_>>(), sides).scaled(size),
        Form::Outline => Net::pushed(&line(p).iter().map(|v| v.truncate()).collect::<Vec<_>>(), size.z, rounding(p, size.z)),
        Form::Tube => Net::tube(&tube(p), 14),
        Form::Sheet => sheet(p),
    }
}

/// Where a picture has the same color, as boxes of pixels: x, y, how wide, how high, the ink.
fn patches(sprite: &Sprite, frame: usize) -> Vec<([usize; 4], usize)> {
    let (w, h) = sprite.size();
    let mut done = vec![false; w * h];
    let mut out = Vec::new();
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
            out.push(([x, y, wide, high], ink));
        }
    }
    out
}
/// A sprite on a sheet, cut out along its pixels.
fn sheet(p: &Part) -> Net {
    let Some(sprite) = &p.look else { return Net::block(p.size, 0.0) };
    let (w, h) = sprite.size();
    let pixel = Vec3::new(p.size.x / w as f32, p.size.y / h as f32, 1.0);
    let mut out = Net::default();
    for ([x, y, wide, high], ink) in patches(sprite, (p.picture as usize).min(sprite.frames.len().saturating_sub(1))) {
        let size = Vec3::new(wide as f32, high as f32, p.size.z.max(1e-3));
        let at = Vec3::new(x as f32 + (size.x - w as f32) * 0.5, h as f32 * 0.5 - y as f32 - size.y * 0.5, 0.0);
        let mut one = Net::block(size * pixel, 0.0).moved(Quat::IDENTITY, at * pixel);
        one.color.fill(light(sprite.inks.get(ink).copied().unwrap_or(Vec3::ONE)));
        out.join(&one);
    }
    out
}

/// A piece as it stands in its model, with its colors.
pub fn stand(p: &Part) -> Net {
    /// Into so many steps from foot to top is cut what is bent.
    const STEPS: f32 = 18.0;
    let mut net = made(p);
    if p.is_shaped() && (p.bend.abs() > 0.5 || p.twist != 0.0) {
        let step = p.size.y / STEPS;
        net = net.finer(|a, b| if (a.y - b.y).abs() > step * 1.01 { 0.0 } else { f32::MAX });
    }
    let (foot, top) = (light(p.color), light(p.fade.unwrap_or(p.color)));
    for (c, at) in net.color.iter_mut().zip(&net.at) {
        // (What is on a sheet has colors of its own.)
        let own = if p.form == Form::Sheet { *c } else { Vec3::ONE };
        *c = own * foot.lerp(top, (at.y / p.size.y.max(1e-3) + 0.5).clamp(0.0, 1.0));
    }
    if p.is_shaped() {
        net = net.shaped(|v| p.shaped(v));
    }
    net.moved(spin(p.turn), p.at)
}

/// What a piece is made of comes next.
fn stuff(sculpt: &mut Sculpt, p: &Part) {
    if p.glow > 0.0 { sculpt.glow(p.glow) } else if p.metal { sculpt.metal(surface(&p.surface)) } else { sculpt.of(surface(&p.surface)) };
}
fn lay(sculpt: &mut Sculpt, net: &Net) {
    if !net.index.is_empty() {
        sculpt.skin(net.mesh(), Transform::IDENTITY);
    }
}

/// A form of these measures, standing in the middle.
pub fn form(sculpt: &mut Sculpt, form: Form, at: Transform, size: Vec3, taper: f32, tint: Vec3) {
    let p = Part { size, taper, ..Part::new(form, [0.0; 3], [1.0; 3], "white") };
    sculpt.skin(made(&p).painted(tint).mesh(), at);
}

/// Strokes of the brush as they lie on this limb.
fn strokes(model: &Model, name: &str) -> Vec<Stroke> {
    let here = |s: &Stroke| s.limb == name || name.is_empty() && !model.limbs.iter().any(|l| l.name == s.limb);
    all_strokes(model).into_iter().filter(here).collect()
}
fn all_strokes(model: &Model) -> Vec<Stroke> {
    model.paint.iter().flat_map(|s| std::iter::once(s.clone()).chain(s.mirror.then(|| s.other_side()))).collect()
}
/// Painted over; where the brush was, corners are close enough together to hold its color.
fn brushed(net: Net, strokes: &[Stroke]) -> Net {
    /// So many corners from the middle of a stroke to its edge, but none nearer than this, in metres.
    const FINE: f32 = 4.0;
    const LEAST: f32 = 0.008;
    if strokes.is_empty() {
        return net;
    }
    let boxes: Vec<(Vec3, Vec3, f32)> = strokes.iter().map(|s| { let b = s.line.iter().fold((Vec3::MAX, Vec3::MIN), |b, p| (b.0.min(*p), b.1.max(*p))); (b.0 - s.wide, b.1 + s.wide, (s.wide / FINE).max(LEAST)) }).collect();
    let mut net = net.finer(|a, b| boxes.iter().zip(strokes).filter(|(x, s)| {
        let (lo, hi) = (a.min(b), a.max(b));
        if lo.cmpgt(x.1).any() || hi.cmplt(x.0).any() {
            return false;
        }
        // (Long edges may cross a stroke that neither end is near.)
        let long = a.distance(b) * 0.5;
        Stroke { wide: s.wide + long, soft: 0.0, line: s.line.clone(), limb: String::new(), ..**s }.on((a + b) * 0.5) > 0.0
    }).map(|(x, _)| x.2).fold(f32::MAX, f32::min));
    for (p, c) in net.at.iter().zip(&mut net.color) {
        for (s, x) in strokes.iter().zip(&boxes) {
            if p.cmpge(x.0).all() && p.cmple(x.1).all() {
                *c = c.lerp(light(s.color), s.on(*p));
            }
        }
    }
    net
}

/// The pieces of one limb as nets, holes cut and paint put on; and of which piece each is. The
/// body has no name.
pub fn nets(model: &Model, name: &str) -> Vec<(Part, Net)> {
    nets_of(model, name, |_| true)
}
/// Only those that are asked for.
fn nets_of(model: &Model, name: &str, which: impl Fn(&Part) -> bool) -> Vec<(Part, Net)> {
    let parts = parts_of(model, name);
    let strokes = strokes(model, name);
    let boxes: Vec<(Vec3, Vec3)> = parts.iter().map(Part::bounds).collect();
    let near = |a: usize, b: usize| boxes[a].0.cmple(boxes[b].1).all() && boxes[a].1.cmpge(boxes[b].0).all();
    (0..parts.len()).filter(|i| !parts[*i].carve && which(&parts[*i])).map(|i| {
        let p = &parts[i];
        // A hole goes through what was there before it: a door set into it later stays.
        let holes: Vec<&Part> = (i + 1..parts.len()).filter(|k| parts[*k].carve && near(i, *k)).map(|k| &parts[k]).collect();
        let strokes: &[Stroke] = if p.glow > 0.0 { &[] } else { &strokes };
        let net = kept(mark(&(p, &holes, strokes)), || {
            let mut net = stand(p);
            holes.iter().for_each(|h| net.carve(&stand(h)));
            brushed(net, strokes)
        });
        (p.clone(), net)
    }).collect()
}
/// A piece as it is seen, to be pointed at.
#[derive(Clone)]
pub struct Solid {
    /// Which piece of the model it is.
    pub index: usize,
    /// The limb it hangs on, or none.
    pub limb: String,
    /// It is a hole: only there to be found from inside.
    pub hole: bool,
    /// Its form, at rest.
    pub net: Net,
    /// The box around it.
    pub low: Vec3,
    /// The other corner.
    pub high: Vec3,
}

/// Every piece of a model on its own, those there are many of and those on the other side as well.
pub fn solids(model: &Model) -> Vec<Solid> {
    let every = |i: usize, p: &Part| std::iter::repeat_n(i, p.copies().len() * if p.mirror { 2 } else { 1 });
    let from: Vec<(usize, Part)> = model.parts.iter().enumerate().flat_map(|(i, p)| every(i, p)).zip(model.all_parts()).collect();
    let mut out = Vec::new();
    for name in std::iter::once("").chain(model.limbs.iter().map(|l| l.name.as_str())) {
        let here = |p: &Part| p.limb == name || name.is_empty() && !model.limbs.iter().any(|l| l.name == p.limb);
        let mut add = |index: usize, hole: bool, net: Net| {
            let (low, high) = net.bounds();
            out.push(Solid { index, limb: name.into(), hole, net, low, high });
        };
        let mine = from.iter().filter(|f| here(&f.1));
        mine.clone().filter(|f| !f.1.carve).zip(nets(model, name)).for_each(|(f, (_, net))| add(f.0, false, net));
        mine.filter(|f| f.1.carve).for_each(|f| add(f.0, true, stand(&f.1)));
    }
    out
}
/// A net that was made before, or made now. While one piece of a model is being changed, all the
/// others stay as they were.
fn kept(mark: u64, make: impl FnOnce() -> Net) -> Net {
    /// How many are remembered.
    const MANY: usize = 4000;
    thread_local!(static KEPT: std::cell::RefCell<std::collections::HashMap<u64, Net>> = std::cell::RefCell::default());
    if let Some(n) = KEPT.with_borrow(|k| k.get(&mark).cloned()) {
        return n;
    }
    let net = make();
    KEPT.with_borrow_mut(|k| {
        if k.len() > MANY {
            k.clear();
        }
        k.insert(mark, net.clone());
    });
    net
}
/// The pieces of one limb, holes too.
fn parts_of(model: &Model, name: &str) -> Vec<Part> {
    model.all_parts().into_iter().filter(|p| p.limb == name || (name.is_empty() && !model.limbs.iter().any(|l| l.name == p.limb))).collect()
}

/// How far a place is from a piece, in metres; for clay. Below zero inside.
fn felt(p: &Part) -> impl Fn(Vec3) -> f32 + Send + Sync + use<> {
    let (p, turn) = (p.clone(), spin(p.turn).inverse());
    let (size, half) = (p.size.max(Vec3::splat(1e-3)), p.size.max(Vec3::splat(1e-3)) * 0.5);
    let wide = Vec2::new(half.x, half.z);
    // Lines of what is spun go up one side and down the other, so that they enclose something.
    let flat: Vec<Vec2> = match p.form {
        Form::Rod | Form::Cone | Form::Spun => {
            let up: Vec<Vec2> = if p.form == Form::Spun { line(&p).iter().map(|v| v.truncate()).collect() } else { vec![Vec2::new(0.5, -0.5), Vec2::new(if p.form == Form::Cone { 0.0 } else { 0.5 * p.taper }, 0.5)] };
            let to = |v: Vec2| v * Vec2::new(half.x.max(half.z) * 2.0, size.y);
            let mut out: Vec<Vec2> = up.iter().map(|v| to(*v)).collect();
            out.extend(up.iter().rev().map(|v| to(*v) * Vec2::new(-1.0, 1.0)));
            out
        }
        Form::Outline => line(&p).iter().map(|v| v.truncate()).collect(),
        _ => Vec::new(),
    };
    let tube = if p.form == Form::Tube { tube(&p) } else { Vec::new() };
    let round = rounding(&p, size.min_element());
    let shaped = p.is_shaped() || p.form == Form::Tower;
    // Back to what it was before it was bent, wrung and made narrower.
    let back = move |v: Vec3, p: &Part| {
        let mut v = v;
        if p.bend.abs() > 0.5 {
            let whole = p.bend.to_radians();
            let far = size.y / whole;
            let (x, y) = ((far - v.x) * far.signum(), (v.y + half.y) * far.signum());
            let a = y.atan2(x) * far.signum();
            v = Vec3::new(far - x.hypot(y) * far.signum(), a / whole * size.y - half.y, v.z);
        }
        let t = (v.y / size.y + 0.5).clamp(0.0, 1.0);
        if p.twist != 0.0 {
            v = Quat::from_rotation_y(-(p.twist * t).to_radians()) * v;
        }
        if p.taper != 1.0 && !matches!(p.form, Form::Rod | Form::Cone | Form::Tube) {
            let k = (1.0 + (p.taper - 1.0) * t).max(0.05);
            (v.x, v.z) = (v.x / k, v.z / k);
        }
        v
    };
    let slab = move |q: Vec3, r: f32| { let q = q.abs() - half + r; q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - r };
    move |v| {
        let v = turn * (v - p.at);
        let v = if shaped { back(v, &p) } else { v };
        let d = match p.form {
            Form::Block | Form::Tower | Form::Sheet => slab(v, round),
            Form::Ball => { let (a, b) = ((v / half).length(), (v / (half * half)).length()); if b < 1e-6 { -half.min_element() } else { a * (a - 1.0) / b } }
            Form::Gem => ((v / half).abs().element_sum() - 1.0) * half.min_element() * 0.6,
            Form::Rod | Form::Cone | Form::Spun => {
                let out = Vec2::new(v.x, v.z) / wide * wide.max_element();
                net::beside(&flat, Vec2::new(out.length(), v.y)) * (wide.min_element() / wide.max_element())
            }
            Form::Ring => { let thick = (size.y * 0.5).min(half.x * 0.48); Vec2::new(Vec2::new(v.x, v.z / size.z * size.x).length() - (half.x - thick), v.y).length() - thick }
            Form::Wedge => slab(v, 0.0).max((v.y * size.z + v.z * size.y) / size.y.hypot(size.z)),
            Form::Outline => { let q = Vec2::new(net::beside(&flat, v.truncate()), v.z.abs() - half.z) + round * 0.5; q.max(Vec2::ZERO).length() + q.max_element().min(0.0) - round * 0.5 }
            Form::Tube => tube.windows(2).map(|w| { let d = w[1].0 - w[0].0; let t = ((v - w[0].0).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0); v.distance(w[0].0 + d * t) - (w[0].1 + (w[1].1 - w[0].1) * t) }).fold(f32::MAX, f32::min),
        };
        // (Wrung space is felt too long: carefully.)
        if shaped { d * 0.7 } else { d }
    }
}

/// How finely clay is felt through, against the size of the whole.
const CLAY_CELLS: f32 = 44.0;
/// A cell is at most such a share of the thinnest piece, and so much finer than usual for that.
const THIN_CELLS: f32 = 0.6;
const FINER: f32 = 2.6;

/// The same as one lump of clay, if there is any to it.
fn clay(model: &Model, name: &str) -> Option<Shape> {
    clay_of(model, parts_of(model, name), strokes(model, name))
}
fn clay_of(model: &Model, parts: Vec<Part>, strokes: Vec<Stroke>) -> Option<Shape> {
    let parts: Vec<&Part> = parts.iter().filter(|p| p.carve || is_clay(p)).collect();
    let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
    let mut clay = Clay::new(model.soft, 0.0);
    let ink = |c: Vec3| { let c = c.clamp(Vec3::ZERO, Vec3::ONE) * 255.0; Stain((c.x as u32) << 16 | (c.y as u32) << 8 | c.z as u32, 0.0) };
    for p in parts.iter().copied() {
        let stain = ink(p.color);
        let turn = spin(p.turn);
        let half = p.size * 0.5;
        let up = turn * Vec3::Y * half.y;
        let (a, b) = p.bounds();
        if !p.carve {
            low = low.min(a);
            high = high.max(b);
        }
        let wide = half.x.min(half.z);
        match p.form {
            _ if p.is_shaped() || p.carve => clay.own(felt(p), a, b, stain),
            Form::Ball | Form::Gem => clay.egg(p.at, half, turn, stain),
            Form::Rod => clay.bone(p.at - up, p.at + up, wide, wide * p.taper.max(0.05), stain),
            Form::Cone => clay.bone(p.at - up, p.at + up, wide, wide * 0.05, stain),
            Form::Block => clay.slab(p.at, half, (model.soft * 0.6).max(rounding(p, half.min_element() * 2.0)).min(half.min_element() * 0.9), turn, stain),
            _ => clay.own(felt(p), a, b, stain),
        };
        if p.carve {
            // (A hole has a clear edge, whatever it is cut into.)
            clay.cut();
        }
    }
    (low.x <= high.x).then(|| {
        // (Finer for what is thin, or it would fall into crumbs; but not without end.)
        let thin = parts.iter().filter(|p| !p.carve).map(|p| if p.form == Form::Tube { p.thick * p.taper.clamp(0.4, 1.0) } else { p.size.min_element() }).fold(f32::MAX, f32::min);
        let whole = (high - low).max_element() / (CLAY_CELLS * model.fine);
        let cell = whole.min((thin * THIN_CELLS).max(whole / FINER)).max(0.006);
        let mut fired = Shape::default();
        clay.fire(cell, &mut fired);
        for p in parts.iter().filter(|p| p.fade.is_some() && !p.carve) {
            let (far, turn, top) = (felt(p), spin(p.turn).inverse(), ink(p.fade.unwrap_or(p.color)));
            fired.paint(|v, _| (top, if far(v) < cell { ((turn * (v - p.at)).y / p.size.y.max(1e-3) + 0.5).clamp(0.0, 1.0) } else { 0.0 }));
        }
        for s in &strokes {
            fired.paint(|v, _| (ink(s.color), s.on(v)));
        }
        fired
    })
}
/// Whether all of a model's clay is one skin over its limbs.
pub fn is_skin(model: &Model) -> bool {
    model.skin && model.soft > 0.0 && !model.limbs.is_empty() && model.parts.iter().any(is_clay)
}
/// Which limbs hold each place of the skin, counted as [`Model::stand`] tells them. Away from a
/// joint it is one; at a joint it is shared, over about as far as the limb is thick there.
pub fn holders(model: &Model) -> Holders {
    /// So much further than half of its thickness a joint bends, and the least, in metres.
    const WIDE: f32 = 1.7;
    const LEAST: f32 = 0.03;
    /// How far limbs that have no clay at all are.
    const NONE: f32 = 1e6;
    let names: Vec<String> = model.stand(|_| (Quat::IDENTITY, Vec3::ZERO)).into_iter().map(|p| p.0).collect();
    let felts: Vec<Vec<_>> = names.iter().map(|n| parts_of(model, n).iter().filter(|p| is_clay(p)).map(|p| { let (a, b) = p.bounds(); (a, b, felt(p)) }).collect()).collect();
    let far = move |i: usize, v: Vec3| -> f32 {
        let all: &Vec<(Vec3, Vec3, _)> = &felts[i];
        // (Only what could be the nearest is felt for.)
        all.iter().fold(NONE, |near: f32, (a, b, felt)| if v.distance(v.clamp(*a, *b)) >= near { near } else { near.min(felt(v)) })
    };
    // What each limb touches: what it hangs from, and what hangs from it; and how wide that bends.
    let mut next = vec![Vec::new(); names.len()];
    for l in &model.limbs {
        let at = |n: &str| names.iter().position(|x| x == n);
        let (Some(a), Some(b)) = (at(&l.name), at(&l.from)) else { continue };
        let wide = ((-far(a, l.joint)).max(-far(b, l.joint)).min(0.5) * WIDE).max(LEAST);
        next[a].push((b, wide));
        next[b].push((a, wide));
    }
    let many = names.len();
    Arc::new(move |v| {
        let away: Vec<f32> = (0..many).map(|i| far(i, v)).collect();
        let own = (0..many).min_by(|a, b| away[*a].total_cmp(&away[*b])).unwrap_or(0);
        let mut held: Vec<(u16, f32)> = vec![(own as u16, 1.0)];
        held.extend(next[own].iter().filter_map(|(i, wide)| { let k = 1.0 - (away[*i] - away[own]) / wide; (k > 0.0).then_some((*i as u16, k * k * (3.0 - 2.0 * k))) }));
        held.sort_by(|a, b| b.1.total_cmp(&a.1));
        let mut out = [(0, 0.0); 4];
        let whole: f32 = held.iter().take(4).map(|h| h.1).sum();
        out.iter_mut().zip(held).for_each(|(o, h)| *o = (h.0, h.1 / whole));
        out
    })
}
/// The skin of a model, to be put with its bones.
pub fn skin(model: &Model) -> Sculpt {
    let mut out = Sculpt::new();
    if let Some(mesh) = clay_of(model, model.all_parts(), all_strokes(model)).and_then(|c| c.lit.mesh()) {
        let mut clay = model.parts.iter().filter(|p| is_clay(p));
        out.plain();
        if let Some(first) = clay.next() && clay.all(|p| p.surface == first.surface && p.metal == first.metal) {
            stuff(&mut out, first);
        }
        out.skin(mesh, Transform::IDENTITY);
        out.over(holders(model));
    }
    out
}
/// What shines is put on as it is.
fn is_clay(p: &Part) -> bool {
    p.glow <= 0.0 && !p.carve && !p.hard && p.form != Form::Sheet
}
/// Neither clay nor a hole.
fn is_set_on(p: &Part) -> bool {
    !is_clay(p) && !p.carve
}

/// One limb of a model; the body has no name.
pub fn limb(model: &Model, name: &str) -> Sculpt {
    let mut out = Sculpt::new();
    if model.soft <= 0.0 {
        for (p, net) in nets(model, name) {
            stuff(&mut out, &p);
            lay(&mut out, &net);
        }
        return out;
    }
    let parts = parts_of(model, name);
    for (p, net) in nets_of(model, name, is_set_on) {
        stuff(&mut out, &p);
        lay(&mut out, &net);
    }
    if is_skin(model) {
        return out;
    }
    if let Some(mesh) = clay(model, name).and_then(|c| c.lit.mesh()) {
        // One lump is made of one thing: what most of it is, if they agree.
        out.plain();
        if let Some(first) = parts.iter().find(|p| is_clay(p)) && parts.iter().filter(|p| is_clay(p)).all(|p| p.surface == first.surface && p.metal == first.metal) {
            stuff(&mut out, first);
        }
        out.skin(mesh, Transform::IDENTITY);
    }
    out
}

/// All of a model as it stands at a moment, as nets: for pictures that are made without a screen.
pub fn posed(model: &Model, pose: &[(String, Quat, Vec3)]) -> Vec<(Part, Net)> {
    let skin = is_skin(model).then(|| {
        let whole = clay_of(model, model.all_parts(), all_strokes(model))?;
        let holders = holders(model);
        let mut net = Net::of(&whole.lit);
        net.bend(|v| {
            let held = holders(v);
            // (As the machine that draws does it: each says where it would be, by its share.)
            held.iter().filter_map(|h| pose.get(h.0 as usize).map(|(_, turn, at)| (Mat4::from_rotation_translation(*turn, *at), h.1))).fold(Mat4::ZERO, |sum, (m, k)| sum + m * k)
        });
        Some((model.parts.iter().find(|p| is_clay(p))?.clone(), net))
    }).flatten();
    pose.iter().flat_map(|(limb, turn, at)| {
        let nets = if model.soft <= 0.0 {
            nets(model, limb)
        } else {
            let parts = parts_of(model, limb);
            let mut out = nets_of(model, limb, is_set_on);
            if skin.is_none() && let (Some(c), Some(p)) = (clay(model, limb), parts.iter().find(|p| is_clay(p))) {
                out.push((p.clone(), Net::of(&c.lit)));
            }
            out
        };
        nets.into_iter().map(move |(p, n)| (p, n.moved(*turn, *at))).collect::<Vec<_>>()
    }).chain(skin.clone()).collect()
}

/// One picture of a sprite, its pixels a metre each, its feet at 0; `thick` in pixels.
pub fn picture(sprite: &Sprite, frame: usize, thick: f32, glow: f32) -> Sculpt {
    let mut out = Sculpt::new();
    if glow > 0.0 { out.glow(glow) } else { out.plain() };
    let (w, h) = sprite.size();
    let deep = thick.max(0.02);
    for ([x, y, wide, high], ink) in patches(sprite, frame) {
        let size = Vec3::new(wide as f32, high as f32, deep);
        let at = Vec3::new(x as f32 + size.x * 0.5 - w as f32 * 0.5, (h - y) as f32 - size.y * 0.5, 0.0);
        out.block(at, size, light(sprite.inks.get(ink).copied().unwrap_or(Vec3::ONE)));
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

/// The pixels of a tile in rows of one color: where each begins, how long it is, and its light.
/// `beside`: whether another of its kind stands to the right, left, above and below it.
pub fn tile_pixels(s: &Sprite, beside: [bool; 4]) -> Vec<(usize, usize, usize, Vec3)> {
    /// Pictures a sprite has that says itself what its edges look like.
    const ALL_EDGES: usize = 16;
    let (w, h) = s.size();
    let own = s.frames.len() >= ALL_EDGES;
    let frame = if own { beside.iter().enumerate().map(|(i, b)| (*b as usize) << i).sum() } else { 0 };
    let look = |x: usize, y: usize| -> Option<Vec3> {
        let c = light(*s.inks.get(s.ink(frame, x, y)?)?);
        // How far it is to each side that is open.
        let far = [w - 1 - x, x, y, h - 1 - y];
        let open = |i: usize, d: usize| !own && !beside[i] && far[i] == d;
        let edges = (0..4).filter(|i| open(*i, 0)).count();
        match edges {
            // Corners are a little round.
            2.. => None,
            1 => Some(c * 0.35),
            _ if open(2, 1) => Some((c * 1.6 + 0.04).min(Vec3::ONE)),
            _ if open(3, 1) => Some(c * 0.7),
            _ => Some(c),
        }
    };
    let mut out = Vec::new();
    for y in 0..h {
        let mut x = 0;
        while x < w {
            let ink = look(x, y);
            let long = (x..w).take_while(|x| look(*x, y) == ink).count();
            if let Some(c) = ink {
                out.push((x, y, long, c));
            }
            x += long;
        }
    }
    out
}

/// The sprites of a set of tiles in one picture: a row for each, with all of its edges.
pub struct Atlas {
    picture: Arc<Picture>,
    /// The row of each tile that has a sprite, and how large that is.
    rows: BTreeMap<u8, (usize, usize, usize)>,
    whole: Vec2,
}

/// How much of the light the grain of a surface lets through: drawn tiles are no brighter than
/// plain ones of the same color.
const GRAIN: f32 = 0.55;
/// So many edges a tile may have: any of its four sides.
const EDGES: usize = 16;

impl Atlas {
    /// Of all tiles of the set whose sprite there is.
    pub fn of<'a>(set: &Tiles, sprite: impl Fn(&str) -> Option<&'a Sprite>) -> Self {
        let drawn: Vec<(u8, &Sprite)> = set.tiles.iter().enumerate().filter_map(|(i, t)| Some((i as u8, sprite(&t.sprite)?))).collect();
        let wide = drawn.iter().map(|d| d.1.size().0).max().unwrap_or(1);
        let high: usize = drawn.iter().map(|d| d.1.size().1).sum();
        let mut pixels = vec![[0; 4]; wide * EDGES * high.max(1)];
        let mut rows = BTreeMap::new();
        let mut top = 0;
        for (tile, s) in drawn {
            for edge in 0..EDGES {
                for (x, y, long, ink) in tile_pixels(s, [0, 1, 2, 3].map(|i| edge >> i & 1 == 1)) {
                    let c = Color::linear_rgb(ink.x, ink.y, ink.z).to_srgba().to_u8_array();
                    let from = (top + y) * wide * EDGES + edge * wide + x;
                    pixels[from..from + long].fill(c);
                }
            }
            rows.insert(tile, (top, s.size().0, s.size().1));
            top += s.size().1;
        }
        Self { picture: Arc::new(Picture { wide: (wide * EDGES) as u32, pixels }), rows, whole: Vec2::new(wide as f32, high.max(1) as f32) }
    }
    /// The part of the picture with these neighbours.
    fn part(&self, (top, w, h): (usize, usize, usize), beside: [bool; 4]) -> Rect {
        /// A hair inside, so that nothing of the next one shows.
        const HAIR: f32 = 0.02;
        let edge: usize = beside.iter().enumerate().map(|(i, b)| (*b as usize) << i).sum();
        let size = Vec2::new(self.whole.x * EDGES as f32, self.whole.y);
        let from = Vec2::new(edge as f32 * self.whole.x, top as f32);
        Rect { min: (from + HAIR) / size, max: (from + Vec2::new(w as f32, h as f32) - HAIR) / size }
    }
}

/// A piece of a grid: only the sides one can see. `model` finds the models tiles show instead.
pub fn tiles<'a>(cells: &[([i16; 3], (u8, u8))], laid: &BTreeMap<[i16; 3], (u8, u8)>, set: &Tiles, cell: f32, model: impl Fn(&str) -> Option<&'a Model>, atlas: &Atlas) -> Sculpt {
    let mut out = Sculpt::new();
    let full = |at: [i16; 3]| laid.get(&at).and_then(|c| set.tiles.get(c.0 as usize)).is_some_and(|t| t.form == Lay::Full && t.model.is_empty() && t.glow <= 0.0 && (t.sprite.is_empty() || !t.joins));
    let sides = [IVec3::X, IVec3::NEG_X, IVec3::Y, IVec3::NEG_Y, IVec3::Z, IVec3::NEG_Z];
    // By tile, so that each has its own surface.
    let mut by: BTreeMap<u8, Vec<([i16; 3], u8)>> = BTreeMap::new();
    cells.iter().for_each(|(at, (tile, turn))| by.entry(*tile).or_default().push((*at, *turn)));
    for (tile, cells) in by {
        let Some(t) = set.tiles.get(tile as usize) else { continue };
        let tint = light(t.color);
        let own = model(&t.model);
        let drawn = atlas.rows.get(&tile).copied();
        let same = |at: IVec3| laid.get(&at.to_array().map(|v| v as i16)).and_then(|c| set.tiles.get(c.0 as usize)).is_some_and(|o| o.joins);
        let (mut p, mut n, mut colors, mut i) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        if t.glow > 0.0 { out.glow(t.glow) } else { out.of(surface(&t.surface)) };
        for (at, turn) in cells {
            let middle = (Vec3::from(at.map(f32::from)) + 0.5) * cell;
            let turned = Transform::from_translation(middle).with_rotation(Quat::from_rotation_y(turn as f32 * std::f32::consts::FRAC_PI_2));
            if let Some(m) = own {
                let was = out.at;
                out.at = was * turned * Transform::from_translation(Vec3::NEG_Y * cell * 0.5).with_scale(Vec3::splat(cell));
                posed(m, &m.pose(None, 0.0)).iter().for_each(|(p, n)| { stuff(&mut out, p); lay(&mut out, n); });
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
                        if let Some(row) = drawn {
                            // As one looks at that side.
                            let up = if side.y != 0 { IVec3::NEG_Z } else { IVec3::Y };
                            let right = up.cross(side);
                            let here = IVec3::from(at.map(i32::from));
                            let beside = [right, -right, up, -up].map(|d| !t.joins || same(here + d));
                            let (r, u) = (right.as_vec3(), up.as_vec3());
                            let corners = [(-r - u), (r - u), (r + u), (-r + u)].map(|c| middle + (s + c) * 0.5 * cell);
                            out.face(&atlas.picture, corners, atlas.part(row, beside), Vec3::splat(GRAIN * (0.97 + 0.03 * speck) * (1.0 + t.glow)));
                            continue;
                        }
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
                Lay::Ramp => form(&mut out, Form::Wedge, turned, Vec3::splat(cell), 1.0, tint * speck),
                lay => {
                    let (m, size) = lay.fills();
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

    #[test]
    fn a_skin_is_shared_at_the_joints_and_whole_between_them() {
        let m = Model::of(vec![
            Part::new(Form::Rod, [0.0, 0.5, 0.0], [0.2, 1.0, 0.2], "#ffffff"), Part::new(Form::Rod, [0.0, 1.5, 0.0], [0.2, 1.0, 0.2], "#ffffff").on("arm"),
        ]).limb("arm", "", [0.0, 1.0, 0.0]).soft(0.05).skin();
        assert!(is_skin(&m));
        let holders = holders(&m);
        let share = |y: f32, bone: u16| holders(Vec3::new(0.1, y, 0.0)).iter().filter(|h| h.0 == bone && h.1 > 0.0).map(|h| h.1).sum::<f32>();
        assert_eq!((share(0.2, 0), share(1.8, 1)), (1.0, 1.0));
        assert!((share(1.0, 0) - 0.5).abs() < 0.05, "{}", share(1.0, 0));
        // Bent at a right angle it is still one lump, with no corner left behind.
        let pose = m.stand(|l| (if l == "arm" { Quat::from_rotation_x(1.5) } else { Quat::IDENTITY }, Vec3::ZERO));
        let net = &posed(&m, &pose).pop().unwrap().1;
        let longest = net.index.iter().map(|t| { let p = t.map(|i| net.at[i as usize]); p[0].distance(p[1]).max(p[1].distance(p[2])) }).fold(0.0, f32::max);
        assert!(longest < 0.12, "no triangle is torn: {longest}");
        assert!(net.at.iter().any(|p| p.z > 0.85) && net.at.iter().all(|p| p.y < 1.3));
    }

    #[test]
    fn a_drawn_tile_has_an_edge_only_where_none_is_beside_it() {
        let s = Sprite { frames: vec![vec!["000000".into(); 6]], ..Sprite::default() };
        let inks = |beside| tile_pixels(&s, beside).into_iter().map(|p| p.3.to_array().map(f32::to_bits)).collect::<std::collections::HashSet<_>>().len();
        assert_eq!(inks([true; 4]), 1, "in the middle it is as it was drawn");
        assert!(inks([true, true, false, true]) > 1, "under the open sky it has a rim");
    }
}
