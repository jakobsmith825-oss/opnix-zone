//! Where one is and was: the scenes that are open, side by side, each as one left it; the way back
//! to the places before; and all of it kept for the next time.

use super::parts::{self, Tip};
use super::{Desk, SPACES, Space, gizmo::Orbit, icons::{self, Icon}, theme::{self, DIM, HOT, INK, SOFT}};
use bevy_egui::egui::{self, Sense, vec2};
use glam::Vec3;
use gos_core::{doc::Shelf, guide, scene::Id};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How many places are kept to go back to.
const TRAIL: usize = 60;

/// One place: the workspace, and what is open in it.
pub type Where = (Space, String);

/// How the view of a scene was left.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Left {
    at: Vec3,
    /// Yaw, pitch and distance.
    turn: [f32; 3],
    flat: bool,
}

/// The open scenes and the way that was gone.
#[derive(Default)]
pub struct Tabs {
    /// Scenes side by side over the view.
    pub scenes: Vec<String>,
    /// How each was left, and what was chosen in it.
    views: BTreeMap<String, (Orbit, Vec<Id>)>,
    /// Those that were closed, the last one last.
    closed: Vec<String>,
    trail: Vec<Where>,
    /// Which of them is now.
    at: usize,
    /// The panels at the sides are away.
    pub wide: bool,
}

impl Tabs {
    /// Whether there is a place to go back to, and one to go ahead to.
    pub fn ways(&self) -> (bool, bool) {
        (self.at > 0, self.at + 1 < self.trail.len())
    }
    /// The places one was at, the newest first.
    pub fn last(&self) -> impl Iterator<Item = &Where> {
        self.trail.iter().rev()
    }
}

/// What is kept of it in the game's folder.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Seat {
    space: usize,
    scene: String,
    scenes: Vec<String>,
    open: BTreeMap<String, String>,
    views: BTreeMap<String, Left>,
}

impl Desk {
    /// Another scene comes to the front, as it was left.
    pub(super) fn turn_to(&mut self, scene: &str) {
        if self.scene == scene || !self.project.scenes.contains_key(scene) {
            return;
        }
        self.tabs.views.insert(self.scene.clone(), (Orbit { aim: None, ..self.orbit }, self.chosen.clone()));
        self.scene = scene.into();
        self.chosen.clear();
        if !self.tabs.scenes.iter().any(|s| s == scene) {
            self.tabs.scenes.push(scene.into());
        }
        match self.tabs.views.get(scene).cloned() {
            Some((orbit, chosen)) => {
                self.orbit = orbit;
                self.chosen = chosen.into_iter().filter(|c| self.sheet().is_some_and(|s| s.node(*c).is_some())).collect();
            }
            None => self.look_at_start(),
        }
    }

    /// The scene next to this one.
    pub(super) fn next_scene(&mut self, back: bool) {
        let all = &self.tabs.scenes;
        let Some(i) = all.iter().position(|s| *s == self.scene) else { return };
        let to = all[(i + if back { all.len() - 1 } else { 1 }) % all.len()].clone();
        self.turn_to(&to);
    }
    pub(super) fn close_scene(&mut self, name: &str) {
        let Some(i) = self.tabs.scenes.iter().position(|s| s == name).filter(|_| self.tabs.scenes.len() > 1) else { return };
        if self.scene == name {
            let to = self.tabs.scenes[if i > 0 { i - 1 } else { 1 }].clone();
            self.turn_to(&to);
        }
        self.tabs.scenes.remove(i);
        self.tabs.closed.push(name.into());
    }

    pub(super) fn place_now(&self) -> Where {
        let what = match self.space {
            Space::Scene => self.scene.clone(),
            Space::Bench(s) => self.opened(s).unwrap_or_default(),
            Space::Help => self.help.page.clone(),
            Space::Game => String::new(),
        };
        (self.space, what)
    }
    /// Notes where one is, for the way back.
    pub(super) fn follow_places(&mut self) {
        let here = self.place_now();
        // (What is gone, or has another name, is no tab any more.)
        let scenes = &self.project.scenes;
        self.tabs.scenes.retain(|s| scenes.contains_key(s));
        if !self.tabs.scenes.contains(&self.scene) {
            self.tabs.scenes.push(self.scene.clone());
        }
        let t = &mut self.tabs;
        if t.trail.get(t.at) == Some(&here) {
            return;
        }
        t.trail.truncate(t.at + 1);
        t.trail.push(here);
        if t.trail.len() > TRAIL {
            t.trail.remove(0);
        }
        t.at = t.trail.len() - 1;
    }
    /// Back to the place before, or ahead again.
    pub(super) fn walk_back(&mut self, ahead: bool) {
        let at = if ahead { self.tabs.at + 1 } else { self.tabs.at.wrapping_sub(1) };
        let Some((space, what)) = self.tabs.trail.get(at).cloned() else { return };
        self.tabs.at = at;
        self.space = space;
        match space {
            Space::Scene => self.turn_to(&what),
            Space::Bench(s) if self.project.names(s).contains(&what) => {
                self.open.insert(s, what);
            }
            Space::Help => self.help.open(&what),
            _ => {}
        }
        // (If it is gone, here is as good a place to go on from.)
        self.tabs.trail[at] = self.place_now();
    }
    /// The way to what is open: the workspace, the thing, and every node down to the chosen one.
    /// Each leads to where it says. What finds no room is left out in the middle.
    pub(super) fn crumbs(&mut self, ui: &mut egui::Ui) {
        /// What stands between two.
        const GAP: f32 = 16.0;
        /// Longer names are cut.
        const LONG: usize = 24;
        #[derive(Clone)]
        enum To {
            Shelf(Shelf),
            Node(Id),
            Top,
            Page(&'static str),
            Here,
        }
        let mut all: Vec<(String, To)> = match self.space {
            Space::Scene => vec![("Scenes".into(), To::Shelf(Shelf::Scenes)), (theme::nice(&self.scene), To::Top)],
            Space::Bench(s) => {
                let mut v = vec![(theme::nice(s.folder()), To::Shelf(s))];
                v.extend(self.opened(s).map(|n| (theme::nice(n), To::Here)));
                v
            }
            Space::Game => vec![("Game".into(), To::Here)],
            Space::Help => vec![("Help".into(), To::Page(guide::FIRST)), (super::help::title(&self.help.page), To::Here)],
        };
        if self.space == Space::Scene && let (Some(s), Some(n)) = (self.sheet(), self.node()) {
            let mut line = Vec::new();
            let mut at = Some(n);
            // (The top is the scene itself.)
            while let Some(n) = at.filter(|n| n.parent != 0 && line.len() < s.nodes.len()) {
                line.push((n.name.clone(), To::Node(n.id)));
                at = s.node(n.parent);
            }
            all.extend(line.into_iter().rev());
        }
        let last = all.len() - 1;
        let mut shown: Vec<_> = all.into_iter().enumerate().map(|(i, (word, to))| {
            let word = if word.chars().count() > LONG { word.chars().take(LONG - 1).chain(['…']).collect() } else { word };
            let g = ui.painter().layout_no_wrap(word, egui::FontId::proportional(14.0), egui::Color32::PLACEHOLDER);
            (g, to, i == last)
        }).collect();
        let room = ui.available_width() - 8.0;
        let wide = |v: &[(std::sync::Arc<egui::Galley>, To, bool)]| v.iter().map(|c| c.0.size().x + GAP).sum::<f32>();
        let mut left_out = false;
        while shown.len() > 1 && wide(&shown) + if left_out { GAP * 2.0 } else { 0.0 } > room {
            // (First what is in the middle, then the front; where one is stays.)
            shown.remove(if shown.len() > 2 { 1 } else { 0 });
            left_out = true;
        }
        if wide(&shown) > room + GAP {
            return;
        }
        let mut go = None;
        ui.spacing_mut().item_spacing.x = 0.0;
        let many = shown.len();
        for (i, (g, to, here)) in shown.into_iter().enumerate() {
            if i > 0 || left_out && many == 1 {
                let (rect, _) = ui.allocate_exact_size(vec2(GAP, parts::TALL), Sense::hover());
                icons::draw(ui.painter(), Icon::Right, rect.center(), 9.0, theme::FAINT);
                if left_out && i == 1 || many == 1 {
                    let (rect, _) = ui.allocate_exact_size(vec2(GAP * 2.0, parts::TALL), Sense::hover());
                    ui.painter().text(rect.left_center(), egui::Align2::LEFT_CENTER, "…", egui::FontId::proportional(14.0), theme::FAINT);
                    icons::draw(ui.painter(), Icon::Right, rect.right_center() - vec2(GAP * 0.5, 0.0), 9.0, theme::FAINT);
                }
            }
            let leads = !matches!(to, To::Here);
            let (rect, r) = ui.allocate_exact_size(vec2(g.size().x, parts::TALL), if leads { Sense::click() } else { Sense::hover() });
            let over = leads && r.hovered();
            ui.painter().galley(rect.left_center() - vec2(0.0, g.size().y * 0.5), g.clone(), if over { HOT } else if here { theme::INK } else { DIM });
            if over {
                ui.painter().hline(rect.x_range(), rect.center().y + g.size().y * 0.5, egui::Stroke::new(1.0, HOT));
            }
            let tip = match &to {
                To::Shelf(s) => format!("Shows all {}, to open another", s.folder()),
                To::Top => "Chooses the scene's top".into(),
                To::Node(_) => "Chooses it".into(),
                To::Page(_) => "The first page".into(),
                To::Here => continue,
            };
            if r.tip(tip).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                go = Some(to);
            }
        }
        match go {
            Some(To::Shelf(s)) => self.seek_shelf(s),
            Some(To::Node(id)) => self.choose(id, false),
            Some(To::Top) => if let Some(id) = self.sheet().and_then(|s| s.top()).map(|t| t.id) { self.choose(id, false) },
            Some(To::Page(p)) => self.help.open(p),
            _ => {}
        }
    }
    pub(super) fn open_closed(&mut self) {
        if let Some(s) = self.tabs.closed.pop() {
            self.turn_to(&s);
        }
    }

    /// The open scenes, over the view.
    pub(super) fn scene_tabs(&mut self, ui: &mut egui::Ui) {
        /// How tall they are, in points.
        const TALL: f32 = 30.0;
        let mut show = None;
        let mut shut = None;
        egui::Panel::top("scene tabs").exact_size(TALL).frame(egui::Frame::new().fill(theme::BASE)).show(ui, |ui| {
            let whole = ui.max_rect();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(4.0);
                if theme::tool(ui, self.tabs.wide, Icon::Whole, "").tip("Only the view: puts the panels at the sides away and back (Ctrl+Shift+F11)").clicked() {
                    self.tabs.wide = !self.tabs.wide;
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 1.0;
                    egui::ScrollArea::horizontal().scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| for s in &self.tabs.scenes {
                        let on = *s == self.scene;
                        let g = ui.painter().layout_no_wrap(theme::nice(s), egui::FontId::proportional(14.0), egui::Color32::PLACEHOLDER);
                        let (rect, r) = ui.allocate_exact_size(vec2(g.size().x + 54.0, TALL), Sense::click());
                        let k = ui.ctx().animate_bool_with_time(r.id, on || r.hovered(), parts::QUICK);
                        ui.painter().rect_filled(rect, 0.0, theme::BASE.lerp_to_gamma(theme::PANEL, k));
                        if on {
                            ui.painter().hline(rect.x_range(), rect.top() + 1.0, egui::Stroke::new(2.0, HOT));
                        }
                        icons::draw(ui.painter(), Icon::Shelf(Shelf::Scenes), rect.left_center() + vec2(15.0, 0.0), 13.0, if on { HOT } else { DIM });
                        ui.painter().galley(rect.left_center() + vec2(27.0, -g.size().y * 0.5), g, if on { INK } else { SOFT });
                        let cross = egui::Rect::from_center_size(rect.right_center() - vec2(13.0, 0.0), vec2(16.0, 16.0));
                        let over = r.hover_pos().is_some_and(|p| cross.contains(p)) && self.tabs.scenes.len() > 1;
                        if self.tabs.scenes.len() > 1 && (on || r.hovered()) {
                            if over {
                                ui.painter().rect_filled(cross, 4.0, theme::OVER);
                            }
                            icons::draw(ui.painter(), Icon::Cross, cross.center(), 8.0, if over { INK } else { DIM });
                        }
                        if on {
                            r.scroll_to_me(None);
                        }
                        let r = r.tip("Middle click closes it. Ctrl+Tab goes to the next");
                        if r.middle_clicked() || r.clicked() && over {
                            shut = Some(s.clone());
                        } else if r.clicked() {
                            show = Some(s.clone());
                        }
                    });
                });
            });
            ui.painter().hline(whole.x_range(), whole.bottom() - 0.5, egui::Stroke::new(1.0, theme::EDGE));
        });
        if let Some(s) = show {
            self.turn_to(&s);
        }
        if let Some(s) = shut {
            self.close_scene(&s);
        }
    }

    // ---- Kept ----

    /// Where one sits, as it is written down.
    pub(super) fn seat(&self) -> Seat {
        let left = |o: &Orbit| Left { at: o.at, turn: [o.yaw, o.pitch, o.far], flat: o.flat };
        let mut views: BTreeMap<String, Left> = self.tabs.views.iter().map(|(n, v)| (n.clone(), left(&v.0))).collect();
        views.insert(self.scene.clone(), left(&self.orbit));
        Seat {
            space: SPACES.iter().position(|s| s.0 == self.space).unwrap_or(0),
            scene: self.scene.clone(),
            scenes: self.tabs.scenes.clone(),
            open: self.open.iter().map(|(s, n)| (s.folder().to_string(), n.clone())).collect(),
            views,
        }
    }
    /// Sits down where one got up.
    pub(super) fn sit(&mut self, seat: Seat) {
        if seat.views.is_empty() {
            return;
        }
        for (name, v) in seat.views {
            let [yaw, pitch, far] = v.turn;
            if far.is_finite() && far > 0.0 && v.at.is_finite() && yaw.is_finite() && pitch.is_finite() {
                self.tabs.views.insert(name, (Orbit { at: v.at, yaw, pitch, far, flat: v.flat, aim: None }, Vec::new()));
            }
        }
        self.tabs.scenes = seat.scenes;
        for shelf in Shelf::ALL {
            if let Some(n) = seat.open.get(shelf.folder()).filter(|n| self.project.names(shelf).contains(n)) {
                self.open.insert(shelf, n.clone());
            }
        }
        if seat.scene == self.scene {
            if let Some((o, _)) = self.tabs.views.get(&self.scene) {
                self.orbit = *o;
            }
        } else {
            let first = self.scene.clone();
            self.turn_to(&seat.scene);
            // (It was only on its way here, and nobody has looked at it.)
            if self.scene != first {
                self.tabs.views.remove(&first);
            }
        }
        self.space = SPACES.get(seat.space).map_or(Space::Scene, |s| s.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gos_core::{edit::Edit, project::Project};
    use std::sync::Arc;

    fn desk() -> Desk {
        let mut d = Desk::new();
        let mut p = Project::fresh("TRY");
        for s in ["cave", "town"] {
            let copy = p.scenes["main"].clone();
            p.scenes.insert(s.into(), copy);
        }
        d.project = Arc::new(p);
        d.follow_places();
        d
    }

    #[test]
    fn an_undo_leaves_what_it_was_about_chosen() {
        let mut d = desk();
        let new = |id: Id| Edit::Node { scene: "main".into(), node: Box::new(gos_core::scene::Node { id, parent: 1, ..gos_core::scene::Node::new(gos_core::kinds::Kind::Solid, "B") }), before: None };
        let step = |d: &mut Desk, e: Edit, chosen: &[Id]| {
            d.edit(vec![e]);
            d.settle(false);
            d.chosen = chosen.to_vec();
            d.follow_choice();
        };
        step(&mut d, new(70), &[70]);
        step(&mut d, new(71), &[71]);
        // What was made goes: back to what was chosen before it.
        d.undo(false);
        assert_eq!(d.chosen, [70]);
        // What comes back is chosen.
        d.undo(true);
        assert_eq!(d.chosen, [71]);
    }

    #[test]
    fn scenes_are_as_they_were_left_and_one_finds_the_way_back() {
        let mut d = desk();
        d.orbit.far = 33.0;
        d.chosen = vec![2];
        d.show(Shelf::Scenes, "cave");
        d.follow_places();
        assert!(d.chosen.is_empty() && d.tabs.scenes == ["main", "cave"]);
        d.space = Space::Help;
        d.follow_places();
        d.walk_back(false);
        assert_eq!((d.space, d.scene.as_str()), (Space::Scene, "cave"));
        d.walk_back(false);
        assert_eq!((d.scene.as_str(), d.orbit.far, d.chosen.as_slice()), ("main", 33.0, &[2][..]));
        d.walk_back(true);
        assert_eq!(d.scene, "cave");
        d.close_scene("cave");
        assert_eq!((d.scene.as_str(), d.tabs.scenes.len()), ("main", 1));
        // The last one stays.
        d.close_scene("main");
        assert_eq!(d.tabs.scenes, ["main"]);
    }

    #[test]
    fn a_seat_is_found_again_and_a_bad_one_does_no_harm() {
        let mut d = desk();
        d.show(Shelf::Scenes, "town");
        d.orbit.far = 21.0;
        d.space = Space::Game;
        d.follow_places();
        let kept = serde_json::to_string(&d.seat()).unwrap();
        let mut e = desk();
        e.sit(serde_json::from_str(&kept).unwrap());
        assert_eq!((e.space, e.scene.as_str(), e.orbit.far), (Space::Game, "town", 21.0));
        let mut f = desk();
        f.sit(serde_json::from_str(r#"{"space":99,"scene":"gone","views":{"gone":{"turn":[0,0,-4]}}}"#).unwrap());
        assert_eq!((f.space, f.scene.as_str()), (Space::Scene, "main"));
    }
}
