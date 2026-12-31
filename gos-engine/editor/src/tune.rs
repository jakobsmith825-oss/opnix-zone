//! Sounds and songs from the project's own numbers, as the arcade's speaker takes them.

use oz_arcade::{
    sfx::{Mix, space},
    song::{self, Beat, Lead, Pad, RATE, wav},
};
use gos_core::assets::{BEATS, LEADS, PADS, SCALES, Song, Sound, Tone, tone};
use std::f32::consts::TAU;

/// Longer than this no sound is, whatever its numbers say.
const LONGEST: f32 = 8.0;

/// One layer, added to what is there.
fn layer(m: &mut Mix, t: &Tone) {
    let num = |name: &str| tone(t, name).number();
    let wave = tone(t, "wave").text().to_string();
    let (pitch, slide, leap, leap_after) = (num("pitch"), num("slide"), num("leap"), num("leap_after"));
    let (rise, hold, fade, volume) = (num("rise"), num("hold"), num("fade").max(0.005), num("volume"));
    let (wobble, rate, grit) = (num("wobble"), num("wobble_rate"), num("grit"));
    let start = (num("after") * RATE as f32) as usize;
    let end = start + ((rise + hold + fade * 1.6) * RATE as f32) as usize;
    let (mut phase, mut low, mut band, mut held, mut sharp) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for i in start..end.min(m.out.len()) {
        let s = (i - start) as f32 / RATE as f32;
        let half = slide * s + if s >= leap_after { leap } else { 0.0 } + wobble * (TAU * rate * s).sin();
        let hz = (pitch * (half / 12.0).exp2()).clamp(15.0, RATE as f32 * 0.45);
        let step = hz / RATE as f32;
        phase = (phase + step) % 1.0;
        // Corners are rounded off by a hair, or they would hiss.
        let bend = |p: f32| if p < step { let t = p / step; t + t - t * t - 1.0 } else if p > 1.0 - step { let t = (p - 1.0) / step; t * t + t + t + 1.0 } else { 0.0 };
        let v = match wave.as_str() {
            "square" => (if phase < 0.5 { 1.0 } else { -1.0 }) * 0.6 + (bend(phase) - bend((phase + 0.5) % 1.0)) * 0.6,
            "saw" => (phase * 2.0 - 1.0 - bend(phase)) * 0.7,
            "triangle" => 1.0 - 4.0 * (phase - 0.5).abs(),
            "bell" => {
                let swing = (-s * 9.0 / fade.max(0.05) * 0.2).exp();
                (TAU * phase + (TAU * hz * 2.76 * s).sin() * 1.3 * swing).sin()
            }
            "noise" => {
                let white = m.rng.range(-1.0, 1.0);
                let f = 2.0 * (std::f32::consts::PI * (hz / RATE as f32).min(0.16)).sin();
                let high = white - low - 0.7 * band;
                band += f * high;
                low += f * band;
                band * 1.4 + white * 0.08
            }
            _ => (TAU * phase).sin(),
        };
        // Grit holds on to old values and drives what is left into the ceiling.
        sharp += 1.0;
        if sharp >= 1.0 + grit * 9.0 {
            (held, sharp) = (v, 0.0);
        }
        let v = v + (held - v) * grit.min(1.0) * 0.6;
        let v = (v * (1.0 + grit * 3.0)).tanh() / (1.0 + grit * 0.6).tanh();
        let loud = if s < rise { s / rise } else if s < rise + hold { 1.0 } else { (-(s - rise - hold) * 3.2 / fade).exp() };
        let soft = (s * 900.0).min(1.0) * ((end - i) as f32 / 200.0).min(1.0);
        m.out[i] += v * loud * soft * volume * 0.55;
    }
}

/// How long a sound is from its first to its last moment, in seconds, without its echo.
pub fn long(s: &Sound) -> f32 {
    (s.seconds() * 1.05 + 0.05).clamp(0.05, LONGEST)
}

/// A sound as a file in memory.
pub fn sound(s: &Sound) -> Vec<u8> {
    let mut m = Mix::new(long(s));
    s.tones.iter().for_each(|t| layer(&mut m, t));
    wav(&space(&m.out, s.echo.clamp(0.0, 1.0) * 0.6, 0.15 + s.echo.clamp(0.0, 1.0) * 1.3), 2)
}

/// The shape of a sound, so many points from its start to its end, each at most 1.
pub fn wave(s: &Sound, points: usize) -> Vec<f32> {
    let mut m = Mix::new(long(s));
    s.tones.iter().for_each(|t| layer(&mut m, t));
    let each = (m.out.len() / points.max(1)).max(1);
    m.out.chunks(each).take(points).map(|c| c.iter().fold(0.0f32, |a, b| a.max(b.abs())).min(1.0)).collect()
}

/// Words that live as long as the program: the arcade's songs want them, and there are few.
fn stay(s: &str) -> &'static str {
    use std::{collections::HashSet, sync::Mutex};
    static KEPT: Mutex<Option<HashSet<&'static str>>> = Mutex::new(None);
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    let kept = kept.get_or_insert_default();
    if let Some(k) = kept.get(s) {
        return k;
    }
    let new: &'static str = Box::leak(s.to_string().into_boxed_str());
    kept.insert(new);
    new
}

fn at(list: &[&str], name: &str) -> usize {
    list.iter().position(|l| *l == name).unwrap_or(0)
}

/// A song as the arcade plays it.
pub fn song(name: &str, s: &Song) -> song::Song {
    let s = s.clone().sane();
    let scales = [song::MAJOR, song::LYDIAN, song::MINOR, song::DORIAN, song::PHRYGIAN, song::MIXO, song::HARMONIC];
    let leads = [Lead::Saw, Lead::Bell, Lead::Pluck, Lead::Square, Lead::String, Lead::Organ, Lead::Flute, Lead::Brass, Lead::Marimba, Lead::Chip];
    let beats = [Beat::Soft, Beat::House, Beat::Wave, Beat::Half, Beat::Factory, Beat::Trance, Beat::Break, Beat::Funk, Beat::Disco, Beat::Trap, Beat::Drums];
    let pads = [Pad::Warm, Pad::Choir, Pad::Organ, Pad::Glass];
    song::Song {
        name: stay(&name.to_uppercase().replace('_', " ")),
        home: 0,
        bpm: s.bpm,
        key: s.key,
        scale: scales[at(&SCALES, &s.scale)],
        chords: s.chords,
        tune: std::array::from_fn(|i| stay(&s.tune[i])),
        lead: leads[at(&LEADS, &s.lead)],
        arp: s.arp,
        arp_voice: leads[at(&LEADS, &s.arp_voice)],
        beat: beats[at(&BEATS, &s.beat)],
        grit: s.grit,
        pump: s.pump,
        seed: crate::shapes::mark(&s),
        other: None,
        pad: pads[at(&PADS, &s.pad)],
        swing: s.swing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gos_core::assets::PRESETS;

    #[test]
    fn every_preset_is_heard_and_does_not_clip() {
        for name in PRESETS {
            let s = Sound::preset(name, 1);
            let w = wave(&s, 64);
            let top = w.iter().copied().fold(0.0, f32::max);
            assert!(top > 0.08 && top <= 1.0, "{name}: {top}");
            assert!(sound(&s).len() > 2_000, "{name}");
        }
    }

    #[test]
    fn dreamt_songs_are_songs() {
        for dice in 0..4 {
            let s = song("a_song", &Song::dream(dice));
            assert_eq!(s.name, "A SONG");
            assert!(s.tune.iter().all(|t| t.len() == 8));
        }
    }
}
