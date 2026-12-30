//! What a game says about itself: name, buttons, levels and players.

use super::parts::{self, Slide, Pick, Tip};
use super::{Desk, inspector::{name_of, row}, theme};
use bevy_egui::egui::{self, Key as K, RichText};
use oz_input::{bind::{Bind, KEYS}, pad::{Family, button_named}};
use oz_lathe::{doc::Shelf, edit::Edit, project::{Action, MOST_ACTIONS, clean}};
use theme::HOT;

/// Which button waits for a key.
#[derive(Default)]
pub struct Bench {
    waiting: Option<(usize, usize)>,
    /// The mouse button that was just taken is still down: letting it go is no click.
    deaf: bool,
}

/// The buttons of a controller that games can have.
const PADS: [&str; 12] = ["south", "east", "west", "north", "left_shoulder", "right_shoulder", "left_trigger", "right_trigger", "left_stick", "right_stick", "dpad_down", "dpad_left"];

fn pad_name(id: &str) -> String {
    button_named(id).map_or(id.replace('_', " ").to_uppercase(), |b| format!("{}  (ps: {})", Family::Xbox.label(b), Family::PlayStation.label(b)))
}

/// How wide the page is at most, in points.
const WIDEST: f32 = 1_040.0;

impl Desk {
    pub(super) fn game_space(&mut self, ui: &mut egui::Ui) {
        let was = self.project.about.clone();
        let mut a = was.clone();
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                // (Lines that go from one end of a wide screen to the other are hard to read.)
                ui.set_max_width(WIDEST);
                ui.columns(2, |cols| {
                    cols[0].vertical(|ui| {
                    theme::head(ui, "The game");
                    row(ui, "name", "What it is called.", false, |ui| { ui.add(theme::line(&mut a.title, "").font(theme::heavy(15.0))); });
                    row(ui, "in one line", "Stands under its name.", false, |ui| { ui.add(theme::line(&mut a.tagline, "")); });
                    row(ui, "color", "Of its menus.", false, |ui| { parts::color(ui, &mut a.accent); });
                    row(ui, "most players", "How many can play together. 1 is alone.", false, |ui| { ui.add(Slide::new(&mut a.most, 1..=8)); });
                    row(ui, "begins with", "The scene it begins with.", false, |ui| { if let Some(s) = name_of(ui, &self.project, "start", Shelf::Scenes, &a.start) { a.start = s; } });
                    row(ui, "song", "Plays in its menus.", false, |ui| { if let Some(s) = name_of(ui, &self.project, "menu song", Shelf::Songs, &a.song) { a.song = s; } });
                    row(ui, "own menu", "For a game with a main menu of its own: it begins at once. The menu every game gets, with friends and settings, comes when one leaves.", false, |ui| { theme::tick(ui, &mut a.own_menu); });
                    ui.add_space(10.0);
                    theme::head(ui, "Levels");
                    ui.label(theme::dim("Scenes that can be chosen before playing, in this order. None: it always begins at the start."));
                    let mut deed = None;
                    for (i, l) in a.levels.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("{}", i + 1)).font(theme::heavy(12.0)).color(HOT));
                            ui.label(l);
                            if theme::sign(ui, super::icons::Icon::Up, "Earlier").clicked() && i > 0 {
                                deed = Some((i, true));
                            }
                            if theme::sign(ui, super::icons::Icon::Cross, "Takes it out").clicked() {
                                deed = Some((i, false));
                            }
                        });
                    }
                    if let Some((i, up)) = deed {
                        if up { a.levels.swap(i, i - 1); } else { a.levels.remove(i); }
                    }
                    theme::menu(ui, super::icons::Icon::Plus, "Level", |ui| {
                        for s in self.project.scenes.keys() {
                            if !a.levels.contains(s) && parts::act(ui, s).clicked() {
                                a.levels.push(s.clone());
                            }
                        }
                    });
                    });
                    cols[1].vertical(|ui| {
                    theme::head(ui, "Buttons");
                    ui.label(theme::dim("Moving and looking are there already. Whoever plays can put these elsewhere, and prompts follow. In a script: player:hit(\"jump\")"));
                    let mut gone = None;
                    for (i, b) in a.actions.iter_mut().enumerate() {
                        egui::Frame::new().fill(theme::STRIP).stroke(egui::Stroke::new(1.0, theme::EDGE)).corner_radius(8).inner_margin(10).show(ui, |ui| {
                            ui.push_id(i, |ui| {
                                ui.horizontal(|ui| {
                                    if ui.add(theme::line(&mut b.id, "jump").font(theme::code(12.5)).wide(100.0)).lost_focus() {
                                        b.id = clean(&b.id);
                                    }
                                    ui.label(theme::dim("in scripts, shown as"));
                                    ui.add(theme::line(&mut b.title, "Jump").wide(120.0));
                                    if theme::sign(ui, super::icons::Icon::Cross, "Takes it out").clicked() {
                                        gone = Some(i);
                                    }
                                });
                                ui.add(theme::line(&mut b.about, "What it is good for"));
                                ui.horizontal(|ui| {
                                    for slot in 0..2 {
                                        let waits = self.game.waiting == Some((i, slot));
                                        let word = if waits { "Press a key".to_string() } else { b.keys.get(slot).map_or_else(|| "-".into(), |k| theme::nice(k.to_lowercase())) };
                                        if theme::press(ui, None, &word, if waits { theme::Press::On } else { theme::Press::Plain }).tip("Click, then press the key or the mouse button").clicked() && !self.game.deaf {
                                            self.game.waiting = Some((i, slot));
                                        }
                                    }
                                    Pick::new("pad").now(pad_name(&b.pad)).wide(150.0).show(ui, |ui| PADS.iter().for_each(|p| { parts::option_of(ui, &mut b.pad, p.to_string(), pad_name(p)); }));
                                });
                            });
                        });
                    }
                    if let Some(i) = gone {
                        a.actions.remove(i);
                    }
                    if a.actions.len() < MOST_ACTIONS && theme::press(ui, super::icons::Icon::Plus, "Button", theme::Press::Plain).clicked() {
                        let pad = PADS.iter().find(|p| !a.actions.iter().any(|b| b.pad == **p)).unwrap_or(&"north");
                        let id = free_id(&a.actions);
                        a.actions.push(Action::new(&id, &id.replace('_', " ").to_uppercase(), "", &[], pad));
                    }
                    });
                });
            });
        });
        // (While one is typed it may be the same as another for a moment.)
        for i in 1..a.actions.len() {
            let typing = ui.ctx().memory(|m| m.focused().is_some());
            if !typing && a.actions[..i].iter().any(|b| b.id == a.actions[i].id) {
                a.actions[i].id = free_id(&a.actions);
            }
        }
        if !ui.input(|i| i.pointer.any_down()) {
            self.game.deaf = false;
        }
        if let Some((i, slot)) = self.game.waiting && let Some(b) = a.actions.get_mut(i) {
            if let Some(key) = pressed(ui.ctx()) {
                self.game.waiting = None;
                self.game.deaf = ui.input(|i| i.pointer.any_down());
                if let Some(key) = key {
                    b.keys.resize(b.keys.len().max(slot + 1), "-".into());
                    b.keys[slot] = key;
                    b.keys.retain(|k| Bind::parse(k).is_some());
                }
            }
        } else {
            self.game.waiting = None;
        }
        if a != was {
            self.edit(vec![Edit::About(Box::new(a))]);
        }
    }
}

/// A name for a button that no other has.
fn free_id(all: &[Action]) -> String {
    (1..).map(|n| format!("button_{n}")).find(|id| all.iter().all(|b| b.id != *id)).unwrap_or_default()
}

/// What the desk's own names of keys are in the settings, where they differ.
const NAMED: &[(K, &str)] = &[
    (K::Minus, "-"), (K::Equals, "="), (K::OpenBracket, "["), (K::CloseBracket, "]"), (K::Backtick, "`"), (K::Comma, ","), (K::Period, "."), (K::Slash, "/"), (K::Backslash, "\\"), (K::Semicolon, ";"), (K::Quote, "'"),
    (K::PageUp, "PGUP"), (K::PageDown, "PGDN"), (K::ArrowUp, "UP"), (K::ArrowDown, "DOWN"), (K::ArrowLeft, "LEFT"), (K::ArrowRight, "RIGHT"),
];

/// The key or mouse button that was just pressed, by its name in the settings. `Some(None)`: no.
fn pressed(ctx: &egui::Context) -> Option<Option<String>> {
    ctx.input(|i| {
        for e in &i.events {
            match e {
                egui::Event::Key { key: K::Escape, pressed: true, .. } => return Some(None),
                egui::Event::Key { key, pressed: true, .. } => {
                    let name = NAMED.iter().find(|(k, _)| k == key).map_or_else(|| key.name().to_uppercase(), |(_, n)| n.to_string());
                    let same = |k: &&(bevy::prelude::KeyCode, &str)| k.1.replace([' ', '_'], "") == name.replace(' ', "") || k.1.strip_prefix("Digit") == Some(&name);
                    if let Some(k) = KEYS.iter().find(same) {
                        return Some(Some(Bind::Key(k.0).name().replace(' ', "_")));
                    }
                }
                egui::Event::PointerButton { button: egui::PointerButton::Middle, pressed: true, .. } => return Some(Some("MOUSE_MIDDLE".into())),
                egui::Event::PointerButton { button: egui::PointerButton::Secondary, pressed: true, .. } => return Some(Some("MOUSE_RIGHT".into())),
                egui::Event::PointerButton { button: egui::PointerButton::Primary, pressed: true, .. } => return Some(Some("MOUSE_LEFT".into())),
                _ => {}
            }
        }
        if i.modifiers.shift { Some(Some("SHIFT_LEFT".into())) } else if i.modifiers.ctrl { Some(Some("CONTROL_LEFT".into())) } else { None }
    })
}
