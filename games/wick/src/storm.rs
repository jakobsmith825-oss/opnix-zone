//! The night outside: rain on the panes, bare trees, lightning that throws the windows across the
//! floor, and thunder some time after it.

use crate::place::{Place, TILE, Window};
use oz_arcade::{easel::Surface, prelude::*};
use oz_core::rng::Rng;

pub const NIGHT: Vec3 = Vec3::new(0.50, 0.66, 1.0);
/// From how low to how high a window goes.
pub const SILL: f32 = 0.75;
pub const LINTEL: f32 = 2.85;
/// Seconds between two strokes, at least and at most, and before the first.
const PAUSE: (f32, f32) = (8.0, 19.0);
const FIRST: f32 = 3.0;
/// The second flicker of a stroke comes so many seconds after the first: never a strobe.
const AGAIN: f32 = 0.38;
/// Rain farther from the eye than this is not drawn.
const RAIN_REACH: f32 = 15.0;
const DROPS: usize = 95;
const DROPS_FALL: f32 = 11.0;

pub struct Storm {
    next: f32,
    /// Seconds since the last stroke.
    age: f32,
    thunder: Option<f32>,
    /// How near the last one was, 0..1.
    pub near: f32,
    rng: Rng,
}

impl Default for Storm {
    fn default() -> Self {
        Self { next: FIRST, age: 99.0, thunder: None, near: 0.5, rng: Rng::new(13) }
    }
}

impl Storm {
    /// True at the moment thunder arrives.
    pub fn step(&mut self, dt: f32) -> bool {
        self.age += dt;
        self.next -= dt;
        if self.next <= 0.0 {
            self.next = self.rng.range(PAUSE.0, PAUSE.1);
            (self.age, self.near) = (0.0, self.rng.range(0.3, 1.0));
            // What is near is heard sooner.
            self.thunder = Some(0.4 + (1.0 - self.near) * 3.0);
        }
        self.thunder = self.thunder.map(|left| left - dt);
        self.thunder.take_if(|left| *left <= 0.0).is_some()
    }

    /// How bright the sky is, 0..1.
    pub fn flash(&self) -> f32 {
        let fade = |since: f32| if since < 0.0 { 0.0 } else { (-since * 6.0).exp() };
        fade(self.age).max(fade(self.age - AGAIN) * 0.7) * (0.5 + 0.5 * self.near)
    }
}

fn v3(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

/// Bare trees around the house. They are only ever seen black against the sky.
pub fn trees(s: &mut Sculpt, place: &Place) {
    fn branch(s: &mut Sculpt, from: Vec3, way: Vec3, long: f32, thick: f32, rng: &mut Rng) {
        let to = from + way * long;
        s.rod(from, to, thick, thick * 0.6, Vec3::splat(0.004));
        if thick > 0.018 {
            for _ in 0..2 + rng.below(2) {
                let off = Vec3::new(rng.range(-1.0, 1.0), rng.range(-0.1, 0.7), rng.range(-1.0, 1.0));
                branch(s, to, (way + off * 0.9).normalize_or(Vec3::Y), long * rng.range(0.6, 0.85), thick * 0.55, rng);
            }
        }
    }
    let mut rng = Rng::new(21);
    s.of(Surface::Plain);
    // One before each window, a little to a side.
    for window in &place.windows {
        let side = window.out.perp() * rng.range(-2.4, 2.4);
        let at = window.at + window.out * rng.range(5.0, 8.0) + side;
        branch(s, v3(at, -0.5), Vec3::new(rng.range(-0.15, 0.15), 1.0, rng.range(-0.15, 0.15)).normalize(), 2.2, 0.16, &mut rng);
    }
}

/// The sky behind everything, rain, and the light that comes in.
pub fn draw(storm: &Storm, place: &Place, doors: &[bool], easel: &mut Easel, sparks: &mut Sparks, time: f32, bright: f32) {
    const FAR: f32 = 13.0;
    let flash = storm.flash() * bright;
    // Four walls of cloud around the house.
    let (w, d) = (place.wide as f32 * TILE, place.deep as f32 * TILE);
    let middle = Vec3::new(w * 0.5, 8.0, d * 0.5);
    let sky = Paint::Light(NIGHT * (0.012 + 2.4 * flash));
    for (at, size) in [
        (Vec3::new(0.0, 0.0, -d * 0.5 - FAR), Vec3::new(w + FAR * 4.0, 30.0, 0.1)),
        (Vec3::new(0.0, 0.0, d * 0.5 + FAR), Vec3::new(w + FAR * 4.0, 30.0, 0.1)),
        (Vec3::new(-w * 0.5 - FAR, 0.0, 0.0), Vec3::new(0.1, 30.0, d + FAR * 4.0)),
        (Vec3::new(w * 0.5 + FAR, 0.0, 0.0), Vec3::new(0.1, 30.0, d + FAR * 4.0)),
    ] {
        easel.put_light("cube", Transform::from_translation(middle + at).with_scale(size), sky);
    }
    let eye = easel.eye.translation;
    let from = Vec2::new(eye.x, eye.z);
    for (i, window) in place.windows.iter().enumerate() {
        // (Without lightning nothing comes in: it is a night without a moon.)
        if flash > 0.01 {
            easel.lamp(v3(window.at - window.out * 1.7, 1.9), NIGHT, 2600.0 * flash, 6.5);
        }
        if window.at.distance(from) < RAIN_REACH {
            rain(window, i, flash, sparks, time);
        }
    }
    // The door stands under a small roof; it rains before it.
    if place.is_last() {
        rain(&Window { at: place.exit, out: Vec2::Y }, 99, flash, sparks, time);
    }
    // Lightning comes in through the nearest window, and everything in its way throws a shadow.
    if flash > 0.02 {
        let nearest = place.windows.iter().min_by(|a, b| {
            let far = |w: &Window| w.at.distance(from) + if place.sees(from, w.at - w.out * TILE, doors) { 0.0 } else { 20.0 };
            far(a).total_cmp(&far(b))
        });
        if let Some(window) = nearest {
            easel.spot(v3(window.at + window.out * 4.0, 5.2), v3(window.at - window.out * 3.0, 0.0), NIGHT, 70_000.0 * flash, 26.0, 0.6);
        }
    }
}

fn rain(window: &Window, which: usize, flash: f32, sparks: &mut Sparks, time: f32) {
    const TALL: f32 = 4.5;
    let ink = NIGHT * (0.07 + 1.9 * flash);
    let side = window.out.perp();
    // Every drop keeps its place and falls through it again and again.
    let part = |seed: f32| (seed.sin() * 43_758.547).fract().abs();
    for i in 0..DROPS {
        let seed = (which * DROPS + i) as f32 + 1.0;
        let at = window.at + window.out * (0.1 + 3.2 * part(seed * 1.7)) + side * (part(seed * 2.3) - 0.5) * 4.4;
        let y = TALL * (1.0 - (part(seed * 3.1) + time * DROPS_FALL / TALL).fract());
        let top = v3(at, y);
        sparks.line(top, top + Vec3::new(0.09, 0.55, 0.03), ink, 0.012);
    }
    // And runs down the panes.
    if which != 99 {
        for i in 0..16 {
            let seed = (which * 31 + i) as f32 + 0.5;
            let fall = (part(seed) + time * (0.10 + 0.16 * part(seed * 5.0))).fract();
            let x = (part(seed * 7.0) - 0.5) * 1.9 + (fall * 19.0 + seed).sin() * 0.02;
            let at = v3(window.at - window.out * 0.98 + side * x, LINTEL - fall * (LINTEL - SILL));
            sparks.line(at, at + Vec3::Y * 0.16, ink * 0.8, 0.012);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lightning_is_never_a_strobe_and_thunder_follows() {
        let mut storm = Storm::default();
        let (mut strokes, mut thunder, mut was, mut rising) = (Vec::new(), 0, 0.0, false);
        for frame in 0..60 * 120 {
            thunder += storm.step(1.0 / 60.0) as usize;
            let now = storm.flash();
            if now > was + 0.05 && !rising {
                strokes.push(frame);
            }
            (rising, was) = (now > was, now);
        }
        assert!(thunder >= 6 && strokes.len() >= thunder);
        // Three flashes in one second are the most that is safe for everybody.
        assert!(strokes.windows(3).all(|w| w[2] - w[0] > 60), "{strokes:?}");
    }
}
