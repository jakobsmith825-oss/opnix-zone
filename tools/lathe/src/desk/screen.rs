//! The screen as something to lay out by hand: widgets are dragged, sized and put into each other
//! on a picture of the finished screen, and whole menus come ready made.

use super::{Desk, Hear, icons::Icon, theme::{self, HOT, Press}};
use crate::{board::share, widgets::{self, Eyes, Laid}};
use bevy_egui::egui::{self, Align2, Color32, CursorIcon, Key as K, Modifiers as M, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2 as V2, vec2};
use glam::Vec2;
use oz_lathe::{project::Project, edit::{Edit, LAST}, kinds::{Group, Kind}, scene::{Id, Node}};

/// The screen everything is measured on.
pub const WHOLE: Vec2 = Vec2::new(1280.0, 720.0);
/// How far things keep away from the edge when they are drawn to it.
const MARGIN: f32 = 24.0;
/// How near a line has to be to draw something to it, and the steps in between, in its units.
const NEAR: f32 = 7.0;
const STEP: f32 = 4.0;
/// How large the knobs are for making something larger, in points.
const KNOB: f32 = 5.0;

/// The nine places something can hang from, as the property says it.
const HANGS: [&str; 9] = ["top left", "top", "top right", "left", "middle", "right", "bottom left", "bottom", "bottom right"];

/// What the hand has hold of.
#[derive(Clone)]
enum Hold {
    /// The whole thing: how far the hand was from its corner.
    All(Vec2),
    /// Its right edge, its lower edge, or both.
    Edge([bool; 2]),
}

/// Laying out the screen.
pub struct Screen {
    /// The view shows the screen, not the world.
    pub on: bool,
    /// Things are drawn to each other and to even steps.
    pub snap: bool,
    /// What is let go hangs from the part of the screen it is in.
    pub by_itself: bool,
    hold: Option<(Id, Hold, bool)>,
    /// Where it would go into: a pile, and before whom.
    into: Option<(Id, Id)>,
    /// Lines something was drawn to: upright or level, and where.
    lines: Vec<(bool, f32)>,
    /// The words of this one are being written.
    words: Option<(Id, &'static str, String)>,
}

impl Default for Screen {
    fn default() -> Self {
        Self { on: false, snap: true, by_itself: true, hold: None, into: None, lines: Vec::new(), words: None }
    }
}

/// The largest screen that fits into this part of the window.
pub fn canvas(pane: Rect) -> Rect {
    const EDGE: f32 = 14.0;
    let room = pane.shrink(EDGE);
    let k = (room.width() / WHOLE.x).min(room.height() / WHOLE.y).max(0.05);
    Rect::from_center_size(room.center(), vec2(WHOLE.x, WHOLE.y) * k)
}

/// The nine parts of the screen by name.
fn part(name: &str) -> Vec2 {
    let i = HANGS.iter().position(|h| *h == name).unwrap_or(0);
    Vec2::new((i % 3) as f32, (i / 3) as f32) * 0.5
}

/// The words `offset` has to have for something with this upper left corner on the whole screen.
fn offset(n: &Node, corner: Vec2, size: Vec2, anchor: &str) -> Vec2 {
    let s = part(anchor);
    let hung = if n.kind == Kind::Label { Vec2::new(corner.x + size.x * s.x, corner.y + n.number("tall") * 0.625) } else { corner + size * s };
    hung - WHOLE * s
}

/// The node like this, hung from there with its corner here.
fn hung(n: &Node, corner: Vec2, size: Vec2, anchor: &str) -> Node {
    let off = offset(n, corner, size, anchor).round();
    n.clone().with("anchor", anchor).with("offset", [off.x, off.y, 0.0])
}

/// Which of its properties is written when one clicks twice.
fn words_of(k: Kind) -> Option<&'static str> {
    Some(match k {
        Kind::Label | Kind::Button | Kind::Switch | Kind::Slider | Kind::Field => "text",
        Kind::Stack | Kind::Menu | Kind::Choices => "title",
        Kind::Tabs | Kind::Slots => "items",
        _ => return None,
    })
}

/// The same thing as large as this. What has no measures of its own gets larger letters or dots.
fn sized(n: &Node, was: Vec2, to: Vec2) -> Node {
    let k = (to / was.max(Vec2::ONE)).max(Vec2::splat(0.05));
    let one = if (k.x - 1.0).abs() > (k.y - 1.0).abs() { k.x } else { k.y };
    let name = match n.kind {
        Kind::Label => "tall",
        Kind::Picture => "scale",
        Kind::Dial | Kind::Slots => "large",
        _ => return n.clone().with("measure", [to.x.max(4.0).round(), to.y.max(4.0).round(), 0.0]),
    };
    let mut n = n.clone();
    let v = n.number(name) * one;
    n.set(name, if n.kind == Kind::Picture { (v * 4.0).round() / 4.0 } else { v.round() }.max(0.25));
    n
}

impl Desk {
    /// The number a node of the open scene has in the view.
    fn there(&self, id: Id) -> Option<Id> {
        let (_, _, stage) = self.stage.as_ref()?;
        stage.lives.iter().find(|(_, l)| *l.from.0 == *self.scene && l.from.1 == id).map(|(k, _)| *k)
    }
    /// The node of the open scene something in the view belongs to.
    fn origin(&self, mut id: Id) -> Option<Id> {
        let (_, _, stage) = self.stage.as_ref()?;
        loop {
            let l = stage.lives.get(&id)?;
            if *l.from.0 == *self.scene {
                return Some(l.from.1);
            }
            id = l.node.parent;
        }
    }
    /// What is chosen, by its numbers in the view.
    pub(super) fn chosen_there(&self) -> Vec<Id> {
        self.chosen.iter().filter_map(|c| self.there(*c)).collect()
    }
    /// Where everything flat stands, and the node of the scene it is.
    fn laid(&self) -> Vec<(Laid, Id)> {
        let Some((_, _, stage)) = &self.stage else { return Vec::new() };
        widgets::lay(stage, Eyes::Maker(&self.chosen_there())).into_iter().filter_map(|p| Some((p.clone(), self.origin(p.id)?))).collect()
    }

    /// The view as the screen of the finished game.
    pub(super) fn screen_view(&mut self, ui: &mut egui::Ui, painter: &egui::Painter, r: &egui::Response) {
        let pane = self.pane;
        let all = canvas(pane);
        let unit = all.width() / WHOLE.x;
        for side in [Rect::from_min_max(pane.min, Pos2::new(pane.max.x, all.min.y)), Rect::from_min_max(Pos2::new(pane.min.x, all.max.y), pane.max), Rect::from_min_max(Pos2::new(pane.min.x, all.min.y), all.left_bottom()), Rect::from_min_max(all.right_top(), Pos2::new(pane.max.x, all.max.y))] {
            painter.rect_filled(side, 0.0, theme::BASE);
        }
        painter.rect_stroke(all, 0.0, Stroke::new(1.0, Color32::from_white_alpha(60)), StrokeKind::Outside);
        painter.text(all.left_top() + vec2(4.0, -2.0), Align2::LEFT_BOTTOM, "1280 x 720", theme::heavy(9.0), theme::DIM);
        let to = |v: Vec2| all.min + vec2(v.x, v.y) * unit;
        let from = |p: Pos2| Vec2::new(p.x - all.min.x, p.y - all.min.y) / unit;
        let rect = |p: &Laid| Rect::from_min_size(to(p.on(WHOLE)), vec2(p.size.x, p.size.y) * unit);
        let laid = self.laid();
        let hand = ui.input(|i| i.pointer.hover_pos()).filter(|_| r.hovered() || r.dragged());
        let under = |p: Pos2| laid.iter().rev().find(|(l, _)| rect(l).contains(p));
        if laid.is_empty() {
            painter.text(all.center(), Align2::CENTER_CENTER, "NOTHING ON THE SCREEN YET: ADD A WIDGET, OR SOMETHING READY MADE", theme::heavy(13.0), theme::DIM);
        }

        // Knobs of what is chosen.
        let one = self.chosen.last().and_then(|c| laid.iter().find(|(_, id)| id == c)).cloned();
        let mut knob = None;
        for (p, id) in &laid {
            if self.chosen.contains(id) {
                painter.rect_stroke(rect(p), 2.0, Stroke::new(2.0, HOT), StrokeKind::Outside);
            }
        }
        if let Some((p, _)) = &one {
            let b = rect(p);
            for (at, ways, look) in [(b.right_center(), [true, false], CursorIcon::ResizeHorizontal), (b.center_bottom(), [false, true], CursorIcon::ResizeVertical), (b.right_bottom(), [true, true], CursorIcon::ResizeNwSe)] {
                let near = hand.is_some_and(|h| h.distance(at) < KNOB * 2.0);
                if near {
                    knob = Some((ways, look));
                }
                painter.rect(Rect::from_center_size(at, V2::splat(KNOB * 2.0)), 2.0, if near { HOT } else { theme::BASE }, Stroke::new(1.5, HOT), StrokeKind::Middle);
            }
            // Where it hangs.
            if p.pile.is_none() {
                let s = share(p.at);
                let (a, z) = (to(WHOLE * s), b.min + vec2(b.width() * s.x, b.height() * s.y));
                painter.extend(egui::Shape::dashed_line(&[a, z], Stroke::new(1.0, HOT.gamma_multiply(0.7)), 5.0, 4.0));
                painter.circle_filled(a, 4.0, HOT);
            }
        }
        if let Some((p, _)) = hand.filter(|_| knob.is_none() && self.screen.hold.is_none()).and_then(under) {
            painter.rect_stroke(rect(p), 2.0, Stroke::new(1.0, Color32::from_white_alpha(120)), StrokeKind::Outside);
        }
        if let Some((_, look)) = knob {
            ui.ctx().set_cursor_icon(look);
        }

        // Taking hold.
        let more = ui.input(|i| i.modifiers.shift || i.modifiers.command);
        if ui.input(|i| i.pointer.primary_pressed()) && let Some(h) = hand && self.screen.words.is_none() {
            if let (Some((ways, _)), Some((_, id))) = (knob, &one) {
                self.screen.hold = Some((*id, Hold::Edge(ways), false));
            } else if let Some((p, id)) = under(h) {
                // (What is chosen stays in the hand, though something lies in it.)
                let (p, id) = one.as_ref().filter(|(o, _)| rect(o).contains(h) && !more && laid.iter().any(|(l, _)| l.pile == Some(o.id) && l.id == p.id) && ui.input(|i| i.modifiers.alt)).map_or((p, id), |(p, id)| (p, id));
                if !self.chosen.contains(id) || more {
                    self.choose(*id, more);
                    self.hear.push(Hear::Click(0));
                }
                self.screen.hold = Some((*id, Hold::All(from(h) - p.on(WHOLE)), false));
            } else if !more {
                self.chosen.clear();
            }
        }
        if r.double_clicked() && let Some((_, id)) = hand.and_then(under) && let Some(n) = self.sheet().and_then(|s| s.node(*id)) && let Some(word) = words_of(n.kind) {
            self.screen.words = Some((*id, word, n.text(word)));
            self.screen.hold = None;
        }
        self.screen_pull(ui, painter, &laid, from, rect);
        for (upright, at) in &self.screen.lines {
            let (a, b) = if *upright { (Vec2::new(*at, 0.0), Vec2::new(*at, WHOLE.y)) } else { (Vec2::new(0.0, *at), Vec2::new(WHOLE.x, *at)) };
            painter.line_segment([to(a), to(b)], Stroke::new(1.0, Color32::from_rgb(90, 200, 255)));
        }
        self.screen_words(ui, &laid, rect);
        self.screen_keys(ui);
    }

    /// Something is pulled about or made larger.
    fn screen_pull(&mut self, ui: &egui::Ui, painter: &egui::Painter, laid: &[(Laid, Id)], from: impl Fn(Pos2) -> Vec2, rect: impl Fn(&Laid) -> Rect) {
        self.screen.lines.clear();
        let Some((id, hold, moved)) = self.screen.hold.clone() else { return };
        let (p, down, up) = ui.input(|i| (i.pointer.interact_pos(), i.pointer.primary_down(), i.pointer.primary_released()));
        let far = ui.input(|i| i.pointer.press_origin().zip(p).is_some_and(|(a, b)| a.distance(b) > 4.0));
        let moved = moved || far;
        let (Some(p), Some((l, _)), Some(n)) = (p, laid.iter().find(|l| l.1 == id), self.sheet().and_then(|s| s.node(id)).cloned()) else {
            self.screen.hold = None;
            return;
        };
        let free = ui.input(|i| i.modifiers.command) == self.screen.snap;
        if moved && down {
            match &hold {
                Hold::Edge(ways) => {
                    let mut far = from(p);
                    if !free {
                        far = self.drawn_to(laid, id, far, Vec2::ZERO, *ways);
                    }
                    let to = Vec2::new(if ways[0] { far.x - l.on(WHOLE).x } else { l.size.x }, if ways[1] { far.y - l.on(WHOLE).y } else { l.size.y }).max(Vec2::splat(4.0));
                    let new = sized(&n, l.size, to);
                    // (Its corner stays where it is, wherever it hangs.)
                    let new = if l.pile.is_none() && new.kind != Kind::Label { hung(&new, l.on(WHOLE), if new.kind.prop("measure").is_some() { to } else { l.size * new.number(if n.kind == Kind::Picture { "scale" } else { "large" }) / n.number(if n.kind == Kind::Picture { "scale" } else { "large" }).max(0.01) }, &n.text("anchor")) } else { new };
                    if new != n {
                        self.put_node(new);
                    }
                }
                Hold::All(off) => {
                    ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
                    // Into something that puts its things in order?
                    let within = |mut q: Option<Id>| loop {
                        match q {
                            Some(k) if k == l.id => return true,
                            Some(k) => q = laid.iter().find(|x| x.0.id == k).and_then(|x| x.0.pile),
                            None => return false,
                        }
                    };
                    let home = laid.iter().rev().find(|(q, _)| q.kind.piles() && !within(Some(q.id)) && n.kind != Kind::Menu && rect(q).contains(p)).cloned();
                    self.screen.into = home.as_ref().map(|(q, home)| {
                        painter.rect_stroke(rect(q), 3.0, Stroke::new(2.0, Color32::from_rgb(90, 200, 255)), StrokeKind::Outside);
                        let kids: Vec<_> = laid.iter().filter(|k| k.0.pile == Some(q.id) && k.1 != id).collect();
                        // The first one that lies behind the hand, as one reads.
                        let next = kids.iter().find(|(k, _)| {
                            let b = rect(k);
                            if kids.iter().any(|(o, _)| (rect(o).center().y - b.center().y).abs() < 2.0 && o.id != k.id) { p.y < b.top() || p.y < b.bottom() && p.x < b.center().x } else { p.y < b.center().y }
                        });
                        if let Some(b) = next.map(|k| rect(&k.0)) {
                            let row = kids.iter().filter(|(o, _)| (rect(o).center().y - b.center().y).abs() < 2.0).count() > 1;
                            let ends = if row { [b.left_top(), b.left_bottom()] } else { [b.left_top(), b.right_top()] };
                            painter.line_segment(ends.map(|e| e - if row { vec2(3.0, 0.0) } else { vec2(0.0, 3.0) }), Stroke::new(3.0, HOT));
                        }
                        (*home, next.map_or(LAST, |k| k.1))
                    });
                    if l.pile.is_some() || self.screen.into.is_some() {
                        // (It moves when it is let go: here is where the hand has it.)
                        let b = rect(l);
                        painter.rect(b.translate(p - (b.min + vec2(off.x, off.y) * (b.width() / l.size.x.max(1.0)))), 4.0, HOT.gamma_multiply(0.25), Stroke::new(1.5, HOT), StrokeKind::Inside);
                    } else {
                        let mut corner = from(p) - *off;
                        if !free {
                            corner = self.drawn_to(laid, id, corner, l.size, [true, true]);
                        }
                        let new = hung(&n, corner, l.size, &n.text("anchor"));
                        if new != n {
                            self.put_node(new);
                        }
                    }
                }
            }
            self.screen.hold = Some((id, hold, true));
            return;
        }
        if up && moved && let Hold::All(off) = hold {
            let into = self.screen.into.take();
            let home = l.pile.and_then(|q| laid.iter().find(|x| x.0.id == q)).map(|x| x.1);
            let now = |d: &Self| d.sheet().and_then(|s| s.node(id)).cloned().unwrap_or(n.clone());
            match into {
                Some((pile, before)) => {
                    let new = Node { parent: pile, ..now(self) };
                    self.edit(vec![Edit::Node { scene: self.scene.clone(), node: Box::new(new), before: Some(before) }]);
                    self.hear.push(Hear::Click(1));
                }
                None => {
                    let mut new = now(self);
                    let corner = if home.is_some() { from(p) - off } else { l.on(WHOLE) };
                    if let Some(home) = home {
                        // Out of its pile, and beside it from now on.
                        new.parent = self.sheet().and_then(|s| s.node(home)).map_or(0, |h| h.parent);
                    }
                    let anchor = if self.screen.by_itself {
                        let mid = (corner + l.size * 0.5) / WHOLE;
                        let third = |v: f32| (v * 3.0).floor().clamp(0.0, 2.0) as usize;
                        HANGS[third(mid.y) * 3 + third(mid.x)].to_string()
                    } else {
                        new.text("anchor")
                    };
                    let new = hung(&new, corner, l.size, &anchor);
                    self.edit(vec![Edit::Node { scene: self.scene.clone(), node: Box::new(new), before: home.map(|_| LAST) }]);
                }
            }
        }
        if !down {
            (self.screen.hold, self.screen.into) = (None, None);
        }
    }

    /// A corner drawn to what is near: edges and middles of the screen and of the others, else
    /// even steps. Only along these ways.
    fn drawn_to(&mut self, laid: &[(Laid, Id)], id: Id, corner: Vec2, size: Vec2, ways: [bool; 2]) -> Vec2 {
        let mut out = corner;
        for i in (0..2).filter(|i| ways[*i]) {
            let whole = WHOLE[i];
            let mut lines = vec![MARGIN, whole * 0.5, whole - MARGIN];
            for (o, _) in laid.iter().filter(|(o, other)| *other != id && o.pile.is_none() && o.kind != Kind::Panel) {
                let a = o.on(WHOLE)[i];
                lines.extend([a, a + o.size[i] * 0.5, a + o.size[i]]);
            }
            let best = lines.iter().flat_map(|l| [0.0, 0.5, 1.0].map(|k| (*l, l - (corner[i] + size[i] * k)))).filter(|b| b.1.abs() < NEAR).min_by(|a, b| a.1.abs().total_cmp(&b.1.abs()));
            out[i] = match best {
                Some((line, by)) => {
                    self.screen.lines.push((i == 0, line));
                    corner[i] + by
                }
                None => (corner[i] / STEP).round() * STEP,
            };
        }
        out
    }

    /// The words of a widget, written where they stand.
    fn screen_words(&mut self, ui: &mut egui::Ui, laid: &[(Laid, Id)], rect: impl Fn(&Laid) -> Rect) {
        let Some((id, word, mut text)) = self.screen.words.take() else { return };
        let Some((p, _)) = laid.iter().find(|l| l.1 == id) else { return };
        let b = rect(p);
        let place = Rect::from_center_size(Pos2::new(b.center().x, b.top() + 14.0_f32.min(b.height() * 0.5)), vec2(b.width().max(200.0), 28.0));
        let field = ui.put(place, egui::TextEdit::singleline(&mut text).font(theme::heavy(14.0)).horizontal_align(egui::Align::Center).id_salt("words"));
        if !field.has_focus() && !field.lost_focus() {
            field.request_focus();
        }
        let (esc, done) = ui.input(|i| (i.key_pressed(K::Escape), i.key_pressed(K::Enter) || i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !place.contains(p))));
        if done || field.lost_focus() && !esc {
            if let Some(n) = self.sheet().and_then(|s| s.node(id)).cloned() {
                self.put_node(n.with(word, text));
            }
        } else if !esc {
            self.screen.words = Some((id, word, text));
        }
    }

    /// The arrows move what is chosen a little.
    fn screen_keys(&mut self, ui: &egui::Ui) {
        if self.boxed || ui.ctx().text_edit_focused() {
            return;
        }
        let mut by = Vec2::ZERO;
        for (key, way) in [(K::ArrowLeft, -Vec2::X), (K::ArrowRight, Vec2::X), (K::ArrowUp, -Vec2::Y), (K::ArrowDown, Vec2::Y)] {
            by += way * ui.input_mut(|i| i.count_and_consume_key(M::NONE, key) as f32 + 10.0 * i.count_and_consume_key(M::SHIFT, key) as f32);
        }
        if by != Vec2::ZERO {
            self.each_flat(|n| {
                let off = n.vec("offset") + by.extend(0.0);
                n.set("offset", off);
            });
        }
    }

    /// Changes everything flat that is chosen, in one step.
    fn each_flat(&mut self, change: impl Fn(&mut Node)) {
        let Some(s) = self.sheet() else { return };
        let all = self.chosen.iter().filter_map(|c| s.node(*c)).filter(|n| n.kind.flat()).cloned();
        let edits = all.map(|mut n| {
            change(&mut n);
            Edit::Node { scene: self.scene.clone(), node: Box::new(n), before: None }
        }).collect();
        self.edit(edits);
    }

    /// Those chosen that hang by themselves, with where they are.
    fn hanging(&self) -> Vec<(Node, Laid)> {
        let Some(s) = self.sheet() else { return Vec::new() };
        self.laid().into_iter().filter(|(p, id)| p.pile.is_none() && self.chosen.contains(id)).filter_map(|(p, id)| Some((s.node(id)?.clone(), p))).collect()
    }

    /// In line with each other, or with the screen if only one is chosen: 0 is the left or
    /// upper edge, 0.5 the middle, 1 the other edge.
    fn line_up(&mut self, axis: usize, k: f32) {
        let all = self.hanging();
        let (mut low, mut high) = (MARGIN, WHOLE[axis] - MARGIN);
        if all.len() > 1 {
            low = all.iter().map(|(_, p)| p.on(WHOLE)[axis]).fold(f32::MAX, f32::min);
            high = all.iter().map(|(_, p)| p.on(WHOLE)[axis] + p.size[axis]).fold(f32::MIN, f32::max);
        }
        let edits = all.into_iter().map(|(n, p)| {
            let mut c = p.on(WHOLE);
            c[axis] = low + (high - low - p.size[axis]) * k;
            Edit::Node { scene: self.scene.clone(), node: Box::new(hung(&n, c, p.size, &n.text("anchor"))), before: None }
        }).collect();
        self.edit(edits);
    }

    /// What is chosen goes into a pile, in the order one reads it.
    fn pile_up(&mut self, across: bool) {
        let mut all = self.hanging();
        if all.is_empty() {
            return self.say("CHOOSE SOME WIDGETS FIRST", true);
        }
        all.sort_by(|a, b| { let k = |p: &Laid| if across { p.on(WHOLE).x } else { p.on(WHOLE).y }; k(&a.1).total_cmp(&k(&b.1)) });
        let Some(s) = self.sheet() else { return };
        let corner = all.iter().map(|a| a.1.on(WHOLE)).fold(Vec2::MAX, Vec2::min);
        let id = s.free();
        let parent = all[0].0.parent;
        let mut pile = Node::new(Kind::Stack, s.free_name(parent, "Stack")).with("way", if across { "across" } else { "down" }).with("anchor", "top left").with("offset", [corner.x, corner.y, 0.0]);
        (pile.id, pile.parent) = (id, parent);
        let new = |node: Node, before| Edit::Node { scene: self.scene.clone(), node: Box::new(node), before };
        let mut edits = vec![new(pile, None)];
        edits.extend(all.into_iter().map(|(n, _)| new(Node { parent: id, ..n }, Some(LAST))));
        self.chosen = vec![id];
        self.edit(edits);
    }

    /// The buttons over the screen.
    pub(super) fn screen_tools(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            if theme::press(ui, Icon::Back, "WORLD", Press::Quiet).on_hover_text("Back to the world (B)").clicked() {
                self.screen.on = false;
            }
            ui.separator();
            theme::menu(ui, Icon::Plus, "WIDGET", |ui| {
                ui.set_width(200.0);
                for k in Kind::ALL.iter().filter(|k| k.facts().group == Group::Screen) {
                    let r = ui.horizontal(|ui| {
                        theme::kind_sign(ui, *k);
                        ui.add(egui::Button::selectable(false, k.facts().name).right_text("").min_size(vec2(ui.available_width(), 20.0)))
                    }).inner.on_hover_text(k.facts().about);
                    if r.clicked() {
                        self.new_widget(*k);
                        ui.close();
                    }
                }
            });
            theme::menu(ui, Icon::Kind(Kind::Menu), "READY MADE", |ui| {
                ui.set_width(210.0);
                for (name, about, make) in READY {
                    if ui.add(egui::Button::selectable(false, *name).right_text("").min_size(vec2(ui.available_width(), 22.0))).on_hover_text(*about).clicked() {
                        let nodes = make(&self.project);
                        let top = self.sheet().and_then(|s| s.top()).map_or(0, |t| t.id);
                        self.plant(nodes, top);
                        self.hear.push(Hear::Click(1));
                        ui.close();
                    }
                }
            });
            ui.separator();
            if theme::tool(ui, self.screen.snap, None, "STEPS").on_hover_text("Things are drawn to each other and to even steps. Hold Ctrl for the other way").clicked() {
                self.screen.snap = !self.screen.snap;
            }
            theme::menu(ui, Icon::Pick, "HANGS FROM", |ui| {
                ui.set_min_width(170.0);
                let now = self.hanging();
                ui.label(theme::dim("Where it stays when the window has another form."));
                egui::Grid::new("nine").spacing(vec2(4.0, 4.0)).show(ui, |ui| {
                    for (i, h) in HANGS.iter().enumerate() {
                        let on = now.iter().any(|(n, _)| n.is("anchor", h));
                        let (at, r) = ui.allocate_exact_size(vec2(44.0, 28.0), Sense::click());
                        ui.painter().rect(at, 4.0, if on { HOT } else if r.hovered() { theme::PLATE } else { theme::BASE }, Stroke::new(1.0, theme::OVER), StrokeKind::Inside);
                        let s = part(h);
                        ui.painter().circle_filled(at.shrink(8.0).lerp_inside(vec2(s.x, s.y)), 4.0, if on { theme::BASE } else { HOT });
                        if r.on_hover_text(*h).clicked() {
                            let edits = now.iter().map(|(n, p)| Edit::Node { scene: self.scene.clone(), node: Box::new(hung(n, p.on(WHOLE), p.size, h)), before: None }).collect();
                            self.edit(edits);
                        }
                        if i % 3 == 2 {
                            ui.end_row();
                        }
                    }
                });
                ui.horizontal(|ui| {
                    theme::tick(ui, &mut self.screen.by_itself);
                    ui.label("BY ITSELF").on_hover_text("What is let go hangs from the part of the screen it is in");
                });
            });
            theme::menu(ui, Icon::Both, "LINE UP", |ui| {
                ui.set_min_width(200.0);
                for (word, axis, k) in [("LEFT EDGES", 0, 0.0), ("MIDDLES", 0, 0.5), ("RIGHT EDGES", 0, 1.0), ("UPPER EDGES", 1, 0.0), ("MIDDLES, UP AND DOWN", 1, 0.5), ("LOWER EDGES", 1, 1.0)] {
                    if ui.button(word).clicked() {
                        self.line_up(axis, k);
                        ui.close();
                    }
                }
                ui.separator();
                for (word, across) in [("INTO A STACK, DOWN", false), ("INTO A STACK, ACROSS", true)] {
                    if ui.button(word).clicked() {
                        self.pile_up(across);
                        ui.close();
                    }
                }
            });
        });
    }

    /// A new widget: into the pile that is chosen, else in the middle of the screen.
    fn new_widget(&mut self, kind: Kind) {
        let Some(s) = self.sheet() else { return };
        let top = s.top().map_or(0, |t| t.id);
        // (Beside what is chosen, if that is in a pile.)
        let pile = |id: Id| s.node(id).filter(|n| n.kind.piles()).map(|n| n.id);
        let into = self.chosen.last().and_then(|c| pile(*c).or_else(|| pile(s.node(*c)?.parent))).filter(|_| kind != Kind::Menu);
        let sprite = self.project.sprites.keys().next().cloned().unwrap_or_default();
        let n = Node::new(kind, kind.facts().name).with("anchor", "middle").with("offset", [0.0, 0.0, 0.0]);
        let n = match kind {
            Kind::Label => n.with("text", "WORDS"),
            Kind::Picture => n.with("sprite", sprite).with("scale", 4.0),
            Kind::Stack => n.with("measure", [240.0, 120.0, 0.0]),
            Kind::Menu => n.with("title", "MENU").with("measure", [320.0, 200.0, 0.0]),
            Kind::Slots => n.with("items", sprite),
            _ => n,
        };
        self.plant(vec![n], into.unwrap_or(top));
        self.hear.push(Hear::Click(1));
    }
}

// ---- Ready made -------------------------------------------------------------------------------

/// A whole screen or a part of one: its name, what it is for, and its nodes.
type Ready = (&'static str, &'static str, fn(&Project) -> Vec<Node>);

/// Everything that comes ready made.
const READY: &[Ready] = &[
    ("MAIN MENU", "A title with PLAY and OPTIONS. PLAY shuts it and the game begins; nothing has to be written", main_menu),
    ("PAUSE AND OPTIONS", "Volume, a switch and a way back", |_| options(1, 0, false)),
    ("HEALTH AND SCORE", "Bars and numbers in the corners. They show the variables health, magic and score", health),
    ("BAG WITH TABS", "Places for things, a map and quests behind each other", bag),
    ("SHOP", "Things with a price. Buttons are faint while they cannot be pressed", shop),
    ("HOTBAR", "A row of places at the lower edge, one of them lit", hotbar),
    ("RADAR AND DIAL", "A small map and a ring that fills", radar),
    ("SAY SOMETHING", "A box for words at the lower edge", words_box),
];

/// A node with a number and what it is in, for [`Desk::plant`], which gives it a new one.
fn at(id: Id, parent: Id, kind: Kind, name: &str) -> Node {
    let mut n = Node::new(kind, name);
    (n.id, n.parent) = (id, parent);
    n
}
fn hang(n: Node, anchor: &str, x: f32, y: f32) -> Node {
    n.with("anchor", anchor).with("offset", [x, y, 0.0])
}

fn options(id: Id, under: Id, open: bool) -> Vec<Node> {
    vec![
        hang(at(id, under, Kind::Menu, "Options"), "middle", 0.0, 0.0).with("title", "OPTIONS").with("open", open).with("measure", [380.0, 0.0, 0.0]),
        at(id + 1, id, Kind::Slider, "Speed").with("text", "HOW FAST").with("low", 1.0),
        at(id + 2, id, Kind::Switch, "Hints").with("text", "SHOW HINTS"),
        at(id + 3, id, Kind::Field, "Name"),
        at(id + 4, id, Kind::Button, "Back").with("text", "BACK").with("does", "shut"),
    ]
}

fn main_menu(p: &Project) -> Vec<Node> {
    let mut out = vec![
        hang(at(1, 0, Kind::Menu, "Main menu"), "left", 90.0, 0.0).with("title", p.about.title.clone()).with("back", false).with("measure", [320.0, 0.0, 0.0]).with("dim", 0.3),
        at(2, 1, Kind::Button, "Play").with("text", "PLAY").with("does", "shut"),
        at(3, 1, Kind::Button, "To options").with("text", "OPTIONS").with("does", "open").with("menu", "Options"),
    ];
    out.extend(options(10, 0, false));
    out
}

fn health(_: &Project) -> Vec<Node> {
    vec![
        hang(at(1, 0, Kind::Stack, "Health"), "top left", 24.0, 24.0).with("gap", 8.0).with("pad", 12.0).with("cover", 0.55),
        at(2, 1, Kind::Bar, "Health bar").with("shows", "health").with("full", 70.0).with("most", 100.0).with("color", "#ff4a5a").with("measure", [260.0, 16.0, 0.0]),
        at(3, 1, Kind::Bar, "Magic bar").with("shows", "magic").with("full", 40.0).with("most", 100.0).with("color", "#4a9aff").with("measure", [260.0, 10.0, 0.0]),
        hang(at(4, 0, Kind::Label, "Score"), "top right", -28.0, 40.0).with("text", "SCORE {score}").with("tall", 30.0).with("loud", true).with("color", "gold"),
    ]
}

fn bag(p: &Project) -> Vec<Node> {
    let mine: Vec<String> = p.sprites.keys().take(3).cloned().collect();
    vec![
        hang(at(1, 0, Kind::Menu, "Bag"), "middle", 0.0, 0.0).with("title", "BAG").with("open", false),
        at(2, 1, Kind::Tabs, "Pages").with("items", "ITEMS | MAP | QUESTS").with("measure", [150.0, 36.0, 0.0]),
        at(3, 2, Kind::Slots, "Items").with("many", 18.0).with("columns", 6.0).with("large", 68.0).with("gap", 8.0).with("items", mine.join(" | ")),
        at(4, 2, Kind::Radar, "Map").with("measure", [440.0, 220.0, 0.0]).with("round", 12.0).with("turns", false),
        at(5, 2, Kind::Stack, "Quests").with("cover", 0.0),
        at(6, 5, Kind::Label, "First quest").with("text", "* FIND THE KEY").with("tall", 20.0),
        at(7, 5, Kind::Label, "Second quest").with("text", "* OPEN THE GATE").with("tall", 20.0),
    ]
}

fn shop(p: &Project) -> Vec<Node> {
    let mut mine = p.sprites.keys().cloned().cycle();
    let mut out = vec![
        hang(at(1, 0, Kind::Menu, "Shop"), "middle", 0.0, 0.0).with("title", "WHAT WILL IT BE?").with("open", false).with("stops", "me"),
        at(2, 1, Kind::Label, "Gold").with("text", "YOU HAVE {gold} GOLD").with("tall", 18.0).with("color", "gold"),
        at(3, 1, Kind::Stack, "Shelf").with("way", "rows").with("columns", 2.0).with("cover", 0.0),
        at(20, 1, Kind::Button, "Leave").with("text", "LEAVE").with("does", "shut"),
    ];
    for (i, word) in ["POTION  5", "SWORD  40", "SHIELD  30", "ARROWS  10"].into_iter().enumerate() {
        out.push(at(4 + i as Id, 3, Kind::Button, word.split(' ').next().unwrap_or(word)).with("text", word).with("sprite", mine.next().unwrap_or_default()).with("measure", [230.0, 64.0, 0.0]));
    }
    out
}

fn hotbar(p: &Project) -> Vec<Node> {
    let mine: Vec<String> = p.sprites.keys().take(4).cloned().collect();
    vec![hang(at(1, 0, Kind::Slots, "Hotbar"), "bottom", 0.0, -20.0).with("many", 8.0).with("columns", 8.0).with("at", 1.0).with("items", mine.join(" | "))]
}

fn radar(_: &Project) -> Vec<Node> {
    vec![hang(at(1, 0, Kind::Radar, "Radar"), "top right", -24.0, 24.0), hang(at(2, 0, Kind::Dial, "Charge"), "bottom right", -24.0, -24.0).with("full", 0.7)]
}

fn words_box(_: &Project) -> Vec<Node> {
    vec![
        hang(at(1, 0, Kind::Stack, "Says"), "bottom", 0.0, -28.0).with("title", "OLD MARN").with("line", "middle").with("measure", [760.0, 120.0, 0.0]),
        at(2, 1, Kind::Label, "Words").with("text", "THE GATE IS SHUT, AND THE KEY IS LOST.\nWILL YOU LOOK FOR IT?").with("tall", 22.0),
    ]
}

/// Used by the drawing: the maker sees names of keys as they are written.
pub(super) fn no_keys(_: &str) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thing_stays_where_it_is_whatever_it_hangs_from() {
        for kind in [Kind::Bar, Kind::Label, Kind::Menu] {
            let n = Node::new(kind, "n");
            let (corner, size) = (Vec2::new(300.0, 200.0), Vec2::new(100.0, 40.0));
            for h in HANGS {
                let m = hung(&n, corner, size, h);
                let hangs = WHOLE * part(h) + m.vec("offset").truncate();
                let back = if kind == Kind::Label { Vec2::new(hangs.x - size.x * part(h).x, hangs.y - m.number("tall") * 0.625) } else { hangs - size * part(h) };
                assert!((back - corner).abs().max_element() <= 0.6, "{kind:?} {h}: {back}");
            }
        }
    }

    #[test]
    fn what_comes_ready_made_is_whole() {
        let d = Project::fresh("TRY");
        for (name, _, make) in READY {
            let nodes = make(&d);
            assert!(nodes.iter().all(|n| n.parent == 0 || nodes.iter().any(|m| m.id == n.parent)), "{name}");
            for n in nodes.iter().filter(|n| n.is_button_that("open")) {
                assert!(nodes.iter().any(|m| m.name == n.text("menu")), "{name}");
            }
        }
    }

    trait That {
        fn is_button_that(&self, does: &str) -> bool;
    }
    impl That for Node {
        fn is_button_that(&self, does: &str) -> bool {
            self.kind == Kind::Button && self.is("does", does)
        }
    }
}
