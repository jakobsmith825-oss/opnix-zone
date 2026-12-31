//! What WICK sounds like. Every sound is a recipe: struck tones and moving noise.

use crate::{
    house::{End, News},
    round::Round,
    scene::Scene,
    small::{Mood, loudness},
    walker::{Fall, Fx, METRES_PER_STEP},
};
use bevy::platform::collections::HashMap;
use oz_arcade::{
    controls::Shakes,
    game::Noise,
    prelude::*,
    song::{Beat, Lead, PHRYGIAN, PLAIN, Pad, Song},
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
    STEP: 0.18, 0.25, 0.5, |m| { m.sweep(0.0, |t| 0.3 * (-t * 55.0).exp(), |_| 480.0, 0.8); m.strike(0.0, 0.5, &[(96.0, 0.8, 34.0), (187.0, 0.4, 44.0)]); };
    CREAK: 0.7, 0.3, 0.7, |m| m.each(0.0, |t, _| { let hz = 210.0 + 90.0 * (t * 5.0).sin(); (((TAU * hz * t).sin() * 3.0).tanh() * (TAU * 23.0 * t).sin().max(0.0)) * 0.22 * (t * 12.0).min(1.0) * (-t * 4.0).exp() });
    THUNDER: 5.0, 0.6, 2.5, |m| { m.sweep(0.0, |t| 1.1 * (t * 12.0).min(1.0) * (-t * 0.9).exp(), |t| 420.0 * (-t * 1.4).exp() + 60.0, 0.9); m.sweep(0.35, |t| 0.9 * (-t * 1.1).exp(), |t| 130.0 + (t * 7.0).sin() * 50.0, 0.8); m.strike(0.0, 0.5, &[(37.0, 1.0, 1.1), (52.0, 0.6, 1.5)]); };
    // The small ones. A giggle that is not one, feet on boards, and what they do when they see somebody.
    GIGGLE: 1.0, 0.45, 1.0, |m| for i in 0..6 { let hz = 640.0 + (i * 137 % 260) as f32; m.each(i as f32 * 0.12, move |t, n| ((TAU * (hz * t - 900.0 * t * t)).sin() + 0.5 * (TAU * (hz * 1.51 * t - 1300.0 * t * t)).sin() + n * 0.35) * 0.3 * (t * 90.0).min(1.0) * (-t * 26.0).exp()); };
    SCUTTLE: 0.6, 0.3, 0.5, |m| for i in 0..7 { m.strike(i as f32 * 0.07 + (i % 3) as f32 * 0.012, 0.4, &[(310.0 + (i * 83 % 170) as f32, 0.5, 70.0), (128.0, 0.7, 52.0)]); };
    // Asleep on its feet: slowly in through a wet throat, and out again. While this is heard it has seen nobody.
    SNORE: 1.7, 0.35, 0.9, |m| { m.each(0.0, |t, n| { let k = (t * 2.2).min(1.0) * ((1.7 - t) * 2.5).clamp(0.0, 1.0); let flap = (TAU * (17.0 + 5.0 * t) * t).sin().max(0.0).powi(2); let cords = ((TAU * 46.0 * t).sin() * 4.0).tanh(); (cords * 0.45 + n * 0.55) * flap * 0.8 * k }); m.sweep(0.0, |t| 0.35 * (t * 2.0).min(1.0) * ((1.7 - t) * 2.0).clamp(0.0, 1.0), |t| 330.0 + 260.0 * t, 0.4); };
    GROWL: 2.0, 0.35, 1.1, |m| { m.each(0.0, |t, n| { let k = (t * 2.0).min(1.0) * (2.0 - t).clamp(0.0, 1.0); let p = TAU * (39.0 * t - 3.0 * t * t) + 0.6 * (TAU * 13.0 * t).sin(); let cords = (p.sin() * 7.0).tanh() * (0.6 + 0.4 * (TAU * 21.0 * t).sin()); (cords * (0.55 + 0.45 * (TAU * 210.0 * t).sin()) + n * 0.16) * 0.55 * k }); m.sweep(0.0, |t| 0.3 * (t * 2.0).min(1.0) * (2.0 - t).clamp(0.0, 1.0), |t| 480.0 - 150.0 * t, 0.5); };
    // Metal looks for its hole, goes in, and turns against rust, in two bites.
    KEY: 1.8, 0.35, 0.8, |m| {
        for (at, k) in [(0.36, 0.16), (0.44, 0.12), (0.53, 0.3), (0.60, 0.14)] { m.strike(at, k, &[(2350.0, 0.7, 60.0), (3710.0, 0.5, 80.0), (940.0, 0.3, 70.0)]); }
        for from in [0.85, 1.30] { m.each(from, |t, n| ((TAU * (610.0 + 240.0 * t) * t).sin() * 0.6 + n * 0.5) * (TAU * 38.0 * t).sin().max(0.0) * 0.15 * (t * 20.0).min(1.0) * (1.0 - t / 0.32).max(0.0)); m.strike(from + 0.32, 0.4, &[(410.0, 0.8, 40.0), (1290.0, 0.6, 50.0)]); }
    };
    // The lock falls, the door swings, and then somebody laughs who had forgotten how: a bright run of
    // it, breath, and another that goes up and away.
    CHEER: 4.6, 0.55, 2.4, |m| {
        let runs = [(0.75, 5, 640.0, 1.0), (1.85, 4, 720.0, 0.9), (2.75, 6, 790.0, 0.6)];
        for (from, count, hz, loud) in runs {
            for i in 0..count {
                let hz = hz * (1.12 - 0.045 * i as f32);
                m.each(from + i as f32 * 0.145, move |t, n| {
                    let p = TAU * (hz * t + 420.0 * t * t - 2600.0 * t * t * t);
                    // An open "ha": breath first, and then the voice, with a mouth around it.
                    let voice = p.sin() + 0.55 * (2.0 * p).sin() + 0.22 * (3.0 * p).sin() + 0.10 * (4.0 * p).sin();
                    (voice * (t * 45.0).min(1.0) + n * 0.7 * (-t * 60.0).exp()) * 0.2 * loud * (1.0 - t / 0.125).max(0.0).sqrt() * (t * 90.0).min(1.0)
                });
            }
        }
        for (i, n) in [-2.0, 2.0, 5.0, 10.0, 14.0].into_iter().enumerate() { m.bell(2.5 + i as f32 * 0.17, semis(n), 0.06, 2.2); }
    };
    // A child that has long stopped to hope for an answer.
    SOB: 1.6, 0.6, 1.8, |m| for (from, hz, long) in [(0.0, 520.0, 0.5), (0.55, 470.0, 0.28), (0.85, 430.0, 0.7)] { m.each(from, move |t, n| { let p = TAU * (hz * t - 50.0 * t * t) + 0.5 * (TAU * 6.5 * t).sin(); (p.sin() + 0.3 * (p * 2.0).sin() + n * 0.18) * 0.22 * (t * 14.0).min(1.0) * (1.0 - t / long).max(0.0) }); };
    UNLOCK: 1.4, 0.6, 1.6, |m| { m.strike(0.0, 0.7, &[(620.0, 0.8, 22.0), (1470.0, 0.5, 30.0), (2210.0, 0.3, 40.0)]); m.strike(0.28, 0.5, &[(180.0, 0.8, 20.0), (930.0, 0.4, 34.0)]); m.each(0.35, |t, _| ((TAU * (520.0 + 160.0 * (t * 4.0).sin()) * t).sin() * 3.0).tanh() * (TAU * 31.0 * t).sin().max(0.0) * 0.16 * (t * 8.0).min(1.0) * (1.0 - t).max(0.0)); };
    // Out of a dry throat, slowly up and down again.
    GROAN: 2.4, 0.5, 1.8, |m| { m.each(0.0, |t, n| { let k = (t * 1.6).min(1.0) * (2.4 - t).clamp(0.0, 1.0); let p = TAU * (61.0 * t + 1.6 * (t * 2.2).sin() + 0.25 * (t * 31.0).sin()); let cords = (p.sin() * 6.0).tanh() * (0.55 + 0.45 * (TAU * 24.0 * t).sin().max(0.0)); (cords * (0.6 + 0.4 * (TAU * 430.0 * t).sin()) + 0.35 * cords * (TAU * 790.0 * t).sin() + n * 0.22) * 0.34 * k }); m.sweep(0.0, |t| 0.4 * (t * 1.6).min(1.0) * (2.4 - t).clamp(0.0, 1.0), |t| 520.0 + 260.0 * (t * 1.9).sin(), 0.35); };
    // Thin and high, as if from far away, though it is not: nails, and a voice in it.
    SCREECH: 1.3, 0.7, 2.2, |m| { for (k, hz) in [(1.0, 1870.0), (0.7, 2010.0), (0.5, 2790.0)] { m.each(0.0, move |t, n| { let p = TAU * (hz * t + 150.0 * t * t - 90.0 * t * t * t) + 5.0 * (TAU * 33.0 * t).sin(); ((p.sin() * 1.8).tanh() + n * 0.25) * 0.13 * k * (t * 9.0).min(1.0) * (1.0 - t / 1.3).max(0.0) }); } m.sweep(0.0, |t| 0.25 * (t * 9.0).min(1.0) * (1.3 - t).max(0.0), |t| 3100.0 + 500.0 * (t * 70.0).sin(), 0.25); };
    // Teeth, while its head shakes.
    RATTLE: 1.0, 0.3, 0.6, |m| for i in 0..19 { m.strike(i as f32 * 0.05 + (i * 7 % 5) as f32 * 0.004, 0.22, &[(1430.0 + (i * 211 % 600) as f32, 0.6, 130.0), (420.0, 0.5, 90.0)]); };
    NOTICE: 1.6, 0.6, 1.8, |m| m.strike(0.0, 0.9, &[(55.0, 0.9, 4.0), (58.0, 0.7, 4.0), (82.0, 0.3, 6.0)]);
    OPEN: 1.2, 0.5, 1.2, |m| { m.strike(0.0, 0.4, &[(240.0, 0.7, 40.0), (900.0, 0.3, 60.0)]); m.each(0.08, |t, _| ((TAU * (290.0 + 120.0 * (t * 3.1).sin()) * t).sin() * 3.0).tanh() * (TAU * 27.0 * t).sin().max(0.0) * 0.2 * (t * 9.0).min(1.0) * (1.1 - t).max(0.0)); };
    SHUT: 0.7, 0.6, 1.4, |m| { m.strike(0.0, 0.9, &[(88.0, 0.9, 14.0), (163.0, 0.6, 20.0), (410.0, 0.3, 36.0)]); m.strike(0.06, 0.3, &[(1200.0, 0.4, 70.0)]); };
    POUND: 1.5, 0.5, 1.2, |m| for (i, at) in [0.0, 0.22, 0.4, 0.78, 0.92, 1.2].into_iter().enumerate() { m.strike(at, 0.6 + 0.06 * i as f32, &[(74.0, 0.9, 16.0), (148.0, 0.6, 24.0), (520.0, 0.2, 50.0)]); };
    SWING: 0.3, 0.2, 0.3, |m| m.sweep(0.0, |t| 0.6 * (t * 30.0).min(1.0) * (-t * 12.0).exp(), |t| 500.0 + 2400.0 * (-t * 9.0).exp(), 0.6);
    HIT: 0.9, 0.4, 1.0, |m| { m.strike(0.0, 0.9, &[(92.0, 1.0, 14.0), (210.0, 0.5, 26.0)]); m.sweep(0.0, |t| 0.7 * (-t * 22.0).exp(), |_| 900.0, 0.8); m.each(0.04, |t, n| { let hz = 760.0 - 380.0 * t; (((TAU * hz * t).sin() + (TAU * hz * 1.07 * t).sin() + n * 0.7) * 1.5).tanh() * 0.4 * (t * 40.0).min(1.0) * (-t * 4.5).exp() }); };
    PANT: 1.6, 0.1, 0.2, |m| for i in 0..3 { m.sweep(i as f32 * 0.52, |t| 0.32 * (t * 9.0).min(1.0) * (-t * 7.0).exp(), |_| 1300.0, 0.75); m.sweep(i as f32 * 0.52 + 0.25, |t| 0.22 * (t * 9.0).min(1.0) * (-t * 7.0).exp(), |_| 760.0, 0.75); };
    CAUGHT: 1.4, 0.3, 1.6, |m| { m.each(0.0, |t, n| { let hz = 1180.0 - 420.0 * t; (((TAU * hz * t).sin() + (TAU * hz * 1.06 * t).sin() + (TAU * hz * 0.53 * t).sin() + n * 0.9) * 1.6).tanh() * 0.7 * (t * 60.0).min(1.0) * (1.0 - t / 1.4).max(0.0) }); m.strike(0.0, 0.8, &[(44.0, 1.0, 3.0)]); };
    KINDLE: 1.6, 0.6, 2.0, |m| { m.sweep(0.0, |t| 0.9 * (t * 14.0).min(1.0) * (-t * 2.6).exp(), |t| 300.0 + 1500.0 * (-t * 3.0).exp(), 0.8); m.bell(0.12, semis(-17.0), 0.22, 2.4); m.bell(0.24, semis(-10.0), 0.16, 2.4); };
    REFILL: 0.7, 0.4, 1.2, |m| { m.sweep(0.0, |t| 0.5 * (t * 20.0).min(1.0) * (-t * 6.0).exp(), |t| 500.0 + t * 900.0, 0.8); m.bell(0.05, semis(-10.0), 0.12, 5.0); };
    FLASK: 0.6, 0.4, 1.0, |m| { m.strike(0.0, 0.3, &[(1870.0, 0.5, 22.0), (2790.0, 0.3, 30.0)]); m.sweep(0.12, |t| 0.3 * (-t * 8.0).exp(), |t| 420.0 + 160.0 * (t * 60.0).sin(), 0.5); };
    HOOD: 0.18, 0.4, 0.8, |m| m.strike(0.0, 0.4, &[(640.0, 0.5, 34.0), (1510.0, 0.3, 44.0), (210.0, 0.5, 40.0)]);
    LOW: 0.9, 0.4, 1.2, |m| for i in 0..4 { m.sweep(i as f32 * 0.17, |t| 0.45 * (-t * 26.0).exp(), |_| 900.0 + i as f32 * 250.0, 0.6); };
    OUT: 1.6, 0.7, 2.4, |m| { m.sweep(0.0, |t| 0.6 * (-t * 5.0).exp(), |t| 2600.0 * (-t * 5.0).exp() + 120.0, 0.7); m.strike(0.1, 0.7, &[(49.0, 0.9, 2.4), (52.0, 0.6, 2.6)]); };
    DOOR: 5.0, 0.6, 2.5, |m| {
        // A bolt, and then old hinges.
        m.strike(0.0, 0.9, &[(140.0, 0.8, 16.0), (620.0, 0.3, 26.0), (61.0, 0.9, 9.0)]);
        m.each(0.5, |t, _| ((TAU * (150.0 + 60.0 * (t * 1.7).sin()) * t).sin() * 3.0).tanh() * (TAU * 17.0 * t).sin().max(0.0) * 0.2 * (t * 4.0).min(1.0) * (3.8 - t).clamp(0.0, 1.0));
        m.sweep(0.0, |t| 0.35 * (t * 3.0).min(1.0) * (5.0 - t).clamp(0.0, 1.0), |t| 160.0 + 40.0 * (t * 9.0).sin(), 0.7);
    };
    LOST: 3.0, 0.8, 2.5, |m| { m.strike(0.0, 0.9, &[(41.0, 1.0, 1.3), (43.5, 0.8, 1.4), (61.0, 0.4, 2.0)]); m.sweep(0.0, |t| 0.5 * (t * 2.0).min(1.0) * (-t * 1.5).exp(), |t| 1400.0 * (-t).exp() + 80.0, 0.6); };
    FREE: 2.6, 0.8, 3.0, |m| for (i, n) in [-17.0, -10.0, -5.0, -1.0, 2.0].into_iter().enumerate() { m.bell(i as f32 * 0.22, semis(n), 0.2, 1.6); };
    MOVE: 0.08, 0.3, 0.5, |m| m.strike(0.0, 0.2, &[(520.0, 0.7, 60.0), (1210.0, 0.2, 70.0)]);
    ACCEPT: 0.5, 0.5, 1.2, |m| { m.bell(0.0, semis(-17.0), 0.2, 9.0); m.bell(0.05, semis(-10.0), 0.16, 9.0); };
    BACK: 0.3, 0.4, 0.8, |m| m.bell(0.0, semis(-22.0), 0.2, 14.0);
    DENY: 0.25, 0.3, 0.6, |m| m.strike(0.0, 0.4, &[(104.0, 0.8, 18.0), (111.0, 0.7, 18.0)]);
}

/// The wind in the house, flames, the blood in one's ears, rain, the breath of the small ones, and a drone
/// below the music.
const AIR: usize = 0;
const FIRE: usize = 1;
const HEART: usize = 2;
const RAIN: usize = 3;
const BREATH: usize = 4;
const DRONE: usize = 5;
pub static HUMS: &[Noise] = &[
    Noise { seconds: 8.0, make: |m| { m.sweep(0.0, |t| 0.5 + 0.2 * (t * TAU / 8.0).sin(), |t| 170.0 + 50.0 * (t * TAU / 4.0).sin(), 0.7); m.each(0.0, |t, _| (TAU * 55.0 * t).sin() * 0.05 * (0.6 + 0.4 * (t * TAU / 8.0).sin())); }, wet: 0.0, tail: 0.0 },
    Noise { seconds: 3.0, make: |m| { m.sweep(0.0, |_| 0.3, |t| 420.0 + 120.0 * (t * TAU).sin(), 0.8); for i in 0..26 { m.sweep((i * 709 % 2900) as f32 / 1000.0, |t| 0.5 * (-t * 160.0).exp(), |_| 1500.0 + (i * 397 % 2400) as f32, 0.5); } }, wet: 0.0, tail: 0.0 },
    Noise { seconds: 0.9, make: |m| for (at, k) in [(0.0, 0.9), (0.26, 0.6)] { m.strike(at, k, &[(48.0, 0.9, 16.0), (71.0, 0.4, 22.0)]); }, wet: 0.0, tail: 0.0 },
    Noise { seconds: 5.0, make: |m| { m.sweep(0.0, |t| 0.34 + 0.08 * (t * TAU / 5.0).sin(), |_| 4200.0, 0.95); m.sweep(0.0, |t| 0.3 + 0.1 * (t * TAU / 2.5).sin(), |_| 620.0, 0.9); for i in 0..60 { m.strike((i * 811 % 4900) as f32 / 1000.0, 0.05, &[(1700.0 + (i * 331 % 1900) as f32, 0.7, 90.0)]); } }, wet: 0.0, tail: 0.0 },
    // Many whispers at once, in and out, with a rattle in the throat.
    Noise { seconds: 4.0, make: |m| { m.sweep(0.0, |t| 0.7 * (0.55 + 0.45 * (t * TAU).sin()) * (0.6 + 0.4 * (t * TAU * 6.5).sin()), |t| 1500.0 + 700.0 * (t * TAU * 2.25).sin(), 0.35); m.sweep(0.0, |t| 0.5 * (0.5 - 0.5 * (t * TAU).sin()), |t| 760.0 + 260.0 * (t * TAU * 1.75).sin(), 0.3); m.each(0.0, |t, _| ((TAU * 92.0 * t).sin() * 4.0).tanh() * (TAU * 21.0 * t).sin().max(0.0) * 0.16 * (0.5 + 0.5 * (t * TAU).sin())); }, wet: 0.0, tail: 0.0 },
    // Two low notes that nearly agree, and a third that never will. (Whole turns in 8 seconds, or the loop would click.)
    Noise { seconds: 8.0, make: |m| m.each(0.0, |t, _| { let swell = 0.7 + 0.3 * (t * TAU / 8.0).sin(); let low = |hz: f32| (TAU * hz * t).sin() + 0.5 * (TAU * 2.0 * hz * t).sin() + 0.22 * (TAU * 3.0 * hz * t).sin(); (low(41.25) + low(41.75) + 0.45 * low(58.25) * (0.5 - 0.5 * (t * TAU / 4.0).cos())) * 0.16 * swell }), wet: 0.0, tail: 0.0 },
];

pub static SONGS: &[Song] = &[
    // A lullaby that has forgotten how it goes: the half step above the key, where none should be.
    Song {
        name: "THE NURSERY", bpm: 52.0, key: 40, scale: PHRYGIAN, chords: [1, 1, 2, 1, 6, 2, 5, 1],
        tune: ["1---5---", "4---2---", "6---5---", "2---1---", "3---2---", "........", "7---2---", "1-------"],
        lead: Lead::Bell, arp: [0, 2, 1, 2, 0, 2, 1, 2], arp_voice: Lead::String, beat: Beat::Soft, grit: 0.0, seed: 81, pad: Pad::Choir, ..PLAIN
    },
    // Hardly music: low, slow, and mostly waiting.
    Song {
        name: "NOBODY HOME", bpm: 38.0, key: 33, scale: PHRYGIAN, chords: [1, 1, 2, 1, 1, 5, 2, 1],
        tune: ["1-------", "--------", "2-------", "1-------", "........", "5---4---", "2-------", "--------"],
        lead: Lead::Organ, arp: [0; 8], arp_voice: Lead::Bell, beat: Beat::Soft, grit: 0.0, seed: 82, pad: Pad::Choir, ..PLAIN
    },
];

/// Seconds between two sobs of the same child, at least and at most.
const SOBS: (f32, f32) = (6.0, 13.0);
/// Between two creaks of the house.
const CREAKS: (f32, f32) = (5.0, 14.0);
/// And between two noises of a small one, from close by and from afar.
const NOISES: (f32, f32) = (0.55, 5.0);
/// How loud the storm is: it must not hide what snores in the next room.
const STORM: f32 = 0.75;
/// Rain is loudest at a window, and still heard so many metres from it.
const RAIN_METRES: f32 = 13.0;

#[allow(clippy::too_many_arguments)]
pub fn play(r: Res<Round>, scene: Res<Scene>, room: Res<Room>, mut speaker: ResMut<Speaker>, mut shakes: ResMut<Shakes>, mut sparks: ResMut<Sparks>, time: Res<Time>, mut creak: Local<f32>, mut noises: Local<Vec<f32>>, mut snores: Local<Vec<(f32, bool)>>, mut sobs: Local<Vec<f32>>, mut steps: Local<HashMap<u8, i32>>, mut ended: Local<Option<End>>) {
    let (d, house) = (&r.me, &r.house);
    // Those who lie on the floor hear them too.
    let on = house.end.is_none();
    speaker.quiet();
    speaker.hum(AIR, 0.5, 1.0);
    speaker.hum(DRONE, 0.4, 1.0);
    speaker.carry = 8.0;
    if scene.thunder {
        speaker.play_as(S::THUNDER as usize, STORM * (0.35 + 0.65 * scene.storm.near), 0.75 + 0.35 * scene.storm.near);
        shakes.0.push((0.3 * scene.storm.near, 0.6));
    }
    if !room.playing() {
        speaker.song = 0;
        speaker.hum(RAIN, STORM * 0.7, 1.0);
        return;
    }
    speaker.song = 1;
    let on_ground = |p: Vec2| Vec3::new(p.x, 1.0, p.y);
    let fire = r.place.stands.iter().zip(&house.lit).filter(|(_, lit)| **lit).map(|(p, _)| p.distance(d.at)).fold(f32::MAX, f32::min);
    speaker.hum(FIRE, (1.0 - fire / 12.0).max(0.0).powi(2) * 0.5, 1.0);
    let window = r.place.windows.iter().map(|w| w.at.distance(d.at)).fold(f32::MAX, f32::min);
    speaker.hum(RAIN, STORM * (0.22 + 0.7 * (1.0 - window / RAIN_METRES).max(0.0) + 0.4 * house.gate * (1.0 - r.place.gate.distance(d.at) / RAIN_METRES).max(0.0)), 1.0);
    // The nearer, the louder: their breath, and one's own heart.
    let near = if on { house.nearest(d.at).map_or(0.0, |(far, _)| loudness(far)) } else { 0.0 };
    speaker.hum(BREATH, near * 1.25, 0.8 + near * 0.35);
    let fear = if on { d.dread.max(near) } else { 0.0 };
    speaker.hum(HEART, fear, 1.0 + fear * 0.6);
    // (Fear lifts the drone, louder and a little out of tune.)
    speaker.hum(DRONE, 0.4 + 0.5 * fear, 1.0 + 0.04 * fear);
    // And each is heard from where it is, more often the closer it comes.
    noises.resize(house.small.len(), 0.5);
    for (small, wait) in house.small.iter().zip(noises.iter_mut()) {
        *wait -= time.delta_secs();
        let loud = loudness(small.at.distance(d.at));
        if *wait < 0.0 && on {
            *wait = (NOISES.1 + (NOISES.0 - NOISES.1) * loud.sqrt()) * sparks.rng.range(0.7, 1.3);
            let sound = match sparks.rng.below(10) {
                _ if matches!(small.mood, Mood::Stunned(_)) => S::GROAN,
                0..6 if small.hunts() => S::SCUTTLE,
                0..6 => S::GROAN,
                6..9 => S::SCUTTLE,
                _ => S::GIGGLE,
            };
            speaker.at(sound as usize, on_ground(small.at), 0.15 + 1.1 * loud, sparks.rng.range(0.85, 1.2));
        }
    }
    // Whoever has seen nobody snores, in and out, without end: each breath from where it is just now.
    snores.resize(house.small.len(), (0.0, false));
    for (i, (small, (wait, out))) in house.small.iter().zip(snores.iter_mut()).enumerate() {
        *wait -= time.delta_secs();
        if small.mood != Mood::Roam {
            // (It holds its breath for a moment before it begins again.)
            *wait = 1.0;
        } else if *wait < 0.0 && on {
            let (sound, long) = if *out { (S::GROWL, 2.3) } else { (S::SNORE, 1.75) };
            (*wait, *out) = (long, !*out);
            // Each has a voice of its own.
            speaker.at(sound as usize, on_ground(small.at), 0.12 + 1.5 * loudness(small.at.distance(d.at)), 0.82 + 0.09 * (i % 4) as f32);
        }
    }
    // The caged ones cry, now and then.
    sobs.resize(r.place.stands.len(), 3.0);
    for (i, (p, wait)) in r.place.stands.iter().zip(sobs.iter_mut()).enumerate() {
        *wait -= time.delta_secs();
        if *wait < 0.0 && on && !house.lit.get(i).copied().unwrap_or(true) && house.takes_flame(i) {
            *wait = sparks.rng.range(SOBS.0, SOBS.1);
            speaker.at(S::SOB as usize, on_ground(*p), 0.55, 0.9 + 0.07 * i as f32);
        }
    }
    *creak -= time.delta_secs();
    if *creak < 0.0 {
        *creak = sparks.rng.range(CREAKS.0, CREAKS.1);
        let off = sparks.way() * 8.0;
        speaker.at(S::CREAK as usize, on_ground(d.at) + off, 0.5, sparks.rng.range(0.8, 1.3));
    }
    // Friends' feet, from where they walk.
    for (id, p) in &r.others {
        let step = (p.walked / METRES_PER_STEP) as i32;
        if steps.insert(*id, step).is_some_and(|had| had != step) {
            speaker.at(S::STEP as usize, on_ground(p.at), 0.5, sparks.rng.range(0.8, 1.0));
        }
    }
    for news in &r.news {
        let body = |id: u8| if id == room.me { d.at } else { r.others.iter().find(|(other, _)| *other == id).map_or(d.at, |(_, p)| p.at) };
        let screech = |speaker: &mut Speaker, small: u8| {
            if let Some(small) = house.small.get(small as usize) {
                speaker.at(S::SCREECH as usize, on_ground(small.at), 0.75, 1.0);
                speaker.at(S::RATTLE as usize, on_ground(small.at), 0.7, 1.0);
            }
        };
        match *news {
            News::Freed { which, by } => {
                let at = on_ground(r.place.stands[which as usize]);
                speaker.at(S::UNLOCK as usize, at, 1.0, 1.0);
                speaker.at(S::KINDLE as usize, at, 0.6, 1.0);
                speaker.at(S::CHEER as usize, at, 1.0, [1.0, 0.9, 0.95, 1.06, 1.1][which as usize % 5]);
                if by == room.me {
                    shakes.0.push((0.6, 0.2));
                }
            }
            News::Gate => {
                shakes.0.push((0.5, 1.5));
                speaker.at(S::DOOR as usize, on_ground(r.place.gate), 1.0, 1.0);
            }
            // Somewhere, far off.
            News::Stirs(i) => {
                if let Some(small) = house.small.get(i as usize) {
                    speaker.at(S::GIGGLE as usize, on_ground(small.at), 1.2, 0.8);
                }
            }
            News::Noticed { who, small } if who == room.me => {
                speaker.play_as(S::NOTICE as usize, 0.7, 1.0);
                shakes.0.push((0.6, 0.2));
                screech(&mut speaker, small);
            }
            News::Noticed { small, .. } => screech(&mut speaker, small),
            News::Door { which, open } => speaker.at(if open { S::OPEN } else { S::SHUT } as usize, on_ground(r.place.doors[which as usize].at), 0.9, sparks.rng.range(0.85, 1.1)),
            News::Pushes { which } => speaker.at(S::POUND as usize, on_ground(r.place.doors[which as usize].at), 1.1, sparks.rng.range(0.9, 1.1)),
            News::Struck { small, .. } => {
                if let Some(small) = house.small.get(small as usize) {
                    speaker.at(S::HIT as usize, on_ground(small.at), 1.2, 1.0);
                }
            }
            // Heard all over the house, and louder from close by.
            News::Fell { who } if who != room.me => {
                speaker.play_as(S::LOST as usize, 0.3, 1.2);
                speaker.at(S::CAUGHT as usize, on_ground(body(who)), 0.8, 0.9);
            }
            News::Lifted { who, .. } if who != room.me => speaker.at(S::REFILL as usize, on_ground(body(who)), 0.8, 0.8),
            News::Taken { by, .. } if by != room.me => speaker.at(S::FLASK as usize, on_ground(body(by)), 0.6, 1.0),
            _ => {}
        }
    }
    if house.end != *ended {
        *ended = house.end;
        if let Some(end) = house.end {
            let (sound, rumble) = if end == End::Free { (S::FREE, 0.3) } else { (S::LOST, 1.0) };
            speaker.play_as(sound as usize, 1.0, 1.0);
            shakes.0.push((rumble, 0.2));
        }
    }
    for fx in &r.fx {
        let (sound, volume, rumble) = match fx {
            Fx::Step => {
                speaker.play_as(S::STEP as usize, sparks.rng.range(0.3, 0.45), sparks.rng.range(0.88, 1.12));
                continue;
            }
            Fx::Refilled => (S::REFILL, 0.7, 0.2),
            Fx::Flask => (S::FLASK, 0.7, 0.2),
            Fx::Hood(_) => (S::HOOD, 0.6, 0.1),
            Fx::Low => (S::LOW, 0.7, 0.3),
            Fx::Out => (S::OUT, 1.0, 0.8),
            Fx::Key => (S::KEY, 0.8, 0.05),
            Fx::NotYet => (S::DENY, 0.8, 0.1),
            Fx::Fell(Fall::Caught(_)) => (S::CAUGHT, 1.0, 1.0),
            Fx::Fell(Fall::Dark) => (S::OUT, 1.0, 1.0),
            Fx::Winded => (S::PANT, 0.8, 0.1),
            Fx::Swing => (S::SWING, 0.8, 0.2),
            Fx::Grabbed(_) => (S::CAUGHT, 0.9, 1.0),
            Fx::Risen => (S::REFILL, 1.0, 0.4),
        };
        speaker.play_as(sound as usize, volume, 1.0);
        shakes.0.push((rumble, 0.2));
    }
}
