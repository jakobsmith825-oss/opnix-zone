//! Where music is written: a tune on a board of notes, chords under it, and who plays. What is
//! written is heard at once: the note itself, and the song that goes round while one works on it.

use super::parts::{self, Pick, Slide, Tip};
use super::{Desk, icons::Icon, inspector::row, theme};
use bevy_egui::egui::{self, Align2, Color32, Key as K, Modifiers as M, PointerButton as B, Rect, Sense, Stroke, pos2, vec2};
use oz_lathe::{assets::{BEATS, LEADS, PADS, SCALES, Song}, doc::Shelf};
use theme::{HOT, INK, Press};

/// Dice for dreaming, and what the hand has hold of on the board.
#[derive(Default)]
pub struct Bench {
    dice: u64,
    hold: Option<Hold>,
}

/// A note as it stands on the board: where it begins and how long it is, in eighths, and which of
/// [`NOTES`] it is.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Note {
    at: usize,
    long: usize,
    step: usize,
}

#[derive(Clone, Copy)]
struct Hold {
    /// The note as it was when it was taken, and where the hand took it.
    note: Note,
    from: usize,
    /// Its end is pulled, or all of it.
    end: bool,
    /// What the tune was before.
    others: [char; STEPS],
}

/// The notes from the lowest to the highest, as they are written.
const NOTES: &str = "1234567abcdefg";
const KEYS: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
/// How many eighths a bar has, and the board.
const BAR: usize = 8;
const STEPS: usize = BAR * 8;
/// How wide the names of the notes are at the left edge, in points.
const NAMES: f32 = 42.0;

type Tune = [char; STEPS];

/// The tune as it is written, one letter for each eighth.
fn read(s: &Song) -> Tune {
    let mut out = ['.'; STEPS];
    s.tune.iter().flat_map(|b| b.chars().chain(std::iter::repeat('.')).take(BAR)).zip(&mut out).for_each(|(c, o)| *o = c);
    out
}
/// Back into bars.
fn write(t: &Tune) -> Vec<String> {
    t.chunks(BAR).map(|b| b.iter().collect()).collect()
}
/// All notes that are written there.
fn notes(t: &Tune) -> Vec<Note> {
    (0..STEPS).filter_map(|at| Some(Note { at, long: 1 + t[at + 1..].iter().take_while(|c| **c == '-').count(), step: NOTES.find(t[at])? })).collect()
}
/// Takes a note away; nothing holds on to it then.
fn lift(t: &mut Tune, n: Note) {
    t[n.at..(n.at + n.long).min(STEPS)].fill('.');
}
/// Lays a note over what is there. What it covers ends before it, or is gone.
fn lay(t: &mut Tune, n: Note) {
    let end = (n.at + n.long).min(STEPS);
    // (What was held on through it would now hold on to it.)
    t[end..].iter_mut().take_while(|c| **c == '-').for_each(|c| *c = '.');
    t[n.at..end].fill('-');
    t[n.at] = NOTES.chars().nth(n.step).unwrap_or('1');
}

fn pick(ui: &mut egui::Ui, salt: &str, now: &mut String, of: &[&str]) -> bool {
    let was = now.clone();
    let wide = ui.available_width();
    Pick::new(salt).now(theme::nice(&*now)).wide(wide).show(ui, |ui| of.iter().for_each(|w| { parts::option_of(ui, now, w.to_string(), theme::nice(w)); }));
    *now != was
}

impl Desk {
    /// Plays the song that is open, or stops.
    fn play_song(&mut self, name: &str, whole: bool) {
        if self.ears.plays(name) == Some(whole) { self.ears.end() } else { self.ears.song(name, whole) }
    }

    pub(super) fn song_space(&mut self, ui: &mut egui::Ui) {
        let Some((name, was)) = self.opened(Shelf::Songs).and_then(|n| Some((n.clone(), self.project.songs.get(&n)?.clone()))) else {
            egui::CentralPanel::default().show(ui, |ui| super::empty(ui, Icon::Shelf(Shelf::Songs), "No song is open"));
            return;
        };
        let mut s = was.clone();
        let playing = self.ears.plays(&name);
        egui::Panel::top("song tools").frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(10, 6))).show(ui, |ui| ui.horizontal(|ui| {
            let space = !ui.ctx().text_edit_focused() && ui.input_mut(|i| i.consume_key(M::NONE, K::Space));
            let on = playing == Some(false);
            let r = if on { theme::press(ui, Icon::Stop, "Stop", Press::On) } else { theme::hot(ui, Icon::Play, "Play") };
            if r.tip("The eight bars you see, again and again. Change them while they play (Space)").clicked() || space && playing != Some(true) {
                self.play_song(&name, false);
            }
            let all = playing == Some(true);
            if theme::press(ui, if all { Icon::Stop } else { Icon::Whole }, "Whole song", if all { Press::On } else { Press::Plain }).tip("As it is in the game: it begins without the tune, grows, calms down and ends with all of it").clicked() || space && all {
                self.play_song(&name, true);
            }
            if theme::press(ui, Icon::Dice, "Dream one", Press::Plain).tip("A new song by chance. Again until you like it. Undo brings yours back").clicked() {
                self.song.dice += 1;
                s = Song::dream(self.song.dice ^ self.clock.to_bits() as u64);
                if playing.is_none() {
                    self.ears.song(&name, false);
                }
            }
            if self.ears.busy() {
                parts::busy(ui);
                ui.label(theme::dim("The band learns it..."));
            }
        }));
        egui::Panel::right("band").default_size(272.0).size_range(230.0..=400.0).show(ui, |ui| self.band(ui, &mut s));
        egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::PANEL).inner_margin(10)).show(ui, |ui| {
            /// Room for the chords and the quick notes under the board, in points.
            const UNDER: f32 = 168.0;
            let tall = ((ui.available_height() - UNDER) / NOTES.len() as f32).clamp(14.0, 30.0);
            let (whole, _) = ui.allocate_exact_size(vec2(ui.available_width(), tall * NOTES.len() as f32), Sense::hover());
            let board = whole.with_min_x(whole.left() + NAMES);
            self.names(ui, whole.with_max_x(board.left() - 3.0), tall, &s);
            self.board(ui, board, tall, &mut s);
            ui.add_space(8.0);
            theme::head(ui, "Chords");
            let wide = board.width() / 8.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.add_space(NAMES);
                for i in 0..s.chords.len() {
                    let (q, r) = ui.allocate_exact_size(vec2(wide, 34.0), Sense::click());
                    let (q, c) = (q.shrink(2.0), s.chords[i]);
                    let now = self.ears.bar().is_some_and(|b| b as usize % 8 == i);
                    let fill = Color32::from_rgb(58, 74, 118).lerp_to_gamma(Color32::from_rgb(132, 66, 126), c as f32 / 7.0);
                    ui.painter().rect_filled(q, theme::ROUND, if r.hovered() { fill.lerp_to_gamma(Color32::WHITE, 0.12) } else { fill });
                    if now {
                        ui.painter().rect_stroke(q, theme::ROUND, Stroke::new(1.5, INK), egui::StrokeKind::Inside);
                    }
                    ui.painter().text(q.center(), Align2::CENTER_CENTER, chord_name(&s, c), theme::heavy(14.0), INK);
                    let by = if r.clicked() { 1 } else if r.secondary_clicked() { 6 } else { 0 };
                    if by > 0 {
                        s.chords[i] = (c - 1 + by).rem_euclid(7) + 1;
                        let root = s.chords[i] - 1;
                        self.ears.strike(&s, true, vec![root, root + 2, root + 4]);
                    }
                    r.tip("The chord under this bar. Click for the next, right click for the one before");
                }
            });
            ui.add_space(6.0);
            theme::head(ui, "Quick notes");
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.add_space(NAMES);
                let step = self.ears.bar().map(|b| (b.fract() * 16.0) as usize % 8);
                for i in 0..s.arp.len() {
                    let (q, r) = ui.allocate_exact_size(vec2(34.0, 48.0), Sense::click_and_drag());
                    ui.painter().rect(q, 4.0, theme::WELL, Stroke::new(1.0, if step == Some(i) { INK } else if r.hovered() { theme::EDGE_OVER } else { theme::EDGE }), egui::StrokeKind::Inside);
                    let h = (s.arp[i] + 1) as f32 / 6.0 * q.height();
                    ui.painter().rect_filled(Rect::from_min_max(pos2(q.left(), q.bottom() - h), q.right_bottom()).shrink(3.0), 3.0, theme::AXES[2]);
                    if let Some(p) = r.interact_pointer_pos() {
                        let new = (((q.bottom() - p.y) / q.height() * 6.0) as usize).min(5);
                        if new != s.arp[i] {
                            s.arp[i] = new;
                            self.ears.strike(&s, true, vec![s.chords[0] - 1 + [0, 2, 4, 7, 9, 11][new]]);
                        }
                    }
                    r.tip("How high each of the quick notes climbs over its chord");
                }
            });
        });
        if s != was {
            self.put(Shelf::Songs, &name, &s);
        }
    }

    /// Who plays, and how.
    fn band(&mut self, ui: &mut egui::Ui, s: &mut Song) {
        ui.add_space(4.0);
        theme::head(ui, "The band");
        let idle = self.ears.plays(self.opened(Shelf::Songs).as_deref().unwrap_or("")).is_none();
        fn slide(ui: &mut egui::Ui, v: &mut f32, range: std::ops::RangeInclusive<f32>, step: f64) {
            let w = ui.available_width();
            ui.add(Slide::new(v, range).step_by(step).wide(w));
        }
        row(ui, "speed", "Beats a minute.", false, |ui| slide(ui, &mut s.bpm, 50.0..=200.0, 1.0));
        row(ui, "key", "The note it is at home on.", false, |ui| {
            let w = ui.available_width();
            Pick::new("key").now(KEYS[s.key.rem_euclid(12) as usize]).wide(w).show(ui, |ui| (0..12).for_each(|i| { parts::option_of(ui, &mut s.key, 43 + (i + 5) % 12, KEYS[((43 + (i + 5) % 12) % 12) as usize]); }));
        });
        row(ui, "scale", "What mood its notes have: major is bright, minor is sad, phrygian is dark.", false, |ui| { pick(ui, "scale", &mut s.scale, &SCALES); });
        let (mut lead, mut quick) = (false, false);
        ui.add_space(6.0);
        row(ui, "tune", "Who plays the tune.", false, |ui| lead = pick(ui, "lead", &mut s.lead, &LEADS));
        row(ui, "quick notes", "Who plays the quick notes under it.", false, |ui| quick = pick(ui, "arp", &mut s.arp_voice, &LEADS));
        row(ui, "drums", "How the drums go.", false, |ui| { pick(ui, "beat", &mut s.beat, &BEATS); });
        row(ui, "under it", "What lies under it all.", false, |ui| { pick(ui, "pad", &mut s.pad, &PADS); });
        ui.add_space(6.0);
        row(ui, "grit", "How hard the bass bites.", false, |ui| slide(ui, &mut s.grit, 0.0..=1.0, 0.05));
        row(ui, "swing", "How late the notes between the beats come.", false, |ui| slide(ui, &mut s.swing, 0.0..=1.0, 0.05));
        row(ui, "pump", "The bass between the beats instead of on all of them.", false, |ui| { theme::tick(ui, &mut s.pump); });
        // (Somebody new in the band is heard, if nothing is.)
        if (lead || quick) && idle {
            self.ears.strike(s, quick, vec![0, 2, 4]);
        }
        ui.add_space(12.0);
        ui.label(theme::dim("Click the board to write a note, and pull to hold it. Drag a note to move it, or its end to make it longer. Right click takes it away."));
    }

    /// The names of the notes at the left edge, which can be played as keys.
    fn names(&mut self, ui: &mut egui::Ui, rect: Rect, tall: f32, s: &Song) {
        for i in 0..NOTES.len() {
            let q = Rect::from_min_size(pos2(rect.left(), rect.bottom() - (i + 1) as f32 * tall), vec2(rect.width(), tall)).shrink2(vec2(0.0, 0.5));
            let r = ui.interact(q, ui.id().with(("key", i)), Sense::click());
            let home = i % 7 == 0;
            ui.painter().rect_filled(q, 3.0, if r.is_pointer_button_down_on() { theme::LIT } else if r.hovered() { theme::OVER } else { theme::PLATE });
            ui.painter().text(q.right_center() - vec2(7.0, 0.0), Align2::RIGHT_CENTER, note_name(s, i as i32), egui::FontId::proportional((tall - 4.0).min(12.5)), if home { HOT } else { theme::SOFT });
            if r.clicked() {
                self.ears.strike(s, false, vec![i as i32]);
            }
        }
    }

    fn board(&mut self, ui: &mut egui::Ui, board: Rect, tall: f32, s: &mut Song) {
        let r = ui.interact(board, ui.id().with("board"), Sense::click_and_drag());
        let mut tune = read(s);
        let wide = board.width() / STEPS as f32;
        let place = |h: egui::Pos2| (((h.x - board.left()) / wide).max(0.0) as usize, ((board.bottom() - h.y) / tall).max(0.0) as usize);
        let place = |h| { let (a, b) = place(h); (a.min(STEPS - 1), b.min(NOTES.len() - 1)) };
        let all = notes(&tune);
        let over = r.hover_pos().map(place);
        let under = over.and_then(|(at, step)| all.iter().copied().find(|n| n.step == step && (n.at..n.at + n.long).contains(&at)));
        // The end of a note is a handle, a third of an eighth wide.
        let at_end = |n: Note, x: f32| x > board.left() + (n.at + n.long) as f32 * wide - wide * 0.34;

        if let Some(h) = r.interact_pointer_pos() {
            let (at, step) = place(h);
            if ui.input(|i| i.pointer.button_down(B::Secondary)) || r.secondary_clicked() {
                if let Some(n) = all.iter().find(|n| n.step == step && (n.at..n.at + n.long).contains(&at)) {
                    lift(&mut tune, *n);
                }
            } else if ui.input(|i| i.pointer.primary_pressed()) {
                let had = all.iter().copied().find(|n| n.step == step && (n.at..n.at + n.long).contains(&at));
                let note = had.unwrap_or(Note { at, long: 1, step });
                let mut others = tune;
                if had.is_some() { lift(&mut others, note) }
                self.song.hold = Some(Hold { note, from: at, end: had.is_none_or(|n| at_end(n, h.x)), others });
                self.ears.strike(s, false, vec![step as i32]);
                tune = others;
                lay(&mut tune, note);
            } else if let Some(k) = self.song.hold {
                let new = if k.end {
                    Note { long: (at + 1).saturating_sub(k.note.at).max(1), ..k.note }
                } else {
                    Note { at: (k.note.at + at).saturating_sub(k.from).min(STEPS - k.note.long), step, ..k.note }
                };
                let was = all.iter().find(|n| n.at == new.at).map(|n| n.step);
                tune = k.others;
                lay(&mut tune, new);
                if was != Some(new.step) && !k.end {
                    self.ears.strike(s, false, vec![new.step as i32]);
                }
            }
        }
        if !ui.input(|i| i.pointer.primary_down()) {
            self.song.hold = None;
        }
        s.tune = write(&tune);

        let p = ui.painter_at(board);
        p.rect_filled(board, 4.0, theme::WELL);
        for i in 0..NOTES.len() {
            let y = board.bottom() - (i + 1) as f32 * tall;
            if i % 7 == 0 || i % 7 == 4 {
                p.rect_filled(Rect::from_min_size(pos2(board.left(), y), vec2(board.width(), tall)), 0.0, Color32::from_white_alpha(if i % 7 == 0 { 13 } else { 6 }));
            }
            p.hline(board.x_range(), y, Stroke::new(1.0, Color32::from_white_alpha(7)));
        }
        for i in 0..=STEPS {
            p.vline(board.left() + i as f32 * wide, board.y_range(), Stroke::new(1.0, Color32::from_white_alpha(if i % BAR == 0 { 52 } else if i % 2 == 0 { 15 } else { 5 })));
        }
        let now = self.ears.bar().map(|b| b % 8.0 * BAR as f32);
        // (Where the whole song is without its tune, the board is only read along.)
        let cell = |n: Note| Rect::from_min_size(pos2(board.left() + n.at as f32 * wide, board.bottom() - (n.step + 1) as f32 * tall), vec2(n.long as f32 * wide, tall)).shrink(1.0);
        if let Some((at, step)) = over.filter(|_| under.is_none() && self.song.hold.is_none()) {
            p.rect_filled(cell(Note { at, long: 1, step }), 3.0, HOT.gamma_multiply(0.22));
        }
        for n in notes(&tune) {
            let lit = now.is_some_and(|b| (n.at as f32..(n.at + n.long) as f32).contains(&b));
            let ink = HOT.lerp_to_gamma(Color32::from_rgb(255, 212, 120), n.step as f32 / 13.0);
            let q = cell(n);
            p.rect_filled(q, 3.0, if lit { ink.lerp_to_gamma(Color32::WHITE, 0.55) } else { ink });
            if under == Some(n) {
                p.rect_stroke(q, 3.0, Stroke::new(1.5, INK), egui::StrokeKind::Inside);
            }
            if q.width() > 24.0 && tall > 15.0 {
                p.with_clip_rect(q).text(q.left_center() + vec2(5.0, 0.0), Align2::LEFT_CENTER, note_name(s, n.step as i32), egui::FontId::proportional(12.0), theme::BASE);
            }
        }
        if let Some(b) = now {
            p.vline(board.left() + b * wide, board.y_range(), Stroke::new(2.0, INK));
        }
        p.rect_stroke(board, 4.0, Stroke::new(1.0, theme::EDGE), egui::StrokeKind::Inside);
        if let Some(n) = under.or(self.song.hold.map(|h| h.note)) && let Some(h) = r.hover_pos() {
            let end = self.song.hold.map_or(at_end(n, h.x), |k| k.end);
            ui.ctx().set_cursor_icon(if end { egui::CursorIcon::ResizeHorizontal } else if self.song.hold.is_some() { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
        }
    }
}

/// How many half tones a step of the scale lies over the key.
fn half_tones(s: &Song, step: i32) -> i32 {
    let scale = crate::tune::song("", s).scale;
    scale[step.rem_euclid(7) as usize] + 12 * step.div_euclid(7)
}
/// What musicians call a step of the scale: D, F#...
fn note_name(s: &Song, step: i32) -> &'static str {
    KEYS[(s.key + half_tones(s, step)).rem_euclid(12) as usize]
}
/// What they call the chord on it: Dm, F, B°.
fn chord_name(s: &Song, step: i32) -> String {
    let of = |k: i32| half_tones(s, step - 1 + k) - half_tones(s, step - 1);
    format!("{}{}", note_name(s, step - 1), match (of(2), of(4)) { (3, 6) => "dim", (3, _) => "m", (4, 8) => "aug", _ => "" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_are_laid_moved_and_lifted() {
        let mut s = Song { tune: vec!["1---3---".into(), "--......".into()], ..Default::default() };
        let mut t = read(&s);
        assert_eq!(notes(&t), vec![Note { at: 0, long: 4, step: 0 }, Note { at: 4, long: 6, step: 2 }]);
        // Laid into the middle of a held one: that one ends there, and does not go on after it.
        lay(&mut t, Note { at: 6, long: 1, step: 7 });
        assert_eq!(write(&t)[..2], ["1---3-a.".to_string(), "........".into()]);
        lift(&mut t, Note { at: 0, long: 4, step: 0 });
        assert_eq!(write(&t)[0], "....3-a.");
        lay(&mut t, Note { at: STEPS - 1, long: 5, step: 13 });
        assert_eq!(write(&t)[7], ".......g");
    }

    #[test]
    fn chords_have_their_names() {
        let s = Song { key: 48, scale: "major".into(), ..Song::default() };
        let all: Vec<_> = (1..=7).map(|c| chord_name(&s, c)).collect();
        assert_eq!(all, ["C", "Dm", "Em", "F", "G", "Am", "Bdim"]);
    }
}
