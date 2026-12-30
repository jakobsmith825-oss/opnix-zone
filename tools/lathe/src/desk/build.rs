//! The view in which models are built: pieces are dropped onto one another and slide over each
//! other's surfaces, tubes are drawn and paint is put on by hand, and limbs are pulled into place.

use super::parts::{self, Slide, Tip};
use super::{Desk, Hear, gizmo::{self, Lens, Pull, Tool, edges, hits, meets}, icons::Icon, model::{ASIDE, Bench, Carry, Hand, MIDDLE, Mark, START, round}, theme};
use bevy_egui::egui::{self, Align2, Color32, Key as K, Modifiers as M, PointerButton as B, Pos2, Sense, Stroke, StrokeKind, vec2};
use glam::{Quat, Vec3};
use oz_engine::net;
use oz_lathe::{
    assets::{Form, Model, Part},
    doc::Shelf,
    kit::{self, STUFFS},
    model,
    moves::{Role, role},
    scene::{Spot, degrees, spin},
};
use std::{f32::consts::{FRAC_PI_2, PI}, sync::Arc};
use theme::{HOT, Press};
use bevy::prelude::Transform;

/// What is under the hand.
pub(super) struct Touch {
    pub far: f32,
    /// In the world.
    pub at: Vec3,
    pub normal: Vec3,
    pub part: usize,
    pub limb: String,
}

/// Pieces that are dragged: how they were, where they were taken, and which way what they lay on
/// faced there.
pub(super) struct Glide {
    was: Vec<(usize, Part)>,
    at: Vec3,
    normal: Option<Vec3>,
    /// The last place it was at, for when the hand leaves the surface.
    last: Vec3,
    turn: Quat,
}

/// How much of the view what one looks at fills.
pub(super) const CLOSE: f32 = 0.8;
/// A color for what belongs to limbs.
const BONE: Color32 = Color32::from_rgb(120, 170, 255);
/// So near the hand must come to a point, in points of the screen.
const NEAR: f32 = 9.0;
/// One push with an arrow key, in metres, and with Shift.
const NUDGE: f32 = 0.01;
const SHOVE: f32 = 0.1;
/// Marks of the brush are so far apart, as a share of its width.
const APART: f32 = 0.35;
/// A tube that is drawn lies in what it is drawn on up to this share of its thickness.
const SUNK: f32 = 0.35;

/// A line from `from` that goes by `turn`: what is made to stand on +y stands on this face.
fn on_face(normal: Vec3) -> Quat {
    let z = (Vec3::Y - normal * normal.y).try_normalize().unwrap_or(Vec3::Z * if normal.y > 0.0 { 1.0 } else { -1.0 });
    // (Its +y is away from the face; its +z, the upper side of what hangs on a wall, is up.)
    Quat::from_mat3(&glam::Mat3::from_cols(normal.cross(z), normal, z)).normalize()
}

/// Whether a limb has an end to pull it by. Wheels turn, and have none.
fn ends(m: &Model, limb: &str) -> bool {
    !m.limbs.iter().any(|k| k.from == limb) && !matches!(role(limb), Some(Role::Wheel | Role::Rotor))
}

/// Moves a piece, and what it goes around with it.
fn shift(p: &mut Part, by: Vec3, all: bool) {
    p.at += by;
    if all {
        p.hub += by;
    }
}

impl Desk {
    /// Keeps the pieces to point at and to count as the model is now.
    fn model_known(&mut self, m: &Model) {
        if self.model.slide.is_none() && self.model.solid.0.as_ref() != Some(m) {
            self.model.solid = (Some(m.clone()), Arc::new(crate::shapes::solids(m)));
        }
    }

    /// What is under the hand, or the nearest hole it points into.
    pub(super) fn touch(&mut self, m: &Model, ray: (Vec3, Vec3), but: &[usize], holes: bool) -> Option<Touch> {
        self.model_known(m);
        let all = self.model.solid.1.clone();
        let pose = self.pose_now(m);
        let spot = |limb: &str| { let (_, turn, at) = pose.iter().find(|p| p.0 == limb).cloned().unwrap_or_default(); Spot { at, turn, size: Vec3::ONE } };
        let own = |limb: &str| { let s = spot(limb); (s, (s.inward(ray.0), s.turn.inverse() * ray.1)) };
        let mut best: Option<Touch> = None;
        for s in all.iter().filter(|s| !s.hole && !but.contains(&s.index)) {
            let (at, (from, way)) = own(&s.limb);
            if hits((from, way), &Spot { at: Vec3::ZERO, turn: Quat::IDENTITY, size: Vec3::ONE }, s.low, s.high).is_none_or(|t| best.as_ref().is_some_and(|b| t > b.far)) {
                continue;
            }
            if let Some((far, n)) = s.net.hit(from, way) && best.as_ref().is_none_or(|b| far < b.far) {
                best = Some(Touch { far, at: at.point(from + way * far), normal: at.turn * n, part: s.index, limb: s.limb.clone() });
            }
        }
        if holes && let Some(b) = &mut best {
            // (Just in front of what is seen is the inside of the hole it is the wall of.)
            let own = |s: &crate::shapes::Solid| spot(&s.limb).inward(b.at + b.normal * 0.004);
            if let Some(s) = all.iter().find(|s| s.hole && s.limb == b.limb && !but.contains(&s.index) && { let p = own(s); p.cmpge(s.low).all() && p.cmple(s.high).all() && s.net.holds(p) }) {
                b.part = s.index;
            }
        }
        best
    }

    fn model_tools(&mut self, ui: &mut egui::Ui, m: &mut Model) {
        egui::Panel::top("tools").frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(6, 3))).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(3.0, 4.0);
                for (hand, icon, word, about) in [(Hand::Shape, Icon::Pick, "Shape", "Choose pieces, move and shape them (V)"), (Hand::Draw, Icon::Pen, "Draw", "Draw tubes on the model or in the air: tails, cables, hair, branches (P)"), (Hand::Paint, Icon::Brush, "Paint", "Paint on it (B)")] {
                    if theme::tool(ui, self.model.hand == hand, icon, word).tip(about).clicked() {
                        self.model.hand = hand;
                    }
                }
                parts::rule(ui);
                if self.model.hand == Hand::Shape {
                    for (tool, icon, about) in [(Tool::Move, Icon::Move, "Move (W)"), (Tool::Turn, Icon::Turn, "Turn (E)"), (Tool::Size, Icon::Size, "Size (R)")] {
                        if theme::tool(ui, self.gizmo.tool == tool, icon, "").tip(about).clicked() {
                            self.gizmo.tool = tool;
                        }
                    }
                    if theme::tool(ui, self.gizmo.snap, None, "Steps").tip("The handles go in even steps (or hold Ctrl)").clicked() {
                        self.gizmo.snap = !self.gizmo.snap;
                    }
                    if !m.flat && theme::tool(ui, self.model.lean, None, "Lean").tip("What is put on something lies flat on it").clicked() {
                        self.model.lean = !self.model.lean;
                    }
                    parts::rule(ui);
                }
                if theme::tool(ui, m.flat, Icon::Shelf(Shelf::Sprites), "Paper").tip("A 2D puppet: worked on from the side, flat pieces one in front of another. It walks, fights and turns around like any other model").clicked() {
                    m.flat = !m.flat;
                    let o = self.model.orbit.get_or_insert(START);
                    if m.flat { o.look(ASIDE, 0.0, true) } else { o.look(START.yaw, START.pitch, false) }
                }
                if m.flat {
                    for (nearer, icon, about) in [(true, Icon::Up, "One layer nearer ( ] )"), (false, Icon::Down, "One layer farther away ( [ )")] {
                        if ui.add_enabled_ui(!self.model.parts.is_empty(), |ui| theme::tool(ui, false, icon, "")).inner.tip(about).clicked() {
                            self.layer(m, nearer);
                        }
                    }
                }
                if theme::tool(ui, self.model.both, Icon::Both, "Both").tip("What is put on, drawn or painted is there on the other side too (M)").clicked() {
                    self.model.both = !self.model.both;
                }
                parts::rule(ui);
                const VIEWS: [(&str, f32, f32, bool); 4] = [("Free", START.yaw, START.pitch, false), ("Front", PI, 0.0, true), ("Side", FRAC_PI_2, 0.0, true), ("Top", PI, -FRAC_PI_2, true)];
                let o = self.model.orbit.get_or_insert(START);
                let on = VIEWS.iter().position(|v| o.flat == v.3 && (!v.3 || (o.yaw - v.1).abs() < 0.01 && (o.pitch - v.2).abs() < 0.01)).unwrap_or(usize::MAX);
                if let Some(v) = parts::segments(ui, on, &VIEWS.map(|v| v.0)).map(|i| VIEWS[i]) {
                    o.look(v.1, v.2, v.3);
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(3.0, 4.0);
                let slide = |ui: &mut egui::Ui, word: &str, v: &mut f32, range: std::ops::RangeInclusive<f32>, about: &str| {
                    ui.label(theme::dim(word));
                    ui.add(Slide::new(v, range).step_by(0.005).wide(100.0)).tip(about);
                };
                match self.model.hand {
                    Hand::Shape => {
                        if theme::press(ui, Icon::Plus, "Ready parts", if self.model.kit { Press::On } else { Press::Hot }).tip("Eyes, arms, wheels, windows, swords... to put on (Shift+A)").clicked() {
                            self.model.kit = !self.model.kit;
                        }
                        if !self.project.sprites.is_empty() {
                            theme::menu(ui, Icon::Shelf(Shelf::Sprites), "Sprite", |ui| {
                                ui.label(theme::dim("A sheet cut out along its pixels, to hang on a limb like any piece"));
                                egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| for name in self.project.sprites.keys().cloned().collect::<Vec<_>>() {
                                    if parts::act(ui, &name).clicked() {
                                        self.add_sheet(m, &name);
                                        ui.close();
                                    }
                                });
                            });
                        }
                        for f in Form::ALL.into_iter().filter(|f| *f != Form::Sheet) {
                            let part = self.fresh(f, 1.0);
                            let r = self.model.boxes.form(ui, f, || Model::of(vec![part]));
                            if r.drag_started() {
                                self.model.carry = Some(Carry::Form(f));
                            } else if r.clicked() {
                                self.add_part(m, f);
                            }
                        }
                    }
                    Hand::Draw => {
                        slide(ui, "Thick", &mut self.model.wide, 0.005..=0.4, "How thick, from its middle, in metres ( [ and ] )");
                        slide(ui, "End", &mut self.model.thin, 0.0..=1.5, "How thick its end is against its beginning");
                        parts::color(ui, &mut self.model.ink);
                        if theme::tool(ui, self.model.cuts, None, "Cuts").tip("What is drawn is taken away: grooves, tunnels, mouths").clicked() {
                            self.model.cuts = !self.model.cuts;
                        }
                        ui.label(theme::dim("Draw on the model or in the air"));
                    }
                    Hand::Paint => {
                        slide(ui, "Wide", &mut self.model.wide, 0.005..=0.4, "How wide the brush is, from its middle, in metres ( [ and ] )");
                        slide(ui, "Soft", &mut self.model.soft, 0.0..=1.0, "How soft its edge is");
                        parts::color(ui, &mut self.model.ink);
                        for s in STUFFS.iter().filter(|s| s.glow == 0.0).step_by(2) {
                            let c = oz_lathe::value::color(s.color).unwrap_or(Vec3::ONE);
                            let (rect, r) = ui.allocate_exact_size(vec2(16.0, 20.0), Sense::click());
                            ui.painter().rect_filled(rect.shrink2(vec2(1.0, 2.0)), 3.0, theme::paint(c));
                            if r.tip(s.name).clicked() {
                                self.model.ink = c;
                            }
                        }
                        ui.label(theme::dim("Ctrl fills a piece   Shift takes a color"));
                    }
                }
            });
        });
    }

    pub(super) fn model_view(&mut self, ui: &mut egui::Ui, m: &mut Model) {
        self.model_tools(ui, m);
        let rect = ui.available_rect_before_wrap();
        self.pane = rect;
        let r = ui.interact(rect, "model view".into(), Sense::click_and_drag());
        let painter = ui.painter_at(rect);
        let mut orbit = self.model.orbit.unwrap_or(START);
        std::mem::swap(&mut orbit, &mut self.orbit);
        let (by, wheel, mods) = ui.input(|i| (i.pointer.delta(), i.smooth_scroll_delta.y, i.modifiers));
        let by = glam::Vec2::new(by.x, by.y);
        if r.dragged_by(B::Secondary) || r.dragged_by(B::Middle) || mods.alt && r.dragged_by(B::Primary) {
            if mods.shift { self.orbit.slide(by / rect.height()); } else { self.orbit.spin(by * 0.0055); }
        }
        if r.hovered() && wheel != 0.0 {
            self.orbit.zoom(wheel * 0.0035);
        }
        let lens = self.lens();
        std::mem::swap(&mut orbit, &mut self.orbit);
        self.model.orbit = Some(orbit);
        let upright = orbit.flat && orbit.pitch.abs() < 0.1 && (orbit.yaw - PI).abs() < 0.1;
        gizmo::floor(&painter, &lens, Vec3::ZERO, 3.0, upright);
        // (Boxes that lie over the view have the hand to themselves.)
        let hand = ui.input(|i| i.pointer.interact_pos()).filter(|p| rect.contains(*p) && (r.dragged() || ui.ctx().layer_id_at(*p).is_none_or(|l| l == ui.layer_id())));
        if self.model.carry.is_some() {
            self.put_down(ui, m, &lens, hand);
        } else {
            self.model.ghost = None;
            match self.model.hand {
                Hand::Shape => self.shape(ui, m, &lens, &r, &painter, hand),
                Hand::Draw | Hand::Paint => self.stroke(ui, m, &lens, &r, &painter, hand),
            }
        }
        self.measures(&painter, m);
        self.model_boxes(ui, m);
        if !ui.ctx().text_edit_focused() {
            self.model_keys(ui, m);
        }
    }

    /// How large what is chosen is, in the corner.
    fn measures(&mut self, painter: &egui::Painter, m: &Model) {
        self.model_known(m);
        let some: Vec<Part> = self.model.parts.iter().filter_map(|i| m.parts.get(*i)).map(|p| Part { carve: false, ..p.clone() }).collect();
        let (lo, hi) = if some.is_empty() { m.bounds() } else { Model::of(some).bounds() };
        let v = (hi - lo).max(Vec3::ZERO);
        let many: usize = self.model.solid.1.iter().filter(|s| !s.hole).map(|s| s.net.index.len()).sum();
        let at = painter.clip_rect().right_bottom() - vec2(10.0, 8.0);
        let words = painter.layout_no_wrap(format!("{:.2} x {:.2} x {:.2} m    {many} triangles", v.x, v.y, v.z), theme::code(11.0), theme::SOFT);
        let rect = Align2::RIGHT_BOTTOM.anchor_size(at, words.size());
        painter.rect_filled(rect.expand(4.0), theme::ROUND, theme::BASE.gamma_multiply(0.7));
        painter.galley(rect.min, words, theme::SOFT);
    }

    /// Something from a list hangs at the hand until it is let go over the model.
    fn put_down(&mut self, ui: &egui::Ui, m: &mut Model, lens: &Lens, hand: Option<Pos2>) {
        let (up, away) = ui.input(|i| (i.pointer.primary_released(), i.pointer.secondary_pressed() || i.key_pressed(K::Escape)));
        let Some(carry) = self.model.carry.clone().filter(|_| !away) else {
            (self.model.carry, self.model.ghost) = (None, None);
            return;
        };
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        let Some(p) = hand else {
            self.model.ghost = None;
            return;
        };
        let ray = lens.ray(p);
        let touch = self.touch(m, ray, &[], false).filter(|_| !m.flat);
        let (lo, hi) = m.bounds();
        // (What is put on something is not larger than it.)
        let under = touch.as_ref().map_or(f32::MAX, |t| m.parts[t.part].size.max_element());
        let (mut at, mut normal, limb) = match touch {
            Some(t) => (t.at, t.normal, t.limb),
            None => (meets(ray, Vec3::ZERO, Vec3::Y).filter(|p| p.length() < hi.length() + 2.0).or_else(|| meets(ray, (lo + hi) * 0.5, lens.ahead())).unwrap_or(ray.0 + ray.1 * 3.0), Vec3::Y, String::new()),
        };
        let wide = (hi.x - lo.x).max(0.1);
        // (There is one tail and one jaw: they go to the middle, however far beside it one points.)
        let single = |piece: &kit::Piece| { let l = (piece.make)().limbs; !l.is_empty() && l.iter().all(|l| model::across(&l.name) == l.name) };
        let single = matches!(&carry, Carry::Kit(p) if single(p));
        let mut both = self.model.both && at.x.abs() > wide * MIDDLE && !single;
        if self.model.both && !both {
            (at.x, normal) = (0.0, (normal * Vec3::new(0.0, 1.0, 1.0)).normalize_or(Vec3::Y));
        }
        if m.flat && let Some(on) = meets(ray, Vec3::ZERO, Vec3::X) {
            let (x, two) = self.front(m);
            (at, normal, both) = (on.with_x(x), Vec3::ZERO, two && !single);
        }
        let stance = self.stance(m, &limb);
        let (own_at, own_turn) = (stance.inward(at), stance.turn.inverse());
        let first = m.parts.len();
        let mut next = m.clone();
        match carry {
            Carry::Form(f) => {
                let size = Self::usual(m);
                let mut part = self.fresh(f, size);
                let turn = if m.flat { spin(part.turn) } else if self.model.lean { on_face(normal) } else { Quat::IDENTITY };
                let high = if m.flat { 0.0 } else if self.model.lean { part.size.y } else { (part.size * normal).abs().element_sum() } * 0.5;
                (part.at, part.turn) = (round(own_at + own_turn * normal * high), round(degrees(own_turn * turn)));
                (part.limb, part.mirror) = (limb, both);
                next.parts.push(part);
            }
            Carry::Kit(piece) => {
                let made = (piece.make)();
                let (a, b) = made.bounds();
                // (As large as it was made, unless what it is put on is of quite another size.)
                let fit = ((hi - lo).max_element() / 1.8).clamp(0.2, 4.0);
                let size = if m.parts.is_empty() { 1.0 } else { fit * (1.0f32).min(1.6 / (b - a).max_element().max(0.1)) };
                let size = if piece.leans { size.min(under * 0.9 / (b - a).max_element().max(0.05)) } else { size };
                let turn = if piece.leans { on_face(normal) } else { Quat::IDENTITY };
                kit::place(&mut next, made, own_at, own_turn * turn, size, &limb, both);
            }
        }
        if up {
            *m = next;
            (self.model.carry, self.model.ghost) = (None, None);
            self.model.parts = (first..m.parts.len()).collect();
            self.model.limb = None;
            self.hear.push(Hear::Click(1));
        } else {
            // What would be there: only the new pieces, all as they would stand.
            let new = Model { parts: next.parts[first..].iter().map(|p| Part { limb: String::new(), ..p.clone() }).collect(), ..Model::default() };
            self.model.ghost = Some((new, Transform::from_translation(stance.at).with_rotation(stance.turn)));
        }
    }

    fn bones(&self, m: &Model, lens: &Lens, painter: &egui::Painter) {
        let pose = self.pose_now(m);
        let at = |limb: &str, p: Vec3| pose.iter().find(|q| q.0 == limb).and_then(|q| lens.spot(q.1 * p + q.2));
        for l in &m.limbs {
            let on = self.model.limb.as_ref() == Some(&l.name);
            let Some(p) = at(&l.name, l.joint) else { continue };
            let ink = if on { HOT } else { BONE };
            if let Some(q) = m.limbs.iter().find(|f| f.name == l.from).and_then(|f| at(&f.name, f.joint)) {
                bone(painter, q, p, BONE);
            }
            if ends(m, &l.name) && let Some(q) = m.tip(&l.name).and_then(|t| at(&l.name, t)) {
                bone(painter, p, q, ink);
                if self.model.clip.is_some() {
                    painter.rect(egui::Rect::from_center_size(q, vec2(9.0, 9.0)), 2.0, HOT, Stroke::new(1.0, theme::BASE), StrokeKind::Middle);
                }
            }
            painter.circle(p, 5.0, if on { HOT } else { theme::BASE }, Stroke::new(2.0, ink));
            if on {
                painter.text(p + vec2(10.0, -10.0), Align2::LEFT_BOTTOM, &l.name, theme::heavy(12.0), HOT);
            }
        }
    }

    fn outline(&self, m: &Model, i: usize, lens: &Lens, painter: &egui::Painter, ink: Color32) {
        let p = &m.parts[i];
        let spot = self.stance(m, &p.limb);
        let half = p.size * 0.5;
        for (a, b) in edges(-half, half) {
            let put = |v: Vec3| lens.spot(spot.point(p.at + spin(p.turn) * v));
            if let (Some(a), Some(b)) = (put(a), put(b)) {
                painter.line_segment([a, b], Stroke::new(1.2, ink));
            }
        }
    }

    fn shape(&mut self, ui: &egui::Ui, m: &mut Model, lens: &Lens, r: &egui::Response, painter: &egui::Painter, hand: Option<Pos2>) {
        self.bones(m, lens, painter);
        let (down, pressed, mods, origin) = ui.input(|i| (i.pointer.primary_down(), i.pointer.primary_pressed() && !i.modifiers.alt, i.modifiers, i.pointer.press_origin()));
        let pressed = pressed && r.contains_pointer() && hand.is_some();
        let step = std::mem::replace(&mut self.gizmo.step, 0.05);
        let mut over = self.tube_points(m, lens, painter, hand, down, pressed);
        if !over {
            over = if self.model.limb.as_ref().is_some_and(|l| m.limbs.iter().any(|o| o.name == *l)) { self.limb_handle(m, lens, painter, hand, down, pressed, mods.command) } else { self.part_handle(m, lens, painter, hand, down, pressed, mods.command) };
        }
        self.gizmo.step = step;
        let busy = self.gizmo.held() || self.model.point.is_some();
        // What one would take, before one does.
        let free = !busy && !over && self.model.slide.is_none() && self.model.frame.is_none();
        let joint = |s: &Self, m: &Model, p: Pos2| m.limbs.iter().find(|l| lens.spot(s.stance(m, &l.name).point(l.joint)).is_some_and(|s| s.distance(p) < NEAR)).map(|l| l.name.clone());
        let tip = |s: &Self, m: &Model, p: Pos2| s.model.clip.is_some().then(|| m.limbs.iter().find(|l| ends(m, &l.name) && m.tip(&l.name).and_then(|t| lens.spot(s.stance(m, &l.name).point(t))).is_some_and(|q| q.distance(p) < NEAR + 2.0))).flatten().map(|l| l.name.clone());
        if free && !down && let Some(p) = hand && joint(self, m, p).is_none() && let Some(t) = self.touch(m, lens.ray(p), &[], true) && !self.model.parts.contains(&t.part) {
            self.outline(m, t.part, lens, painter, Color32::WHITE.gamma_multiply(0.35));
        }
        if free && r.drag_started_by(B::Primary) && !mods.alt && let Some(o) = origin {
            let ray = lens.ray(o);
            let posing = self.model.clip.is_some();
            let touch = self.touch(m, ray, &[], true);
            if let Some(l) = posing.then(|| tip(self, m, o)).flatten() {
                // (By its hand or its foot.)
                let at = m.tip(&l).map(|t| self.stance(m, &l).point(t)).unwrap_or_default();
                self.grab(m, &l, at);
            } else if let Some(t) = touch {
                if posing {
                    self.grab(m, &t.limb, t.at);
                } else {
                    if !self.model.parts.contains(&t.part) {
                        self.choose_part(m, t.part, mods.shift, mods.command);
                    }
                    let mine = self.model.parts.clone();
                    let on = self.touch(m, ray, &mine, false);
                    let (at, normal) = on.map_or((t.at, None), |o| (o.at, Some(o.normal)));
                    self.model.slide = Some(Glide { was: mine.iter().map(|i| (*i, m.parts[*i].clone())).collect(), at, normal, last: at, turn: Quat::IDENTITY });
                }
            } else {
                self.model.frame = Some(o);
            }
        }
        if r.dragged_by(B::Primary) && let Some(p) = hand {
            if self.model.times.pulled.is_some() {
                self.pull_limb(m, lens, p);
            } else if self.model.slide.is_some() {
                self.slide_on(m, lens, p, mods.shift);
            }
        }
        if let (Some(a), Some(b)) = (self.model.frame, hand) {
            let frame = egui::Rect::from_two_pos(a, b);
            painter.rect(frame, 0.0, HOT.gamma_multiply(0.12), Stroke::new(1.0, HOT), StrokeKind::Middle);
            if !down {
                let inside = |p: &Part| lens.spot(self.stance(m, &p.limb).point(p.at)).is_some_and(|s| frame.contains(s));
                let found: Vec<usize> = (0..m.parts.len()).filter(|i| inside(&m.parts[*i])).collect();
                if !mods.shift {
                    self.model.parts.clear();
                }
                self.model.limb = None;
                self.model.parts.retain(|i| !found.contains(i));
                self.model.parts.extend(found);
            }
        }
        if !down {
            (self.model.frame, self.model.slide, self.model.times.pulled) = (None, None, None);
        }
        if let (true, false, Some(p)) = (r.clicked() || r.secondary_clicked() || r.double_clicked(), over, hand) {
            // A joint first, then the nearest piece.
            let limb = joint(self, m, p).or_else(|| tip(self, m, p));
            let touch = self.touch(m, lens.ray(p), &[], true);
            if limb.is_some() {
                self.model.parts.clear();
                self.model.limb = limb;
            } else if let Some(t) = touch {
                if r.secondary_clicked() {
                    if !self.model.parts.contains(&t.part) {
                        self.choose_part(m, t.part, false, false);
                    }
                } else if self.model.clip.is_some() && !mods.command {
                    self.model.parts.clear();
                    self.model.limb = Some(t.limb).filter(|l| !l.is_empty());
                } else {
                    self.choose_part(m, t.part, mods.shift, r.double_clicked() || mods.command);
                }
            } else if !mods.shift && !r.secondary_clicked() {
                self.model.parts.clear();
                self.model.limb = None;
            }
            self.hear.push(Hear::Click(0));
        }
        if !self.model.parts.is_empty() {
            r.context_menu(|ui| self.part_menu(ui, m));
        }
    }

    /// The chosen pieces follow the hand over whatever is under it.
    fn slide_on(&mut self, m: &mut Model, lens: &Lens, p: Pos2, plain: bool) {
        let mine = self.model.parts.clone();
        let ray = lens.ray(p);
        let hit = if plain { None } else { self.touch(m, ray, &mine, false) };
        let lean = self.model.lean;
        let Some(s) = &mut self.model.slide else { return };
        let to = match (&hit, s.normal) {
            (Some(t), Some(n)) => {
                if lean {
                    s.turn = Quat::from_rotation_arc(n, t.normal);
                }
                t.at
            }
            // It was in the air, and now lies on something.
            (Some(t), None) => {
                let (lo, hi) = Model::of(s.was.iter().map(|w| Part { carve: false, mirror: false, ..w.1.clone() }).collect()).bounds();
                let mid = (lo + hi) * 0.5;
                t.at + t.normal * (((hi - lo) * 0.5 * t.normal).abs().element_sum() * 0.9) - (mid - s.at)
            }
            _ => meets(ray, s.last, lens.ahead()).unwrap_or(s.last),
        };
        if hit.is_some() {
            s.last = to;
        }
        let (was, at, turn) = (s.was.clone(), s.at, s.turn);
        let all = was.len() > 1;
        for (i, w) in was {
            let spot = self.stance(m, &w.limb);
            let own = spot.turn.inverse() * turn * spot.turn;
            let part = &mut m.parts[i];
            *part = w.clone();
            let new = |v: Vec3| round(spot.inward(to + turn * (spot.point(v) - at)));
            part.at = new(w.at);
            part.turn = round(degrees(own * spin(w.turn)));
            if all || w.many > 1 && w.swing == Vec3::ZERO {
                (part.hub, part.step) = (new(w.hub), round(own * w.step));
            }
            // (Near the middle it stays exactly there.)
            if !all && self.model.both && !w.mirror && w.at.x == 0.0 && part.at.x.abs() < 0.03 {
                part.at.x = 0.0;
            }
        }
    }

    /// Arrows, rings and knobs of the chosen pieces.
    #[allow(clippy::too_many_arguments)]
    fn part_handle(&mut self, m: &mut Model, lens: &Lens, painter: &egui::Painter, hand: Option<Pos2>, down: bool, pressed: bool, fine: bool) -> bool {
        let Some(i) = self.model.parts.last().copied().filter(|i| *i < m.parts.len()) else { return false };
        let many = self.model.parts.len() > 1;
        for k in self.model.parts.iter().filter(|k| **k < m.parts.len()).take(60) {
            self.outline(m, *k, lens, painter, HOT.gamma_multiply(if *k == i { 0.85 } else { 0.4 }));
        }
        if self.model.slide.is_some() {
            return false;
        }
        let p = &m.parts[i];
        let spot = self.stance(m, &p.limb);
        let was = self.gizmo.held();
        let mid = if many {
            let some = Model::of(self.model.parts.iter().map(|k| Part { mirror: false, carve: false, ..m.parts[*k].clone() }).collect());
            let (lo, hi) = some.bounds();
            (lo + hi) * 0.5
        } else {
            p.at
        };
        let start = self.model.held.as_ref().filter(|_| was).map(|h| spin(h.0.parts[i].turn));
        let turn = if many { Quat::IDENTITY } else { start.unwrap_or(spin(p.turn)) };
        let (pull, over) = self.gizmo.show(painter, lens, spot.point(mid), spot.turn * turn, hand, down, pressed, fine);
        if self.gizmo.held() && !was {
            self.model.held = Some((m.clone(), mid, Vec::new()));
        }
        let (Some(pull), Some((h, mid, _))) = (pull, &self.model.held) else { return over };
        for k in self.model.parts.iter().copied().filter(|k| *k < h.parts.len()) {
            let (w, part, spot) = (&h.parts[k], &mut m.parts[k], self.stance(h, &h.parts[k].limb));
            *part = w.clone();
            match pull {
                Pull::By(by) => shift(part, round(spot.turn.inverse() * by), many || w.many > 1 && w.swing == Vec3::ZERO),
                Pull::Around(axis, angle) => {
                    let q = Quat::from_axis_angle(spot.turn.inverse() * axis, angle.to_radians());
                    part.turn = round(degrees(q * spin(w.turn)));
                    if many {
                        (part.at, part.hub, part.step) = (round(*mid + q * (w.at - mid)), round(*mid + q * (w.hub - mid)), round(q * w.step));
                    }
                }
                Pull::Times(k) if many => {
                    let k = k.to_array().into_iter().find(|k| *k != 1.0).unwrap_or(1.0);
                    (part.at, part.hub, part.step) = (round(*mid + (w.at - mid) * k), round(*mid + (w.hub - mid) * k), round(w.step * k));
                    (part.size, part.thick) = (round(w.size * k).max(Vec3::splat(0.005)), w.thick * k);
                }
                Pull::Times(k) => {
                    part.size = round(w.size * k).max(Vec3::splat(0.005));
                    if k.x == k.y && k.y == k.z {
                        part.thick = w.thick * k.x;
                    }
                }
            }
        }
        over
    }

    /// The places a tube goes through, to be pushed about.
    fn tube_points(&mut self, m: &mut Model, lens: &Lens, painter: &egui::Painter, hand: Option<Pos2>, down: bool, pressed: bool) -> bool {
        if !down {
            self.model.point = None;
        }
        let [i] = self.model.parts[..] else { return false };
        let Some(p) = m.parts.get_mut(i).filter(|p| p.form == Form::Tube) else { return false };
        if p.line.len() < 2 {
            p.line = Form::Tube.line();
        }
        let p = &m.parts[i];
        let spot = self.stance(m, &p.limb);
        let world = |v: Vec3| spot.point(p.at + spin(p.turn) * (v * p.size));
        let dots: Vec<Option<Pos2>> = p.line.iter().map(|v| lens.spot(world(*v))).collect();
        let over = hand.and_then(|h| dots.iter().position(|d| d.is_some_and(|d| d.distance(h) < NEAR)));
        if pressed && over.is_some() {
            self.model.point = over;
        }
        if let (Some(k), Some(h)) = (self.model.point.filter(|k| *k < p.line.len()), hand)
            && let Some(to) = meets(lens.ray(h), world(p.line[k]), lens.ahead())
        {
            let part = &mut m.parts[i];
            part.line[k] = (spin(part.turn).inverse() * (spot.inward(to) - part.at)) / part.size.max(Vec3::splat(1e-3));
            part.fit();
        }
        for (k, d) in dots.iter().enumerate() {
            if let Some(d) = d {
                let on = self.model.point == Some(k) || over == Some(k);
                painter.circle(*d, if on { 6.5 } else { 5.0 }, if on { Color32::WHITE } else { HOT }, Stroke::new(1.5, theme::BASE));
            }
        }
        over.is_some() || self.model.point.is_some()
    }

    /// The handle of a joint: moved while the model stands, turned in a movement.
    #[allow(clippy::too_many_arguments)]
    fn limb_handle(&mut self, m: &mut Model, lens: &Lens, painter: &egui::Painter, hand: Option<Pos2>, down: bool, pressed: bool, fine: bool) -> bool {
        let Some(i) = self.model.limb.as_ref().and_then(|l| m.limbs.iter().position(|o| o.name == *l)) else { return false };
        let limb = m.limbs[i].name.clone();
        let spot = self.stance(m, &limb);
        let was = self.gizmo.held();
        let posing = self.model.clip.is_some();
        // (In a movement one pulls at the limb itself; the rings are for turning it exactly.)
        if posing && self.gizmo.tool != Tool::Turn {
            return false;
        }
        let tool = std::mem::replace(&mut self.gizmo.tool, if posing { Tool::Turn } else { Tool::Move });
        let (pull, over) = self.gizmo.show(painter, lens, spot.point(m.limbs[i].joint), spot.turn, hand, down, pressed, fine);
        self.gizmo.tool = tool;
        let (turn, off) = self.key_now(m, &limb);
        if self.gizmo.held() && !was {
            self.model.held = Some((m.clone(), if posing { turn } else { m.limbs[i].joint }, vec![(limb.clone(), Quat::IDENTITY, off)]));
        }
        let (Some(pull), Some((_, a, b))) = (pull, self.model.held.clone()) else { return over };
        let b = b.first().map_or(Vec3::ZERO, |b| b.2);
        let on = self.stance(m, &m.limbs[i].from.clone()).turn;
        match (pull, posing) {
            (Pull::By(by), false) => {
                m.limbs[i].joint = round(a + by);
                self.pair_joint(m, i);
            }
            (Pull::By(by), true) => self.set_key(m, &limb, a, round(b + on.inverse() * by)),
            (Pull::Around(axis, angle), true) => {
                let q = Quat::from_axis_angle(on.inverse() * axis, angle.to_radians());
                self.set_key(m, &limb, round(degrees(q * spin(a))), b);
            }
            _ => {}
        }
        over
    }

    /// Takes hold of a limb at a place in the world.
    fn grab(&mut self, m: &Model, limb: &str, at: Vec3) {
        self.model.running = false;
        self.model.parts.clear();
        self.model.limb = Some(limb.to_string()).filter(|l| !l.is_empty());
        let own = self.stance(m, limb).inward(at);
        self.model.times.pulled = Some((limb.to_string(), own, at));
        self.model.held = Some((m.clone(), Vec3::ZERO, self.pose_now(m)));
    }
    /// The limb follows the hand, and what it hangs from bends with it. The body is moved as a
    /// whole, and its feet stay where they are.
    fn pull_limb(&mut self, m: &mut Model, lens: &Lens, p: Pos2) {
        let (Some((limb, own, start)), Some((was, _, pose))) = (self.model.times.pulled.clone(), self.model.held.clone()) else { return };
        let Some(to) = meets(lens.ray(p), start, lens.ahead()) else { return };
        *m = was.clone();
        let mut pose = pose;
        if limb.is_empty() || !m.limbs.iter().any(|l| l.name == limb) {
            let (turn, off) = self.key_now(m, "");
            let feet: Vec<(String, Vec3)> = m.limbs.iter().filter(|l| self.model.times.feet && matches!(role(&l.name), Some(Role::Shin | Role::Leg)) && !m.limbs.iter().any(|k| k.from == l.name)).filter_map(|l| { let t = m.tip(&l.name)?; let s = pose.iter().find(|p| p.0 == l.name)?; Some((l.name.clone(), s.1 * t + s.2)) }).collect();
            self.set_key(m, "", turn, round(off + to - start));
            let mut pose = self.pose_now(m);
            for (foot, at) in feet {
                for l in m.reach(&mut pose, &foot, at) {
                    let (turn, off) = (m.own_turn(&pose, &l), self.key_now(m, &l).1);
                    self.set_key(m, &l, round(turn), off);
                }
            }
            return;
        }
        for l in m.pull(&mut pose, &limb, own, to) {
            let (turn, off) = (m.own_turn(&pose, &l), self.key_now(m, &l).1);
            self.set_key(m, &l, round(turn), off);
        }
    }

    /// The pen and the brush.
    fn stroke(&mut self, ui: &egui::Ui, m: &mut Model, lens: &Lens, r: &egui::Response, painter: &egui::Painter, hand: Option<Pos2>) {
        let paints = self.model.hand == Hand::Paint;
        let (down, pressed, mods) = ui.input(|i| (i.pointer.primary_down(), i.pointer.primary_pressed(), i.modifiers));
        let wide = self.model.wide;
        let ink = theme::paint(self.model.ink);
        let begun = !self.model.trace.is_empty();
        if let Some(p) = hand.filter(|_| !mods.alt) {
            let ray = lens.ray(p);
            let touch = self.touch(m, ray, &[], false);
            if let (Some(t), true) = (&touch, paints && pressed && (mods.command || mods.shift)) {
                if mods.shift {
                    let own = self.stance(m, &t.limb).inward(t.at);
                    self.model.ink = m.paint.iter().rev().find(|s| s.limb == t.limb && s.on(own) > 0.5).map_or(m.parts[t.part].color, |s| s.color);
                } else {
                    (m.parts[t.part].color, m.parts[t.part].fade) = (self.model.ink, None);
                }
                self.hear.push(Hear::Click(1));
                return;
            }
            let start = pressed && r.contains_pointer();
            // Beside the model a tube goes on in the air, as far away as it was.
            let place = match &touch {
                Some(t) => Some((t.limb.clone(), if paints { t.at } else { t.at + t.normal * wide * (1.0 - SUNK * 2.0) })),
                None if !paints => {
                    let (lo, hi) = m.bounds();
                    let last = self.model.trace.last().map_or((lo + hi) * 0.5, |t| t.at);
                    meets(ray, last, lens.ahead()).map(|at| (self.model.trace.first().map(|t| t.limb.clone()).unwrap_or_default(), at))
                }
                None => None,
            };
            if let Some((limb, at)) = place {
                // The ring of the brush lies on what is under it.
                painter.circle_stroke(p, (wide / lens.grain(at)).max(2.0), Stroke::new(1.5, Color32::WHITE));
                painter.circle_stroke(p, (wide / lens.grain(at)).max(2.0) + 1.5, Stroke::new(1.0, Color32::BLACK));
                if (start || down && begun) && self.model.trace.last().is_none_or(|l| l.at.distance(at) > (wide * APART).max(lens.grain(at) * 3.0)) {
                    // (All of a tube hangs on the limb it began on.)
                    let limb = if paints { limb } else { self.model.trace.first().map_or(limb, |t| t.limb.clone()) };
                    let own = self.stance(m, &limb).inward(at);
                    self.model.trace.push(Mark { limb, own, at });
                }
            }
        }
        for (i, t) in self.model.trace.iter().enumerate() {
            if let Some(p) = lens.spot(t.at) {
                let thin = if paints { 1.0 } else { 1.0 + (self.model.thin - 1.0) * i as f32 / self.model.trace.len() as f32 };
                painter.circle_filled(p, (wide * thin / lens.grain(t.at)).max(1.0), ink);
            }
        }
        if down || !begun {
            return;
        }
        let trace = std::mem::take(&mut self.model.trace);
        let (lo, hi) = m.bounds();
        // In the middle it is there once.
        let central = trace.iter().all(|t| t.own.x.abs() < ((hi.x - lo.x) * MIDDLE).max(wide * 0.5));
        let both = self.model.both && !central;
        let line = |t: &[Mark], off: f32| -> Vec<Vec3> { net::simple(&t.iter().map(|t| if self.model.both && central { t.own.with_x(0.0) } else { t.own }).collect::<Vec<_>>(), off).into_iter().map(round).collect() };
        if paints {
            for t in trace.chunk_by(|a, b| a.limb == b.limb) {
                m.paint.push(model::Stroke { limb: t[0].limb.clone(), line: line(t, wide * 0.1), wide, soft: self.model.soft, color: self.model.ink, mirror: both });
            }
            self.hear.push(Hear::Click(0));
        } else if trace.len() > 1 {
            let mut p = Part::tube(&line(&trace, wide * 0.25).iter().map(|v| v.to_array()).collect::<Vec<_>>(), wide * 2.0, self.model.thin, "white");
            (p.curved, p.color, p.mirror, p.carve) = (true, self.model.ink, both, self.model.cuts);
            p.limb.clone_from(&trace[0].limb);
            m.parts.push(p);
            self.model.parts = vec![m.parts.len() - 1];
            self.model.limb = None;
            self.hear.push(Hear::Click(1));
        }
    }

    fn model_keys(&mut self, ui: &egui::Ui, m: &mut Model) {
        let hit = |m: M, k| ui.input_mut(|i| i.consume_key(m, k));
        for (k, tool) in [(K::W, Tool::Move), (K::E, Tool::Turn), (K::R, Tool::Size)] {
            if hit(M::NONE, k) {
                (self.gizmo.tool, self.model.hand) = (tool, Hand::Shape);
            }
        }
        for (k, hand) in [(K::V, Hand::Shape), (K::Q, Hand::Shape), (K::P, Hand::Draw), (K::B, Hand::Paint)] {
            if hit(M::NONE, k) {
                self.model.hand = hand;
            }
        }
        if hit(M::NONE, K::M) {
            self.model.both = !self.model.both;
        }
        if hit(M::NONE, K::H) {
            self.model.parts.iter().for_each(|i| m.parts[*i].carve = !m.parts[*i].carve);
        }
        if hit(M::SHIFT, K::A) {
            self.model.kit = !self.model.kit;
        }
        if hit(M::COMMAND, K::A) {
            self.model.parts = (0..m.parts.len()).collect();
            self.model.limb = None;
        }
        if hit(M::COMMAND, K::D) {
            self.double_parts(m);
        }
        if hit(M::COMMAND | M::SHIFT, K::G) {
            self.group_parts(m, false);
        } else if hit(M::COMMAND, K::G) {
            self.group_parts(m, true);
        }
        for (k, by) in [(K::OpenBracket, 0.8), (K::CloseBracket, 1.25)] {
            if hit(M::NONE, k) {
                if m.flat && self.model.hand == Hand::Shape {
                    self.layer(m, k == K::CloseBracket);
                    continue;
                }
                self.model.wide = (self.model.wide * by).clamp(0.005, 0.4);
            }
        }
        // (Copying arrives as an event of its own.)
        let (copy, cut, paste) = ui.input(|i| (i.events.contains(&egui::Event::Copy), i.events.contains(&egui::Event::Cut), i.events.iter().any(|e| matches!(e, egui::Event::Paste(_)))));
        let keys = !self.model.times.chosen.is_empty();
        if copy || cut {
            if keys { self.copy_keys(m) } else if !self.model.parts.is_empty() { self.copy_parts(m) }
        }
        if paste {
            if self.model.times.fresh && self.model.clip.is_some() { self.paste_keys(m) } else { self.paste_parts(m, false) }
        }
        if cut || hit(M::NONE, K::Delete) || hit(M::NONE, K::Backspace) {
            if keys || self.model.times.cue.is_some() { self.cut_keys(m) } else { self.cut_part(m) }
        }
        if hit(M::NONE, K::Space) && self.model.clip.is_some() {
            self.model.running = !self.model.running;
        }
        if hit(M::NONE, K::K) {
            self.key_here(m);
        }
        for (k, by) in [(K::ArrowLeft, -1.0), (K::ArrowRight, 1.0)] {
            if hit(M::COMMAND, k) {
                self.step_time(m, by);
            }
        }
        if hit(M::NONE, K::Escape) {
            if self.model.parts.is_empty() && self.model.limb.is_none() {
                self.model.hand = Hand::Shape;
            }
            let b: &mut Bench = &mut self.model;
            (b.limb, b.times.cue) = (None, None);
            b.parts.clear();
            b.times.chosen.clear();
        }
        if hit(M::NONE, K::F) {
            let some: Vec<Part> = self.model.parts.iter().map(|i| Part { carve: false, ..m.parts[*i].clone() }).collect();
            let (a, b) = if some.is_empty() { m.bounds() } else { Model::of(some).bounds() };
            self.model.orbit.get_or_insert(START).go((a + b) * 0.5, (b - a).length().max(0.3) * CLOSE);
        }
        // Along the axis that is nearest to where the arrow points in the view.
        let turn = self.model.orbit.unwrap_or(START).turn();
        for (k, way) in [(K::ArrowRight, Vec3::X), (K::ArrowLeft, Vec3::NEG_X), (K::ArrowUp, Vec3::Y), (K::ArrowDown, Vec3::NEG_Y)] {
            for (mods, by) in [(M::NONE, NUDGE), (M::SHIFT, SHOVE)] {
                if !self.model.parts.is_empty() && hit(mods, k) {
                    let v = turn * way;
                    let i = v.abs().max_position();
                    let mut axis = Vec3::ZERO;
                    axis[i] = v[i].signum() * by;
                    let many = self.model.parts.len() > 1;
                    self.model.parts.iter().for_each(|i| shift(&mut m.parts[*i], axis, many));
                }
            }
        }
    }
}

/// A bone from joint to joint, wide where it begins.
fn bone(painter: &egui::Painter, a: Pos2, b: Pos2, ink: Color32) {
    /// How wide against its length, and at most, in points.
    const WIDE: f32 = 0.1;
    const MOST: f32 = 6.0;
    let d = b - a;
    if d.length() < 4.0 {
        return;
    }
    let side = d.normalized().rot90() * (d.length() * WIDE).min(MOST);
    let knee = a + d * 0.15;
    painter.add(egui::Shape::convex_polygon(vec![a, knee + side, b, knee - side], ink.gamma_multiply(0.28), Stroke::new(1.2, ink.gamma_multiply(0.8))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_stands_on_a_face_looks_away_from_it_with_its_top_up() {
        for n in [Vec3::X, Vec3::NEG_Z, Vec3::new(0.3, 0.2, -0.9).normalize(), Vec3::Y, Vec3::NEG_Y] {
            let q = on_face(n);
            assert!((q * Vec3::Y - n).length() < 1e-4, "{n}");
            assert!(n.y.abs() > 0.99 || (q * Vec3::Z).y > 0.0, "{n}: its upper side is up");
        }
    }
}
