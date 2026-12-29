//! The studio computer: what is on its screen, and working at it. Eight tracks, sixteen
//! patterns and a song play everything that is plugged into the box beside it. One player at a
//! time has the mouse; whoever else sits down sees the same screen and gets it next.

use crate::{
    hands::{Me, keyboard},
    ink::{Canvas, Side, hash, hex},
    menu::Menu,
    pad::Pad,
    session::Session,
    shared::{Edit, Say, View, bar_of, steps, tick_of},
    sound::{Fx, Sound},
    studio::{Id, Op, Studio},
    things::find,
};
use bevy::prelude::*;
use oz_rack::{
    modules,
    score::{BAR, FULL, MOST_LANES, PATTERNS, Part, Pattern, REST, Row, SCALES, Song, TICKS, TRACKS, Tone},
};

/// What a lane is called that goes out of the MOVE jack.
pub const MOVE: &str = "MOVE JACK";
/// The picture, in points.
pub const WIDE: f32 = 880.0;
pub const HIGH: f32 = 550.0;

const LEFT: f32 = 184.0;
const TOP: f32 = 44.0;
const TRACK: f32 = 38.0;
const GRID: Rect = Rect { min: Vec2::new(236.0, TOP), max: Vec2::new(872.0, TOP + TRACK * 8.0) };
const LANE: Rect = Rect { min: Vec2::new(236.0, 354.0), max: Vec2::new(872.0, 408.0) };
/// Steps on one page.
const PAGE: u32 = 32;
/// Notes in sight.
const NOTES: usize = 24;
const TINTS: [u32; 8] = [0xff5a5f, 0xffa630, 0x8ee04e, 0x35d6d0, 0x4f9dff, 0xb07bff, 0xff7ac8, 0xf2e05a];
const LONGS: [u8; 6] = [1, 2, 3, 4, 8, 16];

// ---- What is plugged in ---------------------------------------------------------------------

/// What a track's outputs go to: things by MIDI first, then those by pitch and gate.
pub fn targets(studio: &Studio, id: Id, track: usize) -> Vec<(Id, bool)> {
    let mut all: Vec<(Id, bool)> = Vec::new();
    for (row, midi) in [(0, true), (1, false), (2, false), (3, false)] {
        for (to, _) in studio.cables.iter().filter(|c| c.1.from == (id, (row * TRACKS + track) as u8)) {
            if !all.iter().any(|a| a.0 == to.0) {
                all.push((to.0, midi));
            }
        }
    }
    all.sort_by_key(|a| !a.1);
    all
}

/// The knobs a track can move: which, its name, how far round it is. They are those of the first
/// thing its MIDI cable goes to.
pub fn knobs(studio: &Studio, id: Id, track: usize) -> Vec<(u16, String, f32)> {
    let Some(t) = targets(studio, id, track).into_iter().find(|t| t.1).and_then(|t| studio.things.get(&t.0)) else { return vec![] };
    let Some(m) = find(&t.key).and_then(|i| i.module()) else { return vec![] };
    let steps: Vec<&str> = modules::all()[m].ctls.iter().filter_map(|c| if let oz_rack::def::Ctl::Steps { name, .. } = c { Some(*name) } else { None }).collect();
    let all = &crate::reach::counts()[m].params;
    all.iter().enumerate().filter(|(n, p)| !p.held && *n < 255 && !steps.iter().any(|s| p.name.strip_prefix(s).is_some_and(|r| r.trim().parse::<u8>().is_ok()))).map(|(n, p)| (n as u16, p.name.to_string(), t.params.get(n).map_or(0.0, |v| p.turn(*v)))).collect()
}

/// The drums a track plays, lowest first, if it is drums.
fn drums(studio: &Studio, id: Id, track: usize) -> Option<Vec<String>> {
    const ALL: [&str; 14] = ["KICK", "SNARE", "HAT", "OPEN HAT", "CLAP", "LOW TOM", "TOM", "HIGH TOM", "RIM", "CRASH", "RIDE", "BELL", "SHAKER", "CONGA"];
    let t = studio.things.get(&targets(studio, id, track).into_iter().find(|t| t.1)?.0)?;
    let kit = |k: &[usize]| Some(k.iter().map(|k| ALL[*k].to_string()).collect());
    match t.key.as_str() {
        "boomer" => Some(["KICK", "SNARE", "CLAP", "HAT", "OPEN HAT", "TOM", "BELL", "SHAKER"].map(String::from).into()),
        "rhythmbox" => kit(&[0, 1, 2, 8]),
        "circles" => Some((1..=4).map(|n| format!("WHEEL {n}")).collect()),
        "u_drums" => kit(&[0, 1, 2, 3, 4, 6, 9, 11]),
        "drumkit" => kit(&[0, 1, 2, 3, 5, 7, 9, 10]),
        "crunchbox" => kit(&[0, 1, 2, 3, 4, 8, 6, 9]),
        key => keyboard(key).filter(|k| k.2).map(|k| if k.1 > 8 { (0..k.1).map(|n| ALL.get(n as usize).map_or(format!("PAD {}", n + 1), |s| s.to_string())).collect() } else { (1..=k.1).map(|n| format!("PAD {n}")).collect() }),
    }
}

/// All the screen says that is not in the song itself.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Info {
    /// What each track plays, and its drums.
    tracks: Vec<(String, Option<Vec<String>>)>,
    knobs: Vec<(u16, String, f32)>,
    /// Who sits here, the one with the mouse first.
    names: Vec<String>,
    mine: bool,
    here: bool,
    playing: bool,
    bpm: f32,
    pad: bool,
}

impl Info {
    /// Something on it moves by itself.
    pub fn moves(&self) -> bool {
        self.playing || !self.names.is_empty() && !self.mine
    }

    pub fn of(session: &Session, id: Id, pad: bool) -> Self {
        let s = &session.studio;
        let shared = s.things.get(&id).and_then(|t| t.shared.as_ref());
        let queue = shared.map_or(vec![], |s| s.queue.clone());
        let track = shared.and_then(|s| s.song()).map_or(0, |v| v.1.track as usize);
        let name = |t: usize| {
            let all = targets(s, id, t);
            let first = all.first().and_then(|a| find(&s.things.get(&a.0)?.key)).map_or("NOTHING PLUGGED IN", |i| i.name);
            if all.len() > 1 { format!("{first} +{}", all.len() - 1) } else { first.into() }
        };
        Self {
            tracks: (0..TRACKS).map(|t| (name(t), drums(s, id, t))).collect(),
            knobs: knobs(s, id, track),
            names: queue.iter().map(|w| name_of(session, *w)).collect(),
            mine: queue.first() == Some(&session.me),
            here: queue.contains(&session.me),
            playing: s.playing,
            bpm: s.bpm,
            pad,
        }
    }
}

pub fn name_of(session: &Session, who: u8) -> String {
    session.people.iter().find(|p| p.who == who).map_or_else(|| if who == session.me { session.name.clone() } else { "SOMEBODY".into() }, |p| p.name.clone())
}

// ---- Where everything is --------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum Hit {
    Play,
    Rec,
    Bpm(i8),
    Mode,
    Swing(i8),
    Key,
    Scale,
    Pass,
    Track(u8),
    Mute(u8),
    /// A place on the grid: how many ticks into the pattern, and which note.
    Note(u32, u8),
    Hear(u8),
    Lane(u32, u8),
    Tab(i8),
    List,
    Drop,
    Pattern(u8),
    Bars(i8),
    Page(i8),
    Long,
    Copy,
    Paste,
    Clear,
    Double,
    Make,
    Octave(i8),
    Row(u8),
    AddRow,
    CutRow,
    Times(i8),
    Shift(i8),
    From,
    Next,
    Loop,
    Pick(u16),
    More(i8),
    Close,
}

struct Button {
    at: Rect,
    hit: Hit,
    words: String,
    lit: bool,
    tone: u32,
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x, y, x + w, y + h)
}

/// How wide a step is, and how many are on the page.
fn page(song: &Song, v: &View) -> (f32, u32) {
    let all = steps(&song.patterns[v.pattern as usize]);
    let shown = all.min(PAGE);
    (GRID.width() / shown as f32, shown)
}

fn first_step(song: &Song, v: &View) -> u32 {
    let bars = song.patterns[v.pattern as usize].bars as u32;
    (v.page as u32).min(bars.saturating_sub(1) / 2) * PAGE
}

/// How many notes are in sight, and the lowest.
fn rows(info: &Info, v: &View) -> (usize, u8) {
    match info.tracks.get(v.track as usize).and_then(|t| t.1.as_ref()) { Some(d) => (d.len().clamp(4, 16), 0), None => (NOTES, v.low.min(127 - NOTES as u8)) }
}

/// Whether the song plays, not one pattern; as of a bar.
fn whole(song: &Song, bar: u32) -> bool {
    let _ = bar;
    song.cue.next.map_or(song.cue.song, |n| n.0)
}

fn note_name(n: u8) -> String {
    format!("{}{}", ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"][n as usize % 12], n as i32 / 12 - 1)
}

const ROW_WIDE: f32 = 58.0;
const ROWS: usize = 14;

fn first_row(v: &View) -> usize {
    (v.row as usize).saturating_sub(ROWS - 3)
}

/// Every button on the screen: drawn from this, and hit by this.
fn buttons(song: &Song, v: &View, info: &Info) -> Vec<Button> {
    let mut all = Vec::new();
    let mut put = |x: f32, y: f32, w: f32, h: f32, hit: Hit, words: &str, lit: bool, tone: u32| all.push(Button { at: rect(x, y, w, h), hit, words: words.into(), lit, tone });
    const PLAIN: u32 = 0x8fb7ff;
    if let Some(from) = v.list {
        // The list of knobs lies over the grid.
        for (n, k) in std::iter::once((VOLTS_AT, MOVE.to_string(), 0.0)).chain(info.knobs.iter().cloned()).enumerate().skip(from as usize).take(40) {
            let q = n - from as usize;
            let (x, y) = (GRID.min.x + 6.0 + (q % 4) as f32 * 157.0, TOP + 36.0 + (q / 4) as f32 * 26.0);
            let there = song.patterns[v.pattern as usize].parts[v.track as usize].lanes.iter().any(|l| l.knob == k.1);
            put(x, y, 151.0, 22.0, Hit::Pick(n as u16), &k.1, there, 0x3dffb0);
        }
        put(GRID.max.x - 214.0, TOP + 6.0, 64.0, 24.0, Hit::More(-1), "BEFORE", false, PLAIN);
        put(GRID.max.x - 144.0, TOP + 6.0, 64.0, 24.0, Hit::More(1), "MORE", false, PLAIN);
        put(GRID.max.x - 74.0, TOP + 6.0, 68.0, 24.0, Hit::Close, "CLOSE", false, 0xff5a5f);
    }
    // Along the top.
    put(6.0, 6.0, 60.0, 30.0, Hit::Play, if info.playing { "STOP" } else { "PLAY" }, info.playing, 0x3dffb0);
    put(70.0, 6.0, 46.0, 30.0, Hit::Rec, "REC", v.rec, 0xff3a4a);
    put(122.0, 6.0, 22.0, 30.0, Hit::Bpm(-1), "-", false, PLAIN);
    put(202.0, 6.0, 22.0, 30.0, Hit::Bpm(1), "+", false, PLAIN);
    put(300.0, 6.0, 92.0, 30.0, Hit::Mode, if whole(song, 0) { "SONG" } else { "PATTERN" }, whole(song, 0), 0xffe04a);
    put(398.0, 6.0, 20.0, 30.0, Hit::Swing(-1), "-", false, PLAIN);
    put(484.0, 6.0, 20.0, 30.0, Hit::Swing(1), "+", false, PLAIN);
    put(510.0, 6.0, 34.0, 30.0, Hit::Key, &note_name(song.key)[..note_name(song.key).len() - 2], false, PLAIN);
    put(548.0, 6.0, 92.0, 30.0, Hit::Scale, SCALES[song.scale as usize].0, false, PLAIN);
    if info.here && (info.names.len() > 1 || !info.mine) {
        put(806.0, 6.0, 68.0, 30.0, Hit::Pass, if info.mine { "HAND ON" } else { "ASK" }, false, 0xffe04a);
    }
    // Tracks.
    for (t, track) in song.tracks.iter().enumerate() {
        let y = TOP + t as f32 * TRACK;
        put(LEFT - 34.0, y + 7.0, 28.0, TRACK - 15.0, Hit::Mute(t as u8), "M", track.mute, 0xff3a4a);
        put(6.0, y + 1.0, LEFT - 8.0, TRACK - 3.0, Hit::Track(t as u8), "", v.track as usize == t, TINTS[t]);
    }
    // What the row under the grid is.
    put(6.0, 354.0, 22.0, 24.0, Hit::Tab(-1), "<", false, PLAIN);
    put(LEFT - 24.0, 354.0, 22.0, 24.0, Hit::Tab(1), ">", false, PLAIN);
    put(6.0, 383.0, 92.0, 24.0, Hit::List, "MOVE A KNOB", v.list.is_some(), 0x3dffb0);
    if v.lane > 0 {
        put(102.0, 383.0, LEFT - 104.0, 24.0, Hit::Drop, "FORGET IT", false, 0xff5a5f);
    }
    // Patterns.
    for p in 0..PATTERNS {
        put(6.0 + p as f32 * 34.0, 416.0, 31.0, 30.0, Hit::Pattern(p as u8), &((b'A' + p as u8) as char).to_string(), v.pattern as usize == p, 0xffe04a);
    }
    put(560.0, 416.0, 22.0, 30.0, Hit::Bars(-1), "-", false, PLAIN);
    put(646.0, 416.0, 22.0, 30.0, Hit::Bars(1), "+", false, PLAIN);
    if song.patterns[v.pattern as usize].bars > 2 {
        put(682.0, 416.0, 22.0, 30.0, Hit::Page(-1), "<", false, PLAIN);
        put(786.0, 416.0, 22.0, 30.0, Hit::Page(1), ">", false, PLAIN);
    }
    let mut x = 6.0;
    let mut tool = |w: f32, hit: Hit, words: &str, tone: u32, all: &mut dyn FnMut(f32, f32, f32, f32, Hit, &str, bool, u32)| {
        all(x, 452.0, w, 26.0, hit, words, false, tone);
        x += w + 4.0;
    };
    tool(118.0, Hit::Long, &format!("NEW NOTES: {}/16", v.long), PLAIN, &mut put);
    tool(76.0, Hit::Octave(-1), "LOWER", PLAIN, &mut put);
    tool(76.0, Hit::Octave(1), "HIGHER", PLAIN, &mut put);
    tool(118.0, Hit::Make, "MAKE ONE UP", 0x3dffb0, &mut put);
    tool(118.0, Hit::Double, "TWICE AS LONG", PLAIN, &mut put);
    tool(74.0, Hit::Copy, "COPY", PLAIN, &mut put);
    tool(74.0, Hit::Paste, "PASTE", PLAIN, &mut put);
    tool(118.0, Hit::Clear, "CLEAR TRACK", 0xff5a5f, &mut put);
    // The song.
    for (n, r) in song.rows.iter().enumerate().skip(first_row(v)).take(ROWS) {
        let x = 6.0 + (n - first_row(v)) as f32 * (ROW_WIDE + 4.0);
        let times = if r.times == 0 { "HOLD".into() } else { format!("X{}", r.times) };
        put(x, 485.0, ROW_WIDE, 30.0, Hit::Row(n as u8), &format!("{} {times}", (b'A' + r.pattern) as char), v.row as usize == n, 0xffe04a);
    }
    let mut x = 6.0;
    let mut tool = |w: f32, hit: Hit, words: &str, lit: bool, tone: u32| {
        put(x, 520.0, w, 26.0, hit, words, lit, tone);
        x += w + 4.0;
    };
    tool(134.0, Hit::AddRow, &format!("ADD {} TO THE SONG", (b'A' + v.pattern) as char), false, 0x3dffb0);
    if !song.rows.is_empty() {
        tool(66.0, Hit::Times(-1), "FEWER", false, PLAIN);
        tool(66.0, Hit::Times(1), "MORE", false, PLAIN);
        tool(74.0, Hit::Shift(-1), "EARLIER", false, PLAIN);
        tool(74.0, Hit::Shift(1), "LATER", false, PLAIN);
        tool(86.0, Hit::CutRow, "TAKE OUT", false, 0xff5a5f);
        tool(116.0, Hit::From, "PLAY FROM HERE", false, 0x3dffb0);
        tool(92.0, Hit::Next, "GO ON >", song.cue.next.is_some() && info.playing, 0xffe04a);
        tool(124.0, Hit::Loop, if song.again { "THEN: AGAIN" } else { "THEN: SILENCE" }, song.again, PLAIN);
    }
    all
}

const VOLTS_AT: u16 = oz_rack::score::VOLTS;

/// What is under a point.
pub fn hit(song: &Song, v: &View, info: &Info, p: Vec2) -> Option<Hit> {
    if let Some(b) = buttons(song, v, info).into_iter().find(|b| b.at.contains(p)) {
        return Some(b.hit);
    }
    if v.list.is_some() && p.y < GRID.max.y && p.x > LEFT {
        return None;
    }
    let (wide, _) = page(song, v);
    let (n, low) = rows(info, v);
    let note = |y: f32| low + ((GRID.max.y - 0.01 - y) / GRID.height() * n as f32).max(0.0) as u8;
    let tick = |x: f32| ((first_step(song, v) as f32 + (x - GRID.min.x) / wide) * TICKS as f32) as u32;
    if GRID.contains(p) {
        return Some(Hit::Note(tick(p.x.min(GRID.max.x - 0.01)), note(p.y)));
    }
    if p.x > LEFT && p.x < GRID.min.x && p.y >= GRID.min.y && p.y < GRID.max.y {
        return Some(Hit::Hear(note(p.y)));
    }
    (p.x >= LANE.min.x && p.x < LANE.max.x && p.y > LANE.min.y - 5.0 && p.y < LANE.max.y + 5.0).then(|| Hit::Lane(tick(p.x) / TICKS, (((LANE.max.y - p.y) / LANE.height()).clamp(0.0, 1.0) * FULL as f32) as u8))
}

// ---- The picture ----------------------------------------------------------------------------

/// Everything that only changes when somebody does something.
pub fn paint(c: &mut Canvas, song: &Song, v: &View, info: &Info) {
    let (ink, dim) = (hex(0xe8ecf4), hex(0x8790a4));
    let at = Vec2::new;
    c.px.fill(hex(0x0e1118));
    c.slab(at(WIDE * 0.5, 21.0), at(WIDE, 42.0), 0.0, hex(0x171c28), 1.0);
    c.text(at(173.0, 15.0), &format!("{:.0}", info.bpm), 14.0, 54.0, Side::Middle, ink);
    c.text(at(173.0, 31.0), "BPM", 7.5, 54.0, Side::Middle, dim);
    c.text(at(451.0, 15.0), &format!("{}", song.swing), 13.0, 60.0, Side::Middle, ink);
    c.text(at(451.0, 31.0), "SWING", 7.5, 60.0, Side::Middle, dim);
    if let Some(first) = info.names.first() {
        let room = if info.here && info.names.len() > 1 { 150.0 } else { 218.0 };
        c.text(at(650.0, 15.0), &if info.mine { "YOU HAVE THE MOUSE".into() } else { format!("{first} HAS THE MOUSE") }, 9.5, room, Side::Left, if info.mine { hex(0x3dffb0) } else { hex(0xffe04a) });
        if info.names.len() > 1 {
            c.text(at(650.0, 31.0), &format!("NEXT: {}", info.names[1..].join(", ")), 8.0, room, Side::Left, dim);
        }
    } else {
        c.text(at(650.0, 21.0), "SIT DOWN AND PLAY THE ROOM", 9.5, 220.0, Side::Left, dim);
    }
    let pattern = &song.patterns[v.pattern as usize];
    let tint = hex(TINTS[v.track as usize]);
    // Tracks: what they play, and a little picture of it.
    for (t, (name, _)) in info.tracks.iter().enumerate() {
        let y = TOP + t as f32 * TRACK;
        let here = v.track as usize == t;
        let tone = hex(TINTS[t]);
        c.slab(at(6.0 + (LEFT - 8.0) * 0.5, y + TRACK * 0.5 - 0.5), at(LEFT - 8.0, TRACK - 3.0), 4.0, if here { tone * 0.2 + hex(0x171c28) } else { hex(0x171c28) }, 1.0);
        c.slab(at(10.0, y + TRACK * 0.5 - 0.5), at(5.0, TRACK - 9.0), 2.0, tone, if song.tracks[t].mute { 0.25 } else { 1.0 });
        c.text(at(18.0, y + 12.0), &format!("{} {name}", t + 1), 9.5, LEFT - 58.0, Side::Left, if here { ink } else { dim });
        let part = &pattern.parts[t];
        let (lo, hi) = part.notes.iter().fold((127u8, 0u8), |a, n| (a.0.min(n.note), a.1.max(n.note)));
        let all = steps(pattern) as f32 * TICKS as f32;
        for n in &part.notes {
            let (x0, x1) = (n.at as f32 / all, ((n.at + n.long) as f32 / all).min(1.0));
            let up = (n.note - lo) as f32 / (hi - lo).max(1) as f32;
            c.slab(at(18.0 + (x0 + x1) * 0.5 * (LEFT - 60.0), y + 31.0 - up * 8.0), at(((x1 - x0) * (LEFT - 60.0)).max(1.6), 1.8), 0.0, tone * 0.8, 1.0);
        }
    }
    // The grid.
    let (wide, shown) = page(song, v);
    let first = first_step(song, v);
    let (count, low) = rows(info, v);
    let high = GRID.height() / count as f32;
    let kit = info.tracks.get(v.track as usize).and_then(|t| t.1.as_ref());
    for r in 0..count {
        let n = low + r as u8;
        let y = GRID.max.y - (r as f32 + 0.5) * high;
        let black = [1, 3, 6, 8, 10].contains(&(n % 12));
        let fits = kit.is_some() || song.in_scale(n);
        let back = if kit.is_some() { if r % 2 == 0 { hex(0x1a202d) } else { hex(0x151a25) } } else if fits { hex(0x1d2433) } else { hex(0x11151e) };
        c.slab(at(GRID.center().x, y), at(GRID.width(), high - 1.0), 0.0, back, 1.0);
        match kit {
            Some(k) => c.text(at(GRID.min.x - 4.0, y), k.get(r).map_or("", |s| s), 8.0, 46.0, Side::Right, dim),
            None => {
                c.slab(at((LEFT + 4.0 + GRID.min.x) * 0.5, y), at(GRID.min.x - LEFT - 6.0, high - 1.0), 1.0, if black { hex(0x20242e) } else { hex(0xd9dce4) }, 1.0);
                if n % 12 == song.key {
                    c.text(at(GRID.min.x - 5.0, y), &note_name(n), 8.0, 40.0, Side::Right, if black { ink } else { hex(0x20242e) });
                }
            }
        }
    }
    for s in 0..=shown {
        let x = GRID.min.x + s as f32 * wide;
        let k = if s % 16 == 0 { 0.55 } else if s % 4 == 0 { 0.28 } else { 0.09 };
        for r in [GRID, LANE] {
            c.slab(at(x, r.center().y), at(1.2, r.height()), 0.0, hex(0xaebbd6), k);
        }
    }
    let part = &pattern.parts[v.track as usize];
    let span = first * TICKS..(first + shown) * TICKS;
    for n in part.notes.iter().filter(|n| (n.at as u32) < span.end && (n.at + n.long) as u32 > span.start) {
        if n.note < low || n.note as usize >= low as usize + count {
            // Out of sight, above or below.
            let x = GRID.min.x + (n.at as f32 / TICKS as f32 - first as f32) * wide;
            c.slab(at(x + 3.0, if n.note < low { GRID.max.y - 1.5 } else { GRID.min.y + 1.5 }), at(6.0, 3.0), 1.0, tint, 1.0);
            continue;
        }
        let x = |t: u32| GRID.min.x + (t as f32 / TICKS as f32 - first as f32) * wide;
        let (x0, x1) = (x(n.at as u32).max(GRID.min.x), x((n.at + n.long) as u32).min(GRID.max.x));
        let y = GRID.max.y - ((n.note - low) as f32 + 0.5) * high;
        let k = 0.35 + 0.65 * n.vel as f32 / 127.0;
        c.slab(at((x0 + x1) * 0.5, y), at((x1 - x0 - 1.0).max(2.0), high - 2.0), 2.5, tint * k, 1.0);
        c.slab(at(x0 + 1.8, y), at(2.4, high - 3.0), 1.0, Vec3::ONE, 0.6);
    }
    // Under it: how hard, or a knob.
    c.slab(LANE.center(), LANE.size(), 0.0, hex(0x151a25), 0.6);
    let lane = v.lane.checked_sub(1).and_then(|l| part.lanes.get(l as usize));
    let words = lane.map_or("HOW HARD", |l| &l.knob);
    c.text(at((LEFT + 4.0) * 0.5, 366.0), words, 10.0, LEFT - 58.0, Side::Middle, ink);
    if let Some(l) = lane {
        let there = l.knob == MOVE || info.knobs.iter().any(|k| k.1 == l.knob);
        for s in 0..shown {
            let v = l.steps.get((first + s) as usize).copied().unwrap_or(REST);
            let (x, k) = (GRID.min.x + (s as f32 + 0.5) * wide, v as f32 / FULL as f32);
            if v != REST {
                c.slab(at(x, LANE.max.y - k * LANE.height() * 0.5), at(wide - 2.0, k * LANE.height() + 2.0), 1.0, hex(0x3dffb0) * if there { 0.6 } else { 0.2 }, 1.0);
            }
        }
        if !there {
            c.text(LANE.center(), "WHAT IS PLUGGED IN HAS NO SUCH KNOB", 10.0, 500.0, Side::Middle, hex(0xffa630));
        }
    } else {
        for n in part.notes.iter().filter(|n| span.contains(&(n.at as u32))) {
            let x = GRID.min.x + (n.at as f32 / TICKS as f32 - first as f32) * wide;
            let k = n.vel as f32 / 127.0;
            c.slab(at(x + 3.0, LANE.max.y - k * LANE.height() * 0.5), at(4.0, k * LANE.height()), 1.0, tint, 1.0);
        }
    }
    if v.list.is_some() {
        c.slab(GRID.center(), GRID.size() + 2.0, 5.0, hex(0x0b0e15), 0.97);
        c.text(at(GRID.min.x + 10.0, TOP + 19.0), if info.knobs.is_empty() { "PLUG MIDI INTO SOMETHING WITH KNOBS" } else { "WHICH KNOB SHOULD MOVE?" }, 11.0, 390.0, Side::Left, ink);
    }
    c.text(at(614.0, 425.0), &format!("{}", pattern.bars), 12.0, 58.0, Side::Middle, ink);
    c.text(at(614.0, 439.0), if pattern.bars == 1 { "BAR" } else { "BARS" }, 7.5, 58.0, Side::Middle, dim);
    if pattern.bars > 2 {
        c.text(at(745.0, 431.0), &format!("BARS {} TO {}", first / 16 + 1, (first + PAGE) / 16), 9.0, 78.0, Side::Middle, dim);
    }
    if song.rows.is_empty() {
        c.text(at(10.0, 500.0), "NO SONG YET: ADD PATTERNS ONE AFTER ANOTHER", 9.5, 500.0, Side::Left, dim);
    }
    for b in buttons(song, v, info) {
        let (mid, size) = (b.at.center(), b.at.size());
        let tone = hex(b.tone);
        if let Hit::Track(_) = b.hit {
            continue;
        }
        c.slab(mid, size, 4.0, if b.lit { tone * 0.75 } else { hex(0x222a3a) }, 1.0);
        c.text(mid, &b.words, (size.y * 0.42).min(10.5), size.x - 7.0, Side::Middle, if b.lit { hex(0x0b0e15) } else { tone.lerp(ink, 0.45) });
        if let Hit::Pattern(p) = b.hit
            && song.patterns[p as usize].parts.iter().any(|p| !p.is_empty())
        {
            c.slab(at(mid.x, b.at.max.y - 4.0), at(size.x - 12.0, 2.5), 1.0, if b.lit { hex(0x0b0e15) } else { tone }, 1.0);
        }
    }
}

/// What moves by itself on top of it: where the music is, and the pointer of whoever works.
pub fn paint_now(c: &mut Canvas, song: &Song, v: &View, info: &Info, beat: f64, t: f32) {
    let at = Vec2::new;
    let tick = tick_of(beat);
    let words = if info.playing { format!("{}.{}", tick / BAR + 1, tick % BAR / (BAR / 4) + 1) } else { "-".into() };
    c.text(at(262.0, 21.0), &words, 15.0, 66.0, Side::Middle, hex(0xe8ecf4));
    if let Some(a) = info.playing.then(|| song.at(tick)).flatten() {
        let (wide, shown) = page(song, v);
        let first = first_step(song, v);
        let x = GRID.min.x + (a.tick as f32 / TICKS as f32 - first as f32) * wide;
        if a.pattern == v.pattern as usize && x >= GRID.min.x && x <= GRID.min.x + shown as f32 * wide && v.list.is_none() {
            c.slab(at(x, (GRID.min.y + LANE.max.y) * 0.5), at(2.0, LANE.max.y - GRID.min.y), 0.0, Vec3::ONE, 0.85);
        }
        // The pattern and the part of the song that plays.
        let k = a.tick as f32 / (steps(&song.patterns[a.pattern]) * TICKS) as f32;
        c.ring_box(rect(6.0 + a.pattern as f32 * 34.0, 416.0, 31.0, 30.0), hex(0x3dffb0));
        if let Some(r) = a.row.filter(|r| *r >= first_row(v) && *r < first_row(v) + ROWS) {
            let x = 6.0 + (r - first_row(v)) as f32 * (ROW_WIDE + 4.0);
            let turns = song.rows[r].times.max(1) as f32;
            c.slab(at(x + ROW_WIDE * 0.5 * ((a.turn as f32 + k) / turns).min(1.0), 513.0), at(ROW_WIDE * ((a.turn as f32 + k) / turns).min(1.0), 3.0), 1.0, hex(0x3dffb0), 1.0);
        }
    }
    if let Some((whole, n, _)) = song.cue.next.filter(|n| info.playing && n.2 as u64 > tick / BAR && (t * 4.0).fract() < 0.5) {
        let r = if whole { rect(6.0 + (n as usize).saturating_sub(first_row(v)) as f32 * (ROW_WIDE + 4.0), 485.0, ROW_WIDE, 30.0) } else { rect(6.0 + n as f32 * 34.0, 416.0, 31.0, 30.0) };
        c.ring_box(r, hex(0xffe04a));
    }
    if !info.names.is_empty() && !info.mine {
        let p = at(v.mouse[0] as f32 * WIDE, v.mouse[1] as f32 * HIGH) / 1000.0;
        for (o, tone) in [(1.5, Vec3::ZERO), (0.0, hex(0xffe04a))] {
            c.path(&[p + o, p + o + at(0.0, 15.0), p + o + at(4.5, 11.0), p + o + at(11.0, 11.0), p + o], 2.0, tone, 1.0);
        }
        c.text(p + at(14.0, 16.0), &info.names[0], 8.0, 90.0, Side::Left, hex(0xffe04a));
    }
}

impl Canvas {
    fn ring_box(&mut self, r: Rect, tone: Vec3) {
        let (a, b, c, d) = (r.min, Vec2::new(r.max.x, r.min.y), r.max, Vec2::new(r.min.x, r.max.y));
        self.path(&[a, b, c, d, a], 2.0, tone, 1.0);
    }
}

// ---- Working at it --------------------------------------------------------------------------

/// What the mouse is doing on the screen.
enum Drag {
    /// A new note: where it began.
    Draw { at: u16, note: u8 },
    /// Drums, one after another.
    Paint { note: u8, last: u32 },
    Wipe,
    /// A note that is there: the rest of the part, and how far from its start it was taken.
    Move { rest: Part, tone: Tone, off: i32 },
    Stretch { rest: Part, tone: Tone },
    Lane,
    Hear(u8),
}

#[derive(Resource, Default)]
pub struct Desk {
    id: Option<Id>,
    drag: Option<Drag>,
    back: Vec<Op>,
    clip: Option<Part>,
    told: f32,
    /// Since when nothing was done, with somebody waiting.
    idle: f32,
    asked: f32,
    /// Notes being recorded: on which track and pattern, since when.
    held: Vec<(Id, u8, usize, usize, u32, f64, u8)>,
    keys: Vec<(KeyCode, u8)>,
    pub cursor: Option<Vec2>,
}

/// The lower row of letters, a piano from C.
const PIANO: [KeyCode; 12] = [KeyCode::KeyZ, KeyCode::KeyS, KeyCode::KeyX, KeyCode::KeyD, KeyCode::KeyC, KeyCode::KeyV, KeyCode::KeyG, KeyCode::KeyB, KeyCode::KeyH, KeyCode::KeyN, KeyCode::KeyJ, KeyCode::KeyM];

impl Desk {
    fn edit(&mut self, id: Id, edit: Edit, session: &mut Session, sound: &mut Sound) {
        // (A whole stroke is one step to take back: what was before the first of it.)
        let op = Op::At { id, say: Say::Song(edit) };
        if self.drag.is_some() && self.back.is_empty() {
            self.back = session.studio.undo(&op);
            session.act(op, sound);
        } else if self.drag.is_some() {
            session.act(op, sound);
        } else {
            session.act_kept(vec![op], sound);
        }
    }

    fn done(&mut self, id: Id, session: &mut Session, sound: &mut Sound) {
        if let Some(Drag::Hear(note)) = self.drag.take() {
            session.act(Op::Note { id, note, on: false, vel: 0.0 }, sound);
        }
        session.keep(std::mem::take(&mut self.back));
    }
}

/// Gets up from whatever this player sits at.
pub fn leave(me: &mut Me, session: &mut Session, sound: &mut Sound) {
    if let Some(id) = me.desk.take() {
        session.act(Op::At { id, say: Say::Leave(session.me) }, sound);
    }
}

/// Sits down at something people share. False if this player may not.
pub fn sit(me: &mut Me, id: Id, session: &mut Session, sound: &mut Sound) {
    if !session.may(1) {
        return session.notes.push("THE HOST ALLOWS LISTENING ONLY".into());
    }
    session.act(Op::At { id, say: Say::Sit(session.me) }, sound);
    me.desk = Some(id);
    me.free = false;
    sound.fx(Fx::Put, None, 0.3);
}

fn song_of(session: &Session, id: Id) -> Option<(Song, View)> {
    session.studio.things.get(&id)?.shared.as_ref()?.song().map(|(s, v)| (s.clone(), v))
}

#[allow(clippy::too_many_arguments)]
pub fn work(time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>, wheel: Res<bevy::input::mouse::AccumulatedMouseScroll>, menu: Res<Menu>, pad: Res<Pad>, mut desk: ResMut<Desk>, mut me: ResMut<Me>, mut session: ResMut<Session>, mut sound: ResMut<Sound>) {
    use KeyCode::*;
    let (desk, me, session, sound) = (&mut *desk, &mut *me, &mut *session, &mut *sound);
    let heard = std::mem::take(&mut session.heard);
    let Some(id) = me.desk.filter(|id| song_of(session, *id).is_some()) else {
        if let Some(old) = desk.id.take() {
            desk.done(old, session, sound);
            for (_, note) in std::mem::take(&mut desk.keys) {
                session.act(Op::Note { id: old, note, on: false, vel: 0.0 }, sound);
            }
            desk.held.clear();
        }
        return;
    };
    desk.id = Some(id);
    let info = Info::of(session, id, pad.device.is_pad());
    let Some((song, view)) = song_of(session, id) else { return };
    let beat = sound.view.lock().map_or(0.0, |v| v.beat);
    if info.mine {
        record(desk, id, &heard, &song, &view, &info, beat, session, sound);
    }
    if menu.busy() {
        desk.done(id, session, sound);
        return;
    }
    let tap = |k: KeyCode| keys.just_pressed(k);
    let ctrl = keys.any_pressed([ControlLeft, ControlRight, SuperLeft]);

    // Everybody who sits here can play along.
    let kit = info.tracks[view.track as usize].1.is_some();
    let base = if kit { 0 } else { (view.low / 12 + 1) * 12 };
    let mut up = Vec::new();
    desk.keys.retain(|k| keys.pressed(k.0) || { up.push(k.1); false });
    for note in up {
        session.act(Op::Note { id, note, on: false, vel: 0.0 }, sound);
    }
    if !ctrl {
        for (n, k) in PIANO.iter().enumerate().filter(|k| tap(*k.1)) {
            let note = (base + n as u8).min(127);
            desk.keys.push((*k, note));
            session.act(Op::Note { id, note, on: true, vel: if keys.pressed(ShiftLeft) { 1.0 } else { 0.78 } }, sound);
        }
    }

    desk.asked -= time.delta_secs();
    if !info.mine {
        desk.done(id, session, sound);
        let on_it = desk.cursor.and_then(|p| hit(&song, &view, &info, p)) == Some(Hit::Pass);
        if tap(KeyF) || mouse.just_pressed(MouseButton::Left) && on_it {
            if session.me == 0 {
                // (It is the host's room: they need not wait for somebody who went to make tea.)
                session.act(Op::At { id, say: Say::Pass }, sound);
            } else if desk.asked <= 0.0 {
                desk.asked = 6.0;
                session.say("CAN I HAVE THE MOUSE?");
            }
        }
        return;
    }

    // Somebody waits and nothing happens: their turn.
    let busy = keys.get_pressed().next().is_some() || mouse.get_pressed().next().is_some() || !desk.held.is_empty();
    desk.idle = if busy || info.names.len() < 2 { 0.0 } else { desk.idle + time.delta_secs() };
    if desk.idle > 90.0 {
        desk.idle = 0.0;
        session.notes.push("SOMEBODY WAITS: THE MOUSE IS THEIRS NOW".into());
        session.act(Op::At { id, say: Say::Pass }, sound);
        return;
    }

    let now = if info.playing { bar_of(beat) } else { 0 };
    let mut next = view;
    let under = desk.cursor.and_then(|p| hit(&song, &view, &info, p));
    let (down, right) = (mouse.just_pressed(MouseButton::Left), mouse.pressed(MouseButton::Right));
    // Keys for what is done all the time.
    let mut act: Option<Hit> = None;
    if ctrl {
        if tap(KeyC) { act = Some(Hit::Copy) }
        if tap(KeyV) { act = Some(Hit::Paste) }
        if tap(KeyZ) || tap(KeyY) {
            session.step_back(tap(KeyY) || keys.pressed(ShiftLeft), sound);
            return;
        }
    } else {
        for (n, k) in [Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8].into_iter().enumerate() {
            if tap(k) { act = Some(Hit::Track(n as u8)) }
        }
        for (k, h) in [(Space, Hit::Play), (KeyR, Hit::Rec), (KeyF, Hit::Pass), (Comma, Hit::Octave(-1)), (Period, Hit::Octave(1)), (PageUp, Hit::Track((view.track + 7) % 8)), (PageDown, Hit::Track((view.track + 1) % 8)), (BracketLeft, Hit::Pattern((view.pattern + 15) % 16)), (BracketRight, Hit::Pattern((view.pattern + 1) % 16)), (KeyT, Hit::Next)] {
            if tap(k) { act = Some(h) }
        }
    }
    if wheel.delta.y != 0.0 && act.is_none() {
        let d = wheel.delta.y.signum() as i8;
        act = match under {
            Some(Hit::Bpm(_)) => Some(Hit::Bpm(d)),
            Some(Hit::Swing(_)) => Some(Hit::Swing(d)),
            _ if view.list.is_some() => Some(Hit::More(-d)),
            _ => {
                next.low = (next.low as i32 + d as i32 * 2).clamp(0, 127 - NOTES as i32) as u8;
                None
            }
        };
    }
    if down && desk.drag.is_none() && act.is_none() {
        act.clone_from(&under);
    }
    let (p, t) = (view.pattern, view.track);
    let part = song.patterns[p as usize].parts[t as usize].clone();
    let end = steps(&song.patterns[p as usize]) * TICKS;
    let found = |tick: u32, note: u8| part.notes.iter().rev().find(|n| n.note == note && (n.at as u32..(n.at + n.long) as u32).contains(&tick)).copied();

    // Wiping: the right button over notes or over a lane.
    if right && !matches!(desk.drag, Some(Drag::Draw { .. } | Drag::Move { .. })) {
        if desk.drag.is_none() {
            desk.drag = Some(Drag::Wipe);
        }
        match under {
            Some(Hit::Note(tick, note)) if let Some(n) = found(tick, note) => {
                desk.edit(id, Edit::Cut { pattern: p, track: t, notes: vec![(n.at, n.note)] }, session, sound);
                sound.fx(Fx::Tick, None, 0.2);
            }
            Some(Hit::Lane(step, _)) if view.lane > 0 => desk.edit(id, Edit::Step { pattern: p, track: t, lane: view.lane - 1, step: step as u8, value: REST }, session, sound),
            _ => {}
        }
        return;
    }
    if !mouse.pressed(MouseButton::Left) && desk.drag.is_some() {
        desk.done(id, session, sound);
    }
    // On with what was begun.
    match (desk.drag.take(), &under) {
        (Some(Drag::Draw { at, note }), h) => {
            if let Some(Hit::Note(tick, _)) = h {
                let step = tick / TICKS * TICKS + TICKS;
                let long = if step > at as u32 { step - at as u32 } else { 0 };
                let was = part.notes.iter().find(|n| (n.at, n.note) == (at, note));
                desk.drag = Some(Drag::Draw { at, note });
                if let Some(was) = was.filter(|w| long > w.long as u32 || long > 0 && long >= TICKS * view.long as u32 && long != w.long as u32) {
                    desk.edit(id, Edit::Add { pattern: p, track: t, notes: vec![Tone { long: long.min(end - at as u32) as u16, ..*was }] }, session, sound);
                }
            }
            desk.drag = Some(Drag::Draw { at, note });
        }
        (Some(Drag::Paint { note, last }), h) => {
            let mut last = last;
            desk.drag = Some(Drag::Paint { note, last });
            if let Some(Hit::Note(tick, _)) = h && tick / TICKS != last {
                last = tick / TICKS;
                desk.drag = Some(Drag::Paint { note, last });
                if found(tick / TICKS * TICKS, note).is_none() {
                    desk.edit(id, Edit::Add { pattern: p, track: t, notes: vec![Tone { at: (last * TICKS) as u16, long: TICKS as u16, note, vel: 100 }] }, session, sound);
                    sound.fx(Fx::Tick, None, 0.15);
                }
            }
        }
        (Some(Drag::Move { rest, tone, off }), h) => {
            let mut tone = tone;
            let mut to = None;
            if let Some(Hit::Note(tick, note)) = h {
                let fine = if keys.pressed(ShiftLeft) { 1 } else { TICKS as i32 };
                let at = ((*tick as i32 - off + fine / 2).div_euclid(fine) * fine).clamp(0, end as i32 - 1) as u16;
                if (at, *note) != (tone.at, tone.note) {
                    (tone.at, tone.note) = (at, *note);
                    let mut part = rest.clone();
                    part.notes.push(tone);
                    part.notes.sort_by_key(|n| (n.at, n.note));
                    to = Some(part);
                }
            }
            desk.drag = Some(Drag::Move { rest, tone, off });
            if let Some(part) = to {
                desk.edit(id, Edit::Part { pattern: p, track: t, part }, session, sound);
            }
        }
        (Some(Drag::Stretch { rest, tone }), h) => {
            let mut tone = tone;
            let mut to = None;
            if let Some(Hit::Note(tick, _)) = h {
                let fine = if keys.pressed(ShiftLeft) { 1 } else { TICKS };
                let long = ((tick / fine + 1) * fine).saturating_sub(tone.at as u32).clamp(fine.min(TICKS / 2).max(1), end) as u16;
                if long != tone.long {
                    tone.long = long;
                    let mut part = rest.clone();
                    part.notes.push(tone);
                    part.notes.sort_by_key(|n| (n.at, n.note));
                    to = Some(part);
                }
            }
            desk.drag = Some(Drag::Stretch { rest, tone });
            if let Some(part) = to {
                desk.edit(id, Edit::Part { pattern: p, track: t, part }, session, sound);
            }
        }
        (Some(Drag::Lane), h) => {
            desk.drag = Some(Drag::Lane);
            if let Some(Hit::Lane(step, value)) = h {
                draw_lane(desk, id, &part, &view, *step, *value, session, sound);
            }
        }
        (Some(Drag::Hear(old)), h) => {
            let mut note = old;
            if let Some(Hit::Hear(n)) = h && *n != old {
                note = *n;
                session.act(Op::Note { id, note: old, on: false, vel: 0.0 }, sound);
                session.act(Op::Note { id, note, on: true, vel: 0.8 }, sound);
            }
            desk.drag = Some(Drag::Hear(note));
        }
        (d, _) => desk.drag = d,
    }

    let mut rows = song.rows.clone();
    let row = (view.row as usize).min(rows.len().saturating_sub(1));
    let set = |f: &dyn std::ops::Fn(&mut Song)| { let mut s = song.clone(); f(&mut s); Edit::Set { again: s.again, swing: s.swing, key: s.key, scale: s.scale } };
    if act.is_some() && !matches!(act, Some(Hit::Note(..) | Hit::Hear(_) | Hit::Lane(..))) {
        sound.fx(Fx::Click, None, 0.25);
    }
    // (A pattern that is over at this bar.)
    let over = song.at(tick_of(beat)).map_or(now + 1, |a| a.end);
    match act {
        None => {}
        Some(Hit::Play) => {
            session.act(Op::Play { playing: !info.playing, bpm: info.bpm }, sound);
        }
        Some(Hit::Rec) => {
            next.rec = !view.rec;
            if next.rec && !info.playing {
                session.act(Op::Play { playing: true, bpm: info.bpm }, sound);
            }
        }
        Some(Hit::Bpm(d)) => {
            session.act(Op::Play { playing: info.playing, bpm: (info.bpm + d as f32).clamp(30.0, 300.0) }, sound);
        }
        Some(Hit::Mode) => {
            let to = !whole(&song, now);
            if to && song.rows.is_empty() {
                session.notes.push("NO SONG YET: ADD A PATTERN TO IT FIRST".into());
            } else {
                desk.edit(id, Edit::Cue { song: to, from: if to { 0 } else { p as u16 }, bar: if info.playing { over } else { 0 }, now }, session, sound);
            }
        }
        Some(Hit::Swing(d)) => desk.edit(id, set(&|s| s.swing = (s.swing as i32 + d as i32 * 5).clamp(0, 100) as u8), session, sound),
        Some(Hit::Key) => desk.edit(id, set(&|s| s.key = (s.key + 1) % 12), session, sound),
        Some(Hit::Scale) => desk.edit(id, set(&|s| s.scale = (s.scale + 1) % SCALES.len() as u8), session, sound),
        Some(Hit::Pass) => {
            if info.names.len() > 1 {
                session.act(Op::At { id, say: Say::Pass }, sound);
                return;
            }
            session.notes.push("NOBODY ELSE SITS HERE".into());
        }
        Some(Hit::Track(n)) => {
            if n != view.track {
                (next.track, next.lane, next.list) = (n, 0, None);
                // What is played by hand goes where the eyes are.
                let hands = modules::all().iter().find(|d| d.key == "computer").and_then(|d| d.counts().params.iter().position(|p| p.name == "HANDS PLAY"));
                if let Some(index) = hands {
                    session.act(Op::Param { id, index: index as u16, value: n as f32 }, sound);
                }
                // To where its notes are.
                let notes = &song.patterns[p as usize].parts[n as usize].notes;
                if let (Some(lo), Some(hi)) = (notes.iter().map(|n| n.note).min(), notes.iter().map(|n| n.note).max())
                    && (lo < next.low || hi as usize >= next.low as usize + NOTES)
                {
                    next.low = ((lo as i32 + hi as i32) / 2 - NOTES as i32 / 2).clamp(0, 127 - NOTES as i32) as u8;
                }
            }
        }
        Some(Hit::Mute(n)) => desk.edit(id, Edit::Mute { track: n, on: !song.tracks[n as usize].mute }, session, sound),
        Some(Hit::Note(tick, note)) => match found(tick, note) {
            Some(n) if kit => {
                desk.drag = Some(Drag::Wipe);
                desk.edit(id, Edit::Cut { pattern: p, track: t, notes: vec![(n.at, n.note)] }, session, sound);
            }
            Some(n) => {
                let mut rest = part.clone();
                rest.notes.retain(|o| (o.at, o.note) != (n.at, n.note));
                let (wide, _) = page(&song, &view);
                let near = ((n.at + n.long) as f32 - tick as f32) / TICKS as f32 * wide;
                desk.drag = Some(if near < 6.0 && n.long as u32 * 2 > TICKS { Drag::Stretch { rest, tone: n } } else { Drag::Move { rest, tone: n, off: tick as i32 - n.at as i32 } });
            }
            None => {
                let at = (tick / TICKS * TICKS) as u16;
                let long = if kit { TICKS } else { (view.long as u32 * TICKS).min(end - at as u32) } as u16;
                desk.drag = Some(if kit { Drag::Paint { note, last: tick / TICKS } } else { Drag::Draw { at, note } });
                desk.edit(id, Edit::Add { pattern: p, track: t, notes: vec![Tone { at, long, note, vel: 100 }] }, session, sound);
                if !info.playing {
                    session.act(Op::Note { id, note, on: true, vel: 0.78 }, sound);
                    session.act(Op::Note { id, note, on: false, vel: 0.0 }, sound);
                }
            }
        },
        Some(Hit::Hear(note)) => {
            session.act(Op::Note { id, note, on: true, vel: 0.8 }, sound);
            desk.drag = Some(Drag::Hear(note));
        }
        Some(Hit::Lane(step, value)) => {
            desk.drag = Some(Drag::Lane);
            draw_lane(desk, id, &part, &view, step, value, session, sound);
        }
        Some(Hit::Tab(d)) => next.lane = (view.lane as i32 + d as i32).rem_euclid(part.lanes.len() as i32 + 1) as u8,
        Some(Hit::List) => next.list = if view.list.is_some() { None } else { Some(0) },
        Some(Hit::Close) => next.list = None,
        Some(Hit::More(d)) => next.list = Some((view.list.unwrap_or(0) as i32 + d as i32 * 40).clamp(0, info.knobs.len() as i32 / 40 * 40) as u16),
        Some(Hit::Pick(n)) => {
            let knob = if n == 0 { MOVE.to_string() } else { info.knobs.get(n as usize - 1).map_or(String::new(), |k| k.1.clone()) };
            next.list = None;
            match part.lanes.iter().position(|l| l.knob == knob) {
                Some(l) => next.lane = l as u8 + 1,
                None if part.lanes.len() >= MOST_LANES => session.notes.push("FOUR KNOBS A TRACK, NO MORE: FORGET ONE FIRST".into()),
                None => {
                    desk.edit(id, Edit::Knob { pattern: p, track: t, knob, on: true }, session, sound);
                    next.lane = part.lanes.len() as u8 + 1;
                }
            }
        }
        Some(Hit::Drop) => {
            if let Some(l) = view.lane.checked_sub(1).and_then(|l| part.lanes.get(l as usize)) {
                desk.edit(id, Edit::Knob { pattern: p, track: t, knob: l.knob.clone(), on: false }, session, sound);
            }
            next.lane = 0;
        }
        Some(Hit::Pattern(n)) => {
            (next.pattern, next.page, next.lane) = (n, 0, 0);
            // One pattern after another plays the one that is looked at, once this one is over.
            if !whole(&song, now) {
                desk.edit(id, Edit::Cue { song: false, from: n as u16, bar: if info.playing { over } else { 0 }, now }, session, sound);
            }
        }
        Some(Hit::Bars(d)) => {
            let bars = song.patterns[p as usize].bars;
            let to = if d > 0 { [1, 2, 4, 8].into_iter().find(|b| *b > bars).unwrap_or(8) } else { [8, 4, 2, 1].into_iter().find(|b| *b < bars).unwrap_or(1) };
            desk.edit(id, Edit::Bars { pattern: p, bars: to }, session, sound);
        }
        Some(Hit::Page(d)) => next.page = (view.page as i32 + d as i32).rem_euclid(song.patterns[p as usize].bars.div_ceil(2) as i32) as u8,
        Some(Hit::Long) => next.long = LONGS[(LONGS.iter().position(|l| *l == view.long).unwrap_or(0) + 1) % LONGS.len()],
        Some(Hit::Copy) => {
            desk.clip = Some(part.clone());
            session.notes.push(format!("COPIED: TRACK {} OF {}", t + 1, (b'A' + p) as char));
        }
        Some(Hit::Paste) => match desk.clip.clone() {
            Some(part) => desk.edit(id, Edit::Part { pattern: p, track: t, part }, session, sound),
            None => session.notes.push("NOTHING COPIED YET".into()),
        },
        Some(Hit::Clear) => {
            desk.edit(id, Edit::Part { pattern: p, track: t, part: Part::default() }, session, sound);
            next.lane = 0;
        }
        Some(Hit::Double) => {
            let was = &song.patterns[p as usize];
            if was.bars * 2 > oz_rack::score::MOST_BARS {
                session.notes.push("EIGHT BARS ARE THE MOST".into());
            } else {
                desk.edit(id, Edit::Pattern { to: p, pattern: Box::new(double(was)) }, session, sound);
            }
        }
        Some(Hit::Make) => {
            let seed = oz_net::random_u64() as i32;
            let made = make_up(&song, seed, info.tracks[t as usize].1.as_ref().map(|k| k.len()), steps(&song.patterns[p as usize]), view.low);
            desk.edit(id, Edit::Part { pattern: p, track: t, part: Part { notes: made, lanes: part.lanes.clone() } }, session, sound);
        }
        Some(Hit::Octave(d)) => next.low = (view.low as i32 + d as i32 * 12).clamp(0, 127 - NOTES as i32) as u8,
        Some(Hit::Row(n)) => {
            next.row = n;
            if let Some(r) = song.rows.get(n as usize) {
                (next.pattern, next.page, next.lane) = (r.pattern, 0, 0);
            }
        }
        Some(Hit::AddRow) => {
            let at = if rows.is_empty() { 0 } else { row + 1 };
            if rows.len() < oz_rack::score::MOST_ROWS {
                rows.insert(at, Row { pattern: p, times: 1, mutes: 0 });
                next.row = at as u8;
                desk.edit(id, Edit::Rows(rows), session, sound);
            }
        }
        Some(Hit::CutRow) => {
            if row < rows.len() {
                rows.remove(row);
                next.row = row.min(rows.len().saturating_sub(1)) as u8;
                desk.edit(id, Edit::Rows(rows), session, sound);
            }
        }
        Some(Hit::Times(d)) => {
            if let Some(r) = rows.get_mut(row) {
                r.times = (r.times as i32 + d as i32).clamp(0, 32) as u8;
                if r.times == 0 {
                    session.notes.push("HOLD: IT GOES ON UNTIL SOMEBODY PRESSES GO ON".into());
                }
                desk.edit(id, Edit::Rows(rows), session, sound);
            }
        }
        Some(Hit::Shift(d)) => {
            let to = row as i32 + d as i32;
            if to >= 0 && (to as usize) < rows.len() {
                rows.swap(row, to as usize);
                next.row = to as u8;
                desk.edit(id, Edit::Rows(rows), session, sound);
            }
        }
        Some(Hit::From) => {
            desk.edit(id, Edit::Cue { song: true, from: row as u16, bar: if info.playing { over } else { 0 }, now }, session, sound);
            if !info.playing {
                session.act(Op::Play { playing: true, bpm: info.bpm }, sound);
            }
        }
        Some(Hit::Next) => {
            let to = match song.at(tick_of(beat)).filter(|_| info.playing).and_then(|a| a.row) { Some(r) => (r + 1) % rows.len().max(1), None => row };
            if !rows.is_empty() {
                desk.edit(id, Edit::Cue { song: true, from: to as u16, bar: if info.playing { over } else { 0 }, now }, session, sound);
            }
        }
        Some(Hit::Loop) => desk.edit(id, set(&|s| s.again = !s.again), session, sound),
    }

    // Where this player's pointer is, for the others: now and then.
    if let Some(c) = desk.cursor {
        next.mouse = [(c.x / WIDE * 1000.0) as u16, (c.y / HIGH * 1000.0) as u16];
    }
    desk.told -= time.delta_secs();
    if next != view && (desk.told <= 0.0 || View { mouse: view.mouse, ..next } != view) {
        desk.told = 0.1;
        session.act(Op::At { id, say: Say::View(next) }, sound);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_lane(desk: &mut Desk, id: Id, part: &Part, v: &View, step: u32, value: u8, session: &mut Session, sound: &mut Sound) {
    let (pattern, track) = (v.pattern, v.track);
    if v.lane > 0 {
        let was = part.lanes.get(v.lane as usize - 1).and_then(|l| l.steps.get(step as usize));
        if was.is_some_and(|w| *w != value) {
            desk.edit(id, Edit::Step { pattern, track, lane: v.lane - 1, step: step as u8, value }, session, sound);
        }
        return;
    }
    let vel = (value as f32 / FULL as f32 * 127.0).clamp(1.0, 127.0) as u8;
    let notes: Vec<Tone> = part.notes.iter().filter(|n| n.at as u32 / TICKS == step && n.vel != vel).map(|n| Tone { vel, ..*n }).collect();
    if !notes.is_empty() {
        desk.edit(id, Edit::Add { pattern, track, notes }, session, sound);
    }
}

/// What is played while REC is lit is written down, on the nearest step.
#[allow(clippy::too_many_arguments)]
fn record(desk: &mut Desk, id: Id, heard: &[Op], song: &Song, v: &View, info: &Info, beat: f64, session: &mut Session, sound: &mut Sound) {
    if !v.rec || !info.playing {
        desk.held.clear();
        return;
    }
    let tick = tick_of(beat);
    for op in heard {
        let Op::Note { id: on, note, on: down, vel } = *op else { continue };
        // At the computer: its own track. At something it plays: that one's.
        let track = if on == id { Some(v.track as usize) } else { (0..TRACKS).find(|t| targets(&session.studio, id, *t).contains(&(on, true))) };
        let (Some(track), Some(at)) = (track, song.at(tick)) else { continue };
        if down {
            let end = steps(&song.patterns[at.pattern]) * TICKS;
            desk.held.push((on, note, track, at.pattern, (at.tick + TICKS / 2) / TICKS * TICKS % end, beat, (vel * 127.0).clamp(1.0, 127.0) as u8));
        } else if let Some(n) = desk.held.iter().position(|h| (h.0, h.1) == (on, note)) {
            let (_, note, track, pattern, at, since, vel) = desk.held.remove(n);
            let end = steps(&song.patterns[pattern]) * TICKS;
            let long = ((beat - since) * (TICKS * 4) as f64).clamp(TICKS as f64 / 2.0, (end - at) as f64) as u16;
            desk.edit(id, Edit::Add { pattern: pattern as u8, track: track as u8, notes: vec![Tone { at: at as u16, long, note, vel }] }, session, sound);
        }
    }
}

/// The same again after itself.
fn double(was: &Pattern) -> Pattern {
    let mut p = was.clone();
    let half = steps(was);
    p.bars *= 2;
    for part in &mut p.parts {
        let more: Vec<Tone> = part.notes.iter().filter(|n| (n.at as u32) < half * TICKS).map(|n| Tone { at: n.at + (half * TICKS) as u16, ..*n }).collect();
        part.notes.retain(|n| (n.at as u32) < half * TICKS);
        part.notes.extend(more);
        for l in &mut part.lanes {
            l.steps.resize(128, REST);
            l.steps.copy_within(..half as usize, half as usize);
        }
    }
    p
}

/// Something to begin with, in the song's own key: beats for drums, else a line that comes back
/// to where it started.
fn make_up(song: &Song, seed: i32, kit: Option<usize>, long: u32, low: u8) -> Vec<Tone> {
    let r = |a: i32, b: i32| hash(seed.wrapping_add(a * 131), b);
    let mut all = Vec::new();
    let mut put = |step: u32, long: u32, note: u8, vel: f32| all.push(Tone { at: (step * TICKS) as u16, long: (long * TICKS) as u16, note, vel: (vel * 127.0) as u8 });
    match kit {
        Some(n) => {
            let odd = r(1, 1) < 0.4;
            for s in 0..long {
                let (q, k) = (s % 16, s as i32);
                if q % 8 == 0 || !odd && q % 4 == 0 || r(k % 16, 2) < 0.12 { put(s, 1, 0, 0.9) }
                if q % 8 == 4 || r(k % 32, 3) < 0.05 { put(s, 1, 1, if q % 8 == 4 { 0.85 } else { 0.4 }) }
                if n > 2 && (q % 2 == 0 || r(k % 16, 4) < 0.3) { put(s, 1, 2, if q % 4 == 0 { 0.7 } else { 0.45 }) }
                if n > 4 && r(k % 32, 5) < 0.07 { put(s, 1, 3 + (r(k, 6) * (n.min(8) - 3) as f32) as u8, 0.6) }
            }
        }
        None => {
            let scale = SCALES[song.scale as usize].1;
            let base = (low as i32 + 6 - song.key as i32).div_euclid(12) * 12 + song.key as i32;
            let base = if base < low as i32 { base + 12 } else { base };
            let note = |d: i32| (base + scale[d.rem_euclid(scale.len() as i32) as usize] as i32 + d.div_euclid(scale.len() as i32) * 12).clamp(0, 127) as u8;
            // One bar of rhythm, over chords that wander and come home.
            let roots = [0, [3, 4, 5][(r(0, 7) * 2.99) as usize], [2, 5, 3][(r(1, 7) * 2.99) as usize], 4];
            let mut s = 0;
            while s < long {
                let q = (s % 16) as i32;
                let wide = [1, 2, 2, 3, 4][(r(q, 8) * 4.99) as usize].min(long - s);
                if r(q, 9) < 0.82 {
                    let d = roots[(s / 16 % 4) as usize] + [0, 2, 4, 6, 7][(r(q, 10 + (s / 32) as i32) * 4.99) as usize];
                    put(s, wide, note(d % (scale.len() as i32 + 3)), if q % 4 == 0 { 0.85 } else { 0.62 });
                }
                s += wide;
            }
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{shared::What, starts, studio::{Place, Thing}};

    fn room() -> (Session, Sound) {
        let mut s = Session::default();
        let mut sound = Sound::open(0, true);
        let mut start = starts::empty();
        for (id, key, x) in [(1, "computer", -1.0), (2, "glassbox", 1.0), (3, "boomer", 2.0)] {
            assert!(start.apply(&Op::Add { id, thing: Thing::new(key, Place::Room { at: [x, 0.0, 0.0], yaw: 0.0 }) }));
        }
        s.enter(start, 0, &mut sound);
        for (from, to) in [(0u8, 2), (1, 3)] {
            let jack = crate::reach::counts()[find(&s.studio.things[&to].key).unwrap().module().unwrap()].ins.iter().position(|n| *n == "MIDI").unwrap() as u8;
            assert!(s.act(Op::Plug { from: (1, from), to: (to, jack), color: 0 }, &mut sound));
        }
        (s, sound)
    }

    #[test]
    fn it_knows_what_is_plugged_in() {
        let (mut s, mut sound) = room();
        s.act(Op::At { id: 1, say: Say::Sit(0) }, &mut sound);
        let info = Info::of(&s, 1, false);
        assert_eq!((info.tracks[0].0.as_str(), info.tracks[2].0.as_str()), ("GLASS SYNTH", "NOTHING PLUGGED IN"));
        assert!(info.tracks[0].1.is_none() && info.tracks[1].1.as_ref().is_some_and(|k| k[0] == "KICK"));
        assert!(info.mine && info.knobs.iter().any(|k| k.1 == "BRIGHT"));
    }

    /// No button lies on another, whatever is open, and each does what it says it is.
    #[test]
    fn every_button_can_be_hit() {
        let (s, _) = room();
        let mut song = Song { rows: vec![Row { pattern: 0, times: 2, mutes: 0 }; 20], ..Song::default() };
        song.patterns[0].bars = 8;
        let info = Info { names: vec!["A".into(), "B".into()], here: true, mine: true, ..Info::of(&s, 1, false) };
        for v in [View::default(), View { lane: 1, row: 19, ..View::default() }, View { list: Some(0), ..View::default() }] {
            let all = buttons(&song, &v, &info);
            for b in all.iter() {
                assert!(b.at.min.x >= 0.0 && b.at.max.x <= WIDE && b.at.max.y <= HIGH, "{:?}", b.hit);
                if v.list.is_none() || b.at.min.x > LEFT || b.at.min.y > GRID.max.y || b.at.max.y < TOP {
                    let mid = if let Hit::Track(_) = b.hit { b.at.min + 9.0 } else { b.at.center() };
                    assert_eq!(hit(&song, &v, &info, mid), Some(b.hit.clone()));
                }
                for o in all.iter().filter(|o| o.hit != b.hit && !matches!((&o.hit, &b.hit), (Hit::Track(_), _) | (_, Hit::Track(_)))) {
                    assert!(o.at.intersect(b.at).is_empty(), "{:?} lies on {:?}", o.hit, b.hit);
                }
            }
            let mut c = Canvas::new(WIDE as usize, HIGH as usize, Vec3::ZERO);
            paint(&mut c, &song, &v, &info);
            paint_now(&mut c, &song, &v, &info, 3.3, 0.0);
        }
        let v = View::default();
        assert_eq!(hit(&song, &v, &info, GRID.min + 1.0), Some(Hit::Note(1, v.low + 23)));
        assert_eq!(hit(&song, &v, &info, Vec2::new(GRID.min.x + 1.0, GRID.max.y - 1.0)), Some(Hit::Note(1, v.low)));
    }

    #[test]
    fn a_song_is_heard_and_taken_back() {
        let (mut s, mut sound) = room();
        s.act(Op::At { id: 1, say: Say::Sit(0) }, &mut sound);
        let notes = make_up(&Song::default(), 5, None, 16, 48);
        assert!(notes.len() > 3 && notes.iter().all(|n| Song::default().in_scale(n.note)));
        let part = Part { notes, lanes: vec![] };
        let was = s.studio.clone();
        assert!(s.act_kept(vec![Op::At { id: 1, say: Say::Song(Edit::Part { pattern: 0, track: 0, part: part.clone() }) }], &mut sound));
        assert!(s.act_kept(vec![Op::At { id: 1, say: Say::Song(Edit::Pattern { to: 0, pattern: Box::new(double(&s.studio.things[&1].shared.as_ref().unwrap().song().unwrap().0.patterns[0])) }) }], &mut sound));
        let song = s.studio.things[&1].shared.as_ref().unwrap().song().unwrap().0.clone();
        assert_eq!((song.patterns[0].bars, song.patterns[0].parts[0].notes.len()), (2, part.notes.len() * 2));
        s.step_back(false, &mut sound);
        s.step_back(false, &mut sound);
        let song = |s: &Studio| { let What::Song(song, _) = s.things[&1].shared.as_ref().unwrap().what.clone() else { panic!() }; song };
        assert_eq!(song(&s.studio), song(&was));
        // Somebody without the mouse changes nothing.
        assert!(!s.studio.allows(3, &Op::At { id: 1, say: Say::Song(Edit::Mute { track: 0, on: true }) }));
        assert!(!s.studio.allows(3, &Op::At { id: 1, say: Say::Sit(2) }));
    }
}
