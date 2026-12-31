//! Screens made of nodes: where every flat thing stands, how it looks, and what a controller,
//! the keys or the mouse do with what is in a `Menu`.

use crate::board::{Keys, hangs, keyed, share};
use bevy::input::keyboard::{Key, KeyboardInput};
use oz_arcade::{controls::Menu, face::long, hud::{At, Pixels}, prelude::*};
use gos_core::{
    kinds::Kind,
    scene::{Id, Node},
    stage::{Live, Stage},
    value::{Value, color, light},
};
use std::collections::BTreeMap;

/// How high a line of words is, against its letters.
const LINE: f32 = 1.25;
/// The air beside the words of a button.
const AIR: f32 = 16.0;
/// Seconds a menu takes to be there, and how far it comes, in units of the screen.
const COMES: f32 = 0.14;
const RISES: f32 = 18.0;
/// How large the knob of a switch is.
const KNOB: Vec2 = Vec2::new(48.0, 24.0);
/// The letters a controller goes through.
const LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 -_.!?";
/// Dark words on what is lit.
const DARK: Vec3 = Vec3::splat(0.01);

/// Where a flat thing stands.
#[derive(Clone, Debug)]
pub struct Laid {
    /// Which.
    pub id: Id,
    /// Its kind.
    pub kind: Kind,
    /// The part of the screen it hangs from, or what it stands in does.
    pub at: At,
    /// Its upper left corner from there.
    pub from: Vec2,
    /// Its measures.
    pub size: Vec2,
    /// The menu it is in, or is.
    pub menu: Option<Id>,
    /// What puts it in its place, if something does.
    pub pile: Option<Id>,
    /// The color of what is lit there.
    accent: Vec3,
}

impl Laid {
    /// Where that is on a screen this large.
    pub fn on(&self, screen: Vec2) -> Vec2 {
        share(self.at) * screen + self.from
    }
    /// Whether the mouse is on it.
    fn under(&self, hud: &Hud, mouse: Option<Vec2>) -> bool {
        mouse.is_some_and(|m| hud.over(self.at, self.from, self.size, m))
    }
}

/// Who looks at the screen.
#[derive(Clone, Copy)]
pub enum Eyes<'a> {
    /// A player, by number: what is open, and theirs.
    Player(u8),
    /// The maker: everything, but menus that are shut only if one of these is in them.
    Maker(&'a [Id]),
}

/// The words it shows, with what its variables are now.
fn said<'a>(l: &'a Live, name: &str) -> &'a str {
    l.shown.as_deref().unwrap_or_else(|| l.node.word(name))
}

fn bare(text: &str) -> String {
    keyed(text, &|_| None)
}

fn picture(stage: &Stage, name: &str) -> Vec2 {
    stage.project.sprites.get(name).map_or(Vec2::ZERO, |s| Vec2::new(s.size().0 as f32, s.size().1 as f32))
}

/// How often a picture is there.
pub fn times(l: &Live) -> usize {
    l.shown.as_ref().and_then(|s| s.parse::<f32>().ok()).unwrap_or_else(|| l.node.text("times").parse().unwrap_or(1.0)).clamp(0.0, 40.0) as usize
}

fn entries(text: &str) -> Vec<&str> {
    text.split('|').map(str::trim).collect()
}

struct Layer<'a> {
    stage: &'a Stage,
    eyes: Eyes<'a>,
    out: Vec<Laid>,
}

impl Layer<'_> {
    /// The flat ones in this, also those in groups in it.
    fn inside(&self, id: Id) -> Vec<Id> {
        let Some(l) = self.stage.lives.get(&id) else { return Vec::new() };
        l.kids.iter().flat_map(|k| match self.stage.lives.get(k) {
            Some(l) if l.node.kind.flat() => vec![*k],
            Some(_) => self.inside(*k),
            None => Vec::new(),
        }).filter(|k| self.there(*k)).collect()
    }
    fn there(&self, id: Id) -> bool {
        let Some(l) = self.stage.lives.get(&id) else { return false };
        let open = l.node.kind != Kind::Menu || l.node.on("open");
        match self.eyes {
            Eyes::Player(me) => !l.node.hidden && open && l.owner.is_none_or(|o| o == me),
            Eyes::Maker(chosen) => !l.node.hidden && (open || chosen.iter().any(|c| self.within(*c, id))),
        }
    }
    fn within(&self, mut id: Id, of: Id) -> bool {
        while let Some(l) = self.stage.lives.get(&id) {
            if id == of {
                return true;
            }
            id = l.node.parent;
        }
        false
    }

    /// How large it wants to be.
    fn wants(&self, id: Id) -> Vec2 {
        let Some(l) = self.stage.lives.get(&id) else { return Vec2::ZERO };
        let n = &l.node;
        let least = |v: Vec2| v.max(n.vec("measure").truncate());
        match n.kind {
            Kind::Label => {
                let (text, tall) = (bare(said(l, "text")), n.number("tall"));
                Vec2::new(text.lines().map(|t| long(t, tall, n.on("loud"))).fold(tall * 0.5, f32::max), text.lines().count().max(1) as f32 * tall * LINE)
            }
            Kind::Button => {
                let tall = n.number("tall");
                let sign = if n.word("sprite").is_empty() { 0.0 } else { tall * 1.4 + 8.0 };
                least(Vec2::new(long(&bare(said(l, "text")), tall, false) + sign + AIR * 2.0, tall * 1.6))
            }
            Kind::Switch => {
                let tall = n.number("tall");
                least(Vec2::new(long(&bare(said(l, "text")), tall, false) + KNOB.x + AIR * 3.0, tall.max(KNOB.y) + 10.0))
            }
            Kind::Slider => least(Vec2::new(long(&bare(said(l, "text")), n.number("tall"), false) + 70.0, n.number("tall") + 26.0)),
            Kind::Field => least(Vec2::new(80.0, n.number("tall") * 1.7)),
            Kind::Picture => {
                let one = picture(self.stage, n.word("sprite"));
                Vec2::new((one.x + 1.0) * times(l) as f32, one.y) * n.number("scale")
            }
            Kind::Slots => {
                let (each, gap) = (n.number("large"), n.number("gap"));
                let (many, columns) = ((n.number("many") as usize).max(1), (n.number("columns") as usize).max(1));
                let (w, h) = (many.min(columns) as f32, many.div_ceil(columns) as f32);
                Vec2::new(w, h) * (each + gap) - gap
            }
            Kind::Dial => Vec2::splat(n.number("large")),
            Kind::Tabs => {
                let row = tab_row(n);
                let page = self.inside(id).get((n.number("at") as usize).max(1) - 1).map_or(Vec2::ZERO, |k| self.wants(*k));
                Vec2::new(row.x.max(page.x), row.y + if page.y > 0.0 { page.y + PAGE_GAP } else { 0.0 })
            }
            Kind::Stack | Kind::Menu => {
                let p = Pile::of(n);
                let all: Vec<Vec2> = self.inside(id).iter().map(|k| self.wants(*k)).collect();
                least(p.whole(&all) + p.head() + p.pad * 2.0)
            }
            _ => n.vec("measure").truncate(),
        }
    }

    fn put(&mut self, id: Id, hang: (At, Vec2, Vec2), menu: Option<Id>, pile: Option<Id>, accent: Vec3) {
        let (at, from, size) = hang;
        let Some(l) = self.stage.lives.get(&id) else { return };
        let n = &l.node;
        let menu = if n.kind == Kind::Menu { Some(id) } else { menu };
        let accent = if matches!(n.kind, Kind::Stack | Kind::Menu) { light(n.vec("accent")) } else { accent };
        self.out.push(Laid { id, kind: n.kind, at, from, size, menu, pile, accent });
        match n.kind {
            Kind::Stack | Kind::Menu => {
                let p = Pile::of(n);
                let kids = self.inside(id);
                let all: Vec<Vec2> = kids.iter().map(|k| self.wants(*k)).collect();
                let room = size - p.pad * 2.0 - p.head();
                for (k, (off, size)) in kids.iter().zip(p.places(&all, room)) {
                    self.put(*k, (at, from + p.pad + p.head() + off, size), menu, Some(id), accent);
                }
            }
            Kind::Tabs => {
                if let Some(k) = self.inside(id).get((n.number("at") as usize).max(1) - 1).copied() {
                    let top = tab_row(n).y + PAGE_GAP;
                    self.put(k, (at, from + Vec2::Y * top, size - Vec2::Y * top), menu, Some(id), accent);
                }
            }
            _ => {}
        }
    }
}

/// How much is seen of what cannot be had, in `Slots`.
const FAINT: f32 = 0.28;
/// Between the tabs and their page.
const PAGE_GAP: f32 = 12.0;

fn tab_row(n: &Node) -> Vec2 {
    let one = n.vec("measure").truncate();
    Vec2::new(one.x * entries(n.word("items")).len() as f32, one.y)
}

/// How a pile puts what is in it.
struct Pile {
    across: bool,
    columns: usize,
    gap: f32,
    pad: f32,
    line: f32,
    fill: bool,
    title: f32,
}

impl Pile {
    fn of(n: &Node) -> Self {
        let line = n.text("line");
        Self {
            across: n.is("way", "across"),
            columns: if n.is("way", "rows") { (n.number("columns") as usize).max(1) } else { 0 },
            gap: n.number("gap"),
            pad: if n.number("cover") > 0.0 || n.kind == Kind::Menu { n.number("pad") } else { 0.0 },
            line: match line.as_str() { "middle" => 0.5, "end" => 1.0, _ => 0.0 },
            fill: line == "fill",
            title: if n.word("title").is_empty() { 0.0 } else { TITLE },
        }
    }
    fn head(&self) -> Vec2 {
        Vec2::Y * self.title
    }
    /// How much room these take.
    fn whole(&self, all: &[Vec2]) -> Vec2 {
        let most = all.iter().fold(Vec2::ZERO, |a, b| a.max(*b));
        let sum = all.iter().copied().sum::<Vec2>() + self.gap * all.len().saturating_sub(1) as f32;
        if self.columns > 0 {
            let (w, h) = (all.len().min(self.columns), all.len().div_ceil(self.columns));
            ((most + self.gap) * Vec2::new(w as f32, h as f32) - self.gap).max(Vec2::ZERO)
        } else if self.across {
            Vec2::new(sum.x, most.y)
        } else {
            Vec2::new(most.x, sum.y)
        }
    }
    /// Where each stands in this room, and how large it is there.
    fn places(&self, all: &[Vec2], room: Vec2) -> Vec<(Vec2, Vec2)> {
        let most = all.iter().fold(Vec2::ZERO, |a, b| a.max(*b));
        let mut at = Vec2::ZERO;
        all.iter().enumerate().map(|(i, size)| {
            if self.columns > 0 {
                let cell = Vec2::new(((room.x + self.gap) / self.columns as f32 - self.gap).max(most.x), most.y);
                let from = (cell + self.gap) * Vec2::new((i % self.columns) as f32, (i / self.columns) as f32);
                return if self.fill { (from, cell) } else { (from + (cell - *size) * Vec2::new(self.line, 0.5), *size) };
            }
            let from = at;
            let (side, own) = if self.across { (Vec2::Y, size.y) } else { (Vec2::X, size.x) };
            at += if self.across { Vec2::X * (size.x + self.gap) } else { Vec2::Y * (size.y + self.gap) };
            let left = (room.dot(side) - own).max(0.0);
            if self.fill { (from, *size + side * left) } else { (from + side * left * self.line, *size) }
        }).collect()
    }
}

/// How high the title of a pile is, with the air under it, and its letters.
const TITLE: f32 = 46.0;
const TITLE_TALL: f32 = 26.0;

/// Where everything flat stands, those behind first. (Lists to choose from place themselves.)
pub fn lay(stage: &Stage, eyes: Eyes) -> Vec<Laid> {
    let mut y = Layer { stage, eyes, out: Vec::new() };
    let mut roots = Vec::new();
    let mut open: Vec<Id> = stage.lives.iter().filter(|(_, l)| !stage.lives.contains_key(&l.node.parent)).map(|(id, _)| *id).collect();
    open.reverse();
    while let Some(id) = open.pop() {
        let l = &stage.lives[&id];
        let hidden = match eyes {
            Eyes::Player(me) => l.node.hidden || l.owner.is_some_and(|o| o != me),
            Eyes::Maker(_) => l.node.hidden,
        };
        if hidden {
            continue;
        }
        if l.node.kind.flat() && y.there(id) {
            roots.push(id);
        }
        if !l.node.kind.piles() {
            open.extend(l.kids.iter().rev());
        }
    }
    // Plates lie behind, menus in front.
    let rank = |k: Kind| match k { Kind::Panel => 0, Kind::Menu => 2, _ => 1 };
    roots.sort_by_key(|id| rank(stage.lives[id].node.kind));
    for id in roots {
        let n = &stage.lives[&id].node;
        let (at, off, size) = (hangs(n), n.vec("offset").truncate(), y.wants(id));
        // (Words hang by the middle of their first line.)
        let from = if n.kind == Kind::Label { off - Vec2::new(size.x * share(at).x, n.number("tall") * LINE * 0.5) } else { off - size * share(at) };
        y.put(id, (at, from, size), None, None, Vec3::ONE);
    }
    y.out
}

// ---- What hands do ----------------------------------------------------------------------------

/// What the mouse and the keys did in this frame.
#[derive(Default, Clone, Copy)]
pub struct Touch<'a> {
    /// Where the mouse is, in the units of the window's flat things.
    pub mouse: Option<Vec2>,
    /// It moved.
    pub moved: bool,
    /// Its left button went down.
    pub clicked: bool,
    /// It is down.
    pub down: bool,
    /// Its right button went down.
    pub away: bool,
    /// How many notches the wheel was turned: up is above 0.
    pub wheel: f32,
    /// What was typed.
    pub typed: &'a [KeyboardInput],
}

/// What came of it, for the ear.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Came {
    /// Nothing.
    #[default]
    Nothing,
    /// Another thing is lit.
    Moved,
    /// Something was pressed.
    Taken,
}

/// Where a player's hand is in the menu that is open.
#[derive(Default)]
pub struct Hand {
    /// The menu in front.
    pub menu: Option<Id>,
    /// What is lit: a node, and which part of it.
    focus: Option<(Id, usize)>,
    /// What is being written into the lit field.
    pub typing: Option<String>,
    /// The slider the mouse pulls.
    pulls: Option<Id>,
    /// For how long each menu has been open.
    ages: BTreeMap<Id, f32>,
    /// The place of `Slots` that was last told of as lit.
    told: Option<(Id, usize)>,
    /// Where the light is on its way to what is lit.
    glide: Option<(Vec2, Vec2)>,
    /// Whether the pointer is on something of the screen, so that it does not point into the world.
    pub covered: bool,
    /// Whether there is a pointer while one plays.
    pub points: bool,
}

/// One thing that can be lit.
#[derive(Clone, Copy, Debug)]
struct Place {
    key: (Id, usize),
    kind: Kind,
    from: Vec2,
    size: Vec2,
}

impl Place {
    fn mid(&self) -> Vec2 {
        self.from + self.size * 0.5
    }
}

/// What in this menu can be lit.
fn places(stage: &Stage, laid: &[Laid], menu: Id) -> Vec<Place> {
    let mut out = Vec::new();
    for p in laid.iter().filter(|p| p.menu == Some(menu) && p.kind.handled()) {
        let n = &stage.lives[&p.id].node;
        let one = |i: usize, from: Vec2, size: Vec2| Place { key: (p.id, i), kind: p.kind, from: p.from + from, size };
        match p.kind {
            Kind::Button if !n.on("on") => {}
            Kind::Tabs => out.extend((0..entries(n.word("items")).len()).map(|i| {
                let size = n.vec("measure").truncate();
                one(i, Vec2::X * size.x * i as f32, size)
            })),
            Kind::Slots => out.extend(slot_places(n).map(|(i, from)| one(i, from, Vec2::splat(n.number("large"))))),
            _ => out.push(one(0, Vec2::ZERO, p.size)),
        }
    }
    out
}

fn slot_places(n: &Node) -> impl Iterator<Item = (usize, Vec2)> {
    let (each, gap, columns) = (n.number("large"), n.number("gap"), (n.number("columns") as usize).max(1));
    (0..n.number("many") as usize).map(move |i| (i, Vec2::new((i % columns) as f32, (i / columns) as f32) * (each + gap)))
}

/// Farther than anything is from anything on a screen.
const WHOLE: f32 = 2_000.0;

/// The next one that way; past the last it begins again at the other end.
fn next(all: &[Place], from: &Place, way: Vec2) -> Option<(Id, usize)> {
    let ahead = |p: &Place| (p.mid() - from.mid()).dot(way);
    // (How far two are apart across the way: nothing if they overlap.)
    let aside = |p: &Place| {
        let side = way.perp().abs();
        let gap = ((p.mid() - from.mid()).dot(side).abs() - (p.size + from.size).dot(side) * 0.5).max(0.0);
        // (What lies straight that way comes before all else, however far it is.)
        gap * 3.0 + if gap > 0.0 { WHOLE } else { 0.0 } + (p.mid() - from.mid()).dot(side).abs() * 0.05
    };
    let others = || all.iter().filter(|p| p.key != from.key);
    others().filter(|p| ahead(p) > 2.0).min_by(|a, b| (ahead(a) + aside(a)).total_cmp(&(ahead(b) + aside(b))))
        .or_else(|| others().filter(|p| ahead(p) < -2.0 && aside(p) < 20.0).min_by(|a, b| (ahead(a) + aside(a)).total_cmp(&(ahead(b) + aside(b)))))
        .map(|p| p.key)
}

/// Where the line of a slider begins in it, and how long it is.
fn groove(size: Vec2) -> (Vec2, f32) {
    (Vec2::new(AIR, size.y - 14.0), (size.x - AIR * 2.0).max(1.0))
}

impl Hand {
    /// Whether BACK, and the letters of the keyboard, belong to the screen and not to the game.
    pub fn claims(&self, stage: &Stage) -> bool {
        self.typing.is_some() || self.menu.and_then(|m| stage.lives.get(&m)).is_some_and(|l| l.node.on("back"))
    }
    /// Whether nothing else is to be moved while the menu is open.
    pub fn stops(&self, stage: &Stage) -> bool {
        self.menu.and_then(|m| stage.lives.get(&m)).is_some_and(|l| !l.node.is("stops", "nobody"))
    }

    /// One frame. Gives what is to be told to the game: a node, and what was done with it.
    pub fn handle(&mut self, stage: &Stage, me: u8, keys: &Menu, t: Touch, hud: &Hud, dt: f32) -> (Vec<(Id, Value)>, Came) {
        let laid = lay(stage, Eyes::Player(me));
        self.ages.retain(|id, _| laid.iter().any(|p| p.id == *id));
        for p in laid.iter().filter(|p| p.kind == Kind::Menu) {
            *self.ages.entry(p.id).or_insert(0.0) += dt;
        }
        let pointer = t.mouse.filter(|_| self.points && !keys.device.is_pad());
        let covers = |p: &Laid| (p.kind.handled() || matches!(p.kind, Kind::Panel | Kind::Stack | Kind::Menu)) && p.under(hud, pointer);
        self.covered = laid.iter().any(covers);
        // The one in front is the one that came last.
        let front = laid.iter().filter(|p| p.kind == Kind::Menu).min_by(|a, b| self.ages[&a.id].total_cmp(&self.ages[&b.id])).map(|p| (p.id, p.at));
        let mut out = Vec::new();
        let Some((menu, at)) = front else {
            (self.menu, self.focus, self.typing, self.pulls, self.glide) = (None, None, None, None, None);
            let mut came = quick(stage, &laid, keys, t, &mut out);
            if came == Came::Nothing {
                came = self.point(stage, &laid, keys, t, hud, &mut out);
            }
            return (out, came);
        };
        let fresh = self.menu != Some(menu);
        if fresh {
            (self.menu, self.focus, self.typing, self.pulls, self.glide, self.told) = (Some(menu), None, None, None, None, None);
        }
        let all = places(stage, &laid, menu);
        let find = |key: Option<(Id, usize)>| all.iter().find(|p| Some(p.key) == key).copied();
        let was = self.focus;
        if find(self.focus).is_none() {
            // (Tabs are changed with the shoulder buttons; one begins with what is on the page.)
            self.focus = all.iter().find(|p| p.kind != Kind::Tabs).or(all.first()).map(|p| p.key);
            self.typing = None;
        }
        let mouse = t.mouse.filter(|_| !keys.device.is_pad()).map(|m| hud.inward(at, m));
        let over = mouse.and_then(|m| all.iter().find(|p| m.cmpge(p.from).all() && m.cmple(p.from + p.size).all()).copied());
        let mut came = Came::Nothing;
        if let Some(text) = &mut self.typing {
            let Some(p) = find(self.focus) else { return (out, came) };
            let most = stage.lives[&p.key.0].node.number("most") as usize;
            let elsewhere = t.clicked && over.is_none_or(|o| o.key != p.key);
            match write(text, t.typed, keys, most) {
                Wrote::Done => out.push((p.key.0, self.typing.take().unwrap_or_default().into())),
                Wrote::Left => self.typing = None,
                Wrote::On if elsewhere => out.push((p.key.0, self.typing.take().unwrap_or_default().into())),
                Wrote::On => return (out, came),
            }
            if !out.is_empty() {
                came = Came::Taken;
            }
            return (out, came);
        }
        let nav = keys.nav;
        if (nav.back || t.away) && !fresh && stage.lives[&menu].node.on("back") {
            out.push((menu, false.into()));
            return (out, Came::Taken);
        }
        if let Some(o) = over.filter(|_| t.moved || t.clicked) {
            self.focus = Some(o.key);
        }
        let node = |id: Id| &stage.lives[&id].node;
        // From tab to tab.
        let turn = nav.tab_next as i32 - nav.tab_prev as i32;
        if turn != 0 && let Some(p) = all.iter().find(|p| p.kind == Kind::Tabs) {
            let n = node(p.key.0);
            let many = entries(n.word("items")).len() as i32;
            let to = (n.number("at") as i32 - 1 + turn).rem_euclid(many.max(1)) + 1;
            out.push((p.key.0, (to as f32).into()));
            self.focus = None;
            return (out, Came::Taken);
        }
        if let Some(p) = find(self.focus) {
            let n = node(p.key.0);
            let ways = [(nav.up, -Vec2::Y), (nav.down, Vec2::Y), (nav.left, -Vec2::X), (nav.right, Vec2::X)];
            if let Some((_, way)) = ways.into_iter().find(|w| w.0) {
                if p.kind == Kind::Slider && way.x != 0.0 {
                    out.push((p.key.0, (n.number("value") + way.x * n.number("step") * (n.number("high") - n.number("low")).signum()).into()));
                    came = Came::Moved;
                } else if let Some(to) = next(&all, &p, way) {
                    self.focus = Some(to);
                }
            }
            let mine = over.is_some_and(|o| o.key == p.key);
            if (nav.accept && !fresh) || (t.clicked && mine) {
                came = Came::Taken;
                match p.kind {
                    Kind::Switch => out.push((p.key.0, (!n.on("on")).into())),
                    Kind::Field => self.typing = Some(n.text("value")),
                    Kind::Slider if t.clicked => self.pulls = Some(p.key.0),
                    Kind::Slider => came = Came::Nothing,
                    Kind::Tabs | Kind::Slots => out.push((p.key.0, (p.key.1 as f32 + 1.0).into())),
                    _ => out.push((p.key.0, true.into())),
                }
            }
        }
        if !t.down {
            self.pulls = None;
        }
        if let Some(p) = self.pulls.and_then(|id| all.iter().find(|p| p.key.0 == id)) && let Some(m) = mouse {
            let n = node(p.key.0);
            let (from, wide) = groove(p.size);
            let (low, high, step) = (n.number("low"), n.number("high"), n.number("step").max(1e-4));
            let k = ((m.x - p.from.x - from.x) / wide).clamp(0.0, 1.0);
            let to = low + ((high - low) * k / step).round() * step;
            if (to - n.number("value")).abs() > step * 0.5 {
                out.push((p.key.0, to.into()));
            }
        }
        if let Some(p) = find(self.focus) {
            let (from, size) = self.glide.unwrap_or((p.from, p.size));
            let k = 1.0 - (-dt * 26.0).exp();
            self.glide = Some((from.lerp(p.from, k), size.lerp(p.size, k)));
        }
        // The game hears where the light goes, for words about it.
        if self.focus != self.told && !out.iter().any(|o| Some(o.0) == self.focus.map(|f| f.0)) {
            self.told = self.focus;
            if let Some(p) = find(self.focus).filter(|p| p.kind == Kind::Slots) {
                out.push((p.key.0, (-(p.key.1 as f32 + 1.0)).into()));
            }
        }
        if came == Came::Nothing && self.focus != was && was.is_some() {
            came = Came::Moved;
        }
        (out, came)
    }
}

impl Hand {
    /// Without a menu: what lies on the screen by itself and can be clicked, buttons and quick `Slots`.
    fn point(&mut self, stage: &Stage, laid: &[Laid], keys: &Menu, t: Touch, hud: &Hud, out: &mut Vec<(Id, Value)>) -> Came {
        let Some(mouse) = t.mouse.filter(|_| self.points && !keys.device.is_pad()) else {
            self.told = None;
            return Came::Nothing;
        };
        let found = laid.iter().rev().filter(|p| p.kind == Kind::Button || p.kind == Kind::Slots && stage.lives[&p.id].node.on("quick")).find_map(|p| {
            let n = &stage.lives[&p.id].node;
            match p.kind {
                Kind::Slots => slot_places(n).find(|(_, from)| hud.over(p.at, p.from + *from, Vec2::splat(n.number("large")), mouse)).map(|(i, _)| (p.id, i, Kind::Slots)),
                _ => (n.on("on") && p.under(hud, Some(mouse))).then_some((p.id, 0, Kind::Button)),
            }
        });
        let was = std::mem::replace(&mut self.told, found.map(|f| (f.0, f.1)));
        self.focus = self.told;
        let Some((id, part, kind)) = found else { return Came::Nothing };
        if t.clicked {
            out.push((id, if kind == Kind::Slots { (part as f32 + 1.0).into() } else { true.into() }));
            return Came::Taken;
        }
        if was == self.told {
            return Came::Nothing;
        }
        if kind == Kind::Slots {
            out.push((id, (-(part as f32 + 1.0)).into()));
        }
        Came::Moved
    }
}

/// Places that are chosen while one plays: a number, the wheel, the shoulders of a controller.
fn quick(stage: &Stage, laid: &[Laid], keys: &Menu, t: Touch, out: &mut Vec<(Id, Value)>) -> Came {
    let Some((id, n)) = laid.iter().filter(|p| p.kind == Kind::Slots).filter_map(|p| Some((p.id, &stage.lives.get(&p.id)?.node))).find(|(_, n)| n.on("quick")) else { return Came::Nothing };
    let many = n.number("many").max(1.0);
    let at = n.number("at");
    let digit = t.typed.iter().filter(|k| k.state.is_pressed() && !k.repeat).find_map(|k| match &k.logical_key {
        Key::Character(s) => s.parse::<f32>().ok().filter(|d| *d >= 1.0 && *d <= many),
        _ => None,
    });
    let mut turn = -t.wheel.round().clamp(-1.0, 1.0);
    if keys.device.is_pad() {
        turn += keys.nav.tab_next as i32 as f32 - keys.nav.tab_prev as i32 as f32;
    }
    let to = digit.unwrap_or_else(|| (at - 1.0 + turn).rem_euclid(many) + 1.0);
    if to == at || (turn == 0.0 && digit.is_none()) {
        return Came::Nothing;
    }
    out.push((id, to.into()));
    Came::Moved
}

enum Wrote {
    On,
    Done,
    Left,
}

/// What the keys, or the stick of a controller, do with a text.
fn write(text: &mut String, typed: &[KeyboardInput], keys: &Menu, most: usize) -> Wrote {
    if keys.device.is_pad() {
        let letters: Vec<char> = LETTERS.chars().collect();
        let nav = keys.nav;
        let turn = nav.down as i32 - nav.up as i32;
        if turn != 0 {
            match text.pop() {
                Some(c) => {
                    let i = letters.iter().position(|l| *l == c).unwrap_or(0) as i32;
                    text.push(letters[(i + turn).rem_euclid(letters.len() as i32) as usize]);
                }
                None => text.push(letters[0]),
            }
        }
        if nav.right && text.chars().count() < most {
            text.push(letters[0]);
        }
        if nav.left {
            text.pop();
        }
        return if nav.accept { Wrote::Done } else if nav.back { Wrote::Left } else { Wrote::On };
    }
    for k in typed.iter().filter(|k| k.state.is_pressed()) {
        match &k.logical_key {
            Key::Enter => return Wrote::Done,
            Key::Escape => return Wrote::Left,
            Key::Backspace => {
                text.pop();
            }
            Key::Space if text.chars().count() < most => text.push(' '),
            Key::Character(s) => {
                for c in s.chars().filter(|c| !c.is_control()) {
                    if text.chars().count() < most {
                        text.extend(c.to_uppercase());
                    }
                }
            }
            _ => {}
        }
    }
    Wrote::On
}

// ---- How it looks -----------------------------------------------------------------------------

/// How strongly one thing is there, and whether it is lit.
struct Pen<'a> {
    stage: &'a Stage,
    keys: Keys<'a>,
    hand: Option<&'a Hand>,
    me: u8,
}

/// Everything flat, for one who looks: plates behind, menus in front.
pub fn show(stage: &Stage, eyes: Eyes, hand: Option<&Hand>, hud: &mut Hud, keys: Keys, hide: impl Fn(&Laid) -> bool) {
    let me = if let Eyes::Player(me) = eyes { me } else { stage.me };
    let pen = Pen { stage, keys, hand, me };
    let laid = lay(stage, eyes);
    let front = hand.and_then(|h| h.menu);
    // (The menu in front lies over those behind it.)
    let mut order: Vec<&Laid> = laid.iter().filter(|p| !hide(p)).collect();
    order.sort_by_key(|p| p.menu.is_some() as u8 + (p.menu.is_some() && p.menu == front) as u8);
    for p in order {
        let age = p.menu.and_then(|m| hand?.ages.get(&m)).copied().unwrap_or(1.0);
        let k = 1.0 - (1.0 - (age / COMES).min(1.0)).powi(3);
        let l = &stage.lives[&p.id];
        if p.kind == Kind::Menu {
            hud.rise();
            let dim = l.node.number("dim") * k;
            if dim > 0.0 && (matches!(eyes, Eyes::Player(_)) || Some(p.id) == front) {
                hud.plate(At::TopLeft, Vec2::splat(-4.0), Vec2::splat(8.0) + hud.area / hud.grow(), Vec3::ZERO, dim, 0.0);
            }
        }
        let p = Laid { from: p.from + Vec2::Y * (1.0 - k) * RISES, ..p.clone() };
        pen.one(&p, l, k, hud);
    }
}

/// Words by the left of their middle line.
fn words(hud: &mut Hud, p: &Laid, off: Vec2, tall: f32, ink: Vec3, a: f32, text: &str, lean: f32) {
    hud.lean(p.at, p.from + off, tall, ink, a, text, false, lean);
}

impl Pen<'_> {
    fn lit(&self, id: Id, part: usize) -> bool {
        self.hand.is_some_and(|h| h.focus == Some((id, part)))
    }
    /// A sprite as large as fits into this square, by the square's middle.
    fn sprite(&self, name: &str, clip: &str, clock: f32, at: At, mid: Vec2, large: f32, a: f32, hud: &mut Hud) {
        let size = picture(self.stage, name);
        if size.x > 0.0 {
            let k = (large / size.max_element()).max(0.01);
            self.pixels(name, clip, clock, (at, mid - size * k * 0.5, k), a, hud);
        }
    }
    fn pixels(&self, name: &str, clip: &str, clock: f32, (at, from, k): (At, Vec2, f32), a: f32, hud: &mut Hud) {
        let Some(s) = self.stage.project.sprites.get(name) else { return };
        let (w, h) = s.size();
        let frame = s.frame(clip, clock);
        let key = crate::shapes::mark(&(&s.inks, s.frames.get(frame)));
        hud.picture(at, from, Vec2::new(w as f32, h as f32) * k, a, key, || Pixels {
            size: UVec2::new(w as u32, h as u32),
            all: (0..w * h).map(|i| s.ink(frame, i % w, i / w).and_then(|i| s.inks.get(i)).map_or([0; 4], |c| [(c.x * 255.0) as u8, (c.y * 255.0) as u8, (c.z * 255.0) as u8, 255])).collect(),
        });
    }

    fn one(&self, p: &Laid, l: &Live, a: f32, hud: &mut Hud) {
        let n = &l.node;
        let (at, from, size) = (p.at, p.from, p.size);
        let full = || l.shown.as_ref().and_then(|s| s.parse().ok()).unwrap_or_else(|| n.number("full")) / n.number("most").max(1e-6);
        let lit = self.lit(p.id, 0) && !matches!(p.kind, Kind::Tabs | Kind::Slots);
        // The face of what can be pressed: brighter when it is lit.
        let face = |hud: &mut Hud, a: f32| {
            let c = light(n.vec("color"));
            hud.plate(at, from, size, if lit { p.accent } else { c }, a * if lit { 0.95 } else { 0.9 }, n.number("round"));
            if lit { DARK } else { light(n.vec("ink")) }
        };
        match n.kind {
            Kind::Label => {
                // Before the first step nobody has said yet what stands for its variables.
                if l.shown.is_none() && n.word("text").contains('{') && self.hand.is_some() {
                    return;
                }
                let text = keyed(said(l, "text"), self.keys);
                let tall = n.number("tall");
                let lean = if p.pile.is_some() { 0.0 } else { share(at).x };
                for (i, line) in text.lines().enumerate() {
                    hud.lean(at, from + Vec2::new(size.x * lean, (i as f32 + 0.5) * tall * LINE), tall, light(n.vec("color")), n.number("cover") * a, line, n.on("loud"), lean);
                }
            }
            Kind::Bar => hud.bar(at, from, size, full(), light(n.vec("color"))),
            Kind::Panel => hud.plate(at, from, size, light(n.vec("color")), n.number("cover") * a, n.number("round")),
            Kind::Picture => {
                let k = n.number("scale");
                let each = (picture(self.stage, n.word("sprite")).x + 1.0) * k;
                for t in 0..times(l) {
                    self.pixels(n.word("sprite"), n.word("clip"), l.clock, (at, from + Vec2::X * t as f32 * each, k), a, hud);
                }
            }
            Kind::Stack | Kind::Menu => {
                if n.number("cover") > 0.0 {
                    hud.plate(at, from, size, light(n.vec("color")), n.number("cover") * a, n.number("round"));
                }
                if !n.word("title").is_empty() {
                    let pad = Pile::of(n).pad;
                    hud.lean(at, from + Vec2::new(size.x * 0.5, pad + TITLE_TALL * 0.55), TITLE_TALL, p.accent, a, n.word("title"), true, 0.5);
                }
            }
            Kind::Button => {
                let on = n.on("on");
                let a = if on { a } else { a * 0.45 };
                let ink = face(hud, a);
                let (tall, text) = (n.number("tall"), keyed(said(l, "text"), self.keys));
                let sign = if n.word("sprite").is_empty() { 0.0 } else { tall * 1.4 + 8.0 };
                let wide = long(&text, tall, false) + sign;
                if sign > 0.0 {
                    self.sprite(n.word("sprite"), "", l.clock, at, from + Vec2::new((size.x - wide) * 0.5 + tall * 0.7, size.y * 0.5), tall * 1.4, a, hud);
                }
                words(hud, p, Vec2::new((size.x + sign) * 0.5, size.y * 0.5), tall, ink, a, &text, 0.5);
            }
            Kind::Switch => {
                let ink = face(hud, a);
                words(hud, p, Vec2::new(AIR, size.y * 0.5), n.number("tall"), ink, a, &keyed(said(l, "text"), self.keys), 0.0);
                let on = n.on("on");
                let knob = from + Vec2::new(size.x - AIR - KNOB.x, (size.y - KNOB.y) * 0.5);
                hud.plate(at, knob, KNOB, if lit { DARK } else if on { p.accent } else { Vec3::splat(0.03) }, a * if on { 1.0 } else { 0.7 }, KNOB.y * 0.5);
                let r = KNOB.y * 0.5 - 3.0;
                hud.disc(at, knob + Vec2::new(if on { KNOB.x - KNOB.y * 0.5 } else { KNOB.y * 0.5 }, KNOB.y * 0.5), r, if on { Vec3::ONE } else { Vec3::splat(0.35) }, a, 0.0);
            }
            Kind::Slider => {
                let ink = face(hud, a);
                let (tall, v) = (n.number("tall"), n.number("value"));
                words(hud, p, Vec2::new(AIR, 4.0 + tall * 0.6), tall, ink, a, &keyed(said(l, "text"), self.keys), 0.0);
                words(hud, p, Vec2::new(size.x - AIR, 4.0 + tall * 0.6), tall, ink, a, &gos_core::value::tidy(v), 1.0);
                let (g, wide) = groove(size);
                let k = ((v - n.number("low")) / (n.number("high") - n.number("low")).max(1e-6)).clamp(0.0, 1.0);
                const THICK: f32 = 5.0;
                hud.plate(at, from + g - Vec2::Y * THICK * 0.5, Vec2::new(wide, THICK), Vec3::splat(0.02), a * 0.8, 2.5);
                hud.plate(at, from + g - Vec2::Y * THICK * 0.5, Vec2::new(wide * k, THICK), if lit { DARK } else { p.accent }, a, 2.5);
                hud.disc(at, from + g + Vec2::X * wide * k, 8.0, Vec3::ONE, a, 0.0);
            }
            Kind::Field => {
                let ink = face(hud, a);
                let typing = self.hand.filter(|_| lit).and_then(|h| h.typing.as_ref());
                let (text, a) = match typing {
                    Some(t) => (format!("{t}_"), a),
                    None if n.word("value").is_empty() => (n.text("text"), a * 0.55),
                    None => (n.text("value"), a),
                };
                hud.plate(at, from + Vec2::new(AIR * 0.6, size.y - 7.0), Vec2::new(size.x - AIR * 1.2, 2.0), ink, a * 0.6, 1.0);
                words(hud, p, Vec2::new(AIR, size.y * 0.5 - 1.0), n.number("tall"), ink, a, &text, 0.0);
            }
            Kind::Tabs => {
                let one = n.vec("measure").truncate();
                let open = n.number("at") as usize;
                for (i, item) in entries(n.word("items")).into_iter().enumerate() {
                    let (lit, on) = (self.lit(p.id, i), open == i + 1);
                    let off = Vec2::X * one.x * i as f32;
                    hud.plate(at, from + off, one - Vec2::X * 4.0, if on { p.accent } else { light(n.vec("color")) }, a * if on || lit { 0.95 } else { 0.6 }, n.number("round"));
                    if lit && !on {
                        hud.rim(at, from + off, one - Vec2::X * 4.0, p.accent, a, n.number("round"), 2.0);
                    }
                    words(hud, p, off + Vec2::new(one.x * 0.5 - 2.0, one.y * 0.5), n.number("tall").min(one.y * 0.6), if on { DARK } else { light(n.vec("ink")) }, a, item, 0.5);
                }
            }
            Kind::Slots => {
                let each = n.number("large");
                let text = said(l, "items");
                let items = entries(text);
                for (i, off) in slot_places(n) {
                    let chosen = n.number("at") as usize == i + 1;
                    hud.plate(at, from + off, Vec2::splat(each), light(n.vec("color")), a * 0.85, n.number("round"));
                    hud.rim(at, from + off, Vec2::splat(each), Vec3::splat(0.5), a * 0.22, n.number("round"), 1.5);
                    if let Some(item) = items.get(i).filter(|s| !s.is_empty()) {
                        // (What has a minus in front is there, but faint.)
                        let (item, a) = item.strip_prefix('-').map_or((*item, a), |s| (s.trim(), a * FAINT));
                        let item = &item;
                        let (name, many) = item.split_once('*').map_or((*item, ""), |(a, b)| (a.trim(), b.trim()));
                        if self.stage.project.sprites.contains_key(name) {
                            self.sprite(name, "", l.clock, at, from + off + each * 0.5, each * 0.72, a, hud);
                        } else {
                            words(hud, p, off + each * 0.5, (each * 0.8 / long(name, 1.0, false).max(0.1)).min(each * 0.4), light(n.vec("ink")), a, name, 0.5);
                        }
                        if !many.is_empty() {
                            words(hud, p, off + Vec2::new(each - 5.0, each - 10.0), n.number("tall").min(each * 0.34), light(n.vec("ink")), a, many, 1.0);
                        }
                    }
                    if chosen || self.lit(p.id, i) {
                        hud.rim(at, from + off, Vec2::splat(each), p.accent, a, n.number("round"), 3.0);
                    }
                }
            }
            Kind::Dial => {
                let r = size.x * 0.5;
                let thick = n.number("thick").min(r);
                hud.disc(at, from + r, r, DARK, a * 0.6, thick);
                /// Pieces the ring is made of.
                const PIECES: usize = 48;
                let k = full();
                let k = if k.is_finite() { k.clamp(0.0, 1.0) } else { 0.0 };
                let mid = r - thick * 0.5;
                let piece = Vec2::new(std::f32::consts::TAU * r / PIECES as f32 + 0.6, thick - 2.0);
                for i in 0..(k * PIECES as f32).round() as usize {
                    let turn = (i as f32 + 0.5) / PIECES as f32 * std::f32::consts::TAU;
                    hud.tick(at, from + r + Vec2::new(turn.sin(), -turn.cos()) * mid, piece, light(n.vec("color")), a, turn);
                }
                if !n.word("sprite").is_empty() {
                    self.sprite(n.word("sprite"), "", l.clock, at, from + r, (r - thick) * 1.35, a, hud);
                }
            }
            Kind::Radar => self.radar(p, n, a, hud),
            _ => {}
        }
        // The light goes from one to the next.
        if p.menu.is_some() && lit && let Some((from, size)) = self.hand.and_then(|h| h.glide) {
            hud.rim(at, from - 3.0, size + 6.0, p.accent, a, n.number("round") + 3.0, 2.0);
        }
    }

    fn radar(&self, p: &Laid, n: &Node, a: f32, hud: &mut Hud) {
        let round = n.number("round").min(p.size.min_element() * 0.5);
        hud.plate(p.at, p.from, p.size, light(n.vec("color")), n.number("cover") * a, round);
        hud.rim(p.at, p.from, p.size, Vec3::splat(0.4), a * 0.5, round, 2.0);
        let mid = p.from + p.size * 0.5;
        let me = self.stage.person(self.me).and_then(|w| self.stage.lives.get(&w.node)).map(|l| l.spot);
        let here = me.map_or(Vec3::ZERO, |s| s.at);
        let side = self.stage.flat;
        let ahead = me.filter(|_| n.on("turns") && !side).map_or(Vec3::NEG_Z, |s| s.ahead());
        let turn = Vec2::new(ahead.x, ahead.z).normalize_or(Vec2::NEG_Y);
        let half = p.size * 0.5 - 6.0;
        let k = half.min_element() / n.number("reach").max(0.1);
        for part in n.text("groups").split('|') {
            let Some((group, ink)) = part.trim().rsplit_once(' ') else { continue };
            let ink = light(color(ink).unwrap_or(Vec3::ONE));
            for id in self.stage.grouped(group.trim()) {
                let Some(l) = self.stage.lives.get(id).filter(|l| !l.node.hidden) else { continue };
                let d = l.spot.at - here;
                let off = if side { Vec2::new(d.x, -d.y) } else {
                    let d = Vec2::new(d.x, d.z);
                    Vec2::new(turn.perp().dot(d), -turn.dot(d))
                } * k;
                let inside = off.x.abs() < half.x && off.y.abs() < half.y && (round < p.size.min_element() * 0.45 || off.length() < half.min_element());
                if inside {
                    hud.disc(p.at, mid + off, 4.0, ink, a, 0.0);
                }
            }
        }
        if me.is_some() {
            hud.diamond(p.at, mid, 5.0, Vec3::ONE, a);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oz_input::nav::Direction;
    use gos_core::{project::Project, scene::Scene, script::Engine};
    use std::{collections::BTreeMap, sync::Arc};

    fn screen() -> Engine {
        let mut s = Scene::new(Node::new(Kind::Group, "Top"));
        let m = s.add(1, Node::new(Kind::Menu, "Menu").with("anchor", "middle").with("offset", [0.0, 0.0, 0.0]).with("title", "MENU"));
        s.add(m, Node::new(Kind::Button, "One").with("text", "ONE"));
        s.add(m, Node::new(Kind::Button, "Off").with("on", false));
        s.add(m, Node::new(Kind::Slider, "Loud"));
        s.add(m, Node::new(Kind::Field, "Name"));
        let rows = s.add(m, Node::new(Kind::Stack, "Rows").with("way", "rows").with("columns", 2.0).with("cover", 0.0));
        for i in 0..4 {
            s.add(rows, Node::new(Kind::Button, format!("Cell {i}")));
        }
        let mut p = Project::fresh("TRY");
        p.scenes.insert("menu".into(), s);
        let mut e = Engine::new(Arc::new(p), 1, BTreeMap::new());
        e.open("menu");
        e
    }
    fn way(d: Direction) -> Menu {
        let mut m = Menu::default();
        m.nav.press(d);
        m
    }
    fn lit(h: &Hand, e: &Engine) -> String {
        h.focus.map(|f| e.stage().lives[&f.0].node.name.clone()).unwrap_or_default()
    }

    #[test]
    fn everything_in_a_menu_lies_in_it_and_nothing_on_another() {
        let e = screen();
        let all = lay(&e.stage(), Eyes::Player(0));
        assert_eq!(all.len(), 10);
        let whole = &all[0];
        assert!((whole.on(Vec2::new(1280.0, 720.0)) + whole.size * 0.5 - Vec2::new(640.0, 360.0)).length() < 0.1);
        for a in &all[1..] {
            assert!(a.from.cmpge(whole.from).all() && (a.from + a.size).cmple(whole.from + whole.size + 0.1).all(), "{:?}", a.kind);
            for b in all[1..].iter().filter(|b| b.id != a.id && b.pile == a.pile) {
                assert!((a.from + a.size).cmple(b.from).any() || (b.from + b.size).cmple(a.from).any(), "{a:?} {b:?}");
            }
        }
    }

    /// A game of building: a hotbar and a button on the screen, no menu.
    #[test]
    fn a_pointer_clicks_what_lies_on_the_screen_by_itself() {
        let mut s = Scene::new(Node::new(Kind::Group, "Top"));
        s.add(1, Node::new(Kind::Slots, "Bar").with("quick", true).with("many", 4.0).with("columns", 4.0).with("large", 50.0).with("gap", 0.0).with("offset", [0.0; 3]));
        s.add(1, Node::new(Kind::Button, "Go").with("offset", [0.0, 100.0, 0.0]));
        let mut p = Project::fresh("TRY");
        p.scripts.insert("top".into(), "looked, chose, went = 0, 0, 0\nfunction start() local b = self:find('Bar') b:on('look', function(i) looked = i end) b:on('choose', function(i) chose = i end) self:find('Go'):on('press', function() went += 1 end) end".into());
        s.nodes[0].script = "top".into();
        p.scenes.insert("menu".into(), s);
        let mut e = Engine::new(Arc::new(p), 1, BTreeMap::new());
        e.open("menu");
        let hud = Hud::blank(Vec2::new(1280.0, 720.0));
        let mut h = Hand { points: true, ..Hand::default() };
        let mut go = |h: &mut Hand, x: f32, y: f32, clicked: bool| {
            let done = h.handle(&e.stage(), 0, &Menu::default(), Touch { mouse: Some(Vec2::new(x, y)), clicked, ..Touch::default() }, &hud, 0.02);
            done.0.into_iter().for_each(|(id, v)| e.handle(id, v, 0));
            e.step();
            let all = e.variables(1);
            ["looked", "chose", "went"].map(|n| all.iter().find(|v| v.0 == n).map_or(String::new(), |v| v.1.clone())).join(" ")
        };
        assert_eq!(go(&mut h, 125.0, 25.0, false), "3 0 0");
        assert!(h.covered);
        assert_eq!(go(&mut h, 125.0, 25.0, true), "3 3 0");
        assert_eq!(go(&mut h, 60.0, 115.0, true), "3 3 1");
        assert_eq!(go(&mut h, 600.0, 500.0, true), "3 3 1");
        assert!(!h.covered, "there it points into the world");
        h.points = false;
        assert_eq!(go(&mut h, 60.0, 115.0, true), "3 3 1", "a head that is turned with the mouse clicks nothing");
    }

    #[test]
    fn a_controller_reaches_everything_and_comes_around() {
        let (e, mut h, hud) = (screen(), Hand::default(), Hud::default());
        let go = |h: &mut Hand, m: Menu| h.handle(&e.stage(), 0, &m, Touch::default(), &hud, 0.02);
        go(&mut h, Menu::default());
        assert_eq!(lit(&h, &e), "One");
        let mut seen = Vec::new();
        for _ in 0..5 {
            go(&mut h, way(Direction::Down));
            seen.push(lit(&h, &e));
        }
        assert_eq!(seen, ["Loud", "Name", "Cell 0", "Cell 2", "One"], "what cannot be pressed is passed over");
        go(&mut h, way(Direction::Down));
        let (told, _) = go(&mut h, way(Direction::Right));
        assert_eq!(told[0].1, Value::Number(6.0), "a slider goes up");
        go(&mut h, way(Direction::Down));
        go(&mut h, way(Direction::Down));
        go(&mut h, way(Direction::Right));
        assert_eq!(lit(&h, &e), "Cell 1");
        let mut m = Menu::default();
        m.nav.accept = true;
        let (told, came) = go(&mut h, m);
        assert_eq!((told.len(), came), (1, Came::Taken));
        let mut m = Menu::default();
        m.nav.back = true;
        assert_eq!(go(&mut h, m).0, vec![(h.menu.unwrap(), Value::Flag(false))]);
    }
}
