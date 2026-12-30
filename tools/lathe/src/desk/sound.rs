//! Where noises are made: a few waves at once, each with its sliders, and dice.

use super::{Desk, Hear, inspector::{control, row}, theme};
use bevy_egui::egui::{self, Color32, Key as K, Modifiers as M, RichText, Sense, Stroke, pos2, vec2};
use oz_lathe::{assets::{PRESETS, Sound, TONE, Tone, tone}, doc::Shelf, value::Value};
use theme::HOT;

/// What was last seen, to play it again after a change.
#[derive(Default)]
pub struct Bench {
    dice: u64,
    /// The picture of the wave, and of what.
    wave: Option<(Sound, Vec<f32>)>,
    /// To be heard as soon as it is made.
    soon: Option<f32>,
}

impl Desk {
    pub(super) fn sound_space(&mut self, ui: &mut egui::Ui) {
        let Some((name, was)) = self.opened(Shelf::Sounds).and_then(|n| Some((n.clone(), self.project.sounds.get(&n)?.clone()))) else {
            egui::CentralPanel::default().show(ui, |ui| super::empty(ui, "NO SOUND IS OPEN. + NEW MAKES ONE."));
            return;
        };
        let mut s = was.clone();
        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                if theme::hot(ui, "> HEAR IT").on_hover_text("Space").clicked() || !ui.ctx().text_edit_focused() && ui.input_mut(|i| i.consume_key(M::NONE, K::Space)) {
                    self.hear.push(Hear::Named(name.clone()));
                }
                if ui.button("SHAKE IT").on_hover_text("A little different: throw the dice until you like it").clicked() {
                    self.sound.dice += 1;
                    s = s.shaken(self.sound.dice);
                }
                ui.label(theme::dim(format!("{:.2} SECONDS", s.seconds())));
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(theme::dim("BEGIN WITH"));
                for p in PRESETS {
                    if ui.button(p).clicked() {
                        self.sound.dice += 1;
                        s = Sound::preset(p, self.sound.dice);
                    }
                }
            });
            // How it swings.
            if self.sound.wave.as_ref().is_none_or(|w| w.0 != s) {
                self.sound.wave = Some((s.clone(), crate::tune::wave(&s, 600)));
            }
            let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 110.0), Sense::click());
            ui.painter().rect_filled(rect, 6.0, theme::WELL);
            if let Some((_, w)) = &self.sound.wave {
                let step = rect.width() / w.len().max(1) as f32;
                for (i, v) in w.iter().enumerate() {
                    let x = rect.left() + (i as f32 + 0.5) * step;
                    let h = (v.abs() * rect.height() * 0.48).max(0.5);
                    let c = HOT.lerp_to_gamma(Color32::from_rgb(255, 230, 150), v.abs());
                    ui.painter().line_segment([pos2(x, rect.center().y - h), pos2(x, rect.center().y + h)], Stroke::new(step.max(1.0), c));
                }
            }
            if r.clicked() {
                self.hear.push(Hear::Named(name.clone()));
            }
            row(ui, "echo", "How much the place answers.", s.echo > 0.0, |ui| { ui.add(egui::Slider::new(&mut s.echo, 0.0..=1.0).step_by(0.05)); });
            ui.separator();
            egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    let mut gone = None;
                    let many = s.tones.len();
                    for (i, t) in s.tones.iter_mut().enumerate() {
                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            ui.push_id(i, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(236.0);
                                    ui.horizontal(|ui| {
                                        theme::head(ui, &format!("LAYER {}", i + 1));
                                        if many > 1 && ui.button("REMOVE").clicked() {
                                            gone = Some(i);
                                        }
                                    });
                                    for p in TONE {
                                        let mut new = None;
                                        if row(ui, p.name, p.about, t.contains_key(p.name) && tone(t, p.name) != (p.usual)(), |ui| new = control(ui, &self.project, &[], p.name, p.sort, &tone(t, p.name))) {
                                            t.remove(p.name);
                                        }
                                        if let Some(v) = new {
                                            t.insert(p.name.into(), v);
                                        }
                                    }
                                });
                            });
                        });
                    }
                    if let Some(i) = gone {
                        s.tones.remove(i);
                    }
                    if s.tones.len() < 6 && ui.button(RichText::new("+ LAYER").size(15.0)).clicked() {
                        s.tones.push(Tone::from([("wave".into(), Value::from("sine")), ("pitch".into(), Value::from(330.0))]));
                    }
                });
            });
        });
        // Every change is heard once the hand is off it, and it has been made.
        let dt = ui.input(|i| i.stable_dt).min(0.1);
        if s != was {
            self.sound.soon = Some(0.22);
            self.put(Shelf::Sounds, &name, &s);
        } else if let Some(left) = &mut self.sound.soon && !ui.input(|i| i.pointer.any_down()) {
            *left -= dt;
            if *left < 0.0 {
                self.sound.soon = None;
                self.hear.push(Hear::Named(name));
            }
        }
    }
}
