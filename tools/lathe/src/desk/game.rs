//! What a game says about itself: name, buttons, levels and players.

use super::{Desk, inspector::{name_of, row}, theme};
use bevy_egui::egui::{self, Key as K, RichText, vec2};
use oz_input::{bind::{Bind, KEYS}, pad::{Family, button_named}};
use oz_lathe::{doc::Shelf, edit::Edit, project::{Action, MOST_ACTIONS, clean}};
use theme::HOT;

/// Which button waits for a key.
#[derive(Default)]
pub struct Bench {
    waiting: Option<(usize, usize)>,
}

/// The buttons of a controller that games can have.
const PADS: [&str; 12] = ["south", "east", "west", "north", "left_shoulder", "right_shoulder", "left_trigger", "right_trigger", "left_stick", "right_stick", "dpad_down", "dpad_left"];

fn pad_name(id: &str) -> String {
    button_named(id).map_or(id.replace('_', " ").to_uppercase(), |b| format!("{}  (PS: {})", Family::Xbox.label(b), Family::PlayStation.label(b)))
}

impl Desk {
    pub(super) fn game_space(&mut self, ui: &mut egui::Ui) {
        let was = self.project.about.clone();
        let mut a = was.clone();
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                ui.columns(2, |cols| {
                    let ui = &mut cols[0];
                    theme::head(ui, "THE GAME");
                    row(ui, "name", "What it is called.", false, |ui| { ui.add(egui::TextEdit::singleline(&mut a.title).font(theme::heavy(16.0)).desired_width(f32::INFINITY)); });
                    row(ui, "in one line", "Stands under its name.", false, |ui| { ui.add(egui::TextEdit::singleline(&mut a.tagline).desired_width(f32::INFINITY)); });
                    row(ui, "color", "Of its menus.", false, |ui| { theme::color(ui, &mut a.accent); });
                    row(ui, "most players", "How many can play together. 1 is alone.", false, |ui| { ui.add(egui::Slider::new(&mut a.most, 1..=8)); });
                    row(ui, "begins with", "The scene it begins with.", false, |ui| { if let Some(s) = name_of(ui, &self.project, "start", Shelf::Scenes, &a.start) { a.start = s; } });
                    row(ui, "song", "Plays in its menus.", false, |ui| { if let Some(s) = name_of(ui, &self.project, "menu song", Shelf::Songs, &a.song) { a.song = s; } });
                    ui.add_space(10.0);
                    theme::head(ui, "LEVELS");
                    ui.label(theme::dim("Scenes that can be chosen before playing, in this order. None: it always begins at the start."));
                    let mut deed = None;
                    for (i, l) in a.levels.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("{}", i + 1)).font(theme::heavy(12.0)).color(HOT));
                            ui.label(l);
                            if theme::sign(ui, "^", "Earlier").clicked() && i > 0 {
                                deed = Some((i, true));
                            }
                            if theme::sign(ui, "x", "Takes it out").clicked() {
                                deed = Some((i, false));
                            }
                        });
                    }
                    if let Some((i, up)) = deed {
                        if up { a.levels.swap(i, i - 1); } else { a.levels.remove(i); }
                    }
                    ui.menu_button("+ LEVEL", |ui| {
                        for s in self.project.scenes.keys() {
                            if !a.levels.contains(s) && ui.button(s).clicked() {
                                a.levels.push(s.clone());
                            }
                        }
                    });
                    let ui = &mut cols[1];
                    theme::head(ui, "BUTTONS");
                    ui.label(theme::dim("Moving and looking are there already. Whoever plays can put these elsewhere, and prompts follow. In a script: player:hit(\"jump\")"));
                    let mut gone = None;
                    for (i, b) in a.actions.iter_mut().enumerate() {
                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            ui.push_id(i, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(theme::dim("ID"));
                                    if ui.add(egui::TextEdit::singleline(&mut b.id).font(theme::code(12.5)).desired_width(90.0)).changed() {
                                        b.id = clean(&b.id);
                                    }
                                    ui.label(theme::dim("SHOWN AS"));
                                    ui.add(egui::TextEdit::singleline(&mut b.title).desired_width(110.0));
                                    if theme::sign(ui, "x", "Takes it out").clicked() {
                                        gone = Some(i);
                                    }
                                });
                                ui.add(egui::TextEdit::singleline(&mut b.about).hint_text("What it is good for").desired_width(f32::INFINITY));
                                ui.horizontal(|ui| {
                                    for slot in 0..2 {
                                        let waits = self.game.waiting == Some((i, slot));
                                        let word = if waits { "PRESS A KEY".to_string() } else { b.keys.get(slot).cloned().unwrap_or_else(|| "-".into()) };
                                        if theme::choice(ui, waits, word).on_hover_text("Click, then press the key or the mouse button").clicked() {
                                            self.game.waiting = Some((i, slot));
                                        }
                                    }
                                    egui::ComboBox::from_id_salt("pad").selected_text(pad_name(&b.pad)).width(150.0).show_ui(ui, |ui| PADS.iter().for_each(|p| { ui.selectable_value(&mut b.pad, p.to_string(), pad_name(p)); }));
                                });
                            });
                        });
                    }
                    if let Some(i) = gone {
                        a.actions.remove(i);
                    }
                    if a.actions.len() < MOST_ACTIONS && ui.add(egui::Button::new("+ BUTTON").min_size(vec2(90.0, 24.0))).clicked() {
                        let n = a.actions.len() + 1;
                        let pad = PADS.iter().find(|p| !a.actions.iter().any(|b| b.pad == **p)).unwrap_or(&"north");
                        a.actions.push(Action::new(&format!("button_{n}"), &format!("BUTTON {n}"), "", &[], pad));
                    }
                });
            });
        });
        if let Some((i, slot)) = self.game.waiting && let Some(b) = a.actions.get_mut(i) {
            if let Some(key) = pressed(ui.ctx()) {
                self.game.waiting = None;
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

/// The key or mouse button that was just pressed, by its name in the settings. `Some(None)`: no.
fn pressed(ctx: &egui::Context) -> Option<Option<String>> {
    ctx.input(|i| {
        for e in &i.events {
            match e {
                egui::Event::Key { key: K::Escape, pressed: true, .. } => return Some(None),
                egui::Event::Key { key, pressed: true, .. } => {
                    let name = key.name().to_uppercase();
                    let same = |k: &&(bevy::prelude::KeyCode, &str)| k.1.replace([' ', '_'], "") == name.replace(' ', "") || k.1.strip_prefix("DIGIT") == Some(&name);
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
