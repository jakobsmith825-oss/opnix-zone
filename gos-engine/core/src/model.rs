//! Models, as data: pieces of simple form that are shaped, repeated, painted and cut into one
//! another, hung on limbs, and moved along a line of time.

use crate::{scene::{degrees, spin}, value::color};
use glam::{Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};

/// The simple forms models are put together from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Form {
    /// Six sides.
    Block,
    /// Round all over.
    Ball,
    /// A round bar, standing. `taper` makes its top wider or thinner.
    Rod,
    /// Comes to a point on top.
    Cone,
    /// Eight sides, pointed on top and below.
    Gem,
    /// A ring, lying.
    Ring,
    /// A block cut away along its length: a ramp, a roof.
    Wedge,
    /// A block that gets smaller to the top by `taper`.
    Tower,
    /// A line turned on a lathe: vases, wheels, domes, rockets.
    Spun,
    /// An outline cut out of a sheet: stars, wings, blades, gears.
    Outline,
    /// A tube through any places: horns, tails, vines, pipes.
    Tube,
    /// A thin sheet with a sprite on it, cut out along its pixels: paper puppets, signs, leaves.
    Sheet,
}

impl Form {
    /// All of them.
    pub const ALL: [Form; 12] = [Form::Block, Form::Ball, Form::Rod, Form::Cone, Form::Gem, Form::Ring, Form::Wedge, Form::Tower, Form::Spun, Form::Outline, Form::Tube, Form::Sheet];
    /// Whether it is made from a line of its own.
    pub fn lined(self) -> bool {
        matches!(self, Form::Spun | Form::Outline | Form::Tube)
    }
    /// Whether its edges can be rounded.
    pub fn edged(self) -> bool {
        matches!(self, Form::Block | Form::Outline)
    }
    /// The line it begins with, inside a box one metre wide. For what is spun the first number is
    /// how far from the middle, the second how high.
    pub fn line(self) -> Vec<Vec3> {
        let flat = |l: &[(f32, f32)]| l.iter().map(|p| Vec3::new(p.0, p.1, 0.0)).collect();
        match self {
            Form::Spun => flat(LATHED[0].1),
            Form::Outline => star(5, 0.45),
            Form::Tube => vec![Vec3::new(0.0, -0.5, 0.0), Vec3::new(0.0, 0.1, -0.15), Vec3::new(0.0, 0.5, 0.35)],
            _ => Vec::new(),
        }
    }
}

/// Lines to begin with at the lathe: (how far from the middle, how high), from the foot up.
pub const LATHED: &[(&str, &[(f32, f32)])] = &[
    ("vase", &[(0.0, -0.5), (0.24, -0.5), (0.26, -0.44), (0.5, -0.12), (0.40, 0.16), (0.18, 0.32), (0.2, 0.42), (0.32, 0.5)]),
    ("bowl", &[(0.0, -0.5), (0.2, -0.5), (0.42, -0.2), (0.5, 0.5), (0.44, 0.5), (0.36, -0.1), (0.0, -0.3)]),
    ("dome", &[(0.5, -0.5), (0.48, -0.1), (0.36, 0.26), (0.18, 0.45), (0.0, 0.5)]),
    ("rocket", &[(0.0, -0.5), (0.26, -0.5), (0.3, -0.42), (0.42, -0.2), (0.44, 0.0), (0.34, 0.24), (0.14, 0.44), (0.0, 0.5)]),
    ("wheel", &[(0.0, -0.3), (0.26, -0.3), (0.3, -0.42), (0.44, -0.5), (0.5, -0.3), (0.5, 0.3), (0.44, 0.5), (0.3, 0.42), (0.26, 0.3), (0.0, 0.3)]),
    ("column", &[(0.0, -0.5), (0.5, -0.5), (0.5, -0.44), (0.38, -0.4), (0.32, 0.0), (0.36, 0.38), (0.5, 0.44), (0.5, 0.5), (0.0, 0.5)]),
    ("drop", &[(0.0, -0.5), (0.3, -0.42), (0.48, -0.18), (0.4, 0.08), (0.2, 0.3), (0.0, 0.5)]),
    ("hat", &[(0.0, -0.5), (0.5, -0.5), (0.5, -0.42), (0.27, -0.36), (0.26, 0.36), (0.2, 0.48), (0.0, 0.5)]),
];

/// A star of so many points, as an outline; `deep` is where its dents are.
pub fn star(points: usize, deep: f32) -> Vec<Vec3> {
    let n = points.clamp(3, 24) * 2;
    (0..n).map(|i| {
        let (s, c) = (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
        Vec3::new(s, c, 0.0) * if i % 2 == 0 { 0.5 } else { 0.5 * deep }
    }).collect()
}
/// A gear of so many teeth, as an outline.
pub fn gear(teeth: usize) -> Vec<Vec3> {
    /// The corners of one tooth: how far around it (of 1), and how far out.
    const TOOTH: [(f32, f32); 4] = [(0.0, 0.38), (0.20, 0.5), (0.45, 0.5), (0.65, 0.38)];
    let n = teeth.clamp(4, 24);
    (0..n).flat_map(|i| TOOTH.map(|(k, r)| { let (s, c) = ((i as f32 + k) / n as f32 * std::f32::consts::TAU).sin_cos(); Vec3::new(s, c, 0.0) * r })).collect()
}
/// Outlines to begin with, and whether each is round between its corners.
pub fn outlines() -> Vec<(&'static str, Vec<Vec3>, bool)> {
    let flat = |l: &[(f32, f32)]| -> Vec<Vec3> { l.iter().map(|p| Vec3::new(p.0, p.1, 0.0)).collect() };
    vec![
        ("star", star(5, 0.45), false),
        ("gear", gear(10), false),
        ("heart", flat(&[(0.0, -0.5), (0.36, -0.12), (0.5, 0.2), (0.36, 0.48), (0.12, 0.44), (0.0, 0.26), (-0.12, 0.44), (-0.36, 0.48), (-0.5, 0.2), (-0.36, -0.12)]), true),
        ("wing", flat(&[(-0.5, 0.3), (-0.2, 0.5), (0.2, 0.42), (0.5, 0.1), (0.28, 0.12), (0.3, -0.14), (0.08, -0.06), (0.06, -0.34), (-0.14, -0.2), (-0.24, -0.5), (-0.42, -0.2)]), false),
        ("blade", flat(&[(-0.12, -0.5), (0.12, -0.5), (0.2, 0.2), (0.0, 0.5), (-0.2, 0.2)]), false),
        ("shield", flat(&[(0.0, -0.5), (0.3, -0.26), (0.44, 0.1), (0.44, 0.46), (0.0, 0.5), (-0.44, 0.46), (-0.44, 0.1), (-0.3, -0.26)]), false),
        ("leaf", flat(&[(0.0, -0.5), (0.24, -0.2), (0.26, 0.1), (0.0, 0.5), (-0.26, 0.1), (-0.24, -0.2)]), true),
        ("arrow", flat(&[(-0.14, -0.5), (0.14, -0.5), (0.14, 0.02), (0.44, 0.02), (0.0, 0.5), (-0.44, 0.02), (-0.14, 0.02)]), false),
        ("moon", flat(&[(0.1, -0.5), (-0.3, -0.36), (-0.5, 0.0), (-0.3, 0.36), (0.1, 0.5), (-0.1, 0.2), (-0.14, 0.0), (-0.1, -0.2)]), true),
        ("bolt", flat(&[(-0.1, -0.5), (0.34, 0.1), (0.06, 0.1), (0.24, 0.5), (-0.16, 0.5), (-0.34, -0.08), (-0.06, -0.08)]), false),
        ("fin", flat(&[(-0.5, -0.5), (0.5, -0.5), (0.36, 0.1), (0.5, 0.5), (0.1, 0.3), (-0.2, 0.0)]), false),
        ("arch", flat(&[(-0.5, -0.5), (0.5, -0.5), (0.5, 0.1), (0.42, 0.32), (0.24, 0.46), (0.0, 0.5), (-0.24, 0.46), (-0.42, 0.32), (-0.5, 0.1)]), false),
    ]
}

impl Part {
    /// Whether a line from one place to another goes through it. Rings are holes with an edge, and
    /// are looked through.
    pub fn meets(&self, from: Vec3, to: Vec3) -> bool {
        /// So many places along the line are asked.
        const LOOKS: usize = 14;
        let (turn, size) = (spin(self.turn).inverse(), self.size.max(Vec3::splat(1e-3)));
        // In here every form is one metre wide, with its middle at zero.
        let (a, b) = (turn * (from - self.at) / size, turn * (to - self.at) / size);
        // The piece of the line inside the box around it.
        let (mut near, mut far) = (0.0f32, 1.0f32);
        for (a, b) in a.to_array().into_iter().zip(b.to_array()) {
            let way = b - a;
            if way.abs() < 1e-6 {
                if a.abs() > 0.5 {
                    return false;
                }
                continue;
            }
            let (one, two) = ((-0.5 - a) / way, (0.5 - a) / way);
            (near, far) = (near.max(one.min(two)), far.min(one.max(two)));
        }
        if near > far || self.form == Form::Ring || self.carve {
            return false;
        }
        let thick = if self.form == Form::Tube { self.thick * 0.5 } else { 0.0 };
        let taper = if self.form == Form::Cone { 0.0 } else { self.taper };
        (0..=LOOKS).any(|i| {
            let p = a.lerp(b, near + (far - near) * i as f32 / LOOKS as f32);
            let half = 0.5 * (1.0 + (taper - 1.0) * (p.y + 0.5));
            match self.form {
                Form::Ball | Form::Gem => p.length() < 0.5,
                Form::Rod | Form::Cone => p.x.hypot(p.z) < half,
                Form::Tower => p.x.abs().max(p.z.abs()) < half,
                // (How wide it is as high as this.)
                Form::Spun => p.x.hypot(p.z) < self.line.windows(2).filter(|w| (w[0].y - p.y) * (w[1].y - p.y) <= 0.0).map(|w| { let d = w[1].y - w[0].y; w[0].x + (w[1].x - w[0].x) * if d.abs() < 1e-6 { 1.0 } else { (p.y - w[0].y) / d } }).fold(0.0, f32::max),
                Form::Outline => encloses(&self.line, p.truncate()),
                Form::Tube => self.line.windows(2).any(|w| { let (a, b, p) = (w[0] * size, w[1] * size, p * size); let d = b - a; p.distance(a + d * ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0)) < thick }),
                _ => true,
            }
        })
    }
}

/// Whether a place is inside of a flat outline.
fn encloses(line: &[Vec3], p: Vec2) -> bool {
    (0..line.len()).filter(|i| {
        let (a, b) = (line[*i], line[(i + 1) % line.len()]);
        (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x)
    }).count() % 2 == 1
}

/// One piece of a model.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Part {
    /// Its form.
    pub form: Form,
    /// Its middle, in metres.
    pub at: Vec3,
    /// Degrees around x, y, z.
    pub turn: Vec3,
    /// How large it is, from side to side.
    pub size: Vec3,
    /// Its color, as on the screen.
    pub color: Vec3,
    /// What it is made of; one of [`SURFACES`].
    #[serde(default = "plain")]
    pub surface: String,
    /// How brightly it shines by itself.
    #[serde(default)]
    pub glow: f32,
    /// Rods and towers: how wide the top is against the foot.
    #[serde(default = "one")]
    pub taper: f32,
    /// The limb it belongs to; empty is the body.
    #[serde(default)]
    pub limb: String,
    /// Stands on the other side as well. In a limb called `x_left`, that is `x_right`.
    #[serde(default)]
    pub mirror: bool,
    /// What it is called, for whoever builds with it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// The line it is made from, in a box one metre wide: of what is spun, how far from the middle
    /// and how high; an outline; or the places a tube goes through.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub line: Vec<Vec3>,
    /// That line runs softly from point to point instead of in corners.
    #[serde(default, skip_serializing_if = "off")]
    pub curved: bool,
    /// Tubes: how thick, in metres; `taper` says how thick the far end is against that.
    #[serde(default = "thin", skip_serializing_if = "is_thin")]
    pub thick: f32,
    /// Blocks and outlines: how round their edges are, 0 to 1.
    #[serde(default, skip_serializing_if = "none")]
    pub round: f32,
    /// How far its top is turned against its foot, in degrees.
    #[serde(default, skip_serializing_if = "none")]
    pub twist: f32,
    /// How far it is bent over to its right (+x) from foot to top, in degrees.
    #[serde(default, skip_serializing_if = "none")]
    pub bend: f32,
    /// How many there are of it, one after another.
    #[serde(default = "single", skip_serializing_if = "is_single")]
    pub many: u32,
    /// How far each is from the one before, in metres.
    #[serde(default, skip_serializing_if = "still")]
    pub step: Vec3,
    /// How far each is turned around `hub` from the one before, in degrees around x, y, z.
    #[serde(default, skip_serializing_if = "still")]
    pub swing: Vec3,
    /// The point those that are turned go around.
    #[serde(default, skip_serializing_if = "still")]
    pub hub: Vec3,
    /// How large each is against the one before.
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub grow: f32,
    /// It is not there itself but takes away what is inside of it from the pieces before it in the
    /// list, of the same limb: a hole. What comes after it stays: a door in a doorway.
    #[serde(default, skip_serializing_if = "off")]
    pub carve: bool,
    /// In a model of clay it stays as it is: teeth, buttons, armour.
    #[serde(default, skip_serializing_if = "off")]
    pub hard: bool,
    /// Shines like polished metal.
    #[serde(default, skip_serializing_if = "off")]
    pub metal: bool,
    /// The color at its top, if it is another than at its foot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fade: Option<Vec3>,
    /// Those with the same number are chosen together; 0 is alone.
    #[serde(default, skip_serializing_if = "alone")]
    pub group: u32,
    /// Sheets: the sprite that is on them.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sprite: String,
    /// Sheets: which of its pictures, from 0. A key of a movement may show another.
    #[serde(default, skip_serializing_if = "alone")]
    pub picture: u32,
    /// That sprite itself; [`crate::project::Project::dress`] finds it.
    #[serde(skip)]
    pub look: Option<std::sync::Arc<crate::assets::Sprite>>,
}

/// How thick paper is, in metres; and how far one layer of it lies from the next.
pub const PAPER: f32 = 0.012;
/// The most there can be of one piece.
pub const MOST_COPIES: u32 = 64;

fn plain() -> String {
    "plain".into()
}
fn one() -> f32 {
    1.0
}
fn is_one(v: &f32) -> bool {
    *v == 1.0
}
fn none(v: &f32) -> bool {
    *v == 0.0
}
fn off(v: &bool) -> bool {
    !v
}
fn still(v: &Vec3) -> bool {
    *v == Vec3::ZERO
}
fn alone(v: &u32) -> bool {
    *v == 0
}
fn single() -> u32 {
    1
}
fn is_single(v: &u32) -> bool {
    *v == 1
}
/// How thick a tube is that nothing was said about, in metres.
const THIN: f32 = 0.12;
fn thin() -> f32 {
    THIN
}
fn is_thin(v: &f32) -> bool {
    *v == THIN
}

impl Part {
    /// A piece as it comes.
    pub fn new(form: Form, at: [f32; 3], size: [f32; 3], paint: &str) -> Self {
        Self {
            form, at: at.into(), turn: Vec3::ZERO, size: size.into(), color: color(paint).unwrap_or(Vec3::ONE), surface: plain(), glow: 0.0, taper: 1.0, limb: String::new(), mirror: false,
            name: String::new(), line: form.line(), curved: matches!(form, Form::Spun | Form::Tube), thick: THIN, round: 0.0, twist: 0.0, bend: 0.0, many: 1, step: Vec3::ZERO, swing: Vec3::ZERO, hub: Vec3::ZERO,
            grow: 1.0, carve: false, hard: false, metal: false, fade: None, group: 0, sprite: String::new(), picture: 0, look: None,
        }
    }
    /// A tube through these places, in metres.
    pub fn tube(places: &[[f32; 3]], thick: f32, taper: f32, paint: &str) -> Self {
        let mut p = Self { thick, taper, line: places.iter().map(|p| (*p).into()).collect(), ..Self::new(Form::Tube, [0.0; 3], [1.0; 3], paint) };
        p.fit();
        p
    }
    /// A sheet with this sprite on it, seen from the side its model faces along: the right of the
    /// sprite is in front. So large is one of its pixels, in metres.
    pub fn sheet(name: &str, sprite: &crate::assets::Sprite, at: [f32; 3], pixel: f32) -> Self {
        let (w, h) = sprite.size();
        Self { sprite: name.into(), look: Some(std::sync::Arc::new(sprite.clone())), turn: Vec3::Y * 90.0, ..Self::new(Form::Sheet, at, [w as f32 * pixel, h as f32 * pixel, PAPER], "#ffffff") }
    }
    /// Turned on a lathe from this line, or cut out along it: in a box one metre wide.
    pub fn lined(mut self, line: &[(f32, f32)], curved: bool) -> Self {
        (self.line, self.curved) = (line.iter().map(|p| Vec3::new(p.0, p.1, 0.0)).collect(), curved);
        self
    }
    /// The line of the preset with this name, for what is spun or an outline.
    pub fn like(mut self, name: &str) -> Self {
        if self.form == Form::Spun {
            if let Some((_, l)) = LATHED.iter().find(|l| l.0 == name) {
                return self.lined(l, true);
            }
        } else if let Some((_, line, curved)) = outlines().into_iter().find(|o| o.0 == name) {
            (self.line, self.curved) = (line, curved);
        }
        self
    }
    /// Called this.
    pub fn named(mut self, name: &str) -> Self {
        self.name = name.into();
        self
    }
    /// Its edges rounded so much.
    pub fn round(mut self, round: f32) -> Self {
        self.round = round;
        self
    }
    /// Bent over by so many degrees, and wrung by so many.
    pub fn bent(mut self, bend: f32, twist: f32) -> Self {
        (self.bend, self.twist) = (bend, twist);
        self
    }
    /// So many of it, each so far from the last.
    pub fn row(mut self, many: u32, step: [f32; 3]) -> Self {
        (self.many, self.step) = (many, step.into());
        self
    }
    /// So many of it, all the way around a point: `axis` 0 to 2 is x, y or z.
    pub fn ring(mut self, many: u32, axis: usize, hub: [f32; 3]) -> Self {
        (self.many, self.hub) = (many, hub.into());
        self.swing = Vec3::ZERO;
        self.swing[axis.min(2)] = 360.0 / many.max(1) as f32;
        self
    }
    /// A hole instead of a thing.
    pub fn hole(mut self) -> Self {
        self.carve = true;
        self
    }
    /// Not of clay, in a model that is.
    pub fn hard(mut self) -> Self {
        self.hard = true;
        self
    }
    /// Of polished metal.
    pub fn metal(mut self) -> Self {
        self.metal = true;
        self
    }
    /// This color at its top.
    pub fn fade(mut self, paint: &str) -> Self {
        self.fade = color(paint);
        self
    }
    /// A tube's box is laid closely around its places again, which stay where they are.
    pub fn fit(&mut self) {
        /// No side of the box is shorter than this, or nothing could be told apart in it.
        const LEAST: f32 = 0.01;
        if self.form != Form::Tube || self.line.is_empty() {
            return;
        }
        let (lo, hi) = self.line.iter().fold((Vec3::MAX, Vec3::MIN), |b, p| (b.0.min(*p), b.1.max(*p)));
        let (mid, wide) = ((lo + hi) * 0.5, hi - lo);
        self.at += spin(self.turn) * (mid * self.size);
        let size = (wide * self.size).max(Vec3::splat(LEAST));
        self.line.iter_mut().for_each(|p| *p = (*p - mid) * self.size / size);
        self.size = size;
    }
    /// Where a place in it goes when it is made narrower, wrung and bent. In metres, seen from its
    /// middle, before it is turned.
    pub fn shaped(&self, p: Vec3) -> Vec3 {
        let tall = self.size.y.max(1e-4);
        let t = p.y / tall + 0.5;
        let mut p = p;
        if self.taper != 1.0 && !matches!(self.form, Form::Rod | Form::Tower | Form::Cone | Form::Tube) {
            let k = (1.0 + (self.taper - 1.0) * t).max(0.02);
            (p.x, p.z) = (p.x * k, p.z * k);
        }
        if self.twist != 0.0 {
            p = Quat::from_rotation_y((self.twist * t).to_radians()) * p;
        }
        if self.bend.abs() > 0.5 {
            let whole = self.bend.to_radians();
            let far = tall / whole;
            let (s, c) = (whole * t).sin_cos();
            p = Vec3::new(far - (far - p.x) * c, (far - p.x) * s - tall * 0.5, p.z);
        }
        p
    }
    /// Whether [`Part::shaped`] changes anything.
    pub fn is_shaped(&self) -> bool {
        self.twist != 0.0 || self.bend.abs() > 0.5 || self.taper != 1.0 && !matches!(self.form, Form::Rod | Form::Tower | Form::Cone | Form::Tube)
    }
    /// All there are of it on its own side.
    pub fn copies(&self) -> Vec<Part> {
        let one = Part { many: 1, step: Vec3::ZERO, swing: Vec3::ZERO, ..self.clone() };
        let turn = spin(self.turn);
        (0..self.many.clamp(1, MOST_COPIES)).map(|i| {
            if i == 0 {
                return one.clone();
            }
            let k = i as f32;
            let swung = spin(self.swing * k);
            let grown = self.grow.max(0.01).powi(i as i32);
            Part { at: self.hub + swung * (self.at - self.hub) + self.step * k, turn: degrees(swung * turn), size: self.size * grown, thick: self.thick * grown, ..one.clone() }
        }).collect()
    }
    /// Turned by these degrees.
    pub fn turned(mut self, x: f32, y: f32, z: f32) -> Self {
        self.turn = Vec3::new(x, y, z);
        self
    }
    /// Made of this.
    pub fn of(mut self, surface: &str) -> Self {
        self.surface = surface.into();
        self
    }
    /// Shining so much.
    pub fn lit(mut self, glow: f32) -> Self {
        self.glow = glow;
        self
    }
    /// Its top so wide against its foot.
    pub fn taper(mut self, taper: f32) -> Self {
        self.taper = taper;
        self
    }
    /// A piece of this limb.
    pub fn on(mut self, limb: &str) -> Self {
        self.limb = limb.into();
        self
    }
    /// On both sides.
    pub fn both(mut self) -> Self {
        self.mirror = true;
        self
    }
    /// The lowest and the highest corner of the box around it, those there are many of left out.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let turn = spin(self.turn);
        let half = self.size * 0.5;
        let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
        // (Bent, it is felt at some places on the way up.)
        let steps = if self.is_shaped() { 8 } else { 1 };
        for i in 0..=steps {
            for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let p = self.at + turn * self.shaped(Vec3::new(half.x * x, self.size.y * (i as f32 / steps as f32 - 0.5), half.z * z));
                (lo, hi) = (lo.min(p), hi.max(p));
            }
        }
        let more = if self.form == Form::Tube { self.thick * 0.5 * self.taper.max(1.0) } else { 0.0 };
        (lo - more, hi + more)
    }
    /// The same on the other side.
    pub fn other_side(&self) -> Part {
        let mut p = self.clone();
        p.at.x = -p.at.x;
        p.turn *= Vec3::new(1.0, -1.0, -1.0);
        if p.form == Form::Sheet {
            // (Paper is seen from behind there, so that what is on it looks the same way.)
            p.turn = degrees(spin(p.turn) * Quat::from_rotation_y(std::f32::consts::PI));
        }
        p.limb = across(&p.limb);
        p.mirror = false;
        // What is not the same on both of its own sides is turned over too.
        (p.bend, p.twist) = (-p.bend, -p.twist);
        if matches!(p.form, Form::Outline | Form::Tube) {
            p.line.iter_mut().for_each(|l| l.x = -l.x);
        }
        p
    }
}

/// The limb on the other side: `arm_left` for `arm_right`, and the other way round.
pub fn across(limb: &str) -> String {
    match (limb.strip_suffix("_left"), limb.strip_suffix("_right")) {
        (Some(stem), _) => format!("{stem}_right"),
        (_, Some(stem)) => format!("{stem}_left"),
        _ => limb.into(),
    }
}

/// A stroke of color over whatever is there.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stroke {
    /// The limb it was painted on; empty is the body.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub limb: String,
    /// Where the brush went, in metres.
    pub line: Vec<Vec3>,
    /// How far from there it reaches.
    pub wide: f32,
    /// How soft its edge is, 0 to 1.
    pub soft: f32,
    /// The color, as on the screen.
    pub color: Vec3,
    /// On the other side as well.
    #[serde(default, skip_serializing_if = "off")]
    pub mirror: bool,
}

impl Stroke {
    /// How much of its color is on a place, 0 to 1.
    pub fn on(&self, p: Vec3) -> f32 {
        let near = self.line.windows(2).map(|w| {
            let d = w[1] - w[0];
            p.distance_squared(w[0] + d * ((p - w[0]).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0))
        }).chain(self.line.first().map(|l| p.distance_squared(*l))).fold(f32::MAX, f32::min).sqrt();
        let k = ((self.wide - near) / (self.wide * self.soft.max(0.02))).clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    }
    /// The same on the other side.
    pub fn other_side(&self) -> Stroke {
        Stroke { limb: across(&self.limb), line: self.line.iter().map(|p| p * Vec3::new(-1.0, 1.0, 1.0)).collect(), mirror: false, ..self.clone() }
    }
}

/// Something that turns around a point, with all pieces and limbs that belong to it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Limb {
    /// Its name; those in `_left` and `_right` belong together.
    pub name: String,
    /// The limb it hangs from; empty is the body.
    #[serde(default)]
    pub from: String,
    /// The point it turns around, in metres.
    pub joint: Vec3,
}

/// How a limb stands at one moment of a movement.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Key {
    /// When, in seconds from its beginning.
    pub at: f32,
    /// Which limb; empty is all of it.
    pub limb: String,
    /// Degrees around x, y, z.
    pub turn: Vec3,
    /// Metres away from where it usually is.
    #[serde(default)]
    pub shift: Vec3,
    /// How it goes on from here to the next one.
    #[serde(default, skip_serializing_if = "Ease::is_soft")]
    pub ease: Ease,
    /// Which picture the sheets on this limb show from here on: another mouth, closed eyes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<u32>,
}

/// How a limb goes from one key to the next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ease {
    /// Starts and ends softly.
    #[default]
    Soft,
    /// At one speed, as a wheel goes round.
    Even,
    /// Slowly at first, then faster and faster: something heavy that falls, a blow.
    In,
    /// Fast at first, then slower: something that is thrown.
    Out,
    /// A little too far, and back.
    Over,
    /// Stays until the next one, and then jumps.
    Hold,
}

impl Ease {
    /// All of them.
    pub const ALL: [Ease; 6] = [Ease::Soft, Ease::Even, Ease::In, Ease::Out, Ease::Over, Ease::Hold];
    /// How far on the way it is after this share of the time.
    pub fn at(self, k: f32) -> f32 {
        /// How far too far it goes.
        const TOO_FAR: f32 = 1.7;
        match self {
            Ease::Soft => k * k * (3.0 - 2.0 * k),
            Ease::Even => k,
            Ease::In => k * k * k,
            Ease::Out => 1.0 - (1.0 - k).powi(3),
            Ease::Over => { let j = k - 1.0; 1.0 + j * j * ((TOO_FAR + 1.0) * j + TOO_FAR) }
            Ease::Hold => 0.0,
        }
    }
    fn is_soft(&self) -> bool {
        *self == Ease::Soft
    }
}

/// A moment in a movement that scripts are told of: a foot comes down, a blow lands.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cue {
    /// When, in seconds from its beginning.
    pub at: f32,
    /// What scripts are told.
    pub name: String,
}

/// A movement.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Clip {
    /// Its name.
    pub name: String,
    /// How long it takes.
    pub seconds: f32,
    /// Begins again when it is over.
    pub again: bool,
    /// How the limbs stand when; in between they are on the way.
    pub keys: Vec<Key>,
    /// Moments scripts are told of.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cues: Vec<Cue>,
}

impl Clip {
    /// The cues between two moments of a clock that runs on, which goes round if the movement does.
    pub fn passed(&self, was: f32, now: f32) -> Vec<String> {
        let long = self.seconds.max(0.01);
        let round = |t: f32| if self.again { (t / long).floor() } else { 0.0 };
        (round(was) as i32..=round(now) as i32).flat_map(|n| self.cues.iter().filter(move |c| { let at = c.at + n as f32 * long; at > was && at <= now })).map(|c| c.name.clone()).collect()
    }
    /// Which picture the sheets on a limb show at a moment, if its keys say so.
    pub fn picture(&self, limb: &str, at: f32) -> Option<u32> {
        let at = if self.again { at.rem_euclid(self.seconds.max(0.01)) } else { at };
        let said = |k: &&Key| k.limb == limb && k.picture.is_some();
        let latest = |all: &mut dyn Iterator<Item = &Key>| all.max_by(|a, b| a.at.total_cmp(&b.at)).and_then(|k| k.picture);
        // (Before the first of them the last one still holds, if it goes round.)
        latest(&mut self.keys.iter().filter(said).filter(|k| k.at <= at)).or_else(|| latest(&mut self.keys.iter().filter(said)).filter(|_| self.again))
    }
    /// How a limb is turned and shifted at a moment. Eased, so that nothing jerks.
    pub fn pose(&self, limb: &str, at: f32) -> (Quat, Vec3) {
        let at = if self.again { at.rem_euclid(self.seconds.max(0.01)) } else { at.clamp(0.0, self.seconds.max(0.0)) };
        let mut mine: Vec<&Key> = self.keys.iter().filter(|k| k.limb == limb).collect();
        mine.sort_by(|a, b| a.at.total_cmp(&b.at));
        let (Some(first), Some(last)) = (mine.first(), mine.last()) else { return (Quat::IDENTITY, Vec3::ZERO) };
        let next = mine.iter().position(|k| k.at > at);
        let (from, to, k) = match next {
            Some(0) if self.again => (*last, *first, (at + self.seconds - last.at) / (first.at + self.seconds - last.at).max(1e-4)),
            Some(0) => (*first, *first, 0.0),
            Some(i) => (mine[i - 1], mine[i], (at - mine[i - 1].at) / (mine[i].at - mine[i - 1].at).max(1e-4)),
            None if self.again => (*last, *first, (at - last.at) / (first.at + self.seconds - last.at).max(1e-4)),
            None => (*last, *last, 0.0),
        };
        let k = k.clamp(0.0, 1.0);
        let k = from.ease.at(k);
        (spin(from.turn).slerp(spin(to.turn), k), from.shift.lerp(to.shift, k))
    }
}

/// A thing in 3D: pieces, limbs and movements.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Model {
    /// What it is put together from.
    pub parts: Vec<Part>,
    /// What can move.
    #[serde(default)]
    pub limbs: Vec<Limb>,
    /// How it moves.
    #[serde(default)]
    pub clips: Vec<Clip>,
    /// Pieces melt into each other over this many metres, like clay. 0 leaves them as they are.
    #[serde(default)]
    pub soft: f32,
    /// Clay of all limbs is one skin that bends at the joints.
    #[serde(default, skip_serializing_if = "off")]
    pub skin: bool,
    /// How finely clay is worked: 1 is as usual, 2 twice as fine.
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub fine: f32,
    /// What was painted on, one stroke over another.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paint: Vec<Stroke>,
    /// A puppet of paper: worked on from the side, one flat piece in front of another.
    #[serde(default, skip_serializing_if = "off")]
    pub flat: bool,
}

impl Default for Model {
    fn default() -> Self {
        Self { parts: Vec::new(), limbs: Vec::new(), clips: Vec::new(), soft: 0.0, skin: false, fine: 1.0, paint: Vec::new(), flat: false }
    }
}

impl Model {
    /// Made safe to use, whoever wrote it: movements take some time, and limbs hang from one
    /// another without going round in a ring.
    pub fn sane(mut self) -> Self {
        /// The shortest and the longest movement, in seconds.
        const TIMES: (f32, f32) = (0.05, 600.0);
        for c in &mut self.clips {
            c.seconds = if c.seconds.is_finite() { c.seconds.clamp(TIMES.0, TIMES.1) } else { 1.0 };
        }
        self.fine = if self.fine.is_finite() { self.fine.clamp(0.5, 3.0) } else { 1.0 };
        for p in &mut self.parts {
            if p.form.lined() && p.line.len() < 2 {
                p.line = p.form.line();
            }
            p.many = p.many.clamp(1, MOST_COPIES);
        }
        self.paint.retain(|s| s.line.iter().all(|p| p.is_finite()) && s.wide > 0.0);
        for i in 0..self.limbs.len() {
            if self.hangs(&self.limbs[i].from, &self.limbs[i].name) {
                self.limbs[i].from.clear();
            }
        }
        self
    }
    /// Whether a limb is another one, or hangs from it over any number of others.
    pub fn hangs(&self, limb: &str, from: &str) -> bool {
        let mut at = limb;
        for _ in 0..=self.limbs.len() {
            if at == from && !at.is_empty() {
                return true;
            }
            let Some(l) = self.limbs.iter().find(|l| l.name == at) else { return false };
            at = &l.from;
        }
        false
    }
    /// The same with other pictures on the sheets of one limb.
    pub fn showing(&self, limb: &str, picture: u32) -> Model {
        let mut m = self.clone();
        m.parts.iter_mut().filter(|p| p.form == Form::Sheet && p.limb == limb).for_each(|p| p.picture = picture);
        m
    }
    /// Of these pieces.
    pub fn of(parts: Vec<Part>) -> Self {
        Self { parts, ..Self::default() }
    }
    /// All pieces, with those there are many of and those on the other side too; holes as well.
    pub fn all_parts(&self) -> Vec<Part> {
        self.parts.iter().flat_map(Part::copies).flat_map(|p| { let other = p.mirror.then(|| p.other_side()); std::iter::once(p).chain(other) }).collect()
    }
    /// With a limb.
    pub fn limb(mut self, name: &str, from: &str, joint: [f32; 3]) -> Self {
        self.limbs.push(Limb { name: name.into(), from: from.into(), joint: joint.into() });
        self
    }
    /// With a movement; its keys are (when, limb, degrees).
    pub fn clip(mut self, name: &str, seconds: f32, again: bool, keys: &[(f32, &str, [f32; 3])]) -> Self {
        let keys = keys.iter().map(|(at, limb, turn)| Key { at: *at, limb: (*limb).into(), turn: (*turn).into(), shift: Vec3::ZERO, ease: Ease::Soft, picture: None }).collect();
        self.clips.push(Clip { name: name.into(), seconds, again, keys, cues: Vec::new() });
        self
    }
    /// Melting together.
    pub fn soft(mut self, soft: f32) -> Self {
        self.soft = soft;
        self
    }
    /// Its clay is one skin that bends at the joints.
    pub fn skin(mut self) -> Self {
        self.skin = true;
        self
    }
    /// The lowest and the highest corner of the box around it.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for p in self.all_parts().iter().filter(|p| !p.carve) {
            let (a, b) = p.bounds();
            (lo, hi) = (lo.min(a), hi.max(b));
        }
        if lo.x > hi.x { (Vec3::splat(-0.5), Vec3::splat(0.5)) } else { (lo, hi) }
    }
    /// All of it on the ground, in the middle it turns around: pieces, joints and paint alike. What is
    /// the same on both sides, and what is flat, stays where it is from side to side.
    pub fn center(&mut self) {
        let (lo, hi) = self.bounds();
        let sided = self.flat || self.parts.iter().any(|p| p.mirror) || self.paint.iter().any(|s| s.mirror);
        let by = -Vec3::new(if sided { 0.0 } else { (lo.x + hi.x) * 0.5 }, lo.y, (lo.z + hi.z) * 0.5);
        for p in &mut self.parts {
            p.at += by;
            p.hub += by;
        }
        self.limbs.iter_mut().for_each(|l| l.joint += by);
        self.paint.iter_mut().flat_map(|s| &mut s.line).for_each(|p| *p += by);
    }
    /// Whether a line from one place to another, both seen from the model, goes through any of its
    /// parts as they stand at rest.
    pub fn meets(&self, from: Vec3, to: Vec3) -> bool {
        self.all_parts().iter().any(|p| p.meets(from, to))
    }
    /// Everything that hangs from a limb over any number of others, and the limb itself.
    pub fn hanging(&self, limb: &str) -> Vec<String> {
        self.limbs.iter().filter(|l| self.hangs(&l.name, limb)).map(|l| l.name.clone()).collect()
    }
    /// The far end of a limb: a hand of an arm, the foot of a leg. In metres, at rest.
    pub fn tip(&self, limb: &str) -> Option<Vec3> {
        let joint = self.limbs.iter().find(|l| l.name == limb)?.joint;
        // Where the next joint is, unless pieces of its own go further.
        let mut mine = self.all_parts();
        mine.retain(|p| p.limb == limb && !p.carve);
        let far = |p: &Vec3| p.distance_squared(joint);
        mine.iter().map(|p| p.at).chain(self.limbs.iter().filter(|l| l.from == limb).map(|l| l.joint)).max_by(|a, b| far(a).total_cmp(&far(b))).filter(|p| far(p) > 1e-6)
    }
    /// Bends a limb and what it hangs from so that its far end is at a place, seen from the model,
    /// or as near as it can be. `pose` is changed. Gives the limbs that were turned.
    pub fn reach(&self, pose: &mut [(String, Quat, Vec3)], limb: &str, to: Vec3) -> Vec<String> {
        self.tip(limb).map_or_else(Vec::new, |tip| self.pull(pose, limb, tip, to))
    }
    /// The same with any place of the limb, given as it is at rest: what the hand has hold of.
    pub fn pull(&self, pose: &mut [(String, Quat, Vec3)], limb: &str, tip: Vec3, to: Vec3) -> Vec<String> {
        let Some(l) = self.limbs.iter().find(|l| l.name == limb) else { return Vec::new() };
        let stands = |pose: &[(String, Quat, Vec3)], n: &str| pose.iter().find(|p| p.0 == n).map_or((Quat::IDENTITY, Vec3::ZERO), |p| (p.1, p.2));
        // An upper one belongs to it if it is there for that: an arm of a hand, a leg of a shin.
        let up = self.limbs.iter().find(|u| u.name == l.from && matches!((crate::moves::role(&u.name), crate::moves::role(&l.name)), (Some(crate::moves::Role::Arm), Some(crate::moves::Role::Hand)) | (Some(crate::moves::Role::Leg), Some(crate::moves::Role::Shin)) | (None, None)));
        let mut turned = Vec::new();
        let mut turn = |pose: &mut [(String, Quat, Vec3)], limb: &str, by: Quat, around: Vec3| {
            let all = self.hanging(limb);
            for p in pose.iter_mut().filter(|p| all.contains(&p.0)) {
                (p.1, p.2) = ((by * p.1).normalize(), around + by * (p.2 - around));
            }
            turned.push(limb.to_string());
        };
        if let Some(u) = up {
            let (q, at) = stands(pose, &u.name);
            let (root, knee) = (q * u.joint + at, q * l.joint + at);
            let (q, at) = stands(pose, limb);
            let end = q * tip + at;
            let (a, b) = (root.distance(knee), knee.distance(end));
            let far = root.distance(to).clamp((a - b).abs() + 1e-3, (a + b) * 0.999);
            // It goes on bending the way it is bent; straight, as knees and elbows do.
            let bent = (knee - root).cross(end - knee);
            let front = if crate::moves::role(limb) == Some(crate::moves::Role::Shin) { Vec3::NEG_Z } else { Vec3::Z };
            let axis = if bent.length() > a * b * 0.02 { bent.normalize() } else { (end - root).cross(front).normalize_or(Vec3::X) * -1.0 };
            let angle = |x: f32, y: f32, z: f32| ((x * x + y * y - z * z) / (2.0 * x * y).max(1e-6)).clamp(-1.0, 1.0).acos();
            // The angle at the knee first, then all of it toward the place.
            let now = angle(a, b, root.distance(end));
            turn(pose, limb, Quat::from_axis_angle(axis, now - angle(a, b, far)), knee);
            let (q, at) = stands(pose, limb);
            let end = q * tip + at;
            turn(pose, &u.name, Quat::from_rotation_arc((end - root).normalize_or(Vec3::Y), (to - root).normalize_or(Vec3::Y)), root);
        } else {
            let (q, at) = stands(pose, limb);
            let (root, end) = (q * l.joint + at, q * tip + at);
            turn(pose, limb, Quat::from_rotation_arc((end - root).normalize_or(Vec3::Y), (to - root).normalize_or(Vec3::Y)), root);
        }
        turned
    }
    /// How far a limb is turned against what it hangs from, in a pose: what a key would say.
    pub fn own_turn(&self, pose: &[(String, Quat, Vec3)], limb: &str) -> Vec3 {
        let of = |n: &str| pose.iter().find(|p| p.0 == n).map_or(Quat::IDENTITY, |p| p.1);
        let from = self.limbs.iter().find(|l| l.name == limb).map_or("", |l| l.from.as_str());
        degrees(of(from).inverse() * of(limb))
    }
    /// How each limb stands at a moment of a movement: its name, how it is turned and where it
    /// is, seen from the model. The body, which has no name, comes first.
    pub fn pose(&self, clip: Option<&Clip>, at: f32) -> Vec<(String, Quat, Vec3)> {
        self.stand(|limb| clip.map_or((Quat::IDENTITY, Vec3::ZERO), |c| c.pose(limb, at)))
    }
    /// The same, for whoever knows how each limb is turned against what it hangs from.
    pub fn stand(&self, own: impl Fn(&str) -> (Quat, Vec3)) -> Vec<(String, Quat, Vec3)> {
        let (turn, shift) = own("");
        let mut out = vec![(String::new(), turn, shift)];
        let mut left: Vec<&Limb> = self.limbs.iter().collect();
        while !left.is_empty() {
            let before = left.len();
            left.retain(|l| {
                let Some((_, base, from)) = out.iter().find(|o| o.0 == l.from).cloned() else { return true };
                let (turn, shift) = own(&l.name);
                // Around its joint, then as what it hangs from goes.
                let at = l.joint + shift - turn * l.joint;
                out.push((l.name.clone(), base * turn, from + base * at));
                false
            });
            if left.len() == before {
                break;
            }
        }
        out
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_say_which_picture_is_seen_from_then_on() {
        let key = |at: f32, picture| Key { at, limb: "head".into(), turn: Vec3::ZERO, shift: Vec3::ZERO, ease: Ease::Soft, picture };
        let c = Clip { name: "blink".into(), seconds: 2.0, again: true, keys: vec![key(0.5, Some(1)), key(0.7, Some(0)), key(1.0, None)], cues: Vec::new() };
        assert_eq!([0.6, 0.8, 1.5, 0.1].map(|t| c.picture("head", t)), [Some(1), Some(0), Some(0), Some(0)]);
        assert_eq!(c.picture("arm", 0.6), None);
    }

    #[test]
    fn a_sheet_looks_ahead_on_both_sides() {
        let s = crate::assets::Sprite::draw(&[&["01"]]);
        let p = Part::sheet("s", &s, [0.1, 0.5, 0.0], 0.1).both();
        let ahead = |p: &Part| spin(p.turn) * Vec3::X;
        assert!(ahead(&p).distance(Vec3::NEG_Z) < 1e-4, "the right of the picture is in front");
        assert!(ahead(&p.other_side()).distance(Vec3::NEG_Z) < 1e-4, "and on the other side too");
    }

    #[test]
    fn a_line_goes_through_a_crown_but_not_beside_it() {
        let tree = Model::of(vec![Part::new(Form::Cone, [0.0, 3.0, 0.0], [3.0, 2.0, 3.0], "#1f4a36"), Part::new(Form::Ring, [0.0, 0.5, 0.0], [4.0, 0.2, 4.0], "#ffffff")]);
        let meets = |a: [f32; 3], b: [f32; 3]| tree.meets(a.into(), b.into());
        assert!(meets([-5.0, 2.3, 0.0], [5.0, 2.3, 0.0]), "through the foot of the cone");
        assert!(!meets([-5.0, 3.9, 0.4], [5.0, 3.9, 0.4]), "beside its tip, where the box around it would still be");
        assert!(meets([0.0, 2.5, 0.0], [5.0, 2.5, 0.0]), "from inside");
        assert!(!meets([-5.0, 0.5, 0.0], [5.0, 0.5, 0.0]), "a ring is looked through");
        assert!(!meets([-5.0, 2.3, 0.0], [-2.0, 2.3, 0.0]), "it ends before");
    }

    #[test]
    fn a_movement_goes_from_key_to_key_and_round() {
        let c = Clip { name: "n".into(), seconds: 2.0, again: true, keys: vec![Key { at: 0.0, limb: "a".into(), turn: Vec3::ZERO, shift: Vec3::ZERO, ease: Ease::Soft, picture: None }, Key { at: 1.0, limb: "a".into(), turn: Vec3::new(90.0, 0.0, 0.0), shift: Vec3::Y, ease: Ease::Soft, picture: Some(2) }], cues: Vec::new() };
        assert!((c.pose("a", 0.5).1.y - 0.5).abs() < 1e-3);
        assert!((c.pose("a", 1.5).1.y - 0.5).abs() < 1e-3, "on the way back");
        assert!((c.pose("a", 3.0).1.y - 1.0).abs() < 1e-3, "round");
        assert_eq!(c.pose("b", 1.0).1, Vec3::ZERO);
    }

    #[test]
    fn limbs_turn_around_their_joints() {
        let m = Model::default().limb("arm", "", [1.0, 2.0, 0.0]).limb("hand", "arm", [1.0, 1.0, 0.0]).clip("up", 1.0, false, &[(0.0, "arm", [0.0, 0.0, 180.0])]);
        let pose = m.pose(Some(&m.clips[0]), 0.0);
        let (_, turn, at) = pose.iter().find(|p| p.0 == "hand").unwrap();
        assert!((*turn * Vec3::new(1.0, 1.0, 0.0) + *at).distance(Vec3::new(1.0, 3.0, 0.0)) < 1e-4, "the hand is above the shoulder now");
    }

    #[test]
    fn copies_stand_in_a_row_and_in_a_ring() {
        let p = Part::new(Form::Block, [1.0, 0.0, 0.0], [0.2; 3], "red").ring(4, 1, [0.0; 3]);
        let all = p.copies();
        assert_eq!(all.len(), 4);
        assert!(all[1].at.distance(Vec3::NEG_Z) < 1e-4 && all[2].at.distance(Vec3::NEG_X) < 1e-4, "{:?}", all[1].at);
        // Up and around at once: a winding stair. And twice as many on both sides.
        let stair = Part { step: Vec3::Y * 0.2, ..p }.both();
        let m = Model::of(vec![stair]);
        assert_eq!(m.all_parts().len(), 8);
        assert!((m.bounds().1.y - 0.7).abs() < 1e-3);
    }

    #[test]
    fn a_model_is_set_on_its_feet_in_the_middle() {
        let ring = Part::new(Form::Block, [3.0, 2.0, 5.0], [0.2; 3], "red").ring(4, 1, [2.0, 2.0, 5.0]);
        let mut m = Model::of(vec![ring]).limb("arm", "", [2.0, 2.0, 5.0]);
        let before = m.bounds();
        m.center();
        let (lo, hi) = m.bounds();
        assert!(((hi - lo) - (before.1 - before.0)).length() < 1e-4, "it keeps its form");
        assert!(lo.y.abs() < 1e-4 && (lo + hi).with_y(0.0).length() < 1e-4 && m.limbs[0].joint.with_y(0.0).length() < 1e-4, "{lo} {hi} {}", m.limbs[0].joint);
    }

    #[test]
    fn a_tube_fits_its_places_and_they_stay() {
        let mut p = Part::tube(&[[0.0, 1.0, 0.0], [0.0, 2.0, 1.0], [0.5, 2.0, 1.0]], 0.2, 1.0, "red").turned(0.0, 30.0, 0.0);
        let places = |p: &Part| -> Vec<Vec3> { p.line.iter().map(|l| p.at + spin(p.turn) * (*l * p.size)).collect() };
        p.line[2] *= 3.0;
        let was = places(&p);
        p.fit();
        assert!(places(&p).iter().zip(&was).all(|(a, b)| a.distance(*b) < 1e-4));
        assert!(p.line.iter().all(|l| l.abs().max_element() <= 0.5001));
        assert!(p.meets(was[0] - Vec3::X, was[0] + Vec3::X));
    }

    #[test]
    fn what_is_bent_goes_over_to_its_side_and_the_other_side_the_other_way() {
        let p = Part::new(Form::Block, [1.0, 0.5, 0.0], [0.1, 1.0, 0.1], "red").bent(90.0, 0.0);
        let top = p.shaped(Vec3::Y * 0.5);
        assert!(top.x > 0.5 && top.y < 0.2, "{top}");
        assert!(p.shaped(Vec3::NEG_Y * 0.5).distance(Vec3::NEG_Y * 0.5) < 1e-4, "its foot stays");
        let q = p.other_side();
        assert!((q.at.x + 1.0).abs() < 1e-6 && (q.shaped(Vec3::Y * 0.5).x + top.x).abs() < 1e-4);
        assert!(p.bounds().1.x > 1.5);
    }

    #[test]
    fn files_of_before_are_read_and_files_stay_short() {
        let old = r##"{"parts":[{"form":"Block","at":[0,0,0],"turn":[0,0,0],"size":[1,1,1],"color":[1,1,1]}]}"##;
        let m: Model = serde_json::from_str(old).unwrap();
        assert_eq!((m.parts[0].many, m.parts[0].grow, m.fine), (1, 1.0, 1.0));
        let text = serde_json::to_string(&m).unwrap();
        assert!(!text.contains("swing") && !text.contains("carve"), "{text}");
        let odd: Model = serde_json::from_str::<Model>(r##"{"parts":[{"form":"Spun","at":[0,0,0],"turn":[0,0,0],"size":[1,1,1],"color":[1,1,1],"many":4000000}],"fine":900}"##).unwrap().sane();
        assert!(odd.parts[0].line.len() > 2 && odd.parts[0].many == MOST_COPIES && odd.fine <= 3.0);
    }

    #[test]
    fn paint_is_where_the_brush_was() {
        let s = Stroke { limb: "arm_left".into(), line: vec![Vec3::X, Vec3::X * 2.0], wide: 0.2, soft: 0.5, color: Vec3::ONE, mirror: true };
        assert_eq!((s.on(Vec3::X * 1.5), s.on(Vec3::X * 2.3)), (1.0, 0.0));
        assert_eq!((s.other_side().on(Vec3::X * -1.5), s.other_side().limb.as_str()), (1.0, "arm_right"));
    }

    #[test]
    fn lines_to_begin_with_do_not_cross_themselves() {
        for (name, line, _) in outlines() {
            assert!(line.iter().all(|p| p.abs().max_element() < 0.501), "{name}");
        }
        assert!(encloses(&star(5, 0.45), Vec2::ZERO) && !encloses(&star(5, 0.45), Vec2::splat(0.45)));
    }

    #[test]
    fn a_hand_reaches_where_it_can_and_the_arm_follows() {
        let m = Model::of(vec![Part::new(Form::Ball, [0.0, 0.0, 0.0], [0.1; 3], "red").on("hand_right")]).limb("arm_right", "", [0.0, 2.0, 0.0]).limb("hand_right", "arm_right", [0.0, 1.0, 0.0]);
        let end = |pose: &[(String, Quat, Vec3)]| { let p = pose.iter().find(|p| p.0 == "hand_right").unwrap(); p.1 * m.tip("hand_right").unwrap() + p.2 };
        for to in [Vec3::new(0.6, 1.2, -0.7), Vec3::new(-0.2, 3.0, 0.4), Vec3::new(0.0, 1.0, 0.0)] {
            let mut pose = m.pose(None, 0.0);
            assert_eq!(m.reach(&mut pose, "hand_right", to), ["hand_right", "arm_right"]);
            assert!(end(&pose).distance(to) < 0.02, "{to}: {}", end(&pose));
            // As keys it is the same again.
            let keys: Vec<(f32, &str, [f32; 3])> = ["arm_right", "hand_right"].iter().map(|l| (0.0, *l, m.own_turn(&pose, l).to_array())).collect();
            let again = m.clone().clip("k", 1.0, false, &keys);
            assert!(end(&again.pose(Some(&again.clips[0]), 0.0)).distance(to) < 0.02);
        }
        let mut pose = m.pose(None, 0.0);
        m.reach(&mut pose, "hand_right", Vec3::new(9.0, 2.0, 0.0));
        assert!(end(&pose).distance(Vec3::new(2.0, 2.0, 0.0)) < 0.05, "too far: it is stretched");
    }

    #[test]
    fn every_way_from_key_to_key_begins_and_ends_right() {
        for e in Ease::ALL {
            assert!(e.at(0.0).abs() < 1e-6 && (e == Ease::Hold || (e.at(1.0) - 1.0).abs() < 1e-6), "{e:?}");
        }
        assert!(Ease::Over.at(0.7) > 1.0);
    }
}
