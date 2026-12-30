//! Where music is written: a tune on a board of notes, chords under it, and who plays.

use super::{Desk, inspector::row, theme};
use bevy_egui::egui::{self, Align2, Color32, PointerButton as B, Rect, Sense, Stroke, vec2};
use oz_lathe::{assets::{BEATS, LEADS, PADS, SCALES, Song}, doc::Shelf};
use theme::{HOT, INK};

/// Dice for dreaming.
#[derive(Default)]
pub struct Bench {
    dice: u64,
}

/// The notes from the lowest to the highest, as they are written.
const NOTES: &str = "1234567abcdefg";
const KEYS: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
const BAR: usize = 8;

fn pick(ui: &mut egui::Ui, salt: &str, now: &mut String, of: &[&str]) {
    egui::ComboBox::from_id_salt(salt).selected_text(now.as_str()).width(110.0).show_ui(ui, |ui| of.iter().for_each(|w| { ui.selectable_value(now, w.to_string(), *w); }));
}

impl Desk {
    pub(super) fn song_space(&mut self, ui: &mut egui::Ui) {
        let Some((name, was)) = self.opened(Shelf::Songs).and_then(|n| Some((n.clone(), self.project.songs.get(&n)?.clone()))) else {
            egui::CentralPanel::default().show(ui, |ui| super::empty(ui, "NO SONG IS OPEN. + NEW MAKES ONE."));
            return;
        };
        let mut s = was.clone();
        egui::Panel::right("band").default_size(272.0).show(ui, |ui| {
            ui.add_space(4.0);
            theme::head(ui, "THE BAND");
            row(ui, "speed", "Beats a minute.", false, |ui| { ui.add(egui::DragValue::new(&mut s.bpm).range(50.0..=200.0).speed(0.5)); });
            row(ui, "key", "The note it is at home on.", false, |ui| {
                egui::ComboBox::from_id_salt("key").selected_text(KEYS[s.key.rem_euclid(12) as usize]).width(110.0).show_ui(ui, |ui| (0..12).for_each(|i| { ui.selectable_value(&mut s.key, 43 + (i + 5) % 12, KEYS[((43 + (i + 5) % 12) % 12) as usize]); }));
            });
            row(ui, "scale", "What mood its notes have: major is bright, minor is sad, phrygian is dark.", false, |ui| pick(ui, "scale", &mut s.scale, &SCALES));
            row(ui, "tune", "Who plays the tune.", false, |ui| pick(ui, "lead", &mut s.lead, &LEADS));
            row(ui, "quick notes", "Who plays the quick notes under it.", false, |ui| pick(ui, "arp", &mut s.arp_voice, &LEADS));
            row(ui, "drums", "How the drums go.", false, |ui| pick(ui, "beat", &mut s.beat, &BEATS));
            row(ui, "under it", "What lies under it all.", false, |ui| pick(ui, "pad", &mut s.pad, &PADS));
            row(ui, "grit", "How hard the bass bites.", false, |ui| { ui.add(egui::Slider::new(&mut s.grit, 0.0..=1.0)); });
            row(ui, "swing", "How late the notes between the beats come.", false, |ui| { ui.add(egui::Slider::new(&mut s.swing, 0.0..=1.0)); });
            row(ui, "pump", "The bass between the beats instead of on all of them.", false, |ui| { theme::tick(ui, &mut s.pump); });
        });
        egui::CentralPanel::default().show(ui, |ui| {
            let on = self.tune.as_ref() == Some(&name);
            ui.horizontal(|ui| {
                if (if on { theme::hot(ui, super::icons::Icon::Halt, "HALT") } else { theme::hot(ui, super::icons::Icon::Play, "HEAR IT") }).clicked() {
                    self.tune = (!on).then(|| name.clone());
                }
                if theme::press(ui, super::icons::Icon::Dice, "DREAM ONE", theme::Press::Plain).on_hover_text("A new song by chance. Again until you like it").clicked() {
                    self.song.dice += 1;
                    s = Song::dream(self.song.dice ^ self.clock.to_bits() as u64);
                    self.tune = Some(name.clone());
                }
                ui.label(theme::dim("CLICK A NOTE. PULL TO HOLD IT. RIGHT CLICK RESTS. IT TAKES A FEW SECONDS TO BE PLAYED ANEW"));
            });
            ui.add_space(6.0);
            let steps = BAR * 8;
            let mut tune: Vec<char> = s.tune.iter().flat_map(|b| format!("{b:.<8}").chars().take(BAR).collect::<Vec<_>>()).collect();
            tune.resize(steps, '.');
            let tall = ((ui.available_height() - 130.0) / NOTES.len() as f32).clamp(12.0, 26.0);
            let (board, r) = ui.allocate_exact_size(vec2(ui.available_width() - 6.0, tall * NOTES.len() as f32), Sense::click_and_drag());
            let p = ui.painter_at(board);
            let wide = board.width() / steps as f32;
            p.rect_filled(board, 4.0, theme::WELL);
            for (i, _) in NOTES.char_indices() {
                let y = board.bottom() - (i + 1) as f32 * tall;
                if i % 7 == 0 || i % 7 == 4 {
                    p.rect_filled(Rect::from_min_size(egui::pos2(board.left(), y), vec2(board.width(), tall)), 0.0, Color32::from_white_alpha(if i % 7 == 0 { 14 } else { 7 }));
                }
                p.hline(board.x_range(), y, Stroke::new(1.0, Color32::from_white_alpha(8)));
            }
            for i in 0..=steps {
                p.vline(board.left() + i as f32 * wide, board.y_range(), Stroke::new(1.0, Color32::from_white_alpha(if i % BAR == 0 { 60 } else if i % 2 == 0 { 16 } else { 6 })));
            }
            let mut i = 0;
            while i < steps {
                if let Some(n) = NOTES.find(tune[i]) {
                    let long = 1 + tune[i + 1..].iter().take_while(|c| **c == '-').count();
                    let q = Rect::from_min_size(egui::pos2(board.left() + i as f32 * wide, board.bottom() - (n + 1) as f32 * tall), vec2(long as f32 * wide, tall)).shrink(1.0);
                    p.rect_filled(q, 3.0, HOT.lerp_to_gamma(Color32::from_rgb(255, 220, 120), n as f32 / 13.0));
                    i += long;
                } else {
                    i += 1;
                }
            }
            if let Some(h) = r.interact_pointer_pos().filter(|h| board.contains(*h)) {
                let step = (((h.x - board.left()) / wide) as usize).min(steps - 1);
                let note = (((board.bottom() - h.y) / tall) as usize).min(NOTES.len() - 1);
                let from: Option<usize> = ui.data(|d| d.get_temp("song from".into()));
                if r.clicked_by(B::Secondary) || r.dragged_by(B::Secondary) {
                    tune[step] = '.';
                } else if r.drag_started_by(B::Primary) || r.clicked() {
                    tune[step] = NOTES.chars().nth(note).unwrap_or('1');
                    ui.data_mut(|d| d.insert_temp("song from".into(), step));
                } else if r.dragged_by(B::Primary) && let Some(f) = from {
                    (f + 1..=step).for_each(|i| tune[i] = '-');
                }
            }
            s.tune = tune.chunks(BAR).map(|b| b.iter().collect()).collect();
            ui.add_space(8.0);
            theme::head(ui, "CHORDS");
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                for c in &mut s.chords {
                    let (q, r) = ui.allocate_exact_size(vec2(board.width() / 8.0, 34.0), Sense::click());
                    let q = q.shrink(2.0);
                    ui.painter().rect_filled(q, 4.0, Color32::from_rgb(60, 80, 130).lerp_to_gamma(Color32::from_rgb(150, 70, 140), *c as f32 / 7.0));
                    ui.painter().text(q.center(), Align2::CENTER_CENTER, *c, theme::heavy(16.0), INK);
                    if r.clicked() {
                        *c = *c % 7 + 1;
                    }
                    if r.secondary_clicked() {
                        *c = (*c + 5) % 7 + 1;
                    }
                    r.on_hover_text("The step of the scale this bar stands on. Click for the next");
                }
            });
            ui.add_space(6.0);
            theme::head(ui, "QUICK NOTES");
            ui.horizontal(|ui| {
                for a in &mut s.arp {
                    let (q, r) = ui.allocate_exact_size(vec2(26.0, 38.0), Sense::click_and_drag());
                    ui.painter().rect_filled(q, 3.0, theme::WELL);
                    let h = (*a + 1) as f32 / 6.0 * q.height();
                    ui.painter().rect_filled(Rect::from_min_max(egui::pos2(q.left(), q.bottom() - h), q.right_bottom()), 3.0, Color32::from_rgb(110, 170, 255));
                    if let Some(p) = r.interact_pointer_pos() {
                        *a = (((q.bottom() - p.y) / q.height() * 6.0) as usize).min(5);
                    }
                }
            });
        });
        if s != was {
            self.put(Shelf::Songs, &name, &s);
        }
    }
}
