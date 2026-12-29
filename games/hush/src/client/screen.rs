//! Words and marks over the world, and every page: drawn on the one sheet of pixels.

use super::{
    Play,
    eye::{Eye, on_sheet},
    icons,
    options::{Do, Options, Set},
    scene::v3,
};
use crate::{
    data::{arms::Element, foes::{Able, Omen}, gear::Use, lords, regions::REGIONS, skills::Branch},
    sim::{
        Fx, Game,
        foe::{Act, State},
        map::{Floor, Prop, Tile},
        menu::{Dial, Icon, Row, Shape, Tone, View},
        party::LIFT,
    },
};
use bevy::prelude::*;
use oz_engine::present::Picture;
use oz_input::hands::Devices;
use oz_engine::canvas::*;

#[derive(Resource, Default)]
pub struct Sheet {
    c: Canvas,
    /// A page lies over nearly all of the world.
    pub covers: bool,
    /// Seconds since a blow of one's own found something, and whether it was a great one.
    found: (f32, bool),
    pub size: i32,
    /// What can be pointed at: where, and which it is.
    pub spots: Vec<([i32; 4], usize)>,
    pub tabs: Vec<([i32; 4], usize)>,
    /// Where one's own figure is to stand, if this page has room for it.
    pub figure: Option<super::portrait::Figure>,
    /// Who that would be.
    own: Option<super::beings::Outfit>,
    numbers: Vec<Number>,
    notes: Vec<(String, f32)>,
    banner: Option<(String, String, f32)>,
    /// What was shouted with an art, and how long ago.
    cry: Option<(String, f32)>,
    life: f32,
    from: usize,
    lord: f32,
    map_at: Vec2,
    pings: Vec<Pointed>,
    /// How much life each foe near here had a moment ago: what a blow took is seen to go.
    was: std::collections::HashMap<u32, f32>,
    /// Where one was hurt from: which way, facing which way, and how long since.
    hurts: Vec<(f32, f32, f32)>,
}

impl Sheet {
    /// Whether the large words of the moment are there, so that nothing else is to be.
    fn under_words(&self, x: i32, y: i32) -> bool {
        self.banner.is_some() && (x - self.c.w / 2).abs() < 130 && (y - self.c.h / 5).abs() < 44
    }
}

/// Somebody has pointed at something.
struct Pointed {
    who: u8,
    at: Vec2,
    high: f32,
    word: String,
    age: f32,
}

/// For how long it is shown.
const POINTED: f32 = 7.0;

struct Number {
    at: Vec3,
    text: String,
    ink: Ink,
    great: bool,
    age: f32,
    side: f32,
}


fn tone(t: Tone) -> Ink {
    match t {
        Tone::Plain => PALE,
        Tone::Dim => DIM,
        Tone::Good => GREEN,
        Tone::Bad => RED,
        Tone::Gold => AMBER,
        Tone::Rare(r) => icons::of_rarity(r),
        Tone::Touch(e) => icons::of_element(e),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw(time: Res<Time>, play: Res<Play>, o: Res<Options>, d: Res<Devices>, eye: Res<Eye>, mut sheet: ResMut<Sheet>, windows: Query<&Window>, mut picture: ResMut<Picture>) {
    let Ok(window) = windows.single() else { return };
    let (w, h) = (window.physical_width().max(16) as i32, window.physical_height().max(16) as i32);
    let size = ((h as f32 / [450.0, 360.0, 300.0, 240.0][o.n(Set::Words) as usize]).round() as i32).min(w / NARROWEST).max(1);
    let s = &mut *sheet;
    s.size = size;
    s.c.fit(w / size, h / size);
    s.spots.clear();
    s.tabs.clear();
    s.figure = None;
    s.covers = false;
    s.found.0 += time.delta_secs();
    s.own = play.game.as_ref().map(|g| super::beings::Outfit::of(&g.save, g.me)).or_else(|| play.front.figure().as_ref().map(super::portrait::of));
    let dt = time.delta_secs();
    hear(s, &play, dt);
    let now = time.elapsed_secs();
    if let Some(game) = &play.game {
        // While a guardian shows itself there is nothing else to look at.
        let shown = matches!(game.lord_shows(), Some((_, Act::Entrance, ..)));
        if !shown && !game.paused() && !play.panel.open {
            marks(s, game, &eye, &o, now);
            hud(s, game, &o, &d, now, dt);
            if let Some(l) = play.lessons.shown().filter(|_| game.dying.is_none()) {
                lesson(s, l, &o, &d);
            }
        }
        if let Some(game) = &play.game {
            card(s, game);
        }
        said(s, play.game.as_ref().map_or(0, |g| g.others.len() as i32), play.panel.open || game.view().is_some_and(|v| !matches!(v.shape, Shape::Speech)));
        if let Some(t) = game.dying {
            let (cw, ch) = (s.c.w, s.c.h);
            s.c.rect(0, 0, cw, ch, fade(BLACK, (t - 0.8) / 1.4));
        }
        if play.panel.open {
            page(s, &play.panel.view(&o, &d), &d, Some(game), now, false);
        } else if let Some(v) = game.view() {
            if let Some(f) = v.whose.and_then(|id| game.others.iter().find(|f| f.id == id)) {
                s.own = Some(super::beings::Outfit::of(&f.save, f.id));
            }
            page(s, &named(v, &o, &d), &d, Some(game), now, false);
        }
    } else if play.panel.open {
        page(s, &play.panel.view(&o, &d), &d, None, now, false);
    } else {
        page(s, &named(play.front.view(), &o, &d), &d, None, now, play.front.page == crate::sim::menu::FrontPage::Title);
    }
    if play.black > 0.0 {
        let (cw, ch) = (s.c.w, s.c.h);
        s.c.rect(0, 0, cw, ch, fade(BLACK, play.black));
    }
    picture.sheet_each = size.max(1) as u32;
    picture.lay(s.c.w.max(1) as u32, &s.c.data);
}

/// The page, with the buttons called what they are.
fn named(mut v: View, o: &Options, d: &Devices) -> View {
    for (text, _) in v.detail.iter_mut().filter(|(t, _)| t.contains('{')) {
        *text = super::options::name_buttons(text, o, d);
    }
    v
}

/// One thing worth knowing, at the right, until it has been done.
fn lesson(s: &mut Sheet, (title, text, part, well): (&str, &str, f32, bool), o: &Options, d: &Devices) {
    let c = &mut s.c;
    let wide = (c.w / 3).clamp(150, 210);
    let lines = wrap(&super::options::name_buttons(text, o, d), wide - 20);
    let tall = 22 + lines.len() as i32 * LEAD;
    let (x, y) = (c.w - 10 - wide + ((1.0 - part) * 24.0) as i32, 110);
    let ink = if well { GREEN } else { AMBER };
    c.plate(x, y, wide, tall, fade(DEEP, 0.92 * part), fade(LINE, part));
    c.rect(x, y, 2, tall, fade(ink, part));
    c.text(x + 10, y + 6, 1, fade(ink, part), if well { "GOOD" } else { title });
    for (i, line) in lines.iter().enumerate() {
        c.text(x + 10, y + 19 + i as i32 * LEAD, 1, fade(if well { DIM } else { PALE }, part), line);
    }
}

/// Takes note of what the rules said happened.
fn hear(s: &mut Sheet, play: &Play, dt: f32) {
    for n in &mut s.numbers {
        n.age += dt;
    }
    s.numbers.retain(|n| n.age < 0.85);
    for n in &mut s.notes {
        n.1 += dt;
    }
    s.notes.retain(|n| n.1 < 4.6);
    if let Some(c) = &mut s.cry {
        c.1 += dt;
        if c.1 > CRY {
            s.cry = None;
        }
    }
    if let Some(b) = &mut s.banner {
        // Not now, if something is coming.
        b.2 += dt * if play.game.as_ref().is_some_and(|g| g.foes.iter().any(|f| f.awake() && f.at.distance(g.body.at) < 9.0)) { 2.5 } else { 1.0 };
        if b.2 > 4.2 {
            s.banner = None;
        }
    }
    s.pings.iter_mut().for_each(|p| p.age += dt);
    s.pings.retain(|p| p.age < POINTED);
    s.hurts.iter_mut().for_each(|h| h.2 += dt);
    s.hurts.retain(|h| h.2 < 1.1);
    if let Some(g) = &play.game {
        let ease = 1.0 - (-3.5 * dt).exp();
        let old = std::mem::take(&mut s.was);
        s.was = g.foes.iter().filter(|f| f.alive() && f.at.distance(g.body.at) < 16.0).map(|f| {
            let was = old.get(&f.id).copied().unwrap_or(f.life).max(f.life);
            (f.id, was + (f.life - was) * ease)
        }).collect();
    }
    for fx in &play.fx {
        match fx {
            Fx::Knock(way) => if let Some(g) = &play.game && way.length() > 0.01 {
                s.hurts.push(((-way.x).atan2(-way.y), g.body.yaw, 0.0));
                if s.hurts.len() > 6 {
                    s.hurts.remove(0);
                }
            },
            Fx::Ping { who, at, high, word } => {
                // Each has one finger to point with.
                s.pings.retain(|p| p.who != *who);
                s.pings.push(Pointed { who: *who, at: *at, high: *high, word: word.clone(), age: 0.0 });
            }
            Fx::Harm { at, high, amount, great, element, mine } => {
                if *mine {
                    s.found = (0.0, *great);
                }
                let side = if s.numbers.len().is_multiple_of(2) { 1.0 } else { -1.0 };
                s.numbers.push(Number { at: v3(*at, *high), text: format!("{:.0}", amount.max(1.0)), ink: if *great { AMBER } else { icons::of_element(*element) }, great: *great, age: 0.0, side });
            }
            Fx::Note(text) => {
                s.notes.retain(|n| n.0 != *text);
                s.notes.push((text.clone(), 0.0));
                if s.notes.len() > 5 {
                    s.notes.remove(0);
                }
            }
            Fx::Cry(words) => s.cry = Some((words.clone(), 0.0)),
            Fx::Banner(big, small) => s.banner = Some((big.clone(), small.clone(), 0.0)),
            Fx::Enter => {
                s.numbers.clear();
                s.pings.clear();
            }
            _ => {}
        }
    }
}

/// Marks over heads, and the numbers of what was done to them.
fn marks(s: &mut Sheet, game: &Game, eye: &Eye, o: &Options, now: f32) {
    let (w, h) = (s.c.w as f32, s.c.h as f32);
    let place = |at: Vec3| on_sheet(eye, w / h, eye.vertical(), at).map(|p| (p.x * w, p.y * h));
    for foe in &game.foes {
        if !foe.shows() || !foe.alive() || foe.at.distance(game.body.at) > 26.0 {
            continue;
        }
        let near = foe.at.distance(game.body.at) < 9.0;
        let head = v3(foe.at, foe.tall() + 0.22);
        let lord = foe.kind.is_lord();
        let locked = game.body.lock == Some(foe.id);
        let sees = game.floor.sees(game.body.at, foe.at);
        if let Some((omen, along, left)) = foe.omen().filter(|_| o.on(Set::Marks) && !foe.silent() && (sees || near)) {
            let Some((x, y)) = place(head) else {
                // It is behind: a mark at the edge says so.
                aside(s, game, foe.at, left, omen);
                continue;
            };
            if x < 4.0 || x > w - 4.0 {
                aside(s, game, foe.at, left, omen);
                continue;
            }
            let y = y.clamp(16.0, h - 40.0);
            omen_mark(&mut s.c, x, y - 6.0, omen, along, left);
        } else if let Some((x, y)) = place(head) {
            let (x, y) = (x as i32, y as i32);
            if matches!(foe.state, State::Reel { .. }) {
                // Stars going round.
                for i in 0..3 {
                    let a = now * 5.0 + i as f32 * 2.1;
                    s.c.rect(x + (a.cos() * 11.0) as i32 - 1, y - 6 + (a.sin() * 3.0) as i32 - 1, 3, 3, AMBER);
                }
            }
        }
        if !lord && sees && (foe.life < foe.max || locked || foe.great && foe.awake()) && foe.at.distance(game.body.at) < 15.0 && let Some((x, y)) = place(head) && !s.under_words(x as i32, y as i32) {
            let (x, y) = (x as i32, y as i32 + 2);
            let half = if foe.great { 24 } else { 14 };
            if foe.great {
                s.c.centred(x, y - 10, 1, AMBER, &foe.name());
            }
            let was = s.was.get(&foe.id).copied().unwrap_or(foe.life);
            s.c.bar(x - half, y, half * 2, 2, was / foe.max, PALE);
            s.c.rect(x - half, y, (((half * 2) as f32 * foe.life / foe.max).ceil() as i32).clamp(0, half * 2), 2, RED);
            if foe.sturdy() > 1.5 {
                s.c.rect(x - half, y + 3, ((half * 2) as f32 * foe.stance / foe.sturdy()) as i32, 1, AMBER);
            }
        }
        if locked && let Some((x, y)) = place(v3(foe.at, foe.tall() * 0.62)) {
            let (x, y) = (x as i32, y as i32);
            for (i, j) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                s.c.rect(x + i * 5 - i32::from(i < 0), y + j * 5, 2, 1, PALE);
                s.c.rect(x + i * 6, y + j * 4, 1, 1, PALE);
            }
            s.c.rect(x, y, 1, 1, PALE);
        }
    }
    // Friends: a name over each, further off the fainter; one who is down is seen through walls.
    for o in &game.others {
        let gap = o.body.at.distance(game.body.at);
        let down = o.down;
        let seen = game.floor.sees(game.body.at, o.body.at);
        if !seen && down.is_none() && gap < 12.0 {
            continue;
        }
        let Some((x, y)) = place(v3(o.body.at, if down.is_some() { 1.15 } else { 2.05 })).filter(|(x, _)| *x > 2.0 && *x < w - 2.0) else {
            if down.is_some() {
                let ink = if (now * 5.0).sin() > 0.0 { RED } else { PALE };
                beside(s, game, o.body.at, (s.c.h / 2, ink), &format!("DOWN  {gap:.0} M"));
            } else if gap > 5.0 {
                // Which way they went, without having to look for them.
                beside(s, game, o.body.at, (s.c.h / 2 + 14 + i32::from(o.id) * 12, fade(FRIEND, 0.8)), &format!("{}  {gap:.0} M", o.save.name));
            }
            continue;
        };
        let (x, y) = (x as i32, y.clamp(14.0, h - 60.0) as i32);
        if let Some(d) = down {
            if (now * 5.0).sin() > -0.5 {
                s.c.centred(x, y - 12, 1, RED, "DOWN");
            }
            s.c.centred(x, y - 2, 1, FRIEND, &format!("{}  {gap:.0} M", o.save.name));
            if d.lift > 0.02 {
                s.c.bar(x - 20, y + 9, 40, 3, d.lift / LIFT, GREEN);
            }
        } else {
            let k = (1.15 - gap / 40.0).clamp(0.35, 1.0);
            // Not through the large words, while there are any.
            if s.under_words(x, y) {
                continue;
            }
            s.c.centred(x, y - 8, 1, fade(FRIEND, k), &o.save.name);
            if gap < 18.0 && o.body.life < o.body.max_life * 0.995 {
                s.c.bar(x - 14, y + 2, 28, 2, o.body.life / o.body.max_life, RED);
            }
        }
    }
    // Where it came from, about the middle of the view.
    if o.on(Set::Marks) {
        for (way, yaw, age) in &s.hurts {
            let (a, k) = (way + crate::sim::map::turn(*yaw, game.body.yaw), (1.1 - age).min(1.0));
            let r = 44.0 + 10.0 * (1.0 - age * 6.0).max(0.0);
            for i in -14..=14 {
                let edge = 1.0 - (i as f32 / 15.0).abs();
                let t = a + i as f32 * 0.024;
                for d in 0..1 + (edge * 4.0) as i32 {
                    let r = r + d as f32;
                    s.c.dot((w / 2.0 + t.sin() * r) as i32, (h / 2.0 - t.cos() * r) as i32, fade(RED, k * 0.85));
                }
            }
        }
    }
    // What has been pointed at: a ring that closes on it, and its name.
    for p in std::mem::take(&mut s.pings) {
        let ink = fade(SEATS[usize::from(p.who) % 4], ((POINTED - p.age) * 1.2).min(1.0));
        let gap = p.at.distance(game.body.at);
        if let Some((x, y)) = place(v3(p.at, p.high)).filter(|(x, y)| *x > 4.0 && *x < w - 4.0 && *y > 4.0 && *y < h - 4.0) {
            let r = 6.0 + 26.0 * (1.0 - p.age * 3.0).max(0.0);
            s.c.ring(x, y, r + (now * 5.0).sin(), 1.4, ink);
            s.c.rect(x as i32 - 1, y as i32 - 1, 3, 3, ink);
            s.c.centred(x as i32, y as i32 - 22, 1, ink, &p.word);
            s.c.centred(x as i32, y as i32 + 11, 1, fade(PALE, 0.7), &format!("{gap:.0} M"));
        } else {
            beside(s, game, p.at, (s.c.h / 2 - 14 - i32::from(p.who) * 12, ink), &format!("{}  {gap:.0} M", p.word));
        }
        s.pings.push(p);
    }
    let numbers = std::mem::take(&mut s.numbers);
    for n in numbers.iter().filter(|_| o.on(Set::Numbers)) {
        if let Some((x, y)) = place(n.at) {
            let up = 1.0 - (1.0 - n.age / 0.85).powi(3);
            let size = if n.great { if n.age < 0.08 { 3 } else { 2 } } else { 1 };
            let ink = fade(n.ink, (0.85 - n.age) * 4.0);
            s.c.centred((x + n.side * up * 12.0) as i32, (y - 8.0 - up * 20.0) as i32, size, ink, &n.text);
        }
    }
    s.numbers = numbers;
    // The middle of the view.
    let (cx, cy) = (s.c.w / 2, s.c.h / 2);
    if game.body.lock.is_none() {
        s.c.rect(cx, cy, 1, 1, fade(PALE, 0.7));
    }
    // It answers when a blow of one's own has found something.
    let (age, great) = s.found;
    if age < FOUND {
        let k = age / FOUND;
        let (ink, out) = (fade(if great { AMBER } else { PALE }, 1.0 - k), 3 + (k * 3.0) as i32 + i32::from(great));
        for (x, y) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
            for i in 0..if great { 4 } else { 3 } {
                s.c.rect(cx + x * (out + i), cy + y * (out + i), 1, 1, ink);
            }
        }
    }
}

/// Each at the table has a colour: the one their scarf is.
/// Those on one's own side.
const FRIEND: Ink = [128, 220, 116, 255];
const SEATS: [Ink; 4] = [[216, 150, 70, 255], [104, 172, 196, 255], [154, 182, 96, 255], [206, 100, 98, 255]];

/// Someone who needs lifting, and is not in view: which way to turn.
fn beside(s: &mut Sheet, game: &Game, at: Vec2, (h, ink): (i32, Ink), words: &str) {
    let turn = game.bearing(at);
    let w = s.c.w;
    if turn > 0.0 {
        s.c.bold(6, h, 1, ink, &format!("< {words}"));
    } else {
        s.c.right(w - 6, h, 1, ink, &format!("{words} >"));
    }
}

/// The shape says how it comes; what closes on it says when.
fn omen_mark(c: &mut Canvas, x: f32, y: f32, omen: Omen, along: f32, left: f32) {
    let now = left < 0.17;
    let own = match omen {
        Omen::Ring => PALE,
        Omen::Diamond => RED,
        Omen::Triangle => AMBER,
        Omen::Dart => BLUE,
    };
    let ink = if now { [255, 255, 255, 255] } else { own };
    let inner = 5.0;
    let outer = inner + 13.0 * (1.0 - along).max(0.0);
    let (xi, yi) = (x as i32, y as i32);
    match omen {
        Omen::Ring => {
            c.ring(x, y, inner + 1.0, 4.0, fade(BLACK, 0.7));
            c.ring(x, y, inner, 1.8, ink);
            c.ring(x, y, outer, 1.2, fade(ink, 0.8));
        }
        _ => {
            let shape = |r: f32| -> Vec<(i32, i32)> {
                match omen {
                    Omen::Diamond => vec![(0.0, -r), (r, 0.0), (0.0, r), (-r, 0.0)],
                    Omen::Triangle => vec![(0.0, -r), (r, r * 0.8), (-r, r * 0.8)],
                    _ => vec![(r, 0.0), (-r * 0.8, -r * 0.7), (-r * 0.3, 0.0), (-r * 0.8, r * 0.7)],
                }.into_iter().map(|(a, b)| (xi + a as i32, yi + b as i32)).collect()
            };
            let mut path = |r: f32, ink: Ink| {
                let p = shape(r);
                for i in 0..p.len() {
                    c.line(p[i], p[(i + 1) % p.len()], ink);
                }
            };
            path(inner + 3.0, fade(BLACK, 0.7));
            path(inner, fade(BLACK, 0.7));
            path(inner + 2.0, ink);
            path(inner + 1.0, ink);
            path(outer + 3.0, fade(ink, 0.8));
        }
    }
    if now {
        c.disc(xi, yi, 3, ink);
    }
}

fn aside(s: &mut Sheet, game: &Game, at: Vec2, left: f32, omen: Omen) {
    let turn = game.bearing(at);
    let (cx, cy) = (s.c.w as f32 / 2.0, s.c.h as f32 / 2.0);
    let way = Vec2::new(-turn.sin(), -turn.cos());
    let p = Vec2::new(cx, cy) + way * Vec2::new(cx * 0.62, cy * 0.62);
    let ink = if left < 0.17 { [255, 255, 255, 255] } else if omen == Omen::Ring { PALE } else { RED };
    let side = way.perp();
    for i in 0..8 {
        let k = i as f32;
        let (a, b) = (p - way * k + side * k * 0.8, p - way * k - side * k * 0.8);
        s.c.line((a.x as i32, a.y as i32), (b.x as i32, b.y as i32), ink);
    }
}

/// Seconds the words of an art stand there.
const CRY: f32 = 1.3;

fn hud(s: &mut Sheet, game: &Game, o: &Options, d: &Devices, now: f32, dt: f32) {
    let (w, h) = (s.c.w, s.c.h);
    let b = &game.body;
    let c = &mut s.c;
    let label = |a: Do| o.binds.prompt(d, a).replace("MOUSE1", "LMB").replace("MOUSE2", "RMB").replace("MOUSE3", "MMB");
    // Life, spirit, breath: longer when there is more of it.
    s.life += (b.life - s.life) * (1.0 - (-3.0 * dt).exp());
    let (x, y) = (12, h - 38);
    let wide = (70.0 + b.max_life * 0.32).min(190.0) as i32;
    c.bar(x, y, wide, 7, s.life.max(b.life) / b.max_life, [120, 40, 40, 255]);
    let full = (wide as f32 * (b.life / b.max_life).clamp(0.0, 1.0)) as i32;
    c.rect(x, y, full, 7, RED);
    c.rect(x, y, full, 1, [204, 74, 62, 255]);
    if b.ward > 0.0 {
        c.frame(x - 2, y - 2, wide + 4, 11, BLUE);
    }
    c.bold(x + 3, y, 1, PALE, &format!("{:.0}", b.life.max(0.0).ceil()));
    let blue = (56.0 + b.max_spirit * 0.5).min(150.0) as i32;
    c.bar(x, y + 11, blue, 4, b.spirit / b.max_spirit, BLUE);
    let tired = b.breath <= 0.0 || b.winded;
    c.bar(x, y + 19, (56.0 + b.max_breath * 0.35).min(130.0) as i32, 3, (b.breath / b.max_breath).max(0.0), if tired && (now * 8.0).sin() > 0.0 { RED } else { PALE });
    // The lamp: how much oil there is.
    let oil = game.save.oil;
    let on = game.save.lamp && oil > 0.0;
    c.rect(x, y + 26, 5, 6, if on { AMBER } else { LINE });
    c.rect(x + 1, y + 25, 3, 1, DIM);
    c.bar(x + 9, y + 28, 40, 2, oil, if oil < 0.2 { RED } else if on { AMBER } else { DIM });
    // Level, and how near the next is.
    c.bold(x, y - 13, 1, AMBER, &format!("{}", game.save.level));
    let k = game.save.lesson as f32 / game.save.needed().max(1) as f32;
    c.bar(x + 16, y - 9, 40, 1, k, AMBER);
    if game.save.points > 0 {
        c.bold(x + 62, y - 13, 1, if (now * 3.0).sin() > 0.0 { AMBER } else { PALE }, &format!("{} TO LEARN  {}", game.save.points, label(Do::Pack)));
    }

    // What is in hand, ready to be said, ready to be used.
    let does = game.save.arm().map_or(Element::None, crate::data::gear::Thing::element);
    let slot = |c: &mut Canvas, x: i32, y: i32, icon: Option<Icon>, name: &str, small: &str, off: bool| {
        c.plate(x, y, 30, 30, SHADE, LINE);
        if let Some(icon) = icon {
            icons::draw_as(c, x + 3, y + 3, 2, icon, if matches!(icon, Icon::Arm(_)) { does } else { Element::None });
            if off {
                c.rect(x + 1, y + 1, 28, 28, fade(BLACK, 0.6));
            }
        }
        c.bold(x + 15 - width(name) / 2, y - 9, 1, DIM, name);
        c.bold(x + 28 - width(small), y + 21, 1, PALE, small);
    };
    let (rx, ry) = (w - 42, h - 42);
    slot(c, rx, ry, Some(Icon::Arm(game.weapon())), &label(Do::Light), "", false);
    let spell = game.save.ready_spell();
    let cost = spell.map(|s| game.spell_cost(s));
    slot(c, rx - 36, ry, spell.map(Icon::Spell), &label(Do::Cast), &cost.map_or(String::new(), |c| format!("{c:.0}")), cost.is_some_and(|c| c > b.spirit));
    let u = Use::ALL[usize::from(game.save.ready_use) % Use::ALL.len()];
    slot(c, rx - 72, ry, Some(Icon::Use(u)), &label(Do::Item), &game.save.count(u).to_string(), game.save.count(u) == 0);
    let other = game.save.hands[usize::from(game.save.hand ^ 1) % 2].and_then(|id| game.save.thing(id));
    if let Some(crate::data::gear::What::Arm(o)) = other.map(|t| t.what) {
        // It is lit while it would come round with a blow of its own, and dark until it can again.
        let y = ry - 28;
        c.plate(rx + 12, y, 18, 16, SHADE, if b.flow > 0.0 { AMBER } else { LINE });
        icons::draw(c, rx + 15, y + 2, 1, Icon::Arm(o));
        if b.flow > 0.0 {
            c.rect(rx + 10, y + 1, 1, (14.0 * b.flow / crate::sim::hero::FLOW) as i32, AMBER);
        } else if b.flow_wait > 0.0 {
            c.rect(rx + 13, y + 1, 16, (14.0 * b.flow_wait / crate::sim::hero::FLOW_WAIT) as i32, fade(BLACK, 0.6));
        }
    }
    if let Some(o) = game.save.other() {
        c.plate(rx - 8, ry - 28, 18, 16, SHADE, LINE);
        icons::draw(c, rx - 5, ry - 26, 1, crate::sim::menu::icon_of(o));
    }

    if o.on(Set::Compass) {
        small_map(s, game, now);
    }
    let c = &mut s.c;
    let gold = format!("{} GOLD", game.save.gold);
    c.bold(w - 12 - width(&gold), 84, 1, AMBER, &gold);
    if game.keys > 0 {
        let keys = format!("{} KEY{}", game.keys, if game.keys > 1 { "S" } else { "" });
        c.bold(w - 12 - width(&keys), 95, 1, PALE, &keys);
    }
    // What the story wants.
    // Not over the name of what is trying to kill one.
    if let Some(ask) = game.follows().filter(|_| game.lord.is_none()) {
        let y = c.h;
        let mut at = 12;
        for line in wrap(&ask, 190) {
            c.bold(12, at, 1, PALE, &line);
            at += LEAD;
        }
        let _ = y;
        if let Some(to) = game.beacon() {
            let far = to.distance(b.at);
            let turn = game.bearing(to);
            let way = if turn.abs() < 0.35 { "AHEAD" } else if turn.abs() > 2.6 { "BEHIND" } else if turn > 0.0 { "TO THE LEFT" } else { "TO THE RIGHT" };
            c.bold(12, at, 1, AMBER, &format!("{far:.0} M, {way}"));
        }
    }
    // What can be done here.
    if let Some((_, words)) = game.prompt().filter(|(_, w)| !w.is_empty()) {
        let key = label(Do::Act);
        let long = width(&key) + width(&words) + 14;
        let (x, y) = (w / 2 - long / 2, h * 4 / 5);
        c.plate(x - 5, y - 4, width(&key) + 8, 15, SHADE, AMBER);
        c.text(x - 1, y, 1, AMBER, &key);
        c.bold(x + width(&key) + 10, y, 1, PALE, &words);
    }
    else if let Some(name) = game.hurt_near().map(|id| game.name_of(id).to_string()) {
        let key = label(Do::Act);
        let words = format!("GIVE {name} A TONIC");
        let long = width(&key) + width(&words) + 14;
        let (x, y) = (w / 2 - long / 2, h * 4 / 5);
        c.plate(x - 5, y - 4, width(&key) + 8, 15, SHADE, AMBER);
        c.text(x - 1, y, 1, AMBER, &key);
        c.bold(x + width(&key) + 10, y, 1, FRIEND, &words);
    }
    // Who else is here, and how they are.
    let mut at = y - 27;
    for o in game.others.iter().rev() {
        let ink = SEATS[usize::from(o.id) % 4];
        c.rect(x, at + 1, 3, 9, ink);
        c.bold(x + 7, at, 1, if o.down.is_some() { RED } else { FRIEND }, &o.save.name);
        let long = 60;
        if o.down.is_some() {
            c.bold(x + 7 + width(&o.save.name) + 6, at, 1, RED, "DOWN");
        }
        else {
            let far = o.body.at.distance(b.at);
            let hurt = o.body.life < o.body.max_life * 0.3 && (now * 6.0).sin() > 0.0;
            let words = if game.hushed.contains(&o.id) || game.hushed.contains(&0) { "LOST?".to_string() } else if hurt { "HURT".to_string() } else if far > 14.0 { format!("L{}  {far:.0} M", o.save.level) } else { format!("L{}", o.save.level) };
            c.bold(x + 7 + width(&o.save.name) + 6, at, 1, if hurt { RED } else { DIM }, &words);
        }
        c.bar(x + 7, at + 9, long, 2, o.body.life / o.body.max_life.max(1.0), if o.body.life < o.body.max_life * 0.3 { RED } else { ink });
        at -= 17;
    }
    if let Some(d) = game.down {
        c.centred(w / 2, h * 3 / 5, 2, RED, "DOWN");
        c.centred(w / 2, h * 3 / 5 + 22, 1, PALE, if d.lift > 0.02 { "SOMEBODY HAS YOU" } else { "SOMEBODY HAS TO COME AND GET YOU" });
        c.bar(w / 2 - 40, h * 3 / 5 + 36, 80, 3, d.lift / LIFT, GREEN);
    } else if let Some((id, d)) = game.fallen_near() {
        let name = game.others.iter().find(|o| o.id == id).map_or("", |o| &o.save.name);
        let words = format!("HOLD {} TO GET {name} UP", label(Do::Act));
        c.centred(w / 2, h * 3 / 5, 1, AMBER, &words);
        c.bar(w / 2 - 40, h * 3 / 5 + 13, 80, 3, d.lift / LIFT, GREEN);
    }
    // The art: how much of it there is, round what it is asked for with.
    let art = game.art();
    let ink = icons::of_element(art.element);
    let (ax, ay) = (rx - 108, ry + 9);
    let full = b.art >= 1.0;
    c.plate(ax - 14, ay, 44, 12, SHADE, if full { mix(ink, PALE, 0.3 + 0.3 * (now * 5.0).sin()) } else { LINE });
    c.rect(ax - 12, ay + 2, (40.0 * b.art.clamp(0.0, 1.0)) as i32, 8, if full { ink } else { mix(ink, BLACK, 0.5) });
    if full {
        let name = if d.is_pad() && o.binds.get(Do::Art, oz_input::hands::map::Slot::Pad).is_none() { format!("{} + {}", label(Do::Block), label(Do::Heavy)) } else { label(Do::Art) };
        c.bold(ax + 8 - width(&name) / 2, ay - 9, 1, AMBER, &name);
        c.bold(ax + 8 - width("ART") / 2, ay + 2, 1, BLACK, "ART");
    } else {
        c.bold(ax + 8 - width("ART") / 2, ay + 2, 1, DIM, "ART");
    }
    if let Some((words, age)) = &s.cry {
        let k = (age * 9.0).min(1.0) * ((CRY - age) * 3.0).clamp(0.0, 1.0);
        c.centred(w / 2, h / 2 - 64 - ((1.0 - (age * 9.0).min(1.0)) * 14.0) as i32, 3, fade(mix(ink, PALE, 0.45), k), words);
    }
    if b.answer > 0.0 {
        c.centred(w / 2, h / 2 + 26, 1, fade(AMBER, b.answer * 2.0), "NOW");
    }
    // Whoever's hall this is.
    let lord = game.lord.and_then(|id| game.foes.iter().find(|f| f.id == id));
    if let Some(f) = lord.filter(|f| !matches!(f.state, State::Show { act: Act::Entrance, .. })) {
        s.lord = if s.lord <= 0.0 || s.lord < f.life { f.life } else { s.lord + (f.life - s.lord) * (1.0 - (-2.5 * dt).exp()) };
        let long = (w * 5 / 9).min(380);
        let (x, y) = (w / 2 - long / 2, 26);
        c.centred(w / 2, y - 13, 1, PALE, f.kind.facts().name);
        c.bar(x, y, long, 6, s.lord / f.max, [120, 40, 40, 255]);
        let full = (long as f32 * f.life / f.max) as i32;
        c.rect(x, y, full, 6, RED);
        c.rect(x, y, full, 1, [204, 74, 62, 255]);
        c.bar(x + long / 4, y + 9, long / 2, 2, f.stance / f.sturdy().max(0.1), AMBER);
        if f.kind.can(Able::Silent) {
            c.centred(w / 2, y + 14, 1, DIM, "IT MAKES NO SIGN");
        }
    } else {
        s.lord = 0.0;
    }
}

/// A guardian's name, large, between two bars of dark, for as long as it takes to say.
fn card(s: &mut Sheet, game: &Game) {
    let Some((f, Act::Entrance, t, long)) = game.lord_shows() else { return };
    let Some(e) = lords::entrance(f.kind) else { return };
    let part = |from: f32, over: f32| ((t - from) / over).clamp(0.0, 1.0);
    let ease = |k: f32| k * k * (3.0 - 2.0 * k);
    let away = 1.0 - ease(((t - long + 0.35) / 0.35).clamp(0.0, 1.0));
    let (w, h) = (s.c.w, s.c.h);
    let bar = (h as f32 * 0.11 * ease(part(0.0, 0.5)) * away) as i32;
    s.c.rect(0, 0, w, bar, [0, 0, 0, 255]);
    s.c.rect(0, h - bar, w, bar, [0, 0, 0, 255]);
    let name = f.kind.facts().name;
    let size = (1..=4).rev().find(|n| width(name) * n < w - 60).unwrap_or(1);
    let (a, y) = (ease(part(long * 0.24, 0.6)) * away, h * 2 / 3);
    s.c.centred(w / 2 + 1, y + 1, size, fade([0, 0, 0, 255], a * 0.8), name);
    s.c.centred(w / 2, y, size, fade(PALE, a), name);
    let half = ((width(name) * size / 2 + 26) as f32 * ease(part(long * 0.24, 0.9))) as i32;
    let under = y + 8 * size + 5;
    s.c.rect(w / 2 - half, under, half * 2, 1, fade(RED, a));
    s.c.centred(w / 2, under + 6, 1, fade(AMBER, ease(part(long * 0.36, 0.5)) * away), e.title);
    if long > lords::MET {
        let a = ease(part(long * 0.06, 0.5)) * (1.0 - ease(part(long * 0.62, 0.4)));
        for (i, line) in wrap(e.says, 330).iter().enumerate() {
            s.c.centred(w / 2, h / 5 + i as i32 * LEAD, 1, fade(mix(DIM, PALE, 0.6), a), line);
        }
    }
}

/// Lines at the side, and large words in the middle.
fn said(s: &mut Sheet, others: i32, page: bool) {
    let h = s.c.h;
    let mut y = h - 66 - others * 17;
    for (text, age) in s.notes.iter().rev() {
        let ink = fade(PALE, ((4.6 - age) * 1.5).min(age * 8.0));
        for line in wrap(text, 230).iter().rev() {
            y -= LEAD;
            s.c.bold(12, y, 1, ink, line);
        }
    }
    if let Some((big, small, age)) = s.banner.as_ref().filter(|_| !page) {
        let a = (age * 2.5).min(1.0) * ((4.2 - age) * 1.6).min(1.0);
        let (x, y) = (s.c.w / 2, s.c.h / 5);
        if !big.is_empty() {
            let size = if width(big) * 2 < s.c.w - 240 { 2 } else { 1 };
            s.c.centred(x, y - 12, size, fade(PALE, a), big);
            let half = (width(big) * size / 2 + 12) as f32 * (age * 1.6).min(1.0);
            s.c.rect(x - half as i32, y + 14, half as i32 * 2, 1, fade(AMBER, a));
        }
        for (i, line) in wrap(small, 330).iter().enumerate() {
            s.c.bold(x - width(line) / 2, y + 20 + i as i32 * LEAD, 1, fade(if big.is_empty() { AMBER } else { mix(DIM, PALE, 0.4) }, a), line);
        }
    }
}

fn tile_ink(floor: &Floor, c: IVec2) -> Option<Ink> {
    Some(match floor.tile(c) {
        Tile::Rock | Tile::Hidden => return None,
        Tile::Floor => [74, 70, 80, 255],
        Tile::Path => [96, 88, 86, 255],
        Tile::Open => [120, 92, 66, 255],
        Tile::Water => [48, 78, 92, 255],
        Tile::Deep => [22, 30, 42, 255],
        Tile::Pillar | Tile::Fence => [44, 42, 50, 255],
        Tile::Tree => [46, 62, 48, 255],
        Tile::House => [58, 50, 50, 255],
        Tile::Door => [170, 118, 70, 255],
        Tile::Locked => AMBER,
        Tile::Gate => [150, 154, 166, 255],
    })
}

/// Props worth a mark on a map.
fn prop_ink(p: Prop, used: bool) -> Option<(Ink, char)> {
    Some(match p {
        Prop::Chest { .. } if !used => (AMBER, 'C'),
        Prop::Lever if !used => (GREEN, 'L'),
        Prop::Casket(_) if !used => (VIOLET, 'C'),
        Prop::Chime(_) => (AMBER, 'b'),
        Prop::Taper => (if used { AMBER } else { DIM }, 'i'),
        Prop::Bell(_) | Prop::Heartbell => (AMBER, 'B'),
        Prop::Spring if !used => (BLUE, 'S'),
        Prop::Tablet(..) => (DIM, 'T'),
        Prop::Down | Prop::Well | Prop::Hatch => (PALE, '>'),
        Prop::Aside(_) => (VIOLET, '>'),
        Prop::Up => (PALE, '<'),
        Prop::Event(_) if !used => (VIOLET, '?'),
        Prop::Key if !used => (AMBER, 'K'),
        Prop::Quest(_) if !used => (GREEN, '!'),
        Prop::Person(_) => (GREEN, '@'),
        Prop::Portal => (BLUE, 'O'),
        Prop::Left(_) if !used => (AMBER, '*'),
        _ => return None,
    })
}

fn small_map(s: &mut Sheet, game: &Game, now: f32) {
    let c = &mut s.c;
    let (r, cell) = (34, 3);
    let (cx, cy) = (c.w - 12 - r, 12 + r);
    c.disc(cx, cy, r + 1, SHADE);
    let here = game.body.at / crate::sim::map::CELL;
    let inside = |x: i32, y: i32| (x - cx).pow(2) + (y - cy).pow(2) < r * r;
    for y in -13..=13 {
        for x in -13..=13 {
            let at = here.floor().as_ivec2() + IVec2::new(x, y);
            let Some(i) = game.floor.index(at) else { continue };
            if !game.seen.get(i).copied().unwrap_or(false) {
                continue;
            }
            let Some(ink) = tile_ink(&game.floor, at) else { continue };
            let p = (at.as_vec2() - here) * cell as f32;
            for j in 0..cell {
                for i in 0..cell {
                    let (px, py) = (cx + p.x.floor() as i32 + i, cy + p.y.floor() as i32 + j);
                    if inside(px, py) {
                        c.dot(px, py, ink);
                    }
                }
            }
        }
    }
    let dot = |c: &mut Canvas, at: Vec2, ink: Ink, size: i32, edge: bool| {
        let mut p = (at / crate::sim::map::CELL - here) * cell as f32;
        if edge {
            p = p.clamp_length_max(r as f32 - 2.0);
        }
        let (x, y) = (cx + p.x.round() as i32, cy + p.y.round() as i32);
        if inside(x, y) {
            c.rect(x - size / 2, y - size / 2, size, size, ink);
        }
    };
    for p in &game.floor.props {
        let seen = game.floor.index(Floor::cell(p.at)).is_some_and(|i| game.seen.get(i).copied().unwrap_or(false));
        if seen && let Some((ink, _)) = prop_ink(p.prop, p.used) {
            dot(c, p.at, ink, 2, false);
        }
    }
    for f in &game.foes {
        if f.awake() && f.shows() && f.at.distance(game.body.at) < 20.0 {
            dot(c, f.at, RED, 2, false);
        }
    }
    if let Some(to) = game.beacon() && (now * 3.0).sin() > -0.4 {
        dot(c, to, AMBER, 3, true);
    }
    for o in &game.others {
        dot(c, o.body.at, if o.down.is_some() && (now * 5.0).sin() > 0.0 { RED } else { SEATS[usize::from(o.id) % 4] }, 3, true);
    }
    for p in s.pings.iter().filter(|p| (p.age * 6.0).sin() > -0.3) {
        dot(c, p.at, SEATS[usize::from(p.who) % 4], 3, true);
    }
    // Which way one looks.
    let way = game.body.ahead();
    for i in 0..5 {
        c.rect(cx + (way.x * i as f32) as i32, cy + (way.y * i as f32) as i32, 1, 1, PALE);
    }
    c.rect(cx - 1, cy - 1, 3, 3, PALE);
    c.ring(cx as f32, cy as f32, r as f32 + 0.5, 1.2, LINE);
    c.bold(cx - 2, cy - r - 4, 1, DIM, "N");
}

// ---- pages -------------------------------------------------------------------------------

/// Sheet pixels across, at the least: larger letters than that leave no room for words.
const NARROWEST: i32 = 380;
/// A sheet narrower than this has one column, with this much of it kept for what is said of a row.
const SIDE_BY_SIDE: i32 = 560;
const UNDER: i32 = 64;
/// Seconds the middle of the view shows that a blow found something.
const FOUND: f32 = 0.16;

fn page(s: &mut Sheet, v: &View, d: &Devices, game: Option<&Game>, now: f32, title: bool) {
    let (w, h) = (s.c.w, s.c.h);
    if title {
        return title_page(s, v, d, now);
    }
    match v.shape {
        Shape::Speech => speech(s, v),
        Shape::Tree => {
            s.c.rect(0, 0, w, h, fade(BLACK, 0.90));
            s.covers = true;
            head(s, v);
            tree(s, v, now);
        }
        Shape::Map => {
            s.c.rect(0, 0, w, h, fade(BLACK, 0.88));
            s.covers = true;
            head(s, v);
            if let Some(game) = game {
                big_map(s, game, now);
            }
        }
        Shape::Grid(n) => {
            s.c.rect(0, 0, w, h, fade(BLACK, 0.92));
            s.covers = true;
            head(s, v);
            grid(s, v, n);
        }
        Shape::Mirror => {
            s.c.rect(0, 0, w, h, fade(BLACK, 0.93));
            s.covers = true;
            head(s, v);
            mirror(s, v);
        }
        Shape::List => {
            s.c.rect(0, 0, w, h, fade(BLACK, if game.is_none() { 0.62 } else { 0.90 }));
            s.covers = game.is_some();
            head(s, v);
            list(s, v);
        }
    }
    // What the buttons do, under it all.
    let hint = d.family_hint(&v.hint);
    s.c.centred(w / 2, h - 14, 1, DIM, &hint);
}

trait Hint {
    fn family_hint(&self, text: &str) -> String;
}
impl Hint for Devices {
    fn family_hint(&self, text: &str) -> String {
        if self.is_pad() {
            return self.family.hint(text);
        }
        text.replace("(LB)(RB)", "Q E").replace("(A)", "ENTER").replace("(B)", "ESC").replace("(X)", "X").replace("(Y)", "Z")
    }
}

/// The name of the page, or the row of tabs.
fn head(s: &mut Sheet, v: &View) {
    let w = s.c.w;
    if v.tabs.is_empty() {
        let size = if width(&v.title) * 2 < w - 40 { 2 } else { 1 };
        s.c.text(26, 20, size, AMBER, &v.title);
        s.c.right(w - 26, 26, 1, DIM, &v.text);
        s.c.rect(26, 38, w - 52, 1, LINE);
        return;
    }
    // As far apart as there is room for; if there is not enough even so, the one that is open
    // is kept in view, and the ends say that there are more.
    let words: i32 = v.tabs.iter().map(|t| width(t)).sum();
    let gap = ((w - 44 - words) / (v.tabs.len() as i32 - 1).max(1)).clamp(8, 15);
    let all = words + gap * (v.tabs.len() as i32 - 1);
    let (left, room) = (22, w - 44);
    let mut x = w / 2 - all / 2;
    if all > room {
        let before: i32 = v.tabs.iter().take(v.tab).map(|t| width(t) + gap).sum();
        let middle = before + v.tabs.get(v.tab).map_or(0, |t| width(t)) / 2;
        x = left - (middle - room / 2).clamp(0, all - room);
        if x < left {
            s.c.text(8, 14, 1, AMBER, "<");
        }
        if x + all > left + room {
            s.c.text(w - 14, 14, 1, AMBER, ">");
        }
    }
    for (i, t) in v.tabs.iter().enumerate() {
        let on = i == v.tab;
        if x < left - 2 || x + width(t) > left + room + 2 {
            x += width(t) + gap;
            continue;
        }
        s.c.text(x, 14, 1, if on { AMBER } else { DIM }, t);
        if on {
            s.c.rect(x - 2, 24, width(t) + 4, 1, AMBER);
        }
        s.tabs.push(([x - 6, 8, width(t) + 12, 20], i));
        x += width(t) + gap;
    }
    s.c.rect(26, 28, w - 52, 1, LINE);
    s.c.right(w - 26, 34, 1, DIM, &v.text);
}

fn details(c: &mut Canvas, x: i32, y: i32, wide: i32, v: &View) -> i32 {
    let mut y = y;
    for (i, (text, t)) in v.detail.iter().enumerate() {
        if text.is_empty() {
            y += 5;
            continue;
        }
        if i == 0 && width(text) * 2 <= wide && *t != Tone::Dim && v.detail.len() > 1 {
            c.text(x, y, 2, tone(*t), text);
            y += 21;
            continue;
        }
        y = c.block(x, y, wide, tone(*t), text) + 2;
    }
    y
}

fn row_line(c: &mut Canvas, r: &Row, x: i32, y: i32, wide: i32, on: bool) {
    let ink = if r.off { fade(DIM, 0.7) } else if on { [255, 246, 226, 255] } else { tone(r.tone) };
    if on {
        c.rect(x - 8, y - 3, wide + 16, 14, [52, 42, 40, 255]);
        c.rect(x - 8, y - 3, 2, 14, AMBER);
    }
    let mut x0 = x;
    if let Some(icon) = r.icon {
        icons::draw(c, x, y - 2, 1, icon);
        x0 += 17;
    }
    c.text(x0, y, 1, ink, &r.text);
    c.right(x + wide, y, 1, if r.off { fade(RED, 0.8) } else if on { AMBER } else { DIM }, &r.right);
}

fn list(s: &mut Sheet, v: &View) {
    let w = if v.figure && s.c.w >= 440 { stand(s, false, (s.c.w / 4).clamp(108, 180)) } else { s.c.w };
    let h = s.c.h;
    let top = 52;
    let both = !v.detail.is_empty();
    // On a narrow sheet what is said of a row goes under the rows, not beside them.
    let under = both && w < SIDE_BY_SIDE;
    let foot = if under { UNDER } else { 0 };
    let many = ((h - top - 34 - foot) / 15).max(1) as usize;
    let wide = if both && !under { (w - 52) * 48 / 100 } else { (w - 52).min(340) };
    let from = scroll(s.from, v.at, v.rows.len(), many);
    s.from = from;
    for (i, r) in v.rows.iter().enumerate().skip(from).take(many) {
        let y = top + (i - from) as i32 * 15;
        row_line(&mut s.c, r, 34, y, wide - 16, i == v.at);
        s.spots.push(([26, y - 3, wide, 15], i));
    }
    if v.rows.len() > many {
        let tall = many as i32 * 15;
        let part = tall * many as i32 / v.rows.len() as i32;
        s.c.rect(26 + wide + 3, top - 3, 1, tall, LINE);
        s.c.rect(26 + wide + 2, top - 3 + (tall - part) * from as i32 / (v.rows.len() - many).max(1) as i32, 3, part, DIM);
    }
    if under {
        let y = h - 30 - foot;
        s.c.rect(26, y - 6, w - 52, 1, LINE);
        details(&mut s.c, 34, y, w - 68, v);
    } else if both {
        let x = if v.rows.is_empty() { 34 } else { 26 + wide + 22 };
        details(&mut s.c, x, top, w - 26 - x, v);
    }
}

fn scroll(from: usize, at: usize, len: usize, many: usize) -> usize {
    let from = from.min(len.saturating_sub(many));
    if at < from { at } else if at >= from + many { at + 1 - many } else { from }
}

/// One's own figure on the right of a page. Says how much of the page is left.
fn stand(s: &mut Sheet, near: bool, wide: i32) -> i32 {
    let (w, h) = (s.c.w, s.c.h);
    let Some(mut who) = s.own else { return w };
    if near {
        // Nothing between them and the glass.
        (who.weapon, who.off, who.worn[2]) = (None, None, None);
    }
    let (x, y, tall) = (w - 26 - wide, 48, h - 48 - 26);
    s.c.plate(x, y, wide, tall, DEEP, LINE);
    s.figure = Some(super::portrait::Figure { at: [x + 2, y + 2, wide - 4, tall - 4], who, near });
    x - 10 + 26
}

/// Knobs on the left, and whoever they are turned on, large, on the right.
fn mirror(s: &mut Sheet, v: &View) {
    let near = (1..=4).contains(&v.tab);
    let wide = (s.c.w / 2 - 20).min(s.c.h - 60);
    let end = stand(s, near, wide) - 26;
    let left = 30;
    let (top, each) = (52, ((s.c.h - 52 - 30) / v.rows.len().max(1) as i32).min(20));
    for (i, r) in v.rows.iter().enumerate() {
        let (y, on) = (top + i as i32 * each, i == v.at);
        if on {
            s.c.rect(left - 6, y - 3, end - left + 6, each - 1, [52, 42, 40, 255]);
            s.c.rect(left - 6, y - 3, 2, each - 1, AMBER);
        }
        s.c.text(left, y, 1, if on { AMBER } else { tone(r.tone) }, &r.text);
        let right = end - 6;
        match r.dial {
            Some(Dial::Much(n)) => {
                let x = right - 74;
                for k in 0..11 {
                    let (on_it, mid) = (k == i32::from(n), k == 5);
                    s.c.rect(x + k * 7, y + if on_it { 0 } else { 3 }, 5, if on_it { 8 } else { 2 }, if on_it { AMBER } else if mid { PALE } else { LINE });
                }
            }
            Some(Dial::Ink(hex)) => {
                let ink = [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255];
                // As it looks in the light, which is brighter than it is.
                let ink = ink.map(|c| (u32::from(c) * 3 / 2).min(255) as u8);
                s.c.plate(right - 14, y - 1, 14, 9, ink, if on { AMBER } else { LINE });
                s.c.right(right - 20, y, 1, if on { PALE } else { DIM }, &r.right);
            }
            Some(Dial::Kind) => s.c.right(right, y, 1, if on { PALE } else { DIM }, &if on { format!("< {} >", r.right) } else { r.right.clone() }),
            None => {}
        }
        s.spots.push(([left - 6, y - 3, end - left + 6, each], i));
    }
}

fn grid(s: &mut Sheet, v: &View, columns: usize) {
    // What is on is seen on: the arms, the clothes and the charms leave room for whoever wears them.
    let w = if v.tab < 3 && !v.tabs.is_empty() && s.c.w >= 520 { stand(s, false, (s.c.w / 5).clamp(108, 170)) } else { s.c.w };
    let h = s.c.h;
    let (cell, top, left) = (36, 48, 34);
    let many = ((h - top - 30) / cell).max(1) as usize;
    let rows = v.rows.len().div_ceil(columns);
    let from = scroll(s.from, v.at / columns, rows, many);
    s.from = from;
    for (i, r) in v.rows.iter().enumerate().skip(from * columns).take(many * columns) {
        let (x, y) = (left + (i % columns) as i32 * cell, top + (i / columns - from) as i32 * cell);
        let ink = tone(r.tone);
        let on = i == v.at;
        s.c.plate(x, y, 32, 32, if on { [52, 42, 40, 255] } else { DEEP }, if on { AMBER } else if r.on { PALE } else { LINE });
        if let Some(icon) = r.icon {
            if r.touch != Element::None {
                s.c.rect(x + 1, y + 1, 30, 30, fade(icons::of_element(r.touch), 0.20));
            }
            icons::draw_as(&mut s.c, x + 4, y + 4, 2, icon, r.touch);
        }
        if r.off {
            s.c.rect(x + 1, y + 1, 30, 30, fade(BLACK, 0.6));
        }
        // A corner in the colour of how rare it is.
        if matches!(r.tone, Tone::Rare(n) if n > 0) {
            for k in 0..5 {
                s.c.rect(x + 1, y + 1 + k, 5 - k, 1, ink);
            }
        }
        if r.on {
            s.c.rect(x + 25, y + 25, 5, 5, BLACK);
            s.c.rect(x + 26, y + 26, 3, 3, GREEN);
        }
        if r.fresh {
            s.c.bold(x + 26, y + 2, 1, AMBER, "!");
        }
        // Up or down: against what is in hand, or on.
        if r.better != 0 {
            let ink = if r.better > 0 { GREEN } else { fade(RED, 0.75) };
            for k in 0..4 {
                let row = if r.better > 0 { k } else { 3 - k };
                s.c.rect(x + 26 - row, y + 25 + k, row * 2 + 1, 1, ink);
            }
        }
        if r.kept {
            s.c.bold(x + 3, y + 23, 1, DIM, "K");
        }
        if !r.right.is_empty() {
            s.c.bold(x + 30 - width(&r.right), y + 23, 1, PALE, &r.right);
        }
        s.spots.push(([x, y, cell, cell], i));
    }
    if rows > many {
        s.c.text(left, h - 28, 1, DIM, &format!("ROW {} OF {rows}", v.at / columns + 1));
    }
    let x = left + columns as i32 * cell + 18;
    if let Some(icon) = v.rows.get(v.at).and_then(|r| r.icon) {
        s.c.plate(x, top, 56, 56, DEEP, LINE);
        let touch = v.rows.get(v.at).map_or(Element::None, |r| r.touch);
        if touch != Element::None {
            s.c.rect(x + 1, top + 1, 54, 54, fade(icons::of_element(touch), 0.20));
        }
        icons::draw_as(&mut s.c, x + 4, top + 4, 4, icon, touch);
        let mut first = View { detail: v.detail.iter().take(1).cloned().collect(), ..View::default() };
        // The name beside the picture, the rest under it.
        if let Some((name, t)) = first.detail.pop() {
            let mut y = top + 6;
            for line in wrap(&name, (w - 26 - x - 66) / 2) {
                s.c.text(x + 66, y, 2, tone(t), &line);
                y += 19;
            }
        }
        let rest = View { detail: std::iter::once((String::new(), Tone::Plain)).chain(v.detail.iter().skip(1).cloned()).collect(), ..View::default() };
        details(&mut s.c, x, top + 58, w - 26 - x, &rest);
    } else {
        details(&mut s.c, x, top, w - 26 - x, v);
    }
}

fn speech(s: &mut Sheet, v: &View) {
    let (w, h) = (s.c.w, s.c.h);
    let wide = (w - 60).min(470);
    let x = w / 2 - wide / 2;
    let lines = wrap(&v.text, wide - 28).len().max(2) as i32;
    let tall = 30 + lines * LEAD + v.rows.len() as i32 * 15 + if v.rows.is_empty() { 0 } else { 8 };
    let y = (h - 34 - tall).max(20);
    s.c.plate(x, y, wide, tall, [12, 11, 16, 236], LINE);
    if !v.title.is_empty() {
        let n = width(&v.title) + 14;
        s.c.plate(x + 12, y - 7, n, 15, BLACK, AMBER);
        s.c.text(x + 19, y - 3, 1, AMBER, &v.title);
    }
    let mut at = s.c.block(x + 14, y + 17, wide - 28, PALE, &v.text);
    at = at.max(y + 17 + lines * LEAD) + 8;
    for (i, r) in v.rows.iter().enumerate() {
        row_line(&mut s.c, r, x + 20, at, wide - 40, i == v.at);
        s.spots.push(([x + 8, at - 3, wide - 16, 15], i));
        at += 15;
    }
}

fn branch_ink(b: Branch) -> Ink {
    match b as usize {
        0 => [206, 108, 84, 255],
        1 => GREEN,
        2 => VIOLET,
        3 => AMBER,
        _ => BLUE,
    }
}

/// The trees side by side, growing up out of the dark.
fn tree(s: &mut Sheet, v: &View, now: f32) {
    let (w, h) = (s.c.w, s.c.h);
    let floor = h - 118;
    let rise = ((floor - 62) / 5).max(18);
    let across = (w - 60) as f32 / (Branch::ALL.len() * 6) as f32;
    let spot = |at: (f32, f32)| (30 + ((at.0 + 0.9) * across) as i32, floor - (at.1 * rise as f32) as i32);
    for (b, name) in Branch::ALL.map(Branch::name).iter().enumerate() {
        let x = 30 + ((b as f32 * 6.0 + 2.9) * across) as i32;
        let ink = v.nodes.iter().find(|n| n.branch as usize == b).map_or(DIM, |n| branch_ink(n.branch));
        s.c.text(x - width(name) / 2, floor + 12, 1, ink, name);
        // Roots.
        for (dx, dy) in [(-22, 7), (-9, 9), (10, 9), (21, 7)] {
            s.c.line((x, floor + 3), (x + dx, floor + dy), mix(ink, BLACK, 0.72));
        }
        if b > 0 {
            let x = 30 + (b as f32 * 6.0 * across) as i32 - 2;
            for y in (44..floor + 20).step_by(4) {
                s.c.dot(x, y, LINE);
            }
        }
    }
    for n in &v.nodes {
        let to = spot(n.at);
        for need in &n.needs {
            let m = &v.nodes[*need];
            let from = spot(m.at);
            let ink = branch_ink(n.branch);
            let lit = m.rank > 0;
            let ink = if lit && n.rank > 0 { ink } else if lit { mix(ink, BLACK, 0.35) } else { mix(ink, BLACK, 0.75) };
            // Up, over, and up again: like something that grew.
            let mid = (from.1 + to.1) / 2;
            for o in 0..if lit { 2 } else { 1 } {
                s.c.line((from.0 + o, from.1), (from.0 + o, mid + 3), ink);
                s.c.line((from.0 + o, mid + 3), (to.0 + o, mid - 3), ink);
                s.c.line((to.0 + o, mid - 3), (to.0 + o, to.1), ink);
            }
        }
    }
    for (i, n) in v.nodes.iter().enumerate() {
        let (x, y) = spot(n.at);
        let own = branch_ink(n.branch);
        let on = i == v.at;
        let r = if n.last { 8 } else { 6 };
        let edge = if n.barred { mix(RED, BLACK, 0.5) } else if n.rank > 0 { own } else if n.open { mix(own, PALE, 0.3) } else { LINE };
        let full = if n.rank > 0 { mix(BLACK, own, 0.35 + 0.65 * f32::from(n.rank) / f32::from(n.ranks.max(1))) } else { DEEP };
        if n.last {
            for k in 0..=r {
                s.c.rect(x - (r - k), y - k, (r - k) * 2 + 1, 1, edge);
                s.c.rect(x - (r - k), y + k, (r - k) * 2 + 1, 1, edge);
            }
            for k in 0..=(r - 2) {
                s.c.rect(x - (r - 2 - k), y - k, (r - 2 - k) * 2 + 1, 1, full);
                s.c.rect(x - (r - 2 - k), y + k, (r - 2 - k) * 2 + 1, 1, full);
            }
        } else {
            s.c.disc(x, y, r, edge);
            s.c.disc(x, y, r - 1, BLACK);
            s.c.disc(x, y, r - 2, full);
        }
        if n.open && n.rank < n.ranks && !n.barred && (now * 3.0 + i as f32).sin() > 0.3 {
            s.c.rect(x, y, 1, 1, PALE);
        }
        if n.ranks > 1 {
            for k in 0..n.ranks {
                s.c.rect(x - i32::from(n.ranks) * 2 + i32::from(k) * 4 + 1, y + r + 2, 2, 2, if k < n.rank { own } else { LINE });
            }
        }
        if on {
            let k = 10 + i32::from((now * 4.0).sin() > 0.0);
            for (a, b) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                s.c.rect(x + a * k - if a > 0 { 3 } else { 0 }, y + b * k, 4, 1, [255, 246, 226, 255]);
                s.c.rect(x + a * k, y + b * k - if b > 0 { 3 } else { 0 }, 1, 4, [255, 246, 226, 255]);
            }
        }
        s.spots.push(([x - 11, y - 11, 22, 22], i));
    }
    let y = floor + 28;
    s.c.plate(26, y, w - 52, h - y - 20, DEEP, LINE);
    // The name on the left, what it does beside it.
    if let Some((name, _)) = v.detail.first() {
        let half = 178;
        let mut ty = y + 7;
        for line in wrap(name, half / 2) {
            s.c.text(36, ty, 2, AMBER, &line);
            ty += 19;
        }
        if let Some((sub, t)) = v.detail.get(1) {
            s.c.text(36, ty, 1, tone(*t), sub);
        }
        let rest = View { detail: v.detail.iter().skip(2).cloned().collect(), ..View::default() };
        let mut ty = y + 7;
        for (text, t) in &rest.detail {
            ty = s.c.block(36 + half + 18, ty, w - 52 - half - 42, tone(*t), text);
        }
    }
}

fn big_map(s: &mut Sheet, game: &Game, now: f32) {
    let (w, h) = (s.c.w, s.c.h);
    let f = &game.floor;
    let (top, left, right) = (36, 26, w - 128);
    // Only what has been seen, as large as will go.
    let mut low = IVec2::splat(i32::MAX);
    let mut high = IVec2::splat(i32::MIN);
    for (i, _) in game.seen.iter().enumerate().filter(|(_, s)| **s) {
        let c = IVec2::new(i as i32 % f.w, i as i32 / f.w);
        (low, high) = (low.min(c), high.max(c));
    }
    if low.x > high.x {
        return;
    }
    let span = high - low + 1;
    let cell = ((right - left) / span.x).min((h - top - 30) / span.y).clamp(2, 10);
    let from = IVec2::new((left + right) / 2 - span.x * cell / 2, (top + h - 24) / 2 - span.y * cell / 2);
    let at = |c: IVec2| from + (c - low) * cell;
    for y in low.y..=high.y {
        for x in low.x..=high.x {
            let c = IVec2::new(x, y);
            let seen = |c: IVec2| f.index(c).is_some_and(|i| game.seen[i]);
            if !seen(c) {
                continue;
            }
            let p = at(c);
            match tile_ink(f, c) {
                Some(ink) => s.c.rect(p.x, p.y, cell, cell, ink),
                None => {
                    // The line of a wall.
                    for (dx, dy, x, y, w, h) in [(0, 1, 0, cell - 1, cell, 1), (0, -1, 0, 0, cell, 1), (1, 0, cell - 1, 0, 1, cell), (-1, 0, 0, 0, 1, cell)] {
                        let n = c + IVec2::new(dx, dy);
                        if seen(n) && tile_ink(f, n).is_some() {
                            s.c.rect(p.x + x, p.y + y, w, h, [150, 138, 128, 255]);
                        }
                    }
                }
            }
        }
    }
    let spot = |p: Vec2| (from.as_vec2() + (p / crate::sim::map::CELL - low.as_vec2()) * cell as f32).as_ivec2();
    for p in &f.props {
        let seen = f.index(Floor::cell(p.at)).is_some_and(|i| game.seen[i]);
        if seen && let Some((ink, c)) = prop_ink(p.prop, p.used) {
            let q = spot(p.at);
            s.c.bold(q.x - 2, q.y - 3, 1, ink, &c.to_string());
        }
    }
    if let Some(to) = game.beacon() {
        let q = spot(to);
        s.c.ring(q.x as f32, q.y as f32, 7.0 + (now * 4.0).sin(), 1.3, AMBER);
    }
    let arrow = |c: &mut Canvas, at: Vec2, way: Vec2, ink: Ink| {
        for i in 0..9 {
            let k = i as f32;
            let side = way.perp() * (k * 0.45);
            let p = at + way * (6.0 - k);
            c.line(((p + side).x as i32, (p + side).y as i32), ((p - side).x as i32, (p - side).y as i32), ink);
        }
    };
    for p in &s.pings {
        let q = spot(p.at);
        s.c.ring(q.x as f32, q.y as f32, 5.0 + (now * 5.0).sin(), 1.3, SEATS[usize::from(p.who) % 4]);
    }
    // The others, each in their own colour and with their name.
    for o in &game.others {
        let q = spot(o.body.at);
        let ink = if o.down.is_some() && (now * 5.0).sin() > 0.0 { RED } else { SEATS[usize::from(o.id) % 4] };
        arrow(&mut s.c, q.as_vec2(), o.body.ahead(), ink);
        let long = width(&o.save.name);
        s.c.bold((q.x - long / 2).clamp(left, (right - long).max(left)), q.y + 8, 1, if o.down.is_some() { RED } else { FRIEND }, &o.save.name);
    }
    arrow(&mut s.c, spot(game.body.at).as_vec2(), game.body.ahead(), [255, 246, 226, 255]);
    s.map_at = game.body.at;
    let x = right + 14;
    s.c.text(x, top + 14, 1, AMBER, &if game.in_town() { "LOWMARCH".to_string() } else { format!("FLOOR {}", f.number) });
    let mut y = s.c.block(x, top + 28, w - 26 - x, DIM, if game.in_town() { "ABOVE THE STAIR" } else { REGIONS[f.region].name }) + 8;
    let key: &[(char, Ink, &str)] = if game.in_town() { &[('@', GREEN, "SOMEONE"), ('>', PALE, "THE WELL"), ('O', BLUE, "OPEN DOOR")] } else {
        &[('>', PALE, "DOWN"), ('<', PALE, "UP"), ('O', BLUE, "OPEN DOOR"), ('C', AMBER, "CHEST"), ('L', GREEN, "LEVER"), ('K', AMBER, "KEY"), ('S', BLUE, "SPRING"), ('T', DIM, "STONE"), ('?', VIOLET, "STRANGE"), ('!', GREEN, "ERRAND"), ('B', AMBER, "BELL")]
    };
    for (c, ink, name) in key {
        s.c.text(x, y, 1, *ink, &c.to_string());
        s.c.text(x + 12, y, 1, DIM, name);
        y += 12;
    }
    // And how far off they are.
    if !game.others.is_empty() {
        y += 6;
        for o in &game.others {
            s.c.rect(x, y + 1, 3, 7, SEATS[usize::from(o.id) % 4]);
            y = s.c.block(x + 8, y, w - 26 - x, if o.down.is_some() { RED } else { FRIEND }, &o.save.name);
            s.c.text(x + 8, y, 1, DIM, &if o.down.is_some() { "DOWN".to_string() } else { format!("{:.0} M OFF", o.body.at.distance(game.body.at)) });
            y += 14;
        }
    }
}

fn title_page(s: &mut Sheet, v: &View, d: &Devices, now: f32) {
    let (w, h) = (s.c.w, s.c.h);
    // Dark at the side the words are on.
    for x in 0..w * 6 / 10 {
        let k = 1.0 - x as f32 / (w as f32 * 0.6);
        for y in 0..h {
            // Dithered, as the world is.
            let grain = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]][(y & 3) as usize][(x & 3) as usize];
            if k * 16.0 > grain as f32 + 0.5 {
                s.c.dot(x, y, fade(BLACK, 0.86));
            }
        }
    }
    let (x, y) = (44, h * 15 / 100);
    let mut at = x;
    for (i, c) in "HUSH".chars().enumerate() {
        // The last letter is not quite there.
        let k = if i == 3 { 0.30 + 0.10 * (now * 0.9).sin() } else { 1.0 };
        s.c.text(at, y, 9, fade(PALE, k), &c.to_string());
        at += (width(&c.to_string()) + 2) * 9;
    }
    s.c.rect(x, y + 76, at - x - 18, 1, AMBER);
    s.c.text(x, y + 84, 1, DIM, "NOBODY IN LOWMARCH HAS DREAMED FOR A YEAR.");
    // As far apart as there is room for.
    let apart = ((h - 26 - (y + 118)) / v.rows.len().max(1) as i32).clamp(15, 20);
    for (i, r) in v.rows.iter().enumerate() {
        let y = y + 118 + i as i32 * apart;
        let on = i == v.at;
        if on {
            s.c.rect(x - 12, y + 1, 5, 5, AMBER);
        }
        s.c.text(x, y, if on { 2 } else { 2 }, if on { PALE } else { DIM }, &r.text);
        s.spots.push(([x - 14, y - 3, 180, apart], i));
    }
    let hint = d.family_hint(&v.hint);
    s.c.text(x, h - 18, 1, DIM, &hint);
}
