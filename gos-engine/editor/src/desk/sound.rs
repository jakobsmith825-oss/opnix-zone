//! Where noises are made: a few waves at once, each with its sliders, and dice.

use super::parts::{self, Slide, Tip};
use super::{Desk, icons::Icon, inspector::row, theme};
use bevy_egui::egui::{self, Color32, Key as K, Modifiers as M, Sense, Stroke, pos2, vec2};
use gos_core::{assets::{PRESETS, Sound, TONE, Tone, tone}, doc::{Shelf, Sort}, value::Value};
use theme::{HOT, Press};

/// What belongs together among the numbers of a layer. (`wave` has buttons of its own.)
const FAMILIES: [(&str, &[&str]); 3] = [
    ("Pitch", &["pitch", "slide", "wobble", "wobble_rate", "leap", "leap_after"]),
    ("Time", &["after", "rise", "hold", "fade"]),
    ("Strength", &["volume", "grit"]),
];
/// So many layers a sound may have.
const MOST: usize = 6;

/// What was last seen, to play it again after a change.
#[derive(Default)]
pub struct Bench {
    dice: u64,
    /// The picture of the wave, and of what.
    wave: Option<(Sound, Vec<f32>)>,
    /// To be heard as soon as the hand is off it.
    soon: bool,
    /// Which sound was open last: another one is heard when it is opened.
    seen: String,
}

/// One number of a layer as a slider. True when it was changed.
fn number(ui: &mut egui::Ui, t: &mut Tone, name: &str) {
    let Some(p) = TONE.iter().find(|p| p.name == name) else { return };
    let (own, now) = (t.contains_key(name) && tone(t, name) != (p.usual)(), tone(t, name));
    let Sort::Number(low, high, step) = p.sort else { return };
    let mut n = now.number();
    let mut moved = false;
    let back = row(ui, name, p.about, own, |ui| {
        let wide = ui.available_width();
        // (Where nothing is the middle, both ways are alike; else small steps matter most.)
        moved = ui.add(Slide::new(&mut n, low..=high).step_by(step as f64).max_decimals(if step >= 1.0 { 0 } else { 3 }).logarithmic(low >= 0.0 && high > 1.5).wide(wide)).changed();
    });
    if back {
        t.remove(name);
    } else if moved {
        t.insert(name.into(), Value::Number(n));
    }
}

impl Desk {
    pub(super) fn sound_space(&mut self, ui: &mut egui::Ui) {
        let Some((name, was)) = self.opened(Shelf::Sounds).and_then(|n| Some((n.clone(), self.project.sounds.get(&n)?.clone()))) else {
            egui::CentralPanel::default().show(ui, |ui| super::empty(ui, Icon::Shelf(Shelf::Sounds), "No sound is open"));
            return;
        };
        let mut s = was.clone();
        let mut hear = false;
        egui::Panel::top("sound tools").frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(10, 6))).show(ui, |ui| {
            ui.horizontal(|ui| {
                hear |= theme::hot(ui, Icon::Play, "Play").tip("Plays it (Space)").clicked() || !ui.ctx().text_edit_focused() && ui.input_mut(|i| i.consume_key(M::NONE, K::Space));
                if theme::press(ui, Icon::Dice, "Vary", Press::Plain).tip("A little different each time, until you like it").clicked() {
                    self.sound.dice += 1;
                    s = s.shaken(self.sound.dice);
                    hear = true;
                }
                parts::rule(ui);
                ui.label(theme::dim("Start from"));
                egui::ScrollArea::horizontal().show(ui, |ui| ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    for p in PRESETS {
                        if theme::press(ui, None, &theme::nice(p), Press::Plain).tip("Another one of this kind each time").clicked() {
                            self.sound.dice += 1;
                            s = Sound::preset(p, self.sound.dice);
                            hear = true;
                        }
                    }
                }));
            });
        });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::PANEL).inner_margin(10)).show(ui, |ui| {
            hear |= self.wave_picture(ui, &s);
            ui.add_space(4.0);
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                let mut gone = None;
                let many = s.tones.len();
                for (i, t) in s.tones.iter_mut().enumerate() {
                    ui.push_id(i, |ui| gone = layer(ui, i, t, many > 1).then_some(i).or(gone));
                    ui.add_space(8.0);
                }
                if let Some(i) = gone {
                    s.tones.remove(i);
                    hear = true;
                }
                ui.horizontal(|ui| {
                    if ui.add_enabled_ui(many < MOST, |ui| theme::press(ui, Icon::Plus, "Layer", Press::Plain)).inner.tip("One more wave at the same time, or a little later").clicked() {
                        s.tones.push(Tone::from([("wave".into(), Value::from("sine")), ("pitch".into(), Value::from(330.0))]));
                        hear = true;
                    }
                    ui.add_space(12.0);
                    ui.scope(|ui| {
                        ui.set_max_width(320.0);
                        if row(ui, "echo", "How much the place answers.", s.echo > 0.0, |ui| { let w = ui.available_width(); ui.add(Slide::new(&mut s.echo, 0.0..=1.0).step_by(0.05).wide(w)); }) {
                            s.echo = 0.0;
                        }
                    });
                });
            });
        });
        // One that is opened is heard, and every change once the hand is off it.
        hear |= self.sound.seen != name;
        self.sound.seen.clone_from(&name);
        if s != was {
            self.sound.soon = true;
            self.put(Shelf::Sounds, &name, &s);
        }
        if hear || self.sound.soon && !ui.input(|i| i.pointer.any_down()) {
            self.sound.soon = false;
            self.ears.sound(&s);
        }
    }

    /// How it swings from its beginning to its end, and where it is while it is heard. True when
    /// it is clicked.
    fn wave_picture(&mut self, ui: &mut egui::Ui, s: &Sound) -> bool {
        /// How tall it is, how much room its times get at the lower edge, and how wide a stroke is, in points.
        const TALL: f32 = 128.0;
        const TIMES: f32 = 18.0;
        const STROKE: f32 = 3.0;
        let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), TALL), Sense::click());
        let strokes = (rect.width() / STROKE) as usize;
        // (While one pulls at a slider it is drawn anew each time, which is little work.)
        if self.sound.wave.as_ref().is_none_or(|w| w.0 != *s || w.1.len().abs_diff(strokes) > 4) {
            self.sound.wave = Some((s.clone(), crate::tune::wave(s, strokes)));
        }
        let p = ui.painter_at(rect);
        p.rect(rect, theme::ROUND, theme::WELL, Stroke::new(1.0, if r.hovered() { theme::EDGE_OVER } else { theme::EDGE }), egui::StrokeKind::Inside);
        let long = crate::tune::long(s);
        let x = |t: f32| rect.left() + t / long * rect.width();
        let field = rect.with_max_y(rect.bottom() - TIMES);
        let each = [0.05, 0.1, 0.25, 0.5, 1.0].into_iter().find(|e| long / e <= 10.0).unwrap_or(2.0);
        for i in 0..=(long / each) as usize {
            let t = i as f32 * each;
            p.vline(x(t), field.y_range(), Stroke::new(1.0, Color32::from_white_alpha(9)));
            p.text(pos2(x(t) + 4.0, rect.bottom() - 3.0), egui::Align2::LEFT_BOTTOM, format!("{t:.2}").trim_end_matches('0').trim_end_matches('.'), egui::FontId::proportional(11.0), theme::DIM);
        }
        p.text(rect.right_bottom() - vec2(6.0, 3.0), egui::Align2::RIGHT_BOTTOM, format!("{:.2} s", s.seconds()), egui::FontId::proportional(11.0), theme::SOFT);
        let now = self.ears.since().filter(|t| *t < long).map(x);
        if let Some((_, w)) = &self.sound.wave {
            let step = rect.width() / w.len().max(1) as f32;
            for (i, v) in w.iter().enumerate() {
                let at = rect.left() + (i as f32 + 0.5) * step;
                let h = (v * field.height() * 0.46).max(0.6);
                let c = HOT.lerp_to_gamma(Color32::from_rgb(255, 230, 150), *v);
                let c = if now.is_some_and(|n| at > n) { c.gamma_multiply(0.45) } else { c };
                p.line_segment([pos2(at, field.center().y - h), pos2(at, field.center().y + h)], Stroke::new((step - 1.0).max(1.0), c));
            }
        }
        if let Some(n) = now {
            p.vline(n, field.y_range(), Stroke::new(2.0, theme::INK));
        }
        r.tip("Click to hear it").clicked()
    }
}

/// One wave with its numbers. True when it is to go.
fn layer(ui: &mut egui::Ui, i: usize, t: &mut Tone, can_go: bool) -> bool {
    /// Narrower than this a column of sliders is not.
    const COLUMN: f32 = 215.0;
    let mut gone = false;
    egui::Frame::new().fill(theme::STRIP).stroke(Stroke::new(1.0, theme::EDGE)).corner_radius(8).inner_margin(12).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            theme::head(ui, &format!("Layer {}", i + 1));
            ui.add_space(6.0);
            let Some(Sort::Pick(of)) = TONE.iter().find(|p| p.name == "wave").map(|p| p.sort) else { return };
            let now = tone(t, "wave").text().to_string();
            if let Some(w) = parts::segments(ui, of.iter().position(|w| *w == now).unwrap_or(0), of) {
                t.insert("wave".into(), Value::from(of[w]));
            }
            if can_go {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| gone = theme::sign(ui, Icon::Cross, "Takes this layer away").clicked());
            }
        });
        ui.add_space(4.0);
        let columns = ((ui.available_width() / COLUMN) as usize).clamp(1, FAMILIES.len());
        ui.spacing_mut().item_spacing.x = 18.0;
        ui.columns(columns, |cols| {
            for (k, (title, names)) in FAMILIES.iter().enumerate() {
                let ui = &mut cols[k.min(columns - 1)];
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(theme::dim(*title));
                names.iter().for_each(|n| number(ui, t, n));
            }
        });
    });
    gone
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_number_of_a_layer_has_its_slider() {
        for p in TONE.iter().filter(|p| p.name != "wave") {
            assert_eq!(FAMILIES.iter().filter(|f| f.1.contains(&p.name)).count(), 1, "{}", p.name);
            assert!(matches!(p.sort, Sort::Number(..)), "{}", p.name);
        }
    }
}
