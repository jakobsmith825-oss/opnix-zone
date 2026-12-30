//! One box that finds everything: what can be done, everything on the shelves, every node of every
//! scene, functions of scripts and pages of the manual. And: where something is used.

use super::{Desk, SPACES, Space, icons::{self, Icon}, theme::{self, DIM, HOT, INK}};
use bevy_egui::egui::{self, Align2, Key as K, Modifiers as M, vec2};
use oz_lathe::{book, doc::Shelf, kinds::Kind, project::Project, scene::Id, script::facts, value::Value};
use std::sync::Arc;

/// The box, while it is open.
#[derive(Default)]
pub struct Seek {
    words: String,
    at: usize,
    /// Not everything, but where this is used.
    uses: Option<(Shelf, String)>,
    /// All there is, as long as the project is the same.
    all: Option<(Arc<Project>, Vec<Found>)>,
}

/// One thing that can be found.
#[derive(Clone)]
struct Found {
    word: String,
    home: String,
    icon: Icon,
    act: Act,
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

/// What can be done from anywhere: its name, its keys, its picture.
const DEEDS: &[(&str, &str, Icon, fn(&mut Desk))] = &[
    ("PLAY", "F5", Icon::Play, |d| d.play(false)),
    ("PLAY THIS SCENE", "F6", Icon::Play, |d| d.play(true)),
    ("STOP", "F8", Icon::Stop, |d| d.stop()),
    ("WHOLE GAME", "", Icon::Whole, |d| d.play_whole()),
    ("SAVE", "Ctrl+S", Icon::Folder, |d| d.save_now()),
    ("KEEP THIS VERSION", "", Icon::Folder, |d| d.keep_version()),
    ("MAKE A PROGRAM OF IT (EXPORT)", "", Icon::Folder, |d| d.ship()),
    ("LAY OUT THE SCREEN", "B", Icon::Kind(Kind::Menu), |d| { d.space = Space::Scene; d.screen.on = !d.screen.on; }),
    ("UNDO", "Ctrl+Z", Icon::Undo, |d| d.undo(false)),
    ("REDO", "Ctrl+Y", Icon::Redo, |d| d.undo(true)),
    ("ADD A NODE", "Shift+A", Icon::Plus, |d| { d.space = Space::Scene; d.tree.adding = Some(String::new()); }),
    ("DOUBLE", "Ctrl+D", Icon::Plus, |d| d.double()),
    ("GROUP", "Ctrl+G", Icon::Kind(Kind::Group), |d| d.group()),
    ("OUT OF THE GROUP", "Ctrl+Shift+G", Icon::Out, |d| d.ungroup()),
    ("DROP TO THE GROUND", "End", Icon::Down, |d| d.drop_down()),
    ("REPEAT IN A LINE, A GRID OR A RING", "", Icon::Plus, |d| { d.space = Space::Scene; d.repeat(); }),
    ("STREW TREES AND STONES ABOUT", "", Icon::Brush, |d| { d.space = Space::Scene; d.begin_scatter(); }),
    ("MIX UP TURNS AND SIZES", "", Icon::Dice, |d| d.mix_up()),
    ("LOOK AT THE LAST ONE CHOSEN", "", Icon::Eye, |d| d.face_last()),
    ("PUT IT WHERE I LOOK FROM", "", Icon::Kind(Kind::Camera), |d| d.where_i_look()),
    ("HIDE OR SHOW", "H", Icon::Shut, |d| d.hide_or_show()),
    ("FASTEN OR FREE", "L", Icon::Lock, |d| d.lock_or_not()),
    ("NUMBERS: HOW FAST IT RUNS", "", Icon::Halt, |d| d.cost.on = !d.cost.on),
];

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

/// Everything of a project, and of the program.
fn everything(p: &Project) -> Vec<Found> {
    let mut out: Vec<Found> = DEEDS.iter().map(|(w, k, i, f)| Found { word: w.to_string(), home: k.to_string(), icon: *i, act: Act::Do(*f) }).collect();
    out.extend(SPACES.iter().map(|(s, w, about)| Found { word: w.to_string(), home: about.to_string(), icon: match s { Space::Bench(s) => Icon::Shelf(*s), Space::Scene => Icon::Shelf(Shelf::Scenes), Space::Game => Icon::Game, Space::Help => Icon::Help }, act: Act::Go(*s) }));
    for shelf in Shelf::ALL {
        out.extend(p.names(shelf).into_iter().map(|n| Found { word: n.clone(), home: shelf.folder().to_string(), icon: Icon::Shelf(shelf), act: Act::Open(shelf, n) }));
    }
    for (scene, s) in &p.scenes {
        out.extend(s.nodes.iter().map(|n| Found { word: n.name.clone(), home: format!("{} in {scene}{}", n.kind.facts().name, s.node(n.parent).filter(|p| p.parent != 0).map_or(String::new(), |p| format!(", {}", p.name))), icon: Icon::Kind(n.kind), act: Act::Node(scene.clone(), n.id) }));
    }
    for (name, words) in &p.scripts {
        let f = facts(words);
        out.extend(f.functions.iter().chain(&f.helpers).map(|(n, args, _, line)| Found { word: format!("{n}({args})"), home: format!("{name}:{line}"), icon: Icon::Shelf(Shelf::Scripts), act: Act::Line(name.clone(), *line) }));
    }
    out.extend(Kind::ALL.iter().map(|k| k.facts().name.to_string()).chain(book::entries().iter().filter(|e| !e.name.is_empty()).map(|e| if e.home.is_empty() { e.name.clone() } else { format!("{}.{}", e.home, e.name) })).map(|n| Found { home: "manual".into(), icon: Icon::Help, act: Act::Page(n.rsplit('.').next_back().unwrap_or(&n).to_string()), word: n }));
    out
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
                out.push(Found { word: n.name.clone(), home: format!("{} in {scene}", n.kind.facts().name), icon: Icon::Kind(n.kind), act: Act::Node(scene.clone(), n.id) });
            }
        }
    }
    for (set, t) in p.tiles.iter().flat_map(|(set, all)| all.tiles.iter().map(move |t| (set, t))) {
        if shelf == Shelf::Models && t.model == name || shelf == Shelf::Sprites && t.sprite == name {
            out.push(Found { word: t.name.clone(), home: format!("a tile of {set}"), icon: Icon::Shelf(Shelf::Tiles), act: Act::Open(Shelf::Tiles, set.clone()) });
        }
    }
    for (script, words) in &p.scripts {
        for (i, l) in words.lines().enumerate().filter(|(_, l)| l.contains(&format!("\"{name}\"")) || l.contains(&format!("'{name}'"))) {
            out.push(Found { word: l.trim().to_string(), home: format!("{script}:{}", i + 1), icon: Icon::Shelf(Shelf::Scripts), act: Act::Line(script.clone(), i + 1) });
        }
    }
    out
}

impl Desk {
    /// Opens the box.
    pub(super) fn seek(&mut self) {
        self.seek = Some(Seek::default());
        self.pad.ask();
    }
    /// Opens it for the places where something is used.
    pub(super) fn seek_uses(&mut self, shelf: Shelf, name: &str) {
        self.seek = Some(Seek { uses: Some((shelf, name.into())), ..Seek::default() });
    }

    pub(super) fn seek_box(&mut self, ctx: &egui::Context) {
        const WIDE: f32 = 620.0;
        const SEEN: usize = 14;
        const MANY: usize = 80;
        let Some(mut s) = self.seek.take() else { return };
        if s.all.as_ref().is_none_or(|a| !Arc::ptr_eq(&a.0, &self.project)) {
            let all = s.uses.as_ref().map_or_else(|| everything(&self.project), |(shelf, name)| users(&self.project, *shelf, name));
            s.all = Some((self.project.clone(), all));
        }
        let low = s.words.trim().to_lowercase();
        let mut list: Vec<(u8, &Found)> = s.all.iter().flat_map(|a| &a.1).filter_map(|f| Some((worth(&f.word, &f.home, &low)?, f))).collect();
        list.sort_by_key(|f| (f.0, matches!(f.1.act, Act::Page(_)), f.1.word.len() * usize::from(!low.is_empty())));
        list.truncate(MANY);
        let hit = |k| ctx.input_mut(|i| i.count_and_consume_key(M::NONE, k) > 0);
        let many = list.len().max(1);
        if hit(K::ArrowDown) {
            s.at = (s.at + 1) % many;
        }
        if hit(K::ArrowUp) {
            s.at = (s.at + many - 1) % many;
        }
        s.at = s.at.min(many - 1);
        let mut take = hit(K::Enter).then_some(s.at);
        let mut shut = hit(K::Escape);
        let mut fresh = false;
        let r = egui::Area::new("seek all".into()).order(egui::Order::Foreground).anchor(Align2::CENTER_TOP, [0.0, 80.0]).show(ctx, |ui| {
            egui::Frame::popup(ui.style()).inner_margin(10).show(ui, |ui| {
                ui.set_width(WIDE);
                if let Some((_, name)) = &s.uses {
                    theme::head(ui, &format!("WHERE {} IS USED", name.to_uppercase()));
                }
                let r = ui.add(theme::line(&mut s.words, "FIND ANYTHING: A SCENE, A NODE, A FUNCTION, WHAT TO DO, A WORD OF THE MANUAL"));
                r.request_focus();
                fresh = r.changed();
                ui.add_space(5.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                let from = s.at.saturating_sub(SEEN - 1);
                for (i, (_, f)) in list.iter().enumerate().skip(from).take(SEEN) {
                    let (rect, r) = ui.allocate_exact_size(vec2(WIDE, 24.0), egui::Sense::click());
                    let on = i == s.at;
                    if on || r.hovered() {
                        ui.painter().rect_filled(rect, 4.0, if on { theme::LIT } else { theme::OVER });
                    }
                    let p = ui.painter().with_clip_rect(rect);
                    icons::draw(&p, f.icon, rect.left_center() + vec2(14.0, 0.0), 14.0, if on { HOT } else { DIM });
                    let home = p.text(rect.right_center() - vec2(8.0, 0.0), Align2::RIGHT_CENTER, &f.home, egui::FontId::proportional(11.5), DIM);
                    p.with_clip_rect(rect.with_max_x(home.left() - 8.0)).text(rect.left_center() + vec2(30.0, 0.0), Align2::LEFT_CENTER, &f.word, egui::FontId::proportional(13.5), if on { HOT } else { INK });
                    if r.clicked() {
                        take = Some(i);
                    }
                }
                if list.is_empty() {
                    ui.label(theme::dim(if s.uses.is_some() { "NOWHERE" } else { "THERE IS NOTHING LIKE THAT" }));
                }
            });
        });
        if fresh {
            s.at = 0;
        }
        shut |= ctx.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !r.response.rect.contains(p)));
        match take.and_then(|i| list.get(i)).map(|f| f.1.act.clone()) {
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
                    Act::Page(what) => {
                        self.help.open(&what);
                        self.space = Space::Help;
                    }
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
            Ok(()) => self.say(format!("VERSION {n} IS KEPT"), false),
            Err(e) => self.say(format!("COULD NOT KEEP IT: {e}"), true),
        }
    }
    /// The kept versions, in the menu of the game.
    pub(super) fn versions_menu(&mut self, ui: &mut egui::Ui) {
        let Some(home) = self.folder.as_ref().map(|f| f.join(VERSIONS)) else { return };
        if ui.button("KEEP THIS VERSION").on_hover_text("As it is now, to come back to whatever happens later").clicked() {
            self.keep_version();
        }
        let all = versions(&home);
        if all.is_empty() {
            return;
        }
        ui.menu_button("BACK TO A VERSION", |ui| {
            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| for (n, age) in all {
                if ui.button(format!("VERSION {n}   {age}")).on_hover_text("What there is now is kept as a version first").clicked() {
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
                    self.say(format!("THIS IS VERSION {n}"), false);
                }
            }
            Ok((_, wrong)) => self.say(format!("THAT VERSION CANNOT BE READ: {}", wrong.join(", ")), true),
            Err(e) => self.say(format!("THAT VERSION CANNOT BE READ: {e}"), true),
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
            format!("{:.0} PICTURES A SECOND", 1.0 / mean.max(1e-4)),
            format!("{:.1} ms EACH, THE SLOWEST {:.1}", mean * 1000.0, worst * 1000.0),
            format!("GAME {:.2} ms   DRAWING {:.2} ms", self.cost.step, self.cost.show),
            format!("{} NODES", s.engine.stage().lives.len()),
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
        let p = (crate::demos::find("lanternwood").unwrap().make)();
        let all = everything(&p);
        let best = |w: &str| all.iter().filter_map(|f| Some((worth(&f.word, &f.home, w)?, f))).min_by_key(|f| f.0).map(|f| f.1.word.clone());
        assert_eq!(best("strew").as_deref(), Some("STREW TREES AND STONES ABOUT"));
        assert!(all.iter().any(|f| f.word == "dragon" && matches!(f.act, Act::Open(Shelf::Scripts, _))));
        assert!(!users(&p, Shelf::Models, "dragon").is_empty(), "the dragon stands somewhere");
        assert!(!users(&p, Shelf::Scripts, "dragon").is_empty(), "and its script runs somewhere");
        assert!(users(&p, Shelf::Models, "nobody").is_empty());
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
