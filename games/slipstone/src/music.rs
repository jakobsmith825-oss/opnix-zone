//! The soundtrack: a small synthesiser and the songs written for it. Each song is rendered once,
//! in the background, as two layers that play together: the tune, and the drive (drums and bass)
//! that swells the faster you roll.

use oz_core::rng::Rng;
use std::f32::consts::{PI, TAU};

pub const RATE: u32 = 44_100;
const R: f32 = RATE as f32;

struct Song {
    name: &'static str,
    /// 0 the menu, 1-5 a world, 6 the endless runs.
    home: u8,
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
    /// A second tune and its chords, four bars played twice. (Songs without one go up high instead.)
    other: Option<([i32; 4], [&'static str; 4])>,
    pad: Pad,
    /// 0..1: how late the notes between the beats come.
    swing: f32,
}

/// What a song has unless it says otherwise.
const PLAIN: Song = Song {
    name: "", home: 0, bpm: 120.0, key: 48, scale: MAJOR, chords: [1; 8], tune: ["--------"; 8],
    lead: Lead::Bell, arp: [0; 8], arp_voice: Lead::Pluck, beat: Beat::Soft, grit: 0.2, pump: false, seed: 0,
    other: None, pad: Pad::Warm, swing: 0.0,
};

#[derive(Clone, Copy, PartialEq)]
enum Pad {
    Warm,
    Choir,
    Organ,
    Glass,
}

#[derive(Clone, Copy, PartialEq)]
enum Lead {
    Saw,
    Bell,
    Pluck,
    Square,
    /// A plucked string.
    String,
    Organ,
    Flute,
    Brass,
    Marimba,
    Chip,
}

#[derive(Clone, Copy, PartialEq)]
enum Beat {
    Soft,
    House,
    Wave,
    Half,
    Factory,
    Trance,
    /// Fast and broken up.
    Break,
    Funk,
    Disco,
    Trap,
    Drums,
}

const MAJOR: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
const LYDIAN: [i32; 7] = [0, 2, 4, 6, 7, 9, 11];
const MINOR: [i32; 7] = [0, 2, 3, 5, 7, 8, 10];
const DORIAN: [i32; 7] = [0, 2, 3, 5, 7, 9, 10];
const PHRYGIAN: [i32; 7] = [0, 1, 3, 5, 7, 8, 10];
const MIXO: [i32; 7] = [0, 2, 4, 5, 7, 9, 10];
const HARMONIC: [i32; 7] = [0, 2, 3, 5, 7, 8, 11];

const SONGS: &[Song] = &[
    Song {
        name: "SLIPSTONE", home: 0,
        bpm: 98.0, key: 50, scale: MAJOR, chords: [4, 1, 5, 6, 4, 1, 5, 3],
        tune: ["6---5-3-", "5-------", "a---7-5-", "6-------", "6---a-c-", "b-a-5---", "7---b-7-", "a-------"],
        lead: Lead::Bell, arp: [0, 2, 1, 3, 2, 4, 3, 1], arp_voice: Lead::Pluck, beat: Beat::Soft, grit: 0.1, pump: false, seed: 1, ..PLAIN
    },
    Song {
        name: "GREENHOUSE LIGHTS", home: 1,
        bpm: 122.0, key: 48, scale: LYDIAN, chords: [1, 5, 6, 3, 1, 5, 2, 5],
        tune: ["3-5-a-5-", "b-a-7-5-", "6-a-c-b-", "a-7-5---", "3-5-a-c-", "e-d-b-7-", "a-b-d-f-", "e---b---"],
        lead: Lead::Pluck, arp: [0, 1, 2, 3, 4, 3, 2, 1], arp_voice: Lead::Bell, beat: Beat::House, grit: 0.15, pump: true, seed: 2, ..PLAIN
    },
    Song {
        name: "WET NEON", home: 2,
        bpm: 108.0, key: 45, scale: MINOR, chords: [1, 6, 3, 7, 1, 6, 4, 5],
        tune: ["5-5-a-b-", "c--b--a-", "5-5-a-b-", "b--a--7-", "c-c-d-e-", "f--e--c-", "d-d-c-b-", "a---7---"],
        lead: Lead::Saw, arp: [0, 2, 4, 2, 0, 2, 4, 5], arp_voice: Lead::Square, beat: Beat::Wave, grit: 0.45, pump: false, seed: 3, ..PLAIN
    },
    Song {
        name: "FIRST ICE", home: 3,
        bpm: 126.0, key: 52, scale: DORIAN, chords: [1, 3, 7, 4, 1, 3, 7, 4],
        tune: ["5---a---", "c---b---", "d---b---", "a---6---", "5---a-c-", "e---d---", "c-b-a-b-", "a-------"],
        lead: Lead::Bell, arp: [0, 3, 1, 4, 2, 5, 3, 1], arp_voice: Lead::Bell, beat: Beat::Half, grit: 0.2, pump: false, seed: 4, ..PLAIN
    },
    Song {
        name: "BLAST FURNACE", home: 4,
        bpm: 134.0, key: 40, scale: PHRYGIAN, chords: [1, 1, 2, 7, 1, 1, 6, 2],
        tune: ["a.a.b.a.", "a.a.d.c.", "b.b.c.b.", "7.a.b.7.", "e.e.f.e.", "e.d.c.b.", "f.e.d.c.", "b-c-b-7-"],
        lead: Lead::Square, arp: [0, 0, 3, 0, 0, 4, 0, 1], arp_voice: Lead::Square, beat: Beat::Factory, grit: 0.95, pump: false, seed: 5, ..PLAIN
    },
    Song {
        name: "ESCAPE VELOCITY", home: 5,
        bpm: 132.0, key: 41, scale: MINOR, chords: [1, 6, 7, 5, 1, 6, 3, 7],
        tune: ["a-.a-.c-", "c-.c-.b-", "b-.b-.d-", "e---d-c-", "a-.a-.e-", "f-.e-.c-", "d-.d-.e-", "g---e---"],
        lead: Lead::Saw, arp: [0, 1, 2, 4, 3, 2, 5, 4], arp_voice: Lead::Saw, beat: Beat::Trance, grit: 0.55, pump: true, seed: 6, ..PLAIN
    },
    Song {
        name: "MARBLE RUN", home: 0,
        bpm: 112.0, key: 53, scale: MIXO, chords: [1, 7, 4, 1, 1, 7, 4, 5],
        tune: ["5-5-a-5-", "4-6-b---", "6-4-6-a-", "5-------", "5-5-a-c-", "d-b-7-6-", "6-a-b-c-", "b-------"],
        lead: Lead::Marimba, arp: [0, 2, 1, 2, 3, 2, 1, 2], arp_voice: Lead::String, beat: Beat::Funk, grit: 0.3, pump: false, seed: 7,
        other: Some(([6, 4, 1, 5], ["c-c-a---", "6-a-c---", "e-c-a---", "b-7-5---"])), pad: Pad::Warm, swing: 0.3,
    },
    Song {
        name: "SUNDAY SHELF", home: 0,
        bpm: 86.0, key: 51, scale: MAJOR, chords: [1, 6, 2, 5, 1, 6, 4, 5],
        tune: ["3---5---", "6---5-3-", "4---6---", "7---5---", "a---5---", "c---a-6-", "6---4---", "5-------"],
        lead: Lead::String, arp: [0, 1, 2, 3, 2, 1, 2, 1], arp_voice: Lead::Marimba, beat: Beat::Soft, grit: 0.05, pump: false, seed: 8,
        other: Some(([4, 5, 3, 6], ["a---c---", "b---7---", "7---5---", "6-------"])), pad: Pad::Glass, swing: 0.45,
    },
    Song {
        name: "CLOUD NURSERY", home: 1,
        bpm: 104.0, key: 55, scale: MAJOR, chords: [1, 3, 4, 5, 1, 3, 4, 1],
        tune: ["5---3-5-", "7---5---", "6-a-6-4-", "5-------", "a---5-a-", "b---7---", "c-a-6---", "a-------"],
        lead: Lead::Flute, arp: [0, 2, 4, 2, 3, 2, 1, 2], arp_voice: Lead::String, beat: Beat::Soft, grit: 0.1, pump: false, seed: 9,
        other: Some(([2, 5, 6, 4], ["6-4-6---", "7-5-7---", "a-6-c---", "c---a---"])), pad: Pad::Glass, swing: 0.3,
    },
    Song {
        name: "KITE STRING", home: 1,
        bpm: 128.0, key: 50, scale: MIXO, chords: [1, 4, 1, 7, 1, 4, 7, 1],
        tune: ["a-5-a-c-", "a-6-4---", "5-a-c-e-", "d-b-7---", "e-c-a-c-", "d-c-a-6-", "7-b-d-b-", "a-------"],
        lead: Lead::String, arp: [0, 2, 3, 2, 4, 3, 2, 1], arp_voice: Lead::String, beat: Beat::Disco, grit: 0.2, pump: true, seed: 10,
        other: Some(([6, 7, 1, 4], ["c---a-c-", "d---b-d-", "e---c-e-", "f-d-a---"])), pad: Pad::Warm, swing: 0.0,
    },
    Song {
        name: "PETAL STORM", home: 1,
        bpm: 140.0, key: 45, scale: DORIAN, chords: [1, 4, 1, 4, 3, 7, 1, 1],
        tune: ["a---c-e-", "d-c-a---", "e---c-a-", "6-a-b-d-", "e-g-e-c-", "d-b-7---", "a-b-c-e-", "a-------"],
        lead: Lead::Flute, arp: [0, 1, 2, 3, 4, 5, 4, 2], arp_voice: Lead::Bell, beat: Beat::Break, grit: 0.3, pump: false, seed: 11,
        other: Some(([6, 7, 1, 1], ["c---f---", "d---b---", "c---e---", "a-------"])), pad: Pad::Glass, swing: 0.0,
    },
    Song {
        name: "LAST TRAM", home: 2,
        bpm: 96.0, key: 43, scale: DORIAN, chords: [1, 1, 4, 4, 6, 7, 1, 1],
        tune: ["..5-a-c-", "--b-a---", "..6-a-d-", "--c-a---", "..a-c-f-", "--d-b---", "c-a-5-7-", "a-------"],
        lead: Lead::Organ, arp: [0, 0, 2, 0, 3, 0, 2, 1], arp_voice: Lead::Pluck, beat: Beat::Funk, grit: 0.4, pump: false, seed: 12,
        other: Some(([4, 5, 1, 1], ["d---a---", "e---b---", "c-b-a-c-", "5-------"])), pad: Pad::Organ, swing: 0.35,
    },
    Song {
        name: "RAIN ON CHROME", home: 2,
        bpm: 88.0, key: 49, scale: MINOR, chords: [1, 6, 4, 5, 1, 6, 7, 7],
        tune: ["c-----a-", "c-----e-", "d-----a-", "b-------", "e-----c-", "f-----c-", "d-----b-", "b-------"],
        lead: Lead::Brass, arp: [0, 2, 4, 5, 4, 2, 1, 2], arp_voice: Lead::Bell, beat: Beat::Trap, grit: 0.35, pump: false, seed: 13,
        other: Some(([6, 7, 3, 1], ["a-c-f---", "d-b-g---", "e-g-e---", "c-------"])), pad: Pad::Choir, swing: 0.0,
    },
    Song {
        name: "ARCADE AFTER DARK", home: 2,
        bpm: 138.0, key: 47, scale: MINOR, chords: [1, 7, 6, 7, 1, 7, 6, 5],
        tune: ["a-a.c-e-", "d-d.b-7-", "c-c.f-c-", "d-b-d---", "e-e.c-a-", "b-b.d-f-", "f-e-c-a-", "b-----7-"],
        lead: Lead::Chip, arp: [0, 1, 2, 3, 0, 1, 2, 4], arp_voice: Lead::Chip, beat: Beat::Disco, grit: 0.5, pump: true, seed: 14,
        other: Some(([4, 1, 5, 1], ["d-f-a-d-", "c-e-a-c-", "b-e-b-7-", "a-------"])), pad: Pad::Warm, swing: 0.0,
    },
    Song {
        name: "GLACIER STEPS", home: 3,
        bpm: 92.0, key: 57, scale: LYDIAN, chords: [1, 2, 1, 2, 6, 5, 2, 1],
        tune: ["5-----3-", "4-----6-", "5-----a-", "b-6-----", "a-----6-", "7-----5-", "6-----4-", "3-------"],
        lead: Lead::Marimba, arp: [0, 2, 4, 3, 5, 3, 4, 2], arp_voice: Lead::Bell, beat: Beat::Half, grit: 0.1, pump: false, seed: 15,
        other: Some(([3, 4, 5, 1], ["7---b---", "a---6---", "b---7---", "5-------"])), pad: Pad::Glass, swing: 0.0,
    },
    Song {
        name: "SKATE BLADES", home: 3,
        bpm: 174.0, key: 45, scale: MINOR, chords: [1, 1, 6, 6, 3, 3, 7, 7],
        tune: ["a---e---", "--c-a---", "c---f---", "--e-c---", "e---g---", "--e-c---", "d---b---", "7-------"],
        lead: Lead::Bell, arp: [0, 2, 4, 2, 5, 4, 2, 4], arp_voice: Lead::Pluck, beat: Beat::Break, grit: 0.45, pump: false, seed: 16,
        other: Some(([4, 1, 5, 1], ["d---f---", "e---c---", "b---e---", "c---a---"])), pad: Pad::Choir, swing: 0.0,
    },
    Song {
        name: "AURORA", home: 3,
        bpm: 118.0, key: 52, scale: MAJOR, chords: [6, 4, 1, 5, 6, 4, 1, 5],
        tune: ["c---e-c-", "a---c---", "5---a-c-", "b-------", "e---c-e-", "f---d-c-", "e---c-a-", "b---d---"],
        lead: Lead::Flute, arp: [0, 1, 2, 4, 3, 2, 4, 1], arp_voice: Lead::Bell, beat: Beat::House, grit: 0.15, pump: true, seed: 17,
        other: Some(([2, 4, 5, 5], ["d---f---", "f---a---", "d---g---", "b-------"])), pad: Pad::Choir, swing: 0.0,
    },
    Song {
        name: "ANVIL CHOIR", home: 4,
        bpm: 116.0, key: 42, scale: HARMONIC, chords: [1, 4, 5, 1, 6, 4, 5, 5],
        tune: ["a---c---", "d---a---", "b---7---", "a-------", "c---f---", "d---f---", "e---b---", "7-------"],
        lead: Lead::Brass, arp: [0, 0, 2, 0, 0, 2, 3, 2], arp_voice: Lead::Square, beat: Beat::Drums, grit: 0.8, pump: false, seed: 18,
        other: Some(([1, 2, 5, 1], ["e-c-a---", "d-b-f---", "b-7-e---", "c---a---"])), pad: Pad::Choir, swing: 0.0,
    },
    Song {
        name: "SLAG RIVER", home: 4,
        bpm: 100.0, key: 40, scale: PHRYGIAN, chords: [1, 2, 1, 2, 1, 2, 7, 1],
        tune: ["a-..a-b-", "b-..d-b-", "c-..a-c-", "d-c-b---", "e-..c-e-", "f-..d-b-", "d-b-7-b-", "a-------"],
        lead: Lead::Square, arp: [0, 3, 0, 2, 0, 3, 4, 2], arp_voice: Lead::Pluck, beat: Beat::Trap, grit: 0.9, pump: false, seed: 19,
        other: Some(([6, 2, 1, 1], ["c-f-c---", "d-b-f---", "e---c---", "a-------"])), pad: Pad::Warm, swing: 0.0,
    },
    Song {
        name: "CONVEYOR", home: 4,
        bpm: 146.0, key: 45, scale: MINOR, chords: [1, 1, 4, 4, 6, 6, 5, 5],
        tune: ["a.a-c.c-", "e.e-c.a-", "d.d-f.f-", "a.f-d.a-", "c.c-f.f-", "a.c-f.c-", "b.b-e.e-", "g-e-b-7-"],
        lead: Lead::Chip, arp: [0, 2, 0, 3, 0, 2, 4, 3], arp_voice: Lead::Square, beat: Beat::Factory, grit: 0.8, pump: false, seed: 20,
        other: Some(([1, 7, 6, 5], ["e---a---", "d---b---", "c---a---", "b-7-5---"])), pad: Pad::Warm, swing: 0.0,
    },
    Song {
        name: "LOW ORBIT", home: 5,
        bpm: 110.0, key: 48, scale: LYDIAN, chords: [1, 1, 2, 2, 1, 1, 7, 2],
        tune: ["e-----b-", "c-------", "d-----b-", "6-------", "e-----g-", "e-------", "d-----b-", "b-------"],
        lead: Lead::Flute, arp: [0, 2, 4, 5, 7, 5, 4, 2], arp_voice: Lead::Bell, beat: Beat::Half, grit: 0.2, pump: false, seed: 21,
        other: Some(([6, 3, 2, 5], ["c---e---", "b---e---", "d---f---", "g---d---"])), pad: Pad::Choir, swing: 0.0,
    },
    Song {
        name: "ZERO G FUNK", home: 5,
        bpm: 106.0, key: 46, scale: DORIAN, chords: [1, 4, 1, 4, 1, 4, 3, 7],
        tune: ["a.c-a.5-", "6.a-d-a-", "a.c-e.c-", "d-c-a-6-", "e.e-c.a-", "d.f-d-a-", "c-e-g-e-", "d---b---"],
        lead: Lead::Brass, arp: [0, 2, 1, 3, 2, 4, 3, 1], arp_voice: Lead::Organ, beat: Beat::Funk, grit: 0.55, pump: false, seed: 22,
        other: Some(([6, 7, 1, 1], ["c-a-c-f-", "d-b-d-f-", "e---c---", "a-------"])), pad: Pad::Organ, swing: 0.4,
    },
    Song {
        name: "PERIHELION", home: 5,
        bpm: 150.0, key: 44, scale: MINOR, chords: [1, 3, 7, 4, 1, 3, 7, 5],
        tune: ["a-c-e---", "g-e-c---", "d-f-d-b-", "a---d---", "e-c-e-a-", "g-e-g---", "f-d-b-d-", "e---b---"],
        lead: Lead::Saw, arp: [0, 2, 4, 5, 2, 4, 5, 7], arp_voice: Lead::Saw, beat: Beat::Trance, grit: 0.5, pump: true, seed: 23,
        other: Some(([6, 7, 1, 1], ["f-c-f---", "f-d-b---", "e-c-a-c-", "e-------"])), pad: Pad::Choir, swing: 0.0,
    },
    Song {
        name: "NO BRAKES", home: 6,
        bpm: 160.0, key: 45, scale: MINOR, chords: [1, 6, 3, 7, 1, 6, 3, 7],
        tune: ["a-a-e-c-", "f-e-c-a-", "e-e-g-e-", "d-b-7-b-", "a-c-e-a-", "c-a-f-c-", "g-e-c-e-", "f-d-b---"],
        lead: Lead::Saw, arp: [0, 1, 2, 4, 2, 1, 2, 4], arp_voice: Lead::Chip, beat: Beat::Disco, grit: 0.6, pump: true, seed: 24,
        other: Some(([4, 4, 5, 5], ["d---f-a-", "f---d---", "e---g-b-", "b-e-g---"])), pad: Pad::Warm, swing: 0.0,
    },
    Song {
        name: "THE DARK BEHIND", home: 6,
        bpm: 168.0, key: 41, scale: HARMONIC, chords: [1, 1, 6, 6, 4, 4, 5, 5],
        tune: ["a---..c-", "e---c---", "f---..c-", "a---c---", "d---..f-", "a---f---", "e---..g-", "b---7---"],
        lead: Lead::Brass, arp: [0, 2, 3, 2, 0, 2, 3, 4], arp_voice: Lead::Pluck, beat: Beat::Break, grit: 0.7, pump: false, seed: 25,
        other: Some(([1, 6, 4, 5], ["e-c-a---", "f-c-a---", "d-a-f---", "e-b-7---"])), pad: Pad::Choir, swing: 0.0,
    },
    Song {
        name: "HORIZON LINE", home: 6,
        bpm: 124.0, key: 50, scale: MIXO, chords: [1, 7, 4, 4, 1, 7, 4, 5],
        tune: ["5---a---", "b---d---", "c---a---", "6-------", "e---c---", "d---b---", "c-a-6-a-", "b-------"],
        lead: Lead::Organ, arp: [0, 2, 4, 2, 3, 2, 4, 2], arp_voice: Lead::String, beat: Beat::House, grit: 0.25, pump: true, seed: 26,
        other: Some(([2, 4, 1, 5], ["d-f-d---", "c-a-c---", "e-c-g---", "d---b---"])), pad: Pad::Warm, swing: 0.0,
    },
    Song {
        name: "RUNNING TALLY", home: 6,
        bpm: 132.0, key: 43, scale: DORIAN, chords: [1, 1, 7, 7, 4, 4, 1, 5],
        tune: ["a-c-..e-", "c-a-....", "b-d-..f-", "d-b-....", "d-f-..a-", "f-d-....", "e-c-a-c-", "b-----7-"],
        lead: Lead::Marimba, arp: [0, 2, 3, 2, 1, 2, 3, 4], arp_voice: Lead::Marimba, beat: Beat::Drums, grit: 0.4, pump: false, seed: 27,
        other: Some(([6, 3, 7, 1], ["f---c---", "e---g---", "d---f---", "e---a---"])), pad: Pad::Glass, swing: 0.15,
    },
];

pub const COUNT: usize = SONGS.len();

pub fn name(song: usize) -> &'static str {
    SONGS[song % COUNT].name
}

/// The songs of a place, one after another as `turn` goes up.
pub fn of(home: u8, turn: usize) -> usize {
    let there: Vec<usize> = (0..COUNT).filter(|i| SONGS[*i].home == home).collect();
    there[turn % there.len()]
}

/// What the settings call them.
pub const NAMES: [&str; COUNT + 2] = {
    let mut names = ["THE LEVEL'S OWN"; COUNT + 2];
    names[1] = "SHUFFLED";
    let mut i = 0;
    while i < COUNT {
        names[i + 2] = SONGS[i].name;
        i += 1;
    }
    names
};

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
    rng: Rng,
}

impl Maker<'_> {
    /// Midi note of a scale degree counted from 0, any octave.
    fn note(&self, degree: i32) -> f32 {
        (self.song.key + self.song.scale[degree.rem_euclid(7) as usize] + 12 * degree.div_euclid(7)) as f32
    }

    /// Chord tones of a bar, low to high, climbing on past the octave.
    fn root(&self, bar: usize) -> i32 {
        match self.song.other {
            Some((chords, _)) if bar / 8 == 2 => chords[bar % 4] - 1,
            _ => self.song.chords[bar % 8] - 1,
        }
    }

    fn chord(&self, bar: usize, tone: usize) -> i32 {
        let root = self.root(bar);
        root + [0, 2, 4, 6][tone % 4] + if tone % 4 == 3 { 1 } else { 0 } + 7 * (tone / 4) as i32
    }

    fn tone(&mut self, bus: &mut Bus, voice: Lead, start: f32, length: f32, note: f32, gain: f32, pan: f32) {
        let f = hz(note);
        let (n, from) = (length as usize, start as usize);
        let tail = match voice {
            Lead::Bell => R * 1.6,
            Lead::Pluck => R * 0.5,
            Lead::String => R * 1.4,
            Lead::Marimba => R * 0.7,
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
            Lead::String => {
                // A burst of noise going round a delay as long as the note, losing its edge each time.
                let size = R / f - 0.5;
                let (whole, part) = (size.floor() as usize, size.fract());
                let mut line: Vec<f32> = (0..whole + 1).map(|_| self.rng.range(-1.0, 1.0)).collect();
                for _ in 0..2 {
                    for i in 1..line.len() {
                        line[i] = line[i] * 0.55 + line[i - 1] * 0.45;
                    }
                }
                let (mut at, mut last) = (0, 0.0);
                let count = line.len();
                for i in 0..n.min((R * 1.2) as usize) + tail {
                    let now = line[at];
                    let next = line[(at + 1) % count];
                    let tuned = now * part + next * (1.0 - part);
                    line[at] = (tuned + last) * 0.5 * 0.9965;
                    last = tuned;
                    at = (at + 1) % count;
                    let end = 1.0 - i as f32 / (n.min((R * 1.2) as usize) + tail) as f32;
                    bus.add(from + i, tuned * gain * 1.9 * end.min(0.2) * 5.0, pan);
                }
            }
            Lead::Marimba => {
                for i in 0..tail {
                    let t = i as f32 / R;
                    let v = (TAU * f * t).sin() * (-t * 7.0).exp() + (TAU * f * 3.93 * t).sin() * 0.35 * (-t * 26.0).exp() + (TAU * f * 9.2 * t).sin() * 0.12 * (-t * 70.0).exp();
                    bus.add(from + i, v * (t * 900.0).min(1.0) * gain * 1.35, pan);
                }
            }
            Lead::Organ => {
                for i in 0..n + tail {
                    let t = i as f32 / R;
                    let env = (t * 90.0).min(1.0) * if i > n { 1.0 - (i - n) as f32 / tail as f32 } else { 1.0 };
                    let turn = 1.0 + 0.0011 * (TAU * 6.2 * t).sin() / 6.2;
                    let v: f32 = [(0.5, 0.5), (1.0, 1.0), (2.0, 0.6), (3.0, 0.42), (4.0, 0.28), (6.0, 0.12)].iter().map(|(m, k)| (TAU * f * m * t * turn).sin() * k).sum();
                    let click = self.rng.range(-1.0, 1.0) * (-t * 300.0).exp() * 0.3;
                    let v = (v * 0.7 + click).tanh() * (1.0 + 0.18 * (TAU * 6.2 * t).cos());
                    bus.add(from + i, v * env * gain * 0.75, pan + 0.25 * (TAU * 6.2 * t).sin());
                }
            }
            Lead::Flute => {
                let mut filter = Filter::default();
                let mut phase = 0.0f32;
                for i in 0..n + tail {
                    let t = i as f32 / R;
                    let bend = 1.0 + 0.005 * (TAU * 5.0 * t).sin() * (t * 2.0 - 0.4).clamp(0.0, 1.0) - 0.02 * (-t * 40.0).exp();
                    phase = (phase + f * bend / R).fract();
                    let env = (t * 26.0).min(1.0) * if i > n { 1.0 - (i - n) as f32 / tail as f32 } else { 1.0 };
                    let noise = self.rng.range(-1.0, 1.0);
                    let breath = noise - filter.run(noise, f * 1.5, 0.6);
                    let p = phase * TAU;
                    let v = p.sin() + 0.22 * (2.0 * p).sin() + 0.10 * (3.0 * p).sin() + breath * (0.035 + 0.16 * (-t * 22.0).exp());
                    bus.add(from + i, v * env * gain, pan);
                }
            }
            Lead::Brass => {
                let mut filter = Filter::default();
                let mut phases: [f32; 3] = std::array::from_fn(|_| self.rng.unit());
                for i in 0..n + tail {
                    let t = i as f32 / R;
                    let bend = 1.0 - 0.018 * (-t * 28.0).exp() + 0.003 * (TAU * 5.0 * t).sin() * (t * 2.0 - 0.6).clamp(0.0, 1.0);
                    let mut v = 0.0;
                    for (k, p) in phases.iter_mut().enumerate() {
                        let step = f * bend * (1.0 + (k as f32 - 1.0) * 0.0028) / R;
                        *p = (*p + step).fract();
                        v += saw(*p, step);
                    }
                    let env = (t * 60.0).min(1.0) * if i > n { 1.0 - (i - n) as f32 / tail as f32 } else { 0.8 + 0.2 * (-t * 6.0).exp() };
                    let open = 1.0 - (-t * 26.0).exp();
                    let v = filter.run(v / 3.0, 300.0 + f * (1.0 + 4.5 * open * (0.6 + 0.4 * (-t * 3.0).exp())), 0.9);
                    bus.add(from + i, (v * 1.6).tanh() * env * gain * 0.95, pan);
                }
            }
            Lead::Chip => {
                let mut phase = 0.0f32;
                for i in 0..n + tail / 4 {
                    let t = i as f32 / R;
                    let bend = 1.0 + 0.006 * (TAU * 6.0 * t).sin() * (t * 3.0 - 0.5).clamp(0.0, 1.0);
                    let step = f * bend / R;
                    phase = (phase + step).fract();
                    let wide = if t < 0.03 { 0.5 } else { 0.27 };
                    let env = (t * 500.0).min(1.0) * if i > n { 1.0 - (i - n) as f32 / (tail / 4) as f32 } else { 0.7 + 0.3 * (-t * 14.0).exp() };
                    bus.add(from + i, (saw(phase, step) - saw((phase + wide).fract(), step)) * env * gain * 0.42, pan);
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
        match self.song.pad {
            Pad::Warm => {}
            Pad::Choir => {
                // Voices singing "aah": a buzz through the shape of a mouth.
                let (n, fade) = (length as usize, R * 0.3);
                for side in [-0.7, 0.7] {
                    let mut phases = [self.rng.unit(), self.rng.unit()];
                    let mut mouth: [(f32, f32); 3] = Default::default();
                    for i in 0..n + fade as usize {
                        let t = i as f32 / R;
                        let bend = 1.0 + 0.0045 * (TAU * (4.7 + side * 0.4) * t + side).sin();
                        let mut v = 0.0;
                        for (k, p) in phases.iter_mut().enumerate() {
                            let step = f * bend * (1.0 + side * 0.003 + k as f32 * 0.004) / R;
                            *p = (*p + step).fract();
                            v += saw(*p, step);
                        }
                        let mut out = 0.0;
                        for (state, (hz, k)) in mouth.iter_mut().zip([(720.0, 1.0), (1_180.0, 0.55), (2_700.0, 0.22 * (0.5 + bright))]) {
                            let g = 2.0 * (PI * hz / R).sin();
                            let high = v - state.0 - 0.16 * state.1;
                            state.1 += g * high;
                            state.0 += g * state.1;
                            out += state.1 * k * 0.16;
                        }
                        let env = (i as f32 / fade).min(1.0) * ((n as f32 + fade - i as f32) / fade).min(1.0);
                        bus.add(start as usize + i, out * env * gain * 1.9, side);
                    }
                }
                return;
            }
            Pad::Organ | Pad::Glass => {
                let glass = self.song.pad == Pad::Glass;
                let parts: &[(f32, f32)] = if glass { &[(1.0, 0.9), (2.0, 0.35), (3.01, 0.18), (5.02, 0.08)] } else { &[(0.5, 0.35), (1.0, 0.8), (2.0, 0.5), (3.0, 0.3), (4.0, 0.16)] };
                let (n, fade) = (length as usize, R * if glass { 0.35 } else { 0.05 });
                for i in 0..n + fade as usize {
                    let t = i as f32 / R;
                    let env = (i as f32 / fade).min(1.0) * ((n as f32 + fade - i as f32) / fade).min(1.0);
                    let slow = if glass { 0.7 + 0.3 * (TAU * 0.6 * t + note).sin() } else { 1.0 + 0.15 * (TAU * 1.1 * t).sin() };
                    let v: f32 = parts.iter().map(|(m, k)| (TAU * f * m * t).sin() * k).sum();
                    bus.add(start as usize + i, v * env * slow * gain * if glass { 1.1 } else { 0.8 }, (t * 0.9 + note).sin() * 0.6);
                }
                return;
            }
        }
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

    fn tom(&mut self, bus: &mut Bus, start: f32, gain: f32, note: f32, pan: f32) {
        let mut phase = 0.0f32;
        for i in 0..(R * 0.32) as usize {
            let t = i as f32 / R;
            phase += note * (1.0 + 0.8 * (-t * 28.0).exp()) / R;
            let skin = self.rng.range(-1.0, 1.0) * (-t * 90.0).exp() * 0.25;
            bus.add(start as usize + i, ((TAU * phase).sin() * (-t * 11.0).exp() + skin) * gain, pan);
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
    const BARS: usize = 40;
    let n = (eighth * 8.0 * BARS as f32) as usize;
    let mut m = Maker { song, rng: Rng::new(song.seed) };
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
            m.pad(&mut pads, start, bar_length, note, 0.11, [0.35, 0.55, 0.9, 0.5, 0.8][part]);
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
            let line = match song.other {
                Some((_, tune)) if part == 2 => tune[bar % 4],
                _ => song.tune[bar % 8],
            }
            .as_bytes();
            let mut i = 0;
            while i < 8 {
                let degree = match line[i] {
                    c @ b'1'..=b'7' => Some((c - b'1') as i32),
                    c @ b'a'..=b'g' => Some((c - b'a') as i32 + 7),
                    _ => None,
                };
                let held = 1 + line[i + 1..].iter().take_while(|c| **c == b'-').count();
                if let Some(mut degree) = degree {
                    // On the strong beats the tune agrees with the chord under it.
                    if song.other.is_some() && i % 4 == 0 {
                        degree += [0, -1, 0, -1, 0, -1, 1][(degree - m.root(bar)).rem_euclid(7) as usize];
                    }
                    let at = start + i as f32 * eighth;
                    let length = held as f32 * eighth * if song.beat == Beat::Factory && held == 1 { 0.6 } else { 0.92 };
                    let at = at + if i % 2 == 1 { song.swing * eighth * 0.3 } else { 0.0 };
                    let up = if song.key < 46 { 24.0 } else { 12.0 };
                    let note = m.note(degree) + up;
                    m.tone(&mut lead, song.lead, at, length, note, if quiet { 0.16 } else { 0.24 }, 0.0);
                    if part == 4 || part == 2 && song.other.is_none() {
                        m.tone(&mut lead, if matches!(song.lead, Lead::Saw | Lead::Brass | Lead::Organ) { Lead::Pluck } else { song.lead }, at, length, note + 12.0, 0.08, 0.35);
                        m.tone(&mut lead, Lead::Pluck, at, length, m.note(degree - 2) + up, 0.08, -0.35);
                    }
                }
                i += if degree.is_some() { held } else { 1 };
            }
        }
        // Bass.
        let root = m.note(m.root(bar));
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
                    (Beat::Trap, _) => {
                        if matches!(i, 0 | 5) {
                            m.bass(&mut bass, at, eighth * if i == 0 { 3.6 } else { 2.6 }, root, 0.40);
                        }
                    }
                    (Beat::Break, _) => {
                        if matches!(i, 0 | 3 | 5) {
                            m.bass(&mut bass, at, eighth * [2.6, 0.0, 0.0, 1.6, 0.0, 2.6][i], root + if i == 5 { 7.0 } else { 0.0 }, 0.36);
                        }
                    }
                    (Beat::Funk, _) => {
                        // On the one, then around it.
                        for (when, high, long) in [(0, 0.0, 1.4), (3, 0.0, 0.7), (4, 12.0, 0.6), (7, 7.0, 0.7), (10, 0.0, 0.8), (13, 10.0, 0.6), (14, 12.0, 0.6)] {
                            if when / 2 == i {
                                let late = if when % 2 == 1 { 0.5 + song.swing * 0.15 } else { 0.0 };
                                m.bass(&mut bass, at + late * eighth, eighth * long, root + high, 0.32);
                            }
                        }
                    }
                    (Beat::Drums, _) => {
                        if matches!(i, 0 | 3 | 4 | 6) {
                            m.bass(&mut bass, at, eighth * 0.9, root + if i == 6 { 7.0 } else { 0.0 }, 0.32);
                        }
                    }
                    (Beat::Disco, _) => m.bass(&mut bass, at, eighth * 0.62, root + if i % 2 == 1 { 12.0 } else { 0.0 }, 0.32),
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
        let hit = |i: usize| start + (i as f32 + if i % 2 == 1 { song.swing * 0.3 } else { 0.0 }) * eighth * 0.5;
        let (kick, back): (&[usize], &[usize]) = match song.beat {
            Beat::Soft => (&[0, 7, 10], &[4, 12]),
            Beat::House | Beat::Trance | Beat::Disco => (&[0, 4, 8, 12], &[4, 12]),
            Beat::Break => if bar % 2 == 0 { (&[0, 10], &[4, 12]) } else { (&[0, 7, 10], &[4, 14]) },
            Beat::Funk => (&[0, 3, 10], &[4, 12]),
            Beat::Trap => if bar % 2 == 0 { (&[0, 10], &[8]) } else { (&[0, 3, 10, 14], &[8]) },
            Beat::Drums => (&[0, 6, 8, 14], &[12]),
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
                    Beat::House | Beat::Trance | Beat::Disco | Beat::Trap => m.clap(&mut drums, hit(*i), 0.75),
                    _ => m.snare(&mut drums, hit(*i), 0.62),
                }
            }
        }
        // Softer strokes between the loud ones.
        let ghosts: &[usize] = match song.beat {
            Beat::Break => &[7, 9, 15],
            Beat::Funk => &[7, 9, 14],
            _ => &[],
        };
        for i in ghosts.iter().filter(|_| !quiet) {
            m.snare(&mut drums, hit(*i), 0.17);
        }
        if song.beat == Beat::Drums {
            for (i, note, pan) in [(2, 150.0, -0.4), (3, 150.0, -0.4), (5, 110.0, 0.1), (7, 190.0, 0.5), (10, 110.0, 0.1), (11, 150.0, -0.4), (13, 190.0, 0.5), (15, 82.0, 0.0)] {
                m.tom(&mut drums, hit(i), if quiet { 0.22 } else { 0.42 }, note, pan);
            }
        }
        if song.beat == Beat::Trap && !quiet {
            // Hats that stutter.
            for (i, count) in [(6, 3), (14, if bar % 4 == 3 { 6 } else { 2 })] {
                for k in 0..count {
                    m.hat(&mut drums, hit(i) + k as f32 * eighth / count as f32, 0.22, false, 0.3);
                }
            }
        }
        for i in 0..16 {
            let swing = if i % 2 == 1 { eighth * 0.06 } else { 0.0 };
            let gain = [0.55, 0.22, 0.4, 0.28][i % 4] * if quiet { 0.5 } else { 1.0 };
            let open = matches!(song.beat, Beat::House | Beat::Trance | Beat::Disco) && i % 4 == 2;
            if !matches!(song.beat, Beat::Soft | Beat::Break | Beat::Drums) || i % 2 == 0 {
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
        Beat::House | Beat::Trance | Beat::Disco => 0.75,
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
        // (The quick test hears every fourth; `SONGS=folder` makes and checks them all.)
        let all = std::env::var_os("SONGS").is_some();
        for (i, song) in SONGS.iter().enumerate() {
            assert!(song.home < 7 && !SONGS[..i].iter().any(|s| s.name == song.name));
            assert!(song.tune.iter().all(|t| t.len() == 8));
            if !all && i % 4 != 1 {
                continue;
            }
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
