//! The view of the scene: looking around, choosing, the handles, laying cells, and dropping
//! things into it.

use super::parts::{self, Number, Tip};
use super::{Desk, Hear, gizmo::{self, Lens, Pull, Tool, edges, hits, meets}, icons::{self, Icon}, theme, tree::{Carried, nice}};
use bevy_egui::egui::{self, Align2, Color32, Key as K, Modifiers as M, PointerButton as B, Pos2, Rect, Sense, Stroke, vec2};
use glam::{Quat, Vec2, Vec3};
use gos_core::{
    doc::{Shelf, Sort},
    kinds::Kind,
    scene::{Id, Node, Place, Spot, degrees},
    stage::Live,
    value::{Cell, Value},
};
use std::{f32::consts::{FRAC_PI_2, PI}, sync::Arc};
use theme::{AXES, DIM, HOT, Press};

/// What the view remembers.
pub struct View {
    /// How the chosen ones were when a handle was taken.
    held: Vec<(Id, Place, Value, Spot)>,
    /// The place of a path that is moved, not the node.
    point: Option<usize>,
    /// What a grid is laid with, and how it is turned.
    tile: u8,
    turns: u8,
    /// Others that are mixed in by chance.
    mix: Vec<u8>,
    /// A piece that is laid as a whole, counted from its corner; and whether one is being taken.
    stamp: Vec<Cell>,
    copying: bool,
    /// How cells are laid.
    brush: Brush,
    /// Where a box of cells began.
    from: Option<glam::IVec3>,
    /// The net on the floor and the boxes are drawn.
    pub marks: bool,
    /// The ruler is out, and from where to where it lies.
    ruler: Option<Option<(Vec3, Vec3)>>,
    /// What was under the hand when a menu was asked for, the nearest first.
    under: Vec<Id>,
    /// Where on the ground that was.
    spot: Option<Vec3>,
    /// Something is pulled so that it must go back if one thinks better of it.
    pub pulled: bool,
}

impl View {
    /// Takes up a brush.
    pub fn take_up(&mut self, b: Brush) {
        self.brush = b;
        self.from = None;
    }
    /// Something is laid by hand.
    pub fn lays(&self) -> bool {
        self.brush != Brush::Off
    }
    /// Takes the ruler out, or puts it away.
    pub fn rule(&mut self) {
        self.ruler = if self.ruler.is_some() { None } else { Some(None) };
    }
    /// Puts the ruler away. False if it was not out.
    pub fn put_away(&mut self) -> bool {
        self.ruler.take().is_some()
    }
}

impl Default for View {
    fn default() -> Self {
        Self { held: Vec::new(), point: None, tile: 0, turns: 0, mix: Vec::new(), stamp: Vec::new(), copying: false, brush: Brush::Off, from: None, marks: true, ruler: None, under: Vec::new(), spot: None, pulled: false }
    }
}

/// What the hand does with tiles.
#[derive(Clone, Copy, PartialEq)]
pub enum Brush {
    Off,
    Lay,
    Box,
    Take,
    /// Everything of the same kind that hangs together.
    Fill,
    /// Takes up what lies there, to go on with it.
    Pick,
    /// A piece of the grid, again and again.
    Stamp,
}

/// A few words on a plate, over the picture.
fn tag(painter: &egui::Painter, at: Pos2, words: &str) {
    let g = painter.layout_no_wrap(words.into(), egui::FontId::proportional(12.5), theme::INK);
    let plate = Rect::from_min_size(at, g.size() + vec2(14.0, 8.0));
    painter.rect(plate, 5.0, Color32::from_black_alpha(190), Stroke::new(1.0, theme::EDGE), egui::StrokeKind::Inside);
    painter.galley(at + vec2(7.0, 4.0), g, theme::INK);
}

/// What the hand can do with tiles: the word for it, and what it is.
const BRUSHES: &[(Brush, &str, &str)] = &[
    (Brush::Off, "Move it", "Choose and move the whole grid"),
    (Brush::Lay, "Lay", "Click and pull to lay cells (D). Shift takes them"),
    (Brush::Box, "Box", "Pull from corner to corner (R). Shift takes them"),
    (Brush::Take, "Take", "Takes cells away (E)"),
    (Brush::Fill, "Fill", "Fills all that is alike and hangs together (B)"),
    (Brush::Pick, "Pick", "Goes on with the tile you click (P). Alt does it with every brush"),
    (Brush::Stamp, "Stamp", "Pull a frame around a piece, then lay it again and again (S). Z and X turn it"),
];

/// Everything that is like this cell and hangs together with it in its layer: the same tile, or
/// the empty place as far as other cells go around it.
fn flood(cells: &[Cell], from: glam::IVec3, plane: [glam::IVec3; 2]) -> std::collections::HashSet<glam::IVec3> {
    /// How far beyond the outermost cells an empty place is filled, and how many cells at most.
    const BEYOND: i32 = 1;
    const MOST: usize = 6_000;
    let normal = glam::IVec3::ONE - plane[0] - plane[1];
    let layer: std::collections::HashMap<glam::IVec3, u8> = cells.iter().filter(|c| (c.place() - from) * normal == glam::IVec3::ZERO).map(|c| (c.place(), c.tile)).collect();
    let low = layer.keys().fold(from, |a, b| a.min(*b)) - BEYOND * (plane[0] + plane[1]);
    let high = layer.keys().fold(from, |a, b| a.max(*b)) + BEYOND * (plane[0] + plane[1]);
    let kind = layer.get(&from).copied();
    let mut out = std::collections::HashSet::from([from]);
    let mut open = vec![from];
    while let Some(p) = open.pop() {
        for d in [plane[0], -plane[0], plane[1], -plane[1]] {
            let q = p + d;
            if q.cmpge(low).all() && q.cmple(high).all() && layer.get(&q).copied() == kind && out.len() < MOST && out.insert(q) {
                open.push(q);
            }
        }
    }
    out
}

/// How large a node without a body is for choosing it, in metres.
const DOT: f32 = 0.35;

/// The corners of what is seen of a node, in its own place.
pub(super) fn bounds(l: &Live, project: &gos_core::project::Project) -> (Vec3, Vec3) {
    let n = &l.node;
    let half = |v: Vec3| (-v * 0.5, v * 0.5);
    match n.kind {
        Kind::Model | Kind::Body | Kind::Solid | Kind::Mover if project.models.contains_key(&n.text("model")) => project.models[&n.text("model")].bounds(),
        k if k.solid() || k == Kind::Zone => half(n.vec("size")),
        Kind::Walker => (Vec3::new(-n.number("wide") * 0.5, 0.0, -n.number("wide") * 0.5), Vec3::new(n.number("wide") * 0.5, n.number("tall"), n.number("wide") * 0.5)),
        Kind::Robot => (Vec3::new(-0.35, 0.0, -0.3), Vec3::new(0.35, 1.8, 0.3)),
        Kind::Sprite => {
            let tall = n.number("tall").max(0.2);
            (Vec3::new(-tall * 0.5, 0.0, -0.1), Vec3::new(tall * 0.5, tall, 0.1))
        }
        _ => half(Vec3::splat(DOT * 2.0)),
    }
}

/// Whether there is nothing to see of it but its sign.
fn unseen(k: Kind) -> bool {
    !k.solid() && !matches!(k, Kind::Model | Kind::Robot | Kind::Sprite | Kind::Words | Kind::Grid | Kind::Land | Kind::Group | Kind::Scene | Kind::Sky) && !k.flat()
}

impl Desk {
    /// Where the view looks, on the ground: new things go there.
    pub(super) fn orbit_ground(&self) -> Vec3 {
        let snap = |v: Vec3| (v * 2.0).round() / 2.0;
        if self.orbit.flat && self.orbit.pitch.abs() < 0.1 {
            return snap(self.orbit.at.with_z(0.0));
        }
        // (Players that are only shown are no ground, and nothing is put into what stands there already.)
        let shown: Vec<Id> = self.stage.iter().flat_map(|s| s.2.lives.iter()).filter(|(_, l)| l.node.kind == Kind::Walker).map(|(id, _)| *id).collect();
        self.free_from(snap(self.ground_but(self.pane.center(), &shown).unwrap_or(self.orbit.at)), 1.0)
    }
    /// A place next to a node of the scene where nothing stands yet, as high as it is.
    pub(super) fn free_beside(&self, id: Id) -> Vec3 {
        const GAP: f32 = 0.5;
        let Some(l) = self.live(id) else { return self.orbit_ground() };
        let (a, b) = bounds(l, &self.project);
        let wide = ((b - a) * l.spot.size).x.abs();
        self.free_from(l.spot.at + Vec3::X * (wide + GAP), wide + GAP)
    }
    /// The first place from here to the right, in steps, where nothing stands.
    fn free_from(&self, mut at: Vec3, step: f32) -> Vec3 {
        const NEAR: f32 = 0.9;
        const MOST: usize = 24;
        let taken = |at: Vec3| self.stage.iter().flat_map(|s| s.2.lives.values()).any(|l| !matches!(l.node.kind, Kind::Group | Kind::Sky | Kind::Grid | Kind::Land) && !l.node.kind.flat() && (l.spot.at - at).with_y(0.0).length() < NEAR && (l.spot.at.y - at.y).abs() < 2.0 * NEAR);
        for _ in 0..MOST {
            if !taken(at) {
                break;
            }
            at.x += step.max(NEAR);
        }
        at
    }
    /// What lies under a point of the screen.
    fn ground_at(&self, p: Pos2) -> Option<Vec3> {
        self.ground_but(p, &[])
    }
    /// It is a game seen from the side, and the view as well.
    pub(super) fn sideways(&self) -> bool {
        self.orbit.flat && self.orbit.pitch.abs() < 0.1
    }
    /// The same, but these are not there.
    pub(super) fn ground_but(&self, p: Pos2, but: &[Id]) -> Option<Vec3> {
        let ray = self.lens().ray(p);
        if self.sideways() {
            return meets(ray, Vec3::ZERO, Vec3::Z);
        }
        let hit = self.stage.as_ref().and_then(|s| s.2.ray(ray.0, ray.1, 500.0, but, None)).map(|h| ray.0 + ray.1.normalize() * h.1);
        hit.or_else(|| meets(ray, Vec3::ZERO, Vec3::Y).filter(|m| m.distance(self.orbit.at) < 400.0))
    }
    /// Brings the view to what is chosen, with room around it.
    pub(super) fn find_chosen(&mut self) {
        let mut low = Vec3::MAX;
        let mut high = Vec3::MIN;
        for l in self.chosen.iter().filter_map(|c| self.live(*c)) {
            let (a, b) = bounds(l, &self.project);
            for (p, q) in edges(a, b) {
                for c in [p, q] {
                    low = low.min(l.spot.point(c));
                    high = high.max(l.spot.point(c));
                }
            }
        }
        if low.x <= high.x {
            self.orbit.go((low + high) * 0.5, (high - low).length().max(1.5) * ROOM);
        }
    }

    pub(super) fn view(&mut self, ui: &mut egui::Ui) {
        if self.session.is_none() {
            self.scene_tabs(ui);
        }
        egui::Panel::top("tools").frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(6, 3))).show(ui, |ui| if self.screen.on && self.session.is_none() { self.screen_tools(ui) } else { self.tools(ui) });
        let rect = ui.available_rect_before_wrap();
        self.pane = rect;
        let r = ui.interact(rect, "view".into(), Sense::click_and_drag());
        let painter = ui.painter_at(rect);
        let edge = if self.held { theme::GO } else { Color32::from_rgb(12, 14, 18) };
        painter.rect_stroke(rect, 0.0, Stroke::new(if self.held { 2.0 } else { 1.0 }, edge), egui::StrokeKind::Inside);
        if self.session.is_some() {
            // Playing: a click gives it the hands.
            if r.clicked() && !self.held {
                self.held = true;
            }
            if !self.held {
                painter.text(rect.center_bottom() - vec2(0.0, 24.0), Align2::CENTER_CENTER, if self.halted { "Time stands still" } else { "Click to play" }, theme::heavy(16.0), HOT);
            }
            self.numbers(&painter);
            return;
        }
        self.staged();
        if self.screen.on {
            self.screen_view(ui, &painter, &r);
            return;
        }
        self.look_around(ui, &r);
        let lens = self.lens();
        let hand = ui.input(|i| i.pointer.hover_pos()).filter(|_| r.hovered() || r.dragged() || self.gizmo.held());
        if self.view.marks {
            gizmo::floor(&painter, &lens, self.orbit.at, self.orbit.far * 1.6, self.orbit.flat && self.orbit.pitch.abs() < 0.1);
            self.signs(&painter, &lens);
        }
        self.building_note(&painter);
        // A grid that is chosen is laid by hand.
        let grid = self.node().filter(|n| n.kind == Kind::Grid).cloned();
        if let Some(g) = grid {
            self.palette(ui, &g);
            if self.view.brush != Brush::Off {
                self.lay(ui, &painter, &lens, &g, &r, hand);
                return;
            }
        }
        if self.scatter(ui, &painter, &lens, &r, hand) {
            return;
        }
        self.repeat_box(ui, &painter, &lens);
        if self.view.ruler.is_some() {
            self.measure(ui, &painter, &lens, &r, hand);
            return;
        }
        self.view_menu(&lens, &r);
        let over = self.handles(ui, &painter, &lens, hand, &r);
        self.think_better(ui);
        // (What counts is where the button went down, not what the hand passes on its way.)
        if ui.input(|i| i.pointer.primary_pressed()) {
            self.arrange.free = !over;
        }
        let pulls = self.arrange.free && !self.gizmo.held() && self.pull_or_frame(ui, &painter, &lens, &r, hand);
        // What would be chosen: its edges, and its name when the hand rests.
        if !over && !pulls && !ui.input(|i| i.pointer.any_down()) && !self.boxed && let Some(p) = hand && let Some(id) = self.under(&lens, p) {
            const REST: f32 = 0.25;
            if !self.chosen.contains(&id) {
                self.edges_of(&painter, &lens, id, Color32::from_white_alpha(120));
            }
            if ui.input(|i| i.pointer.time_since_last_movement()) > REST && let Some(n) = self.sheet().and_then(|s| s.node(id)) {
                tag(&painter, p + vec2(16.0, 14.0), &n.name);
            }
        }
        if let Some(words) = self.chosen_words() {
            let g = painter.layout_no_wrap(words, theme::heavy(12.0), HOT);
            let at = Rect::from_min_size(rect.left_bottom() + vec2(8.0, -30.0), g.size() + vec2(16.0, 8.0));
            painter.rect_filled(at, 5.0, Color32::from_black_alpha(170));
            painter.galley(at.min + vec2(8.0, 4.0), g, HOT);
        }
        if r.clicked() && !over && !pulls && let Some(p) = r.interact_pointer_pos() {
            let more = ui.input(|i| i.modifiers.shift || i.modifiers.command);
            match self.under(&lens, p) {
                Some(id) => {
                    self.choose(id, more);
                    self.hear.push(Hear::Click(0));
                }
                None if !more => self.chosen.clear(),
                None => {}
            }
        }
        // Dropped from a shelf.
        if let Some(c) = r.dnd_hover_payload::<Carried>() && let Some(p) = hand.or(ui.ctx().pointer_interact_pos()) {
            let at = self.ground_at(p);
            if let Some(s) = at.and_then(|a| lens.spot(a)) {
                painter.circle_stroke(s, 12.0, Stroke::new(2.0, HOT));
            }
            if let Some(c2) = r.dnd_release_payload::<Carried>() {
                debug_assert_eq!(c.1, c2.1);
                self.drop_in(&c2, at, p);
            }
        }
        self.shot_corner(ui);
    }

    /// The edges of a node as it lies in the view.
    fn edges_of(&self, painter: &egui::Painter, lens: &Lens, id: Id, color: Color32) {
        let Some(l) = self.live(id) else { return };
        let world = matches!(l.node.kind, Kind::Group | Kind::Scene);
        let Some((a, b)) = (if world { self.reach(id) } else { Some(bounds(l, &self.project)) }) else { return };
        let at = |p: Vec3| lens.spot(if world { p } else { l.spot.point(p) });
        for (p, q) in edges(a, b) {
            if let (Some(p), Some(q)) = (at(p), at(q)) {
                painter.line_segment([p, q], Stroke::new(1.0, color));
            }
        }
    }

    /// Everything of the open scene that a line through this point meets, the nearest first.
    fn all_under(&self, lens: &Lens, p: Pos2) -> Vec<Id> {
        const MOST: usize = 8;
        let Some((_, _, stage)) = self.stage.as_ref() else { return Vec::new() };
        let ray = lens.ray(p);
        let mut all: Vec<(f32, Id)> = stage.lives.values().filter(|l| *l.from.0 == *self.scene && !l.node.kind.flat() && !l.node.hidden && !matches!(l.node.kind, Kind::Sky | Kind::Group)).filter_map(|l| {
            if unseen(l.node.kind) && l.node.kind != Kind::Zone {
                return lens.spot(l.spot.at).filter(|s| s.distance(p) < 14.0).map(|_| (l.spot.at.distance(ray.0), l.from.1));
            }
            let (spot, (a, b)) = if l.node.kind == Kind::Scene { (Spot::default(), self.reach(l.from.1)?) } else { (l.spot, bounds(l, &self.project)) };
            hits(ray, &spot, a, b).map(|t| (t, l.from.1))
        }).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all.into_iter().map(|a| a.1).take(MOST).collect()
    }

    /// The menu of the right button: all that is there, and what can be done with it.
    fn view_menu(&mut self, lens: &Lens, r: &egui::Response) {
        if r.secondary_clicked() && let Some(p) = r.interact_pointer_pos() {
            self.view.under = self.all_under(lens, p);
            self.view.spot = self.ground_at(p);
            // (The nearest is chosen, if nothing that is there is.)
            if !self.view.under.iter().any(|id| self.chosen.contains(id)) && let Some(id) = self.under(lens, p) {
                self.choose(id, false);
            }
        }
        r.context_menu(|ui| {
            ui.set_max_width(parts::MENU);
            let all: Vec<(Id, Kind, String)> = self.view.under.iter().filter_map(|id| self.sheet()?.node(*id).map(|n| (*id, n.kind, n.name.clone()))).collect();
            if all.len() > 1 {
                ui.label(theme::dim("What is here"));
                for (id, kind, name) in all {
                    let e = parts::Entry::new(self.chosen.contains(&id), &name).inset(28.0).show(ui);
                    icons::draw(ui.painter(), Icon::Kind(kind), e.rect.left_center() + vec2(14.0, 0.0), 14.0, theme::of_group(kind.facts().group));
                    if e.clicked() {
                        self.choose(id, false);
                        ui.close();
                    }
                }
                parts::rule(ui);
            }
            if parts::act(ui, "Add a node here").clicked() {
                self.tree.add_at(self.view.spot);
            }
            if !self.clipboard.is_empty() && parts::act(ui, "Paste here").clicked() {
                self.paste_at(self.view.spot);
            }
            if let Some(n) = self.node().map(|n| n.id) {
                parts::rule(ui);
                self.node_menu(ui, n);
            }
        });
    }

    /// Whoever pulls something and thinks better of it: Escape, or the other button, puts it back.
    fn think_better(&mut self, ui: &egui::Ui) {
        if !self.gizmo.held() && self.arrange.carry.is_none() {
            self.view.pulled = false;
            return;
        }
        if ui.input_mut(|i| i.consume_key(M::NONE, K::Escape)) || ui.input(|i| i.pointer.secondary_pressed()) {
            self.gizmo.let_go();
            self.arrange.carry = None;
            self.arrange.free = false;
            self.settle(false);
            if std::mem::take(&mut self.view.pulled) {
                self.undo(false);
            }
        }
    }

    /// The ruler: pull it from one place to another.
    fn measure(&mut self, ui: &egui::Ui, painter: &egui::Painter, lens: &Lens, r: &egui::Response, hand: Option<Pos2>) {
        let snap = self.gizmo.snap != ui.input(|i| i.modifiers.command);
        let step = self.gizmo.step.max(0.01);
        let at = hand.and_then(|p| self.ground_at(p)).map(|a| if snap { (a / step).round() * step } else { a });
        if r.drag_started_by(B::Primary) || r.clicked() {
            let from = ui.input(|i| i.pointer.press_origin()).and_then(|p| self.ground_at(p)).or(at);
            self.view.ruler = Some(from.map(|f| (f, f)));
        }
        if r.dragged_by(B::Primary) && let (Some(Some((_, to))), Some(at)) = (&mut self.view.ruler, at) {
            *to = at;
        }
        if let Some(p) = hand {
            painter.circle_stroke(p, 5.0, Stroke::new(1.5, HOT));
        }
        let Some(Some((from, to))) = self.view.ruler else {
            tag(painter, self.pane.center_top() + vec2(-120.0, 14.0), "Ruler: pull from one place to another. Esc puts it away");
            return;
        };
        let by = to - from;
        // Along the ground, up, and straight.
        let foot = Vec3::new(to.x, from.y, to.z);
        for (a, b, c, wide) in [(from, foot, DIM, 1.0), (foot, to, DIM, 1.0), (from, to, HOT, 2.5)] {
            if let (Some(a), Some(b)) = (lens.spot(a), lens.spot(b)) {
                painter.line_segment([a, b], Stroke::new(wide, c));
            }
        }
        if let (Some(a), Some(b)) = (lens.spot(from), lens.spot(to)) {
            [a, b].into_iter().for_each(|p| { painter.circle_filled(p, 4.0, HOT); });
            tag(painter, a.lerp(b, 0.5) + vec2(12.0, 8.0), &format!("{:.2} m    across {:.2}   deep {:.2}   up {:.2}", by.length(), by.x.abs(), by.z.abs(), by.y));
        }
    }

    /// A thing from a shelf let go over the view.
    fn drop_in(&mut self, c: &Carried, at: Option<Vec3>, p: Pos2) {
        let Carried(shelf, name) = c;
        let at = at.map(|a| (a * 4.0).round() / 4.0);
        match shelf {
            Shelf::Scenes if *name == self.scene => self.say("A scene cannot stand in itself", true),
            Shelf::Scenes => self.add(Node::new(Kind::Scene, nice(name)).with("scene", name.clone()), at),
            Shelf::Models => self.add(Node::new(Kind::Model, nice(name)).with("model", name.clone()), at),
            Shelf::Sprites => self.add(Node::new(Kind::Sprite, nice(name)).with("sprite", name.clone()), at),
            Shelf::Tiles => self.add(Node::new(Kind::Grid, nice(name)).with("tiles", name.clone()), Some(Vec3::ZERO)),
            Shelf::Scripts => {
                let lens = self.lens();
                if let Some(n) = self.under(&lens, p).and_then(|id| self.sheet()?.node(id).cloned()) {
                    self.chosen = vec![n.id];
                    self.put_node(Node { script: name.clone(), vars: Default::default(), ..n });
                }
            }
            Shelf::Sounds | Shelf::Songs => {}
        }
    }

    fn tools(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(3.0, 4.0);
            // (Where there is little room the pictures have to do.)
            const ROOMY: f32 = 760.0;
            let roomy = ui.available_width() > ROOMY;
            for (tool, icon, word, about) in [(Tool::Pick, Icon::Pick, "Pick", "Only choose (Q)"), (Tool::Move, Icon::Move, "Move", "Pull the arrows (W)"), (Tool::Turn, Icon::Turn, "Turn", "Pull the rings (E)"), (Tool::Size, Icon::Size, "Size", "Pull the knobs (R; S when seen flat)")] {
                if theme::press(ui, icon, if roomy { word } else { "" }, if self.gizmo.tool == tool { Press::On } else { Press::Quiet }).tip(format!("{word}: {about}")).clicked() {
                    self.gizmo.tool = tool;
                }
            }
            parts::rule(ui);
            if theme::tool(ui, self.gizmo.own, None, "Local").tip("Along the thing itself, not along the world (T)").clicked() {
                self.gizmo.own = !self.gizmo.own;
            }
            if theme::tool(ui, self.gizmo.snap, None, "Steps").tip("Everything goes in even steps (Y). Hold Ctrl for the other way").clicked() {
                self.gizmo.snap = !self.gizmo.snap;
            }
            if theme::tool(ui, self.view.ruler.is_some(), None, "Ruler").tip("How far it is from here to there (M)").clicked() {
                self.view.rule();
            }
            if self.gizmo.snap {
                ui.add(Number::new(&mut self.gizmo.step).range(0.05..=10.0).speed(0.05).suffix(" m"));
            }
            parts::rule(ui);
            theme::menu(ui, Icon::Eye, "View", |ui| {
                ui.set_width(210.0);
                if ui.add_enabled_ui(!self.chosen.is_empty(), |ui| parts::act(ui, "Show what is chosen (F)")).inner.clicked() {
                    self.find_chosen();
                    ui.close();
                }
                parts::rule(ui);
                for (word, key, yaw, pitch, flat) in [("Free", "", 0.6, -0.42, false), ("From above", "7", 0.0, -FRAC_PI_2, true), ("From in front", "1", 0.0, 0.0, true), ("From the right", "3", FRAC_PI_2, 0.0, true)] {
                    let on = self.orbit.flat == flat && (!flat || (self.orbit.yaw - yaw).abs() < 0.01 && (self.orbit.pitch - pitch).abs() < 0.01);
                    if parts::Entry::new(on, word).right(key).show(ui).clicked() {
                        self.orbit.look(yaw, pitch, flat);
                        ui.close();
                    }
                }
                parts::rule(ui);
                for (on, word, about) in [(&mut self.view.marks, "Marks  (G)", "The net on the floor, boxes, and signs of what cannot be seen"), (&mut self.cost.on, "Numbers while it plays", "How long each picture takes, and what for")] {
                    ui.horizontal(|ui| {
                        theme::tick(ui, on);
                        ui.label(word).tip(about);
                    });
                }
                let mut on = self.ahead.on;
                ui.horizontal(|ui| {
                    theme::tick(ui, &mut on);
                    ui.label("What scripts build").tip("What a script's `preview` spawns and lays, shown before the game runs");
                });
                if on != self.ahead.on {
                    self.ahead.on = on;
                    self.stage = None;
                }
            });
            if theme::press(ui, Icon::Kind(Kind::Menu), "Screen", Press::Quiet).tip("Lay out what is on the screen: numbers, bars, menus (B)").clicked() {
                self.screen.on = true;
            }
            theme::menu(ui, Icon::Both, "Arrange", |ui| self.arrange_menu(ui));
        });
    }

    fn look_around(&mut self, ui: &egui::Ui, r: &egui::Response) {
        let (by, wheel, mods, dt) = ui.input(|i| (i.pointer.delta(), i.smooth_scroll_delta.y, i.modifiers, i.stable_dt.min(0.1)));
        let by = Vec2::new(by.x, by.y);
        let space = ui.input(|i| i.key_down(K::Space));
        let turn = by * 0.0055;
        if r.dragged_by(B::Secondary) {
            self.orbit.glance(turn);
            let k = |a: K, b: K| ui.input(|i| i.key_down(a) as i32 - i.key_down(b) as i32) as f32;
            let way = Vec3::new(k(K::D, K::A), k(K::E, K::Q), k(K::W, K::S));
            let fast = if mods.shift { 3.0 } else if mods.alt { 0.3 } else { 1.0 };
            if way != Vec3::ZERO {
                self.orbit.fly(way.normalize() * (self.orbit.far * 0.5).clamp(4.0, 60.0) * fast * dt);
            }
        } else if r.dragged_by(B::Middle) || ((mods.alt || space) && r.dragged_by(B::Primary)) {
            if mods.shift || space || (self.orbit.flat && !mods.alt) { self.orbit.slide(by / self.pane.height().max(1.0)); } else { self.orbit.spin(turn); }
        }
        if r.hovered() && wheel != 0.0 {
            // (Seen flat, what is under the hand stays under it.)
            let under = |d: &Self| r.hover_pos().filter(|_| d.orbit.flat).map(|p| d.lens().ray(p).0);
            let was = under(self);
            self.orbit.zoom(wheel * 0.0035);
            if let (Some(a), Some(b)) = (was, under(self)) {
                self.orbit.at += a - b;
            }
        }
    }

    /// Which node of the open scene is seen at a point of the screen.
    pub(super) fn under(&self, lens: &Lens, p: Pos2) -> Option<Id> {
        let (_, _, stage) = self.stage.as_ref()?;
        let ray = lens.ray(p);
        let mut best: Option<(f32, Id)> = None;
        for (id, l) in &stage.lives {
            if matches!(l.node.kind, Kind::Sky | Kind::Group | Kind::Scene | Kind::Grid | Kind::Land) || l.node.kind.flat() || l.node.hidden {
                continue;
            }
            // Signs are chosen by the hand's nearness, all else by its box.
            let far = if unseen(l.node.kind) && l.node.kind != Kind::Zone {
                lens.spot(l.spot.at).filter(|s| s.distance(p) < 12.0).map(|_| l.spot.at.distance(ray.0) - 0.5)
            } else {
                let (a, b) = bounds(l, &self.project);
                // (A zone is air: what stands in it goes first.)
                hits(ray, &l.spot, a, b).map(|t| if l.node.kind == Kind::Zone { t + 1_000.0 } else { t })
            };
            if let Some(far) = far && best.is_none_or(|b| far < b.0) {
                best = Some((far, *id));
            }
        }
        // Ground and grids where nothing else is, as physics have them.
        if best.is_none() && let Some((id, far, _)) = stage.ray(ray.0, ray.1, 1_000.0, &[], None) {
            best = Some((far, id));
        }
        // The one of this scene it belongs to.
        let mut id = best?.1;
        loop {
            let l = stage.lives.get(&id)?;
            if *l.from.0 == *self.scene {
                let top = self.sheet()?.top()?.id;
                return ((l.from.1 != top || self.sheet()?.nodes.len() == 1) && !self.fast(l.from.1)).then_some(l.from.1);
            }
            id = l.node.parent;
        }
    }

    /// Boxes around what is chosen, signs for what cannot be seen, and paths.
    fn signs(&self, painter: &egui::Painter, lens: &Lens) {
        let Some((_, _, stage)) = &self.stage else { return };
        for l in stage.lives.values() {
            let own = *l.from.0 == *self.scene;
            let on = own && self.chosen.contains(&l.from.1);
            let c = theme::of_group(l.node.kind.facts().group);
            if on && matches!(l.node.kind, Kind::Group | Kind::Scene) && let Some((a, b)) = self.reach(l.from.1) {
                for (p, q) in edges(a, b) {
                    if let (Some(p), Some(q)) = (lens.spot(p), lens.spot(q)) {
                        painter.line_segment([p, q], Stroke::new(1.5, HOT));
                    }
                }
            } else if on && !l.node.kind.flat() {
                let (a, b) = bounds(l, &self.project);
                for (p, q) in edges(a, b) {
                    if let (Some(p), Some(q)) = (lens.spot(l.spot.point(p)), lens.spot(l.spot.point(q))) {
                        painter.line_segment([p, q], Stroke::new(1.5, HOT));
                    }
                }
            } else if l.node.kind == Kind::Zone && own {
                let (a, b) = bounds(l, &self.project);
                for (p, q) in edges(a, b) {
                    if let (Some(p), Some(q)) = (lens.spot(l.spot.point(p)), lens.spot(l.spot.point(q))) {
                        painter.line_segment([p, q], Stroke::new(1.0, c.gamma_multiply(0.45)));
                    }
                }
            }
            if own && unseen(l.node.kind) && let Some(s) = lens.spot(l.spot.at) {
                painter.circle(s, 11.0, Color32::from_black_alpha(150), Stroke::new(1.5, if on { HOT } else { c }));
                icons::draw(painter, Icon::Kind(l.node.kind), s, 12.0, if on { HOT } else { c });
            }
            // The reach of a light, and a path to go.
            if on && l.node.kind == Kind::Lamp {
                let far = l.node.number("reach");
                for i in 0..48 {
                    let at = |i: i32| l.spot.at + Quat::from_rotation_y(i as f32 / 48.0 * PI * 2.0) * Vec3::X * far;
                    if let (Some(a), Some(b)) = (lens.spot(at(i)), lens.spot(at(i + 1))) {
                        painter.line_segment([a, b], Stroke::new(1.0, c.gamma_multiply(0.5)));
                    }
                }
            }
            if on {
                for p in l.node.kind.props().filter(|p| p.sort == Sort::Points) {
                    let all = l.node.get(p.name);
                    let spots: Vec<Option<Pos2>> = all.points().iter().map(|p| lens.spot(l.spot.point(*p))).collect();
                    for w in spots.windows(2) {
                        if let (Some(a), Some(b)) = (w[0], w[1]) {
                            painter.extend(egui::Shape::dashed_line(&[a, b], Stroke::new(2.0, HOT), 7.0, 5.0));
                        }
                    }
                    for (i, s) in spots.iter().enumerate().filter_map(|(i, s)| Some((i, (*s)?))) {
                        let lit = self.view.point == Some(i);
                        painter.circle(s, 8.0, if lit { HOT } else { theme::BASE }, Stroke::new(2.0, HOT));
                        painter.text(s, Align2::CENTER_CENTER, i + 1, theme::heavy(10.0), if lit { theme::BASE } else { HOT });
                    }
                }
            }
        }
    }

    /// The handles, and what they do. True if the hand is on one.
    fn handles(&mut self, ui: &egui::Ui, painter: &egui::Painter, lens: &Lens, hand: Option<Pos2>, r: &egui::Response) -> bool {
        let Some(n) = self.node().filter(|n| !n.kind.flat() && n.kind != Kind::Sky && !self.fast(n.id)).cloned() else { return false };
        let Some(l) = self.live(n.id) else { return false };
        let spot = l.spot;
        // The places of a path are taken by a click of their own.
        let path = n.kind.props().find(|p| p.sort == Sort::Points).map(|p| p.name);
        let points = path.map(|p| n.get(p).points().to_vec()).unwrap_or_default();
        if self.view.point.is_some_and(|i| i >= points.len()) {
            self.view.point = None;
        }
        if r.clicked() && let Some(p) = hand {
            let near = points.iter().position(|q| lens.spot(spot.point(*q)).is_some_and(|s| s.distance(p) < 10.0));
            if near.is_some() {
                self.view.point = near.filter(|i| Some(*i) != self.view.point);
                return true;
            }
        }
        let at = self.view.point.map_or(spot.at, |i| spot.point(points[i]));
        let (down, pressed, fine) = ui.input(|i| (i.pointer.primary_down(), i.pointer.primary_pressed() && !i.modifiers.alt, i.modifiers.command));
        let was = self.gizmo.held();
        let start = self.view.held.iter().find(|h| h.0 == n.id).or(self.view.held.last()).map(|h| h.3);
        let turn = start.filter(|_| was).map_or(spot.turn, |s| s.turn);
        let (pull, over) = self.gizmo.show(painter, lens, at, turn, hand, down, pressed && r.contains_pointer(), fine);
        if self.gizmo.held() && !was {
            let size = |n: &Node| if n.kind.prop("size").is_some_and(|p| p.sort == Sort::Vec) { n.get("size") } else { Value::Flag(false) };
            self.view.held = self.roots().iter().filter_map(|id| Some((*id, self.sheet()?.node(*id)?.place, size(self.sheet()?.node(*id)?), self.sheet()?.spot(*id)))).collect();
            // (With a path's place held, that is what is remembered.)
            if self.view.point.is_some() && let Some(p) = path {
                self.view.held = vec![(n.id, n.place, n.get(p), spot)];
            }
        }
        let Some(pull) = pull else { return over };
        let Some(scene) = self.sheet().cloned() else { return over };
        let centre = self.view.held.iter().find(|h| h.0 == n.id).or(self.view.held.last()).map_or(at, |h| h.3.at);
        let mut edits = Vec::new();
        for (id, place, size, spot) in &self.view.held {
            let Some(mut n) = scene.node(*id).cloned() else { continue };
            let on = scene.spot(n.parent);
            if let (Some(i), Some(p), Pull::By(by)) = (self.view.point, path, pull) {
                let mut all = size.points().to_vec();
                if let Some(q) = all.get_mut(i) {
                    *q = spot.inward(spot.point(*q) + by);
                }
                n.set(p, Value::Points(all));
            } else {
                n.place = *place;
                match pull {
                    Pull::By(by) => n.place.at = tidy(on.inward(spot.at + by)),
                    Pull::Around(axis, angle) => {
                        let q = Quat::from_axis_angle(axis, angle.to_radians());
                        n.place.turn = tidy(degrees(on.turn.inverse() * q * spot.turn));
                        n.place.at = tidy(on.inward(centre + q * (spot.at - centre)));
                    }
                    Pull::Times(k) => match size {
                        Value::Vec(s) => {
                            n.set("size", tidy(*s * k).max(Vec3::splat(0.02)));
                        }
                        _ => n.place.size = tidy(place.size * k),
                    },
                }
            }
            edits.push(gos_core::edit::Edit::Node { scene: self.scene.clone(), node: Box::new(n), before: None });
        }
        if edits.iter().any(|e| matches!(e, gos_core::edit::Edit::Node { node, .. } if scene.node(node.id) != Some(node))) {
            self.view.pulled = true;
            self.edit(edits);
        }
        true
    }

    // ---- Grids ----

    /// The tiles, and what the hand does with them.
    fn palette(&mut self, ui: &mut egui::Ui, g: &Node) {
        let set = self.project.tiles_of(&g.text("tiles")).clone();
        egui::Area::new("palette".into()).fixed_pos(self.pane.left_top() + vec2(8.0, 8.0)).show(ui.ctx(), |ui| {
            parts::card().show(ui, |ui| {
                ui.set_max_width(196.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
                    for (b, word, about) in BRUSHES {
                        if theme::tool(ui, self.view.brush == *b, None, word).tip(*about).clicked() {
                            self.view.brush = *b;
                        }
                    }
                });
                parts::rule(ui);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
                    for (i, t) in set.tiles.iter().enumerate() {
                        let (rect, r) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
                        super::tiles::face(ui.painter(), rect, t, self.project.sprites.get(&t.sprite));
                        let mixed = self.view.mix.contains(&(i as u8));
                        if self.view.tile as usize == i || mixed {
                            ui.painter().rect_stroke(rect, 4.0, Stroke::new(2.5, if mixed { theme::GO } else { HOT }), egui::StrokeKind::Outside);
                        }
                        if r.tip(format!("{}  (Shift: mixes it in)", t.name)).clicked() {
                            if ui.input(|i| i.modifiers.shift) {
                                let i = i as u8;
                                if mixed { self.view.mix.retain(|m| *m != i) } else if i != self.view.tile { self.view.mix.push(i) }
                                continue;
                            }
                            self.view.tile = i as u8;
                            self.view.mix.clear();
                            if matches!(self.view.brush, Brush::Off | Brush::Take | Brush::Pick) {
                                self.view.brush = Brush::Lay;
                            }
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    if theme::press(ui, Icon::Turn, &format!("{}", self.view.turns as u32 * 90), Press::Plain).tip("Turns what is laid next (Z, X)").clicked() {
                        self.turn_tiles();
                    }
                    if theme::press(ui, Icon::Plus, "Layer behind", Press::Plain).tip("One more grid behind this one that nobody bumps into, for what is farther away").clicked() {
                        self.layer_behind(g);
                    }
                });
                if self.view.brush == Brush::Stamp {
                    ui.label(theme::dim(if self.view.stamp.is_empty() { "Pull a frame around what you want again" } else { "Click to lay it. Ctrl and pull for another" }));
                }
            });
        });
    }

    /// What is laid next is turned; a stamp as a whole.
    pub(super) fn turn_tiles(&mut self) {
        self.view.turns = (self.view.turns + 1) % 4;
        if self.view.brush == Brush::Stamp {
            // (Seen from the side a turn would lead into the picture: there it is mirrored.)
            let side = self.orbit.flat && self.orbit.pitch.abs() < 0.1;
            for c in &mut self.view.stamp {
                (c.at, c.turn) = if side { ([-c.at[0], c.at[1], c.at[2]], (4 - c.turn) % 4) } else { ([c.at[2], c.at[1], -c.at[0]], (c.turn + 1) % 4) };
            }
        }
    }

    /// One more grid like this, one cell farther back, to be seen only.
    fn layer_behind(&mut self, g: &Node) {
        let Some(s) = self.sheet() else { return };
        let mut n = g.clone().with("cells", Vec::<Cell>::new()).with("ghost", true).with("color", "#6a7088");
        n.name = s.free_name(g.parent, "Behind");
        n.place.at.z -= g.number("cell");
        self.plant(vec![n], g.parent);
        self.say("Lay what is farther away on this one", false);
    }

    fn lay(&mut self, ui: &egui::Ui, painter: &egui::Painter, lens: &Lens, g: &Node, r: &egui::Response, hand: Option<Pos2>) {
        let Some(spot) = self.live(g.id).map(|l| l.spot) else { return };
        let Some(p) = hand else { return };
        let cell = g.number("cell").max(0.05);
        let value = g.get("cells");
        let cells = value.cells();
        let take = self.view.brush == Brush::Take || ui.input(|i| i.modifiers.shift);
        let ray = lens.ray(p);
        let side = self.orbit.flat && self.orbit.pitch.abs() < 0.1;
        let inner = |v: Vec3| spot.inward(v) / cell;
        // The first filled cell in the way, and the face it is met at; else the floor.
        let (from, way) = (inner(ray.0), (inner(ray.0 + ray.1) - inner(ray.0)).normalize_or(Vec3::NEG_Y));
        let mut met: Option<(f32, glam::IVec3)> = None;
        if !side {
            for c in cells {
                let low = c.place().as_vec3();
                if let Some(t) = hits((from, way), &Spot { at: Vec3::ZERO, turn: Quat::IDENTITY, size: Vec3::ONE }, low, low + 1.0) && met.is_none_or(|m| t < m.0) {
                    met = Some((t, c.place()));
                }
            }
        }
        let plane = if side { Vec3::Z } else { Vec3::Y };
        let at = match met {
            // (While a stroke goes on, it stays in its layer.)
            Some((t, c)) => if take { Some(c) } else { Some((from + way * (t - 0.01)).floor().as_ivec3()) },
            None => meets((from, way), plane * if side { 0.5 } else { 0.0 }, plane).map(|m| (m + plane * 0.01).floor().as_ivec3()),
        };
        let Some(mut at) = at else { return };
        if side {
            at.z = 0;
        }
        let first = r.drag_started_by(B::Primary) || r.clicked_by(B::Primary);
        if first {
            self.view.from = Some(at);
        }
        let held = r.dragged_by(B::Primary) || r.clicked_by(B::Primary);
        if held && let Some(f) = self.view.from && self.view.brush != Brush::Take && !side {
            at.y = if self.view.brush == Brush::Box || !take { f.y } else { at.y };
        }
        let (alt, again) = ui.input(|i| (i.modifiers.alt, i.modifiers.command));
        // Takes up the tile under the hand.
        if self.view.brush == Brush::Pick || alt {
            let under = met.map(|m| m.1).unwrap_or(at);
            if let Some(c) = cells.iter().find(|c| c.place() == under).filter(|_| first) {
                (self.view.tile, self.view.turns) = (c.tile, c.turn);
                self.view.mix.clear();
                if self.view.brush == Brush::Pick {
                    self.view.brush = Brush::Lay;
                }
            }
            return;
        }
        let plane = if side { [glam::IVec3::X, glam::IVec3::Y] } else { [glam::IVec3::X, glam::IVec3::Z] };
        let tiles: Vec<u8> = std::iter::once(self.view.tile).chain(self.view.mix.iter().copied()).collect();
        // (Of several one by chance, but the same one for the same cell.)
        let turns = self.view.turns;
        let new_cell = |p: glam::IVec3| {
            let k = (oz_arcade::sky::hash(p, 7) * tiles.len() as f32) as usize;
            Cell { at: p.to_array().map(|v| v as i16), tile: tiles[k.min(tiles.len() - 1)], turn: turns }
        };
        if self.view.brush == Brush::Fill {
            // (What is filled is what lies under the hand, not what would be laid on it.)
            let from = if side { at } else { met.map(|m| m.1).unwrap_or(at) };
            let spread = flood(cells, from, plane);
            for p in spread.iter().take(600) {
                if let (Some(a), Some(b)) = (lens.spot(spot.point((p.as_vec3() + Vec3::Y * if side { 0.5 } else { 1.0 } + (Vec3::X + Vec3::Z) * 0.5 - Vec3::X * 0.2) * cell)), lens.spot(spot.point((p.as_vec3() + Vec3::Y * if side { 0.5 } else { 1.0 } + (Vec3::X + Vec3::Z) * 0.5 + Vec3::X * 0.2) * cell))) {
                    painter.line_segment([a, b], Stroke::new(3.0, HOT));
                }
            }
            if first && !spread.is_empty() {
                let new: Vec<Cell> = cells.iter().filter(|c| !spread.contains(&c.place())).copied().chain(if take { Vec::new() } else { spread.iter().map(|p| new_cell(*p)).collect() }).collect();
                self.put_node(g.clone().with("cells", Value::Cells(Arc::new(new))));
                self.hear.push(Hear::Click(1));
            }
            return;
        }
        let stamps = self.view.brush == Brush::Stamp;
        let copies = stamps && (self.view.stamp.is_empty() || again || self.view.copying);
        if stamps && !copies {
            for c in &self.view.stamp {
                let p = (at + c.place()).as_vec3();
                for (a, b) in edges(p, p + 1.0) {
                    if let (Some(a), Some(b)) = (lens.spot(spot.point(a * cell)), lens.spot(spot.point(b * cell))) {
                        painter.line_segment([a, b], Stroke::new(1.0, HOT));
                    }
                }
            }
            if first {
                let put: Vec<Cell> = self.view.stamp.iter().map(|c| Cell { at: (at + c.place()).to_array().map(|v| v as i16), ..*c }).collect();
                let new: Vec<Cell> = cells.iter().filter(|c| !put.iter().any(|p| p.at == c.at)).copied().chain(put.iter().copied()).collect();
                self.put_node(g.clone().with("cells", Value::Cells(Arc::new(new))));
                self.hear.push(Hear::Click(1));
            }
            return;
        }
        self.view.copying = copies && held;
        let boxed = self.view.brush == Brush::Box || copies;
        let (low, high) = if boxed && (held || r.drag_stopped()) { let f = self.view.from.unwrap_or(at); (f.min(at), f.max(at)) } else { (at, at) };
        let c = if take { theme::BAD } else { HOT };
        for (a, b) in edges(low.as_vec3(), high.as_vec3() + 1.0) {
            if let (Some(a), Some(b)) = (lens.spot(spot.point(a * cell)), lens.spot(spot.point(b * cell))) {
                painter.line_segment([a, b], Stroke::new(2.0, c));
            }
        }
        painter.text(p + vec2(16.0, 14.0), Align2::LEFT_TOP, format!("{} {} {}", at.x, at.y, at.z), theme::code(11.0), DIM);
        // A box is made when it is let go, single cells while pulling.
        let now = if boxed { r.drag_stopped() || r.clicked() } else { held };
        if copies {
            if now {
                // All that stands there, up to the highest.
                let within = |p: glam::IVec3| p.x >= low.x && p.x <= high.x && if side { p.y >= low.y && p.y <= high.y } else { p.z >= low.z && p.z <= high.z };
                let mut all: Vec<Cell> = cells.iter().filter(|c| within(c.place())).copied().collect();
                let foot = all.iter().map(|c| c.place()).fold(glam::IVec3::MAX, glam::IVec3::min);
                all.iter_mut().for_each(|c| c.at = (c.place() - foot).to_array().map(|v| v as i16));
                self.view.stamp = all;
                self.view.copying = false;
                self.hear.push(Hear::Click(1));
            }
            return;
        }
        const MOST: i32 = 40_000;
        let many = (high - low + 1).element_product();
        if !now || many > MOST {
            return;
        }
        let mut new: Vec<Cell> = cells.iter().filter(|c| { let p = c.place(); p.cmplt(low).any() || p.cmpgt(high).any() }).copied().collect();
        if !take {
            for x in low.x..=high.x {
                for y in low.y..=high.y {
                    for z in low.z..=high.z {
                        new.push(new_cell(glam::IVec3::new(x, y, z)));
                    }
                }
            }
        }
        // (The same as before is no step to take back.)
        let had = cells.iter().find(|c| c.place() == at);
        if !boxed && (take && had.is_none() || !take && had.is_some_and(|h| h.tile == new_cell(at).tile && h.turn == self.view.turns)) {
            return;
        }
        self.put_node(g.clone().with("cells", Value::Cells(Arc::new(new))));
        self.hear.push(Hear::Click(0));
    }

    /// The three axes in the corner: a click looks along one.
    fn shot_corner(&mut self, ui: &egui::Ui) {
        const LONG: f32 = 30.0;
        let c = self.pane.right_top() + vec2(-46.0, 46.0);
        let turn = self.orbit.turn().inverse();
        let mut tips: Vec<(f32, Pos2, usize, bool)> = (0..6).map(|i| {
            let v = turn * [Vec3::X, Vec3::Y, Vec3::Z][i % 3] * if i < 3 { 1.0 } else { -1.0 };
            (v.z, c + vec2(v.x, -v.y) * LONG, i % 3, i < 3)
        }).collect();
        tips.sort_by(|a, b| a.0.total_cmp(&b.0));
        let painter = ui.painter();
        painter.circle_filled(c, LONG + 12.0, Color32::from_black_alpha(70));
        for (_, at, axis, front) in tips {
            let ink = AXES[axis];
            if front {
                painter.line_segment([c, at], Stroke::new(2.0, ink));
            }
            painter.circle(at, if front { 8.0 } else { 5.0 }, if front { ink } else { ink.gamma_multiply(0.3) }, Stroke::NONE);
            if front {
                painter.text(at, Align2::CENTER_CENTER, ["X", "Y", "Z"][axis], theme::heavy(10.0), theme::BASE);
            }
            let r = ui.interact(Rect::from_center_size(at, vec2(16.0, 16.0)), egui::Id::new(("axis", axis, front)), Sense::click());
            if r.clicked() {
                let (yaw, pitch) = match (axis, front) { (0, f) => (if f { FRAC_PI_2 } else { -FRAC_PI_2 }, 0.0), (1, f) => (self.orbit.yaw, if f { -FRAC_PI_2 } else { FRAC_PI_2 }), (_, f) => (if f { 0.0 } else { PI }, 0.0) };
                self.orbit.look(yaw, pitch, true);
            }
        }
    }
}

/// How much more than a thing itself the view shows when it is found.
const ROOM: f32 = 2.2;

/// Without the crumbs of reckoning.
pub(super) fn tidy(v: Vec3) -> Vec3 {
    (v * 1000.0).round() / 1000.0 + Vec3::ZERO
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filling_stays_between_the_walls() {
        let ring: Vec<Cell> = (0..5).flat_map(|x| (0..5).map(move |y| [x, y])).filter(|[x, y]| matches!(x, 0 | 4) || matches!(y, 0 | 4)).map(|[x, y]| Cell { at: [x, y, 0], tile: 1, turn: 0 }).collect();
        let side = [glam::IVec3::X, glam::IVec3::Y];
        assert_eq!(flood(&ring, glam::IVec3::new(2, 2, 0), side).len(), 9, "the hole in the middle");
        assert_eq!(flood(&ring, glam::IVec3::ZERO, side).len(), 16, "the ring itself");
    }
}
