//! Where sprites are drawn: pixels, pictures one after another, and the movements they make.

use super::{Desk, theme};
use bevy_egui::egui::{self, Color32, Key as K, Modifiers as M, PointerButton as B, Rect, Sense, Stroke, pos2, vec2};
use oz_lathe::{assets::{INKS, Reel, Sprite}, doc::Shelf};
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
    let from = at.center() - vec2(w as f32, h as f32) * k * 0.5;
    for y in 0..h {
        for x in 0..w {
            if let Some(i) = s.ink(frame, x, y) {
                painter.rect_filled(Rect::from_min_size(from + vec2(x as f32, y as f32) * k, vec2(k + 0.3, k + 0.3)), 0.0, theme::paint(s.inks.get(i).copied().unwrap_or(glam::Vec3::ONE)));
            }
        }
    }
}

impl Desk {
    pub(super) fn sprite_space(&mut self, ui: &mut egui::Ui) {
        let Some((name, was)) = self.opened(Shelf::Sprites).and_then(|n| Some((n.clone(), self.project.sprites.get(&n)?.clone()))) else {
            egui::CentralPanel::default().show(ui, |ui| super::empty(ui, "NO SPRITE IS OPEN. + NEW MAKES ONE."));
            return;
        };
        let mut s = was.clone();
        let b = &mut self.sprite;
        if b.seen != name {
            *b = Bench { seen: name.clone(), ink: 3, ..Bench::default() };
        }
        b.frame = b.frame.min(s.frames.len().saturating_sub(1));
        b.clock += ui.input(|i| i.stable_dt).min(0.1);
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
                            b.frame = i;
                        }
                    }
                    ui.vertical(|ui| {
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
                for (t, word, k) in [(Tool::Pen, "PEN", K::B), (Tool::Rub, "RUB OUT", K::E), (Tool::Fill, "FILL", K::G), (Tool::Line, "LINE", K::L), (Tool::Box, "BOX", K::U), (Tool::Ball, "BALL", K::O), (Tool::Take, "TAKE COLOR", K::I)] {
                    if theme::tool(ui, b.tool == t, None, word).on_hover_text(k.name()).clicked() || !ui.ctx().text_edit_focused() && ui.input_mut(|i| i.consume_key(M::NONE, k)) {
                        b.tool = t;
                    }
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
                whole(ui, None, "CLEAR", "Rubs out this picture", &|g| g.iter().map(|r| vec!['.'; r.len()]).collect());
            });
        });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::BASE)).show(ui, |ui| {
            let (w, h) = s.size();
            let area = ui.available_rect_before_wrap();
            let k = ((area.width() - 30.0) / w as f32).min((area.height() - 30.0) / h as f32).floor().max(2.0);
            let at = Rect::from_center_size(area.center(), vec2(w as f32, h as f32) * k);
            let r = ui.interact(area, "pixels".into(), Sense::click_and_drag());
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
            let Some(hand) = ui.input(|i| i.pointer.hover_pos()).filter(|_| r.hovered() || r.dragged()) else {
                b.last = None;
                return;
            };
            let cell = (((hand.x - at.left()) / k).floor() as i32, ((hand.y - at.top()) / k).floor() as i32);
            let right = r.dragged_by(B::Secondary) || r.clicked_by(B::Secondary);
            let held = r.dragged_by(B::Primary) || ui.input(|i| i.pointer.primary_pressed()) && r.contains_pointer() || right;
            let ink = if right || b.tool == Tool::Rub { '.' } else { INKS.chars().nth(b.ink).unwrap_or('0') };
            let both = |c: &[(i32, i32)], mirror: bool| -> Vec<(i32, i32)> { c.iter().flat_map(|(x, y)| [Some((*x, *y)), mirror.then_some((w as i32 - 1 - x, *y))]).flatten().collect() };
            let mut g = grid(&s, b.frame);
            let shaped = matches!(b.tool, Tool::Line | Tool::Box | Tool::Ball) && !right;
            if shaped {
                if held && b.from.is_none() {
                    b.from = Some(cell);
                }
                if let Some(f) = b.from {
                    let cells = both(&shape(b.tool, f, cell), b.mirror);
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
                match b.tool {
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
                        for c in both(&line(b.last.unwrap_or(cell), cell), b.mirror) {
                            dot(&mut g, c.0, c.1, ink);
                        }
                    }
                }
                b.last = Some(cell);
            } else {
                b.last = None;
            }
            for c in both(&[cell], b.mirror) {
                let q = Rect::from_min_size(pos2(at.left() + c.0 as f32 * k, at.top() + c.1 as f32 * k), vec2(k, k));
                p.rect_stroke(q, 0.0, Stroke::new(1.5, Color32::WHITE), egui::StrokeKind::Inside);
            }
            s.frames[b.frame] = text(&g);
        });
        if s != was {
            self.put(Shelf::Sprites, &name, &s);
        }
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
}
