//! The soundtrack: a small synthesiser and six songs written for it. Each song is rendered once,
//! in the background, as two layers that play together: the tune, and the drive (drums and bass)
//! that swells the faster you roll.

use oz_core::rng::Rng;
use std::f32::consts::{PI, TAU};

pub const RATE: u32 = 44_100;
const R: f32 = RATE as f32;

struct Song {
    bpm: f32,
    /// Midi note of the key.
    key: i32,
    scale: [i32; 7],
    /// Scale degree of each bar's chord (1-7).
    chords: [i32; 8],
    /// Eight bars of eighth notes: 1-7, a-g an octave up, `-` hold, `.` rest.
    tune: [&'static str; 8],
    lead: Lead,
    arp: [usize; 8],
    arp_voice: Lead,
    beat: Beat,
    /// 0..1: how hard the bass bites.
    grit: f32,
    /// Offbeat bass, or a driving run of eighths.
    pump: bool,
    seed: u64,
}

#[derive(Clone, Copy, PartialEq)]
enum Lead {
    Saw,
    Bell,
    Pluck,
    Square,
}

#[derive(Clone, Copy, PartialEq)]
enum Beat {
    Soft,
    House,
    Wave,
    Half,
    Factory,
    Trance,
}

const MAJOR: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
const LYDIAN: [i32; 7] = [0, 2, 4, 6, 7, 9, 11];
const MINOR: [i32; 7] = [0, 2, 3, 5, 7, 8, 10];
const DORIAN: [i32; 7] = [0, 2, 3, 5, 7, 9, 10];
const PHRYGIAN: [i32; 7] = [0, 1, 3, 5, 7, 8, 10];

/// The menu's song, then one for each world.
const SONGS: [Song; 6] = [
    Song {
        bpm: 98.0, key: 50, scale: MAJOR, chords: [4, 1, 5, 6, 4, 1, 5, 3],
        tune: ["6---5-3-", "5-------", "a---7-5-", "6-------", "6---a-c-", "b-a-5---", "7---b-7-", "a-------"],
        lead: Lead::Bell, arp: [0, 2, 1, 3, 2, 4, 3, 1], arp_voice: Lead::Pluck, beat: Beat::Soft, grit: 0.1, pump: false, seed: 1,
    },
    Song {
        bpm: 122.0, key: 48, scale: LYDIAN, chords: [1, 5, 6, 3, 1, 5, 2, 5],
        tune: ["3-5-a-5-", "b-a-7-5-", "6-a-c-b-", "a-7-5---", "3-5-a-c-", "e-d-b-7-", "a-b-d-f-", "e---b---"],
        lead: Lead::Pluck, arp: [0, 1, 2, 3, 4, 3, 2, 1], arp_voice: Lead::Bell, beat: Beat::House, grit: 0.15, pump: true, seed: 2,
    },
    Song {
        bpm: 108.0, key: 45, scale: MINOR, chords: [1, 6, 3, 7, 1, 6, 4, 5],
        tune: ["5-5-a-b-", "c--b--a-", "5-5-a-b-", "b--a--7-", "c-c-d-e-", "f--e--c-", "d-d-c-b-", "a---7---"],
        lead: Lead::Saw, arp: [0, 2, 4, 2, 0, 2, 4, 5], arp_voice: Lead::Square, beat: Beat::Wave, grit: 0.45, pump: false, seed: 3,
    },
    Song {
        bpm: 126.0, key: 52, scale: DORIAN, chords: [1, 3, 7, 4, 1, 3, 7, 4],
        tune: ["5---a---", "c---b---", "d---b---", "a---6---", "5---a-c-", "e---d---", "c-b-a-b-", "a-------"],
        lead: Lead::Bell, arp: [0, 3, 1, 4, 2, 5, 3, 1], arp_voice: Lead::Bell, beat: Beat::Half, grit: 0.2, pump: false, seed: 4,
    },
    Song {
        bpm: 134.0, key: 40, scale: PHRYGIAN, chords: [1, 1, 2, 7, 1, 1, 6, 2],
        tune: ["a.a.b.a.", "a.a.d.c.", "b.b.c.b.", "7.a.b.7.", "e.e.f.e.", "e.d.c.b.", "f.e.d.c.", "b-c-b-7-"],
        lead: Lead::Square, arp: [0, 0, 3, 0, 0, 4, 0, 1], arp_voice: Lead::Square, beat: Beat::Factory, grit: 0.95, pump: false, seed: 5,
    },
    Song {
        bpm: 132.0, key: 41, scale: MINOR, chords: [1, 6, 7, 5, 1, 6, 3, 7],
        tune: ["a-.a-.c-", "c-.c-.b-", "b-.b-.d-", "e---d-c-", "a-.a-.e-", "f-.e-.c-", "d-.d-.e-", "g---e---"],
        lead: Lead::Saw, arp: [0, 1, 2, 4, 3, 2, 5, 4], arp_voice: Lead::Saw, beat: Beat::Trance, grit: 0.55, pump: true, seed: 6,
    },
];

pub const COUNT: usize = SONGS.len();

/// Left and right, looping: what runs past the end comes in at the start.
struct Bus {
    l: Vec<f32>,
    r: Vec<f32>,
}

impl Bus {
    fn new(n: usize) -> Self {
        Self { l: vec![0.0; n], r: vec![0.0; n] }
    }

    fn add(&mut self, i: usize, v: f32, pan: f32) {
        let i = i % self.l.len();
        self.l[i] += v * (0.5 - pan * 0.5).sqrt();
        self.r[i] += v * (0.5 + pan * 0.5).sqrt();
    }

    fn mix(&mut self, other: &Bus, gain: f32) {
        for (a, b) in [(&mut self.l, &other.l), (&mut self.r, &other.r)] {
            a.iter_mut().zip(b).for_each(|(a, b)| *a += b * gain);
        }
    }

    /// Echoes bouncing side to side.
    fn echo(&mut self, seconds: f32, feedback: f32, wet: f32) {
        let n = self.l.len();
        let step = (seconds * R) as usize;
        let (mut el, mut er) = (vec![0.0f32; n], vec![0.0f32; n]);
        // Twice round, so the end feeds the beginning.
        for i in 0..n * 2 {
            let (i, from) = (i % n, (i + n - step) % n);
            (el[i], er[i]) = (self.l[from] * 0.7 + er[from] * feedback, self.r[from] * 0.7 + el[from] * feedback);
        }
        for i in 0..n {
            self.l[i] += el[i] * wet;
            self.r[i] += er[i] * wet;
        }
    }

    /// A big soft room: eight delay lines feeding each other.
    fn room(&self, size: f32, damp: f32) -> Bus {
        let n = self.l.len();
        let mut out = Bus::new(n);
        let lengths = [1117usize, 1277, 1427, 1613, 1777, 1931, 2089, 2269].map(|l| (l as f32 * size) as usize);
        let mut lines: Vec<Vec<f32>> = lengths.iter().map(|l| vec![0.0; *l]).collect();
        let (mut low, mut at) = ([0.0f32; 8], [0usize; 8]);
        let warm = (R * 3.0) as usize;
        for k in 0..n + warm {
            let i = (k + n - warm % n) % n;
            let mut taps = [0.0f32; 8];
            for j in 0..8 {
                low[j] += (lines[j][at[j]] - low[j]) * damp;
                taps[j] = low[j];
            }
            let sum: f32 = taps.iter().sum::<f32>() * 0.25;
            for j in 0..8 {
                let input = if j % 2 == 0 { self.l[i] } else { self.r[i] };
                lines[j][at[j]] = input * 0.35 + (taps[j] - sum) * 0.86;
                at[j] = (at[j] + 1) % lengths[j];
            }
            if k >= warm {
                out.l[i] = (taps[0] + taps[2] - taps[4] + taps[6]) * 0.5;
                out.r[i] = (taps[1] - taps[3] + taps[5] + taps[7]) * 0.5;
            }
        }
        out
    }
}

fn hz(note: f32) -> f32 {
    440.0 * ((note - 69.0) / 12.0).exp2()
}

/// A saw with its corner rounded off, so high notes do not whistle.
fn saw(phase: f32, step: f32) -> f32 {
    let mut v = 2.0 * phase - 1.0;
    if phase < step {
        let t = phase / step;
        v -= t + t - t * t - 1.0;
    } else if phase > 1.0 - step {
        let t = (phase - 1.0) / step;
        v -= t * t + t + t + 1.0;
    }
    v
}

/// Low-pass with a little ring to it.
#[derive(Default)]
struct Filter {
    low: f32,
    band: f32,
}

impl Filter {
    fn run(&mut self, x: f32, cutoff: f32, ring: f32) -> f32 {
        let f = (PI * (cutoff / R).min(0.24)).sin() * 2.0;
        for _ in 0..2 {
            let high = x - self.low - ring * self.band;
            self.band += f * 0.5 * high;
            self.low += f * 0.5 * self.band;
        }
        self.low
    }
}

struct Maker<'a> {
    song: &'a Song,
    /// Samples in an eighth note.
    eighth: f32,
    rng: Rng,
}

impl Maker<'_> {
    /// Midi note of a scale degree counted from 0, any octave.
    fn note(&self, degree: i32) -> f32 {
        (self.song.key + self.song.scale[degree.rem_euclid(7) as usize] + 12 * degree.div_euclid(7)) as f32
    }

    /// Chord tones of a bar, low to high, climbing on past the octave.
    fn chord(&self, bar: usize, tone: usize) -> i32 {
        let root = self.song.chords[bar % 8] - 1;
        root + [0, 2, 4, 6][tone % 4] + if tone % 4 == 3 { 1 } else { 0 } + 7 * (tone / 4) as i32
    }

    fn tone(&mut self, bus: &mut Bus, voice: Lead, start: f32, length: f32, note: f32, gain: f32, pan: f32) {
        let f = hz(note);
        let (n, from) = (length as usize, start as usize);
        let tail = match voice {
            Lead::Bell => R * 1.6,
            Lead::Pluck => R * 0.5,
            _ => R * 0.12,
        } as usize;
        match voice {
            Lead::Bell => {
                for i in 0..n.min((R * 0.4) as usize) + tail {
                    let t = i as f32 / R;
                    let env = (-t * 2.6).exp() * (t * 600.0).min(1.0);
                    let m = (TAU * f * 3.5 * t).sin() * (-t * 7.0).exp() * 1.7;
                    let v = (TAU * f * t + m).sin() * 0.8 + (TAU * f * 2.0 * t).sin() * 0.22 * (-t * 5.0).exp();
                    bus.add(from + i, v * env * gain, pan);
                }
            }
            Lead::Pluck => {
                let mut filter = Filter::default();
                let step = f / R;
                let (mut a, mut b) = (self.rng.unit(), self.rng.unit());
                for i in 0..tail + n.min(tail) {
                    let t = i as f32 / R;
                    a = (a + step).fract();
                    b = (b + step * 1.004).fract();
                    let env = (-t * 6.0).exp() * (t * 900.0).min(1.0);
                    let v = filter.run((saw(a, step) + saw(b, step)) * 0.5, 280.0 + f * 7.0 * (-t * 11.0).exp(), 0.7);
                    bus.add(from + i, v * env * gain * 1.5, pan);
                }
            }
            Lead::Saw | Lead::Square => {
                let square = voice == Lead::Square;
                let mut filter = Filter::default();
                let mut phases: [f32; 5] = std::array::from_fn(|_| self.rng.unit());
                let voices = if square { 2 } else { 5 };
                for i in 0..n + tail {
                    let t = i as f32 / R;
                    let bend = 1.0 + 0.004 * (TAU * 5.3 * t).sin() * (t * 2.5 - 0.5).clamp(0.0, 1.0);
                    let mut v = 0.0;
                    for (k, p) in phases.iter_mut().enumerate().take(voices) {
                        let step = f * bend * (1.0 + (k as f32 - (voices - 1) as f32 * 0.5) * 0.0045) / R;
                        *p = (*p + step).fract();
                        v += if square { saw(*p, step) - saw((*p + 0.5 + 0.2 * (TAU * 0.4 * t).sin() * 0.5).fract(), step) } else { saw(*p, step) };
                    }
                    let env = (t * 180.0).min(1.0) * if i > n { 1.0 - (i - n) as f32 / tail as f32 } else { 0.75 + 0.25 * (-t * 8.0).exp() };
                    let v = filter.run(v / voices as f32, (900.0 + f * 4.0) * (0.6 + 0.8 * (-t * 5.0).exp()), 0.8);
                    bus.add(from + i, v * env * gain, pan);
                }
            }
        }
    }

    fn pad(&mut self, bus: &mut Bus, start: f32, length: f32, note: f32, gain: f32, bright: f32) {
        let f = hz(note);
        let n = length as usize;
        let fade = R * 0.25;
        for side in [-0.75, 0.0, 0.75] {
            let step = f * (1.0 + side * 0.006) / R;
            let mut phase = self.rng.unit();
            let mut filter = Filter::default();
            for i in 0..n + fade as usize {
                phase = (phase + step).fract();
                let env = (i as f32 / fade).min(1.0) * ((n as f32 + fade - i as f32) / fade).min(1.0);
                let sweep = 500.0 + bright * 1900.0 * (0.6 + 0.4 * (TAU * i as f32 / (n as f32 * 4.0) + side).sin());
                bus.add(start as usize + i, filter.run(saw(phase, step), sweep, 1.1) * env * gain, side);
            }
        }
    }

    fn bass(&mut self, bus: &mut Bus, start: f32, length: f32, note: f32, gain: f32) {
        let f = hz(note);
        let step = f / R;
        let grit = self.song.grit;
        let mut phase = 0.0f32;
        let mut filter = Filter::default();
        let n = length as usize;
        for i in 0..n {
            let t = i as f32 / R;
            phase = (phase + step).fract();
            let env = (t * 400.0).min(1.0) * ((n - i) as f32 / (R * 0.02)).min(1.0) * (0.55 + 0.45 * (-t * 7.0).exp());
            let v = filter.run(saw(phase, step), 140.0 + f * 3.0 + (300.0 + 2200.0 * grit) * (-t * 13.0).exp(), 0.75);
            let v = (v * (1.0 + grit * 5.0)).tanh() * (1.0 - grit * 0.35) + (TAU * f * t).sin() * 0.55;
            bus.add(start as usize + i, v * env * gain, 0.0);
        }
    }

    fn kick(&mut self, bus: &mut Bus, start: f32, gain: f32) {
        let mut phase = 0.0f32;
        let hard = self.song.beat == Beat::Factory;
        for i in 0..(R * 0.34) as usize {
            let t = i as f32 / R;
            phase += (46.0 + 170.0 * (-t * 34.0).exp()) / R;
            let click = self.rng.range(-1.0, 1.0) * (-t * 500.0).exp() * 0.35;
            let v = (phase * TAU).sin() * (-t * if hard { 9.0 } else { 11.0 }).exp() + click;
            bus.add(start as usize + i, if hard { (v * 2.6).tanh() * 0.9 } else { (v * 1.3).tanh() } * gain, 0.0);
        }
    }

    fn snare(&mut self, bus: &mut Bus, start: f32, gain: f32) {
        let gated = self.song.beat == Beat::Wave;
        let mut last = 0.0;
        for i in 0..(R * if gated { 0.26 } else { 0.2 }) as usize {
            let t = i as f32 / R;
            let noise = self.rng.range(-1.0, 1.0);
            let bright = noise - last * 0.6;
            last = noise;
            let env = if gated { if t < 0.21 { 0.55 + 0.45 * (-t * 30.0).exp() } else { (1.0 - (t - 0.21) / 0.05).max(0.0) } } else { (-t * 22.0).exp() };
            let body = (TAU * (185.0 + 60.0 * (-t * 60.0).exp()) * t).sin() * (-t * 26.0).exp();
            bus.add(start as usize + i, (bright * env * 0.42 + body * 0.6) * gain, 0.0);
        }
    }

    fn clap(&mut self, bus: &mut Bus, start: f32, gain: f32) {
        let mut filter = Filter::default();
        for i in 0..(R * 0.22) as usize {
            let t = i as f32 / R;
            let burst = [0.0, 0.011, 0.023].iter().map(|d| if t >= *d { (-(t - d) * if *d > 0.02 { 24.0 } else { 160.0 }).exp() } else { 0.0 }).fold(0.0, f32::max);
            let noise = self.rng.range(-1.0, 1.0);
            let v = noise - filter.run(noise, 1100.0, 1.0);
            bus.add(start as usize + i, v * burst * gain * 0.5, 0.1);
        }
    }

    fn hat(&mut self, bus: &mut Bus, start: f32, gain: f32, open: bool, pan: f32) {
        let (mut a, mut b) = (0.0, 0.0);
        for i in 0..(R * if open { 0.20 } else { 0.05 }) as usize {
            let t = i as f32 / R;
            let noise = self.rng.range(-1.0, 1.0);
            let v = noise - 2.0 * a + b;
            (b, a) = (a, noise);
            bus.add(start as usize + i, v * (-t * if open { 16.0 } else { 75.0 }).exp() * gain * 0.25, pan);
        }
    }

    /// Struck pipes.
    fn clang(&mut self, bus: &mut Bus, start: f32, gain: f32, pan: f32) {
        let f = self.rng.range(240.0, 620.0);
        for i in 0..(R * 0.35) as usize {
            let t = i as f32 / R;
            let v: f32 = [1.0, 1.47, 2.09, 2.76, 3.93].iter().enumerate().map(|(k, m)| (TAU * f * m * t).sin() * (-t * (9.0 + k as f32 * 7.0)).exp()).sum();
            bus.add(start as usize + i, v * gain * 0.22, pan);
        }
    }

    fn crash(&mut self, bus: &mut Bus, start: f32, gain: f32) {
        let mut last = 0.0;
        for i in 0..(R * 1.6) as usize {
            let t = i as f32 / R;
            let noise = self.rng.range(-1.0, 1.0);
            bus.add(start as usize + i, (noise - last) * (-t * 3.0).exp() * gain * 0.3, (t * 9.0).sin() * 0.4);
            last = noise;
        }
    }

    fn riser(&mut self, bus: &mut Bus, start: f32, length: f32, gain: f32) {
        let mut filter = Filter::default();
        for i in 0..length as usize {
            let k = i as f32 / length;
            let v = filter.run(self.rng.range(-1.0, 1.0), 300.0 + 7_000.0 * k * k, 0.35);
            bus.add(start as usize + i, v * k * k * gain, (k * 12.0).sin() * 0.5);
        }
    }
}

/// The tune and the drive, each as interleaved stereo.
pub fn render(index: usize) -> [Vec<f32>; 2] {
    let song = &SONGS[index % COUNT];
    let eighth = R * 30.0 / song.bpm;
    const BARS: usize = 32;
    let n = (eighth * 8.0 * BARS as f32) as usize;
    let mut m = Maker { song, eighth, rng: Rng::new(song.seed) };
    let (mut pads, mut arp, mut lead, mut drums, mut bass, mut wash) = (Bus::new(n), Bus::new(n), Bus::new(n), Bus::new(n), Bus::new(n), Bus::new(n));
    let bar_length = eighth * 8.0;
    let mut kicks: Vec<usize> = Vec::new();
    for bar in 0..BARS {
        let start = bar as f32 * bar_length;
        let part = bar / 8;
        let quiet = part == 3 && bar % 8 < 6;
        // Chords, held.
        for tone in 0..4 {
            let note = m.note(m.chord(bar, tone)) + 12.0;
            m.pad(&mut pads, start, bar_length, note, 0.11, [0.35, 0.55, 0.9, 0.5][part]);
        }
        // The figure running through them, in sixteenths.
        for i in 0..16 {
            if part == 0 && i % 2 == 1 && song.beat != Beat::Trance {
                continue;
            }
            let tone = song.arp[i % 8] + if i >= 8 && bar % 2 == 1 { 1 } else { 0 };
            let note = m.note(m.chord(bar, tone)) + 24.0;
            let accent = if i % 4 == 0 { 1.0 } else { 0.66 };
            let pan = if i % 2 == 0 { -0.45 } else { 0.45 };
            m.tone(&mut arp, song.arp_voice, start + i as f32 * eighth * 0.5, eighth * 0.4, note, 0.12 * accent, pan);
        }
        // The tune: from the second part on, doubled up high in the third.
        if part >= 1 {
            let line = song.tune[bar % 8].as_bytes();
            let mut i = 0;
            while i < 8 {
                let degree = match line[i] {
                    c @ b'1'..=b'7' => Some((c - b'1') as i32),
                    c @ b'a'..=b'g' => Some((c - b'a') as i32 + 7),
                    _ => None,
                };
                let held = 1 + line[i + 1..].iter().take_while(|c| **c == b'-').count();
                if let Some(degree) = degree {
                    let at = start + i as f32 * eighth;
                    let length = held as f32 * eighth * if song.beat == Beat::Factory && held == 1 { 0.6 } else { 0.92 };
                    let up = if song.key < 46 { 24.0 } else { 12.0 };
                    let note = m.note(degree) + up;
                    m.tone(&mut lead, song.lead, at, length, note, if quiet { 0.16 } else { 0.24 }, 0.0);
                    if part == 2 {
                        m.tone(&mut lead, if song.lead == Lead::Saw { Lead::Pluck } else { song.lead }, at, length, note + 12.0, 0.08, 0.35);
                        m.tone(&mut lead, Lead::Pluck, at, length, m.note(degree - 2) + up, 0.08, -0.35);
                    }
                }
                i += if degree.is_some() { held } else { 1 };
            }
        }
        // Bass.
        let root = m.note(song.chords[bar % 8] - 1);
        let root = if root > 47.0 { root - 24.0 } else { root - 12.0 };
        if !quiet {
            for i in 0..8 {
                let at = start + i as f32 * eighth;
                match (song.beat, song.pump) {
                    (Beat::Soft | Beat::Half, _) => {
                        if matches!(i, 0 | 3 | 6) {
                            m.bass(&mut bass, at, eighth * 1.7, root, 0.30);
                        }
                    }
                    (_, true) => {
                        if i % 2 == 1 {
                            m.bass(&mut bass, at, eighth * 0.8, root + if i == 7 { 12.0 } else { 0.0 }, 0.34);
                        }
                    }
                    (Beat::Factory, _) => {
                        for j in 0..2 {
                            let push = [0.0, 0.0, 12.0, 0.0, 1.0, 0.0, 12.0, -2.0][i];
                            m.bass(&mut bass, at + j as f32 * eighth * 0.5, eighth * 0.4, root + push, if j == 0 { 0.30 } else { 0.20 });
                        }
                    }
                    _ => m.bass(&mut bass, at, eighth * 0.85, root + if i % 2 == 1 { 12.0 } else { 0.0 }, 0.30),
                }
            }
        }
        // Drums.
        let hit = |i: usize| start + i as f32 * eighth * 0.5;
        let (kick, back): (&[usize], &[usize]) = match song.beat {
            Beat::Soft => (&[0, 7, 10], &[4, 12]),
            Beat::House | Beat::Trance => (&[0, 4, 8, 12], &[4, 12]),
            Beat::Wave => (&[0, 6, 8], &[4, 12]),
            Beat::Half => (&[0, 6, 11], &[8]),
            Beat::Factory => (&[0, 3, 4, 8, 11, 12], &[4, 12]),
        };
        if !quiet {
            for i in kick {
                m.kick(&mut drums, hit(*i), 0.85);
                kicks.push(hit(*i) as usize);
            }
            for i in back {
                match song.beat {
                    Beat::House | Beat::Trance => m.clap(&mut drums, hit(*i), 0.75),
                    _ => m.snare(&mut drums, hit(*i), 0.62),
                }
            }
        }
        for i in 0..16 {
            let swing = if i % 2 == 1 { eighth * 0.06 } else { 0.0 };
            let gain = [0.55, 0.22, 0.4, 0.28][i % 4] * if quiet { 0.5 } else { 1.0 };
            let open = matches!(song.beat, Beat::House | Beat::Trance) && i % 4 == 2;
            if song.beat != Beat::Soft || i % 2 == 0 {
                m.hat(&mut drums, hit(i) + swing, gain, open, if i % 2 == 0 { 0.2 } else { -0.25 });
            }
            if song.beat == Beat::Factory && matches!((bar % 2, i), (0, 6) | (0, 14) | (1, 2) | (1, 7) | (1, 10)) {
                m.clang(&mut drums, hit(i), 0.8, if i % 4 == 2 { 0.5 } else { -0.5 });
            }
        }
        // A roll and a sweep into each new part.
        if bar % 8 == 7 {
            for i in 8..16 {
                m.snare(&mut drums, hit(i), 0.16 + 0.05 * (i - 8) as f32);
            }
            m.riser(&mut wash, start, bar_length, 0.22);
        }
        if bar % 8 == 0 {
            m.crash(&mut wash, start, 0.6);
        }
    }
    arp.echo(eighth * 1.5 / R, 0.45, 0.5);
    lead.echo(eighth * 3.0 / R, 0.35, 0.32);
    // Everything held ducks under the kick and breathes back up.
    let mut duck = vec![1.0f32; n];
    let depth = match song.beat {
        Beat::House | Beat::Trance => 0.75,
        Beat::Factory | Beat::Wave => 0.45,
        _ => 0.25,
    };
    for k in kicks {
        for i in 0..(R * 0.28) as usize {
            let at = (k + i) % n;
            duck[at] = duck[at].min(1.0 - depth * (1.0 - i as f32 / (R * 0.28)).powi(2));
        }
    }
    for bus in [&mut pads, &mut arp, &mut bass] {
        for (i, d) in duck.iter().enumerate() {
            bus.l[i] *= d;
            bus.r[i] *= d;
        }
    }
    let mut send = Bus::new(n);
    send.mix(&pads, 0.6);
    send.mix(&arp, 0.8);
    send.mix(&lead, 0.7);
    let hall = send.room(1.55, 0.32);
    let mut clatter = Bus::new(n);
    clatter.mix(&drums, 0.16);
    clatter.mix(&wash, 0.6);
    let plate = clatter.room(0.8, 0.5);
    let mut tune = Bus::new(n);
    tune.mix(&pads, 1.0);
    tune.mix(&arp, 1.0);
    tune.mix(&lead, 1.0);
    tune.mix(&hall, 0.85);
    let mut drive = Bus::new(n);
    drive.mix(&drums, 0.62);
    drive.mix(&bass, 0.95);
    drive.mix(&wash, 0.5);
    drive.mix(&plate, 0.7);
    [tune, drive].map(|bus| {
        let peak = bus.l.iter().chain(&bus.r).fold(0.01f32, |p, v| p.max(v.abs()));
        let gain = (0.95 / peak).min(1.6) * 1.35;
        bus.l.iter().zip(&bus.r).flat_map(|(l, r)| [l, r]).map(|v| (v * gain).tanh() * 0.72).collect()
    })
}

/// A sound file of 16-bit samples.
pub fn wav(samples: &[f32], channels: u16) -> Vec<u8> {
    let size = samples.len() as u32 * 2;
    let mut out = Vec::with_capacity(size as usize + 44);
    out.extend(b"RIFF");
    out.extend((36 + size).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(channels.to_le_bytes());
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * channels as u32 * 2).to_le_bytes());
    out.extend((channels * 2).to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(size.to_le_bytes());
    for s in samples {
        out.extend(((s.clamp(-1.0, 1.0) * 32_000.0) as i16).to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn songs_are_loud_clean_and_loop() {
        for (i, song) in SONGS.iter().enumerate() {
            assert!(song.tune.iter().all(|t| t.len() == 8));
            for (layer, s) in render(i).iter().enumerate() {
                assert!(s.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
                let rms = (s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32).sqrt();
                assert!(rms > 0.05 && rms < 0.5, "song {i} layer {layer} rms {rms}");
                let bias = s.iter().sum::<f32>() / s.len() as f32;
                assert!(bias.abs() < 0.02, "song {i} layer {layer} leans {bias}");
                // No click where it comes round.
                assert!((s[0] - s[s.len() - 2]).abs() < 0.6);
            }
            if let Some(dir) = std::env::var_os("SONGS") {
                let [tune, drive] = render(i);
                let both: Vec<f32> = tune.iter().zip(&drive).map(|(a, b)| (a + b) * 0.6).collect();
                std::fs::write(std::path::Path::new(&dir).join(format!("song{i}.wav")), wav(&both, 2)).unwrap();
            }
        }
    }
}
