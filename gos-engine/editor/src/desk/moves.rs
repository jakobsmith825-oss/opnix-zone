//! The line of time: movements, and when each limb is told where to be. Keys can be chosen, moved,
//! copied, turned to the other side and eased; and moments marked that scripts are told of.

use super::parts::{self, Number, Pick, Tip};
use super::{Desk, Hear, icons::Icon, theme};
use bevy_egui::egui::{self, Align2, Color32, FontId, Rect, Sense, Shape, Stroke, pos2, vec2};
use glam::Vec3;
use gos_core::{
    assets::{Clip, Key, Model, across},
    model::{Cue, Ease},
    moves,
    scene::degrees,
};
use theme::{DIM, HOT, INK, Press};

/// Keys lie on a grid of so many a second.
const GRID: f32 = 20.0;
/// Two moments nearer than this are the same.
const SAME: f32 = 0.024;
/// How near one must click to a key, in points.
const NEAR: f32 = 6.0;
/// How high a row is, and how wide the names in front, in points.
const ROW: f32 = 17.0;
const NAMES: f32 = 104.0;
/// The colors of how it stands before and after.
const BEFORE: Vec3 = Vec3::new(0.05, 0.16, 0.5);
const AFTER: Vec3 = Vec3::new(0.5, 0.16, 0.03);

/// What is chosen and held on the line of time.
pub(super) struct Times {
    /// How it stood before and will stand after is shown too.
    pub ghosts: bool,
    /// When the body is moved, the feet stay where they are.
    pub feet: bool,
    /// The chosen keys: the limb, and when.
    pub chosen: Vec<(String, f32)>,
    /// What was copied, from its first key on, and whether that was the last thing copied.
    spare: Vec<Key>,
    pub fresh: bool,
    /// The chosen mark for scripts.
    pub cue: Option<usize>,
    /// The keys as they were when some were taken, which ones, and where in time the hand was.
    drag: Option<(Vec<Key>, Vec<(String, f32)>, f32)>,
    /// The limb the hand has hold of, where on it, and where that was.
    pub pulled: Option<(String, Vec3, Vec3)>,
    /// Longer and shorter takes the keys along.
    stretch: bool,
}

impl Default for Times {
    fn default() -> Self {
        Self { ghosts: false, feet: true, chosen: Vec::new(), spare: Vec::new(), fresh: false, cue: None, drag: None, pulled: None, stretch: true }
    }
}

fn grid(t: f32) -> f32 {
    (t * GRID).round() / GRID
}
fn same(a: f32, b: f32) -> bool {
    (a - b).abs() < SAME
}
/// All moments with a key, in order.
fn moments(c: &Clip) -> Vec<f32> {
    let mut all: Vec<f32> = c.keys.iter().map(|k| k.at).collect();
    all.sort_by(f32::total_cmp);
    all.dedup_by(|a, b| same(*a, *b));
    all
}
/// The same on the other side.
fn flipped(k: &Key) -> Key {
    Key { limb: across(&k.limb), turn: k.turn * Vec3::new(1.0, -1.0, -1.0), shift: k.shift * Vec3::new(-1.0, 1.0, 1.0), ..k.clone() }
}
/// Puts keys in, each instead of the one that was there.
fn lay(c: &mut Clip, new: Vec<Key>) {
    c.keys.retain(|k| !new.iter().any(|n| n.limb == k.limb && same(n.at, k.at)));
    c.keys.extend(new);
    c.keys.sort_by(|a, b| a.at.total_cmp(&b.at));
}

impl Times {
    /// When it stood otherwise just before and after, and the colors to show that in.
    pub fn beside(&self, c: &Clip, now: f32) -> Vec<(f32, Vec3)> {
        let all = moments(c);
        let before = all.iter().copied().rfind(|t| *t < now - SAME);
        let after = all.iter().copied().find(|t| *t > now + SAME);
        before.map(|t| (t, BEFORE)).into_iter().chain(after.map(|t| (t, AFTER))).collect()
    }
}

impl Desk {
    /// How a limb is turned and shifted now, by its keys.
    pub(super) fn key_now(&self, m: &Model, limb: &str) -> (Vec3, Vec3) {
        self.model.clip.and_then(|c| m.clips.get(c)).map_or((Vec3::ZERO, Vec3::ZERO), |c| { let (q, s) = c.pose(limb, self.model.time); (degrees(q), s) })
    }
    pub(super) fn set_key(&mut self, m: &mut Model, limb: &str, turn: Vec3, shift: Vec3) {
        let Some(c) = self.model.clip.and_then(|c| m.clips.get_mut(c)) else { return };
        self.model.running = false;
        let at = grid(self.model.time);
        self.model.time = at;
        let ease = c.keys.iter().find(|k| k.limb == limb && same(k.at, at)).map_or((Ease::Soft, None), |k| (k.ease, k.picture));
        lay(c, vec![Key { at, limb: limb.into(), turn, shift, ease: ease.0, picture: ease.1 }]);
    }
    fn is_chosen(&self, k: &Key) -> bool {
        self.model.times.chosen.iter().any(|c| c.0 == k.limb && same(c.1, k.at))
    }
    pub(super) fn copy_keys(&mut self, m: &Model) {
        let Some(c) = self.model.clip.and_then(|c| m.clips.get(c)) else { return };
        let mut keys: Vec<Key> = c.keys.iter().filter(|k| self.is_chosen(k)).cloned().collect();
        let first = keys.iter().map(|k| k.at).fold(f32::MAX, f32::min);
        keys.iter_mut().for_each(|k| k.at -= first);
        self.say(format!("{} keys copied. Ctrl+V puts them where the line of time is", keys.len()), false);
        (self.model.times.spare, self.model.times.fresh) = (keys, true);
    }
    pub(super) fn paste_keys(&mut self, m: &mut Model) {
        let Some(c) = self.model.clip.and_then(|c| m.clips.get_mut(c)) else { return };
        let now = grid(self.model.time);
        let new: Vec<Key> = self.model.times.spare.iter().map(|k| Key { at: k.at + now, ..k.clone() }).filter(|k| k.at <= c.seconds + SAME && (k.limb.is_empty() || m.limbs.iter().any(|l| l.name == k.limb))).collect();
        self.model.times.chosen = new.iter().map(|k| (k.limb.clone(), k.at)).collect();
        lay(c, new);
        self.model.running = false;
        self.hear.push(Hear::Click(1));
    }
    pub(super) fn cut_keys(&mut self, m: &mut Model) {
        let Some(c) = self.model.clip.and_then(|c| m.clips.get_mut(c)) else { return };
        if let Some(i) = self.model.times.cue.take().filter(|i| *i < c.cues.len()) {
            c.cues.remove(i);
        } else {
            let chosen = std::mem::take(&mut self.model.times.chosen);
            c.keys.retain(|k| !chosen.iter().any(|h| h.0 == k.limb && same(h.1, k.at)));
        }
        self.hear.push(Hear::Click(3));
    }
    /// Makes a key of how the chosen limb stands at this moment; of all of them if none is chosen.
    pub(super) fn key_here(&mut self, m: &mut Model) {
        if self.model.clip.is_none_or(|c| c >= m.clips.len()) {
            return;
        }
        let limbs: Vec<String> = match &self.model.limb {
            Some(l) => vec![l.clone()],
            None => std::iter::once(String::new()).chain(m.limbs.iter().map(|l| l.name.clone())).collect(),
        };
        // (All of them as they stand now, before the first key changes anything.)
        self.model.time = grid(self.model.time);
        let stands: Vec<_> = limbs.into_iter().map(|l| { let (turn, shift) = self.key_now(m, &l); (l, turn, shift) }).collect();
        for (l, turn, shift) in stands {
            self.set_key(m, &l, turn, shift);
        }
        self.hear.push(Hear::Click(1));
    }
    /// Moves the moment that is shown by so many of the smallest steps.
    pub(super) fn step_time(&mut self, m: &Model, by: f32) {
        let Some(c) = self.model.clip.and_then(|c| m.clips.get(c)) else { return };
        self.model.time = (grid(self.model.time) + by / GRID).clamp(0.0, c.seconds);
        self.model.running = false;
    }
    /// How all limbs stand now, as keys at the beginning.
    fn stand_now(&self, m: &Model) -> Vec<Key> {
        let of = |limb: &str| { let (turn, shift) = self.key_now(m, limb); Key { at: 0.0, limb: limb.into(), turn, shift, ease: Ease::Soft, picture: None } };
        std::iter::once(of("")).chain(m.limbs.iter().map(|l| of(&l.name))).collect()
    }

    fn movements(&mut self, ui: &mut egui::Ui, m: &mut Model) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 3.0);
            theme::head(ui, "Movements");
            if theme::choice(ui, self.model.clip.is_none(), "Standing").tip("As it was built. Pieces are changed here").clicked() {
                self.model.clip = None;
                self.model.times.chosen.clear();
            }
            for (i, c) in m.clips.iter().enumerate() {
                if theme::choice(ui, self.model.clip == Some(i), c.name.as_str()).clicked() {
                    (self.model.clip, self.model.time, self.model.running, self.model.times.cue) = (Some(i), 0.0, true, None);
                    self.model.hand = super::model::Hand::Shape;
                    self.model.times.chosen.clear();
                    self.model.parts.clear();
                }
            }
            theme::menu(ui, Icon::Plus, "Movement", |ui| {
                ui.set_max_width(250.0);
                let free = |m: &Model, n: &str| (1..).map(|i| if i == 1 { n.to_string() } else { format!("{n}_{i}") }).find(|n| !m.clips.iter().any(|c| c.name == *n)).unwrap_or_default();
                let mut new = None;
                if moves::can_move(m) {
                    ui.label(theme::dim("Made from the names of the limbs, to be changed as you like:"));
                    ui.horizontal_wrapped(|ui| for (n, ..) in moves::MOVES {
                        if theme::press(ui, None, &theme::nice(n), Press::Plain).clicked() {
                            new = Some(Clip { name: free(m, n), ..moves::make(m, n) });
                        }
                    });
                    parts::rule(ui);
                }
                if parts::act(ui, "An empty one").clicked() {
                    new = Some(Clip { name: free(m, "move"), seconds: 1.0, again: true, keys: Vec::new(), cues: Vec::new() });
                }
                if let Some(c) = self.model.clip.and_then(|c| m.clips.get(c)) && parts::act(ui, format!("Another {}", theme::nice(&c.name))).clicked() {
                    new = Some(Clip { name: free(m, &c.name), ..c.clone() });
                }
                ui.label(theme::dim("idle, walk, run and jump play by themselves in a Walker"));
                if let Some(c) = new {
                    m.clips.push(c);
                    (self.model.clip, self.model.time, self.model.running) = (Some(m.clips.len() - 1), 0.0, true);
                    self.model.parts.clear();
                    self.hear.push(Hear::Click(1));
                    ui.close();
                }
            });
        });
    }

    pub(super) fn timeline(&mut self, ui: &mut egui::Ui, m: &mut Model) {
        ui.add_space(2.0);
        self.movements(ui, m);
        let Some(i) = self.model.clip.filter(|i| *i < m.clips.len()) else {
            self.model.clip = None;
            ui.add_space(4.0);
            ui.label(theme::dim(if m.limbs.is_empty() { "To make it move, hang pieces on limbs first: choose them, then + hang it on a limb." } else { "+ Movement makes it walk, run or wave. Then pull its hands and feet where they should be: that makes a key." }));
            return;
        };
        let mut gone = false;
        let mut half = false;
        let stand = self.stand_now(m);
        let c = &mut m.clips[i];
        let all = moments(c);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            let t = self.model.time;
            if theme::sign(ui, Icon::First, "To the key before ( , )").clicked() || ui.input(|i| i.key_pressed(egui::Key::Comma)) && !ui.ctx().text_edit_focused() {
                (self.model.time, self.model.running) = (all.iter().copied().rfind(|k| *k < t - SAME).unwrap_or(0.0), false);
            }
            if theme::press(ui, if self.model.running { Icon::Halt } else { Icon::Play }, if self.model.running { "Halt" } else { "Play" }, Press::Plain).tip("Space; Ctrl+Left and Right go one step").clicked() {
                self.model.running = !self.model.running;
            }
            if theme::sign(ui, Icon::Last, "To the key after ( . )").clicked() || ui.input(|i| i.key_pressed(egui::Key::Period)) && !ui.ctx().text_edit_focused() {
                (self.model.time, self.model.running) = (all.iter().copied().find(|k| *k > t + SAME).unwrap_or(c.seconds), false);
            }
            ui.label(egui::RichText::new(format!("{t:.2}")).font(theme::code(12.0)).color(HOT));
            ui.add(theme::line(&mut c.name, "name").wide(90.0));
            let was = c.seconds;
            if ui.add(Number::new(&mut c.seconds).range(0.1..=20.0).speed(0.02).suffix(" s")).tip("How long it takes. The keys go along").changed() && self.model.times.stretch {
                let k = c.seconds / was;
                c.keys.iter_mut().for_each(|key| key.at *= k);
                c.cues.iter_mut().for_each(|cue| cue.at *= k);
                self.model.times.chosen.clear();
            }
            theme::tick(ui, &mut c.again).tip("Again and again");
            ui.label(theme::dim("Again"));
            parts::rule(ui);
            if theme::tool(ui, self.model.times.ghosts, Icon::Eye, "Ghosts").tip("Shows how it stood before (blue) and will stand after (red)").clicked() {
                self.model.times.ghosts = !self.model.times.ghosts;
            }
            if theme::tool(ui, self.model.times.feet, None, "Feet stay").tip("When you move the body, the knees bend and the feet stay where they are").clicked() {
                self.model.times.feet = !self.model.times.feet;
            }
            theme::menu(ui, None, "Pose", |ui| {
                let now = grid(self.model.time);
                if parts::act(ui, "Key every limb here").clicked() {
                    lay(c, stand.iter().map(|k| Key { at: now, ..k.clone() }).collect());
                }
                if parts::act(ui, "Copy how it stands").clicked() {
                    (self.model.times.spare, self.model.times.fresh) = (stand.clone(), true);
                }
                let can = !self.model.times.spare.is_empty();
                if ui.add_enabled_ui(can, |ui| parts::act(ui, "Put it here")).inner.clicked() {
                    lay(c, self.model.times.spare.iter().map(|k| Key { at: k.at + now, ..k.clone() }).filter(|k| k.at <= c.seconds + SAME).collect());
                }
                if ui.add_enabled_ui(can, |ui| parts::act(ui, "Put it here, left for right")).inner.clicked() {
                    lay(c, self.model.times.spare.iter().map(|k| Key { at: k.at + now, ..flipped(k) }).filter(|k| k.at <= c.seconds + SAME).collect());
                }
                parts::rule(ui);
                half = parts::act(ui, "Second half like the first, left for right").tip("Make one step of a walk; this makes the other").clicked();
            });
            if theme::press(ui, Icon::Plus, "Cue", Press::Plain).tip("Marks this moment. Scripts are told: node:on(\"cue\", ...)").clicked() {
                c.cues.push(Cue { at: grid(self.model.time), name: "hit".into() });
                self.model.times.cue = Some(c.cues.len() - 1);
                self.model.times.chosen.clear();
            }
            // How the chosen keys go on.
            if !self.model.times.chosen.is_empty() {
                let now = c.keys.iter().find(|k| self.is_chosen(k)).map(|k| k.ease).unwrap_or_default();
                Pick::new("ease").now(theme::nice(format!("{now:?}"))).wide(64.0).show(ui, |ui| for e in Ease::ALL {
                    if parts::option(ui, now == e, theme::nice(format!("{e:?}"))).clicked() {
                        let chosen = &self.model.times.chosen;
                        c.keys.iter_mut().filter(|k| chosen.iter().any(|h| h.0 == k.limb && same(h.1, k.at))).for_each(|k| k.ease = e);
                    }
                }).tip("How it goes on from the chosen keys to the next");
                // Another picture on the sheets of their limb, from there on.
                let of = |k: &Key| self.is_chosen(k) && k.limb == self.model.times.chosen[0].0;
                let many = m.parts.iter().filter(|p| p.limb == self.model.times.chosen[0].0).filter_map(|p| p.look.as_ref()).map(|s| s.frames.len()).max().unwrap_or(1);
                if many > 1 && let Some(now) = c.keys.iter().find(|k| of(k)).map(|k| k.picture) {
                    Pick::new("picture").now(now.map_or("Picture".into(), |p| format!("Picture {p}"))).wide(84.0).show(ui, |ui| for p in std::iter::once(None).chain((0..many as u32).map(Some)) {
                        if parts::option(ui, now == p, p.map_or("As before".into(), |p| format!("Picture {p}"))).clicked() {
                            c.keys.iter_mut().filter(|k| of(k)).for_each(|k| k.picture = p);
                        }
                    }).tip("Which picture of their sprite the sheets on this limb show from this key on: a mouth that opens, eyes that close");
                }
            }
            if let Some(cue) = self.model.times.cue.and_then(|i| c.cues.get_mut(i)) {
                ui.add(theme::line(&mut cue.name, "name").wide(76.0)).tip("What scripts are told");
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| gone = theme::sign(ui, Icon::Cross, "Takes this movement away").clicked());
        });
        if gone {
            m.clips.remove(i);
            self.model.clip = None;
            return;
        }
        if half {
            let end = c.seconds * 0.5;
            let first: Vec<Key> = c.keys.iter().filter(|k| k.at <= end + SAME).cloned().collect();
            c.keys.retain(|k| k.at < end - SAME);
            lay(c, first.iter().map(|k| Key { at: k.at + end, ..flipped(k) }).collect());
            // (A limb with nothing on its other half would stop there.)
            let begin: Vec<Key> = c.keys.iter().filter(|k| same(k.at, end)).map(|k| Key { at: 0.0, ..flipped(k) }).filter(|k| !c.keys.iter().any(|o| o.limb == k.limb && same(o.at, 0.0))).collect();
            lay(c, begin);
        }
        self.rows(ui, m, i);
    }

    fn rows(&mut self, ui: &mut egui::Ui, m: &mut Model, i: usize) {
        let mut limbs: Vec<String> = vec![String::new()];
        limbs.extend(m.limbs.iter().map(|l| l.name.clone()));
        let long = m.clips[i].seconds.max(0.01);
        let more = ui.input(|i| i.modifiers.shift || i.modifiers.command);
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            // The first row is all of them, the last the marks for scripts.
            for n in 0..limbs.len() + 2 {
                let limb = (n > 0).then(|| limbs.get(n - 1)).flatten();
                let c = &mut m.clips[i];
                if n == limbs.len() + 1 && c.cues.is_empty() {
                    break;
                }
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let on = limb.is_some() && self.model.limb.as_deref().unwrap_or("") == limb.map_or("", |l| l.as_str());
                    let (label, r) = ui.allocate_exact_size(vec2(NAMES, ROW), Sense::click());
                    let word = match limb { None if n == 0 => "All", None => "Cues", Some(l) if l.is_empty() => "body", Some(l) => l };
                    ui.painter().text(label.left_center() + vec2(2.0, 0.0), Align2::LEFT_CENTER, word, FontId::proportional(12.0), if on { HOT } else if limb.is_some() { INK } else { DIM });
                    if let (true, Some(l)) = (r.clicked(), limb) {
                        self.model.limb = (!l.is_empty()).then(|| l.clone());
                        self.model.parts.clear();
                    }
                    let (bar, r) = ui.allocate_exact_size(vec2(ui.available_width() - 10.0, ROW), Sense::click_and_drag());
                    let x = |t: f32| bar.left() + 7.0 + t / long * (bar.width() - 14.0);
                    let t = |p: f32| ((p - bar.left() - 7.0) / (bar.width() - 14.0) * long).clamp(0.0, long);
                    let painter = ui.painter_at(bar.expand2(vec2(0.0, 1.0)));
                    painter.rect_filled(bar, 3.0, if n == 0 { theme::STRIP } else if on { theme::PLATE } else { theme::WELL });
                    let step = [0.05, 0.1, 0.25, 0.5, 1.0, 5.0].into_iter().find(|s| s / long * bar.width() > 34.0).unwrap_or(5.0);
                    for k in 0..=(long / step) as usize {
                        let at = k as f32 * step;
                        painter.vline(x(at), bar.y_range(), Stroke::new(1.0, theme::PLATE.gamma_multiply(0.8)));
                        if n == 0 {
                            painter.text(pos2(x(at) + 3.0, bar.top()), Align2::LEFT_TOP, format!("{at:.2}").trim_end_matches('0').trim_end_matches('.'), theme::code(8.5), theme::FAINT);
                        }
                    }
                    if n == limbs.len() + 1 {
                        self.cue_row(&r, &painter, bar, c, &x, &t);
                    } else {
                        self.key_row(&r, &painter, bar, c, limb.map(|l| l.as_str()), more, &x, &t);
                    }
                    painter.vline(x(self.model.time), bar.y_range(), Stroke::new(1.5, Color32::WHITE));
                });
            }
        });
    }

    /// One row of keys; of all limbs, if none is named.
    #[allow(clippy::too_many_arguments)]
    fn key_row(&mut self, r: &egui::Response, painter: &egui::Painter, bar: Rect, c: &mut Clip, limb: Option<&str>, more: bool, x: &dyn Fn(f32) -> f32, t: &dyn Fn(f32) -> f32) {
        let here = |k: &Key| limb.is_none_or(|l| k.limb == l);
        let near = |c: &Clip, p: f32| c.keys.iter().filter(|k| here(k) && (x(k.at) - p).abs() < NEAR).min_by(|a, b| (x(a.at) - p).abs().total_cmp(&(x(b.at) - p).abs())).map(|k| k.at);
        let mut shown: Vec<(f32, bool, Ease)> = c.keys.iter().filter(|k| here(k)).map(|k| (k.at, self.is_chosen(k), k.ease)).collect();
        shown.dedup_by(|a, b| same(a.0, b.0) && { b.1 |= a.1; true });
        // A line from key to key, so that one sees where it rests.
        for w in shown.windows(2).filter(|_| limb.is_some()) {
            painter.hline(x(w[0].0)..=x(w[1].0), bar.center().y, Stroke::new(2.0, theme::OVER));
        }
        let over = r.hover_pos().and_then(|p| near(c, p.x));
        for (at, on, ease) in shown {
            let p = pos2(x(at), bar.center().y);
            let size = if limb.is_none() { 4.0 } else { 5.5 };
            let ink = if on { Color32::WHITE } else if over.is_some_and(|o| same(o, at)) { HOT.gamma_multiply(1.3) } else if limb.is_none() { theme::SOFT } else { HOT };
            if ease == Ease::Hold {
                painter.rect_filled(Rect::from_center_size(p, vec2(size, size) * 1.6), 1.0, ink);
            } else {
                painter.add(Shape::convex_polygon([vec2(0.0, -size), vec2(size, 0.0), vec2(0.0, size), vec2(-size, 0.0)].map(|o| p + o).to_vec(), ink, Stroke::new(1.0, theme::BASE)));
            }
        }
        let take = |s: &mut Self, c: &Clip, at: f32| {
            let mine: Vec<(String, f32)> = c.keys.iter().filter(|k| here(k) && same(k.at, at)).map(|k| (k.limb.clone(), k.at)).collect();
            let has = mine.iter().all(|k| s.model.times.chosen.iter().any(|h| h.0 == k.0 && same(h.1, k.1)));
            if !more && !has {
                s.model.times.chosen.clear();
            } else if more && has {
                s.model.times.chosen.retain(|h| !mine.contains(h));
                return;
            }
            if !has {
                s.model.times.chosen.extend(mine);
            }
            s.model.times.cue = None;
        };
        let from = painter.ctx().input(|i| i.pointer.press_origin());
        if r.drag_started() && let Some(at) = from.and_then(|p| near(c, p.x)) {
            if !more || !self.model.times.chosen.iter().any(|h| here_is(h, limb) && same(h.1, at)) {
                take(self, c, at);
            }
            self.model.times.drag = Some((c.keys.clone(), self.model.times.chosen.clone(), at));
        }
        let Some(p) = r.interact_pointer_pos() else {
            r.clone().tip("Click: go there. Drag a key to move it, Shift chooses more, Delete takes away");
            return;
        };
        if r.dragged() && let Some((keys, chosen, start)) = &self.model.times.drag {
            let first = chosen.iter().map(|h| h.1).fold(f32::MAX, f32::min);
            let last = chosen.iter().map(|h| h.1).fold(0.0, f32::max);
            let by = (grid(t(p.x)) - start).clamp(-first, (c.seconds - last).max(0.0));
            let is = |k: &Key| chosen.iter().any(|h| h.0 == k.limb && same(h.1, k.at));
            let moved: Vec<Key> = keys.iter().filter(|k| is(k)).map(|k| Key { at: k.at + by, ..k.clone() }).collect();
            c.keys = keys.iter().filter(|k| !is(k)).cloned().collect();
            let now = moved.iter().map(|k| (k.limb.clone(), k.at)).collect();
            lay(c, moved);
            (self.model.times.chosen, self.model.time, self.model.running) = (now, start + by, false);
        } else {
            // (It snaps to keys, so that they can be changed.)
            let key = near(c, p.x);
            (self.model.time, self.model.running) = (key.unwrap_or(t(p.x)), false);
            if r.clicked() {
                match key {
                    Some(at) => take(self, c, at),
                    None if !more => self.model.times.chosen.clear(),
                    None => {}
                }
            }
            if r.secondary_clicked() && let Some(at) = key {
                c.keys.retain(|k| !here(k) || !same(k.at, at));
                self.model.times.chosen.clear();
            }
        }
        if r.drag_stopped() {
            self.model.times.drag = None;
        }
    }

    fn cue_row(&mut self, r: &egui::Response, painter: &egui::Painter, bar: Rect, c: &mut Clip, x: &dyn Fn(f32) -> f32, t: &dyn Fn(f32) -> f32) {
        for (i, cue) in c.cues.iter().enumerate() {
            let ink = if self.model.times.cue == Some(i) { Color32::WHITE } else { theme::GO };
            painter.vline(x(cue.at), bar.y_range(), Stroke::new(2.0, ink));
            painter.text(pos2(x(cue.at) + 4.0, bar.center().y), Align2::LEFT_CENTER, &cue.name, FontId::proportional(10.5), ink);
        }
        let from = painter.ctx().input(|i| i.pointer.press_origin());
        if (r.drag_started() || r.clicked()) && let Some(p) = from.or(r.interact_pointer_pos()) {
            self.model.times.cue = c.cues.iter().position(|k| (-NEAR..NEAR * 5.0).contains(&(p.x - x(k.at))));
            self.model.times.chosen.clear();
        }
        if let (true, Some(p), Some(cue)) = (r.dragged(), r.interact_pointer_pos(), self.model.times.cue.and_then(|i| c.cues.get_mut(i))) {
            cue.at = grid(t(p.x));
            (self.model.time, self.model.running) = (cue.at, false);
        }
    }
}

fn here_is(h: &(String, f32), limb: Option<&str>) -> bool {
    limb.is_none_or(|l| h.0 == l)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(at: f32, limb: &str, x: f32) -> Key {
        Key { at, limb: limb.into(), turn: Vec3::new(x, 10.0, 0.0), shift: Vec3::X, ease: Ease::Soft, picture: None }
    }

    #[test]
    fn a_key_is_made_where_the_line_of_time_stands_and_changes_nothing() {
        let mut d = Desk::new();
        let mut m = gos_core::kit::STARTERS.iter().map(|s| (s.1)()).find(|m| !m.clips.is_empty()).expect("one that moves");
        (d.model.clip, d.model.time) = (Some(0), 0.26);
        d.step_time(&m, 1.0);
        assert!((d.model.time - 0.3).abs() < 1e-4);
        let limb = m.limbs[0].name.clone();
        let before = d.key_now(&m, &limb);
        d.model.limb = Some(limb.clone());
        d.key_here(&mut m);
        assert!(m.clips[0].keys.iter().any(|k| k.limb == limb && same(k.at, 0.3)));
        assert!((d.key_now(&m, &limb).0 - before.0).length() < 0.1);
        d.step_time(&m, -99.0);
        assert_eq!(d.model.time, 0.0);
    }

    #[test]
    fn a_key_takes_the_place_of_the_one_that_was_there() {
        let mut c = Clip { name: "a".into(), seconds: 1.0, again: true, keys: vec![key(0.5, "leg_left", 1.0), key(0.5, "leg_right", 2.0)], cues: Vec::new() };
        lay(&mut c, vec![key(0.51, "leg_left", 9.0), key(0.0, "leg_left", 3.0)]);
        assert_eq!(c.keys.iter().map(|k| k.turn.x).collect::<Vec<_>>(), [3.0, 2.0, 9.0]);
        assert_eq!(moments(&c).len(), 2);
    }

    #[test]
    fn flipped_twice_is_as_it_was() {
        let k = key(0.2, "arm_left", 40.0);
        let f = flipped(&k);
        assert_eq!((f.limb.as_str(), f.turn, f.shift), ("arm_right", Vec3::new(40.0, -10.0, 0.0), Vec3::NEG_X));
        assert_eq!(flipped(&f), k);
    }

    #[test]
    fn the_poses_beside_are_the_nearest_ones() {
        let c = Clip { name: "a".into(), seconds: 1.0, again: true, keys: vec![key(0.0, "", 0.0), key(0.3, "", 0.0), key(0.6, "", 0.0)], cues: Vec::new() };
        let t = Times::default().beside(&c, 0.3);
        assert_eq!(t.iter().map(|t| t.0).collect::<Vec<_>>(), [0.0, 0.6]);
    }
}
