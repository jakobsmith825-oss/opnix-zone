//! The manual inside the desk: `oz_lathe::guide` is what is told, `oz_lathe::book` what is listed.
//! Whatever is explained somewhere leads there when it is clicked.

use super::parts::{self, Tip};
use super::seek::{self, Scope};
use super::{Desk, SPACES, Space, icons::Icon, theme::{self, Press}};
use bevy_egui::egui::{self, Color32, RichText, Sense, Stroke};
use oz_lathe::{book::{self, EVERYWHERE, Entry, What}, doc::Shelf, edit::Edit, guide::{self, Chapter, FIRST, GODOT, Part}, kinds::{Group, Kind}, scene::Node};
use theme::{DIM, GO, HOT, INK};

/// Words that lead to another page.
const LINK: Color32 = Color32::from_rgb(110, 196, 255);
/// How wide a page is at most: longer lines are hard to read. In points.
const WIDE: f32 = 740.0;
/// How large the words of the guide are.
const WORDS: f32 = 14.5;

/// What is open.
pub struct Help {
    find: String,
    /// The page that is shown.
    pub page: String,
    /// What on it was asked for: it is lit.
    lit: Option<String>,
    /// The page has just been opened: it is shown from its top, or from what was asked for.
    fresh: bool,
}

impl Default for Help {
    fn default() -> Self {
        Self { find: String::new(), page: FIRST.into(), lit: None, fresh: true }
    }
}

impl Help {
    /// Opens the page something is explained on, at the place where it is. What nobody knows leads
    /// to the chapter about scripts.
    pub fn open(&mut self, what: &str) {
        (self.page, self.lit) = book::place(what).unwrap_or(("Scripts".into(), None));
        self.fresh = true;
        self.find.clear();
    }
}

/// How a page is called for people.
pub fn title(page: &str) -> String {
    match page {
        EVERYWHERE => "Words of scripts".into(),
        // (As one writes it.)
        p if book::libraries().contains(&p) => p.into(),
        p => theme::nice(p),
    }
}

/// One entry, as it is shown in every place.
pub fn entry(ui: &mut egui::Ui, e: &Entry) {
    if !e.line.is_empty() {
        ui.add(egui::Label::new(RichText::new(&e.line).font(theme::code(12.5)).color(if e.what == What::Signal || e.what == What::Hook { GO } else { HOT })).wrap());
    }
    for l in e.about.lines().filter(|l| !l.trim().is_empty()) {
        let parts: Vec<&str> = l.trim().split('`').collect();
        // An example that fills its line stands by itself; within words it is lit.
        if let ["", code, ""] = parts[..] {
            ui.label(RichText::new(code).font(theme::code(12.0)).color(INK));
            continue;
        }
        let mut job = egui::text::LayoutJob::default();
        for (i, part) in parts.into_iter().enumerate() {
            let (font_id, color) = if i % 2 == 1 { (theme::code(12.0), HOT) } else { (egui::FontId::proportional(14.0), INK) };
            job.append(part, 0.0, egui::TextFormat { font_id, color, ..Default::default() });
        }
        ui.add(egui::Label::new(job).wrap());
    }
}

/// Whether a word between backticks leads to a page: small words may be anybody's variables.
fn leads(word: &str) -> bool {
    let whole = word.starts_with(char::is_uppercase) || word.contains('.') || book::find(word).first().is_some_and(|e| e.home.is_empty());
    whole && book::place(word).is_some()
}

/// Words with others in them that lead on. Gives the one that was clicked.
fn told(ui: &mut egui::Ui, text: &str, size: f32) -> Option<String> {
    let mut go = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (i, part) in text.split('`').enumerate().filter(|p| !p.1.is_empty()) {
            if i % 2 == 0 {
                ui.label(RichText::new(part).size(size).color(INK));
            } else if leads(part) {
                let r = ui.add(egui::Label::new(RichText::new(part).size(size).color(LINK)).sense(Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand);
                if r.hovered() {
                    ui.painter().hline(r.rect.x_range(), r.rect.bottom() - 1.0, Stroke::new(1.0, LINK));
                }
                if r.clicked() {
                    go = Some(part.to_string());
                }
            } else {
                ui.label(RichText::new(part).font(theme::code(size - 1.5)).color(HOT));
            }
        }
    });
    go
}

/// What the desk is asked for on a page.
enum Ask {
    Page(String),
    Space(Space),
    /// A new node with the script of that chapter.
    Take(&'static Chapter),
    /// The chosen node runs it.
    Give(&'static Chapter),
    Add(Kind),
}

impl Desk {
    /// F1: the page about what is in hand.
    pub(super) fn help_here(&mut self) {
        let page = match self.space {
            // (Pressed once more it leads back.)
            Space::Help => return self.walk_back(false),
            Space::Scene => match self.node() {
                Some(n) if self.chosen.len() == 1 => n.kind.facts().name,
                _ if self.screen.on => "The screen",
                _ => "The scene",
            },
            Space::Bench(Shelf::Scripts) => "Scripts",
            Space::Bench(Shelf::Models) => "Models",
            Space::Bench(Shelf::Sprites | Shelf::Tiles) => "Sprites and tiles",
            Space::Bench(Shelf::Sounds | Shelf::Songs) => "Sounds and songs",
            Space::Bench(Shelf::Scenes) => "The scene",
            Space::Game => "The game, and giving it away",
        };
        self.explain(page);
    }
    /// Opens the manual at something.
    pub(super) fn explain(&mut self, what: &str) {
        self.help.open(what);
        self.space = Space::Help;
    }

    /// Takes the script of a chapter over into the game: onto the chosen node, or onto a new one of
    /// the right kind. The sounds it plays come along, if they are not there yet. All one step.
    fn take_example(&mut self, c: &Chapter, give: bool) {
        self.space = Space::Scene;
        let name = self.project.free_name(Shelf::Scripts, c.title);
        let mut edits = vec![Edit::Thing { shelf: Shelf::Scripts, name: name.clone(), text: Some(c.code.into()) }];
        for s in oz_lathe::assets::PRESETS.iter().filter(|s| c.code.contains(&format!("sound.play(\"{s}\"")) && !self.project.sounds.contains_key(**s)) {
            edits.push(Edit::Thing { shelf: Shelf::Sounds, name: (*s).into(), text: serde_json::to_string_pretty(&oz_lathe::assets::Sound::preset(s, 0)).ok() });
        }
        let who = if give && let Some(n) = self.node().cloned() {
            let who = n.name.clone();
            edits.push(Edit::Node { scene: self.scene.clone(), node: Box::new(Node { script: name.clone(), ..n }), before: None });
            self.edit(edits);
            who
        } else {
            let mut node = Node { script: name.clone(), ..Node::new(c.on, c.on.facts().name) };
            // (Who finds its own way is moved by its script.)
            if c.code.contains(":go(") {
                node = node.with("moves", "script");
            }
            self.edit(edits);
            self.chosen.clear();
            self.add(node, None);
            // (The node and its script come and go together.)
            if let Some(node) = self.queue.pop().filter(|_| !self.queue.is_empty()) {
                self.queue.last_mut().expect("the script is there").extend(node);
            }
            format!("A new {}", c.on.facts().name)
        };
        self.settle(false);
        self.staged();
        self.find_chosen();
        self.say(format!("{who} runs the script {} now", theme::nice(name)), false);
    }
    /// The chosen node, if the script of that chapter is for its kind and it has none yet.
    fn takes(&self, c: &Chapter) -> Option<String> {
        self.node().filter(|n| self.chosen.len() == 1 && n.kind == c.on && n.script.is_empty()).map(|n| n.name.clone())
    }

    pub(super) fn help_space(&mut self, ui: &mut egui::Ui) {
        let mut ask: Option<Ask> = None;
        egui::Panel::left("pages").default_size(250.0).show(ui, |ui| {
            ui.add_space(4.0);
            let field = ui.add(theme::line(&mut self.help.find, "Find in the manual").finds());
            let words = self.help.find.trim().to_lowercase();
            let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            egui::ScrollArea::vertical().id_salt(words.is_empty()).auto_shrink(false).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                if !words.is_empty() {
                    /// So many are listed.
                    const MANY: usize = 60;
                    let all = seek::manual();
                    let list = seek::best(all, &words, Scope::Manual, MANY);
                    if list.is_empty() {
                        ui.label(theme::dim("There is nothing like that in the manual"));
                    }
                    for (i, f) in list.iter().enumerate() {
                        let r = ui.push_id(i, |ui| parts::Entry::new(false, &f.word).icon(f.icon, DIM).right(&f.home).show(ui)).inner;
                        if r.tip(f.brief.clone()).clicked() || enter && i == 0 {
                            ask = f.page().map(|p| Ask::Page(p.into()));
                        }
                    }
                    return;
                }
                let page = self.help.page.as_str();
                let mut line = |ui: &mut egui::Ui, name: &str, about: &str| {
                    let r = parts::Entry::new(page == name, &title(name)).show(ui);
                    if self.help.fresh && page == name && !ui.clip_rect().contains_rect(r.rect) {
                        r.scroll_to_me(Some(egui::Align::Center));
                    }
                    if (if about.is_empty() { r } else { r.tip(about) }).clicked() {
                        ask = Some(Ask::Page(name.into()));
                    }
                };
                for part in Part::ALL {
                    theme::section(ui, part.title(), true, |ui| guide::CHAPTERS.iter().filter(|c| c.part == part).for_each(|c| line(ui, c.title, c.brief)));
                }
                for g in Group::ALL {
                    theme::section_as(ui, g.title(), &format!("Nodes: {}", g.title().to_lowercase()), true, |ui| {
                        for f in Kind::ALL.iter().map(|k| k.facts()).filter(|f| f.group == g) {
                            line(ui, f.name, f.about.lines().next().unwrap_or(""));
                        }
                    });
                }
                theme::section(ui, "Functions", true, |ui| {
                    line(ui, EVERYWHERE, "What can be used in every script");
                    let mut homes: Vec<&str> = book::entries().iter().filter(|e| matches!(e.what, What::Function | What::Luau) && !e.home.is_empty()).map(|e| e.home.as_str()).filter(|h| Kind::named(h).is_none()).collect();
                    homes.sort_by_key(|h| h.to_lowercase());
                    homes.dedup();
                    homes.into_iter().for_each(|h| line(ui, h, ""));
                });
            });
        });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin { left: 22, right: 8, top: 8, bottom: 4 })).show(ui, |ui| {
            let (page, fresh) = (self.help.page.clone(), std::mem::take(&mut self.help.fresh));
            let mut area = egui::ScrollArea::vertical().id_salt("page").auto_shrink(false);
            if fresh && self.help.lit.is_none() {
                area = area.vertical_scroll_offset(0.0);
            }
            area.show(ui, |ui| {
                ui.set_max_width(WIDE);
                ui.add_space(6.0);
                ui.label(RichText::new(title(&page)).font(theme::heavy(24.0)).color(INK));
                match guide::chapter(&page) {
                    Some(c) => chapter_page(ui, c, self.takes(c), &mut ask),
                    None => self.listed_page(ui, &page, fresh, &mut ask),
                }
                ui.add_space(40.0);
            });
        });
        match ask {
            Some(Ask::Page(p)) => self.help.open(&p),
            Some(Ask::Space(s)) => self.space = s,
            Some(Ask::Take(c)) => self.take_example(c, false),
            Some(Ask::Give(c)) => self.take_example(c, true),
            Some(Ask::Add(k)) => {
                self.space = Space::Scene;
                self.add(Node::new(k, k.facts().name), None);
            }
            None => {}
        }
    }

    /// A page of the book: a kind of node, or a home of functions.
    fn listed_page(&self, ui: &mut egui::Ui, page: &str, fresh: bool, ask: &mut Option<Ask>) {
        let kind = Kind::named(page);
        if let Some(k) = kind {
            let f = k.facts();
            ui.label(RichText::new(f.about.replace('\n', " ")).size(WORDS));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if theme::hot(ui, Icon::Plus, "Add one to the scene").clicked() {
                    *ask = Some(Ask::Add(k));
                }
                if !f.godot.is_empty() {
                    ui.label(theme::dim(format!("In Godot: {}", f.godot)));
                }
            });
        }
        // Where it is told how it is used.
        let mut about = guide::about(page).peekable();
        if about.peek().is_some() {
            ui.add_space(6.0);
            let all = about.map(|c| format!("`{}`", c.title)).collect::<Vec<_>>().join(",  ");
            if let Some(p) = told(ui, &format!("Used in:  {all}"), 13.5) {
                *ask = Some(Ask::Page(p));
            }
        }
        let mut part = |title: &str, keep: &dyn Fn(&&Entry) -> bool| {
            let all: Vec<&Entry> = book::entries().iter().filter(keep).collect();
            if all.is_empty() {
                return;
            }
            ui.add_space(14.0);
            ui.label(RichText::new(title).font(theme::heavy(15.0)).color(DIM));
            for e in all {
                ui.add_space(3.0);
                let lit = self.help.lit.as_deref() == Some(e.name.as_str());
                let under = ui.painter().add(egui::Shape::Noop);
                let r = ui.vertical(|ui| entry(ui, e)).response.rect;
                if lit {
                    let r = r.with_max_x(ui.max_rect().right()).expand2(egui::vec2(8.0, 4.0));
                    ui.painter().set(under, egui::Shape::rect_filled(r, theme::ROUND, theme::LIT));
                    if fresh {
                        ui.scroll_to_rect(r, Some(egui::Align::Center));
                    }
                }
                ui.add_space(3.0);
            }
        };
        if page == EVERYWHERE {
            part("Called by the engine", &|e| e.what == What::Hook);
            part("Functions", &|e| e.what == What::Function && e.home.is_empty());
            part("Luau", &|e| e.what == What::Luau && e.home.is_empty());
        } else {
            part("Signals", &|e| e.what == What::Signal && e.home == page);
            part("Properties", &|e| e.what == What::Property && e.home == page);
            part("Functions", &|e| matches!(e.what, What::Function | What::Luau) && e.home == page);
            part("What it has", &|e| e.what == What::Field && e.home == page);
        }
        if kind.is_some() {
            ui.add_space(12.0);
            if let Some(p) = told(ui, "Every node has what stands under `Node` as well: where it is, its name, and more.", WORDS) {
                *ask = Some(Ask::Page(p));
            }
        }
    }
}

/// A page of the guide. `chosen` is the name of the node that could run its script.
fn chapter_page(ui: &mut egui::Ui, c: &'static Chapter, chosen: Option<String>, ask: &mut Option<Ask>) {
    ui.label(RichText::new(c.brief).size(WORDS).color(DIM));
    ui.add_space(4.0);
    if let Some((space, name, _)) = SPACES.iter().find(|s| s.1 == c.place) && theme::press(ui, Icon::Right, &format!("Go to {name}"), Press::Plain).clicked() {
        *ask = Some(Ask::Space(*space));
    }
    let (mut step, mut counts) = (0, false);
    for l in c.text.lines() {
        let go = if let Some(h) = l.strip_prefix("# ") {
            (step, counts) = (0, h.contains("steps"));
            ui.add_space(12.0);
            theme::head(ui, h);
            None
        } else if let Some(p) = l.strip_prefix("- ") {
            step += 1;
            ui.add_space(1.0);
            ui.horizontal_top(|ui| {
                // (The first steps are counted: one does them in order.)
                let (sign, _) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), Sense::hover());
                if c.title == FIRST && counts {
                    ui.painter().text(sign.center(), egui::Align2::CENTER_CENTER, step, theme::heavy(WORDS), HOT);
                } else {
                    ui.painter().circle_filled(sign.center(), 2.5, HOT);
                }
                ui.vertical(|ui| told(ui, p, WORDS)).inner
            }).inner
        } else {
            ui.add_space(3.0);
            told(ui, l, WORDS)
        };
        if let Some(p) = go {
            *ask = Some(Ask::Page(p));
        }
    }
    if c.title == GODOT {
        names_of_godot(ui, ask);
    }
    if !c.code.is_empty() {
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let on = c.on.facts().name;
            ui.label(theme::dim(format!("A script for a {on}")));
            if let Some(who) = chosen {
                if theme::hot(ui, Icon::Plus, &format!("Give it to {who}")).tip("The chosen node runs it. Undo takes it away again").clicked() {
                    *ask = Some(Ask::Give(c));
                }
            } else if c.alone() && theme::hot(ui, Icon::Plus, "Add it to the scene").tip(format!("A {on} with this script on it. Undo takes it out again")).clicked() {
                *ask = Some(Ask::Take(c));
            }
            if theme::press(ui, None, "Copy", Press::Plain).tip("Then Ctrl+V in a script").clicked() {
                ui.ctx().copy_text(c.code.into());
            }
        });
        ui.add_space(4.0);
        egui::Frame::new().fill(theme::WELL).stroke(Stroke::new(1.0, theme::EDGE)).corner_radius(theme::ROUND).inner_margin(12).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.add(egui::Label::new(super::code::colored(c.code.trim_end(), 13.0)).extend());
        });
    }
    // On to the next.
    let at = guide::CHAPTERS.iter().position(|o| o.title == c.title).unwrap_or(0);
    if let Some(next) = guide::CHAPTERS.get(at + 1) {
        ui.add_space(18.0);
        parts::rule_across(ui);
        ui.add_space(4.0);
        if let Some(p) = told(ui, &format!("Next:  `{}`", next.title), WORDS) {
            *ask = Some(Ask::Page(p));
        }
    }
}

/// What is called differently in Godot, side by side.
fn names_of_godot(ui: &mut egui::Ui, ask: &mut Option<Ask>) {
    /// Where the second column begins, in points.
    const SECOND: f32 = 330.0;
    let kinds = Kind::ALL.iter().map(|k| (k.facts().godot, k.facts().name)).filter(|k| !k.0.is_empty());
    for (i, (godot, ours)) in kinds.chain(guide::GODOT_WORDS.iter().copied()).enumerate() {
        let (rect, r) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 24.0), Sense::click());
        if i % 2 == 0 {
            ui.painter().rect_filled(rect, 4.0, theme::STRIP.gamma_multiply(0.6));
        }
        if r.hovered() {
            ui.painter().rect_filled(rect, 4.0, theme::OVER);
        }
        let put = |x: f32, t: &str, c| ui.painter().text(rect.left_center() + egui::vec2(x, 0.0), egui::Align2::LEFT_CENTER, t, egui::FontId::proportional(WORDS), c);
        put(8.0, godot, INK);
        put(SECOND, ours, LINK);
        if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            *ask = Some(Ask::Page(ours.into()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chapters_lead_to_workspaces_there_are() {
        for c in guide::CHAPTERS.iter().filter(|c| !c.place.is_empty()) {
            assert!(SPACES.iter().any(|s| s.1 == c.place), "{}", c.place);
        }
        assert!(leads("Walker.go") && leads("wait") && leads("Collect coins"));
        assert!(!leads("view") && !leads("coins"), "small words are properties and variables");
    }

    #[test]
    fn an_example_comes_into_the_game_whole_and_goes_in_one_step() {
        let mut d = Desk::new();
        d.project = std::sync::Arc::new(oz_lathe::project::Project::fresh("TRY"));
        let was = d.project.clone();
        d.take_example(guide::chapter("Make an enemy that hunts").unwrap(), false);
        let n = d.node().expect("it is chosen").clone();
        assert_eq!((n.kind, n.script.as_str(), n.text("moves")), (Kind::Walker, "make_an_enemy_that_hunts", "script".to_string()));
        d.undo(false);
        assert!(d.project.scripts.is_empty() && d.project.scenes["main"] == was.scenes["main"]);
        // The Sky that is there takes one, and no second Sky comes.
        let sky = d.sheet().unwrap().nodes.iter().find(|n| n.kind == Kind::Sky).unwrap().id;
        d.chosen = vec![sky];
        let c = guide::chapter("Let the sun rise and set").unwrap();
        assert!(d.takes(c).is_some() && !c.alone());
        d.take_example(c, true);
        assert!(!d.node().unwrap().script.is_empty() && d.takes(c).is_none());
    }

    #[test]
    fn the_manual_opens_where_it_was_asked_for() {
        let mut h = Help::default();
        h.open("world.ray");
        assert_eq!((h.page.as_str(), h.lit.as_deref()), ("world", Some("ray")));
        h.open("CharacterBody3D");
        assert_eq!(h.page, "Walker");
        h.open("nobody knows this");
        assert_eq!(h.page, "Scripts");
    }
}
