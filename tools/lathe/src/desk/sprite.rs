//! Where sprites are drawn: pixels, pictures one after another, and the movements they make.

use super::{Desk, theme};
use crate::snap::{self, Drawn, Seen};
use bevy_egui::egui::{self, Color32, Key as K, Modifiers as M, PointerButton as B, Rect, Sense, Stroke, vec2};
use oz_lathe::{assets::{INKS, Reel, Sprite}, doc::Shelf, edit::Edit};
use theme::{DIM, HOT};

#[derive(Clone, Copy, PartialEq, Default)]
enum Tool {
    #[default]
    Pen,
    Rub,
    Fill,
    Line,
    Box,
    Ball,
    Take,
    /// A part of the picture, to be moved, copied or thrown away.
    Pick,
    /// A color becomes the next darker one, or with Shift the next lighter one.
    Shade,
}

/// What one draws with, and on which picture.
#[derive(Default)]
pub struct Bench {
    tool: Tool,
    ink: usize,
    frame: usize,
    mirror: bool,
    from: Option<(i32, i32)>,
    last: Option<(i32, i32)>,
    reel: Option<usize>,
    clock: f32,
    seen: String,
    /// All pictures as they were before their size began to change: what is cut off while a
    /// number is on its way comes back.
    whole: Option<Vec<Vec<String>>>,
    /// How many pixels the pen covers each way, less one.
    wide: i32,
    /// Only every other pixel is colored.
    dither: bool,
    /// How much larger than to fit it is shown, less one; and how far it was pushed aside.
    zoom: f32,
    aside: egui::Vec2,
    picked: Option<Picked>,
    /// What was copied: from any sprite to any other.
    kept: Option<Grid>,
    /// The box that draws a sprite after a model.
    after: Option<(String, Drawn)>,
    /// It is to be cut into the pieces of a puppet.
    puppet: bool,
    /// The next picture is seen faintly as well.
    ahead: bool,
    /// The cells this stroke has shaded already.
    shaded: Vec<(i32, i32)>,
}

/// A part of a picture that was taken hold of.
struct Picked {
    at: (i32, i32),
    part: Grid,
    /// The picture without it.
    under: Grid,
    /// Where in it the hand is.
    hold: Option<(i32, i32)>,
}

impl Picked {
    /// Cut out of a picture, from one corner to the other.
    fn cut(g: &Grid, a: (i32, i32), b: (i32, i32)) -> Option<Self> {
        let (w, h) = (g.first()?.len() as i32, g.len() as i32);
        let (lo, hi) = ((a.0.min(b.0).max(0), a.1.min(b.1).max(0)), (a.0.max(b.0).min(w - 1), a.1.max(b.1).min(h - 1)));
        if lo.0 > hi.0 || lo.1 > hi.1 {
            return None;
        }
        let part: Grid = (lo.1..=hi.1).map(|y| (lo.0..=hi.0).map(|x| g[y as usize][x as usize]).collect()).collect();
        let mut under = g.clone();
        (lo.1..=hi.1).for_each(|y| (lo.0..=hi.0).for_each(|x| dot(&mut under, x, y, '.')));
        Some(Self { at: lo, part, under, hold: None })
    }
    fn size(&self) -> (i32, i32) {
        (self.part.first().map_or(0, Vec::len) as i32, self.part.len() as i32)
    }
    fn has(&self, c: (i32, i32)) -> bool {
        let s = self.size();
        c.0 >= self.at.0 && c.1 >= self.at.1 && c.0 < self.at.0 + s.0 && c.1 < self.at.1 + s.1
    }
    /// The picture with it where it is now.
    fn laid(&self) -> Grid {
        let mut g = self.under.clone();
        for (y, r) in self.part.iter().enumerate() {
            r.iter().enumerate().filter(|c| *c.1 != '.').for_each(|(x, c)| dot(&mut g, self.at.0 + x as i32, self.at.1 + y as i32, *c));
        }
        g
    }
}

/// Sets of colors that go well together.
const PALETTES: &[(&str, &[&str])] = &[
    ("BRIGHT", &oz_lathe::assets::USUAL_INKS),
    ("FOREST", &["#10141c", "#1c2c30", "#2c4a3c", "#4a7a44", "#86a84a", "#d4d06a", "#f4f0c8", "#5a3a30", "#8a5a3c", "#c48a54", "#e8c088", "#b03a3a", "#e0743c", "#4a5a7a", "#7a9ab0", "#b8d4d0"]),
    ("DUSK", &["#0e0a1a", "#241a3a", "#46285a", "#7a3a6a", "#b8506a", "#e87a5a", "#ffb060", "#ffe4a0", "#1e2c50", "#2e5078", "#4a88a0", "#8ac8b8", "#5a4a5a", "#8e7a80", "#c8b4a8", "#fff4e4"]),
    ("CAVE", &["#08080e", "#181a26", "#2a2e40", "#444c60", "#6c7688", "#a0a8b0", "#dce0dc", "#30202a", "#563040", "#8a4a44", "#c87a4a", "#f0b860", "#1a4a50", "#2a8a80", "#60d0a8", "#c8ffd8"]),
    ("FOUR GREENS", &["#0f2a1c", "#2f5a34", "#7aa04a", "#d4e08a"]),
    ("GREYS", &["#0a0a0c", "#28282c", "#4a4a50", "#707078", "#9a9aa2", "#c4c4ca", "#eaeaee", "#ffffff"]),
];

/// The color of a set that comes nearest to one.
fn nearest(inks: &[glam::Vec3], c: glam::Vec3) -> usize {
    inks.iter().enumerate().min_by(|a, b| a.1.distance_squared(c).total_cmp(&b.1.distance_squared(c))).map_or(0, |i| i.0)
}
/// The next darker or lighter color a sprite has; one is mixed if there is none like it and room for it.
fn shade(inks: &mut Vec<glam::Vec3>, i: usize, lighter: bool) -> usize {
    /// How much darker the next one is, how much is added to a lighter one, and how far off a color of the set may be from it.
    const DARK: f32 = 0.72;
    const LIGHT: f32 = 0.05;
    const NEAR: f32 = 0.16;
    const COOL: glam::Vec3 = glam::Vec3::new(0.94, 0.96, 1.10);
    let Some(was) = inks.get(i).copied() else { return i };
    // (Shadows go to blue, light to yellow: that looks less like mud.)
    let want = if lighter { was / (DARK * COOL) + LIGHT } else { was * DARK * COOL }.clamp(glam::Vec3::ZERO, glam::Vec3::ONE);
    let sum = |c: glam::Vec3| c.element_sum();
    let found = inks.iter().enumerate().filter(|(_, c)| if lighter { sum(**c) > sum(was) + 0.02 } else { sum(**c) < sum(was) - 0.02 }).min_by(|a, b| a.1.distance(want).total_cmp(&b.1.distance(want))).map(|(k, c)| (k, c.distance(want)));
    match found {
        Some((k, far)) if far < NEAR || inks.len() >= INKS.len() => k,
        _ if inks.len() < INKS.len() && was.distance(want) > 0.03 => {
            inks.push(want);
            inks.len() - 1
        }
        _ => i,
    }
}
/// A line of a color around everything that is there.
fn outlined(g: &Grid, c: char) -> Grid {
    let mut out = g.clone();
    let full = |x: i32, y: i32| usize::try_from(y).ok().and_then(|y| g.get(y)).and_then(|r| r.get(usize::try_from(x).ok()?)).is_some_and(|c| *c != '.');
    for (y, r) in g.iter().enumerate() {
        for x in 0..r.len() {
            let (a, b) = (x as i32, y as i32);
            if !full(a, b) && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(i, k)| full(a + i, b + k)) {
                out[y][x] = c;
            }
        }
    }
    out
}

type Grid = Vec<Vec<char>>;

fn grid(s: &Sprite, i: usize) -> Grid {
    s.frames.get(i).map(|f| f.iter().map(|r| r.chars().collect()).collect()).unwrap_or_default()
}
fn text(g: &Grid) -> Vec<String> {
    g.iter().map(|r| r.iter().collect()).collect()
}
fn dot(g: &mut Grid, x: i32, y: i32, c: char) {
    if let Some(p) = usize::try_from(y).ok().and_then(|y| g.get_mut(y)).and_then(|r| r.get_mut(usize::try_from(x).ok()?)) {
        *p = c;
    }
}
/// Every cell on the way from one to another.
fn line(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).max(1);
    (0..=n).map(|i| (a.0 + ((b.0 - a.0) as f32 * i as f32 / n as f32).round() as i32, a.1 + ((b.1 - a.1) as f32 * i as f32 / n as f32).round() as i32)).collect()
}
fn shape(tool: Tool, a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let (lx, hx, ly, hy) = (a.0.min(b.0), a.0.max(b.0), a.1.min(b.1), a.1.max(b.1));
    match tool {
        Tool::Box => (ly..=hy).flat_map(|y| (lx..=hx).map(move |x| (x, y))).collect(),
        Tool::Ball => {
            let (cx, cy) = ((lx + hx) as f32 * 0.5, (ly + hy) as f32 * 0.5);
            let (rx, ry) = ((hx - lx) as f32 * 0.5 + 0.5, (hy - ly) as f32 * 0.5 + 0.5);
            (ly..=hy).flat_map(|y| (lx..=hx).map(move |x| (x, y))).filter(|(x, y)| ((*x as f32 - cx) / rx).powi(2) + ((*y as f32 - cy) / ry).powi(2) <= 1.0).collect()
        }
        _ => line(a, b),
    }
}
fn flood(g: &mut Grid, at: (i32, i32), c: char) {
    let read = |g: &Grid, (x, y): (i32, i32)| usize::try_from(y).ok().and_then(|y| g.get(y)).and_then(|r| r.get(usize::try_from(x).ok()?)).copied();
    let Some(was) = read(g, at).filter(|w| *w != c) else { return };
    let mut todo = vec![at];
    while let Some(p) = todo.pop() {
        if read(g, p) == Some(was) {
            dot(g, p.0, p.1, c);
            todo.extend([(p.0 + 1, p.1), (p.0 - 1, p.1), (p.0, p.1 + 1), (p.0, p.1 - 1)]);
        }
    }
}

/// Draws a picture into a part of the screen.
pub fn show(painter: &egui::Painter, s: &Sprite, frame: usize, at: Rect) {
    let (w, h) = s.size();
    let k = (at.width() / w.max(1) as f32).min(at.height() / h.max(1) as f32);
    // (Whole pixels of the screen, or it looks smeared.)
    let k = if k >= 2.0 { k.floor() } else { k };
    let from = at.center() - vec2(w as f32, h as f32) * k * 0.5;
    for y in 0..h {
        for x in 0..w {
            if let Some(i) = s.ink(frame, x, y) {
                painter.rect_filled(Rect::from_min_size(from + vec2(x as f32, y as f32) * k, vec2(k + 0.3, k + 0.3)), 0.0, theme::paint(s.inks.get(i).copied().unwrap_or(glam::Vec3::ONE)));
            }
        }
    }
}

/// How tall a puppet made of a sprite is, in metres.
const TALL: f32 = 1.6;

impl Desk {
    /// A model of paper out of a sprite: each piece of it that stands by itself is a sheet.
    fn puppet(&mut self, name: &str, s: &Sprite) {
        let mut edits = Vec::new();
        let mut m = oz_lathe::assets::Model { flat: true, ..Default::default() };
        let (w, h) = s.size();
        let pixel = TALL / h as f32;
        let pieces = s.pieces();
        for (i, (one, (x, y))) in pieces.iter().enumerate() {
            let own = if pieces.len() == 1 { name.to_string() } else { self.project.free_name(Shelf::Sprites, &format!("{name}_{}", i + 1)) };
            let (pw, ph) = one.size();
            let ahead = (*x as f32 + (pw as f32 - w as f32) * 0.5) * pixel;
            let mut p = oz_lathe::assets::Part::sheet(&own, one, [if pieces.len() > 1 { oz_lathe::model::PAPER * (i + 1) as f32 } else { 0.0 }, (h as f32 - *y as f32 - ph as f32 * 0.5) * pixel, -ahead], pixel);
            p.name.clone_from(&own);
            // (Each on a layer of its own, and the same from both sides.)
            p.mirror = pieces.len() > 1;
            m.parts.push(p);
            if own != name {
                edits.push(Edit::Thing { shelf: Shelf::Sprites, name: own, text: serde_json::to_string_pretty(one).ok() });
            }
        }
        if m.parts.is_empty() {
            return self.say("DRAW SOMETHING FIRST", true);
        }
        let model = self.project.free_name(Shelf::Models, name);
        edits.push(Edit::Thing { shelf: Shelf::Models, name: model.clone(), text: serde_json::to_string_pretty(&m).ok() });
        self.edit(edits);
        self.settle(false);
        self.show(Shelf::Models, &model);
        self.say("DRAG THE PIECES TOGETHER, THEN HANG THEM ON LIMBS", false);
    }

    pub(super) fn sprite_space(&mut self, ui: &mut egui::Ui) {
        let Some((name, was)) = self.opened(Shelf::Sprites).and_then(|n| Some((n.clone(), self.project.sprites.get(&n)?.clone()))) else {
            egui::CentralPanel::default().show(ui, |ui| super::empty(ui, "NO SPRITE IS OPEN. + NEW MAKES ONE."));
            return;
        };
        let mut s = was.clone();
        let b = &mut self.sprite;
        if b.seen != name {
            *b = Bench { seen: name.clone(), ink: 3, kept: b.kept.take(), wide: b.wide, ..Bench::default() };
        }
        b.frame = b.frame.min(s.frames.len().saturating_sub(1));
        b.clock += ui.input(|i| i.stable_dt).min(0.1);
        if let Some((model, new, over)) = Self::drawn_after(ui.ctx(), b, &self.project) {
            // (An empty one that waits for its picture is not left lying there.)
            if over || s.frames.iter().flatten().all(|r| r.chars().all(|c| c == '.')) {
                s = new;
                (b.frame, b.reel, b.picked) = (0, (!s.reels.is_empty()).then_some(0), None);
            } else {
                let own = self.project.free_name(Shelf::Sprites, &model);
                self.put(Shelf::Sprites, &own, &new);
                self.show(Shelf::Sprites, &own);
                self.say(&format!("{} IS A NEW SPRITE", own.to_uppercase()), false);
                return;
            }
        }
        let (shift, ctrl) = ui.input(|i| (i.modifiers.shift, i.modifiers.command));
        egui::Panel::right("inks").default_size(232.0).show(ui, |ui| {
            ui.add_space(4.0);
            theme::head(ui, "COLORS");
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
                for i in 0..s.inks.len() {
                    let (r, hit) = ui.allocate_exact_size(vec2(25.0, 25.0), Sense::click());
                    ui.painter().rect_filled(r, 4.0, theme::paint(s.inks[i]));
                    if b.ink == i {
                        ui.painter().rect_stroke(r, 4.0, Stroke::new(2.5, HOT), egui::StrokeKind::Outside);
                    }
                    if hit.clicked() {
                        b.ink = i;
                        if b.tool == Tool::Rub {
                            b.tool = Tool::Pen;
                        }
                    }
                }
            });
            b.ink = b.ink.min(s.inks.len().saturating_sub(1));
            ui.horizontal(|ui| {
                if let Some(c) = s.inks.get_mut(b.ink) {
                    theme::color(ui, c);
                    ui.label(theme::dim("CHANGES THIS COLOR EVERYWHERE"));
                }
            });
            if s.inks.len() < INKS.len() && theme::press(ui, super::icons::Icon::Plus, "COLOR", theme::Press::Plain).clicked() {
                let c = s.inks.get(b.ink).copied().unwrap_or(glam::Vec3::ONE);
                s.inks.push(c * 0.8);
                b.ink = s.inks.len() - 1;
            }
            egui::ComboBox::from_id_salt("palettes").selected_text("OTHER COLORS").width(150.0).show_ui(ui, |ui| {
                ui.label(theme::dim("Each color becomes the one of the set\nthat is most like it. Undo brings them back."));
                for (word, set) in PALETTES {
                    let inks: Vec<glam::Vec3> = set.iter().filter_map(|c| oz_lathe::value::color(c)).collect();
                    let r = ui.horizontal(|ui| {
                        let r = theme::press(ui, None, word, theme::Press::Quiet);
                        for c in &inks {
                            let (q, _) = ui.allocate_exact_size(vec2(8.0, 14.0), Sense::hover());
                            ui.painter().rect_filled(q, 0.0, theme::paint(*c));
                        }
                        r
                    }).inner;
                    if r.clicked() {
                        let to: Vec<char> = s.inks.iter().map(|c| INKS.chars().nth(nearest(&inks, *c)).unwrap_or('0')).collect();
                        for row in s.frames.iter_mut().flatten() {
                            *row = row.chars().map(|c| INKS.find(c).and_then(|i| to.get(i).copied()).unwrap_or('.')).collect();
                        }
                        b.ink = s.inks.get(b.ink).map_or(0, |c| nearest(&inks, *c));
                        (s.inks, b.picked) = (inks, None);
                        ui.close();
                    }
                }
            });
            ui.separator();
            let (w, h) = s.size();
            let (mut nw, mut nh) = (w, h);
            let mut changing = false;
            ui.horizontal(|ui| {
                theme::head(ui, "SIZE");
                let a = ui.add(egui::DragValue::new(&mut nw).range(1..=64)).on_hover_text("How many pixels wide");
                let b = ui.add(egui::DragValue::new(&mut nh).range(1..=64)).on_hover_text("How many pixels high");
                changing = [a, b].iter().any(|r| r.has_focus() || r.dragged() || r.changed());
            });
            if !changing {
                b.whole = None;
            } else if (nw, nh) != (w, h) {
                s.frames.clone_from(b.whole.get_or_insert_with(|| s.frames.clone()));
                for f in &mut s.frames {
                    f.resize(nh, String::new());
                    f.iter_mut().for_each(|r| *r = format!("{:.<nw$}", r.chars().take(nw).collect::<String>()));
                }
            }
            ui.separator();
            theme::head(ui, "MOVEMENTS");
            ui.label(theme::dim("idle, run and jump play by themselves in a walker"));
            let mut gone = None;
            let last = s.frames.len() - 1;
            for (i, r) in s.reels.iter_mut().enumerate() {
                ui.push_id(i, |ui| {
                    ui.horizontal(|ui| {
                        if theme::tool(ui, b.reel == Some(i), super::icons::Icon::Play, "").on_hover_text("Shows it below").clicked() {
                            b.reel = if b.reel == Some(i) { None } else { Some(i) };
                        }
                        ui.add(egui::TextEdit::singleline(&mut r.name).desired_width(58.0));
                        ui.add(egui::DragValue::new(&mut r.from).range(0..=last)).on_hover_text("Its first picture");
                        ui.add(egui::DragValue::new(&mut r.to).range(0..=last)).on_hover_text("Its last picture");
                        ui.add(egui::DragValue::new(&mut r.fps).range(0.5..=30.0).speed(0.1)).on_hover_text("Pictures a second");
                        if theme::sign(ui, super::icons::Icon::Cross, "Takes it away").clicked() {
                            gone = Some(i);
                        }
                    });
                });
            }
            if let Some(i) = gone {
                s.reels.remove(i);
                b.reel = None;
            }
            if theme::press(ui, super::icons::Icon::Plus, "MOVEMENT", theme::Press::Plain).clicked() {
                let name = ["idle", "run", "jump", "attack"].iter().find(|n| !s.reels.iter().any(|r| r.name == **n)).unwrap_or(&"more");
                s.reels.push(Reel { name: name.to_string(), from: b.frame, to: last, fps: 8.0 });
                b.reel = Some(s.reels.len() - 1);
            }
            ui.add_space(8.0);
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 130.0), Sense::hover());
            ui.painter().rect_filled(r, 6.0, theme::WELL);
            let shown = b.reel.and_then(|i| s.reels.get(i)).map_or(b.frame, |r| s.frame(&r.name, b.clock));
            show(ui.painter(), &s, shown, r.shrink(10.0));
        });
        egui::Panel::bottom("frames").exact_size(92.0).show(ui, |ui| {
            egui::ScrollArea::horizontal().auto_shrink(false).show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    for i in 0..s.frames.len() {
                        let (r, hit) = ui.allocate_exact_size(vec2(64.0, 64.0), Sense::click());
                        ui.painter().rect_filled(r, 4.0, theme::WELL);
                        show(ui.painter(), &s, i, r.shrink(6.0));
                        ui.painter().text(r.left_top() + vec2(4.0, 2.0), egui::Align2::LEFT_TOP, i, theme::code(10.0), DIM);
                        if b.frame == i {
                            ui.painter().rect_stroke(r, 4.0, Stroke::new(2.0, HOT), egui::StrokeKind::Inside);
                        }
                        if hit.clicked() {
                            (b.frame, b.picked) = (i, None);
                        }
                    }
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            use super::icons::Icon as I;
                            for (icon, by, about) in [(I::Left, -1_isize, "This picture comes earlier"), (I::Right, 1, "This picture comes later")] {
                                let to = b.frame as isize + by;
                                if ui.add_enabled_ui((0..s.frames.len() as isize).contains(&to), |ui| theme::sign(ui, icon, about)).inner.clicked() {
                                    s.frames.swap(b.frame, to as usize);
                                    b.frame = to as usize;
                                }
                            }
                            if theme::tool(ui, b.ahead, Some(I::Eye), "").on_hover_text("Shows the next picture faintly too, not only the one before").clicked() {
                                b.ahead = !b.ahead;
                            }
                        });
                        if theme::press(ui, super::icons::Icon::Plus, "COPY", theme::Press::Plain).on_hover_text("Another picture like this one, after it").clicked() {
                            let f = s.frames[b.frame].clone();
                            s.frames.insert(b.frame + 1, f);
                            // (Movements stay with their pictures, and the new one is part of what it was copied from.)
                            for r in &mut s.reels {
                                r.from += (r.from > b.frame) as usize;
                                r.to += (r.to >= b.frame) as usize;
                            }
                            b.frame += 1;
                        }
                        if ui.add_enabled_ui(s.frames.len() > 1, |ui| theme::press(ui, super::icons::Icon::Cross, "REMOVE", theme::Press::Quiet)).inner.clicked() {
                            let gone = b.frame;
                            s.frames.remove(gone);
                            b.frame = b.frame.min(s.frames.len() - 1);
                            let last = s.frames.len() - 1;
                            for r in &mut s.reels {
                                r.from = (r.from - (r.from > gone) as usize).min(last);
                                r.to = r.to.saturating_sub((r.to >= gone) as usize).clamp(r.from, last);
                            }
                        }
                    });
                });
            });
        });
        egui::Panel::top("tools").frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(6, 3))).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                for (t, word, k) in [(Tool::Pick, "CHOOSE", K::V), (Tool::Pen, "PEN", K::B), (Tool::Rub, "RUB OUT", K::E), (Tool::Shade, "SHADE", K::D), (Tool::Fill, "FILL", K::G), (Tool::Line, "LINE", K::L), (Tool::Box, "BOX", K::U), (Tool::Ball, "BALL", K::O), (Tool::Take, "TAKE COLOR", K::I)] {
                    if theme::tool(ui, b.tool == t, None, word).on_hover_text(format!("{}   {}", k.name(), match t { Tool::Pick => "Draw a frame around a part. Drag moves it, Ctrl+C, X and V, Delete", Tool::Shade => "The next darker color; with Shift the next lighter", Tool::Take => "Or hold Alt with any other", Tool::Rub => "Or use the right button", _ => "" })).clicked() || !ui.ctx().text_edit_focused() && ui.input_mut(|i| i.consume_key(M::NONE, k)) {
                        (b.tool, b.picked) = (t, None);
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                ui.label(theme::dim("PEN"));
                for n in 0..4 {
                    if theme::tool(ui, b.wide == n, None, &format!("{}", n + 1)).on_hover_text("How many pixels the pen, rubber and shade cover: [ and ]").clicked() {
                        b.wide = n;
                    }
                }
                if !ui.ctx().text_edit_focused() {
                    b.wide = (b.wide + ui.input(|i| i.key_pressed(K::CloseBracket) as i32 - i.key_pressed(K::OpenBracket) as i32)).clamp(0, 7);
                }
                if theme::tool(ui, b.dither, Some(super::icons::Icon::Shelf(Shelf::Tiles)), "DITHER").on_hover_text("Colors only every other pixel: two colors look like one between them").clicked() {
                    b.dither = !b.dither;
                }
                if theme::tool(ui, b.mirror, None, "MIRROR").on_hover_text("Draws on both sides at once").clicked() {
                    b.mirror = !b.mirror;
                }
                ui.separator();
                let mut whole = |ui: &mut egui::Ui, icon: Option<super::icons::Icon>, word: &str, about: &str, f: &dyn Fn(&Grid) -> Grid| {
                    if theme::press(ui, icon, word, theme::Press::Quiet).on_hover_text(about).clicked() {
                        s.frames[b.frame] = text(&f(&grid(&s, b.frame)));
                    }
                };
                use super::icons::Icon as I;
                whole(ui, Some(I::Flip), "", "Left becomes right", &|g| g.iter().map(|r| r.iter().rev().copied().collect()).collect());
                whole(ui, Some(I::Left), "", "One pixel to the left", &|g| g.iter().map(|r| { let mut r = r.clone(); r.rotate_left(1); r }).collect());
                whole(ui, Some(I::Right), "", "One pixel to the right", &|g| g.iter().map(|r| { let mut r = r.clone(); r.rotate_right(1); r }).collect());
                whole(ui, Some(I::Up), "", "One pixel up", &|g| { let mut g = g.clone(); g.rotate_left(1); g });
                whole(ui, Some(I::Down), "", "One pixel down", &|g| { let mut g = g.clone(); g.rotate_right(1); g });
                whole(ui, None, "TURN", "A quarter around, to the right", &|g| { let (w, h) = (g.first().map_or(0, Vec::len), g.len()); (0..h).map(|y| (0..w).map(|x| { let (a, c) = (x as f32 - (w as f32 - 1.0) * 0.5, y as f32 - (h as f32 - 1.0) * 0.5); let (i, k) = (((w as f32 - 1.0) * 0.5 + c).round(), ((h as f32 - 1.0) * 0.5 - a).round()); if i < 0.0 || k < 0.0 { '.' } else { g.get(k as usize).and_then(|r| r.get(i as usize)).copied().unwrap_or('.') } }).collect()).collect() });
                let ink = INKS.chars().nth(b.ink).unwrap_or('0');
                whole(ui, None, "OUTLINE", "A line of the chosen color around all that is there", &|g| outlined(g, ink));
                whole(ui, None, "CLEAR", "Rubs out this picture", &|g| g.iter().map(|r| vec!['.'; r.len()]).collect());
                ui.separator();
                if theme::press(ui, Some(I::Both), "PUPPET", theme::Press::Plain).on_hover_text("Makes a model you can rig and move out of it: what stands by itself in the picture - a head, an arm, a leg - becomes a piece of its own").clicked() {
                    b.puppet = true;
                }
                if theme::press(ui, Some(I::Shelf(Shelf::Models)), "FROM A MODEL", theme::Press::Plain).on_hover_text("Draws this sprite after one of your models, with all of its movements").clicked() {
                    b.after = self.project.models.keys().next().map(|m| (m.clone(), Drawn::default()));
                }
            });
        });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::BASE)).show(ui, |ui| {
            let (w, h) = s.size();
            let area = ui.available_rect_before_wrap();
            let fit = ((area.width() - 30.0) / w as f32).min((area.height() - 30.0) / h as f32).floor().max(2.0);
            let r = ui.interact(area, "pixels".into(), Sense::click_and_drag());
            // The wheel goes nearer to where the hand is; the middle button pushes it about.
            let turned = ui.input(|i| i.smooth_scroll_delta().y + (i.zoom_delta() - 1.0) * 200.0);
            if r.hovered() && turned != 0.0 {
                let was = 1.0 + b.zoom;
                b.zoom = (was * (turned * 0.004).exp()).clamp(1.0, 12.0) - 1.0;
                if let Some(hand) = ui.input(|i| i.pointer.hover_pos()) {
                    let away = hand - area.center() - b.aside;
                    b.aside -= away * ((1.0 + b.zoom) / was - 1.0);
                }
                if b.zoom < 0.01 {
                    b.aside = egui::Vec2::ZERO;
                }
            }
            if r.dragged_by(B::Middle) {
                b.aside += r.drag_delta();
            }
            let k = (fit * (1.0 + b.zoom)).round();
            let at = Rect::from_center_size(area.center() + b.aside, vec2(w as f32, h as f32) * k);
            let p = ui.painter_at(area);
            // Nothing is shown as a board of two greys.
            for y in 0..h {
                for x in 0..w {
                    let c = if (x + y) % 2 == 0 { 38 } else { 46 };
                    p.rect_filled(Rect::from_min_size(at.min + vec2(x as f32, y as f32) * k, vec2(k, k)), 0.0, Color32::from_gray(c));
                }
            }
            // The picture before, faintly, to draw the next one after it.
            if b.frame > 0 {
                let mut ghost = p.clone();
                ghost.set_opacity(0.18);
                show(&ghost, &s, b.frame - 1, at);
            }
            if b.ahead && b.frame + 1 < s.frames.len() {
                let mut ghost = p.clone();
                ghost.set_opacity(0.12);
                show(&ghost, &s, b.frame + 1, at);
            }
            show(&p, &s, b.frame, at);
            if k >= 9.0 {
                for x in 0..=w {
                    p.vline(at.left() + x as f32 * k, at.y_range(), Stroke::new(1.0, Color32::from_black_alpha(if x % 8 == 0 { 110 } else { 45 })));
                }
                for y in 0..=h {
                    p.hline(at.x_range(), at.top() + y as f32 * k, Stroke::new(1.0, Color32::from_black_alpha(if y % 8 == 0 { 110 } else { 45 })));
                }
            }
            p.rect_stroke(at, 0.0, Stroke::new(1.0, theme::PLATE), egui::StrokeKind::Outside);
            let place = |c: (i32, i32), size: (i32, i32)| Rect::from_min_size(at.min + vec2(c.0 as f32, c.1 as f32) * k, vec2(size.0 as f32, size.1 as f32) * k);
            // What was chosen: copied, cut, thrown away, put in, moved with the arrows.
            let mut g = grid(&s, b.frame);
            if !ui.ctx().text_edit_focused() {
                let (copy, cut, paste) = ui.input(|i| i.events.iter().fold((false, false, false), |t, e| match e { egui::Event::Copy => (true, t.1, t.2), egui::Event::Cut => (t.0, true, t.2), egui::Event::Paste(_) => (t.0, t.1, true), _ => t }));
                let key = |k: K| ui.input(|i| i.key_pressed(k));
                if ctrl && key(K::A) {
                    (b.tool, b.picked) = (Tool::Pick, Picked::cut(&g, (0, 0), (w as i32, h as i32)));
                }
                if copy || cut {
                    b.kept = Some(b.picked.as_ref().map_or_else(|| g.clone(), |p| p.part.clone()));
                }
                if (cut || key(K::Delete) || key(K::Backspace)) && let Some(p) = b.picked.take() {
                    g = p.under;
                }
                if (paste || ctrl && key(K::V)) && let Some(part) = b.kept.clone() {
                    let mut p = Picked { at: (0, 0), part, under: g.clone(), hold: None };
                    p.at = ((w as i32 - p.size().0) / 2, (h as i32 - p.size().1) / 2);
                    g = p.laid();
                    (b.tool, b.picked) = (Tool::Pick, Some(p));
                }
                if key(K::Escape) || key(K::Enter) {
                    b.picked = None;
                }
                let step = (key(K::ArrowRight) as i32 - key(K::ArrowLeft) as i32, key(K::ArrowDown) as i32 - key(K::ArrowUp) as i32);
                if step != (0, 0) && let Some(p) = &mut b.picked {
                    p.at = (p.at.0 + step.0, p.at.1 + step.1);
                    g = p.laid();
                }
                s.frames[b.frame] = text(&g);
            }
            if let Some(q) = &b.picked {
                p.rect_stroke(place(q.at, q.size()), 0.0, Stroke::new(2.0, HOT), egui::StrokeKind::Outside);
            }
            let Some(hand) = ui.input(|i| i.pointer.hover_pos()).filter(|_| r.hovered() || r.dragged()) else {
                b.last = None;
                return;
            };
            let cell = (((hand.x - at.left()) / k).floor() as i32, ((hand.y - at.top()) / k).floor() as i32);
            let right = r.dragged_by(B::Secondary) || r.clicked_by(B::Secondary);
            let tool = if ui.input(|i| i.modifiers.alt) && b.tool != Tool::Pick { Tool::Take } else { b.tool };
            let held = r.dragged_by(B::Primary) || ui.input(|i| i.pointer.primary_pressed()) && r.contains_pointer() || right;
            let ink = if right || tool == Tool::Rub { '.' } else { INKS.chars().nth(b.ink).unwrap_or('0') };
            let both = |c: &[(i32, i32)], mirror: bool| -> Vec<(i32, i32)> { c.iter().flat_map(|(x, y)| [Some((*x, *y)), mirror.then_some((w as i32 - 1 - x, *y))]).flatten().collect() };
            let (dither, wide) = (b.dither, b.wide);
            // All cells the pen covers there.
            let broad = |c: &[(i32, i32)]| -> Vec<(i32, i32)> {
                let mut out: Vec<_> = c.iter().flat_map(|(x, y)| (0..=wide).flat_map(move |j| (0..=wide).map(move |i| (x + i - wide / 2, y + j - wide / 2)))).filter(|(x, y)| !dither || (x + y) % 2 == 0).collect();
                out.sort_unstable();
                out.dedup();
                out
            };
            let pressed = ui.input(|i| i.pointer.primary_pressed()) && r.contains_pointer();
            let shaped = matches!(tool, Tool::Line | Tool::Box | Tool::Ball) && !right;
            if tool == Tool::Pick {
                if pressed {
                    match &mut b.picked {
                        Some(p) if p.has(cell) => p.hold = Some((cell.0 - p.at.0, cell.1 - p.at.1)),
                        _ => (b.picked, b.from) = (None, Some(cell)),
                    }
                }
                if let Some(q) = &mut b.picked && let Some(h) = q.hold {
                    // (With Shift what was there stays: one more of it.)
                    if pressed && shift {
                        q.under = q.laid();
                    }
                    q.at = (cell.0 - h.0, cell.1 - h.1);
                    g = q.laid();
                    if !ui.input(|i| i.pointer.primary_down()) {
                        q.hold = None;
                    }
                } else if let Some(f) = b.from {
                    let (lo, hi) = ((f.0.min(cell.0), f.1.min(cell.1)), (f.0.max(cell.0), f.1.max(cell.1)));
                    p.rect_stroke(place(lo, (hi.0 - lo.0 + 1, hi.1 - lo.1 + 1)), 0.0, Stroke::new(1.5, Color32::WHITE), egui::StrokeKind::Outside);
                    if !ui.input(|i| i.pointer.primary_down()) {
                        b.from = None;
                        b.picked = (f != cell).then(|| Picked::cut(&g, f, cell)).flatten();
                    }
                }
            } else if shaped {
                if held && b.from.is_none() {
                    b.from = Some(cell);
                }
                if let Some(f) = b.from {
                    let cells = both(&shape(tool, f, cell), b.mirror);
                    if r.drag_stopped() || r.clicked() {
                        cells.iter().for_each(|c| dot(&mut g, c.0, c.1, ink));
                        b.from = None;
                    } else {
                        for c in cells {
                            p.rect_filled(Rect::from_min_size(at.min + vec2(c.0 as f32, c.1 as f32) * k, vec2(k, k)), 0.0, HOT.gamma_multiply(0.6));
                        }
                    }
                }
            } else if held {
                match tool {
                    Tool::Shade if !right => {
                        for c in both(&broad(&line(b.last.unwrap_or(cell), cell)), b.mirror) {
                            let was = usize::try_from(c.1).ok().and_then(|y| g.get(y)).and_then(|r| r.get(usize::try_from(c.0).ok()?)).and_then(|c| INKS.find(*c));
                            if let Some(was) = was.filter(|_| !b.shaded.contains(&c)) {
                                let to = shade(&mut s.inks, was, shift);
                                dot(&mut g, c.0, c.1, INKS.chars().nth(to).unwrap_or('0'));
                                b.shaded.push(c);
                            }
                        }
                    }
                    Tool::Fill if !right => {
                        if ui.input(|i| i.pointer.primary_pressed()) {
                            flood(&mut g, cell, ink);
                        }
                    }
                    Tool::Take if !right => {
                        if let (Ok(x), Ok(y)) = (usize::try_from(cell.0), usize::try_from(cell.1)) && let Some(i) = s.ink(b.frame, x, y) {
                            b.ink = i;
                        }
                    }
                    _ => {
                        for c in both(&broad(&line(b.last.unwrap_or(cell), cell)), b.mirror) {
                            dot(&mut g, c.0, c.1, ink);
                        }
                    }
                }
                b.last = Some(cell);
            } else {
                b.last = None;
                b.shaded.clear();
            }
            let size = if matches!(tool, Tool::Pen | Tool::Rub | Tool::Shade) { wide } else { 0 };
            for c in both(&[cell], b.mirror) {
                // (On the other side it lies the other way round.)
                let c = if c == cell { (c.0 - size / 2, c.1 - size / 2) } else { (c.0 - (size - size / 2), c.1 - size / 2) };
                p.rect_stroke(place(c, (size + 1, size + 1)), 0.0, Stroke::new(1.5, Color32::WHITE), egui::StrokeKind::Inside);
            }
            s.frames[b.frame] = text(&g);
        });
        if s != was {
            self.put(Shelf::Sprites, &name, &s);
        }
        if std::mem::take(&mut self.sprite.puppet) {
            self.puppet(&name, &s);
        }
    }

    /// The box in which a sprite is drawn after a model. Gives the name of that model and the
    /// sprite once that is wanted, and whether it takes the place of the one that is open.
    fn drawn_after(ctx: &egui::Context, b: &mut Bench, project: &oz_lathe::project::Project) -> Option<(String, Sprite, bool)> {
        let (mut name, mut how) = b.after.clone()?;
        let (mut open, mut done) = (true, None);
        egui::Window::new("A SPRITE FROM A MODEL").open(&mut open).collapsible(false).resizable(false).default_pos(ctx.content_rect().center() - vec2(240.0, 220.0)).show(ctx, |ui| {
            ui.set_width(470.0);
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("after").selected_text(&name).width(130.0).show_ui(ui, |ui| project.models.keys().for_each(|m| { ui.selectable_value(&mut name, m.clone(), m); }));
                egui::ComboBox::from_id_salt("from").selected_text(how.from.word()).width(120.0).show_ui(ui, |ui| Seen::ALL.iter().for_each(|f| { ui.selectable_value(&mut how.from, *f, f.word()); }));
                ui.label("HIGH");
                ui.add(egui::DragValue::new(&mut how.tall).range(8..=64)).on_hover_text("In pixels");
            });
            ui.horizontal(|ui| {
                ui.label("LINE");
                theme::tick(ui, &mut how.line);
                ui.label("SHADES");
                ui.add(egui::DragValue::new(&mut how.steps).range(1..=6)).on_hover_text("In so many steps from dark to light");
                ui.label("PICTURES A SECOND");
                ui.add(egui::DragValue::new(&mut how.fps).range(2.0..=20.0).speed(0.1));
            });
            // It is only drawn anew when something about it is another.
            let mark = crate::shapes::mark(&(&name, how, project.models.get(&name)));
            let id = egui::Id::new("drawn after");
            let old: Option<(u64, std::sync::Arc<Sprite>)> = ui.data(|d| d.get_temp(id));
            let pressed = ui.input(|i| i.pointer.any_down());
            let made = match old {
                Some((m, s)) if m == mark || pressed => Some(s),
                _ => project.models.get(&name).map(|m| {
                    let s = std::sync::Arc::new(snap::sprite(m, how));
                    ui.data_mut(|d| d.insert_temp(id, (mark, s.clone())));
                    s
                }),
            };
            let Some(made) = made else { return };
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 230.0), Sense::hover());
            ui.painter().rect_filled(r, 6.0, theme::WELL);
            // Up to three of its movements side by side.
            let shown: Vec<usize> = if made.reels.is_empty() { vec![0] } else { made.reels.iter().take(3).map(|k| made.frame(&k.name, b.clock)).collect() };
            for (i, f) in shown.iter().enumerate() {
                let w = r.width() / shown.len() as f32;
                show(ui.painter(), &made, *f, Rect::from_min_size(r.min + vec2(w * i as f32, 0.0), vec2(w, r.height())).shrink(12.0));
            }
            let (w, h) = made.size();
            ui.label(theme::dim(format!("{w} x {h} PIXELS   {} PICTURES   {} COLORS   {}", made.frames.len(), made.inks.len(), made.reels.iter().map(|r| r.name.as_str()).collect::<Vec<_>>().join(", "))));
            ui.horizontal(|ui| {
                if theme::press(ui, None, "DRAW IT", theme::Press::Hot).on_hover_text("As a new sprite with the name of the model").clicked() {
                    done = Some((name.clone(), (*made).clone(), false));
                }
                if theme::press(ui, None, "OVER THIS ONE", theme::Press::Plain).on_hover_text("In place of what the open sprite is now. Undo brings that back").clicked() {
                    done = Some((name.clone(), (*made).clone(), true));
                }
                ui.label(theme::dim("THEN GO OVER IT BY HAND"));
            });
        });
        b.after = (open && done.is_none()).then_some((name, how));
        done
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filling_stops_at_the_edge() {
        let mut g: Grid = ["....", ".00.", ".00.", "...."].iter().map(|r| r.chars().collect()).collect();
        flood(&mut g, (0, 0), 'a');
        assert_eq!(text(&g), ["aaaa", "a00a", "a00a", "aaaa"]);
        flood(&mut g, (9, 9), 'b');
        assert_eq!(shape(Tool::Box, (1, 1), (0, 0)).len(), 4);
    }

    #[test]
    fn a_part_is_moved_without_what_was_under_it_getting_lost() {
        let g: Grid = ["ab..", "cd..", "..x."].iter().map(|r| r.chars().collect()).collect();
        let mut p = Picked::cut(&g, (1, 1), (0, 0)).unwrap();
        p.at = (1, 1);
        assert_eq!(text(&p.laid()), ["....", ".ab.", ".cd."]);
        p.at = (-1, 0);
        assert_eq!(text(&p.laid()), ["b...", "d...", "..x."], "what it covered is there again");
        assert!(Picked::cut(&g, (9, 9), (12, 12)).is_none());
    }

    #[test]
    fn a_line_goes_around_and_a_shade_is_darker() {
        let g: Grid = ["...", ".a.", "..."].iter().map(|r| r.chars().collect()).collect();
        assert_eq!(text(&outlined(&g, '0')), [".0.", "0a0", ".0."]);
        let mut inks = vec![glam::Vec3::new(0.8, 0.2, 0.2)];
        let dark = shade(&mut inks, 0, false);
        assert_eq!((dark, inks.len()), (1, 2), "it was mixed");
        assert!(inks[1].element_sum() < inks[0].element_sum());
        assert_eq!(shade(&mut inks, 0, false), 1, "and is used again");
        assert_eq!(shade(&mut inks, 1, true), 0);
    }
}
