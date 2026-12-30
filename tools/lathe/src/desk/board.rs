//! The board on which the line of a turned or cut out piece is drawn: points to push about, ready
//! lines to begin with, and a free hand.

use super::{icons::Icon, theme};
use bevy_egui::egui::{self, Align2, Color32, Pos2, Rect, Sense, Shape, Stroke, pos2, vec2};
use glam::{Vec2, Vec3};
use oz_engine::net;
use oz_lathe::{assets::{Form, Part}, model::{LATHED, outlines}};
use theme::{HOT, Press};

/// How wide the board is, in points.
const WIDE: f32 = 270.0;
/// The box of the line within it leaves so much room, in points.
const EDGE: f32 = 22.0;
/// Points lie on a grid so fine, unless Ctrl is held.
const GRID: f32 = 0.02;
/// So far off may a line drawn by hand be when it is made simple.
const OFF: f32 = 0.012;
/// So near a point must be to be taken, in points of the screen.
const NEAR: f32 = 9.0;

/// Whether it is open, and what is held on it.
#[derive(Default)]
pub struct Board {
    /// It is open.
    pub open: bool,
    free: bool,
    held: Option<usize>,
    chosen: Option<usize>,
    trace: Vec<Vec2>,
}

fn screen(rect: Rect, p: Vec3) -> Pos2 {
    pos2(rect.center().x + p.x * rect.width(), rect.center().y - p.y * rect.height())
}

/// The side of a line that is nearest to a place: a new point goes behind the one with this number.
fn side(line: &[Vec3], p: Vec2, closed: bool) -> usize {
    let n = line.len();
    let far = |i: usize| {
        let (a, b) = (line[i].truncate(), line[(i + 1) % n].truncate());
        let d = b - a;
        p.distance_squared(a + d * ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0))
    };
    (0..if closed { n } else { n.saturating_sub(1) }).min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap_or(0)
}

impl Board {
    /// The board, floating at `at` over the picture, for this piece.
    pub fn show(&mut self, ctx: &egui::Context, at: Pos2, part: &mut Part) {
        if !self.open {
            return;
        }
        let spun = part.form == Form::Spun;
        if part.line.len() < 3 {
            part.line = part.form.line();
        }
        let mut open = true;
        egui::Window::new(if spun { "THE LATHE" } else { "THE OUTLINE" }).id("board".into()).open(&mut open).collapsible(false).resizable(false).default_pos(at).show(ctx, |ui| {
            ui.set_width(WIDE);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
                if spun {
                    for (name, line) in LATHED {
                        if theme::press(ui, None, &name.to_uppercase(), Press::Plain).clicked() {
                            (part.line, part.curved) = (line.iter().map(|p| Vec3::new(p.0, p.1, 0.0)).collect(), true);
                            self.chosen = None;
                        }
                    }
                } else {
                    for (name, line, curved) in outlines() {
                        if theme::press(ui, None, &name.to_uppercase(), Press::Plain).clicked() {
                            (part.line, part.curved) = (line, curved);
                            self.chosen = None;
                        }
                    }
                }
            });
            let (rect, r) = ui.allocate_exact_size(vec2(WIDE, WIDE), Sense::click_and_drag());
            self.sheet(ui, rect, &r, part, spun);
            ui.horizontal(|ui| {
                if theme::press(ui, Icon::Pen, "FREE HAND", if self.free { Press::On } else { Press::Plain }).on_hover_text(if spun { "Draw the right side in one go, from its foot up" } else { "Draw around it in one go" }).clicked() {
                    self.free = !self.free;
                }
                theme::tick(ui, &mut part.curved);
                ui.label("CURVED");
            });
            ui.label(theme::dim(if self.free { "DRAW WITH THE MOUSE HELD" } else { "DRAG POINTS. DOUBLE CLICK: ONE MORE. RIGHT CLICK: TAKES ONE AWAY" }));
        });
        self.open = open;
    }

    fn sheet(&mut self, ui: &egui::Ui, rect: Rect, r: &egui::Response, part: &mut Part, spun: bool) {
        let p = ui.painter_at(rect);
        let inner = rect.shrink(EDGE);
        p.rect_filled(rect, theme::ROUND, theme::WELL);
        for i in 0..=10 {
            let k = i as f32 / 10.0;
            let ink = Stroke::new(1.0, theme::PLATE.gamma_multiply(if i % 5 == 0 { 1.0 } else { 0.45 }));
            p.vline(inner.left() + k * inner.width(), inner.y_range(), ink);
            p.hline(inner.x_range(), inner.top() + k * inner.height(), ink);
        }
        let closed = !spun;
        let line = if part.curved { net::curve(&part.line, closed, 8) } else { part.line.clone() };
        if spun {
            // The other half, as it comes off the lathe.
            p.vline(inner.center().x, inner.y_range(), Stroke::new(1.5, theme::AXES[1].gamma_multiply(0.6)));
            let other: Vec<Pos2> = line.iter().map(|v| screen(inner, Vec3::new(-v.x, v.y, 0.0))).collect();
            p.add(Shape::line(other, Stroke::new(2.0, HOT.gamma_multiply(0.35))));
        } else {
            let flat: Vec<Vec2> = line.iter().map(|v| v.truncate()).collect();
            let mut mesh = egui::Mesh::default();
            line.iter().for_each(|v| mesh.colored_vertex(screen(inner, *v), HOT.gamma_multiply(0.18)));
            net::ears(&flat).iter().for_each(|t| mesh.add_triangle(t[0] as u32, t[1] as u32, t[2] as u32));
            p.add(mesh);
        }
        let mut drawn: Vec<Pos2> = line.iter().map(|v| screen(inner, *v)).collect();
        if closed && let Some(f) = drawn.first() {
            drawn.push(*f);
        }
        p.add(Shape::line(drawn, Stroke::new(2.0, HOT)));

        let fine = ui.input(|i| i.modifiers.command);
        let own = |q: Pos2| {
            let v = Vec2::new((q.x - inner.center().x) / inner.width(), (inner.center().y - q.y) / inner.height());
            let v = if fine { v } else { (v / GRID).round() * GRID };
            Vec2::new(v.x.clamp(if spun { 0.0 } else { -0.5 }, 0.5), v.y.clamp(-0.5, 0.5))
        };
        let near = |line: &[Vec3], q: Pos2| {
            let far = |i: &usize| screen(inner, line[*i]).distance(q);
            (0..line.len()).filter(|i| far(i) < NEAR).min_by(|a, b| far(a).total_cmp(&far(b)))
        };
        let hand = r.interact_pointer_pos().or(r.hover_pos());
        if self.free {
            if r.drag_started() {
                self.trace.clear();
            }
            if let (true, Some(q)) = (r.dragged(), hand) {
                self.trace.push(own(q));
            }
            p.add(Shape::line(self.trace.iter().map(|v| screen(inner, v.extend(0.0))).collect(), Stroke::new(2.5, Color32::WHITE)));
            if r.drag_stopped() {
                let mut line = net::simple(&std::mem::take(&mut self.trace).iter().map(|v| v.extend(0.0)).collect::<Vec<_>>(), OFF);
                if spun && line.first().zip(line.last()).is_some_and(|(a, b)| a.y > b.y) {
                    line.reverse();
                }
                // (Drawn the other way round it would be inside out.)
                if closed && net::area(&line.iter().map(|v| v.truncate()).collect::<Vec<_>>()) < 0.0 {
                    line.reverse();
                }
                if line.len() > 2 {
                    (part.line, part.curved, self.free, self.chosen) = (line, true, false, None);
                }
            }
            return;
        }
        if r.drag_started() {
            self.held = ui.input(|i| i.pointer.press_origin()).and_then(|q| near(&part.line, q));
            self.chosen = self.held;
        }
        if let (true, Some(i), Some(q)) = (r.dragged(), self.held, hand) && i < part.line.len() {
            part.line[i] = own(q).extend(0.0);
        }
        if r.drag_stopped() {
            self.held = None;
        }
        if let Some(q) = hand {
            if r.double_clicked() && near(&part.line, q).is_none() {
                let i = side(&part.line, own(q), closed) + 1;
                part.line.insert(i, own(q).extend(0.0));
                self.chosen = Some(i);
            } else if r.clicked() {
                self.chosen = near(&part.line, q);
            }
            if r.secondary_clicked() && part.line.len() > 3 && let Some(i) = near(&part.line, q) {
                part.line.remove(i);
                self.chosen = None;
            }
        }
        let over = r.hover_pos().and_then(|q| near(&part.line, q));
        for (i, v) in part.line.iter().enumerate() {
            let on = self.chosen == Some(i) || over == Some(i);
            p.circle(screen(inner, *v), if on { 6.0 } else { 4.5 }, if on { Color32::WHITE } else { HOT }, Stroke::new(1.5, theme::BASE));
        }
        if let Some(v) = self.chosen.and_then(|i| part.line.get(i)) {
            let at = Align2::LEFT_BOTTOM.align_size_within_rect(vec2(80.0, 14.0), rect.shrink(4.0)).min;
            p.text(at, Align2::LEFT_TOP, format!("{:.2}  {:.2}", v.x, v.y), theme::code(11.0), theme::SOFT);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_point_goes_where_the_line_is_nearest() {
        let square = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|p: (f32, f32)| Vec3::new(p.0, p.1, 0.0));
        assert_eq!(side(&square, Vec2::new(0.0, 0.45), true), 2);
        assert_eq!(side(&square, Vec2::new(-0.45, 0.0), true), 3, "between the last and the first");
        assert_ne!(side(&square, Vec2::new(-0.45, 0.0), false), 3, "an open line has no such side");
    }
}
