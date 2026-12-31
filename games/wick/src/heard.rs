//! What WICK sounds like. Every sound is a recipe: struck tones and moving noise.

use crate::{
    house::{End, News},
    round::Round,
    loose::Noise as Hit,
    scene::Scene,
    small::{Mood, loudness},
    walker::{Fall, Fx, METRES_PER_STEP},
};
use bevy::platform::collections::HashMap;
use oz_arcade::{
    controls::Shakes,
    game::Noise,
    prelude::*,
    song::{Beat, HARMONIC, Lead, PLAIN, Pad, Song},
};
use oz_arcade::sfx::Mix;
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
    // Loose things: wood, glass, tin, and what hardly makes a sound.
    KNOCK: 0.5, 0.35, 0.6, |m| { m.strike(0.0, 0.7, &[(212.0, 0.8, 34.0), (457.0, 0.5, 46.0), (893.0, 0.25, 70.0)]); m.strike(0.045, 0.22, &[(236.0, 0.8, 44.0), (520.0, 0.4, 60.0)]); };
    CLINK: 0.7, 0.4, 0.8, |m| { m.strike(0.0, 0.42, &[(2140.0, 0.7, 17.0), (3390.0, 0.5, 24.0), (5210.0, 0.25, 36.0), (690.0, 0.3, 60.0)]); m.strike(0.07, 0.12, &[(2190.0, 0.7, 26.0), (3480.0, 0.4, 34.0)]); };
    CLANG: 1.0, 0.45, 0.9, |m| { m.strike(0.0, 0.42, &[(530.0, 0.7, 11.0), (1187.0, 0.6, 14.0), (1960.0, 0.4, 20.0), (2870.0, 0.3, 28.0)]); m.strike(0.09, 0.14, &[(548.0, 0.6, 18.0), (1230.0, 0.5, 22.0)]); };
    THUD: 0.3, 0.25, 0.5, |m| { m.strike(0.0, 0.6, &[(118.0, 0.9, 36.0), (241.0, 0.3, 52.0)]); m.sweep(0.0, |t| 0.25 * (-t * 50.0).exp(), |_| 700.0, 0.8); };
    // Her: a step that the floor feels, the tune she hums without a mouth, and what she says when she sees somebody.
    STOMP: 1.2, 0.5, 1.6, |m| { m.strike(0.0, 1.0, &[(41.0, 1.0, 7.0), (63.0, 0.6, 10.0), (152.0, 0.3, 26.0)]); m.sweep(0.12, |t| 0.18 * (t * 9.0).min(1.0) * (-t * 6.0).exp(), |t| 900.0 - 500.0 * t, 0.7); };
    HUMS: 6.0, 0.7, 2.6, |m| for (from, long, n) in [(0.0, 1.5, -9.0), (1.4, 0.9, -8.0), (2.2, 1.7, -12.0), (3.8, 2.1, -15.0)] { m.each(from, move |t, noise| {
        if t > long { return 0.0; }
        let hz = semis(n) * (1.0 + 0.012 * (TAU * 5.1 * t).sin() - 0.05 * (-t * 6.0).exp());
        let p = TAU * hz * t;
        (p.sin() + 0.35 * (2.0 * p).sin() + 0.12 * (3.0 * p).sin() + noise * 0.10) * 0.24 * (t * 3.5).min(1.0) * ((long - t) * 3.0).min(1.0)
    }); };
    WAIL: 2.6, 0.7, 2.6, |m| for (k, loud) in [(1.0, 0.5), (1.059, 0.42), (0.503, 0.4), (1.498, 0.2)] { m.each(0.0, move |t, n| { let p = TAU * k * (330.0 * t + 210.0 * t * t - 62.0 * t * t * t); ((p.sin() * 2.2).tanh() + n * 0.25) * loud * 0.5 * (t * 5.0).min(1.0) * ((2.6 - t) * 1.6).clamp(0.0, 1.0) * (0.7 + 0.3 * (TAU * 23.0 * t).sin()) }); };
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
    REFILL: 0.9, 0.35, 0.8, |m| { m.strike(0.0, 0.35, &[(1650.0, 0.6, 60.0), (410.0, 0.5, 50.0)]); m.each(0.08, |t, _| (TAU * (190.0 * t + 260.0 * t * t)).sin() * 0.22 * (t * 14.0).min(1.0) * (0.8 - t).max(0.0)); m.strike(0.78, 0.25, &[(2100.0, 0.6, 70.0)]); };
    BATTERY: 0.5, 0.3, 0.6, |m| for (at, k) in [(0.0, 0.4), (0.09, 0.25), (0.21, 0.32)] { m.strike(at, k, &[(980.0, 0.6, 44.0), (2230.0, 0.3, 60.0), (310.0, 0.5, 46.0)]); };
    DRAW: 0.35, 0.3, 0.6, |m| { m.sweep(0.0, |t| 0.4 * (t * 30.0).min(1.0) * (-t * 14.0).exp(), |t| 1100.0 + 3000.0 * t, 0.5); m.strike(0.05, 0.12, &[(3120.0, 0.6, 26.0), (1870.0, 0.4, 34.0)]); };
    LIGHT: 0.18, 0.4, 0.8, |m| m.strike(0.0, 0.4, &[(640.0, 0.5, 34.0), (1510.0, 0.3, 44.0), (210.0, 0.5, 40.0)]);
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

const SCORE_SECONDS: f32 = 48.0;

/// The music: something sad and simple, played backwards. Each note comes out of nothing, swells, and
/// is cut off where it should have begun; and the whole is a little out of tune, like a worn tape.
fn score(m: &mut Mix) {
    /// One note, from where it is struck in the mirror: `long` seconds of growing.
    fn note(m: &mut Mix, ends: f32, long: f32, n: f32, loud: f32) {
        const CUT: f32 = 0.05;
        let hz = semis(n);
        let from = (ends - long).max(0.0);
        let skip = (long - ends).max(0.0);
        // Two strings that nearly agree.
        for (off, side) in [(0.9965, 0.0), (1.0035, 1.7)] {
            m.each(from, move |t, _| {
                let t = t + skip;
                if t > long + CUT {
                    return 0.0;
                }
                let left = (long - t).max(0.0);
                let swell = (-left * 2.3).exp() * if t > long { 1.0 - (t - long) / CUT } else { 1.0 } * (t * 3.0).min(1.0);
                let bright = (-left * 5.0).exp();
                let p = TAU * hz * off * t + 0.9 * (TAU * 0.37 * t + side).sin() + 0.10 * (TAU * 5.3 * t).sin();
                (p.sin() + (0.30 + 0.35 * bright) * (2.0 * p).sin() + 0.28 * bright * (3.0 * p + side).sin() + 0.16 * bright * (4.2 * p).sin()) * swell * loud * 0.5
            });
        }
    }
    // Eight bars of six seconds. The tune: when each note is cut off, and its half steps from C5.
    const BAR: f32 = SCORE_SECONDS / 8.0;
    let tune: [&[(f32, f32)]; 8] = [
        &[(1.5, 3.0), (3.0, 7.0), (5.5, 2.0)],
        &[(1.5, 0.0), (4.0, 3.0), (5.5, -1.0)],
        &[(1.5, -4.0), (3.0, 0.0), (5.5, -5.0)],
        &[(3.0, -1.0), (5.5, 2.0)],
        &[(1.5, 8.0), (3.0, 7.0), (5.5, 3.0)],
        &[(1.5, 5.0), (4.0, 2.0), (5.5, 0.0)],
        &[(1.5, -4.0), (3.0, 1.0), (5.5, 0.0)],
        &[(4.0, -1.0), (5.5, -5.0)],
    ];
    // Below it two voices that follow it down.
    let deep = [(-24.0, -17.0), (-28.0, -21.0), (-31.0, -24.0), (-29.0, -25.0), (-28.0, -20.0), (-31.0, -19.0), (-35.0, -23.0), (-29.0, -22.0)];
    for (bar, (notes, (low, high))) in tune.iter().zip(deep).enumerate() {
        let at = bar as f32 * BAR;
        for (ends, n) in *notes {
            note(m, at + ends, 2.2, *n, 0.20);
            // An echo that comes before what it answers.
            note(m, at + ends - 0.75, 1.6, *n - 12.0, 0.07);
        }
        note(m, at + 5.6, 5.2, low, 0.30);
        note(m, at + 4.4, 3.8, high, 0.15);
    }
    // The hiss of the tape, and its slow turn.
    m.sweep(0.0, |t| 0.028 * (0.6 + 0.4 * (t * TAU / 1.5).sin()), |_| 3600.0, 0.9);
}

/// The wind in the house, flames, the blood in one's ears, rain, the breath of the small ones, a drone
/// below the music, and the music itself.
const AIR: usize = 0;
const FIRE: usize = 1;
const HEART: usize = 2;
const RAIN: usize = 3;
const BREATH: usize = 4;
const DRONE: usize = 5;
const SCORE: usize = 6;
pub static HUMS: &[Noise] = &[
    Noise { seconds: 8.0, make: |m| { m.sweep(0.0, |t| 0.5 + 0.2 * (t * TAU / 8.0).sin(), |t| 170.0 + 50.0 * (t * TAU / 4.0).sin(), 0.7); m.each(0.0, |t, _| (TAU * 55.0 * t).sin() * 0.05 * (0.6 + 0.4 * (t * TAU / 8.0).sin())); }, wet: 0.0, tail: 0.0 },
    Noise { seconds: 2.0, make: |m| m.each(0.0, |t, _| ((TAU * 100.0 * t).sin() + 0.5 * (TAU * 200.0 * t).sin() + 0.3 * (TAU * 300.0 * t).sin() + 0.12 * (TAU * 1100.0 * t).sin()) * 0.16 * (0.9 + 0.1 * (TAU * 2.5 * t).sin())), wet: 0.0, tail: 0.0 },
    Noise { seconds: 0.9, make: |m| for (at, k) in [(0.0, 0.9), (0.26, 0.6)] { m.strike(at, k, &[(48.0, 0.9, 16.0), (71.0, 0.4, 22.0)]); }, wet: 0.0, tail: 0.0 },
    Noise { seconds: 5.0, make: |m| { m.sweep(0.0, |t| 0.34 + 0.08 * (t * TAU / 5.0).sin(), |_| 4200.0, 0.95); m.sweep(0.0, |t| 0.3 + 0.1 * (t * TAU / 2.5).sin(), |_| 620.0, 0.9); for i in 0..60 { m.strike((i * 811 % 4900) as f32 / 1000.0, 0.05, &[(1700.0 + (i * 331 % 1900) as f32, 0.7, 90.0)]); } }, wet: 0.0, tail: 0.0 },
    // Many whispers at once, in and out, with a rattle in the throat.
    Noise { seconds: 4.0, make: |m| { m.sweep(0.0, |t| 0.7 * (0.55 + 0.45 * (t * TAU).sin()) * (0.6 + 0.4 * (t * TAU * 6.5).sin()), |t| 1500.0 + 700.0 * (t * TAU * 2.25).sin(), 0.35); m.sweep(0.0, |t| 0.5 * (0.5 - 0.5 * (t * TAU).sin()), |t| 760.0 + 260.0 * (t * TAU * 1.75).sin(), 0.3); m.each(0.0, |t, _| ((TAU * 92.0 * t).sin() * 4.0).tanh() * (TAU * 21.0 * t).sin().max(0.0) * 0.16 * (0.5 + 0.5 * (t * TAU).sin())); }, wet: 0.0, tail: 0.0 },
    // Two low notes that nearly agree, and a third that never will. (Whole turns in 8 seconds, or the loop would click.)
    Noise { seconds: 8.0, make: |m| m.each(0.0, |t, _| { let swell = 0.7 + 0.3 * (t * TAU / 8.0).sin(); let low = |hz: f32| (TAU * hz * t).sin() + 0.5 * (TAU * 2.0 * hz * t).sin() + 0.22 * (TAU * 3.0 * hz * t).sin(); (low(41.25) + low(41.75) + 0.45 * low(58.25) * (0.5 - 0.5 * (t * TAU / 4.0).cos())) * 0.16 * swell }), wet: 0.0, tail: 0.0 },
    Noise { seconds: SCORE_SECONDS, make: score, wet: 0.45, tail: 2.5 },
];

/// Only for when somebody is hunted: all else is [`score`].
pub static SONGS: &[Song] = &[
    Song {
        name: "", bpm: 126.0, key: 36, scale: HARMONIC, chords: [1, 1, 6, 1, 4, 1, 2, 5],
        tune: ["1-1-3-1-", "1-1-4-3-", "6-6-5-3-", "1---7---", "4-4-6-4-", "3-1-7-1-", "2-2-4-2-", "5---7---"],
        lead: Lead::Organ, arp: [0, 0, 1, 0, 2, 0, 1, 0], arp_voice: Lead::String, beat: Beat::Drums, grit: 0.45, pump: true, seed: 83, pad: Pad::Choir, ..PLAIN
    },
];
/// (There is no such song: silence.)
const NONE: usize = 9;
/// How long the drums go on after the last of them gave up, and how near one has to be.
const CHASE_SECONDS: f32 = 3.0;
const CHASE_METRES: f32 = 13.0;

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
pub fn play(r: Res<Round>, scene: Res<Scene>, room: Res<Room>, mut speaker: ResMut<Speaker>, mut shakes: ResMut<Shakes>, mut sparks: ResMut<Sparks>, time: Res<Time>, settings: Res<Settings>, mut waits: Local<(f32, f32)>, mut paces: Local<HashMap<u32, i32>>, mut creak: Local<f32>, mut noises: Local<Vec<f32>>, mut snores: Local<Vec<(f32, bool)>>, mut sobs: Local<Vec<f32>>, mut steps: Local<HashMap<u8, i32>>, mut ended: Local<Option<End>>) {
    let (d, house) = (&r.me, &r.house);
    // Those who lie on the floor hear them too.
    let on = house.end.is_none();
    speaker.quiet();
    speaker.hum(AIR, 0.5, 1.0);
    speaker.hum(DRONE, 0.4, 1.0);
    speaker.carry = 8.0;
    // (Under the ground one hardly hears the storm.)
    let deep = if r.place.windows.is_empty() { 0.4 } else { 1.0 };
    if scene.thunder {
        speaker.play_as(S::THUNDER as usize, STORM * deep * (0.35 + 0.65 * scene.storm.near), 0.75 + 0.35 * scene.storm.near);
        shakes.0.push((0.3 * scene.storm.near, 0.6));
    }
    if !room.playing() {
        speaker.song = NONE;
        speaker.hum(SCORE, 0.8 * settings.get("music"), 1.0);
        speaker.hum(RAIN, STORM * 0.7, 1.0);
        return;
    }
    // How long the drums go on yet, and until she hums again.
    let (chase, hums) = &mut *waits;
    // The music, until one of them comes after this player.
    let hunted = on && !d.down() && house.small.iter().any(|small| small.hunts() && small.at.distance(d.at) < CHASE_METRES);
    *chase = if hunted { CHASE_SECONDS } else { (*chase - time.delta_secs()).max(0.0) };
    speaker.song = if *chase > 0.0 { 0 } else { NONE };
    speaker.drive = 1.0;
    speaker.hum(SCORE, settings.get("music") * if *chase > 0.0 { 0.15 } else { 0.75 }, 1.0 - 0.03 * d.dread);
    let on_ground = |p: Vec2| Vec3::new(p.x, 1.0, p.y);
    let fire = r.place.stands.iter().zip(&house.lit).filter(|(_, lit)| **lit).map(|(p, _)| p.distance(d.at)).fold(f32::MAX, f32::min);
    speaker.hum(FIRE, (1.0 - fire / 12.0).max(0.0).powi(2) * 0.5, 1.0);
    let window = r.place.windows.iter().map(|w| w.at.distance(d.at)).fold(f32::MAX, f32::min);
    speaker.hum(RAIN, STORM * deep * (0.22 + 0.7 * (1.0 - window / RAIN_METRES).max(0.0) + 0.4 * house.gate * (1.0 - r.place.gate.distance(d.at) / RAIN_METRES).max(0.0)), 1.0);
    // The nearer, the louder: their breath, and one's own heart.
    let near = if on { house.nearest(d.at).map_or(0.0, |(far, _)| loudness(far)) } else { 0.0 };
    speaker.hum(BREATH, near * 1.25, 0.8 + near * 0.35);
    let fear = if on { d.dread.max(near) } else { 0.0 };
    speaker.hum(HEART, fear, 1.0 + fear * 0.6);
    // (Fear lifts the drone, louder and a little out of tune.)
    speaker.hum(DRONE, 0.4 + 0.5 * fear, 1.0 + 0.04 * fear);
    // What falls and rolls, the hardest first.
    let mut hits = scene.loose.heard.clone();
    hits.sort_by(|a, b| b.2.total_cmp(&a.2));
    for (at, what, hard) in hits.into_iter().take(4) {
        let sound = match what {
            Hit::Wood => S::KNOCK,
            Hit::Glass => S::CLINK,
            Hit::Metal => S::CLANG,
            Hit::Soft => S::THUD,
        };
        speaker.at(sound as usize, at, 0.12 + 0.85 * hard, sparks.rng.range(0.85, 1.2));
    }
    // Her steps shake the floor; between them she hums. And the light feet of whoever got away.
    let mut paced = |id: u32, walked: f32, long: f32| { let pace = (walked / long) as i32; paces.insert(id, pace).is_some_and(|had| had != pace) };
    for she in house.small.iter().filter(|small| small.tall && !small.away()) {
        let far = she.at.distance(d.at);
        if paced(0, she.walked, 1.15) {
            speaker.at(S::STOMP as usize, on_ground(she.at), 1.3, sparks.rng.range(0.92, 1.05));
            shakes.0.push((0.5 * (1.0 - far / 12.0).max(0.0), 0.12));
        }
        *hums -= time.delta_secs();
        if *hums < 0.0 && she.mood == Mood::Roam && on {
            *hums = sparks.rng.range(7.0, 10.0);
            speaker.at(S::HUMS as usize, on_ground(she.at) + Vec3::Y, 1.1, 0.92);
        }
    }
    for (i, at, walked) in scene.feet() {
        if paced(10 + i as u32, walked, 0.6) {
            speaker.at(S::STEP as usize, on_ground(at), 0.35, sparks.rng.range(1.5, 1.8));
        }
    }
    // And each is heard from where it is, more often the closer it comes.
    noises.resize(house.small.len(), 0.5);
    for (small, wait) in house.small.iter().zip(noises.iter_mut()).filter(|(small, _)| !small.tall) {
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
    for (i, (small, (wait, out))) in house.small.iter().zip(snores.iter_mut()).enumerate().filter(|(_, (small, _))| !small.tall) {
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
        if *wait < 0.0 && on && !house.lit.get(i).copied().unwrap_or(true) && house.ready(i) {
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
                if small.tall {
                    speaker.at(S::WAIL as usize, on_ground(small.at) + Vec3::Y, 1.2, 1.0);
                    return;
                }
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
            News::Tall(true) => {
                speaker.play_as(S::NOTICE as usize, 0.9, 0.6);
                shakes.0.push((0.4, 0.5));
            }
            News::Level(_) => speaker.play_as(S::SHUT as usize, 1.0, 0.7),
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
            News::Taken { by, .. } if by != room.me => speaker.at(S::BATTERY as usize, on_ground(body(by)), 0.6, 1.0),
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
            Fx::Draw => (S::DRAW, 0.6, 0.1),
            Fx::Battery => (S::BATTERY, 0.7, 0.2),
            Fx::Switch(_) => (S::LIGHT, 0.6, 0.1),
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
