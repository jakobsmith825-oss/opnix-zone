//! The music. Nothing here is a recording: each piece says who plays, what they play, and
//! how frightened you must be before they come in, and it is played as you go, a little
//! differently every time. One tune runs under all of it: what they sang to Wren.

use super::{band::I, tone::Dice};

/// What a player does.
pub enum P {
    /// Holds this many notes of the chord, bar after bar.
    Pad(u8),
    /// One low note held under everything: which step of the scale.
    Under(i8),
    /// A bar of steps: 0 to 7 is a note of the chord from the bottom up, `-` holds, `.` rests.
    Turn(&'static str),
    /// A tune in steps of the scale, over this many bars. `'` is up and `,` down an octave.
    Tune(&'static str, u32),
    /// Now and then, a note of the scale, with nobody asking: how likely each beat.
    Stray(f32),
    /// A bar of blows: `X` hard, `x` soft, `o` hardly.
    Beat(&'static str),
    /// Once every so many bars, one note of the scale.
    Toll(u32, i8),
    /// Backwards, so that it arrives on the first beat of every so many bars.
    Into(u32),
}

pub struct Line {
    pub who: I,
    /// How frightened: it comes in at the first and is gone after the second.
    pub heat: (f32, f32),
    pub gain: f32,
    pub pan: f32,
    pub octave: i8,
    /// Which stretches of eight bars it plays in, going round; empty is all of them.
    pub when: &'static str,
    pub plays: P,
}

pub struct Piece {
    pub name: &'static str,
    pub beat: f32,
    /// Beats in a bar.
    pub bar: u32,
    pub root: i8,
    pub mode: [i8; 7],
    /// One to a bar: how far above the root, and what is on it.
    pub chords: &'static [(i8, &'static [i8])],
    pub lines: &'static [Line],
    /// Begins at once, over whatever was there.
    pub sudden: bool,
}

const MINOR: [i8; 7] = [0, 2, 3, 5, 7, 8, 10];
const HARMONIC: [i8; 7] = [0, 2, 3, 5, 7, 8, 11];
const PHRYGIAN: [i8; 7] = [0, 1, 3, 5, 7, 8, 10];
const DORIAN: [i8; 7] = [0, 2, 3, 5, 7, 9, 10];
const LOCRIAN: [i8; 7] = [0, 1, 3, 5, 6, 8, 10];
const HUNGARIAN: [i8; 7] = [0, 2, 3, 6, 7, 8, 11];

const M: &[i8] = &[0, 3, 7, 12];
const J: &[i8] = &[0, 4, 7, 12];
const DIM: &[i8] = &[0, 3, 6, 9];
const SUS: &[i8] = &[0, 5, 7, 12];
const TWO: &[i8] = &[0, 2, 7, 14];
const SEV: &[i8] = &[0, 4, 7, 10];
const NINE: &[i8] = &[0, 3, 10, 14];
const COLD: &[i8] = &[0, 3, 7, 11];
const HURT: &[i8] = &[0, 1, 7, 13];
const FIFTH: &[i8] = &[0, 7, 12, 19];
const NEAR: &[i8] = &[0, 1, 6, 7];

/// What they sang to her. Eight bars of three.
const SONG: &str = "5 - 3 | 4 - 2 | 3 2 1 | 2 - - | 5 - 3 | 6 - 5 | 4 3 2 | 1 - -";
/// The other half of it, which almost nobody remembers.
const REST: &str = "5 - 1' | 7 - 5 | 6 5 4 | 5 - - | 3 - 5 | 4 - 2 | 3 2 7, | 1 - -";
/// The same in fours, for those who march.
const SONG4: &str = "5 - - 3 | 4 - - 2 | 3 - 2 1 | 2 - - - | 5 - - 3 | 6 - - 5 | 4 - 3 2 | 1 - - -";

const fn l(who: I, from: f32, to: f32, gain: f32, pan: f32, octave: i8, when: &'static str, plays: P) -> Line {
    Line { who, heat: (from, to), gain, pan, octave, when, plays }
}
const CALM: f32 = 1.3;
const ALL: f32 = 9.0;

use I::*;
use P::*;

const PLAIN: Piece = Piece { name: "", beat: 60.0, bar: 4, root: 38, mode: MINOR, chords: &[(0, M)], lines: &[], sudden: false };

// ---- above ground ---

pub static TITLE: Piece = Piece {
    name: "WHAT THEY SANG", beat: 63.0, bar: 3, root: 38, chords: &[(0, M), (5, M), (8, J), (7, SUS), (0, M), (8, J), (10, J), (0, M)],
    lines: &[
        l(Drone, 0.0, ALL, 0.30, 0.0, 0, "", Under(1)),
        l(Box, 0.0, ALL, 0.36, 0.15, 3, "x.x.", Tune(SONG, 8)),
        l(Box, 0.0, ALL, 0.30, 0.15, 3, ".x..", Tune(REST, 8)),
        l(Child, 0.0, ALL, 0.20, -0.1, 3, "...x", Tune(SONG, 8)),
        l(Strings, 0.0, ALL, 0.15, -0.35, 1, ".xxx", Pad(3)),
        l(Cello, 0.0, ALL, 0.20, 0.35, 1, "..xx", Tune("1 - - | - 5, 1 | 3 - - | 2 - - | 1 - - | 6, - - | 7, - - | 1 - -", 8)),
        l(Bell, 0.0, ALL, 0.22, 0.5, 0, "", Toll(8, 1)),
        l(Wail, 0.0, ALL, 0.10, -0.7, 2, "", Stray(0.03)),
        l(Rise, 0.0, ALL, 0.16, 0.0, 0, ".x.x", Into(8)),
    ], ..PLAIN
};
pub static HOME: Piece = Piece {
    name: "LOWMARCH", beat: 72.0, bar: 3, root: 45, mode: DORIAN, chords: &[(0, M), (0, M), (10, J), (0, M), (3, J), (10, J), (5, M), (7, M)],
    lines: &[
        l(Reed, 0.0, ALL, 0.13, -0.3, 0, "x.xx", Pad(2)),
        l(Lute, 0.0, ALL, 0.28, 0.35, 0, "", Turn("0 . 2 . 1 .")),
        l(Reed, 0.0, ALL, 0.17, -0.2, 1, ".x.x", Tune("1 - 2 | 3 - 5 | 4 - 2 | 1 - - | 5 - 4 | 3 - 2 | 1 2 7, | 1 - -", 8)),
        l(Cello, 0.0, ALL, 0.16, 0.2, 0, "..xx", Tune("1 - - | 5, - - | 7, - - | 1 - - | 3 - - | 2 - - | 4, - - | 5, - -", 8)),
        l(Lute, 0.0, ALL, 0.22, 0.5, 1, "...x", Tune(SONG, 8)),
        l(Frame, 0.0, ALL, 0.10, 0.0, 0, ".xxx", Beat("x . . o . o")),
        l(Drone, 0.0, ALL, 0.12, 0.0, 0, "", Under(1)),
        l(Bell, 0.0, ALL, 0.10, -0.6, 0, "", Toll(16, 1)),
    ], ..PLAIN
};
/// The same street when fewer lamps are lit. They have begun to forget how it goes.
pub static HOME_LATE: Piece = Piece {
    name: "FEWER LAMPS", beat: 56.0, bar: 3, root: 43, mode: MINOR, chords: &[(0, M), (0, NINE), (8, J), (8, J), (5, M), (0, M), (7, SUS), (7, M)],
    lines: &[
        l(Reed, 0.0, ALL, 0.12, -0.3, 0, "x.x.", Pad(2)),
        l(Lute, 0.0, ALL, 0.22, 0.35, 0, ".xxx", Turn("0 . . . 1 .")),
        l(Piano, 0.0, ALL, 0.24, 0.1, 1, "", Tune("5 - 3 | 4 - . | . . . | 2 - - | 5 - 3 | . . . | 4 . . | . . .", 8)),
        l(Viol, 0.0, ALL, 0.08, -0.5, 2, ".x.x", Tune("5 - - | - - - | 6 - - | - - - | 5 - - | 4 - - | 2 - - | - - -", 8)),
        l(Drone, 0.0, ALL, 0.18, 0.0, 0, "", Under(1)),
        l(Bell, 0.0, ALL, 0.13, -0.6, 0, "", Toll(16, 1)),
        l(Wail, 0.0, ALL, 0.07, 0.7, 1, "", Stray(0.03)),
    ], ..PLAIN
};

// ---- the way down: quiet until it isn't ---

pub static CRYPT: Piece = Piece {
    name: "WHERE THE RINGERS ARE KEPT", beat: 66.0, root: 38, mode: PHRYGIAN, chords: &[(0, M), (0, M), (1, J), (0, M), (0, M), (8, J), (1, J), (0, FIFTH)],
    lines: &[
        l(Drone, 0.0, ALL, 0.34, 0.0, 0, "", Under(1)),
        l(Men, 0.0, ALL, 0.15, -0.2, 0, ".xx.", Pad(2)),
        l(Bell, 0.0, CALM, 0.13, 0.5, 1, "", Toll(4, 1)),
        l(Piano, 0.0, CALM, 0.20, 0.2, 1, "x..x", Tune("1 - - 2 | b3 - - - | 2 - 1 - | - - - - | 5 - - 4 | 6 - 5 - | 2 - - - | 1 - - -", 8)),
        l(Bones, 0.0, ALL, 0.10, -0.6, 0, "", Stray(0.07)),
        l(Bass, 0.6, ALL, 0.30, 0.0, 0, "", Turn("0 - 0 - . . 0 0")),
        l(Shiver, 0.7, ALL, 0.13, -0.5, 1, "", Pad(2)),
        l(Frame, 0.6, ALL, 0.22, 0.2, 0, "", Beat("X . . x . . x .")),
        l(Cello, 1.4, ALL, 0.32, 0.3, 1, "", Turn("0 0 2 0 1 0 2 1 0 0 2 0 3 2 1 0")),
        l(Taiko, 1.4, ALL, 0.52, 0.0, 0, "", Beat("X . . X . . X . X . . x X . x x")),
        l(Bones, 1.4, ALL, 0.24, 0.5, 0, "", Beat(". . X . . . X . . . X . . x X x")),
        l(Brass, 1.5, ALL, 0.20, -0.2, 0, ".x", Tune("1 - - - | - - - - | b2 - - - | 1 - - - | 1 - - - | 6 - - - | b2 - - - | 1 - - -", 8)),
        l(Men, 1.5, ALL, 0.26, 0.0, 1, "x.", Turn("0 - . . 0 - . .")),
        l(Rise, 1.0, ALL, 0.20, 0.0, 0, "", Into(4)),
    ], ..PLAIN
};
pub static DROWNED: Piece = Piece {
    name: "THE WATER CAME IN ONE NIGHT", beat: 54.0, root: 36, mode: MINOR, chords: &[(0, NINE), (0, NINE), (8, COLD), (8, COLD), (3, COLD), (3, COLD), (5, NINE), (7, SUS)],
    lines: &[
        l(Drone, 0.0, ALL, 0.30, 0.0, 0, "", Under(1)),
        l(Glass, 0.0, ALL, 0.16, -0.4, 2, "", Pad(3)),
        l(Harp, 0.0, CALM, 0.22, 0.4, 2, "xx.x", Turn("0 . 1 . 2 . 3 . 2 . 1 . . . . .")),
        l(Choir, 0.0, ALL, 0.10, 0.0, 2, "..xx", Tune("5 - - - | - - 4 - | 3 - - - | - - - - | 7, - - - | 2 - - - | 1 - - - | - - - -", 8)),
        l(Drip, 0.0, ALL, 0.12, 0.7, 0, "", Stray(0.16)),
        l(Wail, 0.0, ALL, 0.10, -0.7, 1, "", Stray(0.05)),
        l(Bass, 0.6, ALL, 0.32, 0.0, 0, "", Turn("0 - - - . 0 - -")),
        l(Heart, 0.6, ALL, 0.40, 0.0, 0, "", Beat("X . . .")),
        l(Shiver, 1.3, ALL, 0.20, 0.3, 1, "", Turn("0 - 1 - 2 - 1 - 0 - 1 - 3 - 2 -")),
        l(Taiko, 1.3, ALL, 0.55, 0.0, 0, "", Beat("X . . . . . x . X . . . x . x .")),
        l(Cello, 1.3, ALL, 0.30, -0.3, 1, "", Turn("0 1 2 1 0 1 2 1 0 1 2 1 3 1 2 1")),
        l(Brass, 1.5, ALL, 0.22, 0.2, 0, "", Turn("0 - - - - - . . 0 - - - . . . .")),
        l(Rise, 0.9, ALL, 0.20, 0.0, 0, "", Into(4)),
    ], ..PLAIN
};
pub static CLOCKS: Piece = Piece {
    name: "THE SAME MINUTE", beat: 84.0, bar: 5, root: 40, mode: HARMONIC, chords: &[(0, M), (0, M), (8, J), (7, SEV), (0, M), (0, COLD), (11, DIM), (7, SEV)],
    lines: &[
        l(Tick, 0.0, ALL, 0.13, 0.5, 0, "", Beat("X x x x x")),
        l(Tick, 0.0, ALL, 0.07, -0.6, 0, "", Beat(". o . o . o . o . o")),
        l(Drone, 0.0, ALL, 0.24, 0.0, 0, "", Under(1)),
        l(Box, 0.0, CALM, 0.24, 0.2, 2, "x.xx", Turn("0 . 2 . 1 . 3 . 2 .")),
        l(Piano, 0.0, CALM, 0.22, -0.2, 1, ".x.x", Tune("1 - - 3 - | 2 - - 1 - | 6, - - 1 - | 7, - - - - | 1 - - 3 - | 5 - - 4 - | 3 - 2 - 7, | 1 - - - -", 8)),
        l(Strings, 0.0, ALL, 0.10, -0.4, 1, "..xx", Pad(3)),
        l(Bell, 0.0, ALL, 0.12, -0.5, 1, "", Toll(8, 1)),
        l(Bass, 0.6, ALL, 0.32, 0.0, 0, "", Turn("0 . 0 . . 0 . 0 . .")),
        l(Anvil, 0.7, ALL, 0.07, 0.6, 0, "", Beat(". . x . .")),
        l(Shiver, 1.3, ALL, 0.20, 0.3, 1, "", Turn("0 1 2 1 3 2 1 2 1 0")),
        l(Taiko, 1.3, ALL, 0.52, 0.0, 0, "", Beat("X . . x . X . . X x")),
        l(Anvil, 1.4, ALL, 0.13, -0.5, 0, "", Beat(". . X . . . . X . x")),
        l(Brass, 1.5, ALL, 0.22, -0.2, 0, ".x", Turn("0 - . 0 . 1 - . 0 .")),
        l(Rise, 1.0, ALL, 0.20, 0.0, 0, "", Into(4)),
    ], ..PLAIN
};
pub static MOTHWOOD: Piece = Piece {
    name: "UNDER A SKY THAT IS NOT ONE", beat: 60.0, bar: 3, root: 41, mode: [0, 2, 3, 6, 7, 9, 10], chords: &[(0, M), (2, J), (0, M), (2, J), (10, J), (3, J), (2, J), (0, M)],
    lines: &[
        l(Glass, 0.0, ALL, 0.14, 0.4, 2, "", Pad(3)),
        l(Drone, 0.0, ALL, 0.22, 0.0, 0, "", Under(1)),
        l(Viol, 0.0, CALM, 0.13, -0.3, 2, "x.x.", Tune("5 - - | 4 - 3 | 2 - - | - - - | 1 - 2 | 3 - - | 4 - 2 | 1 - -", 8)),
        l(Harp, 0.0, ALL, 0.18, 0.5, 1, ".xxx", Turn("0 . 1 2 . 3")),
        l(Child, 0.0, CALM, 0.13, -0.6, 2, "...x", Tune("5 - 3 | 4 - 2 | . . . | . . . | 5 - 3 | . . . | . . . | . . .", 8)),
        l(Breath, 0.0, ALL, 0.09, 0.8, 0, "", Stray(0.04)),
        l(Creak, 0.0, ALL, 0.10, -0.8, 0, "", Stray(0.04)),
        l(Frame, 0.6, ALL, 0.24, 0.1, 0, "", Beat("X . x . x .")),
        l(Bass, 0.6, ALL, 0.28, 0.0, 0, "", Turn("0 - . 0 . 0")),
        l(Shiver, 0.8, ALL, 0.13, -0.4, 1, "", Pad(2)),
        l(Lute, 1.3, ALL, 0.34, 0.4, 0, "", Turn("0 1 2 0 3 1 2 1 0 2 1 2")),
        l(Taiko, 1.3, ALL, 0.52, 0.0, 0, "", Beat("X . . x X . X . x x X x")),
        l(Viol, 1.4, ALL, 0.22, -0.3, 2, "", Tune("5 4 3 | 4 - 2 | 3 2 1 | 2 - - | 5 4 3 | 6 - 5 | 4 3 2 | 1 - -", 8)),
        l(Stick, 1.4, ALL, 0.20, 0.6, 0, "", Beat(". x . x . x . x x x . x")),
        l(Rise, 0.9, ALL, 0.18, 0.0, 0, "", Into(4)),
    ], ..PLAIN
};
pub static KILNS: Piece = Piece {
    name: "WHERE THE BELLS WERE POURED", beat: 78.0, root: 33, mode: PHRYGIAN, chords: &[(0, FIFTH), (0, FIFTH), (0, FIFTH), (1, FIFTH), (0, FIFTH), (0, FIFTH), (8, FIFTH), (7, NEAR)],
    lines: &[
        l(Drone, 0.0, ALL, 0.36, 0.0, 0, "", Under(1)),
        l(Anvil, 0.0, ALL, 0.09, 0.5, 0, "", Beat("X . . . . . x .")),
        l(Boom, 0.0, CALM, 0.30, 0.0, 0, "", Toll(2, 1)),
        l(Chain, 0.0, ALL, 0.09, -0.7, 0, "", Stray(0.06)),
        l(Men, 0.0, ALL, 0.17, -0.2, 0, ".x.x", Tune("1 - - - | - - - - | 1 - - - | b2 - - - | 1 - - - | - - - - | 6, - - - | 5, - - -", 8)),
        l(Cello, 0.0, CALM, 0.18, 0.3, 1, "..xx", Tune("1 - - - | b2 - 1 - | - - - - | 4 - 3 - | 1 - - - | - - - - | b2 - - - | 1 - - -", 8)),
        l(Saw, 0.7, ALL, 0.16, 0.0, 0, "", Turn("0 0 . 0 0 . 0 .")),
        l(Taiko, 0.7, ALL, 0.34, 0.0, 0, "", Beat("X . . . X . . .")),
        l(Saw, 1.4, ALL, 0.22, 0.2, 0, "", Turn("0 0 . 0 0 0 . 0 1 1 . 0 0 0 . 0")),
        l(Taiko, 1.4, ALL, 0.58, 0.0, 0, "", Beat("X . x . X . . x X . x x X . x .")),
        l(Anvil, 1.4, ALL, 0.20, -0.4, 0, "", Beat(". . . . X . . . . . x . X . . x")),
        l(Brass, 1.4, ALL, 0.28, -0.1, 0, "", Tune("1 - - - | 1 - b2 - | 1 - - - | b2 - - - | 4 - 3 - | b2 - 1 - | 6, - - - | 5, - - -", 8)),
        l(Rise, 1.0, ALL, 0.22, 0.0, 0, "", Into(4)),
    ], ..PLAIN
};
/// The tune from the town, and something wrong with every third note of it.
pub static BELOW: Piece = Piece {
    name: "YOU KNOW THIS STREET", beat: 58.0, bar: 3, root: 45, mode: LOCRIAN, chords: &[(0, M), (0, M), (10, M), (0, M), (1, J), (10, M), (6, DIM), (6, DIM)],
    lines: &[
        l(Reed, 0.0, ALL, 0.10, -0.5, 0, "x.xx", Pad(2)),
        l(Lute, 0.0, CALM, 0.20, 0.4, 0, "", Turn("0 . 2 . 1 .")),
        l(Reed, 0.0, CALM, 0.13, -0.4, 1, ".x.x", Tune("1 - 2 | 3 - 5 | 4 - 2 | 1 - - | 5 - 4 | 3 - 2 | 1 2 7, | . . .", 8)),
        l(Drone, 0.0, ALL, 0.30, 0.0, -1, "", Under(1)),
        l(Child, 0.0, ALL, 0.10, 0.8, 1, "...x", Tune(SONG, 8)),
        l(Tick, 0.0, ALL, 0.06, 0.6, 0, "", Beat("x . .")),
        l(Wail, 0.0, ALL, 0.09, 0.7, 1, "", Stray(0.05)),
        l(Creak, 0.0, ALL, 0.08, -0.7, 0, "", Stray(0.04)),
        l(Bass, 0.6, ALL, 0.32, 0.0, 0, "", Turn("0 - 0 - . 0")),
        l(Heart, 0.6, ALL, 0.42, 0.0, 0, "", Beat("X . .")),
        l(Shiver, 0.9, ALL, 0.18, 0.3, 1, "", Pad(3)),
        l(Cello, 1.3, ALL, 0.32, -0.3, 1, "", Turn("0 1 0 2 0 1 0 1 0 2 3 2")),
        l(Taiko, 1.3, ALL, 0.52, 0.0, 0, "", Beat("X . x . . x X . . x x .")),
        l(Reed, 1.4, ALL, 0.24, 0.2, 1, "", Tune("1 1 2 | 3 - 5 | 4 4 2 | 1 - - | 5 5 4 | 3 - 2 | 1 2 7, | 1 - -", 8)),
        l(Rise, 1.0, ALL, 0.18, 0.0, 0, "", Into(4)),
    ], ..PLAIN
};
pub static SALT: Piece = Piece {
    name: "THEY SANG SO LONG THEY SET", beat: 50.0, root: 38, mode: MINOR, chords: &[(0, M), (8, J), (5, M), (7, J), (0, M), (3, J), (1, J), (7, J)],
    lines: &[
        l(Organ, 0.0, ALL, 0.15, 0.0, 0, "", Pad(3)),
        l(Choir, 0.0, ALL, 0.17, -0.2, 1, ".xxx", Pad(3)),
        l(Child, 0.0, CALM, 0.17, 0.3, 2, "..x.", Tune(SONG4, 8)),
        l(Men, 0.0, ALL, 0.16, 0.2, 0, "...x", Under(1)),
        l(Bell, 0.0, ALL, 0.13, 0.6, 1, "", Toll(8, 5)),
        l(Breath, 0.0, ALL, 0.08, -0.8, 0, "", Stray(0.05)),
        l(Organ, 0.7, ALL, 0.20, 0.0, -1, "", Under(1)),
        l(Taiko, 0.8, ALL, 0.32, 0.0, 0, "", Beat("X . . . x . . .")),
        l(Shiver, 1.2, ALL, 0.20, -0.4, 1, "", Turn("0 1 2 3 2 1 0 1 2 3 2 1 0 1 2 1")),
        l(Choir, 1.4, ALL, 0.32, 0.0, 1, "", Turn("0 - . 0 - . 2 - 0 - . 1 - . 0 -")),
        l(Organ, 1.4, ALL, 0.24, 0.3, 1, "", Turn("0 2 1 3 2 1 0 2 1 3 2 0 1 2 1 0")),
        l(Taiko, 1.4, ALL, 0.58, 0.0, 0, "", Beat("X . . x X . x . X . . x X x x x")),
        l(Rise, 1.0, ALL, 0.20, 0.0, 0, "", Into(4)),
    ], ..PLAIN
};
pub static TOWER: Piece = Piece {
    name: "YOU ARE CLIMBING", beat: 74.0, root: 35, mode: HUNGARIAN, chords: &[(0, M), (0, M), (8, J), (7, J), (0, M), (6, DIM), (8, J), (7, J)],
    lines: &[
        l(Drone, 0.0, ALL, 0.32, 0.0, 0, "", Under(1)),
        l(Bell, 0.0, ALL, 0.15, -0.5, 1, "", Toll(2, 1)),
        l(Bell, 0.0, ALL, 0.11, 0.5, 1, ".x", Toll(4, 6)),
        l(Strings, 0.0, ALL, 0.13, -0.3, 1, "x.xx", Pad(3)),
        l(Viol, 0.0, CALM, 0.13, 0.4, 2, ".x.x", Tune("1 - - 2 | 3 - - - | 6, - - - | 7, - - - | 1 - 2 3 | 4 - - - | 3 - 2 - | 7, - - -", 8)),
        l(Creak, 0.0, ALL, 0.12, 0.8, 0, "", Stray(0.05)),
        l(Chain, 0.0, ALL, 0.07, -0.8, 0, "", Stray(0.04)),
        l(Bass, 0.6, ALL, 0.32, 0.0, 0, "", Turn("0 . 0 0 . 0 0 .")),
        l(Stick, 0.7, ALL, 0.14, 0.5, 0, "", Beat("x . o x . o x .")),
        l(Cello, 1.3, ALL, 0.34, 0.3, 1, "", Turn("0 0 1 0 2 0 1 0 0 0 1 0 3 2 1 0")),
        l(Shiver, 1.3, ALL, 0.20, -0.4, 2, "", Turn("0 - - - 1 - - - 2 - - - 1 - - -")),
        l(Taiko, 1.3, ALL, 0.56, 0.0, 0, "", Beat("X . X . . X . X X . X . . X x x")),
        l(Brass, 1.5, ALL, 0.26, -0.1, 0, ".x", Tune("1 - - 2 | 3 - - - | 6, - - - | 7, - - - | 1 - 2 3 | 4 - - - | 6 - 5 - | 7, - - -", 8)),
        l(Rise, 1.0, ALL, 0.20, 0.0, 0, "", Into(4)),
    ], ..PLAIN
};
/// Hardly there. What there is of it is hers.
pub static HUSH: Piece = Piece {
    name: "THE HUSH", beat: 44.0, root: 33, mode: MINOR, chords: &[(0, HURT), (0, HURT), (8, COLD), (8, COLD), (1, HURT), (1, HURT), (0, NEAR), (0, TWO)],
    lines: &[
        l(Drone, 0.0, ALL, 0.34, 0.0, 0, "", Under(1)),
        l(Glass, 0.0, ALL, 0.10, 0.6, 2, ".x.x", Pad(3)),
        l(Box, 0.0, CALM, 0.13, -0.7, 3, "x...", Tune("5 - - 3 | 4 - - - | . . . . | . . . . | 5 - - . | . . . . | . . . . | . . . .", 8)),
        l(Child, 0.0, CALM, 0.09, 0.8, 3, "..x.", Tune("5 - - 3 | 4 - - 2 | . . . . | . . . . | . . . . | . . . . | . . . . | . . . .", 8)),
        l(Breath, 0.0, ALL, 0.11, -0.9, 0, "", Stray(0.07)),
        l(Wail, 0.0, ALL, 0.11, 0.7, 1, "", Stray(0.06)),
        l(Heart, 0.5, ALL, 0.46, 0.0, 0, "", Beat("X . X .")),
        l(Shiver, 0.8, ALL, 0.16, -0.4, 2, "", Pad(3)),
        l(Boom, 0.9, ALL, 0.45, 0.0, 0, "", Toll(2, 1)),
        l(Taiko, 1.3, ALL, 0.58, 0.0, 0, "", Beat("X . . X . . X . . X . . X . X X")),
        l(Saw, 1.4, ALL, 0.18, 0.0, 0, "", Turn("0 . 0 . 0 . 1 . 0 . 0 . 0 . 1 1")),
        l(Choir, 1.4, ALL, 0.24, 0.0, 2, "", Turn("0 - - - - - 1 - 0 - - - - - - -")),
        l(Rise, 0.8, ALL, 0.22, 0.0, 0, "", Into(2)),
    ], ..PLAIN
};

// ---- guardians: 0 is the first part of the fight, 1 the second, 2 the last ---

const LORD: Piece = Piece { sudden: true, ..PLAIN };

pub static CHOIRLESS: Piece = Piece {
    name: "HE KEEPS TIME", beat: 96.0, root: 38, mode: PHRYGIAN, chords: &[(0, M), (0, M), (1, J), (0, M), (0, M), (8, J), (1, J), (0, M)],
    lines: &[
        l(Men, 0.0, ALL, 0.32, -0.2, 1, "", Turn("0 - . . 0 - . .")),
        l(Taiko, 0.0, ALL, 0.58, 0.0, 0, "", Beat("X . . . X . . x X . . . X . x x")),
        l(Bass, 0.0, ALL, 0.36, 0.0, 0, "", Turn("0 . 0 . 0 . 0 0")),
        l(Bell, 0.0, ALL, 0.26, 0.4, 1, "", Toll(2, 1)),
        l(Bones, 0.0, ALL, 0.20, 0.5, 0, "", Beat(". . X . . . X x")),
        l(Brass, 0.0, ALL, 0.24, 0.1, 0, ".xx", Tune("1 - - - | - - b2 - | - - - - | 1 - - - | 5 - - - | 6 - 5 - | b2 - - - | 1 - - -", 8)),
        l(Cello, 0.7, ALL, 0.34, 0.3, 1, "", Turn("0 0 2 0 1 0 2 1 0 0 2 0 3 2 1 0")),
        l(Choir, 0.8, ALL, 0.24, 0.0, 2, "", Pad(3)),
        l(Shiver, 1.6, ALL, 0.26, -0.4, 2, "", Turn("0 1 2 3 2 1 0 1 2 3 2 1 3 2 1 0")),
        l(Anvil, 1.6, ALL, 0.12, -0.6, 0, "", Beat(". . . . X . . . . . . . X . . .")),
        l(Rise, 0.0, ALL, 0.22, 0.0, 0, "", Into(4)),
    ], ..LORD
};
pub static FERRYWIFE: Piece = Piece {
    name: "THE CROSSING", beat: 104.0, bar: 6, root: 36, chords: &[(0, M), (0, M), (8, J), (3, J), (5, M), (0, M), (7, SUS), (7, J)],
    lines: &[
        l(Cello, 0.0, ALL, 0.34, 0.3, 1, "", Turn("0 1 2 3 2 1")),
        l(Bass, 0.0, ALL, 0.36, 0.0, 0, "", Turn("0 - - 0 - .")),
        l(Taiko, 0.0, ALL, 0.55, 0.0, 0, "", Beat("X . . x . x")),
        l(Choir, 0.0, ALL, 0.20, -0.2, 2, ".xxx", Tune("5 - - - - - | 4 - - 3 - - | 3 - - - - - | 5 - - - - - | 4 - - 3 - - | 1 - - - - - | 2 - - - - - | 7, - - - - -", 8)),
        l(Wail, 0.0, ALL, 0.13, 0.7, 1, "", Stray(0.05)),
        l(Harp, 0.7, ALL, 0.28, -0.4, 2, "", Turn("0 1 2 3 2 1 0 1 2 3 2 1")),
        l(Brass, 0.8, ALL, 0.24, 0.0, 0, "", Pad(2)),
        l(Taiko, 1.6, ALL, 0.40, 0.2, 0, "", Beat(". . x . x x . x . x x x")),
        l(Shiver, 1.6, ALL, 0.28, -0.3, 2, "", Turn("0 - 1 - 2 - 3 - 2 - 1 -")),
        l(Rise, 0.0, ALL, 0.20, 0.0, 0, "", Into(4)),
    ], ..LORD
};
pub static HOURWARDEN: Piece = Piece {
    name: "WOUND", beat: 112.0, bar: 5, root: 40, mode: HARMONIC, chords: &[(0, M), (0, M), (8, J), (7, SEV), (0, M), (11, DIM), (8, J), (7, SEV)],
    lines: &[
        l(Tick, 0.0, ALL, 0.26, 0.4, 0, "", Beat("X x x X x")),
        l(Bass, 0.0, ALL, 0.36, 0.0, 0, "", Turn("0 . . 0 . . 0 . 0 .")),
        l(Taiko, 0.0, ALL, 0.56, 0.0, 0, "", Beat("X . . X . . X . X .")),
        l(Anvil, 0.0, ALL, 0.15, -0.5, 0, "", Beat(". . . . X . . . . x")),
        l(Shiver, 0.0, ALL, 0.22, 0.3, 1, ".xxx", Turn("0 1 2 1 0 2 3 2 1 2")),
        l(Bell, 0.0, ALL, 0.22, 0.5, 1, "", Toll(4, 1)),
        l(Box, 0.7, ALL, 0.30, -0.3, 2, "", Turn("0 2 1 3 2 1 0 2 1 3")),
        l(Brass, 0.7, ALL, 0.28, 0.0, 0, "", Tune("1 - - 3 - | 2 - - 1 - | 6, - - 1 - | 7, - - - - | 1 - - 3 - | 4 - - 6 - | 5 - 4 - 3 | 2 - 7, - -", 8)),
        l(Cello, 1.6, ALL, 0.36, 0.2, 1, "", Turn("0 0 1 0 0 2 0 0 3 0")),
        l(Tick, 1.6, ALL, 0.22, -0.6, 0, "", Beat("x x x x x x x x x x x x x x x x x x x x")),
        l(Rise, 0.0, ALL, 0.20, 0.0, 0, "", Into(4)),
    ], ..LORD
};
pub static STAG: Piece = Piece {
    name: "FACE THE LIGHT", beat: 132.0, bar: 6, root: 41, mode: [0, 2, 3, 6, 7, 9, 10], chords: &[(0, M), (0, M), (2, J), (2, J), (3, J), (10, J), (2, J), (0, M)],
    lines: &[
        l(Frame, 0.0, ALL, 0.40, 0.2, 0, "", Beat("X . x X x x")),
        l(Taiko, 0.0, ALL, 0.55, 0.0, 0, "", Beat("X . . X . .")),
        l(Bass, 0.0, ALL, 0.34, 0.0, 0, "", Turn("0 - 0 0 - .")),
        l(Lute, 0.0, ALL, 0.36, 0.5, 0, "", Turn("0 2 1 3 2 1")),
        l(Brass, 0.0, ALL, 0.26, -0.2, 0, ".xx", Tune("1 - - 5 - - | - - - - - - | 4 - - 2 - - | - - - - - - | 3 - - 5 - - | 4 - - 2 - - | 2 - - 4 - - | 1 - - - - -", 8)),
        l(Viol, 0.7, ALL, 0.24, -0.4, 2, "", Tune("5 4 3 4 - 2 | 3 2 1 2 - - | 4 - 3 4 5 6 | 4 - - - - - | 5 4 3 5 - 7 | 6 - 5 4 - 2 | 4 3 2 4 - 2 | 1 - - - - -", 8)),
        l(Glass, 0.7, ALL, 0.12, 0.6, 2, "", Pad(3)),
        l(Stick, 1.6, ALL, 0.24, 0.6, 0, "", Beat("x x x x x x x x x x x x")),
        l(Choir, 1.6, ALL, 0.26, 0.0, 2, "", Pad(3)),
        l(Rise, 0.0, ALL, 0.20, 0.0, 0, "", Into(4)),
    ], ..LORD
};
pub static BELLFOUNDER: Piece = Piece {
    name: "STILL WARM", beat: 88.0, root: 33, mode: PHRYGIAN, chords: &[(0, FIFTH), (0, FIFTH), (1, FIFTH), (0, FIFTH), (0, FIFTH), (3, FIFTH), (1, FIFTH), (0, FIFTH)],
    lines: &[
        l(Saw, 0.0, ALL, 0.26, 0.0, 0, "", Turn("0 0 . 0 0 0 . 0 0 . 0 . 1 . 0 .")),
        l(Taiko, 0.0, ALL, 0.62, 0.0, 0, "", Beat("X . . . X . x . X . . x X . . .")),
        l(Anvil, 0.0, ALL, 0.28, 0.4, 0, "", Beat(". . . . X . . . . . . . X . . x")),
        l(Men, 0.0, ALL, 0.30, -0.2, 1, "", Turn("0 - - - . . 0 - 0 - - - . . . .")),
        l(Boom, 0.0, ALL, 0.45, 0.0, 0, "", Toll(4, 1)),
        l(Brass, 0.7, ALL, 0.32, 0.1, 0, "", Tune("1 - - 1 | b2 - 1 - | 4 - - 3 | 1 - - - | 1 - - 5 | 4 - 3 - | b2 - - - | 1 - - -", 8)),
        l(Chain, 0.7, ALL, 0.22, -0.6, 0, "", Beat("x . . . . . . .")),
        l(Bell, 1.6, ALL, 0.34, 0.0, 1, "", Toll(1, 1)),
        l(Taiko, 1.6, ALL, 0.42, 0.2, 0, "", Beat(". x x . . x . x . x x . . x x x")),
        l(Rise, 0.0, ALL, 0.22, 0.0, 0, "", Into(4)),
    ], ..LORD
};
pub static OTHER: Piece = Piece {
    name: "WHATEVER IS IN YOUR HAND", beat: 108.0, bar: 3, root: 45, mode: HARMONIC, chords: &[(0, M), (0, M), (7, SEV), (7, SEV), (0, M), (5, M), (7, SEV), (0, M)],
    lines: &[
        l(Reed, 0.0, ALL, 0.28, -0.3, 1, "", Tune("1 - 2 | 3 - 5 | 4 - 2 | 7, - - | 5 - 4 | 3 - 6 | 5 2 7, | 1 - -", 8)),
        l(Lute, 0.0, ALL, 0.36, 0.4, 0, "", Turn("0 2 1 2 3 2")),
        l(Bass, 0.0, ALL, 0.38, 0.0, -1, "", Turn("0 . 0 . 0 .")),
        l(Taiko, 0.0, ALL, 0.52, 0.0, 0, "", Beat("X . x . x .")),
        l(Stick, 0.0, ALL, 0.18, 0.5, 0, "", Beat(". . X . X x")),
        l(Cello, 0.7, ALL, 0.36, 0.2, 0, "", Turn("0 1 2 3 2 1 0 1 2 3 2 1")),
        l(Strings, 0.7, ALL, 0.20, -0.4, 1, "", Pad(3)),
        l(Shiver, 1.6, ALL, 0.28, 0.0, 2, "", Tune("1 1 2 | 3 3 5 | 4 4 2 | 7, - - | 5 5 4 | 3 3 6 | 5 2 7, | 1 - -", 8)),
        l(Taiko, 1.6, ALL, 0.40, 0.1, 0, "", Beat(". x . x x x . x . x x x")),
        l(Rise, 0.0, ALL, 0.20, 0.0, 0, "", Into(4)),
    ], ..LORD
};
pub static CHOIRMOTHER: Piece = Piece {
    name: "LIVE IN THE BREATH", beat: 76.0, root: 38, chords: &[(0, M), (8, J), (5, M), (7, J), (0, M), (3, J), (1, J), (7, J)],
    lines: &[
        l(Choir, 0.0, ALL, 0.38, 0.0, 1, "", Turn("0 - 1 - 2 - . .")),
        l(Organ, 0.0, ALL, 0.26, 0.0, 0, "", Pad(3)),
        l(Organ, 0.0, ALL, 0.24, 0.0, -1, "", Under(1)),
        l(Taiko, 0.0, ALL, 0.55, 0.0, 0, "", Beat("X . . x X . . . X . x . X . . .")),
        l(Breath, 0.0, ALL, 0.28, 0.0, 0, "", Toll(1, 1)),
        l(Child, 0.7, ALL, 0.30, 0.4, 2, "", Tune(SONG4, 8)),
        l(Shiver, 0.7, ALL, 0.22, -0.4, 1, "", Turn("0 1 2 3 2 1 0 1 2 3 2 1 0 1 2 1")),
        l(Brass, 1.6, ALL, 0.30, 0.0, 0, "", Pad(3)),
        l(Organ, 1.6, ALL, 0.26, 0.3, 2, "", Turn("0 1 2 3 2 1 2 3 0 1 2 3 2 1 0 1")),
        l(Taiko, 1.6, ALL, 0.42, 0.2, 0, "", Beat("x x . x x x . x x x . x x x x x")),
        l(Rise, 0.0, ALL, 0.22, 0.0, 0, "", Into(4)),
    ], ..LORD
};
/// Her mother's daughter's song, by someone who is crying and will not stop.
pub static MAE: Piece = Piece {
    name: "SHE TAUGHT YOU THAT", beat: 116.0, bar: 3, root: 40, chords: &[(0, M), (5, M), (8, J), (7, SUS), (0, M), (8, J), (10, J), (0, M)],
    lines: &[
        l(Piano, 0.0, ALL, 0.36, 0.0, 1, "", Turn("0 1 2 3 2 1")),
        l(Cello, 0.0, ALL, 0.38, 0.3, 1, "", Tune(SONG, 8)),
        l(Bass, 0.0, ALL, 0.34, 0.0, 0, "", Turn("0 - - 0 - .")),
        l(Taiko, 0.0, ALL, 0.46, 0.0, 0, "", Beat("X . . x . x")),
        l(Strings, 0.0, ALL, 0.20, -0.4, 1, ".x", Pad(3)),
        l(Viol, 0.7, ALL, 0.28, -0.3, 2, "", Tune(REST, 8)),
        l(Shiver, 0.7, ALL, 0.22, 0.4, 1, "", Turn("0 1 2 1 3 2")),
        l(Choir, 1.6, ALL, 0.30, 0.0, 2, "", Tune(SONG, 8)),
        l(Taiko, 1.6, ALL, 0.42, 0.1, 0, "", Beat(". x x . x x . x . x x x")),
        l(Bell, 1.6, ALL, 0.26, 0.5, 1, "", Toll(4, 1)),
        l(Rise, 0.0, ALL, 0.20, 0.0, 0, "", Into(8)),
    ], ..LORD
};
/// First a child, then a town, then a silence.
pub static SLEEPER: Piece = Piece {
    name: "WREN", beat: 80.0, bar: 3, root: 38, chords: &[(0, M), (5, M), (8, J), (7, SUS), (0, M), (8, J), (10, J), (0, M)],
    lines: &[
        l(Box, 0.0, 0.7, 0.40, 0.2, 3, "", Tune(SONG, 8)),
        l(Child, 0.0, 1.7, 0.24, -0.2, 3, ".x", Tune(REST, 8)),
        l(Drone, 0.0, ALL, 0.32, 0.0, 0, "", Under(1)),
        l(Heart, 0.0, ALL, 0.48, 0.0, 0, "", Beat("X . .")),
        l(Shiver, 0.0, 1.7, 0.20, -0.4, 1, "", Pad(3)),
        l(Reed, 0.7, 1.7, 0.26, -0.3, 1, "", Tune(SONG, 8)),
        l(Bell, 0.7, 1.7, 0.30, 0.4, 1, "", Toll(1, 1)),
        l(Taiko, 0.7, 1.7, 0.60, 0.0, 0, "", Beat("X . x X . x X . x x X x")),
        l(Choir, 0.7, 1.7, 0.30, 0.0, 2, "", Pad(3)),
        l(Bass, 0.7, 1.7, 0.36, 0.0, 0, "", Turn("0 0 . 0 . 0")),
        // And then it is only her.
        l(Child, 1.75, ALL, 0.22, 0.0, 3, "", Tune("5 - 3 | 4 - 2 | . . . | . . . | 5 - 3 | 6 - 5 | . . . | . . .", 8)),
        l(Boom, 1.75, ALL, 0.40, 0.0, 0, "", Toll(4, 1)),
    ], ..LORD
};
pub static MIREMAW: Piece = Piece {
    name: "THE LONG ONE FIRST", beat: 68.0, root: 28, mode: LOCRIAN, chords: &[(0, FIFTH), (0, NEAR), (1, FIFTH), (0, NEAR)],
    lines: &[
        l(Saw, 0.0, ALL, 0.30, 0.0, 0, "", Turn("0 - - - - 0 - . 0 - - - 1 - 0 -")),
        l(Taiko, 0.0, ALL, 0.64, 0.0, 0, "", Beat("X . . . . X . . X . . . . . X x")),
        l(Boom, 0.0, ALL, 0.45, 0.0, 0, "", Toll(2, 1)),
        l(Wail, 0.0, ALL, 0.18, 0.6, 2, "", Stray(0.12)),
        l(Drip, 0.0, ALL, 0.16, -0.6, 0, "", Stray(0.3)),
        l(Brass, 0.7, ALL, 0.32, 0.0, 0, "", Turn("0 - - - - - - - 2 - - - - - - -")),
        l(Men, 0.7, ALL, 0.30, -0.2, 1, "", Pad(3)),
        l(Shiver, 1.6, ALL, 0.28, 0.3, 3, "", Turn("0 1 0 1 2 1 2 1 3 2 3 2 1 0 1 0")),
        l(Rise, 0.0, ALL, 0.22, 0.0, 0, "", Into(2)),
    ], ..LORD
};
pub static FIFTH_DELVER: Piece = Piece {
    name: "EVERYTHING YOU KNEW", beat: 124.0, root: 37, mode: HARMONIC, chords: &[(0, M), (0, M), (8, J), (7, SEV), (0, M), (5, M), (11, DIM), (7, SEV)],
    lines: &[
        l(Cello, 0.0, ALL, 0.36, 0.3, 1, "", Turn("0 0 1 0 2 0 1 0 0 0 1 0 3 0 2 1")),
        l(Bass, 0.0, ALL, 0.36, 0.0, 0, "", Turn("0 . 0 . 0 . 0 0")),
        l(Taiko, 0.0, ALL, 0.55, 0.0, 0, "", Beat("X . . x . . X . X . . x . x x .")),
        l(Piano, 0.0, ALL, 0.30, -0.3, 1, ".x", Turn("3 . 2 . 1 . 2 . 3 . 2 . 1 . 0 .")),
        l(Viol, 0.7, ALL, 0.24, -0.3, 2, "", Tune("1 - 2 3 | 5 - - 4 | 3 - - 1 | 7, - - - | 1 - 2 3 | 6 - - 5 | 4 - 2 - | 7, - - -", 8)),
        l(Stick, 0.7, ALL, 0.20, 0.6, 0, "", Beat("x . x x . x x .")),
        l(Brass, 1.6, ALL, 0.30, 0.0, 0, "", Pad(2)),
        l(Shiver, 1.6, ALL, 0.28, 0.3, 2, "", Turn("0 1 2 1 0 1 2 1 0 1 2 1 3 2 1 0")),
        l(Rise, 0.0, ALL, 0.20, 0.0, 0, "", Into(4)),
    ], ..LORD
};
pub static STRAW_KING: Piece = Piece {
    name: "ALL AT ONCE", beat: 138.0, bar: 6, root: 38, mode: HUNGARIAN, chords: &[(0, M), (0, M), (7, J), (0, M), (6, DIM), (0, M), (8, J), (7, J)],
    lines: &[
        l(Viol, 0.0, ALL, 0.26, -0.3, 2, "", Tune("1 2 3 4 3 2 | 1 - 5 - - - | 7 6 5 4 5 6 | 5 - - - - - | 4 5 4 3 2 3 | 1 - 3 - 5 - | 6 5 4 3 2 1 | 7, - - - - -", 8)),
        l(Lute, 0.0, ALL, 0.38, 0.4, 0, "", Turn("0 2 1 0 2 1")),
        l(Bass, 0.0, ALL, 0.36, 0.0, 0, "", Turn("0 . . 0 . .")),
        l(Taiko, 0.0, ALL, 0.56, 0.0, 0, "", Beat("X . x X . x")),
        l(Stick, 0.0, ALL, 0.24, 0.6, 0, "", Beat("X x x X x x")),
        l(Reed, 0.7, ALL, 0.26, -0.1, 1, "", Turn("0 . . 1 . 2 3 . . 2 . 1")),
        l(Brass, 0.7, ALL, 0.28, 0.1, 0, "", Turn("0 - - 0 - .")),
        l(Shiver, 1.6, ALL, 0.28, 0.0, 2, "", Turn("0 1 2 3 2 1 0 1 2 3 2 1")),
        l(Anvil, 1.6, ALL, 0.15, -0.6, 0, "", Beat(". . . X . x")),
        l(Rise, 0.0, ALL, 0.20, 0.0, 0, "", Into(4)),
    ], ..LORD
};

// ---- off to the side ---

/// Three notes, and a great deal of snow between them.
pub static WINTER: Piece = Piece {
    name: "NO MORE WOOD", beat: 50.0, bar: 3, root: 41, mode: DORIAN, chords: &[(0, NINE), (0, NINE), (5, M), (5, M), (10, J), (3, J), (0, TWO), (0, M)],
    lines: &[
        l(Drone, 0.0, ALL, 0.24, 0.0, 0, "", Under(1)),
        l(Glass, 0.0, ALL, 0.18, 0.4, 2, "", Pad(2)),
        l(Box, 0.0, CALM, 0.24, -0.3, 3, "x..x", Tune(SONG, 8)),
        l(Piano, 0.0, CALM, 0.22, 0.2, 1, ".xx.", Turn("0 - 2 1 - .")),
        l(Breath, 0.0, ALL, 0.16, 0.5, 0, "", Stray(0.10)),
        l(Wail, 0.0, ALL, 0.08, -0.7, 2, "", Stray(0.05)),
        l(Bass, 0.6, ALL, 0.32, 0.0, 0, "", Turn("0 - - 0 - .")),
        l(Heart, 0.6, ALL, 0.40, 0.0, 0, "", Beat("X . x")),
        l(Shiver, 1.3, ALL, 0.22, -0.3, 2, "", Turn("0 1 2 1 2 3")),
        l(Taiko, 1.3, ALL, 0.55, 0.0, 0, "", Beat("X . . x . x")),
        l(Cello, 1.3, ALL, 0.30, 0.3, 1, "", Turn("0 - 1 2 - 1")),
        l(Rise, 0.9, ALL, 0.20, 0.0, 0, "", Into(4)),
    ], ..PLAIN
};
/// It breathes, and swallows on the fourth beat.
pub static THROAT: Piece = Piece {
    name: "WHAT WAS DONE WITH THEM", beat: 58.0, root: 30, mode: LOCRIAN, chords: &[(0, NEAR), (0, NEAR), (1, FIFTH), (0, HURT)],
    lines: &[
        l(Heart, 0.0, ALL, 0.44, 0.0, 0, "", Beat("X x . . X x . .")),
        l(Drone, 0.0, ALL, 0.34, 0.0, 0, "", Under(1)),
        l(Breath, 0.0, ALL, 0.30, 0.0, 0, "", Toll(2, 1)),
        l(Men, 0.0, ALL, 0.14, -0.4, 0, ".x", Pad(2)),
        l(Drip, 0.0, ALL, 0.18, 0.6, 0, "", Stray(0.28)),
        l(Child, 0.0, CALM, 0.12, 0.3, 2, "...x", Tune("5 - 3 - | . . . . | 4 - 2 - | . . . .", 4)),
        l(Saw, 0.6, ALL, 0.22, 0.0, 0, "", Turn("0 - - - - - 1 - 0 - - - - - - .")),
        l(Taiko, 1.3, ALL, 0.60, 0.0, 0, "", Beat("X . . X . . X . X . . X . x X x")),
        l(Shiver, 1.3, ALL, 0.24, 0.3, 2, "", Turn("0 1 0 1 2 1 0 1 0 1 0 1 3 2 1 0")),
        l(Brass, 1.5, ALL, 0.26, 0.0, 0, "", Turn("0 - - - . . 1 - 0 - - - . . . .")),
        l(Rise, 0.9, ALL, 0.24, 0.0, 0, "", Into(4)),
    ], ..PLAIN
};
/// Somebody turning pages, looking for one.
pub static STACKS: Piece = Piece {
    name: "IN ORDER", beat: 76.0, root: 40, mode: HARMONIC, chords: &[(0, M), (5, M), (7, SEV), (0, COLD), (8, J), (5, M), (11, DIM), (7, SEV)],
    lines: &[
        l(Tick, 0.0, ALL, 0.08, 0.5, 0, "", Beat("x . x .")),
        l(Harp, 0.0, CALM, 0.22, -0.3, 1, "xx.x", Turn("0 1 2 3 . . 2 . 1 . . . . . . .")),
        l(Reed, 0.0, CALM, 0.18, 0.3, 1, ".x.x", Tune("1 - - 2 | 3 - 2 1 | 7, - - - | 5, - - - | 6, - - 1 | 4 - 3 2 | 1 - 7, - | 1 - - -", 8)),
        l(Drone, 0.0, ALL, 0.22, 0.0, 0, "", Under(1)),
        l(Strings, 0.0, ALL, 0.10, 0.0, 1, "..xx", Pad(3)),
        l(Breath, 0.0, ALL, 0.14, -0.6, 0, "", Stray(0.08)),
        l(Bass, 0.6, ALL, 0.32, 0.0, 0, "", Turn("0 . . 0 . . 0 .")),
        l(Stick, 0.7, ALL, 0.16, 0.6, 0, "", Beat(". . x . . x x .")),
        l(Shiver, 1.3, ALL, 0.22, -0.3, 1, "", Turn("0 1 2 3 2 1 2 1 0 1 2 3 2 1 0 1")),
        l(Taiko, 1.3, ALL, 0.54, 0.0, 0, "", Beat("X . . x . . X . X . . x . x x .")),
        l(Organ, 1.5, ALL, 0.22, 0.0, 0, "", Pad(3)),
        l(Rise, 0.9, ALL, 0.20, 0.0, 0, "", Into(4)),
    ], ..PLAIN
};
/// Heard through a wall, by somebody in bed.
pub static FAIR: Piece = Piece {
    name: "ONCE A YEAR", beat: 92.0, bar: 3, root: 43, mode: HUNGARIAN, chords: &[(0, M), (0, M), (7, SEV), (7, SEV), (5, M), (0, M), (6, DIM), (7, SEV)],
    lines: &[
        l(Organ, 0.0, CALM, 0.20, 0.3, 2, "xx.x", Tune("5 - 5 | 3 4 5 | 7 - 6 | 5 - - | 4 5 4 | 3 - 1 | 4 3 2 | 5, - -", 8)),
        l(Organ, 0.0, ALL, 0.12, -0.3, 1, "", Turn(". . 1 . 2 .")),
        l(Bass, 0.0, ALL, 0.22, 0.0, 0, "", Turn("0 . . . . .")),
        l(Box, 0.0, CALM, 0.16, -0.5, 3, "..x.", Tune(SONG, 8)),
        l(Wail, 0.0, ALL, 0.08, 0.7, 1, "", Stray(0.05)),
        l(Bell, 0.0, ALL, 0.10, 0.5, 1, "", Toll(8, 1)),
        l(Heart, 0.6, ALL, 0.40, 0.0, 0, "", Beat("X . .")),
        l(Viol, 0.7, ALL, 0.22, -0.2, 2, "", Turn("0 1 2 3 2 1")),
        l(Taiko, 1.3, ALL, 0.55, 0.0, 0, "", Beat("X . x x . x")),
        l(Stick, 1.3, ALL, 0.20, 0.6, 0, "", Beat("X x x X x x")),
        l(Brass, 1.5, ALL, 0.24, 0.0, 0, "", Turn("0 - 1 - 0 .")),
        l(Rise, 0.9, ALL, 0.20, 0.0, 0, "", Into(4)),
    ], ..PLAIN
};
pub static NURSE: Piece = Piece {
    name: "FED THE FIRE AT FOUR", beat: 88.0, bar: 3, root: 41, mode: DORIAN, chords: &[(0, M), (5, M), (10, J), (0, M), (3, J), (5, M), (7, SUS), (0, NINE)],
    lines: &[
        l(Glass, 0.0, ALL, 0.26, 0.4, 2, "", Turn("0 1 2 3 2 1")),
        l(Cello, 0.0, ALL, 0.36, -0.2, 0, "", Turn("0 - 1 0 - .")),
        l(Taiko, 0.0, ALL, 0.58, 0.0, 0, "", Beat("X . . X . x")),
        l(Breath, 0.0, ALL, 0.24, 0.0, 0, "", Toll(2, 1)),
        l(Viol, 0.7, ALL, 0.28, 0.2, 2, "", Tune(SONG, 8)),
        l(Shiver, 0.7, ALL, 0.22, -0.4, 1, "", Turn("0 1 2 1 0 1 2 3 2 1 2 1")),
        l(Choir, 1.6, ALL, 0.30, 0.0, 2, "", Pad(3)),
        l(Bell, 1.6, ALL, 0.24, 0.5, 1, "", Toll(2, 1)),
        l(Rise, 0.0, ALL, 0.20, 0.0, 0, "", Into(4)),
    ], ..LORD
};
pub static WORD: Piece = Piece {
    name: "MAMA", beat: 72.0, root: 30, mode: LOCRIAN, chords: &[(0, FIFTH), (0, HURT), (1, FIFTH), (0, NEAR)],
    lines: &[
        l(Saw, 0.0, ALL, 0.32, 0.0, 0, "", Turn("0 - - 0 - - 1 - 0 - - 0 - - . .")),
        l(Heart, 0.0, ALL, 0.50, 0.0, 0, "", Beat("X x . . X x . .")),
        l(Taiko, 0.0, ALL, 0.62, 0.0, 0, "", Beat("X . . X . . X . X . . X . x . x")),
        l(Child, 0.0, ALL, 0.26, 0.4, 2, "", Tune("5 - 3 - | . . . . | 4 - 2 - | . . . .", 4)),
        l(Men, 0.7, ALL, 0.32, -0.2, 0, "", Pad(3)),
        l(Shiver, 0.7, ALL, 0.24, 0.3, 2, "", Turn("0 1 0 1 2 1 0 1 0 1 0 1 3 2 1 0")),
        l(Brass, 1.6, ALL, 0.32, 0.0, 0, "", Turn("0 - 1 - 0 - . . 2 - 1 - 0 - . .")),
        l(Wail, 1.6, ALL, 0.22, -0.5, 2, "", Stray(0.3)),
        l(Rise, 0.0, ALL, 0.24, 0.0, 0, "", Into(2)),
    ], ..LORD
};
pub static KEEPER: Piece = Piece {
    name: "ALL IN FAVOUR", beat: 128.0, root: 40, mode: HARMONIC, chords: &[(0, M), (0, M), (5, M), (7, SEV), (8, J), (5, M), (11, DIM), (7, SEV)],
    lines: &[
        l(Harp, 0.0, ALL, 0.30, 0.4, 1, "", Turn("0 1 2 3 2 1 0 1 2 3 2 1 0 1 2 1")),
        l(Organ, 0.0, ALL, 0.24, -0.2, 1, "", Pad(3)),
        l(Bass, 0.0, ALL, 0.36, 0.0, 0, "", Turn("0 . 0 . 0 . 0 0 0 . 0 . 0 . 0 .")),
        l(Taiko, 0.0, ALL, 0.56, 0.0, 0, "", Beat("X . . x X . . . X . x . X . . x")),
        l(Stick, 0.0, ALL, 0.22, 0.6, 0, "", Beat("x x X x x x X x")),
        l(Viol, 0.7, ALL, 0.28, -0.3, 2, "", Tune("1 2 3 5 | 4 - 3 2 | 1 7, 1 2 | 7, - 5, - | 6 5 4 3 | 4 - 2 - | 7, 1 2 4 | 3 - 1 -", 8)),
        l(Tick, 0.7, ALL, 0.18, 0.5, 0, "", Beat("X x X x")),
        l(Brass, 1.6, ALL, 0.30, 0.0, 0, "", Turn("0 - . 0 . 0 1 - 0 - . . 2 - 1 -")),
        l(Choir, 1.6, ALL, 0.26, 0.0, 2, "", Pad(3)),
        l(Rise, 0.0, ALL, 0.20, 0.0, 0, "", Into(4)),
    ], ..LORD
};
pub static RINGMASTER: Piece = Piece {
    name: "THE FALLING ONES", beat: 168.0, bar: 3, root: 43, mode: HUNGARIAN, chords: &[(0, M), (0, M), (7, SEV), (7, SEV), (5, M), (0, M), (6, DIM), (7, SEV)],
    lines: &[
        l(Organ, 0.0, ALL, 0.30, 0.3, 2, "", Tune("5 - 5 | 3 4 5 | 7 - 6 | 5 - - | 4 5 4 | 3 - 1 | 4 3 2 | 5, - -", 8)),
        l(Organ, 0.0, ALL, 0.18, -0.3, 1, "", Turn(". 1 2")),
        l(Bass, 0.0, ALL, 0.36, 0.0, 0, "", Turn("0 . .")),
        l(Taiko, 0.0, ALL, 0.56, 0.0, 0, "", Beat("X . .  X x x")),
        l(Stick, 0.0, ALL, 0.24, 0.6, 0, "", Beat(". X X")),
        l(Brass, 0.7, ALL, 0.30, 0.0, 0, "", Turn("0 - 1 2 - .")),
        l(Viol, 0.7, ALL, 0.26, -0.4, 2, "", Turn("0 1 2 3 2 1")),
        l(Shiver, 1.6, ALL, 0.28, 0.2, 2, "", Turn("0 1 2 3 2 1 3 2 1 0 1 2")),
        l(Anvil, 1.6, ALL, 0.16, 0.5, 0, "", Beat("X . . . x x")),
        l(Rise, 0.0, ALL, 0.20, 0.0, 0, "", Into(4)),
    ], ..LORD
};
/// Something has come to find you.
pub static HUNTED: Piece = Piece {
    name: "ROOM FOR ONE MORE", beat: 110.0, root: 33, mode: PHRYGIAN, chords: &[(0, M), (0, M), (1, J), (0, HURT), (0, M), (8, J), (1, J), (0, FIFTH)],
    lines: &[
        l(Boom, 0.0, ALL, 0.46, 0.0, 0, "", Toll(1, 1)),
        l(Saw, 0.0, ALL, 0.26, 0.0, 0, "", Turn("0 . 0 . 0 . 1 . 0 . 0 . 3 . 1 .")),
        l(Taiko, 0.0, ALL, 0.60, 0.0, 0, "", Beat("X . x . X . x x X . x . X x X x")),
        l(Bell, 0.0, ALL, 0.28, 0.5, 0, "", Toll(2, 1)),
        l(Shiver, 0.0, ALL, 0.22, -0.4, 2, "", Turn("0 1 0 1 2 1 0 1 0 1 0 1 3 2 1 0")),
        l(Men, 0.7, ALL, 0.30, 0.0, 0, "", Tune("1 - - - | 2 - 1 - | 1 - - - | 7, - - -", 4)),
        l(Brass, 0.7, ALL, 0.32, 0.2, 0, "", Turn("0 - . . 0 - 1 - 0 - . . 3 - 1 -")),
        l(Anvil, 1.6, ALL, 0.18, 0.6, 0, "", Beat("X . . x . . X .")),
        l(Choir, 1.6, ALL, 0.28, 0.0, 2, "", Pad(3)),
        l(Rise, 0.0, ALL, 0.22, 0.0, 0, "", Into(4)),
    ], ..LORD
};

// ---- further down ---
//
// The middle floor of each place has a song of its own.

pub static CRYPT_DEEP: Piece = Piece {
    name: "EVERY SHELF IS TAKEN", beat: 56.0, bar: 3, root: 36, mode: LOCRIAN, chords: &[(0, M), (1, J), (0, M), (6, DIM), (0, HURT), (8, J), (1, J), (0, NEAR)],
    lines: &[
        l(Drone, 0.0, ALL, 0.34, 0.0, 0, "", Under(1)),
        l(Cello, 0.0, CALM, 0.22, -0.3, 1, "x.xx", Tune("1 - - | b2 - 1 | 4 - 3 | 1 - - | 5 - 4 | 6 - - | 2 - - | 1 - -", 8)),
        l(Bones, 0.0, ALL, 0.12, 0.6, 0, "", Stray(0.12)),
        l(Bell, 0.0, ALL, 0.12, 0.4, 0, "", Toll(4, 1)),
        l(Men, 0.0, ALL, 0.13, 0.1, 0, "..xx", Pad(2)),
        l(Creak, 0.0, ALL, 0.11, -0.8, 0, "", Stray(0.05)),
        l(Bass, 0.6, ALL, 0.32, 0.0, 0, "", Turn("0 - 0 . 0 -")),
        l(Frame, 0.6, ALL, 0.24, 0.2, 0, "", Beat("X . x")),
        l(Shiver, 1.3, ALL, 0.22, -0.4, 1, "", Turn("0 1 0 2 1 0 0 1 0 3 2 1")),
        l(Taiko, 1.3, ALL, 0.56, 0.0, 0, "", Beat("X . X x . x X . . X x x")),
        l(Bones, 1.4, ALL, 0.22, 0.5, 0, "", Beat("x X x x X X")),
        l(Brass, 1.5, ALL, 0.24, 0.1, 0, "", Turn("0 - 0 1 - .")),
        l(Rise, 1.0, ALL, 0.20, 0.0, 0, "", Into(4)),
    ], ..PLAIN
};
pub static DROWNED_DEEP: Piece = Piece {
    name: "THE STOPPED FERRY", beat: 62.0, bar: 6, root: 33, mode: DORIAN, chords: &[(0, NINE), (5, M), (0, NINE), (10, J), (3, COLD), (5, M), (8, COLD), (7, SUS)],
    lines: &[
        l(Drone, 0.0, ALL, 0.30, 0.0, 0, "", Under(1)),
        l(Piano, 0.0, CALM, 0.24, 0.2, 1, "xx.x", Turn("0 1 2 3 2 1 0 1 2 3 2 1")),
        l(Viol, 0.0, CALM, 0.14, -0.4, 2, ".xx.", Tune("5 - - 4 - 3 | 4 - - - - - | 3 - - 2 - 1 | 2 - - - - - | 7, - - 1 - 2 | 4 - - 3 - - | 2 - - 1 - 7, | 1 - - - - -", 8)),
        l(Glass, 0.0, ALL, 0.12, 0.5, 2, "", Pad(2)),
        l(Drip, 0.0, ALL, 0.14, -0.7, 0, "", Stray(0.18)),
        l(Bell, 0.0, ALL, 0.10, 0.7, 1, "..xx", Toll(4, 5)),
        l(Bass, 0.6, ALL, 0.32, 0.0, 0, "", Turn("0 - - 0 - .")),
        l(Heart, 0.6, ALL, 0.42, 0.0, 0, "", Beat("X . . x . .")),
        l(Shiver, 1.3, ALL, 0.22, 0.3, 1, "", Turn("0 1 2 1 2 3 2 1 2 1 0 1")),
        l(Taiko, 1.3, ALL, 0.56, 0.0, 0, "", Beat("X . . x . x X . x . x .")),
        l(Men, 1.4, ALL, 0.28, 0.0, 0, "", Tune("1 - - 1 - 2 | 1 - - - - - | 1 - - 3 - 2 | 1 - - 7, - -", 4)),
        l(Rise, 0.9, ALL, 0.20, 0.0, 0, "", Into(2)),
    ], ..PLAIN
};
pub static CLOCKS_DEEP: Piece = Piece {
    name: "SEVEN TO THE HOUR", beat: 104.0, bar: 7, root: 38, mode: HUNGARIAN, chords: &[(0, M), (0, M), (8, J), (0, COLD), (6, DIM), (7, SEV), (8, J), (7, SEV)],
    lines: &[
        l(Tick, 0.0, ALL, 0.12, -0.5, 0, "", Beat("X x x X x X x")),
        l(Drone, 0.0, ALL, 0.24, 0.0, 0, "", Under(1)),
        l(Harp, 0.0, CALM, 0.22, 0.3, 1, "x.xx", Turn("0 . 1 2 . 3 .")),
        l(Box, 0.0, CALM, 0.18, -0.3, 2, ".x.x", Turn("3 . . 2 . 1 .")),
        l(Glass, 0.0, ALL, 0.10, 0.6, 2, "", Pad(2)),
        l(Chain, 0.0, ALL, 0.07, 0.8, 0, "", Stray(0.03)),
        l(Bass, 0.6, ALL, 0.32, 0.0, 0, "", Turn("0 . 0 0 . 0 .")),
        l(Stick, 0.7, ALL, 0.14, 0.5, 0, "", Beat("x . o x . x .")),
        l(Viol, 1.3, ALL, 0.24, -0.3, 2, "", Turn("0 1 2 3 2 1 2")),
        l(Taiko, 1.3, ALL, 0.54, 0.0, 0, "", Beat("X . . X . X x")),
        l(Anvil, 1.4, ALL, 0.14, 0.4, 0, "", Beat(". . . X . . x")),
        l(Brass, 1.5, ALL, 0.24, 0.0, 0, "", Turn("0 - . 1 - 0 .")),
        l(Rise, 1.0, ALL, 0.20, 0.0, 0, "", Into(2)),
    ], ..PLAIN
};
pub static WOOD_DEEP: Piece = Piece {
    name: "WALK BEHIND THE LANTERN", beat: 72.0, root: 38, mode: DORIAN, chords: &[(0, M), (0, M), (10, J), (5, J), (0, M), (3, J), (10, J), (0, TWO)],
    lines: &[
        l(Drone, 0.0, ALL, 0.24, 0.0, 0, "", Under(1)),
        l(Lute, 0.0, CALM, 0.26, 0.3, 0, "xx.x", Turn("0 . 2 1 . 3 2 .")),
        l(Reed, 0.0, CALM, 0.14, -0.3, 1, ".x.x", Tune("5 - 4 3 | 4 - - - | 2 - 3 4 | 3 - 1 - | 5 - 7 5 | 4 - 3 - | 2 - 7, - | 1 - - -", 8)),
        l(Wail, 0.0, ALL, 0.09, 0.7, 1, "", Stray(0.05)),
        l(Creak, 0.0, ALL, 0.10, -0.8, 0, "", Stray(0.06)),
        l(Choir, 0.0, ALL, 0.09, 0.0, 2, "..xx", Pad(2)),
        l(Frame, 0.5, ALL, 0.26, 0.1, 0, "", Beat("X . . x X . x .")),
        l(Bass, 0.6, ALL, 0.30, 0.0, 0, "", Turn("0 . . 0 . . 0 .")),
        l(Lute, 1.3, ALL, 0.34, 0.4, 0, "", Turn("0 1 2 1 3 1 2 1 0 1 2 1 3 2 1 0")),
        l(Taiko, 1.3, ALL, 0.54, 0.0, 0, "", Beat("X . . X . . X . X . x X . x X x")),
        l(Viol, 1.4, ALL, 0.24, -0.3, 2, "", Tune("5 5 4 3 | 4 - 2 - | 2 2 3 4 | 3 - 1 - | 5 5 7 5 | 4 - 3 - | 2 1 7, 2 | 1 - - -", 8)),
        l(Rise, 0.9, ALL, 0.18, 0.0, 0, "", Into(4)),
    ], ..PLAIN
};
pub static KILNS_DEEP: Piece = Piece {
    name: "IT WANTS MORE TIN", beat: 92.0, root: 31, mode: PHRYGIAN, chords: &[(0, FIFTH), (0, FIFTH), (1, FIFTH), (0, FIFTH), (3, FIFTH), (1, FIFTH), (0, NEAR), (0, FIFTH)],
    lines: &[
        l(Drone, 0.0, ALL, 0.34, 0.0, 0, "", Under(1)),
        l(Anvil, 0.0, ALL, 0.10, -0.5, 0, "", Beat("X . x . . X . .")),
        l(Chain, 0.0, ALL, 0.10, 0.7, 0, "", Stray(0.07)),
        l(Boom, 0.0, ALL, 0.30, 0.0, 0, "", Toll(2, 1)),
        l(Organ, 0.0, CALM, 0.14, 0.2, 1, ".xx.", Tune("1 - - - | - - b2 - | 1 - - - | - - - - | 4 - - - | 3 - b2 - | 1 - - - | - - - -", 8)),
        l(Saw, 0.6, ALL, 0.18, 0.0, 0, "", Turn("0 . 0 . 0 0 . 0")),
        l(Taiko, 0.7, ALL, 0.38, 0.0, 0, "", Beat("X . x . X . . .")),
        l(Saw, 1.3, ALL, 0.24, 0.1, 0, "", Turn("0 0 0 . 0 0 1 . 0 0 0 . 1 1 0 .")),
        l(Taiko, 1.3, ALL, 0.60, 0.0, 0, "", Beat("X . x X . x X . X . x X . X x x")),
        l(Anvil, 1.4, ALL, 0.20, 0.5, 0, "", Beat(". . X . . . X . . . X . . X . x")),
        l(Men, 1.4, ALL, 0.30, 0.0, 0, "", Turn("0 - . . 0 - . . 1 - . . 0 - . .")),
        l(Rise, 1.0, ALL, 0.22, 0.0, 0, "", Into(4)),
    ], ..PLAIN
};
pub static BELOW_DEEP: Piece = Piece {
    name: "WHOSE WINDOW IS LIT", beat: 52.0, root: 40, mode: MINOR, chords: &[(0, COLD), (8, COLD), (5, NINE), (1, J), (0, COLD), (3, COLD), (6, DIM), (7, SUS)],
    lines: &[
        l(Drone, 0.0, ALL, 0.30, 0.0, -1, "", Under(1)),
        l(Piano, 0.0, CALM, 0.24, -0.2, 1, "x.xx", Tune(SONG4, 8)),
        l(Strings, 0.0, ALL, 0.10, 0.3, 1, ".xxx", Pad(3)),
        l(Shiver, 0.0, CALM, 0.06, -0.6, 2, "..x.", Pad(2)),
        l(Creak, 0.0, ALL, 0.11, 0.7, 0, "", Stray(0.07)),
        l(Tick, 0.0, ALL, 0.05, -0.5, 0, "", Beat("x . x .")),
        l(Bass, 0.6, ALL, 0.32, 0.0, 0, "", Turn("0 - . 0 0 - . .")),
        l(Heart, 0.6, ALL, 0.44, 0.0, 0, "", Beat("X x . .")),
        l(Cello, 1.3, ALL, 0.34, 0.3, 1, "", Turn("0 1 2 1 0 1 3 1 0 1 2 1 3 2 1 0")),
        l(Taiko, 1.3, ALL, 0.54, 0.0, 0, "", Beat("X . . X . x . . X . . X . x X x")),
        l(Child, 1.4, ALL, 0.16, 0.6, 2, "", Tune(SONG4, 8)),
        l(Rise, 1.0, ALL, 0.20, 0.0, 0, "", Into(4)),
    ], ..PLAIN
};
pub static SALT_DEEP: Piece = Piece {
    name: "KEEP YOUR MOUTH SHUT", beat: 60.0, bar: 3, root: 35, mode: HARMONIC, chords: &[(0, M), (5, M), (0, M), (7, SEV), (8, J), (5, M), (11, DIM), (0, M)],
    lines: &[
        l(Men, 0.0, ALL, 0.20, -0.2, 0, "", Pad(2)),
        l(Choir, 0.0, ALL, 0.14, 0.2, 1, ".x.x", Tune("1 - - | 2 - 3 | 1 - - | 7, - - | 6, - 1 | 4 - 3 | 2 - 7, | 1 - -", 8)),
        l(Organ, 0.0, ALL, 0.12, 0.0, 0, "..xx", Pad(3)),
        l(Breath, 0.0, ALL, 0.12, 0.8, 0, "", Stray(0.08)),
        l(Bell, 0.0, ALL, 0.12, -0.6, 1, "", Toll(4, 1)),
        l(Organ, 0.6, ALL, 0.20, 0.0, -1, "", Under(1)),
        l(Heart, 0.6, ALL, 0.38, 0.0, 0, "", Beat("X . .")),
        l(Organ, 1.3, ALL, 0.26, 0.3, 1, "", Turn("0 1 2 3 2 1 0 2 1 3 2 1")),
        l(Taiko, 1.3, ALL, 0.58, 0.0, 0, "", Beat("X . x X . . X . x X x x")),
        l(Choir, 1.4, ALL, 0.32, 0.0, 1, "", Turn("0 - 0 1 - .")),
        l(Rise, 1.0, ALL, 0.20, 0.0, 0, "", Into(4)),
    ], ..PLAIN
};
pub static TOWER_DEEP: Piece = Piece {
    name: "THE ROPE GOES UP", beat: 86.0, bar: 5, root: 33, mode: MINOR, chords: &[(0, M), (8, J), (3, J), (10, J), (0, M), (5, M), (6, DIM), (7, J)],
    lines: &[
        l(Drone, 0.0, ALL, 0.30, 0.0, 0, "", Under(1)),
        l(Bell, 0.0, ALL, 0.16, 0.4, 1, "", Toll(2, 1)),
        l(Bell, 0.0, ALL, 0.10, -0.5, 1, ".xxx", Toll(4, 3)),
        l(Cello, 0.0, CALM, 0.22, -0.2, 1, "x.xx", Tune("1 - 2 3 - | 5 - - 4 - | 3 - - 2 - | 2 - - - - | 1 - 2 3 - | 4 - - 6 - | 5 - 4 2 - | 1 - - - -", 8)),
        l(Creak, 0.0, ALL, 0.12, 0.8, 0, "", Stray(0.05)),
        l(Bass, 0.6, ALL, 0.32, 0.0, 0, "", Turn("0 . 0 . 0")),
        l(Stick, 0.7, ALL, 0.16, -0.5, 0, "", Beat("x . x o x")),
        l(Strings, 1.3, ALL, 0.24, 0.3, 1, "", Turn("0 1 2 3 2 1 2 3 2 1")),
        l(Taiko, 1.3, ALL, 0.56, 0.0, 0, "", Beat("X . x . X . X . x x")),
        l(Brass, 1.5, ALL, 0.28, 0.0, 0, "", Tune("1 - 2 3 - | 5 - - 4 - | 3 - - 2 - | 2 - - - - | 1 - 2 3 - | 4 - - 6 - | 5 - 4 2 - | 1 - - - -", 8)),
        l(Rise, 1.0, ALL, 0.20, 0.0, 0, "", Into(4)),
    ], ..PLAIN
};
/// For the places where nothing keeps warm.
pub static COLD_ROOMS: Piece = Piece {
    name: "SOMEBODY COUNTED THE BEDS", beat: 48.0, root: 38, mode: MINOR, chords: &[(0, TWO), (8, COLD), (0, TWO), (6, DIM), (5, NINE), (8, COLD), (1, J), (0, SUS)],
    lines: &[
        l(Drone, 0.0, ALL, 0.28, 0.0, 0, "", Under(1)),
        l(Glass, 0.0, ALL, 0.16, -0.4, 2, "", Pad(3)),
        l(Piano, 0.0, CALM, 0.20, 0.3, 1, "x.x.", Tune("1 - - - | 3 - - - | 2 - - - | . . . . | 4 - - - | 3 - - - | 2 - - - | 1 - - -", 8)),
        l(Breath, 0.0, ALL, 0.15, 0.7, 0, "", Stray(0.09)),
        l(Wail, 0.0, ALL, 0.09, -0.8, 1, "", Stray(0.05)),
        l(Heart, 0.6, ALL, 0.44, 0.0, 0, "", Beat("X . x .")),
        l(Bass, 0.6, ALL, 0.32, 0.0, 0, "", Turn("0 - - 0 - - 0 -")),
        l(Shiver, 1.3, ALL, 0.24, 0.3, 2, "", Turn("0 1 0 1 2 1 2 1 0 1 0 1 3 2 1 0")),
        l(Taiko, 1.3, ALL, 0.56, 0.0, 0, "", Beat("X . . . X . x . X . . x X . x x")),
        l(Rise, 0.9, ALL, 0.20, 0.0, 0, "", Into(4)),
    ], ..PLAIN
};
/// And for those that are warmer than they should be.
pub static WARM_ROOMS: Piece = Piece {
    name: "IT IS PLEASED TO SEE YOU", beat: 66.0, bar: 3, root: 32, mode: LOCRIAN, chords: &[(0, NEAR), (1, J), (0, HURT), (6, DIM)],
    lines: &[
        l(Heart, 0.0, ALL, 0.42, 0.0, 0, "", Beat("X x .")),
        l(Drone, 0.0, ALL, 0.32, 0.0, 0, "", Under(1)),
        l(Box, 0.0, CALM, 0.16, 0.5, 3, "x.x.", Tune("5 - 3 | 4 - b2 | 3 b2 1 | b2 - -", 4)),
        l(Reed, 0.0, ALL, 0.11, -0.4, 0, ".x.x", Pad(2)),
        l(Drip, 0.0, ALL, 0.15, 0.7, 0, "", Stray(0.18)),
        l(Breath, 0.0, ALL, 0.18, -0.6, 0, "", Stray(0.10)),
        l(Saw, 0.6, ALL, 0.20, 0.0, 0, "", Turn("0 - 0 1 - .")),
        l(Taiko, 1.3, ALL, 0.58, 0.0, 0, "", Beat("X . x X x . X . X x x x")),
        l(Shiver, 1.3, ALL, 0.24, 0.3, 2, "", Turn("0 1 0 1 2 1 0 1 0 3 2 1")),
        l(Brass, 1.5, ALL, 0.26, 0.0, 0, "", Turn("0 - - 1 - 0")),
        l(Rise, 0.9, ALL, 0.22, 0.0, 0, "", Into(4)),
    ], ..PLAIN
};
/// One of those that have been down here longest, and have been given a name.
pub static NAMED: Piece = Piece {
    name: "IT HAS A NAME", beat: 132.0, root: 38, mode: PHRYGIAN, chords: &[(0, M), (0, M), (1, J), (0, M), (8, J), (10, J), (1, J), (0, FIFTH)],
    lines: &[
        l(Taiko, 0.0, ALL, 0.60, 0.0, 0, "", Beat("X . x X . x X . X . x X . X x x")),
        l(Saw, 0.0, ALL, 0.24, 0.0, 0, "", Turn("0 0 . 0 0 . 0 . 0 0 . 0 1 . 1 .")),
        l(Cello, 0.0, ALL, 0.32, 0.3, 1, "", Turn("0 1 0 2 0 1 0 3 0 1 0 2 3 2 1 0")),
        l(Bones, 0.0, ALL, 0.20, -0.5, 0, "", Beat(". . X . . X . x")),
        l(Brass, 0.0, ALL, 0.30, -0.1, 0, ".x", Tune("1 - - b2 | 1 - - - | 4 - 3 b2 | 1 - - - | 6 - 5 4 | 5 - - - | 4 - 3 b2 | 1 - - -", 8)),
        l(Men, 0.0, ALL, 0.28, 0.0, 1, "x.", Turn("0 - . . 0 - . . 0 - . 0 1 - . .")),
        l(Bell, 0.0, ALL, 0.20, 0.5, 0, "", Toll(4, 1)),
        l(Rise, 0.0, ALL, 0.22, 0.0, 0, "", Into(4)),
    ], ..LORD
};
/// The town, when somebody has come to it with you.
pub static TOGETHER: Piece = Piece {
    name: "MORE THAN ONE LAMP", beat: 74.0, bar: 3, root: 38, mode: DORIAN, chords: &[(0, M), (5, J), (10, J), (0, M), (3, J), (10, J), (5, J), (0, M)],
    lines: &[
        l(Lute, 0.0, ALL, 0.30, 0.3, 0, "", Turn("0 1 2 3 2 1")),
        l(Bass, 0.0, ALL, 0.26, 0.0, 0, "", Turn("0 - 0")),
        l(Reed, 0.0, ALL, 0.18, -0.3, 1, "x.x.", Tune("1 - 2 | 3 - 5 | 4 - 2 | 1 - - | 5 - 7 | 6 - 4 | 3 - 2 | 1 - -", 8)),
        l(Viol, 0.0, ALL, 0.16, -0.4, 2, ".xx.", Tune(SONG, 8)),
        l(Cello, 0.0, ALL, 0.18, 0.3, 1, "..xx", Tune(REST, 8)),
        l(Frame, 0.0, ALL, 0.18, 0.2, 0, ".xxx", Beat("X . x")),
        l(Harp, 0.0, ALL, 0.14, 0.5, 1, "...x", Turn("0 1 2")),
        l(Strings, 0.0, ALL, 0.10, 0.0, 1, "..xx", Pad(3)),
    ], ..PLAIN
};

// ---- ends ---

pub static FALLEN: Piece = Piece {
    name: "SOMEONE CARRIES YOU", beat: 46.0, bar: 3, root: 38, chords: &[(0, M), (8, J), (5, M), (7, SUS)],
    lines: &[
        l(Drone, 0.0, ALL, 0.34, 0.0, 0, "", Under(1)),
        l(Piano, 0.0, ALL, 0.28, 0.0, 1, "", Tune("5 - 3 | 4 - 2 | . . . | . . .", 4)),
        l(Bell, 0.0, ALL, 0.22, 0.3, 0, "", Toll(2, 1)),
        l(Men, 0.0, ALL, 0.14, 0.0, 0, "", Pad(2)),
    ], ..LORD
};
/// All of it, at last, with the half nobody remembered.
pub static SUNG: Piece = Piece {
    name: "ALL OF IT", beat: 66.0, bar: 3, root: 38, chords: &[(0, M), (5, M), (8, J), (7, SUS), (0, M), (8, J), (10, J), (3, J)],
    lines: &[
        l(Child, 0.0, ALL, 0.30, 0.0, 3, "x...", Tune(SONG, 8)),
        l(Child, 0.0, ALL, 0.30, 0.0, 3, ".x..", Tune(REST, 8)),
        l(Choir, 0.0, ALL, 0.26, -0.1, 2, "..x.", Tune(SONG, 8)),
        l(Choir, 0.0, ALL, 0.26, -0.1, 2, "...x", Tune(REST, 8)),
        l(Piano, 0.0, ALL, 0.30, 0.1, 1, ".xxx", Turn("0 1 2 3 2 1")),
        l(Strings, 0.0, ALL, 0.18, -0.4, 1, "..xx", Pad(4)),
        l(Cello, 0.0, ALL, 0.26, 0.4, 0, ".xxx", Tune("1 - - | 4 - - | 6 - - | 5 - - | 1 - - | 6, - - | 7, - - | 3 - -", 8)),
        l(Bell, 0.0, ALL, 0.24, 0.5, 1, "..xx", Toll(4, 1)),
        l(Drone, 0.0, ALL, 0.20, 0.0, 0, "", Under(1)),
    ], ..PLAIN
};

#[cfg(test)]
pub static EVERY: [&Piece; 47] = [
    &TITLE, &HOME, &HOME_LATE, &CRYPT, &DROWNED, &CLOCKS, &MOTHWOOD, &KILNS, &BELOW, &SALT, &TOWER, &HUSH, &CHOIRLESS, &FERRYWIFE, &HOURWARDEN, &STAG, &BELLFOUNDER, &OTHER,
    &CHOIRMOTHER, &MAE, &SLEEPER, &MIREMAW, &FIFTH_DELVER, &STRAW_KING, &WINTER, &THROAT, &STACKS, &FAIR, &NURSE, &WORD, &KEEPER, &RINGMASTER, &HUNTED, &FALLEN, &SUNG,
    &CRYPT_DEEP, &DROWNED_DEEP, &CLOCKS_DEEP, &WOOD_DEEP, &KILNS_DEEP, &BELOW_DEEP, &SALT_DEEP, &TOWER_DEEP, &COLD_ROOMS, &WARM_ROOMS, &NAMED, &TOGETHER,
];

// ---- playing it ---

/// A note about to be played.
pub struct Note {
    pub who: I,
    pub note: f32,
    pub gain: f32,
    pub pan: f32,
    pub hold: f32,
    pub wait: f32,
    pub line: usize,
}

/// A step of a tune: where it falls and how long it lasts, in steps, and how far above the root.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stepped {
    at: u32,
    long: u32,
    up: f32,
}

pub fn read_tune(tune: &str, mode: &[i8; 7]) -> (Vec<Stepped>, u32) {
    let mut out: Vec<Stepped> = Vec::new();
    let mut n = 0;
    let mut held = false;
    for word in tune.split_whitespace().filter(|w| *w != "|") {
        match word {
            "-" => if held && let Some(last) = out.last_mut() {
                last.long += 1;
            },
            "." => held = false,
            _ => {
                let mut up = 0.0;
                let mut step = 0;
                for c in word.chars() {
                    match c {
                        'b' => up -= 1.0,
                        '#' => up += 1.0,
                        '\'' => up += 12.0,
                        ',' => up -= 12.0,
                        c => step = c.to_digit(10).expect("a step of the scale") as usize - 1,
                    }
                }
                // A flat is only a flat if the scale has not made it one already.
                if word.starts_with('b') && matches!((step, mode[step]), (1, 1) | (2, 3) | (5, 8) | (6, 10)) {
                    up += 1.0;
                }
                out.push(Stepped { at: n, long: 1, up: up + f32::from(mode[step]) });
                held = true;
            }
        }
        n += 1;
    }
    (out, n)
}

pub struct Deck {
    pub piece: &'static Piece,
    pub id: u32,
    pub ending: bool,
    pub gain: f32,
    /// How loud each line is, now.
    pub lines: Vec<f32>,
    tunes: Vec<(Vec<Stepped>, u32)>,
    dice: Dice,
    wait: f32,
    /// How far through it is, in beats.
    beat: f64,
}

impl Deck {
    pub fn new(piece: &'static Piece, seed: u32, id: u32, wait: f32) -> Self {
        let tunes = piece.lines.iter().map(|l| if let Tune(t, _) = l.plays { read_tune(t, &piece.mode) } else { (Vec::new(), 1) }).collect();
        Self { piece, id, ending: false, gain: 1.0, lines: vec![0.0; piece.lines.len()], tunes, dice: Dice::new(seed ^ id), wait, beat: 0.0 }
    }

    pub fn step(&mut self, secs: f32, heat: f32, out: &mut Vec<Note>) {
        for (now, l) in self.lines.iter_mut().zip(self.piece.lines) {
            let want = if l.heat.0 <= 0.0 { 1.0 } else { ((heat - l.heat.0) / 0.25 + 1.0).clamp(0.0, 1.0) } * ((l.heat.1 - heat) / 0.25 + 1.0).clamp(0.0, 1.0);
            *now += (want - *now) * (secs * 2.4).min(1.0);
        }
        if self.ending {
            self.gain -= secs / 3.0 * (self.gain + 0.25);
            return;
        }
        if self.wait > 0.0 {
            self.wait -= secs;
            return;
        }
        let p = self.piece;
        let long = 60.0 / p.beat;
        let (from, to) = (self.beat, self.beat + f64::from(secs / long));
        self.beat = to;
        let bar_long = p.bar as f32 * long;
        // Whether a step falls in this block, and how soon; everyone is a little late, or early.
        let falls = |at: f64| (at >= from && at < to).then_some((at - from) as f32 * long);
        let bar = (from / f64::from(p.bar)) as u32;
        for (n, l) in p.lines.iter().enumerate() {
            if self.lines[n] < 0.01 && l.heat.0 > 0.0 {
                continue;
            }
            for bar in [bar, bar + 1] {
                let start = f64::from(bar * p.bar);
                if start >= to {
                    continue;
                }
                let turn = bar / 8;
                let here = |b: u32| l.when.is_empty() || l.when.as_bytes()[(b / 8) as usize % l.when.len()] == b'x';
                let chord = p.chords[bar as usize % p.chords.len()];
                let base = f32::from(p.root) + f32::from(l.octave) * 12.0;
                let d = &mut self.dice;
                let mut play = |d: &mut Dice, wait: f32, up: f32, gain: f32, hold: f32, loose: f32| {
                    out.push(Note { who: l.who, note: base + up, gain: gain * l.gain * d.range(0.86, 1.08), pan: l.pan, hold, wait: wait + d.unit() * loose, line: n });
                };
                let steps = |s: &str| s.split_whitespace().count() as u32;
                match &l.plays {
                    Pad(many) if here(bar) => if let Some(w) = falls(start) {
                        let same = bar > 0 && bar % 8 != 0 && p.chords[(bar as usize - 1) % p.chords.len()].0 == chord.0;
                        // The same chord again is only leaned on.
                        for (i, up) in chord.1.iter().take(usize::from(*many)).enumerate() {
                            let mut up = f32::from(chord.0 + *up);
                            // Kept near the middle, so that the hands hardly move.
                            if up > 11.0 {
                                up -= 12.0;
                            }
                            play(d, w, up, if same { 0.8 } else { 1.0 } * (1.0 - i as f32 * 0.08), bar_long * 0.98, 0.05);
                        }
                    },
                    Under(step) if here(bar) => if let Some(w) = falls(start) {
                        play(d, w, f32::from(p.mode[(*step - 1) as usize]), 1.0, bar_long * 1.02, 0.02);
                    },
                    Turn(s) if here(bar) => {
                        let many = steps(s);
                        let one = f64::from(p.bar) / f64::from(many);
                        for (i, w) in s.split_whitespace().enumerate() {
                            let Some(k) = w.chars().next().and_then(|c| c.to_digit(10)) else { continue };
                            if let Some(wait) = falls(start + one * i as f64) {
                                let tie = s.split_whitespace().skip(i + 1).take_while(|w| *w == "-").count() as f32 + 1.0;
                                let up = f32::from(chord.0 + chord.1[k as usize % chord.1.len()]) + 12.0 * (k / 4) as f32;
                                play(d, wait, up, if i == 0 { 1.12 } else { 0.92 }, tie * one as f32 * long * 0.92, 0.010);
                            }
                        }
                    }
                    Tune(_, bars) => {
                        let (notes, many) = &self.tunes[n];
                        let one = f64::from(p.bar * bars) / f64::from((*many).max(1));
                        let lap = f64::from(bar / bars * bars * p.bar);
                        for s in notes {
                            let at = lap + one * f64::from(s.at);
                            if at < start || at >= start + f64::from(p.bar) || !here((at / f64::from(p.bar)) as u32) {
                                continue;
                            }
                            if let Some(w) = falls(at) {
                                play(d, w, s.up, 1.0, s.long as f32 * one as f32 * long * 0.97, 0.025);
                            }
                        }
                    }
                    Stray(odds) => for b in 0..p.bar {
                        if let Some(w) = falls(start + f64::from(b)) && d.unit() < *odds {
                            let up = f32::from(p.mode[(d.unit() * 6.99) as usize]);
                            let pan = l.pan * d.range(0.3, 1.0) * if d.unit() < 0.3 { -1.0 } else { 1.0 };
                            out.push(Note { who: l.who, note: if l.who.manner().tuned { base + up } else { (d.unit() * 3.0).floor() }, gain: l.gain * d.range(0.4, 1.0), pan, hold: 4.0, wait: w + d.unit() * long, line: n });
                        }
                    },
                    Beat(s) if here(bar) => {
                        let many = steps(s);
                        let one = f64::from(p.bar) / f64::from(many);
                        // The last bar of a stretch says that another is coming.
                        let fill = bar % 8 == 7 && matches!(l.who, I::Taiko | I::Frame);
                        for (i, w) in s.split_whitespace().enumerate() {
                            let Some(wait) = falls(start + one * i as f64) else { continue };
                            let g = match w { "X" => 1.0, "x" => 0.55, "o" => 0.28, _ if fill && i as u32 >= many * 3 / 4 => 0.6, _ => continue };
                            let how = if w == "X" { 0.0 } else { 1.0 + (d.unit() * 2.0).floor() };
                            out.push(Note { who: l.who, note: how, gain: g * l.gain * d.range(0.88, 1.08), pan: l.pan, hold: 9.0, wait: wait + d.unit() * 0.006, line: n });
                        }
                    }
                    Toll(every, step) if bar % every == 0 && here(bar) => if let Some(w) = falls(start) {
                        play(d, w, f32::from(p.mode[(*step - 1) as usize]), 1.0, bar_long, 0.01);
                    },
                    // It is three seconds long, and has to be over on the beat.
                    Into(every) if (bar + 1) % every == 0 && here(turn * 8) => if let Some(w) = falls(start + f64::from(p.bar) - f64::from((3.55 / long).min(p.bar as f32))) {
                        play(d, w, 0.0, 1.0, 9.0, 0.0);
                    },
                    _ => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tune_fits_its_bars_and_every_piece_plays() {
        for p in EVERY {
            for l in p.lines {
                if let Tune(t, bars) = l.plays {
                    let (notes, many) = read_tune(t, &p.mode);
                    assert!(!notes.is_empty(), "{}", p.name);
                    assert!(many % bars == 0 && many / bars % p.bar == 0, "{}: {many} steps in {bars} bars of {}: {t}", p.name, p.bar);
                }
                if let Turn(s) | Beat(s) = l.plays {
                    let n = s.split_whitespace().count() as u32;
                    assert!(n % p.bar == 0 || p.bar % n == 0 || (2 * n) % p.bar == 0, "{}: {n} in a bar of {}", p.name, p.bar);
                    assert!(s.split_whitespace().all(|w| w.len() == 1), "{}: {s}", p.name);
                }
            }
            for heat in [0.0, 1.0, 2.0] {
                let mut deck = Deck::new(p, 3, 1, 0.0);
                let mut out = Vec::new();
                for _ in 0..4000 {
                    deck.step(0.004, heat, &mut out);
                }
                assert!(out.len() > 4, "{} is silent at {heat}", p.name);
                assert!(out.iter().filter(|n| n.who.manner().tuned).all(|n| (20.0..100.0).contains(&n.note)), "{} goes out of reach", p.name);
            }
        }
    }

    #[test]
    fn a_tune_is_read_as_it_is_sung() {
        let (t, many) = read_tune("5 - 3 | b2 . 7,", &MINOR);
        assert_eq!(many, 6);
        assert_eq!(t, vec![Stepped { at: 0, long: 2, up: 7.0 }, Stepped { at: 2, long: 1, up: 3.0 }, Stepped { at: 3, long: 1, up: 1.0 }, Stepped { at: 5, long: 1, up: -2.0 }]);
        assert_eq!(read_tune("b2", &PHRYGIAN).0[0].up, 1.0);
    }
}
