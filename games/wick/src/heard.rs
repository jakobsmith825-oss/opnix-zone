//! What WICK sounds like. Every sound is a recipe: struck tones and moving noise.

use crate::{delve::Fx, round::Round};
use oz_arcade::{
    controls::Shakes,
    game::Noise,
    prelude::*,
    song::{Beat, Lead, MINOR, PLAIN, Pad, Song},
};
use std::f32::consts::TAU;

/// Name: seconds, how much of the place comes back with it, for how long, and what it is made of.
macro_rules! sounds {
    ($($name:ident: $seconds:expr, $wet:expr, $tail:expr, $make:expr;)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[repr(usize)]
        #[derive(Clone, Copy)]
        pub enum S { $($name),* }
        pub static SOUNDS: &[Noise] = &[$(Noise { seconds: $seconds, make: $make, wet: $wet, tail: $tail }),*];
    };
}

sounds! {
    STEP: 0.16, 0.5, 1.2, |m| { m.sweep(0.0, |t| 0.45 * (-t * 48.0).exp(), |_| 700.0, 0.8); m.strike(0.0, 0.35, &[(82.0, 0.8, 38.0)]); };
    KINDLE: 1.6, 0.6, 2.0, |m| { m.sweep(0.0, |t| 0.9 * (t * 14.0).min(1.0) * (-t * 2.6).exp(), |t| 300.0 + 1500.0 * (-t * 3.0).exp(), 0.8); m.bell(0.12, semis(-17.0), 0.22, 2.4); m.bell(0.24, semis(-10.0), 0.16, 2.4); };
    REFILL: 0.7, 0.4, 1.2, |m| { m.sweep(0.0, |t| 0.5 * (t * 20.0).min(1.0) * (-t * 6.0).exp(), |t| 500.0 + t * 900.0, 0.8); m.bell(0.05, semis(-10.0), 0.12, 5.0); };
    FLASK: 0.6, 0.4, 1.0, |m| { m.strike(0.0, 0.3, &[(1870.0, 0.5, 22.0), (2790.0, 0.3, 30.0)]); m.sweep(0.12, |t| 0.3 * (-t * 8.0).exp(), |t| 420.0 + 160.0 * (t * 60.0).sin(), 0.5); };
    HOOD: 0.18, 0.4, 0.8, |m| m.strike(0.0, 0.4, &[(640.0, 0.5, 34.0), (1510.0, 0.3, 44.0), (210.0, 0.5, 40.0)]);
    LOW: 0.9, 0.4, 1.2, |m| for i in 0..4 { m.sweep(i as f32 * 0.17, |t| 0.45 * (-t * 26.0).exp(), |_| 900.0 + i as f32 * 250.0, 0.6); };
    OUT: 1.6, 0.7, 2.4, |m| { m.sweep(0.0, |t| 0.6 * (-t * 5.0).exp(), |t| 2600.0 * (-t * 5.0).exp() + 120.0, 0.7); m.strike(0.1, 0.7, &[(49.0, 0.9, 2.4), (52.0, 0.6, 2.6)]); };
    GATE: 5.0, 0.6, 2.5, |m| {
        // A chain, link by link, and the weight on it.
        for i in 0..24 { m.strike(i as f32 * 0.19, 0.28, &[(310.0 + (i * 71 % 90) as f32, 0.6, 26.0), (1240.0, 0.25, 40.0), (74.0, 0.8, 14.0)]); }
        m.sweep(0.0, |t| 0.35 * (t * 3.0).min(1.0) * (5.0 - t).clamp(0.0, 1.0), |t| 160.0 + 40.0 * (t * 9.0).sin(), 0.7);
    };
    LOST: 3.0, 0.8, 2.5, |m| { m.strike(0.0, 0.9, &[(41.0, 1.0, 1.3), (43.5, 0.8, 1.4), (61.0, 0.4, 2.0)]); m.sweep(0.0, |t| 0.5 * (t * 2.0).min(1.0) * (-t * 1.5).exp(), |t| 1400.0 * (-t).exp() + 80.0, 0.6); };
    FREE: 2.6, 0.8, 3.0, |m| for (i, n) in [-17.0, -10.0, -5.0, -1.0, 2.0].into_iter().enumerate() { m.bell(i as f32 * 0.22, semis(n), 0.2, 1.6); };
    DRIP: 0.3, 0.9, 2.2, |m| m.each(0.0, |t, _| (TAU * (900.0 * t + 1500.0 * t * t)).sin() * 0.35 * (-t * 28.0).exp());
    MOVE: 0.08, 0.3, 0.5, |m| m.strike(0.0, 0.2, &[(520.0, 0.7, 60.0), (1210.0, 0.2, 70.0)]);
    ACCEPT: 0.5, 0.5, 1.2, |m| { m.bell(0.0, semis(-17.0), 0.2, 9.0); m.bell(0.05, semis(-10.0), 0.16, 9.0); };
    BACK: 0.3, 0.4, 0.8, |m| m.bell(0.0, semis(-22.0), 0.2, 14.0);
    DENY: 0.25, 0.3, 0.6, |m| m.strike(0.0, 0.4, &[(104.0, 0.8, 18.0), (111.0, 0.7, 18.0)]);
}

/// Air far below ground, fire, and the blood in one's ears.
const AIR: usize = 0;
const FIRE: usize = 1;
const HEART: usize = 2;
pub static HUMS: &[Noise] = &[
    Noise { seconds: 8.0, make: |m| { m.sweep(0.0, |t| 0.5 + 0.2 * (t * TAU / 8.0).sin(), |t| 170.0 + 50.0 * (t * TAU / 4.0).sin(), 0.7); m.each(0.0, |t, _| (TAU * 55.0 * t).sin() * 0.05 * (0.6 + 0.4 * (t * TAU / 8.0).sin())); }, wet: 0.0, tail: 0.0 },
    Noise { seconds: 3.0, make: |m| { m.sweep(0.0, |_| 0.3, |t| 420.0 + 120.0 * (t * TAU).sin(), 0.8); for i in 0..26 { m.sweep((i * 709 % 2900) as f32 / 1000.0, |t| 0.5 * (-t * 160.0).exp(), |_| 1500.0 + (i * 397 % 2400) as f32, 0.5); } }, wet: 0.0, tail: 0.0 },
    Noise { seconds: 0.9, make: |m| for (at, k) in [(0.0, 0.9), (0.26, 0.6)] { m.strike(at, k, &[(48.0, 0.9, 16.0), (71.0, 0.4, 22.0)]); }, wet: 0.0, tail: 0.0 },
];

pub static SONGS: &[Song] = &[
    Song {
        name: "TALLOW", bpm: 60.0, key: 45, scale: MINOR, chords: [1, 1, 6, 6, 4, 4, 5, 1],
        tune: ["1---5---", "3-------", "6---5---", "3-------", "4---6---", "a-------", "7---5---", "1-------"],
        lead: Lead::Bell, arp: [0, 2, 4, 2, 0, 2, 4, 2], arp_voice: Lead::String, beat: Beat::Soft, grit: 0.0, seed: 81, pad: Pad::Choir, ..PLAIN
    },
    Song {
        name: "UNDERCROFT", bpm: 46.0, key: 40, scale: MINOR, chords: [1, 1, 6, 1, 4, 1, 5, 1],
        tune: ["1-------", "--------", "3---2---", "1-------", "........", "4-------", "2---7---", "1-------"],
        lead: Lead::Organ, arp: [0; 8], arp_voice: Lead::Bell, beat: Beat::Soft, grit: 0.0, seed: 82, pad: Pad::Choir, ..PLAIN
    },
];

/// Seconds between two drops of water, at least and at most.
const DRIPS: (f32, f32) = (3.0, 9.0);

pub fn play(r: Res<Round>, room: Res<Room>, mut speaker: ResMut<Speaker>, mut shakes: ResMut<Shakes>, mut sparks: ResMut<Sparks>, time: Res<Time>, mut drip: Local<f32>) {
    let d = &r.delve;
    speaker.quiet();
    speaker.hum(AIR, 0.5, 1.0);
    speaker.carry = 8.0;
    if !room.playing() {
        speaker.song = 0;
        return;
    }
    speaker.song = 1;
    let on_ground = |p: Vec2| Vec3::new(p.x, 1.0, p.y);
    let fire = r.place.braziers.iter().zip(&d.lit).filter(|(_, lit)| **lit).map(|(p, _)| p.distance(d.at)).fold(f32::MAX, f32::min);
    speaker.hum(FIRE, (1.0 - fire / 12.0).max(0.0).powi(2) * 0.8, 1.0);
    speaker.hum(HEART, if d.end.is_none() { d.dread } else { 0.0 }, 1.0 + d.dread * 0.5);
    *drip -= time.delta_secs();
    if *drip < 0.0 {
        *drip = sparks.rng.range(DRIPS.0, DRIPS.1);
        let off = sparks.way() * 8.0;
        speaker.at(S::DRIP as usize, on_ground(d.at) + off, 0.6, sparks.rng.range(0.8, 1.3));
    }
    for fx in &r.fx {
        let (sound, volume, rumble) = match fx {
            Fx::Step => {
                speaker.play_as(S::STEP as usize, sparks.rng.range(0.3, 0.45), sparks.rng.range(0.88, 1.12));
                continue;
            }
            Fx::Kindled(_) => (S::KINDLE, 1.0, 0.6),
            Fx::Refilled => (S::REFILL, 0.7, 0.2),
            Fx::Flask(_) => (S::FLASK, 0.7, 0.2),
            Fx::Hood(_) => (S::HOOD, 0.6, 0.1),
            Fx::Low => (S::LOW, 0.7, 0.3),
            Fx::Out => (S::OUT, 1.0, 0.8),
            Fx::NoFlame => (S::DENY, 0.8, 0.1),
            Fx::Gate => {
                shakes.0.push((0.5, 1.5));
                speaker.at(S::GATE as usize, on_ground(r.place.gate), 1.0, 1.0);
                continue;
            }
            Fx::Free => (S::FREE, 1.0, 0.3),
            Fx::Lost => (S::LOST, 1.0, 1.0),
        };
        speaker.play_as(sound as usize, volume, 1.0);
        shakes.0.push((rumble, 0.2));
    }
}
