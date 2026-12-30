//! Where models are made: simple forms, pulled into place, melted together, hung on joints, and
//! moved along a line of time.

use super::{Desk, Hear, icons::Icon, gizmo::{self, Pull, Tool, edges, hits}, inspector::{row, three}, theme};
use bevy_egui::egui::{self, Align2, Color32, Key as K, Modifiers as M, PointerButton as B, RichText, Sense, Stroke, vec2};
use glam::{Quat, Vec3};
use oz_arcade::prelude::*;
use oz_lathe::{
    assets::{Clip, Form, Key, Limb, Model, Part, SURFACES, across},
    doc::Shelf,
    scene::{Spot, degrees, spin},
};
use theme::{HOT, INK, Press};

/// What is chosen, and where in time one is.
#[derive(Default)]
pub struct Bench {
    part: Option<usize>,
    limb: Option<String>,
    clip: Option<usize>,
    time: f32,
    running: bool,
    /// How the piece was when a handle was taken.
    held: Option<(Part, Vec3, Vec3)>,
    seen: String,
    orbit: Option<super::gizmo::Orbit>,
    drawer: crate::draw::Drawer,
}

const START: super::gizmo::Orbit = super::gizmo::Orbit::NEAR;

impl Desk {
    fn model(&self) -> Option<(String, Model)> {
        let name = self.opened(Shelf::Models)?;
        let m = self.project.models.get(&name)?.clone();
        Some((name, m))
    }
    /// The picture for this workspace: the model on a plate, in the light of a studio.
    pub(super) fn model_scene(&mut self, dt: f32, easel: &mut Easel) {
        let b = &mut self.model;
        let orbit = b.orbit.get_or_insert(START);
        orbit.ease(dt);
        let sight = orbit.sight();
        easel.air = Some(crate::look::studio());
        easel.eye = Transform::from_translation(sight.at).with_rotation(sight.turn);
        easel.flat = sight.flat;
        if !easel.knows("desk plate") {
            let mut s = Sculpt::new();
            s.rod(Vec3::NEG_Y * 0.12, Vec3::NEG_Y * 0.002, 3.2, 3.2, Vec3::splat(0.10));
            s.ring(Vec3::NEG_Y * 0.05, Vec3::Y, 3.2, 0.03, Vec3::new(1.0, 0.25, 0.04));
            easel.shape("desk plate", s);
        }
        let Some((name, m)) = self.model() else { return };
        // (Under it: some things have their middle at zero, and would stand in the plate up to there.)
        easel.put("desk plate", Transform::from_xyz(0.0, m.bounds().0.y.min(0.0), 0.0), Paint::Own);
        let b = &mut self.model;
        let clip = b.clip.and_then(|c| m.clips.get(c));
        if let Some(c) = clip && b.running {
            b.time += dt;
            if b.time > c.seconds {
                b.time = if c.again { b.time - c.seconds } else { 0.0 };
            }
        }
        b.drawer.follow(&self.project);
        b.drawer.model(easel, &name, &m, clip.map(|c| c.name.as_str()), b.time, Transform::default(), Paint::Own, true);
        easel.lamp(Vec3::new(3.0, 3.5, 3.0), Vec3::new(1.0, 0.75, 0.5), 420.0, 14.0);
        easel.lamp(Vec3::new(-3.5, 2.5, -2.0), Vec3::new(0.45, 0.65, 1.0), 380.0, 14.0);
    }

    pub(super) fn model_space(&mut self, ui: &mut egui::Ui) {
        let Some((name, was)) = self.model() else {
            egui::CentralPanel::default().show(ui, |ui| super::empty(ui, "NO MODEL IS OPEN. + NEW MAKES ONE."));
            return;
        };
        if self.model.seen != name {
            let orbit = self.model.orbit;
            self.model = Bench { seen: name.clone(), orbit, part: (!was.parts.is_empty()).then_some(0), ..Bench::default() };
            let (a, b) = was.bounds();
            self.model.orbit.get_or_insert(START).go((a + b) * 0.5, (b - a).length().max(1.0));
        }
        let mut m = was.clone();
        egui::Panel::right("model").default_size(272.0).size_range(210.0..=520.0).show(ui, |ui| self.model_side(ui, &mut m));
        egui::Panel::bottom("time").default_size(150.0).resizable(true).size_range(60.0..=400.0).show(ui, |ui| self.timeline(ui, &mut m));
        self.model_view(ui, &mut m);
        if m != was {
            self.put(Shelf::Models, &name, &m);
        }
    }

    /// How the limb of a piece stands at this moment.
    fn stance(&self, m: &Model, limb: &str) -> Spot {
        let clip = self.model.clip.and_then(|c| m.clips.get(c));
        let (_, turn, at) = m.pose(clip, self.model.time).into_iter().find(|p| p.0 == limb).unwrap_or_default();
        Spot { at, turn, size: Vec3::ONE }
    }

    fn model_view(&mut self, ui: &mut egui::Ui, m: &mut Model) {
        egui::Panel::top("tools").frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(6, 3))).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                ui.label(theme::dim("ADD"));
                for f in Form::ALL {
                    if theme::press(ui, None, &format!("{f:?}").to_uppercase(), Press::Plain).clicked() {
                        self.add_part(m, f);
                    }
                }
                ui.separator();
                for (tool, icon, word) in [(Tool::Move, Icon::Move, "MOVE"), (Tool::Turn, Icon::Turn, "TURN"), (Tool::Size, Icon::Size, "SIZE")] {
                    if theme::tool(ui, self.gizmo.tool == tool, icon, word).clicked() {
                        self.gizmo.tool = tool;
                    }
                }
                if theme::tool(ui, self.gizmo.snap, None, "STEPS").on_hover_text("Everything goes in even steps").clicked() {
                    self.gizmo.snap = !self.gizmo.snap;
                }
            });
        });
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
        if r.hovered() {
            self.orbit.zoom(wheel * 0.0035);
        }
        let lens = self.lens();
        std::mem::swap(&mut orbit, &mut self.orbit);
        self.model.orbit = Some(orbit);
        gizmo::floor(&painter, &lens, Vec3::ZERO, 3.0, false);
        // Joints, and lines to what they hang from.
        for l in &m.limbs {
            let spot = self.stance(m, &l.name);
            let at = spot.point(l.joint);
            let on = self.model.limb.as_ref() == Some(&l.name);
            if let Some(p) = lens.spot(at) {
                if let Some(f) = m.limbs.iter().find(|f| f.name == l.from) && let Some(q) = lens.spot(self.stance(m, &f.name).point(f.joint)) {
                    painter.line_segment([p, q], Stroke::new(2.0, Color32::from_rgb(120, 170, 255).gamma_multiply(0.7)));
                }
                painter.circle(p, 6.0, if on { HOT } else { theme::BASE }, Stroke::new(2.0, if on { HOT } else { Color32::from_rgb(120, 170, 255) }));
                if on {
                    painter.text(p + vec2(10.0, -10.0), Align2::LEFT_BOTTOM, &l.name, theme::heavy(12.0), HOT);
                }
            }
        }
        let hand = ui.input(|i| i.pointer.hover_pos()).filter(|_| r.hovered() || r.dragged());
        let mut over = false;
        let (down, pressed, fine) = ui.input(|i| (i.pointer.primary_down(), i.pointer.primary_pressed() && !i.modifiers.alt, i.modifiers.command));
        let pressed = pressed && r.contains_pointer();
        let step = std::mem::replace(&mut self.gizmo.step, 0.1);
        let was = self.gizmo.held();
        if let Some(limb) = self.model.limb.clone().filter(|l| m.limbs.iter().any(|o| o.name == *l)) {
            // A joint: moved without a movement chosen, turned at this moment with one.
            let i = m.limbs.iter().position(|o| o.name == limb).unwrap_or(0);
            let spot = self.stance(m, &limb);
            let at = spot.point(m.limbs[i].joint);
            let tool = self.gizmo.tool;
            if self.model.clip.is_some() && tool != Tool::Move {
                self.gizmo.tool = Tool::Turn;
            } else if self.model.clip.is_none() {
                self.gizmo.tool = Tool::Move;
            }
            let (pull, o) = self.gizmo.show(&painter, &lens, at, spot.turn, hand, down, pressed, fine);
            self.gizmo.tool = tool;
            over = o;
            let key = self.key_now(m, &limb);
            if self.gizmo.held() && !was {
                self.model.held = Some((Part::new(Form::Block, [0.0; 3], [1.0; 3], "white"), if self.model.clip.is_some() { key.0 } else { m.limbs[i].joint }, key.1));
            }
            if let (Some(pull), Some((_, a, b))) = (pull, self.model.held.clone()) {
                let from = m.limbs[i].from.clone();
                let on = self.stance(m, &from).turn;
                match (pull, self.model.clip) {
                    (Pull::By(by), None) => m.limbs[i].joint = round(a + by),
                    (Pull::By(by), Some(_)) => self.set_key(m, &limb, a, round(b + on.inverse() * by)),
                    (Pull::Around(axis, angle), Some(_)) => {
                        let q = Quat::from_axis_angle(on.inverse() * axis, angle.to_radians());
                        self.set_key(m, &limb, round(degrees(q * spin(a))), b);
                    }
                    _ => {}
                }
            }
        } else if let Some(i) = self.model.part.filter(|i| *i < m.parts.len()) {
            let p = m.parts[i].clone();
            let spot = self.stance(m, &p.limb);
            let turn = spot.turn * spin(p.turn);
            let half = p.size * 0.5;
            for (a, b) in edges(-half, half) {
                let put = |v: Vec3| lens.spot(spot.point(p.at + spin(p.turn) * v));
                if let (Some(a), Some(b)) = (put(a), put(b)) {
                    painter.line_segment([a, b], Stroke::new(1.2, HOT.gamma_multiply(0.8)));
                }
            }
            let start = self.model.held.as_ref().filter(|_| was).map(|h| spot.turn * spin(h.0.turn));
            let (pull, o) = self.gizmo.show(&painter, &lens, spot.point(p.at), start.unwrap_or(turn), hand, down, pressed, fine);
            over = o;
            if self.gizmo.held() && !was {
                self.model.held = Some((p.clone(), Vec3::ZERO, Vec3::ZERO));
            }
            if let (Some(pull), Some((h, ..))) = (pull, &self.model.held) {
                let part = &mut m.parts[i];
                match pull {
                    Pull::By(by) => part.at = round(h.at + spot.turn.inverse() * by),
                    Pull::Around(axis, angle) => part.turn = round(degrees(Quat::from_axis_angle(spot.turn.inverse() * axis, angle.to_radians()) * spin(h.turn))),
                    Pull::Times(k) => part.size = round(h.size * k).max(Vec3::splat(0.01)),
                }
            }
        }
        self.gizmo.step = step;
        if r.clicked() && !over && let Some(p) = hand {
            // A joint first, then the nearest piece.
            let limb = m.limbs.iter().find(|l| lens.spot(self.stance(m, &l.name).point(l.joint)).is_some_and(|s| s.distance(p) < 9.0)).map(|l| l.name.clone());
            let ray = lens.ray(p);
            let mut best: Option<(f32, usize)> = None;
            for (i, q) in m.parts.iter().enumerate() {
                for q in std::iter::once(q.clone()).chain(q.mirror.then(|| q.other_side())) {
                    let s = self.stance(m, &q.limb);
                    let at = Spot { at: s.point(q.at), turn: s.turn * spin(q.turn), size: Vec3::ONE };
                    if let Some(t) = hits(ray, &at, -q.size * 0.5, q.size * 0.5) && best.is_none_or(|b| t < b.0) {
                        best = Some((t, i));
                    }
                }
            }
            self.model.part = if limb.is_some() { None } else { best.map(|b| b.1) };
            self.model.limb = limb;
            self.hear.push(Hear::Click(0));
        }
        if ui.ctx().text_edit_focused() {
            return;
        }
        let hit = |m: M, k| ui.input_mut(|i| i.consume_key(m, k));
        for (k, tool) in [(K::W, Tool::Move), (K::E, Tool::Turn), (K::R, Tool::Size)] {
            if hit(M::NONE, k) {
                self.gizmo.tool = tool;
            }
        }
        if hit(M::SHIFT, K::A) {
            self.add_part(m, Form::Block);
        }
        if hit(M::COMMAND, K::D) && let Some(p) = self.model.part.and_then(|i| m.parts.get(i)).cloned() {
            m.parts.push(p);
            self.model.part = Some(m.parts.len() - 1);
        }
        if hit(M::NONE, K::Delete) {
            self.cut_part(m);
        }
        if hit(M::NONE, K::Space) {
            self.model.running = !self.model.running;
        }
        if hit(M::NONE, K::F) {
            let (a, b) = m.bounds();
            self.model.orbit.get_or_insert(START).go((a + b) * 0.5, (b - a).length().max(0.5));
        }
    }

    fn add_part(&mut self, m: &mut Model, form: Form) {
        let like = self.model.part.and_then(|i| m.parts.get(i));
        let at = like.map_or(Vec3::Y * 0.5, |p| p.at + Vec3::Y * p.size.y * 0.5 + Vec3::Y * 0.25);
        let mut p = Part::new(form, at.to_array(), [0.5; 3], "#d8dce6");
        if let Some(l) = like {
            (p.color, p.surface, p.limb) = (l.color, l.surface.clone(), l.limb.clone());
        }
        if form == Form::Tower {
            p.taper = 0.6;
        }
        m.parts.push(p);
        self.model.part = Some(m.parts.len() - 1);
        self.model.limb = None;
        self.hear.push(Hear::Click(1));
    }
    fn cut_part(&mut self, m: &mut Model) {
        if let Some(i) = self.model.part.take().filter(|i| *i < m.parts.len()) {
            m.parts.remove(i);
            self.model.part = i.checked_sub(1).or((!m.parts.is_empty()).then_some(0));
        } else if let Some(l) = self.model.limb.take() {
            m.limbs.retain(|o| o.name != l);
            m.parts.iter_mut().filter(|p| p.limb == l).for_each(|p| p.limb.clear());
            m.limbs.iter_mut().filter(|o| o.from == l).for_each(|o| o.from.clear());
            m.clips.iter_mut().for_each(|c| c.keys.retain(|k| k.limb != l));
        }
    }

    fn model_side(&mut self, ui: &mut egui::Ui, m: &mut Model) {
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.add_space(3.0);
            theme::head(ui, "THE WHOLE");
            row(ui, "soft", "Pieces melt into each other over so many metres, like clay. 0 leaves them as they are.", m.soft > 0.0, |ui| {
                ui.spacing_mut().slider_width = ui.available_width() - 56.0;
                ui.add(egui::Slider::new(&mut m.soft, 0.0..=0.5).step_by(0.01));
            });
            ui.separator();
            ui.horizontal(|ui| {
                theme::head(ui, "PIECES");
                ui.label(theme::dim(m.parts.len().to_string()));
            });
            egui::ScrollArea::vertical().id_salt("pieces").max_height(120.0).auto_shrink([false, true]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (i, p) in m.parts.iter().enumerate() {
                    let on = self.model.part == Some(i);
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                        ui.painter().rect_filled(r, 3.0, theme::paint(p.color));
                        let word = format!("{:?}{}{}", p.form, if p.limb.is_empty() { String::new() } else { format!("  ({})", p.limb) }, if p.mirror { "  x2" } else { "" });
                        if ui.add(egui::Button::selectable(on, (word, egui::Atom::grow())).min_size(vec2(ui.available_width(), 18.0))).clicked() {
                            self.model.part = Some(i);
                            self.model.limb = None;
                        }
                    });
                }
            });
            ui.separator();
            if let Some(i) = self.model.part.filter(|i| *i < m.parts.len()) {
                let limbs: Vec<String> = m.limbs.iter().map(|l| l.name.clone()).collect();
                let p = &mut m.parts[i];
                let mut gone = false;
                ui.horizontal(|ui| {
                    theme::head(ui, "THIS PIECE");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| gone = theme::press(ui, Icon::Cross, "REMOVE", Press::Quiet).clicked());
                });
                row(ui, "form", "Its form.", false, |ui| {
                    egui::ComboBox::from_id_salt("form").selected_text(format!("{:?}", p.form)).width(ui.available_width() - 8.0).show_ui(ui, |ui| Form::ALL.iter().for_each(|f| { ui.selectable_value(&mut p.form, *f, format!("{f:?}")); }));
                });
                row(ui, "at", "Its middle, in metres.", false, |ui| { three(ui, &mut p.at, 0.01); });
                row(ui, "turn", "Degrees around each axis.", false, |ui| { three(ui, &mut p.turn, 1.0); });
                row(ui, "size", "From side to side, in metres.", false, |ui| { if three(ui, &mut p.size, 0.01) { p.size = p.size.max(Vec3::splat(0.01)); } });
                row(ui, "color", "Its color.", false, |ui| { theme::color(ui, &mut p.color); });
                row(ui, "surface", "What it is made of.", p.surface != "plain", |ui| {
                    egui::ComboBox::from_id_salt("surface").selected_text(&p.surface).width(ui.available_width() - 8.0).show_ui(ui, |ui| SURFACES.iter().for_each(|s| { ui.selectable_value(&mut p.surface, s.to_string(), *s); }));
                });
                row(ui, "glow", "How brightly it shines by itself.", p.glow > 0.0, |ui| { ui.add(egui::DragValue::new(&mut p.glow).range(0.0..=12.0).speed(0.05)); });
                if matches!(p.form, Form::Rod | Form::Tower) {
                    row(ui, "taper", "How wide the top is against the foot.", p.taper != 1.0, |ui| { ui.add(egui::DragValue::new(&mut p.taper).range(0.0..=3.0).speed(0.01)); });
                }
                row(ui, "both sides", "Stands on the other side as well. What hangs on x_left hangs there on x_right.", p.mirror, |ui| { theme::tick(ui, &mut p.mirror); });
                row(ui, "limb", "What it moves with.", !p.limb.is_empty(), |ui| {
                    egui::ComboBox::from_id_salt("limb").selected_text(if p.limb.is_empty() { "body" } else { &p.limb }).width(ui.available_width() - 8.0).show_ui(ui, |ui| {
                        ui.selectable_value(&mut p.limb, String::new(), "body");
                        limbs.iter().for_each(|l| { ui.selectable_value(&mut p.limb, l.clone(), l); });
                    });
                });
                if gone {
                    self.cut_part(m);
                }
                ui.separator();
            }
            ui.horizontal(|ui| {
                theme::head(ui, "LIMBS");
                if theme::press(ui, Icon::Plus, "LIMB", Press::Plain).on_hover_text("A joint. Pieces hung on it turn around it. Call them arm_left and arm_right to have both sides").clicked() {
                    let name = (1..).map(|i| format!("limb_{i}")).find(|n| !m.limbs.iter().any(|l| l.name == *n)).unwrap_or_default();
                    let joint = self.model.part.and_then(|i| m.parts.get(i)).map_or(Vec3::Y, |p| p.at + Vec3::Y * p.size.y * 0.5);
                    let from = self.model.limb.clone().unwrap_or_default();
                    m.limbs.push(Limb { name: name.clone(), from, joint });
                    if let Some(p) = self.model.part.and_then(|i| m.parts.get_mut(i)) {
                        p.limb = name.clone();
                    }
                    self.model.limb = Some(name);
                    self.model.part = None;
                }
            });
            let names: Vec<String> = m.limbs.iter().map(|l| l.name.clone()).collect();
            ui.horizontal_wrapped(|ui| {
                for n in &names {
                    if theme::choice(ui, self.model.limb.as_ref() == Some(n), n.as_str()).clicked() {
                        self.model.limb = Some(n.clone());
                        self.model.part = None;
                    }
                }
            });
            if let Some(i) = self.model.limb.as_ref().and_then(|l| m.limbs.iter().position(|o| o.name == *l)) {
                let was = m.limbs[i].name.clone();
                let mut name = was.clone();
                row(ui, "name", "Its name. Those in _left and _right belong together.", false, |ui| { ui.push_id(i, |ui| ui.add(theme::line(&mut name, ""))); });
                if name != was && !name.is_empty() && !names.contains(&name) {
                    m.parts.iter_mut().filter(|p| p.limb == was).for_each(|p| p.limb = name.clone());
                    m.limbs.iter_mut().filter(|l| l.from == was).for_each(|l| l.from = name.clone());
                    m.clips.iter_mut().flat_map(|c| &mut c.keys).filter(|k| k.limb == was).for_each(|k| k.limb = name.clone());
                    m.limbs[i].name = name.clone();
                    self.model.limb = Some(name);
                }
                row(ui, "joint", "The point it turns around.", false, |ui| { three(ui, &mut m.limbs[i].joint, 0.01); });
                // (Never from what hangs from it: that would go round in a ring.)
                let hold: Vec<&String> = names.iter().filter(|n| !m.hangs(n, &m.limbs[i].name)).collect();
                let l = &mut m.limbs[i];
                row(ui, "hangs from", "The limb it hangs from.", false, |ui| {
                    egui::ComboBox::from_id_salt("from").selected_text(if l.from.is_empty() { "body" } else { &l.from }).width(ui.available_width() - 8.0).show_ui(ui, |ui| {
                        ui.selectable_value(&mut l.from, String::new(), "body");
                        hold.iter().for_each(|n| { ui.selectable_value(&mut l.from, (*n).clone(), *n); });
                    });
                });
                let other = across(&l.name);
                let (joint, from) = (l.joint, across(&l.from));
                if other != l.name && !names.contains(&other) && theme::press(ui, Icon::Plus, &other.to_uppercase(), Press::Plain).on_hover_text("The same on the other side").clicked() {
                    m.limbs.push(Limb { name: other, from, joint: joint * Vec3::new(-1.0, 1.0, 1.0) });
                }
                if theme::press(ui, Icon::Cross, "REMOVE THIS LIMB", Press::Quiet).clicked() {
                    self.cut_part(m);
                }
            }
        });
    }

    /// How a limb is turned and shifted now, by its keys.
    fn key_now(&self, m: &Model, limb: &str) -> (Vec3, Vec3) {
        self.model.clip.and_then(|c| m.clips.get(c)).map_or((Vec3::ZERO, Vec3::ZERO), |c| { let (q, s) = c.pose(limb, self.model.time); (degrees(q), s) })
    }
    fn set_key(&mut self, m: &mut Model, limb: &str, turn: Vec3, shift: Vec3) {
        let Some(c) = self.model.clip.and_then(|c| m.clips.get_mut(c)) else { return };
        self.model.running = false;
        let at = (self.model.time * 20.0).round() / 20.0;
        c.keys.retain(|k| !(k.limb == limb && (k.at - at).abs() < 0.024));
        c.keys.push(Key { at, limb: limb.into(), turn, shift });
        c.keys.sort_by(|a, b| a.at.total_cmp(&b.at));
    }

    /// The line of time: movements, and when each limb is told where to be.
    fn timeline(&mut self, ui: &mut egui::Ui, m: &mut Model) {
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            theme::head(ui, "MOVEMENTS");
            if theme::choice(ui, self.model.clip.is_none(), "STANDING").on_hover_text("As it was built").clicked() {
                self.model.clip = None;
            }
            for (i, c) in m.clips.iter().enumerate() {
                if theme::choice(ui, self.model.clip == Some(i), c.name.as_str()).clicked() {
                    (self.model.clip, self.model.time, self.model.running) = (Some(i), 0.0, true);
                }
            }
            theme::menu(ui, Icon::Plus, "MOVEMENT", |ui| {
                ui.label(theme::dim("idle, walk, run and jump play by themselves in a walker"));
                for n in ["idle", "walk", "run", "jump", "attack", "spin"] {
                    if !m.clips.iter().any(|c| c.name == n) && ui.button(n).clicked() {
                        m.clips.push(Clip { name: n.into(), seconds: 1.0, again: n != "attack" && n != "jump", keys: Vec::new() });
                        (self.model.clip, self.model.time) = (Some(m.clips.len() - 1), 0.0);
                    }
                }
            });
        });
        let Some(i) = self.model.clip.filter(|i| *i < m.clips.len()) else {
            ui.label(theme::dim("Choose a movement, then a limb, and turn it: that is a key. In between it finds its own way."));
            return;
        };
        let mut gone = false;
        ui.horizontal(|ui| {
            if (if self.model.running { theme::press(ui, super::icons::Icon::Halt, "HALT", theme::Press::Plain) } else { theme::press(ui, super::icons::Icon::Play, "RUN", theme::Press::Plain) }).clicked() {
                self.model.running = !self.model.running;
            }
            let c = &mut m.clips[i];
            ui.add(egui::TextEdit::singleline(&mut c.name).desired_width(80.0));
            ui.add(egui::DragValue::new(&mut c.seconds).range(0.1..=20.0).speed(0.02).suffix(" s"));
            ui.checkbox(&mut c.again, "AGAIN AND AGAIN");
            ui.label(RichText::new(format!("{:.2}", self.model.time)).font(theme::code(12.0)).color(HOT));
            gone = theme::press(ui, Icon::Cross, "REMOVE", Press::Quiet).clicked();
        });
        if gone {
            m.clips.remove(i);
            self.model.clip = None;
            return;
        }
        let mut limbs: Vec<String> = vec![String::new()];
        limbs.extend(m.limbs.iter().map(|l| l.name.clone()));
        let c = &mut m.clips[i];
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            for limb in &limbs {
                ui.horizontal(|ui| {
                    let on = self.model.limb.as_deref().unwrap_or("") == limb;
                    let (label, r) = ui.allocate_exact_size(vec2(96.0, 16.0), Sense::click());
                    ui.painter().text(label.left_center(), Align2::LEFT_CENTER, if limb.is_empty() { "all of it" } else { limb }, egui::FontId::proportional(11.5), if on { HOT } else { INK });
                    if r.clicked() {
                        self.model.limb = (!limb.is_empty()).then(|| limb.clone());
                        self.model.part = None;
                    }
                    let (bar, r) = ui.allocate_exact_size(vec2(ui.available_width() - 10.0, 16.0), Sense::click_and_drag());
                    ui.painter().rect_filled(bar, 3.0, if on { theme::PLATE } else { theme::WELL });
                    let x = |t: f32| bar.left() + t / c.seconds.max(0.01) * bar.width();
                    for k in c.keys.iter().filter(|k| k.limb == *limb) {
                        let p = egui::pos2(x(k.at), bar.center().y);
                        ui.painter().add(egui::Shape::convex_polygon([vec2(0.0, -6.0), vec2(6.0, 0.0), vec2(0.0, 6.0), vec2(-6.0, 0.0)].map(|o| p + o).to_vec(), HOT, Stroke::NONE));
                    }
                    ui.painter().vline(x(self.model.time), bar.y_range(), Stroke::new(1.5, Color32::WHITE));
                    if let Some(p) = r.interact_pointer_pos() {
                        let t = ((p.x - bar.left()) / bar.width() * c.seconds).clamp(0.0, c.seconds);
                        if r.secondary_clicked() {
                            c.keys.retain(|k| k.limb != *limb || (x(k.at) - p.x).abs() > 8.0);
                        } else {
                            // (It snaps to keys, so that they can be changed.)
                            self.model.time = c.keys.iter().map(|k| k.at).find(|a| (x(*a) - p.x).abs() < 5.0).unwrap_or(t);
                            self.model.running = false;
                        }
                    }
                    r.on_hover_text("Click: go there. Right click on a key takes it away");
                });
            }
        });
    }
}

fn round(v: Vec3) -> Vec3 {
    (v * 1000.0).round() / 1000.0 + Vec3::ZERO
}

impl Desk {
    /// The view of the model turned and brought near by a controller.
    pub(super) fn turn_model(&mut self, by: glam::Vec2, near: f32) {
        let o = self.model.orbit.get_or_insert(START);
        o.spin(by);
        o.zoom(near);
    }
}
