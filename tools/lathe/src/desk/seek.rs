//! One box that finds everything: what can be done, everything on the shelves, every node of every
//! scene, functions of scripts and pages of the manual. And: where something is used. The names of
//! Godot find what does the same here.

use super::parts::{self, Tip};
use super::{Desk, SPACES, Space, icons::{self, Icon}, theme::{self, DIM, HOT, INK}};
use bevy_egui::egui::{self, Align2, Key as K, Modifiers as M, vec2};
use oz_lathe::{book, guide, doc::Shelf, kinds::Kind, project::Project, scene::Id, script::facts, value::Value};
use std::sync::Arc;

/// One sort of thing only.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scope {
    /// All there is.
    #[default]
    All,
    /// What can be done.
    Deeds,
    /// What is on the shelves.
    Things,
    /// Nodes in scenes.
    Nodes,
    /// Scripts and what is in them.
    Scripts,
    /// The manual.
    Manual,
}

impl Scope {
    const ALL: [Self; 6] = [Self::All, Self::Deeds, Self::Things, Self::Nodes, Self::Scripts, Self::Manual];
    const NAMES: [&str; 6] = ["Everything", "To do", "Things", "Nodes", "Scripts", "Manual"];
    /// Whether that is of this sort.
    fn has(self, act: &Act) -> bool {
        match self {
            Self::All => true,
            Self::Deeds => matches!(act, Act::Do(_) | Act::Go(_)),
            Self::Things => matches!(act, Act::Open(..)),
            Self::Nodes => matches!(act, Act::Node(..)),
            Self::Scripts => matches!(act, Act::Line(..) | Act::Open(Shelf::Scripts, _)),
            Self::Manual => matches!(act, Act::Page(_)),
        }
    }
}

/// The box, while it is open.
#[derive(Default)]
pub struct Seek {
    words: String,
    at: usize,
    /// Not everything, but where this is used.
    uses: Option<(Shelf, String)>,
    /// Only what is on this shelf.
    only: Option<Shelf>,
    scope: Scope,
    /// Rows the wheel has turned that are no whole one yet.
    rolled: f32,
    /// All there is, as long as the project is the same.
    all: Option<(Arc<Project>, Vec<Found>)>,
}

/// One thing that can be found.
#[derive(Clone)]
pub struct Found {
    /// Its name.
    pub word: String,
    /// Where it is, or its key.
    pub home: String,
    /// What it is, in a line.
    pub brief: String,
    /// Other words that lead to it.
    also: String,
    pub icon: Icon,
    act: Act,
}

impl Found {
    fn new(word: impl Into<String>, home: impl Into<String>, icon: Icon, act: Act) -> Self {
        Self { word: word.into(), home: home.into(), brief: String::new(), also: String::new(), icon, act }
    }
    fn told(self, brief: impl Into<String>, also: impl Into<String>) -> Self {
        Self { brief: brief.into(), also: also.into().to_lowercase(), ..self }
    }
    /// The page of the manual, if it is one.
    pub fn page(&self) -> Option<&str> {
        if let Act::Page(p) = &self.act { Some(p) } else { None }
    }
    /// How well it fits; less is better. What is said about it counts for less than its name.
    fn fits(&self, low: &str) -> Option<u8> {
        /// A word this long is worth looking for in what is said.
        const LONG: usize = 4;
        let name = worth(&self.word, &self.home, low);
        let other = || {
            let words = || self.also.split([' ', ',', '/', '.', '$']).filter(|w| !w.is_empty());
            if words().any(|w| w == low) || self.also == low {
                return Some(1);
            }
            // (What every node of a kind is said to be would find all of them.)
            let brief = if matches!(self.act, Act::Node(..)) { String::new() } else { self.brief.to_lowercase() };
            let whole = format!("{} {} {brief}", self.word.to_lowercase(), self.also);
            let all = |long: usize| low.split_whitespace().all(|l| l.len() >= long && whole.contains(l));
            if low.len() > 2 && (words().any(|w| w.starts_with(low)) || low.contains(' ') && all(2)) {
                return Some(2);
            }
            all(LONG).then_some(4)
        };
        match name {
            Some(n) if n <= 1 => Some(n),
            n => n.into_iter().chain(other()).min(),
        }
    }
}

/// What fits best, the best first.
pub fn best<'a>(all: &'a [Found], low: &str, scope: Scope, many: usize) -> Vec<&'a Found> {
    let mut list: Vec<(u8, &Found)> = all.iter().filter(|f| scope.has(&f.act)).filter_map(|f| Some((f.fits(low)?, f))).collect();
    // (Of two that fit as well: what is in the game before the manual, and the shorter name.)
    list.sort_by_key(|(n, f)| (*n, f.page().is_some_and(|p| guide::chapter(p).is_none()), f.word.len() * usize::from(!low.is_empty())));
    list.into_iter().take(many).map(|f| f.1).collect()
}

/// The manual: its chapters, every node and every function. Made once.
pub fn manual() -> &'static [Found] {
    static ALL: std::sync::OnceLock<Vec<Found>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        let mut out: Vec<Found> = guide::CHAPTERS.iter().map(|c| Found::new(c.title, "guide", Icon::Help, Act::Page(c.title.into())).told(c.brief, c.also)).collect();
        out.extend(Kind::ALL.iter().map(|k| k.facts()).zip(Kind::ALL).map(|(f, k)| Found::new(f.name, "node", Icon::Kind(*k), Act::Page(f.name.into())).told(f.about.lines().next().unwrap_or(""), f.godot)));
        let mut had = std::collections::HashSet::new();
        for e in book::entries().iter().filter(|e| e.what != book::What::Kind && !e.name.is_empty()) {
            let word = if e.home.is_empty() { e.name.clone() } else { format!("{}.{}", e.home, e.name) };
            if !had.insert(word.clone()) {
                continue;
            }
            let godot = guide::GODOT_WORDS.iter().filter(|g| g.1 == word).map(|g| g.0).collect::<Vec<_>>().join(", ");
            let sort = match e.what {
                book::What::Property => "property",
                book::What::Signal => "signal",
                book::What::Field => "value",
                _ => "function",
            };
            out.push(Found::new(word.clone(), sort, Icon::Help, Act::Page(word)).told(e.brief().replace('`', ""), godot));
        }
        out
    })
}

#[derive(Clone)]
enum Act {
    Do(fn(&mut Desk)),
    Go(Space),
    Open(Shelf, String),
    Node(String, Id),
    Line(String, usize),
    Page(String),
}

/// How well something fits what was typed; less is better.
fn worth(name: &str, home: &str, low: &str) -> Option<u8> {
    let n = name.to_lowercase();
    if n.starts_with(low) {
        return Some(0);
    }
    if n.split([' ', '_', '.', ':']).any(|w| w.starts_with(low)) {
        return Some(1);
    }
    if n.contains(low) {
        return Some(2);
    }
    // Every word of it somewhere, in its name or where it is.
    let whole = format!("{n} {}", home.to_lowercase());
    if low.split_whitespace().all(|w| whole.contains(w)) {
        return Some(3);
    }
    let mut left = low.chars().peekable();
    n.chars().for_each(|c| { left.next_if_eq(&c); });
    left.peek().is_none().then_some(4)
}

/// What stands about the places one comes from.
const WAS: &str = "You were here a moment ago";

/// Everything of a project, and of the program.
fn everything(p: &Project) -> Vec<Found> {
    let mut out: Vec<Found> = super::keys::deeds().map(|(w, k, i, f)| Found::new(w, k, i, Act::Do(f))).collect();
    out.extend(SPACES.iter().map(|(s, w, about)| Found::new(*w, "workspace", space_icon(*s), Act::Go(*s)).told(*about, "")));
    for shelf in Shelf::ALL {
        out.extend(p.names(shelf).into_iter().map(|n| Found::new(n.clone(), shelf.one(), Icon::Shelf(shelf), Act::Open(shelf, n)).told(format!("Opens this {}", shelf.one()), "")));
    }
    for (scene, s) in &p.scenes {
        // (The way to it says which of many trees it is.)
        let home = |n: &oz_lathe::scene::Node| s.node(n.parent).filter(|p| p.parent != 0).map_or(scene.clone(), |p| format!("{scene} > {}", p.name));
        out.extend(s.nodes.iter().map(|n| {
            let f = n.kind.facts();
            Found::new(n.name.clone(), home(n), Icon::Kind(n.kind), Act::Node(scene.clone(), n.id)).told(format!("{}: {}", f.name, f.about.lines().next().unwrap_or("")), format!("{} {} {}", f.name, f.godot, n.script))
        }));
    }
    for (name, words) in &p.scripts {
        let f = facts(words);
        out.extend(f.functions.iter().chain(&f.helpers).map(|(n, args, about, line)| Found::new(format!("{n}({args})"), format!("{name}:{line}"), Icon::Shelf(Shelf::Scripts), Act::Line(name.clone(), *line)).told(about.lines().next().unwrap_or(""), "")));
    }
    out.extend_from_slice(manual());
    out
}

/// The picture of a workspace.
pub fn space_icon(space: Space) -> Icon {
    match space {
        Space::Bench(s) => Icon::Shelf(s),
        Space::Scene => Icon::Shelf(Shelf::Scenes),
        Space::Game => Icon::Game,
        Space::Help => Icon::Help,
    }
}

/// Every place in a project where something from a shelf is used.
fn users(p: &Project, shelf: Shelf, name: &str) -> Vec<Found> {
    let mut out = Vec::new();
    for (scene, s) in &p.scenes {
        for n in &s.nodes {
            let by_script = shelf == Shelf::Scripts && n.script == name;
            // (A property may be meant for another shelf and have the same word in it: its name says.)
            let word = shelf.folder().trim_end_matches('s');
            let by_prop = n.props.iter().any(|(k, v)| matches!(v, Value::Text(t) if t == name) && (k.contains(word) || k == "player" || word == "tile" && k == "tiles"));
            let by_var = n.vars.values().any(|v| matches!(v, Value::Text(t) if t == name));
            if by_script || by_prop || by_var {
                out.push(Found::new(n.name.clone(), format!("{} in {scene}", n.kind.facts().name), Icon::Kind(n.kind), Act::Node(scene.clone(), n.id)));
            }
        }
    }
    for (set, t) in p.tiles.iter().flat_map(|(set, all)| all.tiles.iter().map(move |t| (set, t))) {
        if shelf == Shelf::Models && t.model == name || shelf == Shelf::Sprites && t.sprite == name {
            out.push(Found::new(t.name.clone(), format!("a tile of {set}"), Icon::Shelf(Shelf::Tiles), Act::Open(Shelf::Tiles, set.clone())));
        }
    }
    for (script, words) in &p.scripts {
        for (i, l) in words.lines().enumerate().filter(|(_, l)| l.contains(&format!("\"{name}\"")) || l.contains(&format!("'{name}'"))) {
            out.push(Found::new(l.trim().to_string(), format!("{script}:{}", i + 1), Icon::Shelf(Shelf::Scripts), Act::Line(script.clone(), i + 1)));
        }
    }
    out
}

impl Seek {
    /// On to the next sort of thing, or back.
    fn turn(&mut self, by: i32) {
        let at = Scope::ALL.iter().position(|o| *o == self.scope).unwrap_or(0) as i32;
        self.scope = Scope::ALL[(at + by).rem_euclid(Scope::ALL.len() as i32) as usize];
        self.at = 0;
    }
}

impl Desk {
    /// Another sort of thing in the box, by the bumpers of a pad.
    pub(super) fn seek_turn(&mut self, by: i32) {
        if let Some(s) = self.seek.as_mut().filter(|s| s.uses.is_none() && s.only.is_none()) {
            s.turn(by);
        }
    }
    /// Opens the box.
    pub(super) fn seek(&mut self) {
        self.seek = Some(Seek::default());
        self.pad.ask();
    }
    /// Opens it for the places where something is used.
    pub(super) fn seek_uses(&mut self, shelf: Shelf, name: &str) {
        self.seek = Some(Seek { uses: Some((shelf, name.into())), ..Seek::default() });
    }

    /// Opens it for one shelf.
    pub(super) fn seek_shelf(&mut self, shelf: Shelf) {
        self.seek = Some(Seek { only: Some(shelf), ..Seek::default() });
        self.pad.ask();
    }

    /// The places one was at last, the newest first.
    fn recent(&self) -> Vec<Found> {
        /// So many.
        const LAST: usize = 5;
        let mut out: Vec<Found> = Vec::new();
        for (space, what) in self.tabs.last() {
            let act = match space {
                Space::Scene => Act::Open(Shelf::Scenes, what.clone()),
                Space::Bench(s) => Act::Open(*s, what.clone()),
                Space::Help => Act::Page(what.clone()),
                Space::Game => continue,
            };
            let there = match &act {
                Act::Open(s, n) => self.project.names(*s).contains(n),
                _ => true,
            };
            let word = if *space == Space::Help { super::help::title(what) } else { what.clone() };
            if there && (*space, what.as_str()) != (self.space, self.place_now().1.as_str()) && !out.iter().any(|f| f.word == word) {
                out.push(Found::new(word, "a moment ago", space_icon(*space), act).told(WAS, ""));
            }
            if out.len() == LAST {
                break;
            }
        }
        out
    }

    pub(super) fn seek_box(&mut self, ctx: &egui::Context) {
        const WIDE: f32 = 680.0;
        /// So many are seen at once, and so many can be gone through.
        const ROWS: usize = 14;
        /// Fewer while the keys of a pad stand below.
        const FEWER: usize = 9;
        const MANY: usize = 120;
        const ROW: f32 = 28.0;
        let Some(mut s) = self.seek.take() else { return };
        let seen = if self.pad.typing { FEWER } else { ROWS };
        if s.all.as_ref().is_none_or(|a| !Arc::ptr_eq(&a.0, &self.project)) {
            let all = s.uses.as_ref().map_or_else(|| {
                let mut all = if s.only.is_none() { self.recent() } else { Vec::new() };
                all.extend(everything(&self.project));
                all
            }, |(shelf, name)| users(&self.project, *shelf, name));
            s.all = Some((self.project.clone(), all));
        }
        let hit = |k| ctx.input_mut(|i| i.count_and_consume_key(M::NONE, k) > 0);
        let whole = s.uses.is_none() && s.only.is_none();
        let turn = i32::from(hit(K::Tab)) - i32::from(ctx.input_mut(|i| i.consume_key(M::SHIFT, K::Tab)));
        if whole && turn != 0 {
            s.turn(turn);
        }
        let low = s.words.trim().to_lowercase();
        let all: Vec<Found> = Vec::new();
        let all = s.all.as_ref().map_or(&all, |a| &a.1);
        let list = match s.only {
            Some(o) => best(all, &low, Scope::Things, usize::MAX).into_iter().filter(|f| matches!(&f.act, Act::Open(shelf, _) if *shelf == o)).take(MANY).collect(),
            // (Where one was is only of use before one knows what to look for.)
            None => best(if low.is_empty() { all } else { &all[all.iter().take_while(|f| f.brief == WAS).count()..] }, &low, s.scope, MANY),
        };
        let many = list.len().max(1);
        if hit(K::ArrowDown) {
            s.at = (s.at + 1) % many;
        }
        if hit(K::ArrowUp) {
            s.at = (s.at + many - 1) % many;
        }
        // (A notch of a wheel is three rows; a touchpad and a stick say it in points.)
        s.rolled += ctx.input(|i| i.events.iter().map(|e| match e {
            egui::Event::MouseWheel { delta, unit: egui::MouseWheelUnit::Point, .. } => delta.y / ROW,
            egui::Event::MouseWheel { delta, .. } => delta.y * 3.0,
            _ => 0.0,
        }).sum::<f32>());
        let whole_rows = s.rolled.trunc();
        s.rolled -= whole_rows;
        let page = i32::from(hit(K::PageDown)) - i32::from(hit(K::PageUp));
        let by = page * seen as i32 - whole_rows as i32;
        s.at = (s.at.min(many - 1) as i32 + by).clamp(0, many as i32 - 1) as usize;
        let mut take = hit(K::Enter).then_some(s.at);
        let mut shut = hit(K::Escape);
        let mut fresh = false;
        let r = egui::Area::new("seek all".into()).order(egui::Order::Foreground).anchor(Align2::CENTER_TOP, [0.0, 80.0]).show(ctx, |ui| {
            parts::card().inner_margin(10).show(ui, |ui| {
                ui.set_width(WIDE);
                if let Some((_, name)) = &s.uses {
                    theme::head(ui, &format!("Where {} is used", theme::nice(name)));
                }
                let r = ui.add(theme::line(&mut s.words, &s.only.map_or("Find anything: a thing, a node, what to do, how something is done".to_string(), |o| format!("Which {}?", o.one()))).finds());
                r.request_focus();
                // (Tab goes to the next sort of thing here, not to the next field.)
                ui.memory_mut(|m| m.set_focus_lock_filter(r.id, egui::EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true }));
                fresh = r.changed();
                if whole {
                    ui.add_space(5.0);
                    let now = Scope::ALL.iter().position(|o| *o == s.scope).unwrap_or(0);
                    if let Some(i) = parts::segments(ui, now, &Scope::NAMES) {
                        (s.scope, s.at) = (Scope::ALL[i], 0);
                    }
                }
                ui.add_space(5.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                // (The list stays as tall as it was: nothing jumps while one types.)
                let (area, _) = ui.allocate_exact_size(vec2(WIDE, ROW * if whole { seen } else { list.len().clamp(1, seen) } as f32), egui::Sense::hover());
                let from = s.at.saturating_sub(seen - 1);
                for (row, (i, f)) in list.iter().enumerate().skip(from).take(seen).enumerate() {
                    let rect = egui::Rect::from_min_size(area.min + vec2(0.0, ROW * row as f32), vec2(WIDE, ROW));
                    let r = ui.interact(rect, r.id.with(("row", row)), egui::Sense::click());
                    let on = i == s.at;
                    if on || r.hovered() {
                        if on { parts::glow(ui.painter(), rect, 5.0, 0.0) } else { ui.painter().rect_filled(rect, 5.0, theme::OVER); }
                    }
                    let p = ui.painter().with_clip_rect(rect);
                    icons::draw(&p, f.icon, rect.left_center() + vec2(14.0, 0.0), 14.0, if on { HOT } else { DIM });
                    let home = p.text(rect.right_center() - vec2(8.0, 0.0), Align2::RIGHT_CENTER, &f.home, egui::FontId::proportional(12.0), DIM);
                    p.with_clip_rect(rect.with_max_x(home.left() - 8.0)).text(rect.left_center() + vec2(30.0, 0.0), Align2::LEFT_CENTER, &f.word, egui::FontId::proportional(14.0), if on { HOT } else { INK });
                    if r.clicked() {
                        take = Some(i);
                    }
                }
                if list.is_empty() {
                    let words = if s.uses.is_some() { "Nowhere" } else if s.scope == Scope::All { "There is nothing like that. Try another word, or only a part of it" } else { "There is nothing like that here. Tab looks elsewhere" };
                    ui.painter().text(area.left_top() + vec2(10.0, ROW * 0.5), Align2::LEFT_CENTER, words, egui::FontId::proportional(14.0), DIM);
                }
                // What the lit one is, and what the keys do.
                ui.add_space(6.0);
                let (foot, _) = ui.allocate_exact_size(vec2(WIDE, 24.0), egui::Sense::hover());
                ui.painter().hline(foot.x_range(), foot.top(), egui::Stroke::new(1.0, theme::EDGE));
                let keys = ui.painter().text(foot.right_center() + vec2(-6.0, 3.0), Align2::RIGHT_CENTER, if whole { "Enter opens    Tab only one sort" } else { "Enter opens" }, egui::FontId::proportional(12.0), theme::FAINT);
                let brief = list.get(s.at).map_or("", |f| f.brief.as_str());
                ui.painter().with_clip_rect(foot.with_max_x(keys.left() - 12.0)).text(foot.left_center() + vec2(8.0, 3.0), Align2::LEFT_CENTER, brief, egui::FontId::proportional(13.0), theme::SOFT);
            });
        });
        if fresh {
            s.at = 0;
        }
        shut |= ctx.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !r.response.rect.contains(p)));
        match take.and_then(|i| list.get(i)).map(|f| f.act.clone()) {
            Some(act) => {
                ctx.memory_mut(|m| m.stop_text_input());
                match act {
                    Act::Do(f) => f(self),
                    Act::Go(space) => self.space = space,
                    Act::Open(shelf, name) => self.show(shelf, &name),
                    Act::Node(scene, id) => {
                        self.show(Shelf::Scenes, &scene);
                        self.chosen = vec![id];
                        self.staged();
                        self.find_chosen();
                    }
                    Act::Line(script, line) => self.go_to(&script, line),
                    Act::Page(what) => self.explain(&what),
                }
            }
            None if !shut => self.seek = Some(s),
            None => {}
        }
    }

    // ---- Versions ----

    /// Keeps the game as it is now, beside what is worked on.
    pub(super) fn keep_version(&mut self) {
        self.settle(false);
        let Some(home) = self.folder.as_ref().map(|f| f.join(VERSIONS)) else { return };
        let n = versions(&home).first().map_or(0, |v| v.0) + 1;
        match self.project.save(&home.join(n.to_string())) {
            Ok(()) => self.say(format!("Version {n} is kept"), false),
            Err(e) => self.say(format!("Could not keep it: {e}"), true),
        }
    }
    /// The kept versions, in the menu of the game.
    pub(super) fn versions_menu(&mut self, ui: &mut egui::Ui) {
        let Some(home) = self.folder.as_ref().map(|f| f.join(VERSIONS)) else { return };
        if parts::act(ui, "Keep this version").tip("As it is now, to come back to whatever happens later").clicked() {
            self.keep_version();
        }
        let all = versions(&home);
        if all.is_empty() {
            return;
        }
        parts::more(ui, "Back to a version", |ui| {
            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| for (n, age) in all {
                if parts::act(ui, format!("Version {n}   {age}")).tip("What there is now is kept as a version first").clicked() {
                    self.back_to(n);
                    ui.close();
                }
            });
        });
    }
    /// The game is as it was then. What it was until now is kept as well.
    fn back_to(&mut self, n: u32) {
        let Some(folder) = self.folder.clone() else { return };
        match Project::load(&folder.join(VERSIONS).join(n.to_string())) {
            Ok((p, wrong)) if wrong.is_empty() => {
                self.keep_version();
                if p.save(&folder).is_ok() {
                    self.load(folder);
                    self.say(format!("This is version {n}"), false);
                }
            }
            Ok((_, wrong)) => self.say(format!("That version cannot be read: {}", wrong.join(", ")), true),
            Err(e) => self.say(format!("That version cannot be read: {e}"), true),
        }
    }

    // ---- How fast it runs ----

    /// A small sheet over the running game: how long a picture takes, and what for.
    pub(super) fn numbers(&self, painter: &egui::Painter) {
        /// A picture must be ready in so many thousandths of a second for sixty of them.
        const DUE: f32 = 1000.0 / 60.0;
        let Some(s) = self.session.as_ref().filter(|_| self.cost.on) else { return };
        let at = self.pane.left_top() + vec2(10.0, 10.0);
        let sheet = egui::Rect::from_min_size(at, vec2(238.0, 118.0));
        painter.rect_filled(sheet, 6.0, egui::Color32::from_black_alpha(190));
        let mean = self.cost.frames.iter().sum::<f32>() / self.cost.frames.len().max(1) as f32;
        let worst = self.cost.frames.iter().copied().fold(0.0, f32::max);
        let lines = [
            format!("{:.0} pictures a second", 1.0 / mean.max(1e-4)),
            format!("{:.1} ms EACH, THE SLOWEST {:.1}", mean * 1000.0, worst * 1000.0),
            format!("GAME {:.2} ms   DRAWING {:.2} ms", self.cost.step, self.cost.show),
            format!("{} nodes", s.engine.stage().lives.len()),
        ];
        for (i, l) in lines.iter().enumerate() {
            painter.text(at + vec2(10.0, 13.0 + i as f32 * 16.0), Align2::LEFT_CENTER, l, theme::heavy(if i == 0 { 13.0 } else { 11.5 }), if i == 0 { HOT } else { INK });
        }
        // The last pictures, one line each: the line across is where sixty a second end.
        let floor = sheet.bottom() - 6.0;
        let tall = |ms: f32| (ms / DUE * 16.0).min(36.0);
        for (i, f) in self.cost.frames.iter().enumerate() {
            let ms = f * 1000.0;
            painter.vline(at.x + 9.0 + i as f32 * 2.0, (floor - tall(ms))..=floor, egui::Stroke::new(1.5, if ms > DUE * 1.15 { theme::BAD } else { theme::GO }));
        }
        painter.hline((sheet.left() + 8.0)..=(sheet.right() - 8.0), floor - tall(DUE), egui::Stroke::new(1.0, DIM));
    }
}

/// What a picture of the running game costs.
#[derive(Default)]
pub struct Cost {
    /// It is shown.
    pub on: bool,
    /// Seconds each of the last pictures took.
    pub frames: std::collections::VecDeque<f32>,
    /// Thousandths of a second for the game itself, and for drawing it.
    pub step: f32,
    pub show: f32,
}

/// Where the desk's own time goes: with `LATHE_COST` set, the mean of each part is written out
/// every few seconds. For whoever makes the desk quicker.
#[derive(Default)]
pub struct Parts {
    on: Option<bool>,
    all: std::collections::BTreeMap<&'static str, (std::time::Duration, std::time::Duration)>,
    frames: u32,
}

impl Parts {
    /// Notes how long a part has taken.
    pub fn note(&mut self, name: &'static str, since: std::time::Instant) {
        if *self.on.get_or_insert_with(|| std::env::var_os("LATHE_COST").is_some()) {
            let (took, p) = (since.elapsed(), self.all.entry(name).or_default());
            (p.0, p.1) = (p.0 + took, p.1.max(took));
        }
    }
    /// A frame is over.
    pub fn frame(&mut self) {
        const MANY: u32 = 60;
        if self.on != Some(true) {
            return;
        }
        self.frames += 1;
        if self.frames == MANY {
            let words: Vec<String> = self.all.iter().map(|(n, (sum, most))| format!("{n} {:.2} (at most {:.1})", sum.as_secs_f64() * 1e3 / MANY as f64, most.as_secs_f64() * 1e3)).collect();
            eprintln!("COST in ms: {}", words.join(", "));
            (self.frames, self.all) = (0, Default::default());
        }
    }
}

impl Cost {
    /// One more picture.
    pub fn note(&mut self, dt: f32, step: std::time::Duration, show: std::time::Duration) {
        const KEPT: usize = 110;
        const CALM: f32 = 0.08;
        self.frames.push_back(dt);
        if self.frames.len() > KEPT {
            self.frames.pop_front();
        }
        self.step += (step.as_secs_f32() * 1000.0 - self.step) * CALM;
        self.show += (show.as_secs_f32() * 1000.0 - self.show) * CALM;
    }
}

/// The folder in a project's own with its kept versions.
const VERSIONS: &str = "versions";

/// The kept versions, the newest first, and how long ago each was kept.
fn versions(home: &std::path::Path) -> Vec<(u32, String)> {
    let age = |f: &std::path::Path| {
        let s = f.join("game.json").metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).map_or(0, |d| d.as_secs());
        match s {
            0..60 => "just now".to_string(),
            60..3_600 => format!("{} minutes ago", s / 60),
            3_600..172_800 => format!("{} hours ago", s / 3_600),
            _ => format!("{} days ago", s / 86_400),
        }
    };
    let mut all: Vec<(u32, String)> = std::fs::read_dir(home).into_iter().flatten().flatten().filter_map(|e| Some((e.file_name().to_str()?.parse().ok()?, age(&e.path())))).collect();
    all.sort_by_key(|v| std::cmp::Reverse(v.0));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_of_a_game_is_found_and_so_is_who_uses_it() {
        let p = (crate::demos::find("wyrmgate").unwrap().make)();
        let all = everything(&p);
        let first = |w: &str| super::best(&all, w, Scope::All, 1).first().map(|f| f.word.clone());
        assert_eq!(first("strew").as_deref(), Some("Strew trees and stones about"));
        assert!(all.iter().any(|f| f.word == "dragon" && matches!(f.act, Act::Open(Shelf::Scripts, _))));
        assert!(!users(&p, Shelf::Models, "dragon").is_empty(), "the dragon stands somewhere");
        assert!(!users(&p, Shelf::Scripts, "dragon").is_empty(), "and its script runs somewhere");
        assert!(users(&p, Shelf::Models, "nobody").is_empty());
    }

    #[test]
    fn words_from_elsewhere_lead_to_what_it_is_called_here() {
        let has = |w: &str, what: &str| best(manual(), w, Scope::Manual, 5).iter().any(|f| f.word == what);
        for (said, meant) in [("characterbody3d", "Walker"), ("_ready", "start"), ("instantiate", "world.spawn"), ("queue_free", "Node.remove"), ("multiplayer", "Play together"), ("health bar", "Show a number on the screen"), ("pathfinding", "Make an enemy that hunts"), ("highscore", "Save and load"), ("dialogue", "Talk to somebody"), ("export", "export")] {
            assert!(has(said, meant), "{said} does not lead to {meant}: {:?}", best(manual(), said, Scope::Manual, 5).iter().map(|f| &f.word).collect::<Vec<_>>());
        }
        assert_eq!(best(manual(), "characterbody", Scope::All, 1)[0].word, "Walker");
        let words: Vec<_> = manual().iter().map(|f| &f.word).collect();
        assert_eq!(words.iter().collect::<std::collections::HashSet<_>>().len(), words.len(), "nothing stands there twice");
        assert!(manual().iter().all(|f| book::place(f.page().unwrap()).is_some()));
    }

    #[test]
    fn what_fits_best_comes_first() {
        assert_eq!(worth("dragon", "", "dra"), Some(0));
        assert_eq!(worth("the dragon", "", "dra"), Some(1));
        assert_eq!(worth("Lamp", "Lamp in cave", "cave lamp"), Some(3));
        assert_eq!(worth("start_hurt", "", "sthu"), Some(4));
        assert_eq!(worth("fox", "", "dragon"), None);
    }
}
