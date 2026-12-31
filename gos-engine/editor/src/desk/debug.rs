//! The debugger: the game beside its script, stopped in the middle of a line; who called whom, what
//! everything is, and going on line by line.

use super::parts::{self, Tip};
use super::{Desk, Hear, Space, icons::{self, Icon}, text, theme::{self, Press}};
use bevy_egui::egui::{self, Align2, Color32, Key as K, Modifiers as M, RichText, Sense, Stroke, vec2};
use gos_core::{
    debug::{From, Go, Halt, Seen, Stop, Stops, Why, stop_line},
    doc::Shelf,
    script::Said,
};
use serde::{Deserialize, Serialize};
use std::{collections::{BTreeMap, BTreeSet, HashMap}, fs, rc::Rc};
use theme::{BAD, DIM, FAINT, GO, HOT, INK, SOFT};

/// Where a game stops.
pub const STOP: Color32 = Color32::from_rgb(240, 74, 74);
/// One that only tells something.
pub const TELL: Color32 = Color32::from_rgb(96, 170, 255);
/// So long after it went on it is left alone again: one more stop at once would only flicker.
const CALM: f32 = 0.35;
/// Things in things are shown so deep.
const DEEP: usize = 8;

/// What the desk remembers of a game besides the game itself.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    stops: Stops,
    watches: Vec<String>,
    pass_errors: bool,
    tabs: Vec<String>,
    seat: super::tabs::Seat,
}
/// Its file in the game's folder.
const FILE: &str = "desk.json";

/// A line of the list of values.
struct Row {
    /// How it is reached from the frame, which is also how it is changed.
    path: String,
    deep: usize,
    seen: Seen,
}

/// What the debugger remembers.
#[derive(Default)]
pub struct Bug {
    /// Where to stop.
    pub stops: Stops,
    watches: Vec<String>,
    /// It goes on where something goes wrong.
    pass_errors: bool,
    /// The stop that is looked at.
    count: u32,
    /// Which of those who called each other is looked at.
    pub frame: usize,
    /// What is opened.
    opened: BTreeSet<String>,
    /// What everything was at the stop before, by script, function and path.
    was: HashMap<String, String>,
    now: HashMap<String, String>,
    rows: Vec<Row>,
    /// Those of the function and around it, by name: for the text itself.
    pub near: BTreeMap<String, String>,
    answers: Vec<Vec<Row>>,
    wrong: Vec<Option<String>>,
    stale: bool,
    /// What is being changed, and into what.
    change: Option<(String, String)>,
    new: String,
    line: String,
    /// What was open before it stopped, and whether the game had the keys.
    back: Option<(Space, bool)>,
    /// Seconds since it was let go.
    since: Option<f32>,
    /// The line whose stop is being changed.
    pub set: Option<(String, u32)>,
    /// It has just been asked for.
    pub fresh: bool,
    kept: Kept,
    /// When it was looked whether that is still so.
    written: f32,
}

enum Act {
    Open(String),
    Change(String, String),
    Set(String, String),
    Watch(String),
    Forget(usize),
    Copy(String),
}

impl Bug {
    /// Whether the game stops where something goes wrong.
    pub fn at_errors(&self) -> bool {
        !self.pass_errors
    }
    /// Another game: nothing of the last one counts.
    pub fn begin(&mut self) {
        (self.count, self.frame, self.back, self.since, self.change) = (0, 0, None, None, None);
        self.rows.clear();
        self.answers.clear();
        self.near.clear();
        self.was.clear();
        self.now.clear();
    }
}

/// How what is inside of something is reached.
fn path_to(of: &Row, name: &str) -> String {
    let plain = !name.is_empty() && !name.starts_with(|c: char| c.is_ascii_digit()) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    let from = if of.path.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '[' | ']' | '"')) { of.path.clone() } else { format!("({})", of.path) };
    if plain { format!("{from}.{name}") } else if name.parse::<f64>().is_ok() { format!("{from}[{name}]") } else { format!("{from}[{name:?}]") }
}

impl Desk {
    // ---- Stops ----

    /// Reads what was remembered of the game that has just been opened.
    pub(super) fn recall(&mut self) {
        let Some(folder) = &self.folder else { return };
        let kept: Kept = fs::read_to_string(folder.join(FILE)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        self.bug = Bug { stops: kept.stops.clone(), watches: kept.watches.clone(), pass_errors: kept.pass_errors, kept: kept.clone(), ..Bug::default() };
        self.code.tabs = kept.tabs;
        self.sit(kept.seat);
    }
    /// Writes it, if it has changed.
    pub(super) fn bug_now(&mut self) {
        self.orbit.aim = None;
        self.bug.written = f32::MAX;
        self.remember();
    }
    /// The same, now and then.
    pub(super) fn remember(&mut self) {
        /// Not more often than this, in seconds: looking around changes it all the time.
        const OFTEN: f32 = 1.5;
        if self.orbit.aim.is_some() || self.clock - self.bug.written < OFTEN && self.clock >= self.bug.written {
            return;
        }
        self.bug.written = self.clock;
        let now = Kept { stops: self.bug.stops.clone(), watches: self.bug.watches.clone(), pass_errors: self.bug.pass_errors, tabs: self.code.tabs.clone(), seat: self.seat() };
        if now != self.bug.kept && let Some(folder) = self.folder.as_ref().filter(|f| f.exists()) {
            // (Nothing is lost with it, so nobody is told if it cannot be written.)
            let _ = fs::write(folder.join(FILE), serde_json::to_string_pretty(&now).unwrap_or_default());
            self.bug.kept = now;
        }
    }
    /// The stops are others now.
    pub(super) fn stops_changed(&mut self) {
        self.bug.stops.retain(|_, s| !s.is_empty());
        if let Some(s) = &self.session {
            s.engine.set_stops(&self.bug.stops);
        }
    }
    /// Puts a stop on a line, or takes it away.
    pub(super) fn toggle_stop(&mut self, script: &str, line: u32) {
        let text = self.project.scripts.get(script).cloned().unwrap_or_default();
        let all = self.bug.stops.entry(script.into()).or_default();
        if let Some(i) = all.iter().position(|s| s.line == line) {
            all.remove(i);
        } else {
            let line = stop_line(&text, line).unwrap_or(line);
            if !all.iter().any(|s| s.line == line) {
                all.push(Stop::at(line));
                all.sort_by_key(|s| s.line);
            }
        }
        self.hear.push(Hear::Click(0));
        self.stops_changed();
    }
    /// The script is another text now: its stops go along.
    pub(super) fn carry_stops(&mut self, script: &str, was: &str, now: &str) {
        if let Some(all) = self.bug.stops.get_mut(script) {
            let before = all.clone();
            text::follow(was, now, all);
            if *all != before {
                self.stops_changed();
            }
        }
    }
    /// The list of all stops, for the bar of the script.
    pub(super) fn stops_menu(&mut self, ui: &mut egui::Ui) {
        ui.set_min_width(250.0);
        let mut go = None;
        let mut wipe = false;
        let mut changed = false;
        if self.bug.stops.is_empty() {
            ui.label(theme::dim("Click beside a line's number, or press F9, and the game stops there: with everything as it is at that moment."));
        }
        for (script, all) in &mut self.bug.stops {
            for s in all {
                ui.horizontal(|ui| {
                    let mut on = !s.off;
                    if theme::tick(ui, &mut on).changed() {
                        s.off = !on;
                        changed = true;
                    }
                    let what = if !s.tell.is_empty() { format!("   says {}", s.tell) } else if !s.when.is_empty() { format!("   if {}", s.when) } else { String::new() };
                    if parts::link(ui, format!("{script}:{}{what}", s.line), theme::INK, theme::code(12.0)).clicked() {
                        go = Some((script.clone(), s.line));
                    }
                });
            }
        }
        if !self.bug.stops.is_empty() && parts::act(ui, "Take all away").clicked() {
            wipe = true;
        }
        parts::rule(ui);
        ui.horizontal(|ui| {
            let mut on = !self.bug.pass_errors;
            if theme::tick(ui, &mut on).changed() {
                self.bug.pass_errors = !on;
                if let Some(s) = &self.session {
                    s.engine.stop_at_errors(on);
                }
            }
            ui.label("Stop where something goes wrong");
        });
        if wipe {
            self.bug.stops.clear();
        }
        if wipe || changed {
            self.stops_changed();
        }
        if let Some((script, line)) = go {
            self.go_to(&script, line as usize);
        }
    }
    /// What a stop asks first, and what it says.
    pub(super) fn stop_box(&mut self, ctx: &egui::Context, at: egui::Pos2) {
        let Some((script, line)) = self.bug.set.clone() else { return };
        let Some(s) = self.bug.stops.get_mut(&script).and_then(|a| a.iter_mut().find(|s| s.line == line)) else {
            self.bug.set = None;
            return;
        };
        let before = s.clone();
        let (mut done, mut away) = (false, false);
        let r = egui::Area::new("stop box".into()).order(egui::Order::Foreground).fixed_pos(at).show(ctx, |ui| {
            parts::card().inner_margin(10).show(ui, |ui| {
                ui.set_width(300.0);
                theme::head(ui, &format!("Stop at line {line}"));
                ui.label(theme::dim("Only if"));
                let r = ui.add(theme::line(&mut s.when, "always").font(theme::code(12.5)));
                if std::mem::take(&mut self.bug.fresh) {
                    r.request_focus();
                }
                r.tip("Anything that is true or not there: hp < 10");
                ui.label(theme::dim("Do not stop, only say"));
                ui.add(theme::line(&mut s.tell, "stops").font(theme::code(12.5))).tip("Writes what this is into OUTPUT each time, and the game goes on");
                ui.horizontal(|ui| {
                    let mut on = !s.off;
                    theme::tick(ui, &mut on);
                    s.off = !on;
                    ui.label("Used");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        done = theme::press(ui, None, "Done", Press::Hot).clicked();
                        away = theme::press(ui, Icon::Cross, "Take away", Press::Quiet).clicked();
                    });
                });
            });
        });
        let changed = *s != before;
        let outside = ctx.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !r.response.rect.contains(p)));
        if away {
            self.toggle_stop(&script, line);
        } else if changed {
            self.stops_changed();
        }
        if done || away || outside || ctx.input(|i| i.key_pressed(K::Escape) || i.key_pressed(K::Enter)) {
            self.bug.set = None;
        }
    }

    // ---- Standing still and going on ----

    /// What the game stands still at.
    pub(super) fn halt(&self) -> Option<Rc<Halt>> {
        self.session.as_ref().and_then(|s| s.engine.halted())
    }
    /// Looks whether it has stopped, and shows where.
    pub(super) fn notice(&mut self, dt: f32) {
        let Some(h) = self.halt() else {
            // It goes on for good: everything is as it was before it stopped.
            if let Some(since) = &mut self.bug.since {
                *since += dt;
                if *since > CALM {
                    self.bug.since = None;
                    if let Some((space, held)) = self.bug.back.take() {
                        (self.space, self.held) = (space, held);
                    }
                }
            }
            return;
        };
        if h.count == self.bug.count {
            return;
        }
        self.bug.count = h.count;
        self.bug.since = None;
        self.bug.back.get_or_insert((self.space, self.held));
        self.held = false;
        self.bug.was = std::mem::take(&mut self.bug.now);
        self.bug.change = None;
        self.look_at_frame(0);
        self.hear.push(Hear::Click(if matches!(h.why, Why::Wrong(_)) { 3 } else { 0 }));
    }
    /// Looks at one of those who called each other.
    fn look_at_frame(&mut self, frame: usize) {
        let Some(h) = self.halt() else { return };
        let Some(f) = h.frames.get(frame) else { return };
        self.bug.frame = frame;
        self.bug.stale = true;
        self.show(Shelf::Scripts, &f.script);
        self.code.show_line(f.line as usize);
    }
    /// Goes on from where it stands.
    pub(super) fn go_on(&mut self, how: Go) {
        let Some(s) = &mut self.session else { return };
        self.halted = false;
        s.engine.go(how);
        if how == Go::On {
            self.bug.since = Some(0.0);
        }
        self.notice(0.0);
    }
    /// The keys of the debugger. They work wherever one is.
    pub(super) fn debug_keys(&mut self, ctx: &egui::Context) {
        if self.session.is_none() {
            return;
        }
        let hit = |m: M, k: K| ctx.input_mut(|i| i.consume_key(m, k));
        if self.halt().is_some() {
            for (m, k, how) in [(M::SHIFT, K::F11, Go::Out), (M::NONE, K::F11, Go::Into), (M::NONE, K::F10, Go::Over), (M::NONE, K::F5, Go::On), (M::NONE, K::F12, Go::On), (M::NONE, K::F7, Go::On)] {
                if hit(m, k) {
                    return self.go_on(how);
                }
            }
        } else if hit(M::NONE, K::F10) {
            self.stop_soon();
        }
    }
    fn stop_soon(&mut self) {
        self.halted = false;
        self.bug.since = None;
        if let Some(s) = &self.session {
            s.engine.halt_next();
        }
    }

    /// Asks again what everything is.
    fn refresh(&mut self) {
        let (Some(h), Some(s)) = (self.halt(), &self.session) else { return };
        let frame = self.bug.frame.min(h.frames.len() - 1);
        let f = &h.frames[frame];
        let key = |path: &str| format!("{} {} {path}", f.script, f.function);
        let mut now = std::mem::take(&mut self.bug.now);
        let opened = &self.bug.opened;
        let mut grow = |first: Row| {
            let mut out = Vec::new();
            let mut todo = vec![first];
            while let Some(row) = todo.pop() {
                now.insert(key(&row.path), row.seen.text.clone());
                if row.seen.deep && row.deep < DEEP && opened.contains(&row.path) {
                    let kids = s.engine.inside(&row.seen);
                    todo.extend(kids.into_iter().rev().map(|k| Row { path: path_to(&row, &k.name), deep: row.deep + 1, seen: k }));
                }
                out.push(row);
            }
            out
        };
        let all = s.engine.seen(frame);
        self.bug.near = all.iter().rev().map(|v| (v.name.clone(), v.text.clone())).collect();
        // (What the function has itself hides what is around it.)
        for v in all.iter().filter(|v| v.from == From::Here) {
            self.bug.near.insert(v.name.clone(), v.text.clone());
        }
        self.bug.rows = all.into_iter().flat_map(|v| grow(Row { path: v.name.clone(), deep: 0, seen: v })).collect();
        (self.bug.answers, self.bug.wrong) = self.bug.watches.iter().map(|w| match s.engine.answer(frame, w) {
            Ok(v) => (grow(Row { path: w.trim().into(), deep: 0, seen: v }), None),
            Err(e) => (Vec::new(), Some(e)),
        }).unzip();
        self.bug.now = now;
        self.bug.stale = false;
    }

    /// The game, and everything about it while it stands still: beside the script.
    pub(super) fn debug_panel(&mut self, ui: &mut egui::Ui) {
        /// As wide as high, and the most of the panel it takes.
        const WIDE: f32 = 16.0 / 9.0;
        const MOST: f32 = 0.42;
        let halt = self.halt();
        let size = vec2(ui.available_width(), (ui.available_width() / WIDE).min(ui.available_height() * MOST));
        let (rect, r) = ui.allocate_exact_size(size, Sense::click());
        self.pane = rect;
        let painter = ui.painter_at(rect);
        let edge = if self.held { GO } else if halt.is_some() { HOT } else { Color32::from_rgb(12, 14, 18) };
        painter.rect_stroke(rect, 0.0, Stroke::new(if self.held || halt.is_some() { 2.0 } else { 1.0 }, edge), egui::StrokeKind::Inside);
        if halt.is_none() {
            if r.clicked() {
                self.held = true;
            }
            if !self.held {
                painter.text(rect.center_bottom() - vec2(0.0, 16.0), Align2::CENTER_CENTER, if self.halted { "Time stands still" } else { "Click to play" }, theme::heavy(14.0), HOT);
            }
        }
        // (Only the picture is seen through.)
        let rest = egui::Rect::from_min_max(egui::pos2(rect.left(), rect.bottom()), ui.max_rect().max);
        ui.painter().rect_filled(rest, 0.0, theme::PANEL);
        egui::Frame::new().inner_margin(8).show(ui, |ui| self.debug_below(ui, halt.is_some()));
    }
    fn debug_below(&mut self, ui: &mut egui::Ui, halted: bool) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            if halted {
                for (icon, word, press, about, how) in [
                    (Icon::Play, "Go on", Press::Go, "Runs on until something stops it (F5)", Go::On),
                    (Icon::Over, "Over", Press::Plain, "To the next line of this function (F10)", Go::Over),
                    (Icon::Into, "Into", Press::Plain, "To the next line, and into what this one calls (F11)", Go::Into),
                    (Icon::Out, "Out", Press::Plain, "Until this function is done (Shift+F11)", Go::Out),
                ] {
                    if theme::press(ui, icon, word, press).tip(about).clicked() {
                        self.go_on(how);
                    }
                }
            } else if theme::press(ui, Icon::Halt, "Stop at the next line", Press::Plain).tip("Stops at the next line of any script that runs (F10)").clicked() {
                self.stop_soon();
            }
        });
        ui.add_space(4.0);
        // To try things out: at the bottom, always in reach.
        egui::Panel::bottom("try").frame(egui::Frame::NONE).show(ui, |ui| {
            ui.add_space(5.0);
            let id = egui::Id::new("try line");
            let r = ui.add(theme::line(&mut self.bug.line, "Try a line:  hp = 5").font(theme::code(12.5)).id(id)).tip("Runs it right here, as if it stood in the script. What it gives is written into OUTPUT.");
            if r.lost_focus() && ui.input(|i| i.key_pressed(K::Enter)) && !self.bug.line.trim().is_empty() {
                self.try_line();
                ui.memory_mut(|m| m.request_focus(id));
            }
        });
        if halted && self.bug.stale {
            self.refresh();
        }
        let mut acts = Vec::new();
        egui::ScrollArea::vertical().auto_shrink(false).id_salt("debugger").show(ui, |ui| match self.halt() {
            Some(h) => {
                self.why(ui, &h);
                self.callers(ui, &h);
                self.values(ui, &mut acts);
                self.watched(ui, &mut acts);
            }
            None => self.right_now(ui),
        });
        for act in acts {
            self.act(ui.ctx(), act);
        }
    }

    fn why(&self, ui: &mut egui::Ui, h: &Halt) {
        let (ink, words, more) = match &h.why {
            Why::Stop => (HOT, "Stopped here", None),
            Why::Step => (HOT, "One step on", None),
            Why::Asked => (HOT, "Stopped", None),
            Why::Wrong(e) => (BAD, "This went wrong", Some(e.as_str())),
        };
        let f = &h.frames[self.bug.frame.min(h.frames.len() - 1)];
        egui::Frame::new().fill(ink.gamma_multiply(0.13)).stroke(Stroke::new(1.0, ink.gamma_multiply(0.6))).corner_radius(theme::ROUND).inner_margin(egui::Margin::symmetric(9, 6)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(words).font(theme::heavy(14.0)).color(ink));
                ui.label(RichText::new(format!("{}:{}", f.script, f.line)).font(theme::code(12.0)).color(SOFT));
            });
            if let Some(e) = more {
                ui.add(egui::Label::new(RichText::new(e).font(theme::code(12.0)).color(INK)).wrap());
                ui.label(theme::dim("Look at what everything is. GO ON leaves this function, and the game goes on."));
            }
        });
    }

    fn name_of(&self, who: gos_core::scene::Id) -> String {
        let Some(s) = &self.session else { return String::new() };
        s.engine.stage().lives.get(&who).map_or_else(|| "gone".into(), |l| l.node.name.clone())
    }

    fn callers(&mut self, ui: &mut egui::Ui, h: &Halt) {
        let mut look = None;
        theme::section(ui, "Who called whom", true, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            for (i, f) in h.frames.iter().enumerate() {
                let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 21.0), Sense::click());
                let on = i == self.bug.frame;
                if on || r.hovered() {
                    if on { parts::glow(ui.painter(), rect, 5.0, 0.0) } else { ui.painter().rect_filled(rect, 5.0, theme::OVER); }
                }
                if i == 0 {
                    icons::draw(ui.painter(), Icon::Right, rect.left_center() + vec2(9.0, 0.0), 9.0, HOT);
                }
                let name = match f.function.as_str() {
                    "*" => "the script itself".to_string(),
                    "" => format!("a function from line {}", f.from),
                    n => format!("{n}()"),
                };
                let p = ui.painter().with_clip_rect(rect);
                let end = p.text(rect.left_center() + vec2(18.0, 0.0), Align2::LEFT_CENTER, name, theme::code(12.0), if on { HOT } else { INK }).right();
                p.text(egui::pos2(end + 8.0, rect.center().y), Align2::LEFT_CENTER, format!("{}:{}", f.script, f.line), theme::code(11.0), DIM);
                p.text(rect.right_center() - vec2(6.0, 0.0), Align2::RIGHT_CENTER, self.name_of(f.who), egui::FontId::proportional(12.0), theme::SOFT);
                if r.clicked() {
                    look = Some(i);
                }
            }
        });
        if let Some(i) = look {
            self.look_at_frame(i);
            self.refresh();
        }
    }

    /// One line of the values. What is done with it is asked for.
    fn value(&self, ui: &mut egui::Ui, row: &Row, watch: Option<usize>, acts: &mut Vec<Act>) {
        const TALL: f32 = 20.0;
        const IN: f32 = 13.0;
        let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), TALL), Sense::click());
        if !ui.is_rect_visible(rect) {
            return;
        }
        if r.hovered() {
            ui.painter().rect_filled(rect, 4.0, Color32::from_rgb(38, 42, 54));
        }
        let x = rect.left() + 4.0 + row.deep as f32 * IN;
        let y = rect.center().y;
        if row.seen.deep {
            icons::draw(ui.painter(), if self.bug.opened.contains(&row.path) { Icon::Down } else { Icon::Right }, egui::pos2(x + 5.0, y), 8.0, DIM);
        }
        let p = ui.painter().with_clip_rect(rect.shrink2(vec2(4.0, 0.0)));
        let ink = match row.seen.from { From::Here | From::Inside => INK, From::Around => SOFT, From::Node => Color32::from_rgb(140, 200, 255) };
        let end = p.text(egui::pos2(x + 14.0, y), Align2::LEFT_CENTER, &row.seen.name, theme::code(12.0), ink).right();
        let from = (end + 10.0).max(rect.left() + 112.0 + row.deep as f32 * IN);
        let h = self.halt();
        let f = h.as_ref().and_then(|h| h.frames.get(self.bug.frame));
        let key = f.map(|f| format!("{} {} {}", f.script, f.function, row.path)).unwrap_or_default();
        let fresh = self.bug.was.get(&key).is_some_and(|w| *w != row.seen.text);
        if let Some((path, words)) = self.bug.change.as_ref().filter(|c| c.0 == row.path && watch.is_none()) {
            let mut words = words.clone();
            let space = egui::Rect::from_min_max(egui::pos2(from - 5.0, rect.top()), rect.right_bottom());
            let id = egui::Id::new("change");
            if !ui.memory(|m| m.has_focus(id)) {
                // All of it is marked: what is typed takes its place.
                super::code::put_mark(ui.ctx(), id, &words, (0, words.len()));
            }
            let field = ui.put(space, theme::line(&mut words, "").font(theme::code(12.0)).id(id));
            field.request_focus();
            if ui.input(|i| i.key_pressed(K::Enter)) {
                acts.push(Act::Set(path.clone(), words));
            } else if ui.input(|i| i.key_pressed(K::Escape) || i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !space.contains(p))) {
                acts.push(Act::Change(String::new(), String::new()));
            } else {
                acts.push(Act::Change(path.clone(), words));
            }
            return;
        }
        let paint = if fresh { HOT } else {
            match row.seen.sort { "number" | "flag" | "nil" => Color32::from_rgb(255, 200, 110), "text" => Color32::from_rgb(170, 220, 120), "function" => FAINT, _ => SOFT }
        };
        let end = p.text(egui::pos2(from, y), Align2::LEFT_CENTER, &row.seen.text, theme::code(12.0), paint).right();
        if fresh && end < rect.right() - 14.0 {
            p.circle_filled(egui::pos2(end + 8.0, y), 2.5, HOT);
        }
        let over = r.hover_pos();
        let on_value = over.is_some_and(|p| p.x > from - 5.0);
        let can = watch.is_none() && matches!(row.seen.sort, "number" | "flag" | "text" | "nil" | "vector");
        let r = r.tip(format!("{}: {}\n{}", row.path, row.seen.sort, if can { format!("{}\nClick to change it.", row.seen.text) } else { row.seen.text.clone() }));
        if r.clicked() {
            if row.seen.deep && !(can && on_value) {
                acts.push(Act::Open(row.path.clone()));
            } else if can {
                let words = if row.seen.sort == "vector" { format!("vec({})", row.seen.text) } else { row.seen.text.clone() };
                acts.push(Act::Change(row.path.clone(), words));
            }
        }
        r.context_menu(|ui| {
            ui.set_max_width(parts::MENU);
            if let Some(i) = watch {
                if parts::act(ui, "Do not watch").clicked() {
                    acts.push(Act::Forget(i));
                }
            } else if parts::act(ui, "Watch").clicked() {
                acts.push(Act::Watch(row.path.clone()));
            }
            if parts::act(ui, "Copy").clicked() {
                acts.push(Act::Copy(row.seen.text.clone()));
            }
        });
    }

    fn values(&self, ui: &mut egui::Ui, acts: &mut Vec<Act>) {
        // Those in something belong to what comes before them.
        let mut groups: [Vec<&Row>; 3] = Default::default();
        let mut at = 0;
        for row in &self.bug.rows {
            at = match row.seen.from { From::Here => 0, From::Around => 1, From::Node => 2, From::Inside => at };
            groups[at].push(row);
        }
        // (What was taken with `use` has variables of its own.)
        let whose = |f: &gos_core::debug::Frame| {
            let runs = self.session.as_ref().is_some_and(|s| s.engine.stage().lives.get(&f.who).is_some_and(|l| l.node.script == f.script));
            if runs { self.name_of(f.who) } else { f.script.clone() }
        };
        let who = self.halt().and_then(|h| h.frames.get(self.bug.frame).map(whose)).unwrap_or_default();
        for (title, rows) in ["In this function", "Around it", &format!("Of {who}")].into_iter().zip(groups) {
            if rows.is_empty() {
                continue;
            }
            // (Every node's name is another title, but one that is closed stays so.)
            let key = if title.starts_with("Of ") { "Of whom" } else { title };
            ui.push_id(key, |ui| {
                theme::section_as(ui, key, title, true, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for (i, row) in rows.into_iter().enumerate() {
                        ui.push_id(i, |ui| self.value(ui, row, None, acts));
                    }
                });
            });
        }
    }

    fn watched(&mut self, ui: &mut egui::Ui, acts: &mut Vec<Act>) {
        theme::section(ui, "Watched", true, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for i in 0..self.bug.watches.len() {
                ui.push_id(("watch", i), |ui| {
                    if let Some(e) = self.bug.wrong.get(i).and_then(|e| e.as_ref()) {
                        let r = ui.add(egui::Label::new(RichText::new(format!("{}   {e}", self.bug.watches[i])).font(theme::code(12.0)).color(DIM)).sense(Sense::click()).truncate());
                        r.context_menu(|ui| {
            ui.set_max_width(parts::MENU);
                            if parts::act(ui, "Do not watch").clicked() {
                                acts.push(Act::Forget(i));
                            }
                        });
                    }
                    for (k, row) in self.bug.answers.get(i).into_iter().flatten().enumerate() {
                        ui.push_id(k, |ui| self.value(ui, row, Some(i), acts));
                    }
                });
            }
            ui.add_space(3.0);
            let r = ui.add(theme::line(&mut self.bug.new, "WATCH:  hp * 2").font(theme::code(12.0))).tip("Anything you want to see each time it stops. Right click takes one away.");
            if r.lost_focus() && ui.input(|i| i.key_pressed(K::Enter)) && !self.bug.new.trim().is_empty() {
                acts.push(Act::Watch(self.bug.new.trim().to_string()));
                self.bug.new.clear();
            }
        });
    }

    /// While it runs: what the nodes with this script hold right now.
    fn right_now(&self, ui: &mut egui::Ui) {
        /// More nodes than this are not listed.
        const MOST: usize = 12;
        let (Some(s), Some(script)) = (&self.session, self.opened(Shelf::Scripts)) else { return };
        let who: Vec<_> = s.engine.stage().lives.iter().filter(|(_, l)| l.node.script == script).map(|(id, l)| (*id, l.node.name.clone())).collect();
        ui.label(theme::dim(match who.len() {
            0 => format!("Nobody runs {} now", theme::nice(&script)),
            _ => format!("What {} holds right now", theme::nice(&script)),
        }));
        for (id, name) in who.iter().take(MOST) {
            ui.push_id(id, |ui| {
                theme::section(ui, name, who.len() <= 3, |ui| {
                    for (name, value) in s.engine.variables(*id) {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(name).font(theme::code(12.0)).color(SOFT));
                            ui.add(egui::Label::new(RichText::new(value).font(theme::code(12.0)).color(Color32::from_rgb(255, 200, 110))).truncate());
                        });
                    }
                });
            });
        }
        if who.len() > MOST {
            ui.label(theme::dim(format!("And {} more", who.len() - MOST)));
        }
        ui.add_space(6.0);
        ui.label(theme::dim("Click beside the number of a line to stop there. Change the script and the game goes on with it at once."));
    }

    fn act(&mut self, ctx: &egui::Context, act: Act) {
        match act {
            Act::Open(path) => {
                if !self.bug.opened.remove(&path) {
                    self.bug.opened.insert(path);
                }
                self.bug.stale = true;
            }
            Act::Change(path, words) => self.bug.change = (!path.is_empty()).then_some((path, words)),
            Act::Set(path, words) => {
                self.bug.change = None;
                let done = self.session.as_ref().map(|s| s.engine.answer(self.bug.frame, &format!("{path} = {words}")));
                if let Some(Err(e)) = done {
                    self.say(theme::nice(&e), true);
                } else {
                    self.hear.push(Hear::Click(1));
                }
                self.bug.stale = true;
            }
            Act::Watch(words) => {
                if !self.bug.watches.contains(&words) {
                    self.bug.watches.push(words);
                }
                self.bug.stale = true;
            }
            Act::Forget(i) => {
                if i < self.bug.watches.len() {
                    self.bug.watches.remove(i);
                }
                self.bug.stale = true;
            }
            Act::Copy(words) => ctx.copy_text(words),
        }
    }
    /// From outside: something to be watched.
    pub(super) fn watch(&mut self, ctx: &egui::Context, words: String) {
        self.act(ctx, Act::Watch(words));
        self.say("Watched", false);
    }

    /// Runs the line that was written, where the game stands or in a node with the open script.
    fn try_line(&mut self) {
        let line = std::mem::take(&mut self.bug.line);
        let script = self.opened(Shelf::Scripts).unwrap_or_default();
        let frame = self.bug.frame;
        let Some(s) = &mut self.session else { return };
        let out = if s.engine.halted().is_some() {
            s.engine.answer(frame, &line).map(|v| v.text)
        } else {
            let who = s.engine.stage().lives.iter().find(|(_, l)| l.node.script == script).map_or(0, |l| *l.0);
            s.engine.run(who, &line)
        };
        self.log.push(Said::plain(format!("> {line}")));
        match out {
            Ok(t) if t.is_empty() || t == "nil" => {}
            Ok(t) => self.log.push(Said::plain(t)),
            Err(e) => self.log.push(Said { wrong: true, ..Said::plain(e) }),
        }
        self.output = true;
        self.bug.stale = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn stops_are_kept_with_the_game_and_go_along_with_their_lines() {
        let folder = std::env::temp_dir().join(format!("gos_engine_stops_{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let mut d = Desk::new();
        let mut p = gos_core::project::Project::fresh("TRY");
        let text = "hp = 3\n\nfunction tick(dt)\n    hp -= dt\nend\n";
        p.scripts.insert("t".into(), text.into());
        d.project = Arc::new(p);
        d.folder = Some(folder.clone());
        // An empty line has nothing to stop at: the next one has.
        d.toggle_stop("t", 2);
        d.toggle_stop("t", 4);
        d.toggle_stop("t", 1);
        d.toggle_stop("t", 1);
        let lines = |d: &Desk| d.bug.stops.get("t").into_iter().flatten().map(|s| s.line).collect::<Vec<_>>();
        assert_eq!(lines(&d).last(), Some(&4));
        assert!(!lines(&d).contains(&1) && !lines(&d).contains(&2));
        let before = lines(&d);
        d.carry_stops("t", text, &format!("-- new\n{text}"));
        assert_eq!(lines(&d), before.iter().map(|l| l + 1).collect::<Vec<_>>());
        d.bug.watches.push("hp * 2".into());
        // (Not at once while one works; but whoever leaves takes all of it along.)
        d.remember();
        assert!(!folder.join(FILE).exists());
        d.bug_now();
        let mut other = Desk::new();
        other.folder = Some(folder.clone());
        other.recall();
        assert_eq!((lines(&other), &other.bug.watches), (lines(&d), &d.bug.watches));
        // Saving the game leaves it alone, and a file nobody can read is only forgotten.
        d.project.save(&folder).unwrap();
        assert!(folder.join(FILE).exists());
        fs::write(folder.join(FILE), "{ broken").unwrap();
        other.recall();
        assert!(other.bug.stops.is_empty());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn what_is_inside_is_reached_as_a_script_would() {
        let game = |text: &str| {
            let mut p = gos_core::project::Project::fresh("TRY");
            p.scripts.insert("t".into(), text.into());
            p.scenes.get_mut("main").unwrap().nodes[0].script = "t".into();
            let mut e = gos_core::script::Engine::watched(Arc::new(p), 1, BTreeMap::new(), &Stops::from([("t".to_string(), vec![Stop::at(2)])]));
            e.open("main");
            e
        };
        let e = game("bag = { gold = 3, { \"key\" }, [\"two words\"] = 1 }\nprint(bag)\n");
        let bag = Row { path: "bag".into(), deep: 0, seen: e.seen(0).into_iter().find(|s| s.name == "bag").unwrap() };
        let paths: Vec<String> = e.inside(&bag.seen).iter().map(|k| path_to(&bag, &k.name)).collect();
        assert_eq!(paths.len(), 3);
        for p in &paths {
            assert!(e.answer(0, p).is_ok_and(|v| v.text != "nil"), "{p}");
        }
        e.answer(0, "bag.gold = 9").unwrap();
        assert_eq!(e.answer(0, "bag.gold").unwrap().text, "9");
    }
}
