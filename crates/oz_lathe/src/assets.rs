//! What is made besides nodes, as data: models, sprites, sounds, songs and tiles. How they are
//! drawn and played is the program's business; how they move and what they measure is here.

use crate::{doc::Prop, doc::Sort, props, scene::spin, value::{Value, color}};
use glam::{Quat, Vec3};
use oz_core::rng::Rng;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What things can be made of, in the order of `oz_core::texture::Surface::ALL`.
pub const SURFACES: &[&str] = &[
    "plain", "brick", "concrete", "corroded", "sheet", "tread", "panel", "grime", "planks", "ground", "plaster", "chipped", "tiles", "fabric", "foliage", "stone", "sandstone",
    "glyphs", "asphalt", "sand", "lino", "grain", "enamel", "paper",
];

// ---- Models -----------------------------------------------------------------------------------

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
}

impl Form {
    /// All of them.
    pub const ALL: [Form; 8] = [Form::Block, Form::Ball, Form::Rod, Form::Cone, Form::Gem, Form::Ring, Form::Wedge, Form::Tower];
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
        if near > far || self.form == Form::Ring {
            return false;
        }
        let taper = if self.form == Form::Cone { 0.0 } else { self.taper };
        (0..=LOOKS).any(|i| {
            let p = a.lerp(b, near + (far - near) * i as f32 / LOOKS as f32);
            let half = 0.5 * (1.0 + (taper - 1.0) * (p.y + 0.5));
            match self.form {
                Form::Ball | Form::Gem => p.length() < 0.5,
                Form::Rod | Form::Cone => p.x.hypot(p.z) < half,
                Form::Tower => p.x.abs().max(p.z.abs()) < half,
                _ => true,
            }
        })
    }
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
}

fn plain() -> String {
    "plain".into()
}
fn one() -> f32 {
    1.0
}

impl Part {
    /// A piece as it comes.
    pub fn new(form: Form, at: [f32; 3], size: [f32; 3], paint: &str) -> Self {
        Self { form, at: at.into(), turn: Vec3::ZERO, size: size.into(), color: color(paint).unwrap_or(Vec3::ONE), surface: plain(), glow: 0.0, taper: 1.0, limb: String::new(), mirror: false }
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
    /// The same on the other side.
    pub fn other_side(&self) -> Part {
        let mut p = self.clone();
        p.at.x = -p.at.x;
        p.turn *= Vec3::new(1.0, -1.0, -1.0);
        p.limb = across(&p.limb);
        p.mirror = false;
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
}

impl Clip {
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
        let k = k * k * (3.0 - 2.0 * k);
        (spin(from.turn).slerp(spin(to.turn), k), from.shift.lerp(to.shift, k))
    }
}

/// A thing in 3D: pieces, limbs and movements.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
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
    /// Of these pieces.
    pub fn of(parts: Vec<Part>) -> Self {
        Self { parts, ..Self::default() }
    }
    /// All pieces, those on the other side too.
    pub fn all_parts(&self) -> Vec<Part> {
        self.parts.iter().flat_map(|p| std::iter::once(p.clone()).chain(p.mirror.then(|| p.other_side()))).collect()
    }
    /// With a limb.
    pub fn limb(mut self, name: &str, from: &str, joint: [f32; 3]) -> Self {
        self.limbs.push(Limb { name: name.into(), from: from.into(), joint: joint.into() });
        self
    }
    /// With a movement; its keys are (when, limb, degrees).
    pub fn clip(mut self, name: &str, seconds: f32, again: bool, keys: &[(f32, &str, [f32; 3])]) -> Self {
        let keys = keys.iter().map(|(at, limb, turn)| Key { at: *at, limb: (*limb).into(), turn: (*turn).into(), shift: Vec3::ZERO }).collect();
        self.clips.push(Clip { name: name.into(), seconds, again, keys });
        self
    }
    /// Melting together.
    pub fn soft(mut self, soft: f32) -> Self {
        self.soft = soft;
        self
    }
    /// The lowest and the highest corner of the box around it.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for p in self.all_parts() {
            let turn = spin(p.turn);
            let half = p.size * 0.5;
            // (The box around a turned box.)
            let reach = (turn * Vec3::X * half.x).abs() + (turn * Vec3::Y * half.y).abs() + (turn * Vec3::Z * half.z).abs();
            lo = lo.min(p.at - reach);
            hi = hi.max(p.at + reach);
        }
        if self.parts.is_empty() { (Vec3::splat(-0.5), Vec3::splat(0.5)) } else { (lo, hi) }
    }
    /// Whether a line from one place to another, both seen from the model, goes through any of its
    /// parts as they stand at rest.
    pub fn meets(&self, from: Vec3, to: Vec3) -> bool {
        self.all_parts().iter().any(|p| p.meets(from, to))
    }
    /// How each limb stands at a moment of a movement: its name, how it is turned and where it
    /// is, seen from the model. The body, which has no name, comes first.
    pub fn pose(&self, clip: Option<&Clip>, at: f32) -> Vec<(String, Quat, Vec3)> {
        let own = |limb: &str| clip.map_or((Quat::IDENTITY, Vec3::ZERO), |c| c.pose(limb, at));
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

// ---- Sprites ----------------------------------------------------------------------------------

/// The letters pixels are written with; a dot is nothing.
pub const INKS: &str = "0123456789abcdefghijklmnopqrstuvwxyz";

/// A movement of a sprite: its name, first and last picture, and pictures a second.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reel {
    /// Its name.
    pub name: String,
    /// The first picture.
    pub from: usize,
    /// The last one.
    pub to: usize,
    /// How many a second.
    pub fps: f32,
}

/// Pictures made of pixels.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sprite {
    /// The colors, up to 36.
    pub inks: Vec<Vec3>,
    /// Each picture is rows of [`INKS`], from the top down; all are as large as the first.
    pub frames: Vec<Vec<String>>,
    /// Its movements.
    #[serde(default)]
    pub reels: Vec<Reel>,
}

/// The colors a new sprite has.
pub const USUAL_INKS: [&str; 16] = [
    "#0c0c14", "#3a3a4c", "#8a90a0", "#f4f4f0", "#e0343c", "#ff8a2a", "#ffd23c", "#4cc85a", "#1f7a4a", "#3ac8e8", "#3a62e0", "#7a3ac8", "#ff7ac0", "#8a5230", "#e8b088", "#f8e0b0",
];

impl Default for Sprite {
    fn default() -> Self {
        Self { inks: USUAL_INKS.iter().filter_map(|c| color(c)).collect(), frames: vec![vec![".".repeat(16); 16]], reels: Vec::new() }
    }
}

impl Sprite {
    /// Made safe to use, whoever wrote it: there is at least one picture.
    pub fn sane(mut self) -> Self {
        if self.frames.is_empty() {
            self.frames = Self::default().frames;
        }
        let last = self.frames.len() - 1;
        self.reels.iter_mut().for_each(|r| (r.from, r.to) = (r.from.min(last), r.to.min(last)));
        self
    }
    /// From rows of letters, one picture after another. (For sprites written in Rust.)
    pub fn draw(frames: &[&[&str]]) -> Self {
        Self { frames: frames.iter().map(|f| f.iter().map(|r| r.to_string()).collect()).collect(), ..Self::default() }
    }
    /// With other colors.
    pub fn inks(mut self, inks: &[&str]) -> Self {
        self.inks = inks.iter().filter_map(|c| color(c)).collect();
        self
    }
    /// With a movement.
    pub fn reel(mut self, name: &str, from: usize, to: usize, fps: f32) -> Self {
        self.reels.push(Reel { name: name.into(), from, to, fps });
        self
    }
    /// How many pixels wide and high.
    pub fn size(&self) -> (usize, usize) {
        self.frames.first().map_or((1, 1), |f| (f.iter().map(|r| r.len()).max().unwrap_or(1).max(1), f.len().max(1)))
    }
    /// The number of the ink of one pixel; none where there is nothing.
    pub fn ink(&self, frame: usize, x: usize, y: usize) -> Option<usize> {
        let letter = *self.frames.get(frame)?.get(y)?.as_bytes().get(x)?;
        INKS.bytes().position(|c| c == letter).filter(|i| *i < self.inks.len())
    }
    /// Which picture is shown so many seconds into a movement.
    pub fn frame(&self, clip: &str, seconds: f32) -> usize {
        let last = self.frames.len().saturating_sub(1);
        self.reels.iter().find(|r| r.name == clip).map_or(0, |r| {
            let (from, to) = (r.from.min(last), r.to.min(last));
            from + (seconds.max(0.0) * r.fps) as usize % (to.max(from) - from + 1)
        }).min(last)
    }
}

// ---- Sounds -----------------------------------------------------------------------------------

/// What a layer of a sound is made with. The editor's sliders, the files and the manual are this list.
pub const TONE: &[Prop] = props! {
    /// What swings: a hollow square, a bright saw, a clean sine, a soft triangle, a struck bell, or noise.
    wave: Sort::Pick(&["square", "saw", "sine", "triangle", "bell", "noise"]) => "square",
    /// How high it starts, in hertz. For noise, where its color is.
    pitch: Sort::Number(20.0, 8000.0, 1.0) => 440.0,
    /// How it goes up or down, in half tones a second.
    slide: Sort::Number(-240.0, 240.0, 1.0) => 0.0,
    /// Jumps by so many half tones...
    leap: Sort::Number(-24.0, 24.0, 1.0) => 0.0,
    /// ...after so many seconds.
    leap_after: Sort::Number(0.0, 1.0, 0.01) => 0.08,
    /// When it begins, in seconds.
    after: Sort::Number(0.0, 3.0, 0.01) => 0.0,
    /// How long it takes to be loud.
    rise: Sort::Number(0.0, 2.0, 0.005) => 0.0,
    /// How long it stays loud.
    hold: Sort::Number(0.0, 3.0, 0.01) => 0.05,
    /// How long it takes to be gone.
    fade: Sort::Number(0.005, 4.0, 0.01) => 0.2,
    /// How much it trembles, in half tones.
    wobble: Sort::Number(0.0, 12.0, 0.1) => 0.0,
    /// How often a second.
    wobble_rate: Sort::Number(0.1, 40.0, 0.1) => 7.0,
    /// How rough and broken it is.
    grit: Sort::Number(0.0, 1.0, 0.05) => 0.0,
    /// How loud.
    volume: Sort::Number(0.0, 1.5, 0.05) => 0.6,
};

/// A layer of a sound: values for [`TONE`]; those not named are as usual.
pub type Tone = BTreeMap<String, Value>;

/// A short sound.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sound {
    /// What is heard together.
    pub tones: Vec<Tone>,
    /// How much the place answers, 0 to 1.
    #[serde(default)]
    pub echo: f32,
}

/// One value of a layer.
pub fn tone(t: &Tone, name: &str) -> Value {
    t.get(name).cloned().or_else(|| TONE.iter().find(|p| p.name == name).map(|p| p.usual())).unwrap_or(Value::Number(0.0))
}

/// Sounds to begin with.
pub const PRESETS: [&str; 12] = ["coin", "jump", "land", "hit", "hurt", "shoot", "boom", "step", "click", "power", "win", "lose"];

impl Sound {
    /// Of these layers: each a wave, a pitch, and more values by name.
    pub fn of(layers: &[(&str, f32, &[(&str, f32)])]) -> Self {
        let layer = |(wave, pitch, more): &(&str, f32, &[(&str, f32)])| {
            let mut t = Tone::from([("wave".into(), Value::from(*wave)), ("pitch".into(), Value::from(*pitch))]);
            t.extend(more.iter().map(|(n, v)| (n.to_string(), Value::from(*v))));
            t
        };
        Self { tones: layers.iter().map(layer).collect(), echo: 0.15 }
    }
    /// With so much of an answer from the place.
    pub fn echo(mut self, echo: f32) -> Self {
        self.echo = echo;
        self
    }
    /// How long it is.
    pub fn seconds(&self) -> f32 {
        self.tones.iter().map(|t| ["after", "rise", "hold", "fade"].iter().map(|n| tone(t, n).number()).sum::<f32>()).fold(0.05, f32::max).min(8.0)
    }
    /// One of [`PRESETS`]; another number is another of its kind.
    pub fn preset(name: &str, dice: u64) -> Self {
        let mut r = Rng::new(dice.wrapping_mul(977) + 5);
        let mut v = |a: f32, b: f32| if dice == 0 { (a + b) * 0.5 } else { r.range(a, b) };
        match name {
            "coin" => Self::of(&[("square", v(800.0, 1200.0), &[("leap", v(4.0, 8.0).round()), ("leap_after", 0.06), ("hold", 0.05), ("fade", v(0.2, 0.4)), ("volume", 0.4)]), ("bell", v(1600.0, 2400.0), &[("after", 0.06), ("fade", 0.4), ("volume", 0.3)])]),
            "jump" => Self::of(&[("triangle", v(220.0, 380.0), &[("slide", v(50.0, 100.0)), ("hold", 0.04), ("fade", v(0.12, 0.22)), ("volume", 0.8)]), ("noise", 1800.0, &[("fade", 0.06), ("hold", 0.0), ("volume", 0.12)])]),
            "land" => Self::of(&[("sine", v(90.0, 140.0), &[("slide", -60.0), ("hold", 0.0), ("fade", 0.14), ("volume", 1.0)]), ("noise", v(500.0, 900.0), &[("hold", 0.0), ("fade", 0.09), ("volume", 0.4)])]),
            "hit" => Self::of(&[("noise", v(900.0, 2200.0), &[("slide", -70.0), ("hold", 0.01), ("fade", v(0.08, 0.16)), ("volume", 0.9)]), ("square", v(120.0, 220.0), &[("slide", -90.0), ("hold", 0.0), ("fade", 0.12), ("volume", 0.5), ("grit", 0.3)])]),
            "hurt" => Self::of(&[("saw", v(260.0, 420.0), &[("slide", v(-90.0, -50.0)), ("hold", 0.06), ("fade", 0.25), ("grit", 0.3), ("wobble", 2.0), ("wobble_rate", 22.0)])]),
            "shoot" => Self::of(&[("square", v(700.0, 1300.0), &[("slide", v(-180.0, -100.0)), ("hold", 0.02), ("fade", v(0.1, 0.2)), ("volume", 0.5)]), ("noise", 3000.0, &[("slide", -120.0), ("hold", 0.0), ("fade", 0.08), ("volume", 0.5)])]),
            "boom" => Self::of(&[("noise", v(260.0, 600.0), &[("slide", -22.0), ("hold", 0.08), ("fade", v(0.7, 1.3)), ("volume", 1.3), ("grit", 0.35)]), ("sine", v(60.0, 90.0), &[("slide", -26.0), ("hold", 0.05), ("fade", 0.6), ("volume", 1.3)])]).echo(0.4),
            "step" => Self::of(&[("noise", v(500.0, 1300.0), &[("hold", 0.0), ("fade", v(0.04, 0.08)), ("volume", 0.5)]), ("sine", v(100.0, 150.0), &[("slide", -80.0), ("hold", 0.0), ("fade", 0.06), ("volume", 0.5)])]).echo(0.05),
            "click" => Self::of(&[("triangle", v(900.0, 1500.0), &[("hold", 0.0), ("fade", 0.05), ("volume", 0.5)])]).echo(0.05),
            "power" => Self::of(&[("square", v(280.0, 420.0), &[("slide", v(30.0, 60.0)), ("hold", 0.25), ("fade", 0.3), ("wobble", 1.0), ("wobble_rate", 14.0), ("volume", 0.4)]), ("bell", v(900.0, 1300.0), &[("after", 0.3), ("fade", 0.6), ("volume", 0.4)])]),
            "win" => Self::of(&[("bell", 523.0, &[("fade", 0.5), ("volume", 0.4)]), ("bell", 659.0, &[("after", 0.13), ("fade", 0.5), ("volume", 0.4)]), ("bell", 784.0, &[("after", 0.26), ("fade", 0.5), ("volume", 0.4)]), ("bell", 1047.0, &[("after", 0.39), ("hold", 0.1), ("fade", 1.1), ("volume", 0.5)])]).echo(0.35),
            "lose" => Self::of(&[("saw", 330.0, &[("hold", 0.15), ("fade", 0.2), ("volume", 0.4)]), ("saw", 262.0, &[("after", 0.25), ("hold", 0.15), ("fade", 0.2), ("volume", 0.4)]), ("saw", 196.0, &[("after", 0.5), ("hold", 0.2), ("fade", 0.9), ("slide", -5.0), ("wobble", 0.4), ("volume", 0.45)])]).echo(0.3),
            _ => Self::of(&[("square", v(200.0, 900.0), &[("slide", v(-60.0, 60.0)), ("hold", v(0.0, 0.2)), ("fade", v(0.05, 0.6))])]),
        }
    }
    /// The same, a little different everywhere.
    pub fn shaken(&self, dice: u64) -> Self {
        let mut r = Rng::new(dice);
        let mut out = self.clone();
        for t in &mut out.tones {
            for (name, by) in [("pitch", 0.25), ("slide", 0.4), ("fade", 0.35), ("hold", 0.4)] {
                let was = tone(t, name).number();
                let p = TONE.iter().find(|p| p.name == name);
                if let Some(v) = p.and_then(|p| Value::Number(was * (1.0 + r.range(-by, by))).fit(p.sort)) {
                    t.insert(name.into(), v);
                }
            }
        }
        out
    }
}

// ---- Songs ------------------------------------------------------------------------------------

/// The scales songs can be in.
pub const SCALES: [&str; 7] = ["major", "lydian", "minor", "dorian", "phrygian", "mixo", "harmonic"];
/// Who plays the tune.
pub const LEADS: [&str; 10] = ["saw", "bell", "pluck", "square", "string", "organ", "flute", "brass", "marimba", "chip"];
/// How the drums go.
pub const BEATS: [&str; 11] = ["soft", "house", "wave", "half", "factory", "trance", "break", "funk", "disco", "trap", "drums"];
/// What lies under it all.
pub const PADS: [&str; 4] = ["warm", "choir", "organ", "glass"];

/// A piece of music: a tune, chords and a way of playing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Song {
    /// Beats a minute.
    pub bpm: f32,
    /// The key, as a MIDI note: 48 is C.
    pub key: i32,
    /// One of [`SCALES`].
    pub scale: String,
    /// The step of the scale each of the eight bars stands on, 1 to 7.
    pub chords: [i32; 8],
    /// Eight bars of eighth notes: 1 to 7, a to g an octave up, `-` holds, `.` rests.
    pub tune: Vec<String>,
    /// One of [`LEADS`].
    pub lead: String,
    /// The steps the quick notes under the tune go through, 0 to 5.
    pub arp: [usize; 8],
    /// One of [`LEADS`].
    pub arp_voice: String,
    /// One of [`BEATS`].
    pub beat: String,
    /// One of [`PADS`].
    pub pad: String,
    /// How hard the bass bites, 0 to 1.
    pub grit: f32,
    /// The bass between the beats instead of on all of them.
    pub pump: bool,
    /// How late the notes between the beats come, 0 to 1.
    pub swing: f32,
}

impl Default for Song {
    fn default() -> Self {
        Self::new(112.0, 48, "minor", [1, 1, 6, 6, 3, 3, 7, 7], ["5---3-1-", "2-3-5---", "6---5-3-", "1-------", "3---5-7-", "a---7-5-", "4---2---", "7-------"], "bell", "house")
    }
}

impl Song {
    /// From its tune, chords and drums.
    pub fn new(bpm: f32, key: i32, scale: &str, chords: [i32; 8], tune: [&str; 8], lead: &str, beat: &str) -> Self {
        Self { bpm, key, scale: scale.into(), chords, tune: tune.map(String::from).to_vec(), lead: lead.into(), arp: [0, 2, 1, 2, 3, 2, 1, 2], arp_voice: "pluck".into(), beat: beat.into(), pad: "warm".into(), grit: 0.3, pump: false, swing: 0.0 }
    }
    /// Made safe to play: eight bars of eight, and only what there is.
    pub fn sane(mut self) -> Self {
        self.bpm = if self.bpm.is_finite() { self.bpm.clamp(40.0, 220.0) } else { 110.0 };
        self.key = self.key.clamp(24, 72);
        self.tune.resize(8, "........".into());
        for bar in &mut self.tune {
            let ok: String = bar.chars().map(|c| if matches!(c, '1'..='7' | 'a'..='g' | '-' | '.') { c } else { '.' }).take(8).collect();
            *bar = format!("{ok:.<8}");
        }
        self.chords.iter_mut().for_each(|c| *c = (*c).clamp(1, 7));
        self.arp.iter_mut().for_each(|a| *a = (*a).min(5));
        (self.grit, self.swing) = (self.grit.clamp(0.0, 1.0), self.swing.clamp(0.0, 1.0));
        self
    }
    /// A new one nobody has heard: chords that go well together and a tune that ends at home.
    pub fn dream(dice: u64) -> Self {
        let mut r = Rng::new(dice.wrapping_mul(7919) + 3);
        let mut of = |n: usize| r.below(n);
        let roads = [[1, 1, 6, 6, 4, 4, 5, 5], [1, 5, 6, 4, 1, 5, 4, 5], [6, 6, 4, 4, 1, 1, 5, 5], [1, 1, 3, 3, 4, 4, 5, 5], [1, 1, 7, 7, 6, 6, 7, 7], [1, 4, 1, 5, 6, 4, 2, 5]];
        let chords = roads[of(roads.len())];
        let rhythms = ["x---x-x-", "x-x-x---", "x--x--x-", "x---x---", "x-xxx-x-", "x-------", ".-x-x-x-"];
        let (a, b) = (rhythms[of(rhythms.len())], rhythms[of(rhythms.len())]);
        let notes = b"1234567abcdefg";
        let mut at = of(5) as i32 + 2;
        let tune = (0..8).map(|bar| {
            (if bar % 4 == 3 { "x---x---" } else if bar % 2 == 0 { a } else { b }).bytes().enumerate().map(|(i, c)| {
                if c != b'x' {
                    return c as char;
                }
                // On the beat a note of the chord, in between a step to the side.
                at += of(5) as i32 - 2;
                if i == 0 {
                    let root = chords[bar] - 1;
                    at = [root, root + 2, root + 4, root + 7][of(4)];
                }
                if bar == 7 && i == 4 {
                    at = 0;
                }
                at = at.clamp(0, 11);
                notes[at as usize] as char
            }).collect::<String>()
        }).collect::<Vec<_>>();
        let rows: Vec<&str> = tune.iter().map(String::as_str).collect();
        let mut out = Self::new(84.0 + of(60) as f32, 43 + of(10) as i32, SCALES[of(7)], chords, rows.try_into().unwrap_or(["........"; 8]), LEADS[of(10)], BEATS[of(11)]);
        out.arp_voice = LEADS[of(10)].into();
        out.pad = PADS[of(4)].into();
        out.arp = std::array::from_fn(|_| of(5));
        out.pump = of(2) == 0;
        out.grit = of(8) as f32 / 10.0;
        out
    }
}

// ---- Tiles ------------------------------------------------------------------------------------

/// What fills a cell.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tile {
    /// Its name; scripts ask for it.
    pub name: String,
    /// Its form.
    pub form: Lay,
    /// Its color, as on the screen.
    pub color: Vec3,
    /// What it is made of; one of [`SURFACES`].
    #[serde(default = "plain")]
    pub surface: String,
    /// How brightly it shines by itself.
    #[serde(default)]
    pub glow: f32,
    /// A model shown instead, one cell large.
    #[serde(default)]
    pub model: String,
    /// Whether one bumps into it.
    pub solid: bool,
}

/// The forms of tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lay {
    /// The whole cell.
    Full,
    /// Its lower half.
    Half,
    /// A thin plate at the bottom.
    Plate,
    /// Rises from one side to the other.
    Ramp,
    /// A post in the middle.
    Post,
    /// A thin wall in the middle.
    Fence,
}

impl Lay {
    /// All of them.
    pub const ALL: [Lay; 6] = [Lay::Full, Lay::Half, Lay::Plate, Lay::Ramp, Lay::Post, Lay::Fence];
    /// The middle and the size of what it fills, in cells.
    pub fn fills(self) -> (Vec3, Vec3) {
        match self {
            Lay::Full | Lay::Ramp => (Vec3::ZERO, Vec3::ONE),
            Lay::Half => (Vec3::new(0.0, -0.25, 0.0), Vec3::new(1.0, 0.5, 1.0)),
            Lay::Plate => (Vec3::new(0.0, -0.45, 0.0), Vec3::new(1.0, 0.1, 1.0)),
            Lay::Post => (Vec3::ZERO, Vec3::new(0.3, 1.0, 0.3)),
            Lay::Fence => (Vec3::ZERO, Vec3::new(1.0, 1.0, 0.16)),
        }
    }
}

/// What a grid is laid with.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tiles {
    /// Cells know their tiles by number, so new ones go to the end.
    pub tiles: Vec<Tile>,
}

impl Tile {
    /// One of this form and color.
    pub fn new(name: &str, form: Lay, paint: &str, surface: &str) -> Self {
        Self { name: name.into(), form, color: color(paint).unwrap_or(Vec3::ONE), surface: surface.into(), glow: 0.0, model: String::new(), solid: true }
    }
    /// Shining so much.
    pub fn lit(mut self, glow: f32) -> Self {
        self.glow = glow;
        self
    }
    /// Nobody bumps into it.
    pub fn air(mut self) -> Self {
        self.solid = false;
        self
    }
}

/// The set every project has.
impl Default for Tiles {
    fn default() -> Self {
        Self { tiles: vec![
            Tile::new("grass", Lay::Full, "#5a9a44", "ground"), Tile::new("earth", Lay::Full, "#7a5a40", "ground"), Tile::new("stone", Lay::Full, "#8a8e98", "stone"), Tile::new("brick", Lay::Full, "#a85a44", "brick"),
            Tile::new("wood", Lay::Full, "#a87a4a", "planks"), Tile::new("metal", Lay::Full, "#7a8494", "panel"), Tile::new("sand", Lay::Full, "#d8bc84", "sand"), Tile::new("snow", Lay::Full, "#e8f0fa", "plaster"),
            Tile::new("step", Lay::Half, "#8a8e98", "stone"), Tile::new("ramp", Lay::Ramp, "#8a8e98", "stone"), Tile::new("plank", Lay::Plate, "#a87a4a", "planks"), Tile::new("post", Lay::Post, "#7a5a40", "grain"),
            Tile::new("fence", Lay::Fence, "#7a5a40", "planks"), Tile::new("light", Lay::Full, "#ffd890", "plain").lit(2.5), Tile::new("lava", Lay::Full, "#ff5a1a", "plain").lit(2.2).air(), Tile::new("water", Lay::Full, "#3a7ac8", "enamel").air(),
        ] }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn surfaces_are_those_of_the_core() {
        assert_eq!(SURFACES.len(), oz_core::texture::Surface::ALL.len());
        for (name, s) in SURFACES.iter().zip(oz_core::texture::Surface::ALL) {
            assert_eq!(*name, format!("{s:?}").to_lowercase());
        }
    }

    #[test]
    fn a_movement_goes_from_key_to_key_and_round() {
        let c = Clip { name: "n".into(), seconds: 2.0, again: true, keys: vec![Key { at: 0.0, limb: "a".into(), turn: Vec3::ZERO, shift: Vec3::ZERO }, Key { at: 1.0, limb: "a".into(), turn: Vec3::new(90.0, 0.0, 0.0), shift: Vec3::Y }] };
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
    fn songs_that_are_dreamt_can_be_played() {
        for dice in 0..50 {
            let s = Song::dream(dice);
            assert_eq!(s.clone().sane(), s, "{dice}");
        }
        for (i, p) in PRESETS.iter().enumerate() {
            assert!(Sound::preset(p, i as u64).tones.iter().flatten().all(|(n, v)| TONE.iter().any(|p| p.name == n && v.clone().fit(p.sort).is_some())), "{p}");
        }
    }

    #[test]
    fn whatever_a_file_says_of_models_and_sprites_can_be_shown() {
        let mut m = Model::of(vec![]).limb("a", "c", [0.0; 3]).limb("b", "a", [0.0; 3]).limb("c", "b", [0.0; 3]).clip("back", -2.0, false, &[(0.5, "a", [0.0; 3])]);
        m.clips[0].pose("a", 1.0);
        m = m.sane();
        assert_eq!(m.pose(m.clips.first(), 1.0).len(), 4, "the body and all three limbs");
        assert!(m.clips[0].seconds > 0.0);
        let s = Sprite { frames: Vec::new(), ..Sprite::default() }.reel("far", usize::MAX, 0, 8.0);
        assert_eq!(s.frame("far", 9.0), 0);
        assert_eq!(s.sane().frames.len(), 1);
    }
}
