//! Where models are made: forms and ready parts, put on one another, shaped, painted and hung on
//! limbs. This is the workspace and the panel at its side; the view with its tools is in `build`,
//! the line of time in `moves`, the board for drawing lines in `board`.

use super::{Desk, Hear, board, boxes::{self, Boxes}, gizmo, icons::Icon, inspector::{row, three}, theme};
use bevy_egui::egui::{self, RichText, Sense, Stroke, vec2};
use glam::{Quat, Vec3};
use oz_arcade::prelude::*;
use oz_lathe::{
    assets::{Form, Limb, Model, Part, SURFACES, across},
    doc::Shelf,
    kit::{self, STUFFS},
    model::{MOST_COPIES, PAPER},
    moves,
    scene::Spot,
};
use std::{sync::Arc};
use theme::{HOT, Press};

/// What the hand does in the view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Hand {
    /// Chooses pieces and moves them.
    #[default]
    Shape,
    /// Draws tubes.
    Draw,
    /// Paints.
    Paint,
}

/// Something on its way from a list into the view.
#[derive(Clone)]
pub(super) enum Carry {
    Form(Form),
    Kit(&'static kit::Piece),
}

/// A place the hand went over: on which limb, there at rest, and in the world.
pub(super) struct Mark {
    pub limb: String,
    pub own: Vec3,
    pub at: Vec3,
}

/// What is chosen, what the hand does, and where in time one is.
pub struct Bench {
    /// The chosen pieces, the last one last.
    pub(super) parts: Vec<usize>,
    /// The chosen limb; empty is the whole body.
    pub(super) limb: Option<String>,
    pub(super) clip: Option<usize>,
    pub(super) time: f32,
    pub(super) running: bool,
    /// How it all was when a handle was taken.
    pub(super) held: Option<(Model, Vec3, Vec<(String, Quat, Vec3)>)>,
    pub(super) seen: String,
    pub(super) orbit: Option<gizmo::Orbit>,
    drawer: crate::draw::Drawer,
    pub(super) hand: Hand,
    /// New pieces, tubes and strokes are there on the other side too.
    pub(super) both: bool,
    /// What is put on something lies flat on it.
    pub(super) lean: bool,
    pub(super) carry: Option<Carry>,
    /// The thing that is carried as it would stand, and where: drawn faintly.
    pub(super) ghost: Option<(Model, Transform)>,
    /// How wide the brush is, from its middle, in metres; how soft; how thin a tube ends.
    pub(super) wide: f32,
    pub(super) soft: f32,
    pub(super) thin: f32,
    pub(super) ink: Vec3,
    /// What is drawn takes away instead.
    pub(super) cuts: bool,
    /// Where the hand went so far.
    pub(super) trace: Vec<Mark>,
    /// Pieces slide over others while the mouse is held: from where, and how far beside the hand.
    pub(super) slide: Option<super::build::Slide>,
    pub(super) frame: Option<egui::Pos2>,
    /// The place of a tube that is moved.
    pub(super) point: Option<usize>,
    /// The pieces as they can be pointed at, and the model they are of.
    /// The sprite to go to when all else is done.
    go: Option<String>,
    /// It is a puppet of paper that is worked on.
    pub(super) flat: bool,
    pub(super) solid: (Option<Model>, Arc<Vec<crate::shapes::Solid>>),
    pub(super) boxes: Boxes,
    pub(super) board: board::Board,
    pub(super) times: super::moves::Times,
    /// How high the view was.
    /// A box of ready parts is open.
    pub(super) kit: bool,
    pub(super) spare: Vec<Part>,
}

impl Default for Bench {
    fn default() -> Self {
        Self {
            parts: Vec::new(), limb: None, clip: None, time: 0.0, running: false, held: None, seen: String::new(), orbit: None, drawer: default(), hand: Hand::Shape, both: true, lean: true, carry: None, ghost: None,
            wide: 0.06, soft: 0.4, thin: 0.3, ink: Vec3::new(0.2, 0.55, 0.95), cuts: false, trace: Vec::new(), slide: None, frame: None, point: None, go: None, flat: false, solid: default(), boxes: default(),
            board: default(), times: default(), kit: false, spare: Vec::new(),
        }
    }
}

/// It begins looking at its face: models look along -z.
pub(super) const START: gizmo::Orbit = gizmo::Orbit { yaw: std::f32::consts::PI - 0.6, ..gizmo::Orbit::NEAR };
/// From where paper is looked at: its right, so that it faces to the right.
pub(super) const ASIDE: f32 = std::f32::consts::FRAC_PI_2;
/// Nearer to the middle than this share of the whole, something stands in the middle.
pub(super) const MIDDLE: f32 = 0.03;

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
        // (Under it: some things have their middle at zero, and would stand in the plate up to
        // there. And as large as it needs to be for what stands on it.)
        let (lo, hi) = m.bounds();
        let wide = (lo.abs().max(hi.abs()).with_y(0.0).length() / 3.0).max(1.0);
        easel.put("desk plate", Transform::from_xyz(0.0, lo.y.min(0.0), 0.0).with_scale(Vec3::new(wide, 1.0, wide)), Paint::Own);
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
        // How it stood before, and will stand after.
        if let Some(c) = clip && b.times.ghosts && !b.running {
            for (t, ink) in b.times.beside(c, b.time) {
                b.drawer.model(easel, &name, &m, Some(&c.name), t, Transform::default(), Paint::Haze(ink), false);
            }
        }
        if let Some((g, at)) = &b.ghost {
            let name = format!("ghost {:x}", crate::shapes::mark(g));
            b.drawer.model(easel, &name, g, None, 0.0, *at, Paint::Own, false);
        }
        let far = (hi - lo).length().max(1.6) / 1.8;
        easel.lamp(Vec3::new(3.0, 3.5, -3.0) * far, Vec3::new(1.0, 0.80, 0.6), 460.0 * far * far, 14.0 * far);
        easel.lamp(Vec3::new(-3.5, 2.5, -2.0) * far, Vec3::new(0.45, 0.65, 1.0), 380.0 * far * far, 14.0 * far);
        easel.lamp(Vec3::new(1.5, 3.0, 4.0) * far, Vec3::new(0.7, 0.8, 1.0), 300.0 * far * far, 14.0 * far);
    }

    pub(super) fn model_space(&mut self, ui: &mut egui::Ui) {
        let Some((name, was)) = self.model() else {
            egui::CentralPanel::default().show(ui, |ui| super::empty(ui, "NO MODEL IS OPEN. + NEW MAKES ONE."));
            return;
        };
        if self.model.seen != name {
            let b = std::mem::take(&mut self.model);
            // (How one works stays; what was chosen does not.)
            self.model = Bench { seen: name.clone(), orbit: b.orbit, boxes: b.boxes, both: b.both, lean: b.lean, wide: b.wide, ink: b.ink, kit: b.kit, spare: b.spare, ..Bench::default() };
            let (a, b) = was.bounds();
            let o = self.model.orbit.get_or_insert(START);
            if was.flat { o.look(ASIDE, 0.0, true) } else if o.flat { o.look(START.yaw, START.pitch, false) }
            o.go((a + b) * 0.5, (b - a).length().max(0.6) * super::build::CLOSE);
        }
        let mut m = was.clone();
        self.model.flat = m.flat;
        self.model.parts.retain(|i| *i < m.parts.len());
        egui::Panel::right("model").default_size(272.0).size_range(210.0..=520.0).show(ui, |ui| self.model_side(ui, &mut m));
        // (Two heights: with nothing to show it is only a line of words.)
        let moving = self.model.clip.is_some();
        egui::Panel::bottom(if moving { "time" } else { "no time" }).default_size(if moving { 214.0 } else { 58.0 }).resizable(moving).size_range(54.0..=460.0).show(ui, |ui| self.timeline(ui, &mut m));
        self.model_view(ui, &mut m);
        if m != was {
            self.put(Shelf::Models, &name, &m);
        }
        if let Some(sprite) = self.model.go.take() {
            self.show(Shelf::Sprites, &sprite);
        }
    }

    /// How the limb of a piece stands at this moment.
    pub(super) fn stance(&self, m: &Model, limb: &str) -> Spot {
        let (_, turn, at) = self.pose_now(m).into_iter().find(|p| p.0 == limb).unwrap_or_default();
        Spot { at, turn, size: Vec3::ONE }
    }
    /// How all of them stand.
    pub(super) fn pose_now(&self, m: &Model) -> Vec<(String, Quat, Vec3)> {
        m.pose(self.model.clip.and_then(|c| m.clips.get(c)), self.model.time)
    }

    /// Chooses a piece and those that belong to it, or one more.
    pub(super) fn choose_part(&mut self, m: &Model, i: usize, more: bool, alone: bool) {
        let group = m.parts.get(i).map_or(0, |p| p.group);
        let all: Vec<usize> = if group == 0 || alone { vec![i] } else { (0..m.parts.len()).filter(|k| m.parts[*k].group == group).collect() };
        let b = &mut self.model;
        b.limb = None;
        if !more {
            b.parts.clear();
        } else if b.parts.contains(&i) {
            b.parts.retain(|k| !all.contains(k));
            return;
        }
        b.parts.retain(|k| !all.contains(k));
        b.parts.extend(all.iter().filter(|k| **k != i));
        b.parts.push(i);
    }
    /// So large is what is put on: a share of the whole.
    pub(super) fn usual(m: &Model) -> f32 {
        if m.parts.is_empty() {
            return 0.5;
        }
        let (lo, hi) = m.bounds();
        ((hi - lo).max_element() * 0.22).clamp(0.04, 1.0)
    }
    /// One more form, on top of what is chosen.
    pub(super) fn add_part(&mut self, m: &mut Model, form: Form) {
        let like = self.model.parts.last().and_then(|i| m.parts.get(*i)).cloned();
        let size = like.as_ref().map_or(Self::usual(m), |l| ((l.size.x + l.size.z) * 0.35).clamp(0.05, 1.0));
        let at = like.as_ref().map_or(Vec3::Y * (m.bounds().1.y.max(0.0) + size * 0.5), |p| Vec3::new(p.at.x, p.bounds().1.y + size * 0.5, p.at.z));
        let mut p = self.fresh(form, size);
        p.at = at;
        if m.flat {
            (p.at.x, p.mirror) = self.front(m);
        }
        if let Some(l) = like {
            (p.color, p.surface, p.metal, p.limb) = (l.color, l.surface.clone(), l.metal, l.limb.clone());
            p.mirror |= l.mirror;
        }
        m.parts.push(p);
        self.model.parts = vec![m.parts.len() - 1];
        self.model.limb = None;
        self.hear.push(Hear::Click(1));
    }
    /// A form as it comes, so large.
    pub(super) fn fresh(&self, form: Form, size: f32) -> Part {
        let flat = match form {
            Form::Ring => Vec3::new(1.0, 0.25, 1.0),
            Form::Outline => Vec3::new(1.0, 1.0, 0.2),
            _ => Vec3::ONE,
        };
        let mut p = Part::new(form, [0.0; 3], (flat * size).to_array(), "#d8dce6");
        p.thick = size * 0.3;
        if self.model.flat && form != Form::Tube {
            // (A plate that looks to the side.)
            (p.size, p.turn) = ((p.size.max(Vec3::splat(size))).with_z(PAPER), Vec3::Y * 90.0);
        }
        if form == Form::Tower {
            p.taper = 0.6;
        }
        if form == Form::Tube {
            p.taper = 0.4;
        }
        p
    }
    /// How far to the side the next layer of paper lies, and whether it is on both sides.
    pub(super) fn front(&self, m: &Model) -> (f32, bool) {
        let first = m.parts.is_empty();
        (if first { 0.0 } else { (m.bounds().1.x + PAPER * 0.5).max(0.0) }, !first && self.model.both)
    }
    /// What is chosen lies one layer nearer or farther than what it covers.
    pub(super) fn layer(&mut self, m: &mut Model, nearer: bool) {
        for i in self.model.parts.clone() {
            let Some(p) = m.parts.get_mut(i) else { continue };
            let to = p.at.x.abs() + if nearer { PAPER } else { -PAPER };
            p.at.x = to.max(0.0) * if p.at.x < 0.0 { -1.0 } else { 1.0 };
        }
        self.hear.push(Hear::Click(0));
    }
    /// A sheet with a sprite on it, in front of all others.
    pub(super) fn add_sheet(&mut self, m: &mut Model, name: &str) {
        /// How large a pixel is on the first one, in metres.
        const PIXEL: f32 = 0.05;
        let Some(s) = self.project.sprites.get(name) else { return };
        let pixel = m.parts.iter().find_map(|p| Some(p.size.y / p.look.as_ref()?.size().1 as f32)).unwrap_or(PIXEL);
        let (lo, hi) = m.bounds();
        let y = if m.parts.is_empty() { s.size().1 as f32 * pixel * 0.5 } else { (lo.y + hi.y) * 0.5 };
        let mut p = Part::sheet(name, s, [0.0, y, 0.0], pixel);
        (p.at.x, p.mirror) = self.front(m);
        p.name = name.into();
        if !m.flat {
            // (In a model of a body it stands before it, and looks where that looks.)
            (p.at, p.turn, p.mirror) = (Vec3::new(0.0, y, lo.z.min(0.0) - PAPER), Vec3::Y * 180.0, false);
        }
        m.parts.push(p);
        self.model.parts = vec![m.parts.len() - 1];
        self.model.limb = None;
        self.hear.push(Hear::Click(1));
    }
    /// Takes away what is chosen.
    pub(super) fn cut_part(&mut self, m: &mut Model) {
        let mut gone = std::mem::take(&mut self.model.parts);
        if !gone.is_empty() {
            gone.sort_unstable();
            for i in gone.into_iter().rev() {
                if i < m.parts.len() {
                    m.parts.remove(i);
                }
            }
            self.hear.push(Hear::Click(3));
        } else if let Some(l) = self.model.limb.take().filter(|l| !l.is_empty()) {
            let from = m.limbs.iter().find(|o| o.name == l).map(|o| o.from.clone()).unwrap_or_default();
            m.limbs.retain(|o| o.name != l);
            // (What hung on it goes on hanging on what it hung on.)
            m.parts.iter_mut().filter(|p| p.limb == l).for_each(|p| p.limb.clone_from(&from));
            m.paint.iter_mut().filter(|p| p.limb == l).for_each(|p| p.limb.clone_from(&from));
            m.limbs.iter_mut().filter(|o| o.from == l).for_each(|o| o.from.clone_from(&from));
            m.clips.iter_mut().for_each(|c| c.keys.retain(|k| k.limb != l));
            self.hear.push(Hear::Click(3));
        }
    }
    /// Another one of what is chosen, beside it.
    pub(super) fn double_parts(&mut self, m: &mut Model) {
        let mut from = self.model.parts.clone();
        from.sort_unstable();
        self.model.spare = from.iter().filter_map(|i| m.parts.get(*i)).cloned().collect();
        self.paste_parts(m, true);
    }
    /// Puts down what was copied; beside where it was.
    pub(super) fn paste_parts(&mut self, m: &mut Model, beside: bool) {
        if self.model.spare.is_empty() {
            return;
        }
        let (lo, hi) = Model::of(self.model.spare.clone()).bounds();
        let by = if beside { Vec3::X * (hi.x - lo.x) } else { Vec3::ZERO };
        let first = m.parts.len();
        let group = m.parts.iter().map(|p| p.group).max().unwrap_or(0) + 1;
        for p in &self.model.spare {
            let limb = if m.limbs.iter().any(|l| l.name == p.limb) { p.limb.clone() } else { String::new() };
            m.parts.push(Part { at: p.at + by, group: if self.model.spare.len() > 1 { group } else { 0 }, limb, ..p.clone() });
        }
        self.model.parts = (first..m.parts.len()).collect();
        self.model.limb = None;
        self.hear.push(Hear::Click(1));
    }

    /// Hangs what is chosen on a new limb: its joint is where such a limb has it, and there is one
    /// on the other side when the pieces are there too.
    pub(super) fn rig(&mut self, m: &mut Model, what: &str) {
        let mine = self.model.parts.clone();
        // (Legs and tails of paper lie behind everything else, and a pair of them on both sides of it.)
        if m.flat && matches!(moves::role(what), Some(moves::Role::Leg | moves::Role::Shin | moves::Role::Tail)) {
            for (i, p) in m.parts.iter_mut().enumerate() {
                let x = if mine.contains(&i) { PAPER } else { p.at.x.abs() + PAPER };
                (p.at.x, p.mirror) = (if p.at.x < 0.0 { -x } else { x }, true);
            }
        }
        let some = Model::of(mine.iter().filter_map(|i| m.parts.get(*i)).map(|p| Part { mirror: false, carve: false, ..p.clone() }).collect());
        if some.parts.is_empty() {
            return;
        }
        let ((lo, hi), role) = (some.bounds(), moves::role(what));
        let mid = (lo + hi) * 0.5;
        let whole = m.bounds();
        let paired = !matches!(what, "head" | "neck" | "jaw" | "tail" | "body" | "rotor") && mid.x.abs() > (whole.1.x - whole.0.x) * MIDDLE;
        let mirrored = paired && mine.iter().any(|i| m.parts[*i].mirror);
        let side = if !paired { "" } else if mid.x > 0.0 { "_right" } else { "_left" };
        let free = |n: &str| !m.limbs.iter().any(|l| l.name == n || mirrored && l.name == across(n));
        let name = (1..).map(|i| if i == 1 { format!("{what}{side}") } else { format!("{what}{i}{side}") }).find(|n| free(n)).unwrap_or_default();
        use moves::Role;
        let joint = match role {
            Some(Role::Head) => Vec3::new(mid.x, lo.y, mid.z),
            Some(Role::Wheel | Role::Rotor) => mid,
            Some(Role::Jaw) => Vec3::new(mid.x, hi.y, hi.z),
            Some(Role::Tail) => Vec3::new(mid.x, mid.y, lo.z),
            Some(Role::Wing) if m.flat => Vec3::new(mid.x, hi.y.min(mid.y + (hi.y - lo.y) * 0.4), lo.z + (hi.z - lo.z) * 0.15),
            Some(Role::Wing) => Vec3::new(if mid.x > 0.0 { lo.x } else { hi.x }, mid.y, mid.z),
            _ => Vec3::new(mid.x, hi.y - (hi.x - lo.x).min(hi.z - lo.z).min(hi.y - lo.y) * 0.4, mid.z),
        };
        let have = |n: String| m.limbs.iter().any(|l| l.name == n).then_some(n);
        let from = match role {
            Some(Role::Hand) => have(format!("arm{side}")),
            Some(Role::Shin) => have(format!("leg{side}")).or_else(|| have(format!("thigh{side}"))),
            Some(Role::Jaw) => have("head".into()),
            Some(Role::Head) if what == "head" => have("neck".into()),
            _ => None,
        }.unwrap_or_else(|| some.parts[0].limb.clone());
        let from = if from == name { String::new() } else { from };
        if mirrored {
            m.limbs.push(Limb { name: across(&name), from: across(&from), joint: joint * Vec3::new(-1.0, 1.0, 1.0) });
        }
        for i in mine {
            m.parts[i].limb.clone_from(&name);
        }
        m.limbs.push(Limb { name: name.clone(), from, joint });
        self.model.parts.clear();
        self.model.limb = Some(name);
        self.hear.push(Hear::Click(2));
    }

    /// Every movement the limbs can make, where there is none of that name yet.
    pub(super) fn enliven(&mut self, m: &mut Model) {
        let winged = m.limbs.iter().any(|l| moves::role(&l.name) == Some(moves::Role::Wing));
        for (name, ..) in moves::MOVES.iter().filter(|k| matches!(k.0, "idle" | "walk" | "run" | "jump" | "attack" | "hurt") || k.0 == "fly" && winged) {
            if !m.clips.iter().any(|c| c.name == *name) {
                m.clips.push(moves::make(m, name));
            }
        }
        if let Some(i) = m.clips.iter().position(|c| c.name == "walk") {
            (self.model.clip, self.model.time, self.model.running) = (Some(i), 0.0, true);
        }
        self.hear.push(Hear::Click(2));
    }

    fn model_side(&mut self, ui: &mut egui::Ui, m: &mut Model) {
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.add_space(3.0);
            ui.horizontal(|ui| {
                theme::head(ui, "PIECES");
                ui.label(theme::dim(m.parts.len().to_string()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::press(ui, None, "ALL", Press::Quiet).on_hover_text("Chooses all of them (Ctrl+A)").clicked() {
                        self.model.parts = (0..m.parts.len()).collect();
                        self.model.limb = None;
                    }
                    if theme::press(ui, None, "CENTER", Press::Quiet).on_hover_text("Sets the whole model on the ground, in the middle it turns around").clicked() {
                        m.center();
                    }
                });
            });
            let more = ui.input(|i| i.modifiers.shift || i.modifiers.command);
            egui::ScrollArea::vertical().id_salt("pieces").max_height(132.0).auto_shrink([false, true]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for i in 0..m.parts.len() {
                    let p = m.parts[i].clone();
                    let on = self.model.parts.contains(&i);
                    let mut word = if p.name.is_empty() { format!("{:?}", p.form).to_lowercase() } else { p.name.clone() };
                    let mut about = Vec::new();
                    if !p.limb.is_empty() { about.push(p.limb.clone()) }
                    if p.many > 1 { about.push(format!("x{}", p.many)) }
                    if p.carve { about.push("hole".into()) }
                    if p.mirror { about.push("both".into()) }
                    if !about.is_empty() { word = format!("{word}   ({})", about.join(", ")) }
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                        if p.carve { ui.painter().rect_stroke(r, 3.0, Stroke::new(1.5, theme::SOFT), egui::StrokeKind::Inside); } else { ui.painter().rect_filled(r, 3.0, theme::paint(p.color)); }
                        let r = ui.add(egui::Button::selectable(on, (word, egui::Atom::grow())).truncate().min_size(vec2(ui.available_width(), 18.0)));
                        if r.clicked() || r.secondary_clicked() && !on {
                            self.choose_part(m, i, more, true);
                        }
                        r.context_menu(|ui| self.part_menu(ui, m));
                    });
                }
            });
            ui.separator();
            if !self.model.parts.is_empty() {
                self.part_side(ui, m);
                ui.separator();
            }
            self.limb_side(ui, m);
            ui.separator();
            theme::section(ui, "CLAY", m.soft > 0.0, |ui| {
                if row(ui, "soft", "Pieces melt into each other over so many metres, like clay. 0 leaves them as they are.", m.soft > 0.0, |ui| {
                    ui.spacing_mut().slider_width = ui.available_width() - 56.0;
                    ui.add(egui::Slider::new(&mut m.soft, 0.0..=0.5).step_by(0.005));
                }) { m.soft = 0.0; }
                if row(ui, "fine", "How finely the clay is worked. Twice as fine shows more and takes longer to make.", m.fine != 1.0, |ui| {
                    ui.spacing_mut().slider_width = ui.available_width() - 56.0;
                    ui.add(egui::Slider::new(&mut m.fine, 0.5..=2.5).step_by(0.1));
                }) { m.fine = 1.0; }
                row(ui, "one skin", "The clay of all limbs is one skin that bends at the joints, as a body does. Otherwise each limb is a piece of its own.", m.skin, |ui| { theme::tick(ui, &mut m.skin); });
            });
            if !m.paint.is_empty() {
                ui.horizontal(|ui| {
                    ui.label(theme::dim(format!("{} STROKES OF PAINT", m.paint.len())));
                    if theme::press(ui, Icon::Undo, "LAST", Press::Quiet).on_hover_text("Takes the last stroke off").clicked() {
                        m.paint.pop();
                    }
                    if theme::press(ui, Icon::Cross, "ALL", Press::Quiet).on_hover_text("Takes all paint off").clicked() {
                        m.paint.clear();
                    }
                });
            }
        });
    }

    /// What can be done to the chosen pieces.
    pub(super) fn part_menu(&mut self, ui: &mut egui::Ui, m: &mut Model) {
        let deed = |ui: &mut egui::Ui, word: &str, key: &str| ui.add(egui::Button::new(word).shortcut_text(key).min_size(vec2(200.0, 0.0))).clicked();
        if deed(ui, "ONE MORE BESIDE IT", "CTRL+D") {
            self.double_parts(m);
        }
        if deed(ui, "COPY", "CTRL+C") {
            self.copy_parts(m);
        }
        if deed(ui, "TOGETHER", "CTRL+G") {
            self.group_parts(m, true);
        }
        if deed(ui, "EACH ALONE", "CTRL+SHIFT+G") {
            self.group_parts(m, false);
        }
        if deed(ui, "INTO THE MIDDLE", "") {
            self.model.parts.iter().for_each(|i| m.parts[*i].at.x = 0.0);
        }
        if deed(ui, "DOWN TO THE FLOOR", "") {
            let low = Model::of(self.model.parts.iter().map(|i| Part { carve: false, ..m.parts[*i].clone() }).collect()).bounds().0.y;
            self.model.parts.iter().for_each(|i| m.parts[*i].at.y -= low);
        }
        if deed(ui, "OVER TO THE OTHER SIDE", "") {
            for i in &self.model.parts {
                let p = &mut m.parts[*i];
                let (limb, mirror) = (p.limb.clone(), p.mirror);
                *p = Part { limb: if m.limbs.iter().any(|l| l.name == across(&limb)) { across(&limb) } else { limb }, mirror, step: p.step * Vec3::new(-1.0, 1.0, 1.0), swing: p.swing * Vec3::new(1.0, -1.0, -1.0), hub: p.hub * Vec3::new(-1.0, 1.0, 1.0), ..p.other_side() };
            }
        }
        // (A hole only goes through what is before it in the list.)
        if deed(ui, "FIRST IN THE LIST", "") {
            self.order(m, false);
        }
        if deed(ui, "LAST IN THE LIST", "") {
            self.order(m, true);
        }
        ui.separator();
        if deed(ui, "REMOVE", "DEL") {
            self.cut_part(m);
        }
    }
    fn order(&mut self, m: &mut Model, last: bool) {
        let mut mine = self.model.parts.clone();
        mine.sort_unstable();
        let taken: Vec<Part> = mine.iter().rev().map(|i| m.parts.remove(*i)).rev().collect();
        let first = if last { m.parts.len() } else { 0 };
        let many = taken.len();
        m.parts.splice(first..first, taken);
        self.model.parts = (first..first + many).collect();
    }
    pub(super) fn copy_parts(&mut self, m: &Model) {
        let mut from = self.model.parts.clone();
        from.sort_unstable();
        self.model.spare = from.iter().filter_map(|i| m.parts.get(*i)).cloned().collect();
        self.say(format!("{} COPIED. CTRL+V PUTS THEM INTO ANY MODEL", self.model.spare.len()), false);
    }
    pub(super) fn group_parts(&mut self, m: &mut Model, together: bool) {
        let group = if together { m.parts.iter().map(|p| p.group).max().unwrap_or(0) + 1 } else { 0 };
        self.model.parts.iter().for_each(|i| m.parts[*i].group = group);
        self.hear.push(Hear::Click(2));
    }

    /// The names of limbs, to hang what is chosen on one.
    fn hang(&mut self, ui: &mut egui::Ui, words: &str, m: &mut Model) -> egui::Response {
        theme::menu(ui, Icon::Plus, words, |ui| {
            ui.set_max_width(230.0);
            ui.label(theme::dim("The chosen pieces turn around a joint of their own. A name from here knows how to walk, fly or roll by itself."));
            for names in [["head", "neck", "jaw"], ["arm", "hand", "wing"], ["leg", "shin", "tail"], ["fore", "hind", "ear"], ["wheel", "rotor", "limb"]] {
                ui.horizontal(|ui| for n in names {
                    if theme::press_wide(ui, None, &n.to_uppercase(), Press::Plain, vec2(70.0, 0.0)).clicked() {
                        self.rig(m, n);
                        ui.close();
                    }
                });
            }
        })
    }

    fn part_side(&mut self, ui: &mut egui::Ui, m: &mut Model) {
        let Some(i) = self.model.parts.last().copied().filter(|i| *i < m.parts.len()) else { return };
        let many = self.model.parts.len();
        let was = m.parts[i].clone();
        let mut p = was.clone();
        ui.horizontal(|ui| {
            theme::head(ui, &if many > 1 { format!("{many} PIECES") } else { "THIS PIECE".into() });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if theme::sign(ui, Icon::Cross, "Takes it away (Del)").clicked() {
                    self.cut_part(m);
                }
                if theme::sign(ui, Icon::Plus, "One more beside it (Ctrl+D)").clicked() {
                    self.double_parts(m);
                }
                if m.parts[i].limb.is_empty() {
                    self.hang(ui, "LIMB", m).on_hover_text("Hangs it on a limb: it turns around a joint, and can be moved");
                }
            });
        });
        if self.model.parts.is_empty() || self.model.parts.last() != Some(&i) {
            return;
        }
        ui.push_id(i, |ui| {
            row(ui, "name", "What you call it.", false, |ui| { ui.add(theme::line(&mut p.name, &format!("{:?}", was.form).to_lowercase())); });
            row(ui, "at", "Its middle, in metres.", false, |ui| { three(ui, &mut p.at, 0.01); });
            row(ui, "turn", "Degrees around each axis.", false, |ui| { three(ui, &mut p.turn, 1.0); });
            row(ui, "size", "From side to side, in metres.", false, |ui| { if three(ui, &mut p.size, 0.01) { p.size = p.size.max(Vec3::splat(0.005)); } });
        });
        // What it is made of, at a glance.
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
            for s in STUFFS {
                let on = p.surface == s.surface && p.metal == s.metal && (p.glow > 0.0) == (s.glow > 0.0) && oz_lathe::value::color(s.color).is_some_and(|c| c.distance_squared(p.color) < 1e-5);
                if self.model.boxes.stuff(ui, s, on).clicked() {
                    s.on(&mut p);
                    self.hear.push(Hear::Click(0));
                }
            }
        });
        row(ui, "color", "Its color; and beside it the one it fades to at its top, if you like.", p.fade.is_some(), |ui| {
            ui.horizontal(|ui| {
                theme::color(ui, &mut p.color);
                let mut fades = p.fade.is_some();
                ui.label(theme::dim("TOP"));
                if theme::tick(ui, &mut fades).changed() {
                    p.fade = fades.then_some((p.color * 1.4).min(Vec3::ONE));
                }
                if let Some(f) = &mut p.fade {
                    theme::color(ui, f);
                }
            });
        });
        row(ui, "surface", "What it is made of.", p.surface != "plain", |ui| {
            egui::ComboBox::from_id_salt("surface").selected_text(&p.surface).width(ui.available_width() - 8.0).show_ui(ui, |ui| SURFACES.iter().for_each(|s| { ui.selectable_value(&mut p.surface, s.to_string(), *s); }));
        });
        row(ui, "metal", "Polished: it takes its color from what is around it.", p.metal, |ui| { theme::tick(ui, &mut p.metal); });
        if m.soft > 0.0 {
            row(ui, "hard", "Does not melt into the clay: teeth, buttons, armour.", p.hard, |ui| { theme::tick(ui, &mut p.hard); });
        }
        row(ui, "glow", "How brightly it shines by itself.", p.glow > 0.0, |ui| { ui.add(egui::DragValue::new(&mut p.glow).range(0.0..=12.0).speed(0.05)); });
        theme::section(ui, "FORM", true, |ui| {
            row(ui, "form", "Its form.", false, |ui| {
                egui::ComboBox::from_id_salt("form").selected_text(format!("{:?}", p.form)).width(ui.available_width() - 8.0).show_ui(ui, |ui| for f in Form::ALL {
                    if ui.selectable_label(p.form == f, format!("{f:?}")).clicked() && p.form != f {
                        p.form = f;
                        // (A line made for another form means nothing here.)
                        (p.line, p.curved) = (f.line(), matches!(f, Form::Spun | Form::Tube));
                    }
                });
            });
            let slide = |ui: &mut egui::Ui, v: &mut f32, range: std::ops::RangeInclusive<f32>, step: f64| {
                ui.spacing_mut().slider_width = ui.available_width() - 56.0;
                ui.add(egui::Slider::new(v, range).step_by(step));
            };
            if matches!(p.form, Form::Spun | Form::Outline) {
                row(ui, "line", "The line it is made from: draw your own, or take a ready one.", false, |ui| {
                    if theme::press(ui, Icon::Pen, "DRAW IT", if self.model.board.open { Press::On } else { Press::Plain }).clicked() {
                        self.model.board.open = !self.model.board.open;
                    }
                });
            }
            if p.form == Form::Sheet {
                row(ui, "sprite", "What is on it.", false, |ui| {
                    let mut to = p.sprite.clone();
                    egui::ComboBox::from_id_salt("sprite").selected_text(if to.is_empty() { "none" } else { &to }).width(ui.available_width() - 8.0).show_ui(ui, |ui| self.project.sprites.keys().for_each(|s| { ui.selectable_value(&mut to, s.clone(), s); }));
                    if to != p.sprite {
                        // (Its pixels stay as large as they were.)
                        let tall = |p: &Part| p.look.as_ref().map_or(16, |s| s.size().1) as f32;
                        let pixel = p.size.y / tall(&p);
                        p.look = self.project.sprites.get(&to).cloned().map(Arc::new);
                        if let Some(s) = &p.look {
                            p.size = Vec3::new(s.size().0 as f32 * pixel, s.size().1 as f32 * pixel, p.size.z);
                        }
                        p.sprite = to;
                    }
                });
                let many = p.look.as_ref().map_or(1, |s| s.frames.len());
                if many > 1 {
                    row(ui, "picture", "Which of its pictures. A key of a movement can show another.", p.picture > 0, |ui| { ui.add(egui::DragValue::new(&mut p.picture).range(0..=many as u32 - 1).speed(0.05)); });
                }
                if theme::press(ui, Icon::Pen, if p.sprite.is_empty() { "DRAW IT" } else { "OPEN ITS SPRITE" }, Press::Plain).on_hover_text("Pixels for this sheet, in the place for sprites").clicked() {
                    if p.sprite.is_empty() {
                        p.sprite = self.project.free_name(Shelf::Sprites, if p.name.is_empty() { "sheet" } else { &p.name });
                        self.put(Shelf::Sprites, &p.sprite.clone(), &oz_lathe::assets::Sprite::default());
                    }
                    self.model.go = Some(p.sprite.clone());
                }
            }
            if p.form.lined() {
                row(ui, "curved", "The line runs softly from point to point, not in corners.", false, |ui| { theme::tick(ui, &mut p.curved); });
            }
            if p.form == Form::Tube && row(ui, "thick", "How thick it is, in metres.", false, |ui| slide(ui, &mut p.thick, 0.005..=1.0, 0.005)) { p.thick = 0.12; }
            if p.form.edged() && row(ui, "round", "How round its edges are.", p.round > 0.0, |ui| slide(ui, &mut p.round, 0.0..=1.0, 0.05)) { p.round = 0.0; }
            if p.form != Form::Cone && row(ui, "taper", "How wide its top is against its foot.", p.taper != 1.0, |ui| slide(ui, &mut p.taper, 0.0..=2.5, 0.05)) { p.taper = 1.0; }
            if p.form != Form::Tube {
                if row(ui, "bend", "Bent over to its side, in degrees.", p.bend != 0.0, |ui| slide(ui, &mut p.bend, -270.0..=270.0, 5.0)) { p.bend = 0.0; }
                if row(ui, "twist", "Its top turned against its foot, in degrees.", p.twist != 0.0, |ui| slide(ui, &mut p.twist, -360.0..=360.0, 5.0)) { p.twist = 0.0; }
            }
            row(ui, "hole", "Not a thing but a hole: takes away what is inside of it from the pieces before it in the list.", p.carve, |ui| { theme::tick(ui, &mut p.carve); });
        });
        theme::section(ui, "MORE THAN ONE", p.many > 1 || p.mirror, |ui| {
            row(ui, "both sides", "Stands on the other side as well. What hangs on x_left hangs there on x_right.", p.mirror, |ui| { theme::tick(ui, &mut p.mirror); });
            if row(ui, "many", "How many there are of it, one after another.", p.many > 1, |ui| { ui.add(egui::DragValue::new(&mut p.many).range(1..=MOST_COPIES).speed(0.1)); }) { p.many = 1; }
            ui.horizontal(|ui| {
                if theme::press(ui, None, "IN A ROW", Press::Plain).on_hover_text("One beside the other").clicked() {
                    p.many = p.many.max(4);
                    (p.step, p.swing) = (Vec3::X * p.size.x * 1.25, Vec3::ZERO);
                }
                if theme::press(ui, None, "ALL AROUND", Press::Plain).on_hover_text("In a ring around the middle of the model").clicked() {
                    p.many = p.many.max(6);
                    let axis = p.swing.abs().max_position();
                    (p.step, p.swing) = (Vec3::ZERO, Vec3::ZERO);
                    p.swing[if axis == 0 && was.swing.x == 0.0 { 1 } else { axis }] = 360.0 / p.many as f32;
                }
                if theme::press(ui, None, "STAIR", Press::Plain).on_hover_text("Around and up").clicked() {
                    p.many = p.many.max(10);
                    (p.step, p.swing) = (Vec3::Y * p.size.y * 1.3, Vec3::Y * 24.0);
                }
            });
            if p.many > 1 {
                row(ui, "step", "How far each is from the one before, in metres.", p.step != Vec3::ZERO, |ui| { three(ui, &mut p.step, 0.005); });
                let full = was.many > 1 && (was.swing.abs().max_element() * was.many as f32 - 360.0).abs() < 0.5;
                row(ui, "swing", "How far each is turned around the hub, in degrees.", p.swing != Vec3::ZERO, |ui| { three(ui, &mut p.swing, 0.5); });
                // (All around stays all around, however many they are.)
                if full && p.many != was.many && p.swing == was.swing {
                    p.swing *= was.many as f32 / p.many as f32;
                }
                row(ui, "hub", "The point they are turned around.", p.hub != Vec3::ZERO, |ui| { three(ui, &mut p.hub, 0.01); });
                if row(ui, "grow", "How large each is against the one before.", p.grow != 1.0, |ui| { ui.add(egui::DragValue::new(&mut p.grow).range(0.5..=1.5).speed(0.002)); }) { p.grow = 1.0; }
            }
        });
        row(ui, "limb", "What it moves with.", !p.limb.is_empty(), |ui| {
            egui::ComboBox::from_id_salt("limb").selected_text(if p.limb.is_empty() { "body" } else { &p.limb }).width(ui.available_width() - 8.0).show_ui(ui, |ui| {
                ui.selectable_value(&mut p.limb, String::new(), "body");
                m.limbs.iter().for_each(|l| { ui.selectable_value(&mut p.limb, l.name.clone(), &l.name); });
            });
        });
        if p != was {
            for k in self.model.parts.clone() {
                if k != i {
                    spread(&was, &p, &mut m.parts[k]);
                }
            }
            m.parts[i] = p;
        }
    }

    fn limb_side(&mut self, ui: &mut egui::Ui, m: &mut Model) {
        ui.horizontal(|ui| {
            theme::head(ui, "LIMBS");
            ui.label(theme::dim(m.limbs.len().to_string()));
            let can = !self.model.parts.is_empty();
            ui.add_enabled_ui(can, |ui| {
                self.hang(ui, "HANG IT ON A LIMB", m).on_disabled_hover_text("Choose pieces first");
            });
        });
        if m.limbs.is_empty() {
            ui.label(theme::dim("Choose the pieces of an arm, and hang them on a limb: they turn around its joint."));
            return;
        }
        // As a tree: what hangs from what.
        let mut todo: Vec<(String, usize)> = vec![(String::new(), 0)];
        while let Some((name, deep)) = todo.pop() {
            let mut kids: Vec<String> = m.limbs.iter().filter(|l| l.from == name).map(|l| l.name.clone()).collect();
            kids.sort_by(|a, b| b.cmp(a));
            todo.extend(kids.into_iter().map(|k| (k, deep + 1)));
            ui.horizontal(|ui| {
                ui.add_space(deep as f32 * 12.0);
                let on = self.model.limb.as_ref() == Some(&name);
                if ui.add(egui::Button::selectable(on, (if name.is_empty() { "body" } else { &name }, egui::Atom::grow())).min_size(vec2(ui.available_width(), 18.0))).clicked() {
                    self.model.limb = Some(name.clone());
                    self.model.parts.clear();
                }
            });
        }
        ui.add_space(3.0);
        if moves::can_move(m) && theme::press_wide(ui, Icon::Play, "MAKE IT MOVE", Press::Hot, vec2(ui.available_width(), 26.0)).on_hover_text("Makes it walk, run, jump and more, from the names of its limbs. All of it are ordinary keys you can change.").clicked() {
            self.enliven(m);
        }
        let names: Vec<String> = m.limbs.iter().map(|l| l.name.clone()).collect();
        let Some(i) = self.model.limb.as_ref().and_then(|l| m.limbs.iter().position(|o| o.name == *l)) else { return };
        ui.separator();
        let was = m.limbs[i].name.clone();
        let mut name = was.clone();
        row(ui, "name", "Its name. Those in _left and _right belong together.", false, |ui| { ui.push_id(i, |ui| ui.add(theme::line(&mut name, ""))); });
        if name != was && !name.is_empty() && !names.contains(&name) {
            m.parts.iter_mut().filter(|p| p.limb == was).for_each(|p| p.limb.clone_from(&name));
            m.paint.iter_mut().filter(|p| p.limb == was).for_each(|p| p.limb.clone_from(&name));
            m.limbs.iter_mut().filter(|l| l.from == was).for_each(|l| l.from.clone_from(&name));
            m.clips.iter_mut().flat_map(|c| &mut c.keys).filter(|k| k.limb == was).for_each(|k| k.limb.clone_from(&name));
            m.limbs[i].name.clone_from(&name);
            self.model.limb = Some(name);
        }
        let had = m.limbs[i].joint;
        row(ui, "joint", "The point it turns around.", false, |ui| { three(ui, &mut m.limbs[i].joint, 0.01); });
        if had != m.limbs[i].joint {
            self.pair_joint(m, i);
        }
        // (Never from what hangs from it: that would go round in a ring.)
        let hold: Vec<&String> = names.iter().filter(|n| !m.hangs(n, &m.limbs[i].name)).collect();
        let l = &mut m.limbs[i];
        row(ui, "hangs from", "The limb it hangs from.", false, |ui| {
            egui::ComboBox::from_id_salt("from").selected_text(if l.from.is_empty() { "body" } else { &l.from }).width(ui.available_width() - 8.0).show_ui(ui, |ui| {
                ui.selectable_value(&mut l.from, String::new(), "body");
                hold.iter().for_each(|n| { ui.selectable_value(&mut l.from, (*n).clone(), *n); });
            });
        });
        let (mine, other, joint, from) = (l.name.clone(), across(&l.name), l.joint, across(&l.from));
        ui.horizontal(|ui| {
            if other != mine && !names.contains(&other) && theme::press(ui, Icon::Plus, &other.to_uppercase(), Press::Plain).on_hover_text("The same on the other side").clicked() {
                m.limbs.push(Limb { name: other, from, joint: joint * Vec3::new(-1.0, 1.0, 1.0) });
            }
            if theme::press(ui, None, "ITS PIECES", Press::Plain).on_hover_text("Chooses all pieces that hang on it").clicked() {
                self.model.parts = (0..m.parts.len()).filter(|k| m.parts[*k].limb == mine).collect();
                self.model.limb = None;
            }
            if theme::press(ui, Icon::Cross, "REMOVE", Press::Quiet).clicked() {
                self.cut_part(m);
            }
        });
    }
    /// Its joint has moved: that of the other side goes along.
    pub(super) fn pair_joint(&self, m: &mut Model, i: usize) {
        let (mine, other, joint) = (m.limbs[i].name.clone(), across(&m.limbs[i].name), m.limbs[i].joint);
        if self.model.both && let Some(o) = m.limbs.iter_mut().find(|l| l.name == other && l.name != mine) {
            o.joint = joint * Vec3::new(-1.0, 1.0, 1.0);
        }
    }

    /// The boxes that lie over the view: ready parts, and the board for lines.
    pub(super) fn model_boxes(&mut self, ui: &mut egui::Ui, m: &mut Model) {
        if self.model.kit {
            let size = vec2(286.0, (self.pane.height() - 20.0).min(560.0));
            egui::Window::new("READY PARTS").id("kit".into()).open(&mut self.model.kit).collapsible(false).resizable(false).fixed_size(size).default_pos(self.pane.left_top() + vec2(10.0, 10.0)).show(ui.ctx(), |ui| {
                ui.label(theme::dim("DRAG ONE ONTO THE MODEL. ARMS, LEGS AND WHEELS COME IN PAIRS, WITH THEIR JOINTS."));
                egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                    for d in kit::KIT {
                        theme::head(ui, d.name);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                            for p in d.pieces {
                                let r = self.model.boxes.piece(ui, p);
                                if r.drag_started() || r.clicked() {
                                    self.model.carry = Some(Carry::Kit(p));
                                }
                            }
                        });
                    }
                });
            });
        }
        let one = self.model.parts.last().copied().filter(|i| m.parts.get(*i).is_some_and(|p| matches!(p.form, Form::Spun | Form::Outline)));
        if let Some(i) = one {
            let at = self.pane.right_top() + vec2(-300.0, 10.0);
            self.model.board.show(ui.ctx(), at, &mut m.parts[i]);
        }
    }
}

/// What was changed of one piece is changed of another too; the rest stays as it is.
fn spread(was: &Part, now: &Part, to: &mut Part) {
    macro_rules! same { ($($f:ident)*) => { $(if was.$f != now.$f { to.$f = now.$f.clone(); })* } }
    same!(color surface glow metal hard fade round taper bend twist carve mirror limb thick curved many step swing hub grow name);
    // (These go along by as much.)
    (to.at, to.turn) = (to.at + now.at - was.at, to.turn + now.turn - was.turn);
    to.size = (to.size * now.size / was.size.max(Vec3::splat(1e-4))).max(Vec3::splat(0.005));
}

pub(super) fn round(v: Vec3) -> Vec3 {
    (v * 1000.0).round() / 1000.0 + Vec3::ZERO
}

impl Desk {
    /// The view of the model turned and brought near by a controller.
    pub(super) fn turn_model(&mut self, by: glam::Vec2, near: f32) {
        let o = self.model.orbit.get_or_insert(START);
        o.spin(by);
        o.zoom(near);
    }
    /// The small picture of a model for a list.
    pub(super) fn face_of(&mut self, ui: &egui::Ui, name: &str) -> Option<egui::TextureId> {
        let m = self.project.models.get(name)?;
        self.model.boxes.model(ui.ctx(), name, m)
    }
}

/// One of a few whole models to begin with.
pub(super) fn starters(ui: &mut egui::Ui, boxes: &mut boxes::Boxes, chosen: &mut usize) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        for (i, (name, make)) in kit::STARTERS.iter().enumerate() {
            if boxes.starter(ui, name, *make, *chosen == i).clicked() {
                *chosen = i;
            }
        }
    });
    ui.label(RichText::new("EVERY PIECE CAN BE CHANGED AFTERWARDS").size(11.0).color(HOT));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_changed_of_one_is_changed_of_all_and_nothing_else() {
        let was = Part::new(Form::Block, [0.0; 3], [1.0; 3], "red");
        let mut other = Part::new(Form::Ball, [5.0, 0.0, 0.0], [2.0; 3], "blue");
        let now = Part { at: Vec3::Y, metal: true, size: Vec3::new(2.0, 1.0, 1.0), ..was.clone() };
        spread(&was, &now, &mut other);
        assert_eq!((other.at, other.size, other.metal, other.form), (Vec3::new(5.0, 1.0, 0.0), Vec3::new(4.0, 2.0, 2.0), true, Form::Ball));
        assert_eq!(Some(other.color), oz_lathe::value::color("blue"));
    }
}
