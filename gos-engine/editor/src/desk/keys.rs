//! Every key of the desk in one table: what it does, where it works and how it is written. The
//! box that finds everything, the sheet of keys and the hints at the buttons all read it here.
//! The keys are those of Godot, so that who comes from there has nothing to learn.

use super::parts;
use super::{Desk, Space, gizmo::Tool, icons::Icon, theme, view::Brush};
use bevy_egui::egui::{self, Event, FontId, Key as K, Modifiers as M, vec2};
use glam::Vec3;
use gos_core::{doc::Shelf, kinds::Kind};
use std::f32::consts::{FRAC_PI_2, PI};

/// Where a key works.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Home {
    /// While a grid is laid by hand.
    Laying,
    /// While a grid is chosen.
    Grid,
    /// While the hand is over the view and that looks straight at something, as for a flat game.
    Flat,
    /// While the hand is over the view.
    View,
    /// Where scenes are put together.
    Scene,
    /// Everywhere, but not while something is written.
    Desk,
    /// Everywhere, also while something is written.
    Any,
}

impl Home {
    fn title(self) -> &'static str {
        match self {
            Home::Laying | Home::Grid => "Laying tiles",
            Home::Flat => "The view, seen flat",
            Home::View => "The view",
            Home::Scene => "The scene",
            Home::Desk | Home::Any => "Everywhere",
        }
    }
}

/// Something that can be done.
pub struct Act {
    /// Where.
    pub home: Home,
    /// What it is called.
    pub what: &'static str,
    /// Its keys, the one to be shown first. There may be none.
    pub keys: &'static [(M, K)],
    /// Its picture.
    pub icon: Icon,
    /// What it does.
    pub deed: fn(&mut Desk),
}

const NO: M = M::NONE;
const CTRL: M = M::COMMAND;
const SHIFT: M = M::SHIFT;
const ALT: M = M::ALT;
const CS: M = CTRL.plus(SHIFT);
const CA: M = CTRL.plus(ALT);
const SA: M = SHIFT.plus(ALT);

const fn act(home: Home, what: &'static str, keys: &'static [(M, K)], icon: Icon, deed: fn(&mut Desk)) -> Act {
    Act { home, what, keys, icon, deed }
}

/// Seen flat from one side, or free again.
fn look(d: &mut Desk, yaw: f32, pitch: f32) {
    d.orbit.look(yaw, pitch, true);
}
/// Shows a workspace.
fn go(d: &mut Desk, space: Space) {
    d.space = space;
    if space == Space::Scene {
        d.screen.on = false;
    }
}
/// The brush, and out of the frame it may have begun.
fn brush(d: &mut Desk, b: Brush) {
    d.view.take_up(b);
}

/// All of them.
pub const ACTS: &[Act] = &[
    // ---- Playing ----
    act(Home::Any, "Play", &[(NO, K::F5)], Icon::Play, |d| d.play(false)),
    act(Home::Any, "Play this scene", &[(NO, K::F6)], Icon::Play, |d| d.play(true)),
    act(Home::Any, "Halt, and go on", &[(NO, K::F7)], Icon::Halt, |d| if d.session.is_some() { d.halted = !d.halted }),
    act(Home::Any, "Stop", &[(NO, K::F8)], Icon::Stop, |d| d.stop()),
    act(Home::Any, "Play the whole game", &[(CS, K::F5)], Icon::Whole, |d| d.play_whole()),
    // ---- Everywhere ----
    act(Home::Any, "Save", &[(CTRL, K::S), (CA.plus(SHIFT), K::S), (CA, K::S)], Icon::Folder, |d| d.save_now()),
    act(Home::Any, "Find anything", &[(CS, K::P), (SA, K::O)], Icon::Find, |d| d.seek()),
    act(Home::Any, "Open a scene", &[(CTRL, K::O), (CS, K::O)], Icon::Shelf(Shelf::Scenes), |d| d.seek_shelf(Shelf::Scenes)),
    act(Home::Any, "Open a script", &[(CA, K::O)], Icon::Shelf(Shelf::Scripts), |d| d.seek_shelf(Shelf::Scripts)),
    act(Home::Any, "Find anything", &[(CA, K::P)], Icon::Find, |d| d.seek()),
    act(Home::Any, "Lay out the screen", &[(CTRL, K::F1)], Icon::Kind(Kind::Menu), |d| (d.space, d.screen.on) = (Space::Scene, true)),
    act(Home::Any, "Go to Scene", &[(CTRL, K::F2)], Icon::Shelf(Shelf::Scenes), |d| go(d, Space::Scene)),
    act(Home::Any, "Go to Script", &[(CTRL, K::F3)], Icon::Shelf(Shelf::Scripts), |d| go(d, Space::Bench(Shelf::Scripts))),
    act(Home::Any, "Go to Model", &[(CTRL, K::F4)], Icon::Shelf(Shelf::Models), |d| go(d, Space::Bench(Shelf::Models))),
    act(Home::Any, "Go to Sprite", &[(CTRL, K::F5)], Icon::Shelf(Shelf::Sprites), |d| go(d, Space::Bench(Shelf::Sprites))),
    act(Home::Any, "Go to Tiles", &[(CTRL, K::F6)], Icon::Shelf(Shelf::Tiles), |d| go(d, Space::Bench(Shelf::Tiles))),
    act(Home::Any, "Go to Sound", &[(CTRL, K::F7)], Icon::Shelf(Shelf::Sounds), |d| go(d, Space::Bench(Shelf::Sounds))),
    act(Home::Any, "Go to Song", &[(CTRL, K::F8)], Icon::Shelf(Shelf::Songs), |d| go(d, Space::Bench(Shelf::Songs))),
    act(Home::Any, "Go to Game", &[(CTRL, K::F9)], Icon::Game, |d| go(d, Space::Game)),
    act(Home::Any, "Only the middle, without the panels", &[(CS, K::F11)], Icon::Whole, |d| d.tabs.wide = !d.tabs.wide),
    act(Home::Any, "Fill the whole screen", &[(SHIFT, K::F11)], Icon::Whole, |d| d.flip = true),
    act(Home::Any, "Show or hide the output", &[(CTRL, K::J), (ALT, K::O)], Icon::Halt, |d| d.output = !d.output),
    act(Home::Desk, "Clear the output", &[(CS, K::K)], Icon::Cross, |d| d.log.clear()),
    act(Home::Any, "All keys", &[(CTRL, K::Slash)], Icon::Help, |d| d.keys = Some(String::new())),
    act(Home::Any, "Open another game", &[(CS, K::Q)], Icon::Folder, |d| d.shut_game()),
    act(Home::Any, "Quit", &[(CTRL, K::Q)], Icon::Leave, |d| d.quit()),
    act(Home::Any, "Keep this version", &[], Icon::Folder, |d| d.keep_version()),
    act(Home::Any, "Make a program of it (export)", &[], Icon::Folder, |d| d.ship()),
    act(Home::Any, "Numbers: how fast it runs", &[], Icon::Halt, |d| d.cost.on = !d.cost.on),
    act(Home::Desk, "Find anything", &[(CTRL, K::K), (CTRL, K::P)], Icon::Find, |d| d.seek()),
    act(Home::Desk, "What is this? Explains what is chosen", &[(NO, K::F1)], Icon::Help, |d| d.help_here()),
    act(Home::Desk, "Undo", &[(CTRL, K::Z)], Icon::Undo, |d| d.undo(false)),
    act(Home::Desk, "Redo", &[(CS, K::Z), (CTRL, K::Y)], Icon::Redo, |d| d.undo(true)),
    act(Home::Desk, "Back to where I was", &[(ALT, K::ArrowLeft)], Icon::Left, |d| d.walk_back(false)),
    act(Home::Desk, "Ahead again", &[(ALT, K::ArrowRight)], Icon::Right, |d| d.walk_back(true)),
    // ---- The scene ----
    act(Home::Scene, "Add a node", &[(CTRL, K::A), (SHIFT, K::A)], Icon::Plus, |d| (d.space, d.tree.adding) = (Space::Scene, Some(String::new()))),
    act(Home::Scene, "Rename", &[(NO, K::F2)], Icon::Pick, |d| d.rename()),
    act(Home::Scene, "Double", &[(CTRL, K::D)], Icon::Plus, |d| d.double()),
    act(Home::Scene, "Remove", &[(NO, K::Delete), (NO, K::Backspace), (SHIFT, K::Delete)], Icon::Cross, |d| d.remove_chosen()),
    act(Home::Scene, "Up in the tree", &[(CTRL, K::ArrowUp)], Icon::Pick, |d| d.shift(true)),
    act(Home::Scene, "Down in the tree", &[(CTRL, K::ArrowDown)], Icon::Down, |d| d.shift(false)),
    act(Home::Scene, "Copy how a script finds it", &[(CS, K::C)], Icon::Shelf(Shelf::Scripts), |d| d.copy_path()),
    act(Home::Scene, "Group", &[(CTRL, K::G)], Icon::Kind(Kind::Group), |d| d.group()),
    act(Home::Scene, "Out of the group", &[(CS, K::G)], Icon::Out, |d| d.ungroup()),
    act(Home::Scene, "Hide or show", &[(NO, K::H)], Icon::Shut, |d| d.hide_or_show()),
    act(Home::Scene, "Fasten or free", &[(NO, K::L)], Icon::Lock, |d| d.lock_or_not()),
    act(Home::Scene, "Drop to the ground", &[(NO, K::PageDown), (NO, K::End)], Icon::Down, |d| d.drop_down()),
    act(Home::Scene, "Put it where I look from", &[(CA, K::M)], Icon::Kind(Kind::Camera), |d| d.where_i_look()),
    act(Home::Scene, "Turn it as I look", &[(CA, K::F)], Icon::Turn, |d| d.as_i_look()),
    act(Home::Scene, "Save the scene as another", &[(CS, K::S)], Icon::Shelf(Shelf::Scenes), |d| d.save_scene_as()),
    act(Home::Scene, "Next scene", &[(CTRL, K::Tab)], Icon::Right, |d| d.next_scene(false)),
    act(Home::Scene, "Scene before", &[(CS, K::Tab)], Icon::Left, |d| d.next_scene(true)),
    act(Home::Scene, "Close the scene", &[(CS, K::W), (CTRL, K::W)], Icon::Cross, |d| d.close_scene(&d.scene.clone())),
    act(Home::Scene, "Open the scene closed last", &[(CS, K::T)], Icon::Back, |d| d.open_closed()),
    act(Home::Scene, "Screen or world", &[(NO, K::B)], Icon::Kind(Kind::Menu), |d| d.screen.on = !d.screen.on),
    act(Home::Scene, "Repeat in a line, a grid or a ring", &[], Icon::Plus, |d| { d.space = Space::Scene; d.repeat(); }),
    act(Home::Scene, "Strew trees and stones about", &[], Icon::Brush, |d| { d.space = Space::Scene; d.begin_scatter(); }),
    act(Home::Scene, "Mix up turns and sizes", &[], Icon::Dice, |d| d.mix_up()),
    act(Home::Scene, "Look at the last one chosen", &[], Icon::Eye, |d| d.face_last()),
    // ---- The view ----
    act(Home::Flat, "Size", &[(NO, K::S)], Icon::Size, |d| d.gizmo.tool = Tool::Size),
    act(Home::Flat, "Ruler", &[(NO, K::R)], Icon::Move, |d| d.view.rule()),
    act(Home::View, "Only choose", &[(NO, K::Q)], Icon::Pick, |d| d.gizmo.tool = Tool::Pick),
    act(Home::View, "Move", &[(NO, K::W)], Icon::Move, |d| d.gizmo.tool = Tool::Move),
    act(Home::View, "Turn", &[(NO, K::E)], Icon::Turn, |d| d.gizmo.tool = Tool::Turn),
    act(Home::View, "Size", &[(NO, K::R)], Icon::Size, |d| d.gizmo.tool = Tool::Size),
    act(Home::View, "Ruler", &[(NO, K::M)], Icon::Move, |d| d.view.rule()),
    act(Home::View, "Along itself or the world", &[(NO, K::T)], Icon::Move, |d| d.gizmo.own = !d.gizmo.own),
    act(Home::View, "Even steps", &[(NO, K::Y), (SHIFT, K::G), (SHIFT, K::S)], Icon::Move, |d| d.gizmo.snap = !d.gizmo.snap),
    act(Home::View, "Steps twice as wide", &[(SHIFT, K::Num8)], Icon::Move, |d| d.gizmo.step = (d.gizmo.step * 2.0).min(10.0)),
    act(Home::View, "Steps half as wide", &[(NO, K::Slash)], Icon::Move, |d| d.gizmo.step = (d.gizmo.step * 0.5).max(0.05)),
    act(Home::View, "Net and signs", &[(NO, K::G)], Icon::Eye, |d| d.view.marks = !d.view.marks),
    act(Home::View, "Show what is chosen", &[(NO, K::F), (SHIFT, K::F)], Icon::Find, |d| d.find_chosen()),
    act(Home::View, "Look at the middle of the world", &[(NO, K::O)], Icon::Eye, |d| d.orbit.go(Vec3::ZERO, 12.0)),
    act(Home::View, "From above", &[(NO, K::Num7)], Icon::Eye, |d| look(d, 0.0, -FRAC_PI_2)),
    act(Home::View, "From below", &[(ALT, K::Num7)], Icon::Eye, |d| look(d, 0.0, FRAC_PI_2)),
    act(Home::View, "From in front", &[(NO, K::Num1)], Icon::Eye, |d| look(d, 0.0, 0.0)),
    act(Home::View, "From behind", &[(ALT, K::Num1)], Icon::Eye, |d| look(d, PI, 0.0)),
    act(Home::View, "From the right", &[(NO, K::Num3)], Icon::Eye, |d| look(d, FRAC_PI_2, 0.0)),
    act(Home::View, "From the left", &[(ALT, K::Num3)], Icon::Eye, |d| look(d, -FRAC_PI_2, 0.0)),
    act(Home::View, "Flat or with depth", &[(NO, K::Num5)], Icon::Eye, |d| d.orbit.flat = !d.orbit.flat),
    act(Home::View, "Nearer", &[(CTRL, K::Equals), (CTRL, K::Plus)], Icon::Plus, |d| d.orbit.zoom(0.35)),
    act(Home::View, "Further", &[(CTRL, K::Minus)], Icon::Find, |d| d.orbit.zoom(-0.35)),
    // ---- Tiles ----
    act(Home::Grid, "Lay", &[(NO, K::D), (NO, K::Num1)], Icon::Brush, |d| brush(d, Brush::Lay)),
    act(Home::Grid, "Box", &[(NO, K::Num2)], Icon::Brush, |d| brush(d, Brush::Box)),
    act(Home::Grid, "Take away", &[(NO, K::Num3)], Icon::Brush, |d| brush(d, Brush::Take)),
    act(Home::Grid, "Fill", &[(NO, K::Num4)], Icon::Brush, |d| brush(d, Brush::Fill)),
    act(Home::Grid, "Take up what lies there", &[(NO, K::Num5)], Icon::Pick, |d| brush(d, Brush::Pick)),
    act(Home::Grid, "Stamp", &[(NO, K::Num6)], Icon::Brush, |d| brush(d, Brush::Stamp)),
    act(Home::Laying, "Box", &[(NO, K::R)], Icon::Brush, |d| brush(d, Brush::Box)),
    act(Home::Laying, "Take away", &[(NO, K::E)], Icon::Brush, |d| brush(d, Brush::Take)),
    act(Home::Laying, "Fill", &[(NO, K::B)], Icon::Brush, |d| brush(d, Brush::Fill)),
    act(Home::Laying, "Take up what lies there", &[(NO, K::P)], Icon::Pick, |d| brush(d, Brush::Pick)),
    act(Home::Laying, "Stamp", &[(NO, K::S)], Icon::Brush, |d| brush(d, Brush::Stamp)),
    act(Home::Laying, "Turn left", &[(NO, K::Z)], Icon::Turn, |d| (0..3).for_each(|_| d.turn_tiles())),
    act(Home::Laying, "Turn right", &[(NO, K::X)], Icon::Turn, |d| d.turn_tiles()),
    act(Home::Laying, "Back to moving the grid", &[(NO, K::Escape), (NO, K::Q)], Icon::Pick, |d| brush(d, Brush::Off)),
];

/// Keys that belong to a place of their own, and what the mouse does: only to be read.
const READ: &[(&str, &[(&str, &str)])] = &[
    ("The mouse in the view", &[
        ("Click", "choose"), ("Shift+Click", "choose more"), ("Drag", "a frame, or what is chosen over the ground"), ("Right drag", "look about; with W A S D, E and Q fly"), ("Shift, Alt", "fly quicker, slower"),
        ("Middle drag", "go round"), ("Shift+Middle", "push the view"), ("Space+Drag", "push the view"), ("Wheel", "nearer and further"), ("Right click", "all that is under the hand"), ("Ctrl", "steps the other way round"), ("Esc", "puts back what is pulled; lets go of what is chosen"),
    ]),
    ("The tree", &[("Up, Down", "the one above, below"), ("Left, Right", "close, open"), ("Shift+Click", "all from here to there"), ("Ctrl+Click", "one more"), ("Double click", "show it in the view"), ("Drag", "into another, or before it")]),
    ("Movements", &[("Space", "play"), ("K", "a key here"), (",  .", "key before, after"), ("Ctrl+Left, Right", "one step"), ("Ctrl+C, V", "copy keys")]),
    ("Numbers", &[("Drag", "more and less; Shift is finer"), ("Click", "write; sums like 3*4 work"), ("Right click", "copy, paste, back to usual")]),
];

/// The name of a key, short.
fn name(k: K) -> String {
    match k {
        K::ArrowUp => "Up".into(),
        K::ArrowDown => "Down".into(),
        K::ArrowLeft => "Left".into(),
        K::ArrowRight => "Right".into(),
        K::PageDown => "PgDn".into(),
        K::PageUp => "PgUp".into(),
        K::Delete => "Del".into(),
        K::Escape => "Esc".into(),
        K::Equals | K::Plus => "+".into(),
        K::Minus => "-".into(),
        K::Slash => "/".into(),
        K::Comma => ",".into(),
        K::Period => ".".into(),
        K::Backslash => "\\".into(),
        k => k.name().into(),
    }
}
/// A key and what is held with it, as people write it.
pub fn written((m, k): (M, K)) -> String {
    let mut s = String::new();
    for (on, w) in [(m.command || m.ctrl, "Ctrl+"), (m.shift, "Shift+"), (m.alt, "Alt+")] {
        if on {
            s += w;
        }
    }
    // (Shift and 8 is the star.)
    if (m, k) == (SHIFT, K::Num8) { "*".into() } else { s + &name(k) }
}

impl Act {
    /// Its first two keys, as words.
    fn all_keys(&self) -> String {
        let mut all: Vec<String> = self.keys.iter().map(|k| written(*k)).collect();
        all.dedup();
        all.truncate(2);
        all.join(", ")
    }
    /// Its first key, as words.
    pub fn key(&self) -> String {
        self.keys.first().map_or(String::new(), |k| written(*k))
    }
}

/// Whether that key has just gone down with exactly these held; then nobody else gets it.
pub fn struck(i: &mut egui::InputState, m: M, k: K) -> bool {
    let at = i.events.iter().position(|e| matches!(e, Event::Key { key, pressed: true, modifiers: n, .. } if *key == k && n.command == m.command && n.shift == m.shift && n.alt == m.alt));
    at.map(|at| i.events.remove(at)).is_some()
}

impl Desk {
    /// Does what the keys of this frame ask for.
    pub(super) fn act_by_key(&mut self, ctx: &egui::Context) {
        let writes = ctx.text_edit_focused();
        let script = self.space == Space::Bench(Shelf::Scripts);
        let scene = self.space == Space::Scene && !writes;
        let grid = scene && self.node().is_some_and(|n| n.kind == Kind::Grid) && !self.screen.on;
        let over = scene && !self.screen.on && ctx.input(|i| i.pointer.hover_pos().is_some_and(|p| self.pane.contains(p)) && !i.pointer.secondary_down());
        let there = |h: Home| match h {
            Home::Laying => grid && self.view.lays(),
            Home::Grid => grid,
            Home::Flat => over && self.orbit.flat,
            Home::View => over,
            Home::Scene => scene,
            Home::Desk => !writes,
            Home::Any => true,
        };
        // (The closer the place, the earlier; and a script has some of these keys for itself.)
        let mut open: Vec<&Act> = ACTS.iter().filter(|a| there(a.home)).collect();
        open.sort_by_key(|a| a.home);
        let hit = ctx.input_mut(|i| open.iter().find(|a| a.keys.iter().any(|(m, k)| {
            let own = script && super::code::has((*m, *k));
            !own && struck(i, *m, *k)
        })).copied());
        if let Some(a) = hit {
            (a.deed)(self);
        }
    }

    /// The sheet with all keys.
    pub(super) fn keys_sheet(&mut self, ctx: &egui::Context) {
        let Some(mut find) = self.keys.take() else { return };
        let mut groups: Vec<(String, Vec<(String, String)>)> = Vec::new();
        let mut put = |title: &str, key: String, what: String| match groups.iter_mut().find(|g| g.0 == title) {
            Some(g) => g.1.push((key, what)),
            None => groups.push((title.to_string(), vec![(key, what)])),
        };
        for a in ACTS.iter().filter(|a| !a.keys.is_empty()) {
            put(a.home.title(), a.all_keys(), a.what.into());
        }
        for (title, all) in READ {
            all.iter().for_each(|(k, w)| put(title, (*k).into(), (*w).into()));
        }
        super::code::told().for_each(|(k, w)| put("Scripts", k, w));
        // (What can be done in two sorts of places stands there once, with its first keys.)
        let mut had = std::collections::HashSet::new();
        groups.iter_mut().for_each(|g| g.1.retain(|(_, w)| had.insert((w.clone(), if w == "Find anything" { String::new() } else { g.0.clone() }))));
        let low = find.to_lowercase();
        groups.iter_mut().for_each(|g| g.1.retain(|(k, w)| low.is_empty() || w.to_lowercase().contains(&low) || k.to_lowercase().contains(&low)));
        groups.retain(|g| !g.1.is_empty());
        let mut shut = false;
        /// How wide one of the three columns is, and its keys, in points.
        const COLUMN: f32 = 330.0;
        const KEYS: f32 = 112.0;
        let tall = (ctx.viewport_rect().height() - 150.0).max(200.0);
        let modal = egui::Modal::new("keys".into()).frame(parts::card()).area(egui::Modal::default_area("keys".into()).default_size([COLUMN * 3.0, tall + 60.0])).show(ctx, |ui| {
            ui.set_width(COLUMN * 3.0);
            ui.horizontal(|ui| {
                theme::head(ui, "Keys");
                ui.label(theme::dim("The same as in Godot, wherever there is the same to do"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    shut = theme::sign(ui, Icon::Cross, "Close (Esc)").clicked();
                    ui.add(theme::line(&mut find, "Find").finds().wide(200.0)).request_focus();
                });
            });
            ui.add_space(4.0);
            egui::ScrollArea::vertical().max_height(tall).min_scrolled_height(tall).auto_shrink([false, true]).show(ui, |ui| {
                // (Each goes under the shortest column.)
                let mut cols: [Vec<&(String, Vec<(String, String)>)>; 3] = Default::default();
                let mut long = [0; 3];
                for g in &groups {
                    let i = (0..3).min_by_key(|i| long[*i]).unwrap_or(0);
                    long[i] += g.1.len() + 2;
                    cols[i].push(g);
                }
                ui.columns(3, |uis| for (ui, col) in uis.iter_mut().zip(cols) {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    for (title, all) in col {
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new(title).font(theme::heavy(14.0)).color(theme::HOT));
                        for (key, what) in all {
                            // (What is long goes on in the next line.)
                            let put = |text: &str, size: f32, color, wide: f32| ui.painter().layout(text.into(), FontId::proportional(size), color, wide);
                            let (key, what) = (put(key, 12.0, theme::SOFT, KEYS - 10.0), put(what, 13.0, theme::INK, ui.available_width() - KEYS - 4.0));
                            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), key.size().y.max(what.size().y) + 4.0), egui::Sense::hover());
                            ui.painter().galley(rect.min + vec2(0.0, 2.5), key, theme::SOFT);
                            ui.painter().galley(rect.min + vec2(KEYS, 2.0), what, theme::INK);
                        }
                    }
                });
            });
        });
        if !shut && !modal.should_close() {
            self.keys = Some(find);
        }
    }
}

/// What can be found and done, with its key: for the box that finds everything.
pub fn deeds() -> impl Iterator<Item = (&'static str, String, Icon, fn(&mut Desk))> {
    let mut had = std::collections::HashSet::new();
    ACTS.iter().filter(|a| !matches!(a.home, Home::Laying | Home::Grid) && a.what != "Find anything").filter(move |a| had.insert(a.what)).map(|a| (a.what, a.key(), a.icon, a.deed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_key_does_two_things_in_one_place() {
        for (i, a) in ACTS.iter().enumerate() {
            for b in &ACTS[i + 1..] {
                let same = a.home == b.home || matches!((a.home, b.home), (Home::Any | Home::Desk, Home::Any | Home::Desk));
                for k in a.keys.iter().filter(|_| same) {
                    assert!(!b.keys.contains(k), "{} and {} both have {}", a.what, b.what, written(*k));
                }
            }
        }
    }

    #[test]
    fn keys_are_written_as_people_do() {
        assert_eq!(written((CS, K::ArrowUp)), "Ctrl+Shift+Up");
        assert_eq!(written((SHIFT, K::Num8)), "*");
        assert!(deeds().count() > 40);
    }
}
