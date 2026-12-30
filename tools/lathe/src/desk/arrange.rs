//! Putting many things in order: choosing with a frame, pulling things over the ground, in line,
//! evenly apart, together in a group, again and again, and strewn about with a brush.

use super::{Desk, Hear, gizmo::{Lens, edges}, icons::{self, Icon}, theme::{self, HOT, Press}, view::{bounds, tidy}};
use bevy_egui::egui::{self, Key as K, Modifiers as M, PointerButton as B, Pos2, Rect, Stroke, vec2};
use glam::{Quat, Vec3};
use oz_core::rng::Rng;
use oz_lathe::{
    doc::Shelf,
    edit::Edit,
    kinds::{Group, Kind},
    scene::{Id, Node, Place, Scene, Spot, degrees},
};
use std::{collections::{BTreeMap, BTreeSet}, f32::consts::TAU};

/// What the hand is about to do with several things.
#[derive(Default)]
pub struct Arrange {
    /// Where a frame was begun.
    frame: Option<Pos2>,
    carry: Option<Carry>,
    /// The button went down beside the handles.
    pub free: bool,
    /// The box that makes more of what is chosen.
    repeat: Option<Repeat>,
    /// The brush that strews things about.
    pub scatter: Option<Scatter>,
}

/// Things that are pulled over the ground.
struct Carry {
    /// Where the foot of what was taken stood, and how far from the hand it is on the screen.
    from: Vec3,
    off: egui::Vec2,
    was: Vec<(Id, Spot)>,
}

/// How the copies stand.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    Line,
    Grid,
    Ring,
}

/// More of the same.
#[derive(Clone, Copy)]
struct Repeat {
    way: Way,
    /// How many, the first one too; for a grid along each axis.
    many: [u32; 3],
    step: Vec3,
    /// How far each is turned against the one before.
    turn: f32,
    wide: f32,
    /// In a ring they are turned with it.
    face: bool,
    ground: bool,
}

/// No more copies than this at once.
const MOST: usize = 600;

/// Where the copies of one thing stand, without itself.
fn copies(r: &Repeat, at: Spot) -> Vec<Spot> {
    let around = |by: f32| Quat::from_rotation_y(by);
    let n = r.many.map(|m| m.max(1) as usize);
    match r.way {
        Way::Line => (1..n[0].min(MOST)).map(|i| Spot { at: at.at + r.step * i as f32, turn: around((r.turn * i as f32).to_radians()) * at.turn, ..at }).collect(),
        Way::Grid => (0..n[0] * n[1] * n[2]).skip(1).take(MOST).map(|i| {
            let (x, y, z) = (i % n[0], i / n[0] / n[2], i / n[0] % n[2]);
            Spot { at: at.at + r.step * Vec3::new(x as f32, y as f32, z as f32), turn: around((r.turn * i as f32).to_radians()) * at.turn, ..at }
        }).collect(),
        Way::Ring => {
            // What is there is the first of the ring, and its middle is behind it.
            let middle = at.at + Vec3::X * r.wide;
            (1..n[0].min(MOST)).map(|i| {
                let q = around(-(i as f32) / n[0] as f32 * TAU);
                Spot { at: middle + q * (at.at - middle), turn: if r.face { q * at.turn } else { at.turn }, ..at }
            }).collect()
        }
    }
}

/// A brush that strews things about.
pub struct Scatter {
    what: BTreeSet<(Shelf, String)>,
    /// How wide it is, in metres.
    wide: f32,
    /// How many a dab brings at most.
    many: u32,
    /// How far each is from the next at least, in metres.
    apart: f32,
    small: f32,
    large: f32,
    /// They lean with the slope.
    lean: bool,
    rub: bool,
    /// The group they go into.
    into: Id,
    last: Option<Vec3>,
    rng: Rng,
}

/// Steeper than this nothing stands: the upward part of the ground's direction.
const STEEP: f32 = 0.55;

/// Turned so that forward, which is -z, goes that way.
fn facing(way: Vec3, up: Vec3) -> Quat {
    let side = way.cross(up).normalize_or(Vec3::X);
    Quat::from_mat3(&glam::Mat3::from_cols(side, side.cross(way), -way))
}

/// A node so that it stands at a place of the world.
fn placed(scene: &Scene, n: &Node, under: Id, to: Spot) -> Node {
    let on = scene.spot(under);
    let full = |v: Vec3| v.map(|k| if k.abs() < 1e-4 { 1e-4_f32.copysign(k) } else { k });
    Node { parent: under, place: Place { at: tidy(on.inward(to.at)), turn: tidy(degrees(on.turn.inverse() * to.turn)), size: tidy(to.size / full(on.size)) }, ..n.clone() }
}

impl Desk {
    /// The numbers in the stage of a node and of all that is in it.
    fn insides(&self, id: Id) -> Vec<Id> {
        let Some((_, _, stage)) = &self.stage else { return Vec::new() };
        let Some(own) = stage.lives.iter().find(|(_, l)| l.from.1 == id && *l.from.0 == *self.scene).map(|l| *l.0) else { return Vec::new() };
        stage.lives.keys().copied().filter(|k| {
            let mut k = *k;
            while k != own {
                match stage.lives.get(&k) {
                    Some(l) if l.node.parent != 0 => k = l.node.parent,
                    _ => return false,
                }
            }
            true
        }).collect()
    }
    /// The corners of all there is to see of a node and what is in it, in the world.
    pub(super) fn reach(&self, id: Id) -> Option<(Vec3, Vec3)> {
        let (_, _, stage) = self.stage.as_ref()?;
        let all: Vec<_> = self.insides(id).into_iter().filter_map(|i| stage.lives.get(&i)).collect();
        let plain = |k: Kind| !matches!(k, Kind::Group | Kind::Scene | Kind::Sky | Kind::Lamp | Kind::Camera | Kind::Zone) && !k.flat();
        // (Of a tree that is only a sign, the sign.)
        let seen: Vec<_> = if all.iter().any(|l| plain(l.node.kind)) { all.into_iter().filter(|l| plain(l.node.kind)).collect() } else { all };
        let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
        for l in seen {
            let (a, b) = bounds(l, &self.project);
            for (p, q) in edges(a, b) {
                for c in [p, q].map(|c| l.spot.point(c)) {
                    (low, high) = (low.min(c), high.max(c));
                }
            }
        }
        (low.x <= high.x).then_some((low, high))
    }
    /// Whether it, or what it stands in, is fastened.
    pub(super) fn fast(&self, id: Id) -> bool {
        let Some(s) = self.sheet() else { return false };
        let mut at = s.node(id);
        while let Some(n) = at {
            if n.locked {
                return true;
            }
            at = s.node(n.parent);
        }
        false
    }
    /// Those chosen that may be moved, and where they are.
    fn movable(&self) -> Vec<(Id, Spot)> {
        let Some(s) = self.sheet() else { return Vec::new() };
        let top = s.top().map_or(0, |t| t.id);
        self.roots().into_iter().filter(|r| *r != top && !self.fast(*r)).map(|r| (r, s.spot(r))).collect()
    }
    fn settle_down(&mut self, to: Vec<(Id, Spot)>) {
        let Some(s) = self.sheet().cloned() else { return };
        let edits: Vec<Edit> = to.into_iter().filter_map(|(id, spot)| {
            let n = s.node(id)?;
            let new = placed(&s, n, n.parent, spot);
            (new != *n).then(|| Edit::Node { scene: self.scene.clone(), node: Box::new(new), before: None })
        }).collect();
        self.edit(edits);
    }
    /// What is changed about each of those chosen.
    fn each(&mut self, change: impl Fn(&mut Node)) {
        let Some(s) = self.sheet() else { return };
        let edits = self.roots().into_iter().filter_map(|r| {
            let mut n = s.node(r)?.clone();
            change(&mut n);
            Some(Edit::Node { scene: self.scene.clone(), node: Box::new(n), before: None })
        }).collect();
        self.edit(edits);
    }

    // ---- In order ----

    /// In line with the one chosen last: `side` is 0 for the lower ends, 0.5 the middles, 1 the
    /// upper ends.
    pub(super) fn align(&mut self, axis: usize, side: f32) {
        let all = self.movable();
        let Some((low, high)) = self.chosen.last().and_then(|l| self.reach(*l)) else { return };
        if all.len() < 2 {
            return self.say("CHOOSE SEVERAL FIRST. THE LAST ONE STAYS", true);
        }
        let want = low[axis] + (high[axis] - low[axis]) * side;
        let to = all.into_iter().filter_map(|(id, mut s)| {
            let (a, b) = self.reach(id)?;
            s.at[axis] += want - (a[axis] + (b[axis] - a[axis]) * side);
            Some((id, s))
        }).collect();
        self.settle_down(to);
    }
    /// The same distance from each to the next, between the first and the last.
    pub(super) fn even_out(&mut self, axis: usize) {
        let mut all: Vec<(Id, Spot, f32)> = self.movable().into_iter().filter_map(|(id, s)| self.reach(id).map(|r| (id, s, (r.0[axis] + r.1[axis]) * 0.5))).collect();
        if all.len() < 3 {
            return self.say("CHOOSE THREE OR MORE", true);
        }
        all.sort_by(|a, b| a.2.total_cmp(&b.2));
        let (first, step) = (all[0].2, (all[all.len() - 1].2 - all[0].2) / (all.len() - 1) as f32);
        self.settle_down(all.into_iter().enumerate().map(|(i, (id, mut s, at))| {
            s.at[axis] += first + step * i as f32 - at;
            (id, s)
        }).collect());
    }
    /// Down to what is under it.
    pub(super) fn drop_down(&mut self) {
        /// How far down it is looked for ground, in metres.
        const DEEP: f32 = 500.0;
        let all = self.movable();
        let own: Vec<Id> = all.iter().flat_map(|a| self.insides(a.0)).collect();
        let Some((_, _, stage)) = &self.stage else { return };
        let to: Vec<_> = all.into_iter().filter_map(|(id, mut s)| {
            let (a, b) = self.reach(id)?;
            let from = ((a + b) * 0.5).with_y(b.y);
            let ground = stage.ray(from, Vec3::NEG_Y, DEEP, &own, None).map_or(0.0, |h| from.y - h.1);
            s.at.y += ground - a.y;
            Some((id, s))
        }).collect();
        self.settle_down(to);
    }
    /// All that is chosen goes into a new group.
    pub(super) fn group(&mut self) {
        let Some(s) = self.sheet().cloned() else { return };
        let all = self.movable();
        let Some(under) = all.last().and_then(|a| s.node(a.0)).map(|n| n.parent) else { return self.say("CHOOSE SOMETHING FIRST", true) };
        let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
        for (id, spot) in &all {
            let (a, b) = self.reach(*id).unwrap_or((spot.at, spot.at));
            (low, high) = (low.min(a), high.max(b));
        }
        let id = s.free();
        let mut g = placed(&s, &Node::new(Kind::Group, s.free_name(under, "Group")), under, Spot { at: ((low + high) * 0.5).with_y(low.y), ..Spot::default() });
        g.id = id;
        let mut with = s.clone();
        with.nodes.push(g.clone());
        let edit = |n: Node| Edit::Node { scene: self.scene.clone(), node: Box::new(n), before: None };
        let mut edits = vec![edit(g)];
        edits.extend(all.iter().filter_map(|(k, spot)| Some(edit(placed(&with, s.node(*k)?, id, *spot)))));
        self.edit(edits);
        self.chosen = vec![id];
        self.hear.push(Hear::Click(1));
    }
    /// What is in the chosen groups comes out, and they go.
    pub(super) fn ungroup(&mut self) {
        let Some(s) = self.sheet().cloned() else { return };
        let mut edits = Vec::new();
        let mut out = Vec::new();
        for (g, _) in self.movable().into_iter().filter(|g| s.node(g.0).is_some_and(|n| n.kind == Kind::Group)) {
            let under = s.node(g).map_or(0, |n| n.parent);
            for k in s.kids(g) {
                edits.push(Edit::Node { scene: self.scene.clone(), node: Box::new(placed(&s, k, under, s.spot(k.id))), before: None });
                out.push(k.id);
            }
            edits.push(Edit::Cut { scene: self.scene.clone(), id: g });
        }
        if edits.is_empty() {
            return self.say("CHOOSE A GROUP", true);
        }
        self.edit(edits);
        self.chosen = out;
    }
    /// Each is turned any way, and a little larger or smaller.
    pub(super) fn mix_up(&mut self) {
        const MORE: f32 = 0.18;
        let mut r = Rng::new((self.clock * 1000.0) as u64);
        let to = self.movable().into_iter().map(|(id, mut s)| {
            s.turn = Quat::from_rotation_y(r.range(0.0, TAU)) * s.turn;
            s.size *= r.range(1.0 - MORE, 1.0 + MORE);
            (id, s)
        }).collect();
        self.settle_down(to);
    }
    /// What is chosen last stands where one looks from: for cameras above all.
    pub(super) fn where_i_look(&mut self) {
        let Some((id, s)) = self.movable().pop() else { return };
        let v = self.orbit.sight();
        self.settle_down(vec![(id, Spot { at: v.at, turn: v.turn, ..s })]);
    }
    /// All of them but the last look at the last.
    pub(super) fn face_last(&mut self) {
        let mut all = self.movable();
        let Some((_, last)) = all.pop().filter(|_| !all.is_empty()) else { return self.say("CHOOSE SEVERAL FIRST. ALL WILL LOOK AT THE LAST ONE", true) };
        self.settle_down(all.into_iter().map(|(id, s)| {
            let way = last.at - s.at;
            let up = if way.normalize_or_zero().y.abs() > 0.99 { Vec3::Z } else { Vec3::Y };
            (id, if way.length() < 1e-3 { s } else { Spot { turn: facing(way.normalize(), up), ..s } })
        }).collect());
    }
    pub(super) fn hide_or_show(&mut self) {
        let shown = self.node().is_some_and(|n| !n.hidden);
        self.each(|n| n.hidden = shown);
    }
    pub(super) fn lock_or_not(&mut self) {
        let free = self.node().is_some_and(|n| !n.locked);
        self.each(|n| n.locked = free);
        self.say(if free { "FASTENED. THE VIEW DOES NOT TAKE HOLD OF IT NOW" } else { "FREE AGAIN" }, false);
    }
    /// Opens the box that makes more of what is chosen.
    pub(super) fn repeat(&mut self) {
        let Some((low, high)) = self.movable().last().and_then(|m| self.reach(m.0)) else { return self.say("CHOOSE SOMETHING FIRST", true) };
        let size = ((high - low) * 4.0).ceil() / 4.0;
        self.arrange.repeat = Some(Repeat { way: Way::Line, many: [5, 1, 5], step: size.max(Vec3::splat(0.25)) * Vec3::X, turn: 0.0, wide: size.x.max(1.0) * 3.0, face: true, ground: false });
    }
    /// Takes the brush in hand.
    pub(super) fn begin_scatter(&mut self) {
        let of = |n: &Node| match n.kind {
            Kind::Model => Some((Shelf::Models, n.text("model"))),
            Kind::Scene => Some((Shelf::Scenes, n.text("scene"))),
            _ => None,
        };
        let mut what: BTreeSet<_> = self.chosen.iter().filter_map(|c| self.sheet()?.node(*c)).filter_map(of).collect();
        if what.is_empty() {
            what.extend(self.project.models.keys().next().map(|m| (Shelf::Models, m.clone())));
        }
        let into = self.node().filter(|n| n.kind == Kind::Group && n.parent != 0).map_or(0, |n| n.id);
        self.arrange.scatter = Some(Scatter { what, wide: 3.0, many: 4, apart: 1.0, small: 0.8, large: 1.25, lean: false, rub: false, into, last: None, rng: Rng::new((self.clock * 977.0) as u64 + 5) });
        self.chosen.clear();
    }

    /// The list of all this, above the view.
    pub(super) fn arrange_menu(&mut self, ui: &mut egui::Ui) {
        ui.set_width(300.0);
        ui.label(theme::dim("IN LINE WITH THE LAST ONE CHOSEN"));
        for (axis, word, sides) in [(0, "X", ["LEFT", "MIDDLE", "RIGHT"]), (1, "Y", ["BOTTOM", "MIDDLE", "TOP"]), (2, "Z", ["BACK", "MIDDLE", "FRONT"])] {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(word).color(theme::AXES[axis]).font(theme::heavy(12.0)));
                for (side, name) in [0.0, 0.5, 1.0].into_iter().zip(sides) {
                    if theme::press(ui, None, name, Press::Quiet).clicked() {
                        self.align(axis, side);
                    }
                }
                if theme::press(ui, Icon::Both, "SPREAD", Press::Quiet).on_hover_text("The same distance from each to the next").clicked() {
                    self.even_out(axis);
                }
            });
        }
        ui.separator();
        let mut done = false;
        let deeds: &[(Icon, &str, &str, &str, fn(&mut Desk))] = &[
            (Icon::Down, "DROP TO THE GROUND", "End", "Down to what is under it", Desk::drop_down),
            (Icon::Kind(Kind::Group), "GROUP", "Ctrl+G", "All that is chosen goes into a new group", Desk::group),
            (Icon::Out, "OUT OF THE GROUP", "Ctrl+Shift+G", "What is in it comes out, and the group goes", Desk::ungroup),
            (Icon::Plus, "REPEAT...", "", "More of it: in a line, a grid or a ring", Desk::repeat),
            (Icon::Brush, "STREW ABOUT...", "", "A brush for trees, stones and grass", Desk::begin_scatter),
            (Icon::Dice, "MIX UP", "", "Each is turned any way, and a little larger or smaller", Desk::mix_up),
            (Icon::Eye, "LOOK AT THE LAST ONE", "", "Turns lamps, cameras and people towards the one chosen last", Desk::face_last),
            (Icon::Kind(Kind::Camera), "PUT IT WHERE I LOOK FROM", "", "For cameras: what you see now is what it sees", Desk::where_i_look),
            (Icon::Shut, "HIDE OR SHOW", "H", "Not drawn, and nothing in it either", Desk::hide_or_show),
            (Icon::Lock, "FASTEN OR FREE", "L", "What is fastened cannot be taken by accident in the view", Desk::lock_or_not),
        ];
        for (icon, word, key, about, deed) in deeds {
            let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), egui::Sense::click());
            let ink = if r.hovered() { HOT } else { theme::INK };
            if r.hovered() {
                ui.painter().rect_filled(rect, theme::ROUND, theme::OVER);
            }
            icons::draw(ui.painter(), *icon, rect.left_center() + vec2(12.0, 0.0), 14.0, ink);
            ui.painter().text(rect.left_center() + vec2(28.0, 0.0), egui::Align2::LEFT_CENTER, word, egui::FontId::proportional(13.0), ink);
            ui.painter().text(rect.right_center() - vec2(6.0, 0.0), egui::Align2::RIGHT_CENTER, key, egui::FontId::proportional(11.5), theme::DIM);
            if r.on_hover_text(*about).clicked() {
                deed(self);
                done = true;
            }
        }
        if done {
            ui.close();
        }
    }
    /// The keys for it.
    pub(super) fn arrange_keys(&mut self, ctx: &egui::Context) {
        let hit = |m, k| ctx.input_mut(|i| i.consume_key(m, k));
        if hit(M::COMMAND | M::SHIFT, K::G) {
            self.ungroup();
        } else if hit(M::COMMAND, K::G) {
            self.group();
        }
        if hit(M::NONE, K::End) {
            self.drop_down();
        }
        if hit(M::NONE, K::H) {
            self.hide_or_show();
        }
        if hit(M::NONE, K::B) {
            self.screen.on = !self.screen.on;
        }
        if hit(M::NONE, K::L) {
            self.lock_or_not();
        }
        if !self.boxed && hit(M::NONE, K::Escape) {
            if self.arrange.scatter.take().is_none() && self.arrange.repeat.take().is_none() {
                self.chosen.clear();
            }
        }
    }

    // ---- With the hand ----

    /// A frame around several, or what is chosen pulled over the ground. True while that goes on.
    pub(super) fn pull_or_frame(&mut self, ui: &egui::Ui, painter: &egui::Painter, lens: &Lens, r: &egui::Response, hand: Option<Pos2>) -> bool {
        let (origin, down, mods) = ui.input(|i| (i.pointer.press_origin(), i.pointer.primary_down(), i.modifiers));
        if r.drag_started_by(B::Primary) && !mods.alt && let Some(p) = origin {
            let taken = self.under(lens, p).filter(|id| self.roots().iter().any(|c| self.sheet().is_some_and(|s| s.within(*id, *c))));
            let was = self.movable();
            // (It is its foot that goes over the ground, wherever it was taken.)
            let foot = taken.and_then(|t| self.roots().into_iter().find(|c| self.sheet().is_some_and(|s| s.within(t, *c)))).and_then(|c| self.reach(c)).map(|(a, b)| ((a + b) * 0.5).with_y(a.y));
            match foot.and_then(|f| Some((f, lens.spot(f)? - p))) {
                Some((from, off)) if !was.is_empty() && !mods.shift => self.arrange.carry = Some(Carry { from, off, was }),
                _ => self.arrange.frame = Some(p),
            }
        }
        if let Some(c) = &self.arrange.carry && let Some(p) = hand.or(origin) {
            let own: Vec<Id> = c.was.iter().flat_map(|w| self.insides(w.0)).collect();
            if let Some(to) = self.ground_but(p + c.off, &own) {
                let mut by = to - c.from;
                if self.sideways() {
                    by.z = 0.0;
                }
                if self.gizmo.snap != mods.command {
                    // (The one chosen last stands on the net, the others keep their distance.)
                    let (step, at) = (self.gizmo.step, c.was.last().map_or(Vec3::ZERO, |w| w.1.at));
                    let even = ((at + by) / step).round() * step - at;
                    by = if self.sideways() { even } else { even.with_y(by.y) };
                }
                let to = c.was.iter().map(|(id, s)| (*id, Spot { at: s.at + by, ..*s })).collect();
                self.settle_down(to);
            }
            if !down {
                self.arrange.carry = None;
            }
            return true;
        }
        let Some(from) = self.arrange.frame else { return false };
        let to = hand.or(ui.input(|i| i.pointer.latest_pos())).unwrap_or(from);
        let frame = Rect::from_two_pos(from, to);
        painter.rect(frame, 2.0, HOT.gamma_multiply(0.10), Stroke::new(1.5, HOT), egui::StrokeKind::Inside);
        if !down {
            self.arrange.frame = None;
            if frame.width().max(frame.height()) > 4.0 {
                self.choose_in(lens, frame, mods.shift || mods.command);
            }
        }
        true
    }
    /// Chooses all that are in a frame, or most of them is: not the ground they stand on.
    fn choose_in(&mut self, lens: &Lens, frame: Rect, more: bool) {
        let Some((_, _, stage)) = &self.stage else { return };
        let mut found: Vec<Id> = stage.lives.values().filter(|l| *l.from.0 == *self.scene && !l.node.hidden && !l.node.kind.flat() && !matches!(l.node.kind, Kind::Group | Kind::Sky | Kind::Land | Kind::Grid) && l.node.kind.facts().group != Group::Screen).filter(|l| {
            let (a, b) = bounds(l, &self.project);
            // (Every corner ends three edges.)
            const MOST_OF_IT: usize = 5 * 3;
            let inside = edges(a, b).iter().flat_map(|e| [e.0, e.1]).filter(|c| lens.spot(l.spot.point(*c)).is_some_and(|p| frame.contains(p))).count();
            inside >= MOST_OF_IT
        }).map(|l| l.from.1).collect();
        found.sort_unstable();
        found.retain(|f| !self.fast(*f));
        let Some(s) = self.sheet() else { return };
        // What stands in another that is found comes with it anyway.
        let top = s.top().map_or(0, |t| t.id);
        let whole: Vec<Id> = found.iter().copied().filter(|f| *f != top && !found.iter().any(|o| o != f && *o != top && s.within(*f, *o))).collect();
        if !more {
            self.chosen.clear();
        }
        for id in whole {
            if !self.chosen.contains(&id) {
                self.chosen.push(id);
            }
        }
        self.hear.push(Hear::Click(0));
    }

    // ---- More of it ----

    pub(super) fn repeat_box(&mut self, ui: &egui::Ui, painter: &egui::Painter, lens: &Lens) {
        let Some(mut r) = self.arrange.repeat else { return };
        let Some(s) = self.sheet().cloned() else { return };
        let all = self.movable();
        if all.is_empty() {
            self.arrange.repeat = None;
            return;
        }
        let own: Vec<Id> = all.iter().flat_map(|a| self.insides(a.0)).collect();
        // Where they will be: seen before they are made.
        let mut to: Vec<(Id, Vec<Spot>)> = Vec::new();
        for (id, at) in &all {
            let Some((low, high)) = self.reach(*id) else { continue };
            let mut spots = copies(&r, *at);
            if r.ground && let Some((_, _, stage)) = &self.stage {
                for q in &mut spots {
                    let from = q.at.with_y(at.at.y + 100.0);
                    if let Some(h) = stage.ray(from, Vec3::NEG_Y, 300.0, &own, None) {
                        q.at.y = from.y - h.1 + (at.at.y - low.y);
                    }
                }
            }
            let inward = |c: Vec3| at.inward(c);
            for q in &spots {
                for (a, b) in edges(low, high) {
                    if let (Some(a), Some(b)) = (lens.spot(q.point(inward(a))), lens.spot(q.point(inward(b)))) {
                        painter.line_segment([a, b], Stroke::new(1.0, HOT.gamma_multiply(0.7)));
                    }
                }
            }
            to.push((*id, spots));
        }
        let many: usize = to.iter().map(|t| t.1.len()).sum();
        let (mut open, mut make) = (true, false);
        egui::Window::new("REPEAT").open(&mut open).collapsible(false).resizable(false).default_pos(self.pane.left_top() + vec2(12.0, 12.0)).show(ui.ctx(), |ui| {
            ui.horizontal(|ui| {
                for (w, word) in [(Way::Line, "LINE"), (Way::Grid, "GRID"), (Way::Ring, "RING")] {
                    if theme::tool(ui, r.way == w, None, word).clicked() {
                        r.way = w;
                        if w == Way::Grid {
                            r.step = r.step.max(Vec3::splat(r.step.max_element()));
                        }
                    }
                }
            });
            fn drag(v: &mut f32) -> egui::DragValue<'_> {
                egui::DragValue::new(v).speed(0.05).max_decimals(2)
            }
            egui::Grid::new("repeat").num_columns(4).spacing(vec2(8.0, 6.0)).show(ui, |ui| {
                ui.label("HOW MANY");
                for i in if r.way == Way::Grid { 0..3 } else { 0..1 } {
                    ui.add(egui::DragValue::new(&mut r.many[i]).range(1..=100).speed(0.1));
                }
                ui.end_row();
                if r.way == Way::Ring {
                    ui.label("RADIUS");
                    ui.add(drag(&mut r.wide).range(0.1..=200.0).suffix(" m"));
                    ui.end_row();
                    ui.label("TURN WITH IT");
                    theme::tick(ui, &mut r.face);
                } else {
                    ui.label("STEP");
                    for i in 0..3 {
                        ui.add(drag(&mut r.step[i]).suffix(" m"));
                    }
                    ui.end_row();
                    ui.label("EACH TURNED");
                    ui.add(egui::DragValue::new(&mut r.turn).speed(1.0).suffix(" deg"));
                }
                ui.end_row();
                ui.label("ON THE GROUND");
                theme::tick(ui, &mut r.ground);
                ui.end_row();
            });
            ui.horizontal(|ui| {
                make = theme::press(ui, Icon::Plus, &format!("MAKE {many}"), Press::Hot).clicked();
                ui.label(theme::dim("SHOWN AS LINES UNTIL THEN"));
            });
        });
        self.arrange.repeat = (open && !make).then_some(r);
        if make {
            let mut new = Vec::new();
            for (id, spots) in to {
                let Some(root) = s.node(id) else { continue };
                let rest: Vec<Node> = s.branch(id).iter().filter(|k| **k != id).filter_map(|k| s.node(*k).cloned()).collect();
                new.extend(spots.into_iter().map(|q| (std::iter::once(placed(&s, root, root.parent, q)).chain(rest.iter().cloned()).collect(), root.parent)));
            }
            self.plant_all(new);
            self.hear.push(Hear::Click(1));
        }
    }

    // ---- Strewn about ----

    /// The brush: its box, its ring on the ground, and what it does. True while it is in hand.
    pub(super) fn scatter(&mut self, ui: &egui::Ui, painter: &egui::Painter, lens: &Lens, r: &egui::Response, hand: Option<Pos2>) -> bool {
        let Some(mut b) = self.arrange.scatter.take() else { return false };
        let mut done = false;
        egui::Area::new("strew".into()).fixed_pos(self.pane.left_top() + vec2(8.0, 8.0)).show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_width(250.0);
                theme::head(ui, "STREW ABOUT");
                egui::ScrollArea::vertical().max_height(150.0).show(ui, |ui| ui.horizontal_wrapped(|ui| {
                    for shelf in [Shelf::Models, Shelf::Scenes] {
                        for name in self.project.names(shelf).into_iter().filter(|n| shelf != Shelf::Scenes || *n != self.scene) {
                            let key = (shelf, name);
                            if theme::tool(ui, b.what.contains(&key), Icon::Shelf(shelf), &key.1).clicked() && !b.what.remove(&key) {
                                b.what.insert(key);
                            }
                        }
                    }
                }));
                ui.separator();
                egui::Grid::new("strewn").num_columns(2).spacing(vec2(10.0, 5.0)).show(ui, |ui| {
                    let slide = |ui: &mut egui::Ui, word: &str, about: &str, v: &mut f32, range: std::ops::RangeInclusive<f32>, end: &str| {
                        ui.label(word).on_hover_text(about);
                        ui.add(egui::Slider::new(v, range).logarithmic(true).max_decimals(2).suffix(end));
                        ui.end_row();
                    };
                    slide(ui, "WIDTH", "How far the brush reaches", &mut b.wide, 0.25..=30.0, " m");
                    slide(ui, "APART", "How far each is from the next at least", &mut b.apart, 0.05..=15.0, " m");
                    slide(ui, "SMALLEST", "The size of each is somewhere between", &mut b.small, 0.1..=5.0, "");
                    slide(ui, "LARGEST", "The size of each is somewhere between", &mut b.large, 0.1..=5.0, "");
                    ui.label("AT ONCE");
                    ui.add(egui::Slider::new(&mut b.many, 1..=30));
                    ui.end_row();
                    ui.label("LEAN WITH THE SLOPE");
                    theme::tick(ui, &mut b.lean);
                    ui.end_row();
                });
                ui.horizontal(|ui| {
                    if theme::tool(ui, b.rub, Icon::Cross, "RUB OUT").on_hover_text("Or hold Shift").clicked() {
                        b.rub = !b.rub;
                    }
                    done = theme::press(ui, None, "DONE  (ESC)", Press::Hot).clicked();
                });
            });
        });
        if done {
            return true;
        }
        let (down, shift, pressed) = ui.input(|i| (i.pointer.primary_down(), i.modifiers.shift, i.pointer.primary_pressed()));
        let rub = b.rub || shift;
        let own = if b.into == 0 { Vec::new() } else { self.insides(b.into) };
        if let Some(at) = hand.filter(|_| r.contains_pointer()).and_then(|p| self.ground_but(p, &own)) {
            let ring: Vec<Pos2> = (0..=48).filter_map(|i| lens.spot(at + Quat::from_rotation_y(i as f32 / 48.0 * TAU) * Vec3::X * b.wide)).collect();
            painter.add(egui::Shape::line(ring, Stroke::new(2.0, if rub { theme::BAD } else { HOT })));
            let far = b.last.is_none_or(|l| l.distance(at) > b.wide * 0.4);
            if down && (pressed || b.last.is_some()) && far {
                b.last = Some(at);
                self.dab(&mut b, at, rub, &own);
            }
        }
        if !down {
            b.last = None;
        }
        self.arrange.scatter = Some(b);
        true
    }

    fn dab(&mut self, b: &mut Scatter, at: Vec3, rub: bool, own: &[Id]) {
        let Some(mut s) = self.sheet().cloned() else { return };
        let top = s.top().map_or(0, |t| t.id);
        let mut edits = Vec::new();
        if s.node(b.into).is_none() {
            const NAME: &str = "Strewn";
            b.into = s.kids(top).find(|k| k.kind == Kind::Group && k.name == NAME).map_or(0, |k| k.id);
            if b.into == 0 && !rub {
                b.into = s.free();
                let g = Node { id: b.into, parent: top, ..Node::new(Kind::Group, NAME) };
                s.nodes.push(g.clone());
                edits.push(Edit::Node { scene: self.scene.clone(), node: Box::new(g), before: None });
            }
        }
        let level = |a: Vec3, b: Vec3| a.with_y(0.0).distance(b.with_y(0.0));
        let mut there: Vec<(Id, Vec3)> = s.kids(b.into).map(|k| (k.id, s.spot(k.id).at)).collect();
        if rub {
            edits.extend(there.iter().filter(|t| level(t.1, at) < b.wide).map(|t| Edit::Cut { scene: self.scene.clone(), id: t.0 }));
        } else if let Some((_, _, stage)) = &self.stage && !b.what.is_empty() {
            let what: Vec<_> = b.what.iter().cloned().collect();
            let mut left = b.many;
            // (Some places are taken already: a few more tries than there should be.)
            for _ in 0..b.many * 4 {
                if left == 0 {
                    break;
                }
                let way = Quat::from_rotation_y(b.rng.range(0.0, TAU)) * Vec3::X * b.wide * b.rng.unit().sqrt();
                let from = at + way + Vec3::Y * (b.wide + 1.0);
                let Some((_, far, up)) = stage.ray(from, Vec3::NEG_Y, b.wide * 3.0 + 2.0, own, None) else { continue };
                let foot = from - Vec3::Y * far;
                if up.y < STEEP || there.iter().any(|t| level(t.1, foot) < b.apart) {
                    continue;
                }
                let (shelf, name) = what[b.rng.below(what.len())].clone();
                let (kind, prop) = if shelf == Shelf::Scenes { (Kind::Scene, "scene") } else { (Kind::Model, "model") };
                let spin = Quat::from_rotation_y(b.rng.range(0.0, TAU));
                let turn = if b.lean { Quat::from_rotation_arc(Vec3::Y, up.normalize_or(Vec3::Y)) * spin } else { spin };
                let size = Vec3::splat(b.rng.range(b.small.min(b.large), b.small.max(b.large)));
                let mut n = placed(&s, &Node::new(kind, s.free_name(b.into, &super::tree::nice(&name))).with(prop, name), b.into, Spot { at: foot, turn, size });
                n.id = s.free();
                there.push((n.id, foot));
                s.nodes.push(n.clone());
                edits.push(Edit::Node { scene: self.scene.clone(), node: Box::new(n), before: None });
                left -= 1;
            }
        }
        if !edits.is_empty() {
            // One pull of the brush is one step to take back.
            self.stroke = true;
            self.edit(edits);
            self.hear.push(Hear::Click(0));
        }
    }
    /// How many of each kind of thing are chosen, for the line under the view.
    pub(super) fn chosen_words(&self) -> Option<String> {
        if self.chosen.len() < 2 {
            return None;
        }
        let mut many: BTreeMap<&str, usize> = BTreeMap::new();
        for n in self.chosen.iter().filter_map(|c| self.sheet()?.node(*c)) {
            *many.entry(n.kind.facts().name).or_default() += 1;
        }
        Some(format!("{} CHOSEN: {}", self.chosen.len(), many.iter().map(|(k, n)| format!("{n} {k}")).collect::<Vec<_>>().join(", ")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some(way: Way) -> Repeat {
        Repeat { way, many: [4, 2, 3], step: Vec3::new(2.0, 1.0, 3.0), turn: 0.0, wide: 5.0, face: true, ground: false }
    }

    #[test]
    fn copies_stand_in_lines_grids_and_rings() {
        let at = Spot { at: Vec3::new(1.0, 0.0, 0.0), ..Spot::default() };
        let line = copies(&some(Way::Line), at);
        assert_eq!((line.len(), line[2].at), (3, Vec3::new(7.0, 3.0, 9.0)));
        let grid = copies(&some(Way::Grid), at);
        assert_eq!(grid.len(), 4 * 2 * 3 - 1);
        assert_eq!(grid.last().unwrap().at, Vec3::new(7.0, 1.0, 6.0));
        let ring = copies(&some(Way::Ring), at);
        assert_eq!(ring.len(), 3);
        for q in ring {
            assert!((q.at.distance(Vec3::new(6.0, 0.0, 0.0)) - 5.0).abs() < 1e-3);
        }
        assert!(copies(&Repeat { many: [100, 100, 100], ..some(Way::Grid) }, at).len() <= MOST);
    }

    #[test]
    fn facing_is_forward() {
        let way = Vec3::new(0.3, -0.5, 0.8).normalize();
        let q = facing(way, Vec3::Y);
        assert!((q * Vec3::NEG_Z).distance(way) < 1e-4 && (q * Vec3::Y).y > 0.0);
    }

    #[test]
    fn a_node_stands_where_it_stood_whatever_it_is_put_into() {
        let mut s = Scene::new(Node::new(Kind::Group, "Top"));
        let top = s.top().unwrap().id;
        let g = s.add(top, Node::new(Kind::Group, "G").put(3.0, 1.0, -2.0).turned(0.0, 90.0, 0.0).sized(2.0, 2.0, 2.0));
        let n = s.add(top, Node::new(Kind::Solid, "N").put(-1.0, 4.0, 2.0).turned(0.0, 30.0, 0.0));
        let was = s.spot(n);
        let new = placed(&s, s.node(n).unwrap(), g, was);
        *s.node_mut(n).unwrap() = new;
        let now = s.spot(n);
        assert!(now.at.distance(was.at) < 0.01 && now.turn.angle_between(was.turn) < 0.01 && now.size.distance(was.size) < 0.01, "{now:?}");
    }
}
