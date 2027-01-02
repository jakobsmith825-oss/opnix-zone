//! What it sounds like. Every sound is a recipe: struck tones and moving noise.

use crate::{
    city::{Loot, Mood, News, Shout},
    home,
    place::Way,
    items::{Load, Rarity, gun},
    ride::{self, Cue},
    round::Round,
    scene::Scene,
    shots::{Fire, Hit, Who},
    walker::{End, Busy, Fx, State},
};
use oz_arcade::{
    controls::Shakes,
    prelude::*,
    speaker::SILENCE,
    song::{Beat, DORIAN, HARMONIC, Lead, MINOR, PHRYGIAN, PLAIN, Pad, Song},
};
use std::f32::consts::{PI, TAU};

/// Name: seconds, how much of the place comes back with it, for how long, and what it is made of.
macro_rules! sounds {
    ($($name:ident: $seconds:expr, $wet:expr, $tail:expr, $make:expr;)*) => {
        #[allow(clippy::upper_case_acronyms)]
        #[repr(usize)]
        #[derive(Clone, Copy, PartialEq)]
        pub enum S { $($name),* }
        pub static SOUNDS: &[Noise] = &[$(Noise { seconds: $seconds, make: $make, wet: $wet, tail: $tail }),*];
    };
}

/// One sound of a word: how long, where the mouth rings (Hz), how much voice and how much breath is in it.
struct Phone(f32, [f32; 3], f32, f32);

/// A mouth in code. `tune`: the pitch, in even steps; `rasp`: how torn the voice is, 0..1.
fn talk(m: &mut Mix, words: &[Phone], tune: &[f32], rasp: f32) {
    let rate = oz_arcade::song::RATE as f32;
    let long: f32 = words.iter().map(|p| p.0).sum();
    // (Nobody's mouth jumps: everything glides to where it has to be next.)
    const GLIDE_SECONDS: f32 = 0.014;
    let glide = 1.0 - (-1.0 / (GLIDE_SECONDS * rate)).exp();
    let (mut hz, mut voice, mut breath) = (words[0].1, 0.0, 0.0);
    let (mut rings, mut phase, mut turn, mut strong) = ([[0.0f32; 2]; 3], 0.0f32, 0u32, 1.0f32);
    let (mut at, mut until) = (0, words[0].0);
    for i in 0..((long * rate) as usize).min(m.out.len()) {
        let t = i as f32 / rate;
        while t > until && at + 1 < words.len() {
            at += 1;
            until += words[at].0;
        }
        let Phone(_, to, v, b) = &words[at];
        (voice, breath) = (voice + (v - voice) * glide, breath + (b - breath) * glide);
        for (hz, to) in hz.iter_mut().zip(to) {
            *hz += (to - *hz) * glide;
        }
        let along = t / long * (tune.len() - 1) as f32;
        let step = (along as usize).min(tune.len() - 2);
        let pitch = (tune[step] + (tune[step + 1] - tune[step]) * (along - step as f32)) * (1.0 + 0.012 * (TAU * 5.5 * t).sin());
        phase += pitch / rate;
        if phase > 1.0 {
            phase -= 1.0;
            turn += 1;
            strong = if turn % 2 == 0 { 1.0 - rasp * 0.45 } else { 1.0 };
        }
        // The cord opens slowly and snaps shut.
        let cord = (if phase < 0.6 { (PI * phase / 0.6).sin().powi(2) } else { 0.0 } - if (0.56..0.64).contains(&phase) { 0.9 } else { 0.0 }) * strong;
        let noise = m.rng.range(-1.0, 1.0);
        let source = cord * voice * (1.0 + rasp * noise * 0.5) + noise * breath * 0.5;
        let mut out = 0.0;
        for ((ring, hz), (loud, wide)) in rings.iter_mut().zip(hz).zip([(1.0, 90.0), (0.85, 110.0), (0.55, 190.0)]) {
            // (A bell that rings at `hz` and dies within `wide` hertz.)
            let r = (-PI * wide / rate).exp();
            let now = (1.0 - r) * source + 2.0 * r * (TAU * hz / rate).cos() * ring[0] - r * r * ring[1];
            *ring = [now, ring[0]];
            out += now * loud;
        }
        let edge = (t * 60.0).min(1.0) * ((long - t) * 30.0).clamp(0.0, 1.0);
        m.out[i] += ((out * 5.0 + source * 0.05) * (1.0 + rasp * 1.5)).tanh() * 0.5 * edge;
    }
}

#[rustfmt::skip]
const GIVE_ME_YOUR_BAGS: &[Phone] = &[
    Phone(0.04, [250.0, 2000.0, 2600.0], 0.15, 0.0), Phone(0.02, [300.0, 2000.0, 2700.0], 0.3, 1.0), Phone(0.08, [400.0, 1900.0, 2550.0], 1.0, 0.0), Phone(0.05, [300.0, 1100.0, 2300.0], 0.5, 0.25),
    Phone(0.07, [250.0, 1000.0, 2200.0], 0.5, 0.0), Phone(0.12, [280.0, 2250.0, 2900.0], 1.0, 0.0),
    Phone(0.05, [270.0, 2200.0, 3000.0], 0.8, 0.0), Phone(0.13, [480.0, 850.0, 2400.0], 1.0, 0.0), Phone(0.08, [350.0, 1150.0, 1600.0], 0.8, 0.0),
    Phone(0.06, [200.0, 800.0, 2200.0], 0.12, 0.0), Phone(0.015, [400.0, 1200.0, 2300.0], 0.5, 0.7), Phone(0.30, [720.0, 1700.0, 2450.0], 1.2, 0.0), Phone(0.05, [250.0, 1900.0, 2500.0], 0.15, 0.0), Phone(0.02, [300.0, 1900.0, 2600.0], 0.2, 0.8), Phone(0.16, [300.0, 1800.0, 5200.0], 0.3, 1.3),
];
#[rustfmt::skip]
const DONT_SHOOT: &[Phone] = &[
    Phone(0.03, [250.0, 1700.0, 2600.0], 0.12, 0.0), Phone(0.015, [300.0, 1800.0, 3200.0], 0.3, 0.9), Phone(0.10, [560.0, 1000.0, 2400.0], 1.1, 0.0), Phone(0.08, [420.0, 820.0, 2300.0], 1.0, 0.0), Phone(0.07, [280.0, 1600.0, 2500.0], 0.5, 0.0), Phone(0.05, [280.0, 1700.0, 2600.0], 0.0, 0.0),
    Phone(0.15, [350.0, 2300.0, 3300.0], 0.0, 1.5), Phone(0.26, [320.0, 1150.0, 2300.0], 1.2, 0.0), Phone(0.05, [300.0, 1700.0, 2600.0], 0.0, 0.0), Phone(0.03, [400.0, 2600.0, 4200.0], 0.0, 1.2),
];

#[rustfmt::skip]
const AAAH: &[Phone] = &[
    Phone(0.07, [450.0, 1500.0, 2600.0], 0.2, 0.9), Phone(0.10, [720.0, 1500.0, 2700.0], 1.0, 0.15), Phone(0.62, [960.0, 1620.0, 2900.0], 1.3, 0.12), Phone(0.22, [760.0, 1350.0, 2600.0], 0.7, 0.3), Phone(0.10, [600.0, 1300.0, 2500.0], 0.0, 0.5),
];
#[rustfmt::skip]
const WOAH: &[Phone] = &[
    Phone(0.08, [320.0, 750.0, 2200.0], 0.8, 0.1), Phone(0.14, [620.0, 1000.0, 2350.0], 1.2, 0.1), Phone(0.40, [780.0, 1220.0, 2500.0], 1.3, 0.15), Phone(0.20, [560.0, 1000.0, 2300.0], 0.5, 0.4),
];
#[rustfmt::skip]
const HELP_ME: &[Phone] = &[
    Phone(0.07, [600.0, 1800.0, 2600.0], 0.0, 1.1), Phone(0.17, [680.0, 1850.0, 2700.0], 1.3, 0.1), Phone(0.07, [450.0, 1050.0, 2700.0], 0.9, 0.0), Phone(0.05, [300.0, 900.0, 2200.0], 0.0, 0.0), Phone(0.03, [500.0, 1300.0, 2400.0], 0.0, 1.0),
    Phone(0.06, [270.0, 1100.0, 2200.0], 0.7, 0.0), Phone(0.34, [330.0, 2350.0, 3000.0], 1.3, 0.1), Phone(0.08, [330.0, 2200.0, 2900.0], 0.0, 0.3),
];
#[rustfmt::skip]
const CUT_SHORT: &[Phone] = &[
    Phone(0.03, [500.0, 1400.0, 2500.0], 0.3, 0.9), Phone(0.20, [880.0, 1500.0, 2700.0], 1.3, 0.2), Phone(0.16, [560.0, 1150.0, 2400.0], 0.8, 0.5), Phone(0.14, [420.0, 1000.0, 2300.0], 0.1, 0.7),
];
/// How people scream who run. (Each keeps their own.)
const SCREAMS: [S; 3] = [S::AAH, S::WAAH, S::HELP];

/// A shot: a crack, a body under it, and air after it.
fn bang(m: &mut Mix, low: f32, crack: f32, long: f32, loud: f32) {
    m.sweep(0.0, |t| 1.5 * loud * (-t * 60.0).exp(), |_| crack, 0.7);
    m.sweep(0.0, |t| 1.1 * loud * (-t / long * 5.0).exp(), |t| crack * 0.35 * (-t * 14.0).exp() + low * 3.0, 0.8);
    m.each(0.0, |t, _| ((TAU * (low * t + low * 0.05 * (1.0 - (-t * 40.0).exp()))).sin() * 1.8).tanh() * 0.8 * loud * (-t / long * 7.0).exp());
}

/// Canvas falls open.
fn flop(m: &mut Mix) {
    m.sweep(0.0, |t| 0.5 * (-t * 20.0).exp(), |t| 1100.0 * (-t * 9.0).exp() + 200.0, 0.8);
    m.strike(0.0, 0.5, &[(92.0, 1.0, 18.0), (151.0, 0.4, 26.0)]);
}
/// Air that rushes up out of the bag.
fn rush(m: &mut Mix, loud: f32, long: f32) {
    m.sweep(0.0, |t| loud * (t / long).min(1.0) * (1.0 - t / (long * 2.0)).max(0.0), |t| 900.0 + 5200.0 * (t / long).min(1.4), 0.35);
}
/// Dust of gold: small bells, each where the one before was not.
fn glitter(m: &mut Mix, from: f32, many: usize) {
    for i in 0..many {
        m.strike(from + i as f32 * 0.062, 0.09 * (1.0 - i as f32 / (many as f32 + 4.0)), &[(2600.0 + (i * 733 % 2900) as f32, 0.8, 9.0), (5300.0 + (i * 397 % 1700) as f32, 0.3, 14.0)]);
    }
}
/// Brass. `notes`: when, and how long; `chord`: what all of them play.
fn fanfare(m: &mut Mix, notes: &[(f32, f32)], chord: &[f32]) {
    for (from, long) in notes.iter().copied() {
        for (i, n) in chord.iter().enumerate() {
            let hz = semis(*n) * (1.0 + 0.0015 * i as f32);
            m.each(from, move |t, _| {
                if t > long + 0.25 {
                    return 0.0;
                }
                let loud = (t * 28.0).min(1.0) * (1.0 - ((t - long) / 0.25).max(0.0)).max(0.0) * (0.75 + 0.25 * (-t * 5.0).exp());
                let p = TAU * hz * t + 0.06 * (TAU * 5.2 * t).sin() * (t * 2.0).min(1.0);
                // (The harder it is blown, the brighter it is.)
                (1..8).map(|k| (p * k as f32).sin() / k as f32 * loud.powi(k / 2)).sum::<f32>() * loud * 0.085
            });
        }
    }
}

sounds! {
    PISTOL: 0.30, 0.30, 0.7, |m| bang(m, 118.0, 3400.0, 0.20, 0.55);
    SMG: 0.22, 0.25, 0.5, |m| bang(m, 135.0, 4200.0, 0.14, 0.50);
    RIFLE: 0.36, 0.35, 0.9, |m| bang(m, 92.0, 3600.0, 0.24, 0.62);
    HEAVY: 0.55, 0.45, 1.3, |m| bang(m, 66.0, 2600.0, 0.42, 0.80);
    BLAST: 0.60, 0.40, 1.1, |m| { bang(m, 58.0, 1900.0, 0.45, 0.85); m.sweep(0.0, |t| 0.5 * (-t * 16.0).exp(), |_| 5200.0, 0.6); };
    THUMP: 0.45, 0.35, 0.8, |m| { m.each(0.0, |t, _| (TAU * (150.0 * t - 160.0 * t * t)).sin() * 0.8 * (-t * 11.0).exp()); m.sweep(0.0, |t| 0.5 * (-t * 30.0).exp(), |_| 900.0, 0.7); };
    WHOOSH: 0.9, 0.4, 1.0, |m| { bang(m, 70.0, 2200.0, 0.3, 0.5); m.sweep(0.03, |t| 0.8 * (t * 20.0).min(1.0) * (-t * 4.0).exp(), |t| 1800.0 - 1200.0 * t, 0.6); };
    BOOM: 1.8, 0.6, 2.2, |m| { m.sweep(0.0, |t| 1.6 * (-t * 5.0).exp(), |t| 1500.0 * (-t * 9.0).exp() + 90.0, 0.8); m.each(0.0, |t, _| ((TAU * (52.0 * t + 1.6 * (1.0 - (-t * 18.0).exp()))).sin() * 2.6).tanh() * 0.9 * (-t * 3.4).exp()); m.sweep(0.25, |t| 0.22 * (-t * 3.0).exp(), |t| 2600.0 - 900.0 * t, 0.5); };
    GLASS: 0.9, 0.3, 0.9, |m| { m.sweep(0.0, |t| 0.6 * (-t * 26.0).exp(), |_| 5200.0, 0.4); for i in 0..9 { let at = 0.02 + i as f32 * 0.055 + (i * 7 % 5) as f32 * 0.008; m.strike(at, 0.20 * (1.0 - i as f32 * 0.09), &[(2300.0 + (i * 613 % 2100) as f32, 0.7, 30.0), (4100.0 + (i * 377 % 1900) as f32, 0.4, 42.0)]); } };
    WALL: 0.22, 0.25, 0.4, |m| { m.sweep(0.0, |t| 0.45 * (-t * 50.0).exp(), |_| 2400.0, 0.5); m.strike(0.0, 0.16, &[(1900.0, 0.5, 60.0), (720.0, 0.5, 55.0)]); };
    FLESH: 0.24, 0.15, 0.3, |m| { m.sweep(0.0, |t| 0.6 * (-t * 38.0).exp(), |_| 620.0, 0.7); m.strike(0.0, 0.5, &[(105.0, 0.8, 32.0)]); };
    // For whoever hit: a tick, and something fuller when that was the end of it.
    TICK: 0.08, 0.05, 0.1, |m| m.strike(0.0, 0.32, &[(1650.0, 0.8, 70.0), (3300.0, 0.3, 90.0)]);
    KILL: 0.35, 0.15, 0.4, |m| { m.strike(0.0, 0.36, &[(880.0, 0.8, 22.0), (1760.0, 0.3, 30.0)]); m.strike(0.07, 0.36, &[(1320.0, 0.8, 16.0), (2640.0, 0.25, 24.0)]); };
    HURT: 0.45, 0.2, 0.5, |m| { m.strike(0.0, 0.8, &[(82.0, 1.0, 16.0), (164.0, 0.4, 24.0)]); m.each(0.02, |t, n| { let p = TAU * (190.0 * t - 120.0 * t * t); ((p.sin() + 0.5 * (2.0 * p).sin() + n * 0.4) * 1.3).tanh() * 0.32 * (t * 60.0).min(1.0) * (-t * 11.0).exp() }); };
    CLICK: 0.10, 0.1, 0.2, |m| m.strike(0.0, 0.35, &[(2100.0, 0.7, 70.0), (840.0, 0.5, 60.0)]);
    MAGOUT: 0.35, 0.2, 0.4, |m| { m.strike(0.0, 0.32, &[(1250.0, 0.6, 46.0), (430.0, 0.6, 40.0)]); m.sweep(0.06, |t| 0.22 * (-t * 22.0).exp(), |_| 1700.0, 0.6); m.strike(0.18, 0.18, &[(320.0, 0.7, 40.0)]); };
    MAGIN: 0.35, 0.2, 0.4, |m| { m.strike(0.0, 0.4, &[(520.0, 0.7, 42.0), (1480.0, 0.4, 56.0)]); m.strike(0.13, 0.42, &[(1700.0, 0.6, 48.0), (860.0, 0.5, 44.0)]); m.strike(0.19, 0.32, &[(1180.0, 0.6, 50.0)]); };
    DRAW: 0.25, 0.2, 0.3, |m| { m.sweep(0.0, |t| 0.3 * (t * 40.0).min(1.0) * (-t * 18.0).exp(), |t| 1300.0 + 2400.0 * t, 0.5); m.strike(0.09, 0.22, &[(1450.0, 0.6, 50.0)]); };
    STEP: 0.14, 0.15, 0.3, |m| { m.sweep(0.0, |t| 0.28 * (-t * 60.0).exp(), |_| 620.0, 0.8); m.strike(0.0, 0.3, &[(110.0, 0.8, 46.0)]); };
    RUSTLE: 0.5, 0.15, 0.3, |m| for i in 0..4 { m.sweep(i as f32 * 0.11, |t| 0.26 * (t * 50.0).min(1.0) * (-t * 24.0).exp(), |t| 2600.0 - 3000.0 * t + i as f32 * 300.0, 0.5); };
    // The best sound there is. Two buckles, and a heavy zip whose teeth run ever faster.
    ZIP: 0.9, 0.2, 0.5, |m| {
        for at in [0.0, 0.09] { m.strike(at, 0.34, &[(1900.0, 0.6, 60.0), (3400.0, 0.3, 80.0), (620.0, 0.5, 50.0)]); }
        for i in 0..46 { let k = i as f32 / 46.0; m.strike(0.20 + 0.56 * k.powf(0.72), 0.05 + 0.07 * k, &[(1500.0 + 1500.0 * k, 0.7, 120.0), (4200.0 + 900.0 * k, 0.4, 160.0)]); }
        m.sweep(0.20, |t| 0.17 * (t * 9.0).min(1.0) * (1.0 - t / 0.58).max(0.0).sqrt(), |t| 1800.0 + 3600.0 * t, 0.45);
    };
    // What was in it, from a dull flop to a fanfare: every rarity adds something to the one before.
    FLOP: 0.7, 0.3, 0.6, |m| { flop(m); m.bell(0.05, semis(-5.0), 0.15, 7.0); m.bell(0.14, semis(-1.0), 0.13, 7.0); };
    NICE: 1.1, 0.4, 1.0, |m| { flop(m); for (i, n) in [-5.0, 0.0, 4.0].into_iter().enumerate() { m.bell(0.04 + i as f32 * 0.09, semis(n), 0.18, 4.5); } };
    GREAT: 1.8, 0.5, 1.6, |m| { flop(m); rush(m, 0.20, 0.5); for (i, n) in [-5.0, 0.0, 4.0, 7.0, 12.0].into_iter().enumerate() { m.bell(0.05 + i as f32 * 0.08, semis(n), 0.18, 3.0); } glitter(m, 0.45, 6); };
    SUPERB: 2.8, 0.65, 2.3, |m| { flop(m); rush(m, 0.30, 0.8); fanfare(m, &[(0.0, 0.14), (0.16, 0.14), (0.32, 1.5)], &[-12.0, -5.0, 0.0, 4.0]); for (i, n) in [0.0, 4.0, 7.0, 12.0, 16.0].into_iter().enumerate() { m.bell(0.34 + i as f32 * 0.07, semis(n), 0.15, 2.0); } glitter(m, 0.7, 14); };
    WONDER: 4.2, 0.8, 3.0, |m| {
        flop(m);
        rush(m, 0.42, 1.1);
        m.each(0.0, |t, _| (TAU * (38.0 * t + 1.9 * (1.0 - (-t * 14.0).exp()))).sin() * 0.75 * (-t * 2.2).exp());
        fanfare(m, &[(0.0, 0.12), (0.14, 0.12), (0.28, 0.12), (0.42, 0.34)], &[-12.0, -5.0, 0.0, 4.0]);
        fanfare(m, &[(0.80, 2.4)], &[-12.0, -3.0, 2.0, 6.0, 9.0]);
        for (i, n) in [2.0, 6.0, 9.0, 14.0, 18.0, 21.0, 26.0].into_iter().enumerate() { m.bell(0.82 + i as f32 * 0.075, semis(n), 0.15, 1.4); }
        glitter(m, 1.2, 32);
    };
    COMMON: 0.7, 0.4, 0.8, |m| { m.bell(0.0, semis(-5.0), 0.2, 6.0); m.bell(0.08, semis(2.0), 0.2, 6.0); };
    FINE: 1.3, 0.5, 1.4, |m| for (i, n) in [-5.0, 0.0, 4.0, 7.0].into_iter().enumerate() { m.bell(i as f32 * 0.075, semis(n), 0.2, 3.6); };
    GOLD: 2.6, 0.7, 2.4, |m| { for (i, n) in [-12.0, -5.0, 0.0, 4.0, 7.0, 12.0, 16.0].into_iter().enumerate() { m.bell(i as f32 * 0.085, semis(n), 0.17, 1.8); } m.strike(0.0, 0.6, &[(65.4, 1.0, 2.4), (98.0, 0.5, 2.8)]); m.sweep(0.0, |t| 0.18 * (t * 3.0).min(1.0) * (-t * 2.2).exp(), |t| 3000.0 + 2500.0 * t, 0.3); };
    AMMO: 0.4, 0.2, 0.4, |m| for i in 0..5 { m.strike(i as f32 * 0.045, 0.24, &[(2500.0 + (i * 311 % 900) as f32, 0.6, 50.0), (900.0, 0.4, 60.0)]); };
    COINS: 0.6, 0.3, 0.6, |m| for i in 0..6 { m.strike(i as f32 * 0.05, 0.2, &[(3100.0 + (i * 521 % 1400) as f32, 0.7, 22.0), (5200.0, 0.3, 30.0)]); };
    HEALED: 0.7, 0.3, 0.7, |m| { m.sweep(0.0, |t| 0.3 * (-t * 16.0).exp(), |_| 3000.0, 0.5); m.bell(0.12, semis(0.0), 0.18, 5.0); m.bell(0.2, semis(7.0), 0.16, 5.0); };
    LEVEL: 1.8, 0.5, 1.8, |m| for (i, n) in [-12.0, -5.0, 0.0, 4.0, 7.0].into_iter().enumerate() { m.bell(i as f32 * 0.10, semis(n), 0.2, 2.4); m.strike(i as f32 * 0.10, 0.1, &[(110.0, 1.0, 9.0)]); };
    ALARM: 1.4, 0.5, 1.4, |m| for from in [0.0, 0.42] { m.each(from, |t, _| { let p = TAU * 73.0 * t; ((p.sin() + 0.6 * (1.5 * p).sin() + 0.4 * (2.02 * p).sin()) * 2.0).tanh() * 0.42 * (t * 30.0).min(1.0) * (-t * 4.5).exp() }); };
    HORN: 1.1, 0.45, 1.2, |m| for (from, long) in [(0.0, 0.18), (0.27, 0.6)] { m.each(from, move |t, _| { if t > long { return 0.0; } let v: f32 = [349.0, 440.0].iter().map(|hz| ((TAU * hz * t).sin() * 2.5).tanh()).sum(); v * 0.2 * (t * 60.0).min(1.0) * ((long - t) * 30.0).min(1.0) }); };
    AWAY: 2.8, 0.4, 1.4, |m| { m.strike(0.0, 0.7, &[(95.0, 0.9, 14.0), (210.0, 0.5, 22.0)]); m.each(0.25, |t, n| { let p = TAU * (48.0 * t + 22.0 * t * t); ((p.sin() + 0.6 * (2.0 * p).sin() + 0.3 * n) * 1.8).tanh() * 0.4 * (t * 5.0).min(1.0) * (2.5 - t).clamp(0.0, 1.0) }); };
    DEAD: 2.6, 0.7, 2.2, |m| { m.strike(0.0, 0.9, &[(55.0, 1.0, 1.8), (58.3, 0.7, 2.0), (82.4, 0.4, 2.6)]); m.sweep(0.0, |t| 0.4 * (-t * 3.0).exp(), |t| 1300.0 * (-t * 2.0).exp() + 80.0, 0.6); };
    // Those who only wanted a coffee: three of them, and the last word of somebody.
    AAH: 1.2, 0.5, 1.1, |m| talk(m, AAAH, &[330.0, 590.0, 640.0, 610.0, 560.0, 380.0], 0.35);
    WAAH: 0.9, 0.5, 1.0, |m| talk(m, WOAH, &[190.0, 330.0, 360.0, 300.0, 170.0], 0.6);
    HELP: 0.9, 0.5, 1.1, |m| talk(m, HELP_ME, &[360.0, 520.0, 430.0, 560.0, 500.0, 330.0], 0.3);
    CRY: 0.55, 0.45, 0.9, |m| talk(m, CUT_SHORT, &[420.0, 500.0, 330.0, 170.0], 0.7);
    // The dead: from deep in a throat that has no use for air any more.
    GROAN: 1.7, 0.45, 1.2, |m| m.each(0.0, |t, n| { let p = TAU * (74.0 * t - 9.0 * t * t) + 1.3 * (TAU * 4.3 * t).sin(); ((p.sin() + 0.8 * (2.0 * p).sin() + 0.6 * (3.0 * p).sin() + 0.35 * (5.0 * p).sin() + n * 0.55) * 1.5).tanh() * 0.30 * (t * 4.0).min(1.0) * ((1.65 - t) * 2.2).clamp(0.0, 1.0) });
    SHRIEK: 0.9, 0.5, 1.2, |m| m.each(0.0, |t, n| { let p = TAU * (430.0 * t + 260.0 * t * t) + 2.4 * (TAU * 31.0 * t).sin(); ((p.sin() + 0.6 * (1.5 * p).sin() + n * 0.8) * 1.6).tanh() * 0.26 * (t * 18.0).min(1.0) * ((0.88 - t) * 4.0).clamp(0.0, 1.0) });
    HOWL: 3.0, 0.7, 2.4, |m| for (from, low) in [(0.0, 62.0), (0.35, 83.0), (0.8, 55.0)] { m.each(from, move |t, n| { let p = TAU * (low * t + 10.0 * (t * 0.9).min(1.4)) + 1.8 * (TAU * 3.1 * t).sin(); ((p.sin() + 0.7 * (2.0 * p).sin() + 0.5 * (3.0 * p).sin() + n * 0.4) * 1.5).tanh() * 0.17 * (t * 2.0).min(1.0) * ((2.1 - t) * 1.4).clamp(0.0, 1.0) }); };
    BITE: 0.35, 0.2, 0.4, |m| { m.strike(0.0, 0.5, &[(130.0, 0.8, 30.0)]); for i in 0..4 { m.sweep(0.02 + i as f32 * 0.045, |t| 0.6 * (-t * 60.0).exp(), |_| 1500.0 - i as f32 * 240.0, 0.6); } };
    CURED: 1.6, 0.5, 1.6, |m| { m.sweep(0.0, |t| 0.35 * (-t * 14.0).exp(), |t| (4200.0 - 3000.0 * t).max(600.0), 0.5); for (i, n) in [-12.0, 0.0, 7.0, 11.0, 14.0].into_iter().enumerate() { m.bell(0.15 + i as f32 * 0.11, semis(n), 0.18, 2.6); } };
    // What looters call out.
    BAGS: 1.35, 0.25, 0.6, |m| talk(m, GIVE_ME_YOUR_BAGS, &[165.0, 190.0, 185.0, 250.0, 215.0, 140.0], 0.75);
    PEACE: 0.95, 0.25, 0.6, |m| talk(m, DONT_SHOOT, &[215.0, 270.0, 250.0, 330.0, 240.0], 0.15);
    GRUNT: 0.4, 0.3, 0.6, |m| m.each(0.0, |t, n| { let p = TAU * (150.0 * t - 90.0 * t * t); ((p.sin() + 0.7 * (2.0 * p).sin() + 0.4 * (3.0 * p).sin() + n * 0.5) * 1.4).tanh() * 0.36 * (t * 50.0).min(1.0) * (-t * 9.0).exp() });
    // Steel on steel, and the engine of a van that has had enough.
    DRILL: 1.0, 0.3, 0.5, |m| { m.each(0.0, |t, n| { let p = TAU * (310.0 + 30.0 * (TAU * 9.0 * t).sin()) * t; ((p.sin() + 0.6 * (2.7 * p).sin() + n * 0.8) * 1.6).tanh() * 0.26 * (t * 20.0).min(1.0) * ((1.0 - t) * 12.0).min(1.0) }); };
    COUGH: 0.7, 0.35, 0.7, |m| for at in [0.0, 0.16, 0.38] { m.sweep(at, |t| 0.7 * (-t * 17.0).exp(), |t| 420.0 - 500.0 * t, 0.7); m.strike(at, 0.5, &[(68.0, 1.0, 18.0), (131.0, 0.5, 22.0)]); };
    CLONK: 0.6, 0.35, 0.7, |m| { m.strike(0.0, 0.6, &[(120.0, 0.9, 16.0), (310.0, 0.5, 20.0), (840.0, 0.25, 30.0)]); m.sweep(0.02, |t| 0.3 * (-t * 14.0).exp(), |_| 900.0, 0.6); };
    // A boot, a lock that gives way, and the door against the wall.
    KICK: 0.7, 0.35, 0.6, |m| { m.strike(0.0, 0.8, &[(88.0, 1.0, 20.0), (190.0, 0.6, 26.0), (410.0, 0.35, 34.0)]); m.sweep(0.0, |t| 0.8 * (-t * 34.0).exp(), |_| 1300.0, 0.6); for i in 0..4 { m.sweep(0.03 + i as f32 * 0.028, |t| 0.4 * (-t * 70.0).exp(), |_| 2600.0 - i as f32 * 420.0, 0.5); } m.strike(0.24, 0.45, &[(130.0, 0.9, 24.0), (270.0, 0.5, 30.0)]); };
// A small dry click, as of a switch: one on every option one comes to, a fuller one (down, and up again) on what is chosen.
    MOVE: 0.05, 0.04, 0.1, |m| { m.sweep(0.0, |t| 0.95 * (-t * 620.0).exp(), |_| 4200.0, 0.5); m.strike(0.0, 0.34, &[(2350.0, 0.8, 230.0), (760.0, 0.6, 170.0)]); };
    DRIP: 0.06, 0.2, 0.3, |m| m.strike(0.0, 0.18, &[(900.0, 0.7, 70.0), (1800.0, 0.2, 90.0)]);
    ACCEPT: 0.10, 0.06, 0.15, |m| { m.sweep(0.0, |t| 1.3 * (-t * 420.0).exp(), |_| 3400.0, 0.5); m.strike(0.0, 0.55, &[(1750.0, 0.7, 150.0), (520.0, 0.8, 110.0)]); m.sweep(0.042, |t| 0.8 * (-t * 620.0).exp(), |_| 4600.0, 0.5); m.strike(0.042, 0.32, &[(2600.0, 0.7, 210.0)]); };
    BACK: 0.09, 0.06, 0.15, |m| { m.sweep(0.0, |t| 1.1 * (-t * 420.0).exp(), |_| 2200.0, 0.5); m.strike(0.0, 0.50, &[(1150.0, 0.7, 150.0), (380.0, 0.8, 100.0)]); };
    DENY: 0.25, 0.3, 0.4, |m| m.strike(0.0, 0.4, &[(104.0, 0.8, 18.0), (111.0, 0.7, 18.0)]);
}

const TOWN: usize = 0;
const FLAMES: usize = 1;
const ENGINE: usize = 2;
const HEART: usize = 3;
pub static HUMS: &[Noise] = &[
    // A city that does not sleep: far traffic, a train, a siren that is not for you.
    Noise { seconds: 14.0, wet: 0.0, tail: 0.0, make: |m| {
        m.sweep(0.0, |t| 0.16 + 0.05 * (TAU * t / 7.0).sin(), |t| 190.0 + 60.0 * (TAU * t / 14.0).sin(), 0.8);
        m.sweep(0.0, |t| 0.05 + 0.04 * (TAU * t / 3.5).sin(), |t| 700.0 + 260.0 * (TAU * t / 7.0).cos(), 0.6);
        m.each(3.0, |t, _| (TAU * (610.0 * t + 95.0 / TAU / 0.35 * (TAU * 0.35 * t).sin())).sin() * 0.012 * (t * 0.5).min(1.0) * (6.0 - t).clamp(0.0, 1.0));
    } },
    Noise { seconds: 2.0, wet: 0.0, tail: 0.0, make: |m| { m.sweep(0.0, |t| 0.8 + 0.15 * (TAU * 5.5 * t).sin(), |t| 620.0 + 220.0 * (TAU * 1.5 * t).sin(), 0.7); m.sweep(0.0, |_| 0.4, |_| 170.0, 0.8); } },
    Noise { seconds: 1.0, wet: 0.0, tail: 0.0, make: |m| m.each(0.0, |t, n| { let p = TAU * 31.0 * t; ((p.sin() + 0.6 * (2.0 * p).sin() + 0.3 * (3.0 * p).sin() + 0.15 * n) * 1.4).tanh() * 0.3 }) },
    Noise { seconds: 1.0, wet: 0.0, tail: 0.0, make: |m| { m.strike(0.0, 0.9, &[(54.0, 1.0, 14.0)]); m.strike(0.26, 0.6, &[(48.0, 1.0, 16.0)]); } },
];

/// What is heard in the menus: a recording the maker of this game brought along.
pub(crate) static MENU_RECORD: &[u8] = include_bytes!("../music/measured_ostinato.ogg");
/// Only there, and for whoever gets out with what they have: in the city there is music in a fight alone.
const MENU_SONG: usize = 0;
/// A fight is over when there was none for so long.
const CALMS_SECONDS: f32 = 7.0;

/// What is played now: in a raid or not, how one's own ended, and the song of the fight there is.
fn song(raid: bool, end: Option<End>, fight: Option<usize>) -> usize {
    match end {
        _ if !raid => MENU_SONG,
        Some(End::Out) => MENU_SONG,
        _ => fight.unwrap_or(SILENCE),
    }
}

/// The one song that is not made here.
pub fn records(mut speaker: ResMut<Speaker>) {
    speaker.learn_record(MENU_SONG, MENU_RECORD);
}

pub static SONGS: &[Song] = &[
    // (Its notes are only the stand-in for the recording.)
    Song {
        name: "MEASURED OSTINATO", bpm: 86.0, key: 45, scale: DORIAN, chords: [1, 1, 4, 4, 6, 7, 1, 1],
        tune: ["a---5-7-", "a-----c-", "b---a-6-", "4-------", "a---c---", "b---d-b-", "a-------", "----5-7-"],
        lead: Lead::Pluck, arp: [0, 2, 4, 6, 4, 2, 5, 2], arp_voice: Lead::Bell, beat: Beat::Trap, grit: 0.35, seed: 51, pad: Pad::Warm, swing: 0.3, ..PLAIN
    },
    Song {
        name: "LAST VAN OUT", bpm: 126.0, key: 40, scale: PHRYGIAN, chords: [1, 1, 2, 1, 1, 7, 2, 1],
        tune: ["a.a.5.a.", "a.b.a---", "b.b.d.b.", "a---5---", "a.a.c.a.", "7.7.b.7.", "d.c.b.c.", "a-------"],
        lead: Lead::Saw, arp: [0, 0, 4, 0, 2, 0, 5, 4], arp_voice: Lead::Square, beat: Beat::Break, grit: 0.75, pump: true, seed: 53, pad: Pad::Organ,
        other: Some(([6, 7, 1, 2], ["c.c.e.c.", "d.d.f.d.", "e-c-a---", "b-------"])), ..PLAIN
    },
    // By day shift and by night: seven for fights in the street, no two with the same beat and the same tune.
    Song {
        name: "HOT PAVEMENT", bpm: 104.0, key: 43, scale: DORIAN, chords: [1, 1, 4, 4, 1, 1, 5, 4],
        tune: ["a..ac.a.", "..5.7.a.", "d..df.d.", "..c.a.7.", "a..ac.e.", "..d.c.a.", "b..b.d.b", "a.7.5..."],
        lead: Lead::Brass, arp: [0, 3, 0, 4, 0, 3, 6, 4], arp_voice: Lead::Organ, beat: Beat::Funk, grit: 0.7, seed: 61, pad: Pad::Organ, swing: 0.22,
        other: Some(([6, 7, 1, 1], ["c---a-c-", "d---b-d-", "e-d-c-a-", "a---...."])), ..PLAIN
    },
    Song {
        name: "NINE MILLIMETERS", bpm: 142.0, key: 41, scale: HARMONIC, chords: [1, 1, 6, 5, 1, 1, 4, 5],
        tune: ["a-----c-", "b-a-7-a-", "c-----a-", "7---5---", "a-----e-", "d-c-b-c-", "d---f---", "e-----7-"],
        lead: Lead::Bell, arp: [0, 2, 4, 2, 7, 4, 2, 4], arp_voice: Lead::Pluck, beat: Beat::Trap, grit: 0.85, seed: 62, pad: Pad::Choir,
        other: Some(([6, 7, 1, 5], ["c-c-e---", "d-d-f---", "e-g-e-c-", "b---7---"])), ..PLAIN
    },
    Song {
        name: "RED LIGHT RUN", bpm: 132.0, key: 45, scale: MINOR, chords: [1, 6, 3, 7, 1, 6, 4, 5],
        tune: ["a-a-c-e-", "--c-a---", "g-g-e-c-", "--d-b---", "a-a-c-e-", "--f-e-c-", "d-f-a---", "--e-b---"],
        lead: Lead::Saw, arp: [0, 4, 7, 4, 2, 4, 7, 9], arp_voice: Lead::Saw, beat: Beat::Wave, grit: 0.6, pump: true, seed: 63, pad: Pad::Warm,
        other: Some(([4, 7, 3, 6], ["f---d-f-", "g---d-b-", "e-g-c---", "c-e-a---"])), ..PLAIN
    },
    Song {
        name: "ROLL THE SHUTTERS", bpm: 118.0, key: 38, scale: PHRYGIAN, chords: [1, 1, 1, 2, 1, 1, 7, 2],
        tune: ["a.......", "a...b.a.", "a.......", "7...5...", "a.......", "c...b.a.", "7.7.....", "b.b.a..."],
        lead: Lead::Square, arp: [0, 0, 0, 1, 0, 0, 4, 3], arp_voice: Lead::Marimba, beat: Beat::Factory, grit: 1.0, pump: true, seed: 64, pad: Pad::Glass,
        other: Some(([1, 2, 1, 7], ["e.e.d.e.", "f.f.e.d.", "e.c.a...", "7.b....."])), ..PLAIN
    },
    Song {
        name: "GETAWAY ON STRINGS", bpm: 112.0, key: 40, scale: HARMONIC, chords: [1, 4, 1, 5, 1, 4, 5, 1],
        tune: ["a-c-e-c-", "d-f-a-f-", "e-d-c-b-", "7---b---", "a-c-e-g-", "f-e-d-c-", "b-d-7-b-", "a-------"],
        lead: Lead::String, arp: [0, 4, 2, 4, 7, 4, 2, 4], arp_voice: Lead::String, beat: Beat::Drums, grit: 0.5, seed: 65, pad: Pad::Warm,
        other: Some(([6, 3, 4, 5], ["c-----e-", "g-e-c---", "f-----d-", "e-7-----"])), ..PLAIN
    },
    Song {
        name: "BAGS FULL", bpm: 122.0, key: 42, scale: DORIAN, chords: [1, 4, 1, 4, 3, 4, 7, 1],
        tune: ["..a.c.a.", "..d.f.d.", "e...c.a.", "..f.d.c.", "..c.e.c.", "..d.f.a.", "g.f.d.b.", "a......."],
        lead: Lead::Pluck, arp: [0, 7, 0, 4, 0, 7, 2, 4], arp_voice: Lead::Chip, beat: Beat::House, grit: 0.65, pump: true, seed: 66, pad: Pad::Glass, swing: 0.1,
        other: Some(([6, 7, 1, 1], ["c-e-c-e-", "d-f-d-f-", "e---a---", "--e-c-a-"])), ..PLAIN
    },
    // Where the dead are: slow and low.
    Song {
        name: "NOBODY HOME", bpm: 92.0, key: 36, scale: PHRYGIAN, chords: [1, 1, 2, 2, 1, 1, 7, 2],
        tune: ["a-------", "----b-a-", "b-------", "----d-b-", "a---e---", "d-c-b---", "7-------", "b---a---"],
        lead: Lead::Organ, arp: [0, 4, 1, 4, 0, 4, 3, 1], arp_voice: Lead::Bell, beat: Beat::Half, grit: 0.9, seed: 67, pad: Pad::Choir,
        other: Some(([6, 2, 7, 1], ["c---a---", "b---f---", "d---7---", "a-------"])), ..PLAIN
    },
    Song {
        name: "THEY KEEP COMING", bpm: 150.0, key: 38, scale: HARMONIC, chords: [1, 1, 5, 5, 6, 6, 4, 5],
        tune: ["a.a.a.c.", "b.a.7...", "b.b.b.d.", "c.b.7...", "c.c.c.e.", "d.c.a...", "f.e.d.c.", "b.7.b..."],
        lead: Lead::Square, arp: [0, 2, 4, 7, 4, 2, 4, 2], arp_voice: Lead::Chip, beat: Beat::Break, grit: 0.9, pump: true, seed: 68, pad: Pad::Choir,
        other: Some(([1, 2, 4, 5], ["e-----c-", "f-----d-", "a-f-d-f-", "e---7---"])), ..PLAIN
    },
    // For whoever has more health than all the others.
    Song {
        name: "THE BIG ONE", bpm: 138.0, key: 37, scale: HARMONIC, chords: [1, 1, 6, 6, 4, 4, 5, 5],
        tune: ["a---a-c-", "b-a-e---", "c---c-e-", "d-c-a---", "f---f-a-", "g-f-d---", "e---b-d-", "e-------"],
        lead: Lead::Brass, arp: [0, 0, 7, 0, 4, 0, 7, 9], arp_voice: Lead::Saw, beat: Beat::Trance, grit: 1.0, pump: true, seed: 69, pad: Pad::Choir,
        other: Some(([6, 7, 1, 5], ["c-e-g-e-", "d-f-a-f-", "e-----c-", "b-----7-"])), ..PLAIN
    },
];

/// The songs for a fight in the street, where the dead are, and against a boss, by their place in [`SONGS`].
const STREET: &[usize] = &[1, 2, 3, 4, 5, 6, 7];
const DEAD: &[usize] = &[8, 9, 7];
const BOSS: &[usize] = &[10];
/// A fight that goes on for so long gets another song.
const LONG_SECONDS: f32 = 100.0;

/// Another one of these, and not the one that was heard last if there is a choice.
fn another(of: &[usize], last: usize, dice: u64) -> usize {
    let fresh: Vec<usize> = of.iter().copied().filter(|n| *n != last).collect();
    fresh.get(dice as usize % fresh.len().max(1)).copied().unwrap_or(last)
}

fn shot(speaker: &mut Speaker, fire: &Fire, mine: bool) {
    let g = gun(fire.arm.gun);
    let sound = match (g.load, g.looks()) {
        (Load::Flame, _) => return,
        (Load::Grenade, _) => S::THUMP,
        (Load::Rocket, _) => S::WHOOSH,
        (_, "SHOTGUN") => S::BLAST,
        (_, "MARKSMAN RIFLE" | "REVOLVER") => S::HEAVY,
        (_, "SMG" | "MACHINE PISTOL" | "MINIGUN") => S::SMG,
        (_, "PISTOL") => S::PISTOL,
        _ => S::RIFLE,
    };
    // A suppressor is heard, or rather is not.
    let hush = (fire.arm.stats().loud_metres / g.loud_metres).clamp(0.3, 1.0);
    let pitch = (0.94 + (fire.seed % 13) as f32 * 0.01) * (2.0 - hush);
    let at = Vec3::new(fire.at.x, 1.0, fire.at.y);
    if mine { speaker.play_as(sound as usize, 0.75 * hush, pitch) } else { speaker.at(sound as usize, at, 0.85 * hush, pitch) }
}

#[derive(Default)]
pub struct Memo {
    /// How long the fight still sounds on.
    hot: f32,
    /// Its song, for how long it has been heard, and the one that comes next.
    fight: usize,
    heard: f32,
    next: Option<usize>,
    flame: f32,
    tick: f32,
    /// Until the next of the dead is heard.
    groan: f32,
    beat: f32,
}

pub fn play(r: Res<Round>, scene: Res<Scene>, room: Res<Room>, mut speaker: ResMut<Speaker>, mut shakes: ResMut<Shakes>, time: Res<Time>, mut memo: Local<Memo>) {
    let (m, dt, me) = (&mut *memo, time.delta_secs(), &r.me);
    speaker.quiet();
    // (From above all is some way off; from one's own eyes it is near, and has walls around it.)
    let indoors = room.playing() && r.indoors();
    speaker.carry = if indoors { 6.0 } else { 11.0 };
    if scene.zip {
        speaker.play_as(S::ZIP as usize, 1.7, 1.0);
    }
    if let Some(best) = scene.reveal {
        speaker.play([S::FLOP, S::NICE, S::GREAT, S::SUPERB, S::WONDER][best as usize] as usize);
        shakes.0.push((0.2 + 0.18 * best as u8 as f32, 0.25));
    }
    (speaker.song, speaker.drive) = (song(room.playing(), me.end, None), 1.0);
    if !room.playing() {
        // (Behind brick, when the hideout is shown.)
        speaker.hum(TOWN, if scene.homeward { 0.10 } else { 0.25 }, if scene.homeward { 0.7 } else { 1.0 });
        return;
    }
    if r.city.ride > 0.0 {
        m.hot = 0.0;
        speaker.hum(ENGINE, ride::engine(r.rode) * 0.9, 1.0 + 0.9 * ride::engine(r.rode));
        for cue in ride::cues(r.rode_before, r.rode) {
            let (sound, volume, rumble) = match cue {
                Cue::Go => (S::HORN, 0.5, 0.4),
                Cue::Cough => (S::COUGH, 0.9, 0.6),
                Cue::Bang => (S::BOOM, 0.6, 0.9),
                Cue::Door => (S::CLONK, 0.8, 0.2),
            };
            speaker.play_as(sound as usize, volume, 1.0);
            shakes.0.push((rumble, 0.2));
        }
        return;
    }
    if let Some((way, t)) = me.home.filter(|_| r.watched().1.is_none()) {
        let engine = home::engine(way, t);
        speaker.hum(ENGINE, engine * 0.9, 1.0 + 0.9 * engine);
        // (One's own steps: hard on the ladder, and wide in the tunnel.)
        let steps = |t: f32| home::steps(way, t).floor();
        if steps(t) > steps(r.home_before) && t - r.home_before < 1.0 {
            speaker.play_as(S::STEP as usize, 0.45, 0.85 + 0.12 * (steps(t) % 2.0));
        }
        for cue in home::cues(way, r.home_before, t).take(if t - r.home_before < 1.0 { usize::MAX } else { 0 }) {
            let (sound, volume, pitch, rumble) = match cue {
                home::Cue::Go => (S::AWAY, 0.8, 1.0, 0.4),
                home::Cue::Gate => (S::CLONK, 0.9, 0.7, 0.3),
                home::Cue::Door => (S::CLONK, 0.7, 1.2, 0.2),
                home::Cue::Hatch => (S::CLONK, 0.9, 0.9, 0.3),
                home::Cue::Drip => (S::DRIP, 0.7, 1.7, 0.0),
                home::Cue::Stows => (S::RUSTLE, 0.9, 0.85, 0.15),
            };
            speaker.play_as(sound as usize, volume, pitch);
            shakes.0.push((rumble, 0.15));
        }
        return;
    }
    let ground = |p: Vec2| Vec3::new(p.x, 1.0, p.y);
    let fought = r.city.bodies.iter().any(|b| b.mood == Mood::Fights && b.at.distance(me.at) < 26.0);
    let leaves = me.busy == Busy::Leave;
    m.hot = if fought { CALMS_SECONDS } else { (m.hot - dt).max(0.0) };
    let boss = r.city.bodies.iter().any(|b| b.kind == crate::city::Kind::Boss && b.mood != Mood::Dead && b.at.distance(me.at) < 40.0);
    let list = if boss { BOSS } else if r.city.outbreak() { DEAD } else { STREET };
    let dice = (time.elapsed_secs_f64() * 1000.0) as u64 ^ r.place.seed;
    let next = *m.next.get_or_insert_with(|| another(list, m.fight, dice));
    // (Somebody large came along, or it is another district: then something else is called for.)
    if !list.contains(&next) {
        m.next = Some(another(list, m.fight, dice));
    }
    if m.hot <= 0.0 {
        m.heard = f32::MAX;
    } else if m.heard > LONG_SECONDS || boss != BOSS.contains(&m.fight) && m.heard > CALMS_SECONDS {
        (m.fight, m.heard, m.next) = (m.next.unwrap_or(next), 0.0, None);
    } else {
        m.heard += dt;
    }
    speaker.soon = m.next;
    speaker.song = song(true, me.end, (m.hot > 0.0).then_some(m.fight));
    speaker.hum(TOWN, if indoors { 0.14 } else { 0.55 }, if indoors { 0.7 } else { 1.0 });
    let van = r.place.exits.iter().filter(|e| e.way == Way::Van).map(|e| e.at.distance(me.at)).fold(f32::MAX, f32::min);
    speaker.hum(ENGINE, (1.0 - van / 22.0).max(0.0).powi(2) * 0.5, if leaves { 1.0 + me.done * 0.6 } else { 1.0 });
    let health = me.health / me.perks.health;
    speaker.hum(HEART, if me.state == State::Gone { 0.0 } else { ((0.35 - health) * 3.0).clamp(0.0, 1.0) }, 1.1 + (0.35 - health).max(0.0));

    // Shots, one's own first.
    for fx in &r.fx {
        if let Fx::Fire(fire) = fx {
            shot(&mut speaker, fire, true);
            let g = gun(fire.arm.gun);
            shakes.0.push(((0.12 + g.kick * 6.0 + g.damage * g.pellets as f32 * 0.002).min(1.0), 0.07));
            m.flame = if g.load == Load::Flame { 0.14 } else { m.flame };
        }
    }
    for news in &r.news {
        match news {
            News::Fire(who, fire) if *who != Who::Player(room.me) => {
                shot(&mut speaker, fire, false);
                if gun(fire.arm.gun).load == Load::Flame && fire.at.distance(me.at) < 16.0 {
                    m.flame = 0.12;
                }
            }
            News::Shatter(tile) if r.place.in_house(r.place.middle_of(*tile as usize)) => {
                let at = r.place.middle_of(*tile as usize);
                speaker.at(S::KICK as usize, ground(at), 1.1, 0.92 + (tile % 5) as f32 * 0.04);
                shakes.0.push(((1.0 - at.distance(me.at) / 6.0).max(0.0) * 0.7, 0.15));
            }
            News::Shatter(tile) => speaker.at(S::GLASS as usize, ground(r.place.middle_of(*tile as usize)), 0.6, 0.9 + (tile % 7) as f32 * 0.04),
            News::Died { at, kind: Some(kind), .. } if kind.is_dead() => speaker.at(S::GROAN as usize, ground(*at), 0.9, 1.5 + (at.x.fract() * 0.3).abs()),
            News::Died { who, at, kind: Some(kind), .. } if *who != Who::Player(room.me) => speaker.at(if *kind == crate::city::Kind::Folk { S::CRY } else { S::GRUNT } as usize, ground(*at), 0.8, 0.85 + (at.x.fract() * 0.3).abs()),
            News::Nest(at, _) => {
                speaker.at(S::BOOM as usize, ground(*at), 1.1, 0.7);
                speaker.at(S::HOWL as usize, ground(*at), 1.0, 0.75);
                shakes.0.push(((1.0 - at.distance(me.at) / 24.0).max(0.0), 0.5));
            }
            News::Horde => {
                speaker.play_as(S::HOWL as usize, 1.0, 1.0);
                shakes.0.push((0.5, 0.6));
            }
            News::Bite(at) => speaker.at(S::BITE as usize, ground(*at), 0.8, 0.9 + (at.y.fract() * 0.25).abs()),
            News::Turned(_) => speaker.play_as(S::HOWL as usize, 0.8, 1.35),
            News::Says(id, shout) => {
                if let Some(b) = r.city.bodies.iter().find(|b| b.id == *id) {
                    // (Everybody has a voice of their own.)
                    speaker.at(if *shout == Shout::Bags { S::BAGS } else { S::PEACE } as usize, ground(b.at), 1.3, 0.90 + (id % 6) as f32 * 0.045);
                }
            }
            News::Cured(_, at, _) => speaker.at(S::CURED as usize, ground(*at), 1.0, 1.0),
            News::Hunt => speaker.play_as(S::ALARM as usize, 0.7, 1.0),
            News::Alarm => speaker.at(S::ALARM as usize, ground(r.place.vault.door_at), 1.2, 1.5),
            News::Step => speaker.play_as(S::FINE as usize, 0.7, 1.0),
            News::Gone(at) => speaker.at(S::AWAY as usize, ground(*at), 0.8, 1.0),
            _ => {}
        }
    }
    m.flame -= dt;
    speaker.hum(FLAMES, if m.flame > 0.0 { 0.8 } else { 0.0 }, 1.0);
    // People who run for their lives are heard now and then.
    m.tick -= dt;
    if m.tick < 0.0 {
        m.tick = 1.7;
        if let Some(b) = r.city.bodies.iter().filter(|b| b.mood == Mood::Flees).min_by(|a, b| a.at.distance(me.at).total_cmp(&b.at.distance(me.at))) {
            speaker.at(SCREAMS[b.id as usize % SCREAMS.len()] as usize, ground(b.at), 0.55, 0.88 + (b.id % 7) as f32 * 0.045);
        }
    }
    // A nest beats like a heart, through walls.
    m.beat -= dt;
    if m.beat < 0.0 {
        const HEARD_METRES: f32 = 26.0;
        m.beat = 1.15;
        if let Some(b) = r.city.nests().filter(|b| b.at.distance(me.at) < HEARD_METRES).min_by(|a, b| a.at.distance(me.at).total_cmp(&b.at.distance(me.at))) {
            speaker.at(S::FLESH as usize, ground(b.at), 1.0, 0.45);
        }
    }
    // The dead are heard before they are seen: the nearer and the more of them, the oftener.
    m.groan -= dt;
    if m.groan < 0.0 {
        const HEARD_METRES: f32 = 24.0;
        let mut dead: Vec<_> = r.city.bodies.iter().filter(|b| b.kind.is_dead() && b.mood != Mood::Dead && b.at.distance(me.at) < HEARD_METRES).collect();
        m.groan = (3.4 / (1.0 + 0.45 * dead.len() as f32)).max(0.45);
        dead.sort_by(|a, b| a.at.distance(me.at).total_cmp(&b.at.distance(me.at)));
        if let Some(b) = dead.get((time.elapsed_secs() * 7.3) as usize % dead.len().clamp(1, 4)) {
            let runs = b.kind == crate::city::Kind::Runner && b.mood == Mood::Fights;
            speaker.at(if runs { S::SHRIEK } else { S::GROAN } as usize, ground(b.at), if b.mood == Mood::Fights { 0.75 } else { 0.5 }, 0.82 + (b.id % 9) as f32 * 0.05);
        }
    }
    for l in &r.landed {
        if l.shot.burst_metres > 0.0 {
            speaker.at(S::BOOM as usize, ground(l.at), 1.3, 0.95 + l.at.x.fract().abs() * 0.12);
            let near = (1.0 - l.at.distance(me.at) / 16.0).max(0.0);
            shakes.0.push((near, 0.4));
        } else if l.shot.load == Load::Bullet {
            match l.hit {
                Hit::Hard => speaker.at(S::WALL as usize, ground(l.at), 0.35, 0.8 + l.at.y.fract().abs() * 0.5),
                Hit::Someone(_) => speaker.at(S::FLESH as usize, ground(l.at), 0.5, 1.0),
                Hit::Spent => {}
            }
        }
    }
    for fx in &r.fx {
        let (sound, volume, pitch) = match fx {
            Fx::Click => (S::CLICK, 0.7, 1.0),
            Fx::Reload => (S::MAGOUT, 0.7, 1.0),
            Fx::Loaded => (S::MAGIN, 0.8, 1.0),
            Fx::Draw => (S::DRAW, 0.7, 1.0),
            Fx::Holsters => (S::DRAW, 0.6, 0.7),
            Fx::Hurt { amount, .. } => {
                shakes.0.push(((amount * 0.03).clamp(0.25, 1.0), 0.18));
                (S::HURT, 0.8, 1.0)
            }
            Fx::Struck(false) => (S::TICK, 0.5, 1.0),
            Fx::Struck(true) => (S::KILL, 0.7, 1.0),
            Fx::Found(Loot::Bag(r)) => (if *r >= Rarity::Legendary { S::GOLD } else if *r >= Rarity::Rare { S::FINE } else { S::COMMON }, 0.8, 1.0),
            Fx::Found(Loot::Ammo) => (S::AMMO, 0.8, 1.0),
            Fx::Found(Loot::Medkit | Loot::Bandage) => (S::RUSTLE, 0.9, 1.2),
            Fx::Found(Loot::Goods(_)) => (S::COINS, 0.7, 1.0),
            Fx::Found(Loot::Key) => (S::GOLD, 0.8, 1.2),
            Fx::Laid(_) => (S::RUSTLE, 0.9, 0.8),
            Fx::Picks => (S::MOVE, 0.8, 1.0),
            Fx::Pins(on) => (S::CLICK, 0.9, if *on { 1.3 } else { 0.8 }),
            Fx::Drills => (S::CLONK, 0.8, 1.0),
            Fx::Done => (S::LEVEL, 1.0, 1.1),
            Fx::Onward(_) => (S::AWAY, 0.9, 1.0),
            Fx::Found(Loot::Nothing) => (S::RUSTLE, 0.5, 0.8),
            Fx::Found(Loot::Cure | Loot::Dose) => (S::HEALED, 0.8, 1.3),
            Fx::LaidExtra(_) => (S::COINS, 0.7, 0.7),
            Fx::Cures => (S::CLICK, 0.9, 1.6),
            Fx::Cured => (S::CURED, 1.0, 1.0),
            Fx::Infected(n) => (S::HOWL, 0.5, 1.5 - 0.2 * *n as f32),
            Fx::Cleansed => (S::CURED, 0.9, 1.1),
            Fx::Eased => (S::HEALED, 0.8, 1.25),
            Fx::Turned => (S::DEAD, 1.0, 0.8),
            Fx::Inside(true) => (S::CLONK, 0.8, 0.8),
            Fx::Inside(false) => (S::CLONK, 0.7, 1.15),
            Fx::Light(on) => (S::CLICK, 0.6, if *on { 1.5 } else { 1.2 }),
            Fx::Asks => (S::ACCEPT, 0.9, 1.0),
            Fx::Declined => (S::BACK, 0.9, 1.0),
            Fx::Full | Fx::Locked | Fx::Held(_) | Fx::Useless(_) => (S::DENY, 1.0, 1.0),
            Fx::Healed | Fx::Raised => (S::HEALED, 0.8, 1.0),
            Fx::Step(_) => (S::LEVEL, 0.9, 1.25),
            Fx::Level(_) => (S::LEVEL, 0.9, 1.0),
            Fx::Calls if me.at_exit(&r.place).is_some_and(|i| r.place.exits[i].way == Way::Sewer) => (S::CLONK, 0.8, 1.0),
            Fx::Calls => (S::HORN, 0.8, 1.0),
            Fx::Out => (S::CLONK, 1.0, 0.8),
            Fx::Dead | Fx::Falls => (S::DEAD, 1.0, 1.0),
            Fx::Foot(runs) => (S::STEP, if *runs { 0.42 } else { 0.22 }, 0.92 + (me.walked * 0.37).fract() * 0.16),
            Fx::Wronged(..) => (S::DENY, 1.0, 0.7),
            Fx::Xp(_) | Fx::Fire(_) | Fx::Emptied => continue,
        };
        speaker.play_as(sound as usize, volume, pitch);
    }
    if me.busy == Busy::Drill && (me.done * me.needs).fract() < dt {
        speaker.play_as(S::DRILL as usize, 0.8, 0.95 + me.done * 0.25);
        shakes.0.push((0.3, 0.5));
    }
    // Hands in a drawer.
    if matches!(me.busy, Busy::Search(_)) && (me.done * 6.0).fract() < dt * 3.0 {
        speaker.play_as(S::RUSTLE as usize, 0.5, 0.9 + me.done * 0.3);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `SOUNDS=dir cargo test -p duffel --lib no_sound` also writes them there, to be listened to.
    #[test]
    fn no_sound_is_silent_or_broken() {
        let dir = std::env::var("SOUNDS").ok();
        for (i, noise) in SOUNDS.iter().enumerate() {
            let mut m = Mix::new(noise.seconds);
            (noise.make)(&mut m);
            let loudest = m.out.iter().fold(0.0f32, |a, s| a.max(s.abs()));
            assert!(m.out.iter().all(|s| s.is_finite()) && loudest > 0.02, "sound {i}: {loudest}");
            if let Some(dir) = &dir {
                let wet = oz_arcade::sfx::space(&m.out, noise.wet, noise.tail);
                std::fs::write(format!("{dir}/{i:03}.wav"), oz_arcade::song::wav(&wet, 2)).unwrap();
            }
        }
    }

    #[test]
    fn a_better_bag_sounds_for_longer() {
        let long = [S::FLOP, S::NICE, S::GREAT, S::SUPERB, S::WONDER].map(|s| SOUNDS[s as usize].seconds);
        assert!(long.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn the_menu_song_is_for_the_menu_and_for_who_got_out() {
        assert_eq!(song(false, None, None), MENU_SONG);
        assert_eq!((song(true, None, None), song(true, None, Some(3))), (SILENCE, 3));
        assert_eq!((song(true, Some(End::Dead), None), song(true, Some(End::Out), Some(3))), (SILENCE, MENU_SONG));
    }

    #[test]
    fn no_fight_sounds_like_the_one_before() {
        for list in [STREET, DEAD, BOSS] {
            assert!(list.iter().all(|n| *n != MENU_SONG && *n < SONGS.len()));
            for (last, dice) in list.iter().flat_map(|n| (0..20).map(move |d| (*n, d))) {
                let next = another(list, last, dice);
                assert!(list.contains(&next) && (next != last || list.len() == 1));
            }
        }
    }
}
