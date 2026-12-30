//! The manual inside the desk. It is `oz_lathe::book`, nothing else.

use super::parts::{self, Tip};
use super::{Desk, Space, theme};
use bevy_egui::egui::{self, RichText};
use oz_lathe::{book::{self, Entry, What}, kinds::{Group, Kind}};
use theme::{DIM, GO, HOT, INK};

/// What is open.
pub struct Help {
    find: String,
    page: String,
    before: Vec<String>,
}

impl Default for Help {
    fn default() -> Self {
        Self { find: String::new(), page: FIRST.into(), before: Vec::new() }
    }
}

const FIRST: &str = "First steps";
/// What a game is made of, in the order one needs it.
const STEPS: &[(&str, &str)] = &[
    ("Nodes", "A scene is a tree of nodes, and each does one thing: a Solid is a block, a Lamp shines, a Zone notices who comes in. Choose one and the right side shows everything there is to change about it. Point at a name to read what it does."),
    ("Scenes in scenes", "Whatever you want more than once is a scene of its own: a coin, an enemy, a door. Drag it into others as often as you like. Change it, and all of them change."),
    ("Players", "Make a scene with a Walker on top, a Robot and a Camera in it. Put a Start into your level and name that scene. Everybody who plays gets one of their own, friends over the internet too: there is nothing else to do for co-op."),
    ("Scripts", "Right-click a node, New script for it. `function start()` runs once, `function tick(dt)` sixty times a second. A Zone calls `function enter(who)`. While you type, everything that fits is offered, with what it does."),
    ("Your own sliders", "`local speed = export(\"speed\", 5, \"How fast it goes.\")` puts a slider for this node into the inspector, with your words as its help."),
    ("Waiting", "`wait(2)` waits two seconds, right in the middle of a function. The rest of the game goes on."),
    ("Things on the screen", "A Label with the text `{coins}` shows the variable `coins` of the script around it, always as it is."),
    ("While it runs", "Press Play and change whatever you like: a color, a number, a script. The game goes on with it at once."),
    ("Making things", "Model builds from simple forms, melts them together and makes them move. Paper makes a flat one. Sprite draws pixels, and Puppet makes a model of them. Sound makes noises from a few waves, Song writes music. Tiles are what a Grid is laid with."),
    ("Showing it", "Whole game plays it with menus, settings and friends. LATHE > Make a program of it gives one file that anybody can start, on Windows and Linux too."),
];

impl Help {
    /// Opens a page: a kind of node, a home of functions, or the one something is explained on.
    pub fn open(&mut self, what: &str) {
        let page = if book::libraries().contains(&what) || Kind::named(what).is_some() || what == FIRST {
            what.to_string()
        } else {
            let e = book::find(what).first().copied();
            e.map_or(FIRST.to_string(), |e| if e.what == What::Property || e.what == What::Signal || !e.home.is_empty() { e.home.clone() } else { "Everywhere".into() })
        };
        if page != self.page {
            self.before.push(std::mem::replace(&mut self.page, page));
        }
        self.find.clear();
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

impl Desk {
    pub(super) fn help_space(&mut self, ui: &mut egui::Ui) {
        let mut go: Option<String> = None;
        egui::Panel::left("pages").default_size(230.0).show(ui, |ui| {
            ui.add_space(4.0);
            ui.add(theme::line(&mut self.help.find, "Find anything").finds());
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                let words = self.help.find.to_lowercase();
                let mut line = |ui: &mut egui::Ui, name: &str, shown: &str| {
                    if parts::Entry::new(self.help.page == name, &theme::nice(shown)).show(ui).clicked() {
                        go = Some(name.into());
                    }
                };
                if words.is_empty() {
                    line(ui, FIRST, FIRST);
                    ui.add_space(6.0);
                    ui.label(theme::dim("Scripts"));
                    line(ui, "Everywhere", "everywhere");
                    let mut homes: Vec<&str> = book::entries().iter().filter(|e| matches!(e.what, What::Function | What::Luau) && !e.home.is_empty()).map(|e| e.home.as_str()).collect();
                    homes.sort_by_key(|h| h.to_lowercase());
                    homes.dedup();
                    for h in homes.into_iter().filter(|h| Kind::named(h).is_none()) {
                        line(ui, h, h);
                    }
                    for g in Group::ALL {
                        ui.add_space(6.0);
                        ui.label(RichText::new(theme::nice(g.title())).size(13.0).color(theme::of_group(g)));
                        for k in Kind::ALL.iter().filter(|k| k.facts().group == g) {
                            line(ui, k.facts().name, k.facts().name);
                        }
                    }
                } else {
                    // Names first, then what is only mentioned.
                    let named = book::entries().iter().filter(|e| e.name.to_lowercase().contains(&words));
                    let told = book::entries().iter().filter(|e| !e.name.to_lowercase().contains(&words) && e.about.to_lowercase().contains(&words));
                    for (i, e) in named.chain(told).take(70).enumerate() {
                        let shown = if e.home.is_empty() { e.name.clone() } else { format!("{}  ({})", e.name, e.home) };
                        ui.push_id(i, |ui| {
                            let r = parts::Entry::new(false, &shown).show(ui);
                            if r.tip(e.brief()).clicked() {
                                go = Some(if e.what == What::Kind { e.name.clone() } else if e.home.is_empty() { "Everywhere".into() } else { e.home.clone() });
                            }
                        });
                    }
                }
            });
        });
        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.add_enabled_ui(!self.help.before.is_empty(), |ui| theme::press(ui, super::icons::Icon::Back, "Back", theme::Press::Plain)).inner.clicked() && let Some(p) = self.help.before.pop() {
                    self.help.page = p;
                }
                ui.label(RichText::new(theme::nice(&self.help.page)).font(theme::heavy(22.0)).color(theme::INK));
            });
            parts::rule(ui);
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                ui.set_max_width(720.0);
                let page = self.help.page.clone();
                if page == FIRST {
                    for (title, text) in STEPS {
                        ui.add_space(8.0);
                        theme::head(ui, title);
                        entry(ui, &Entry { what: What::Kind, home: String::new(), name: String::new(), line: String::new(), about: (*text).into() });
                    }
                    ui.add_space(14.0);
                    ui.label(theme::dim("Every word in here that explains a node, a property or a function comes from the program itself."));
                    return;
                }
                if let Some(k) = Kind::named(&page) {
                    let f = k.facts();
                    ui.label(RichText::new(f.about).size(14.0));
                    if !f.godot.is_empty() {
                        ui.label(theme::dim(format!("In Godot: {}", f.godot)));
                    }
                    ui.add_space(6.0);
                    if theme::hot(ui, super::icons::Icon::Plus, "Add one to the scene").clicked() {
                        self.space = Space::Scene;
                        self.add(oz_lathe::scene::Node::new(k, f.name), None);
                    }
                }
                let mut part = |title: &str, keep: &dyn Fn(&&Entry) -> bool| {
                    let all: Vec<&Entry> = book::entries().iter().filter(keep).collect();
                    if all.is_empty() {
                        return;
                    }
                    ui.add_space(12.0);
                    ui.label(RichText::new(title).font(theme::heavy(14.0)).color(DIM));
                    for e in all {
                        ui.add_space(5.0);
                        entry(ui, e);
                    }
                };
                if page == "Everywhere" {
                    part("Called by the engine", &|e| e.what == What::Hook);
                    part("Functions", &|e| e.what == What::Function && e.home.is_empty());
                    part("Luau", &|e| e.what == What::Luau && e.home.is_empty());
                } else {
                    part("Signals", &|e| e.what == What::Signal && e.home == page);
                    part("Properties", &|e| e.what == What::Property && e.home == page);
                    part("Functions", &|e| matches!(e.what, What::Function | What::Luau) && e.home == page);
                    part("What it has", &|e| e.what == What::Field && e.home == page);
                }
            });
        });
        if let Some(p) = go {
            self.help.before.push(std::mem::replace(&mut self.help.page, p));
        }
    }
}
