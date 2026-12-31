//! The desk with a controller alone: the left stick is the pointer, buttons click, and letters
//! come up on the screen where some are wanted.

use super::{Desk, SPACES, Space, theme};
use bevy_egui::{EguiInput, PrimaryEguiContext, egui::{self, Event, Key as K, Modifiers as M, PointerButton as B, Pos2, Vec2, vec2}};
use oz_arcade::{controls::Menu, prelude::*};
use oz_input::stick;
use theme::HOT;

/// Where the pointer is, and what is typed.
#[derive(Default)]
pub struct Pad {
    at: Option<Pos2>,
    /// The letters are up, and which is lit.
    pub typing: bool,
    key: (usize, usize),
    upper: bool,
    wants: bool,
    seen: bool,
    since: f32,
}

/// How fast the pointer goes, in points a second.
const FAST: f32 = 780.0;
const ROWS: [&str; 5] = ["1234567890-=", "qwertyuiop()", "asdfghjkl:\"_", "zxcvbnm,./{}", "[]+*<>~#%&;'"];
/// What the last row of the letters does.
const DEEDS: [(&str, K); 7] = [("Space", K::Space), ("Erase", K::Backspace), ("New line", K::Enter), ("Big", K::F20), ("<", K::ArrowLeft), (">", K::ArrowRight), ("Done", K::Escape)];

fn press(out: &mut Vec<Event>, key: K) {
    for pressed in [true, false] {
        out.push(Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: M::NONE });
    }
}

/// Reads the pads and tells the desk what mouse and keys would have done.
pub(super) fn steer(mut desk: NonSendMut<Desk>, mut inputs: Query<&mut EguiInput, With<PrimaryEguiContext>>, pads: Query<&Gamepad>, menu: Res<Menu>, settings: Res<Settings>, time: Res<Time<Real>>, curtain: Option<Res<oz_shell::curtain::Curtain>>) {
    use GamepadButton as G;
    let Ok(mut input) = inputs.single_mut() else { return };
    let d = &mut *desk;
    d.pad.seen = menu.device.is_pad();
    if !d.pad.seen {
        // The mouse says where the pointer is from now on.
        d.pad.at = None;
        d.pad.typing = false;
        return;
    }
    if curtain.is_some_and(|c| !c.open()) {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let hit = |b| pads.iter().any(|p| p.just_pressed(b));
    let off = |b| pads.iter().any(|p| p.just_released(b));
    let held = |b| pads.iter().any(|p| p.pressed(b));
    let tuning = stick::Tuning { deadzone: settings.get("move_deadzone"), curve: 0.6, ..default() };
    let push = |right: bool| pads.iter().map(|p| stick::shape(if right { p.right_stick() } else { p.left_stick() }, tuning)).max_by(|a, b| a.length().total_cmp(&b.length())).unwrap_or_default();
    // Held, it is SHIFT: a click chooses one more.
    let more = held(G::RightThumb) && !d.held;
    let out = &mut input.events;
    if hit(G::RightThumb) || off(G::RightThumb) {
        out.push(Event::ModifiersChanged(if more { M::SHIFT } else { M::NONE }));
    }
    if d.held {
        // Playing: START gives the pointer back.
        if hit(G::Start) {
            d.held = false;
        }
        return;
    }
    let area = d.window;
    let mut at = d.pad.at.unwrap_or(Pos2::new(area.x * 0.5, area.y * 0.5));
    let (l, r) = (push(false), push(true));
    if d.pad.typing {
        d.pad.since += dt;
        let step = |b, x: i32, y: i32| if hit(b) { (x, y) } else { (0, 0) };
        let mut go = [step(G::DPadLeft, -1, 0), step(G::DPadRight, 1, 0), step(G::DPadUp, 0, -1), step(G::DPadDown, 0, 1)].into_iter().fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
        if l.length() > 0.5 && d.pad.since > 0.15 {
            d.pad.since = 0.0;
            go = if l.x.abs() > l.y.abs() { (l.x.signum() as i32, 0) } else { (0, -l.y.signum() as i32) };
        }
        let rows = ROWS.len() + 1;
        d.pad.key.0 = (d.pad.key.0 as i32 + go.1).rem_euclid(rows as i32) as usize;
        let wide = if d.pad.key.0 == ROWS.len() { DEEDS.len() } else { 12 };
        d.pad.key.1 = (d.pad.key.1 as i32 + go.0).rem_euclid(wide as i32) as usize % wide;
        let mut say = |c: &str| out.push(Event::Text(c.into()));
        if hit(G::South) {
            if let Some(row) = ROWS.get(d.pad.key.0) {
                let c = row.chars().nth(d.pad.key.1).unwrap_or(' ');
                say(&if d.pad.upper { c.to_uppercase().to_string() } else { c.to_string() });
            } else {
                match DEEDS[d.pad.key.1].1 {
                    K::Space => say(" "),
                    K::F20 => d.pad.upper = !d.pad.upper,
                    K::Escape => d.pad.typing = false,
                    k => press(out, k),
                }
            }
        } else if hit(G::West) {
            press(out, K::Backspace);
        } else if hit(G::North) {
            say(" ");
        } else if d.seek.is_some() && (hit(G::LeftTrigger) || hit(G::RightTrigger)) {
            // (In the box that finds everything: another sort of thing.)
            d.seek_turn(if hit(G::RightTrigger) { 1 } else { -1 });
        } else if hit(G::LeftTrigger) {
            press(out, K::ArrowLeft);
        } else if hit(G::RightTrigger) {
            press(out, K::ArrowRight);
        } else if hit(G::Start) {
            press(out, K::Enter);
            d.pad.typing = false;
        } else if hit(G::East) {
            d.pad.typing = false;
        }
        return;
    }
    let fine = if held(G::LeftThumb) { 0.3 } else { 1.0 };
    at += vec2(l.x, -l.y) * FAST * fine * dt * (area.y / 720.0).max(0.6);
    at = at.clamp(Pos2::ZERO, Pos2::ZERO + area);
    if d.pad.at != Some(at) {
        out.push(Event::PointerMoved(at));
    }
    d.pad.at = Some(at);
    for (b, button) in [(G::South, B::Primary), (G::West, B::Secondary)] {
        for (go, pressed) in [(hit(b), true), (off(b), false)] {
            if go {
                out.push(Event::PointerButton { pos: at, button, pressed, modifiers: if more { M::SHIFT } else { M::NONE } });
            }
        }
    }
    if hit(G::South) {
        // (What it wants is only known after the click.)
        // Letters never come up for a click into a menu.
        d.pad.wants = !d.boxed;
    }
    if hit(G::East) {
        press(out, K::Escape);
    }
    if hit(G::North) && d.folder.is_some() && !d.boxed {
        d.seek();
    }
    let over = d.folder.is_some() && !d.boxed && d.pane.contains(at) && matches!(d.space, Space::Scene | Space::Bench(gos_core::doc::Shelf::Models));
    let near = (held(G::RightTrigger2) as i32 - held(G::LeftTrigger2) as i32) as f32;
    if near != 0.0 && d.space == Space::Bench(gos_core::doc::Shelf::Scripts) {
        d.code.zoom((near * dt).exp());
    }
    if over {
        // In the view the right stick turns it, and the triggers go near and far.
        let by = glam::Vec2::new(r.x, -r.y) * 2.4 * dt;
        d.turn_view(by, near * 1.6 * dt);
    } else if r != glam::Vec2::ZERO {
        out.push(Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(-r.x, r.y) * 900.0 * dt, modifiers: M::NONE, phase: egui::TouchPhase::Move });
    }
    let turn = hit(G::RightTrigger) as i32 - hit(G::LeftTrigger) as i32;
    if turn != 0 && d.seek.is_some() {
        d.seek_turn(turn);
    } else if turn != 0 && d.folder.is_some() {
        let i = SPACES.iter().position(|s| s.0 == d.space).unwrap_or(0) as i32;
        d.space = SPACES[(i + turn).rem_euclid(SPACES.len() as i32) as usize].0;
    }
    if hit(G::Start) && d.folder.is_some() {
        press(out, if d.session.is_some() { K::F8 } else { K::F5 });
    }
    if hit(G::Select) && d.folder.is_some() {
        d.undo(false);
    }
    for (b, k) in [(G::DPadUp, K::ArrowUp), (G::DPadDown, K::ArrowDown), (G::DPadLeft, K::ArrowLeft), (G::DPadRight, K::ArrowRight)] {
        if hit(b) {
            press(out, k);
        }
    }
}

impl Desk {
    fn turn_view(&mut self, by: glam::Vec2, near: f32) {
        if self.space == Space::Scene {
            self.orbit.spin(by);
            self.orbit.zoom(near);
        } else {
            self.turn_model(by, near);
        }
    }
}

impl Pad {
    /// Letters are wanted, for a box that came up without a click.
    pub(super) fn ask(&mut self) {
        self.wants = self.seen;
    }
    /// The pointer, and the letters when some are wanted.
    pub(super) fn draw(&mut self, ctx: &egui::Context, menu: &Menu) {
        if !self.seen {
            return;
        }
        if self.wants && !ctx.input(|i| i.pointer.any_down()) {
            self.wants = false;
            if ctx.text_edit_focused() {
                self.typing = true;
                self.key = (1, 0);
            }
        }
        self.typing &= ctx.text_edit_focused();
        if let Some(at) = self.at.filter(|_| !self.typing) {
            let p = ctx.debug_painter();
            let tip = [Vec2::ZERO, vec2(0.0, 19.0), vec2(5.0, 14.5), vec2(13.0, 13.5)];
            p.add(egui::Shape::convex_polygon(tip.map(|t| at + t).to_vec(), HOT, egui::Stroke::new(1.5, theme::BASE)));
        }
        if !self.typing {
            return;
        }
        egui::Area::new("letters".into()).order(egui::Order::Tooltip).anchor(egui::Align2::CENTER_BOTTOM, [0.0, -30.0]).interactable(false).show(ctx, |ui| {
            egui::Frame::popup(ui.style()).inner_margin(10).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                let key = |ui: &mut egui::Ui, on: bool, word: &str, wide: f32| {
                    let (r, _) = ui.allocate_exact_size(vec2(wide, 30.0), egui::Sense::hover());
                    ui.painter().rect_filled(r, 5.0, if on { HOT } else { theme::PLATE });
                    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, word, theme::heavy(15.0), if on { theme::BASE } else { theme::INK });
                };
                for (y, row) in ROWS.iter().enumerate() {
                    ui.horizontal(|ui| {
                        for (x, c) in row.chars().enumerate() {
                            let c = if self.upper { c.to_uppercase().to_string() } else { c.to_string() };
                            key(ui, self.key == (y, x), &c, 34.0);
                        }
                    });
                }
                ui.horizontal(|ui| {
                    for (x, (word, _)) in DEEDS.iter().enumerate() {
                        key(ui, self.key == (ROWS.len(), x) || self.upper && *word == "Big", word, 61.5);
                    }
                });
                let l = |b| menu.family.label(b);
                ui.label(theme::dim(format!("{} type   {} erase   {} space   {} done", l(GamepadButton::South), l(GamepadButton::West), l(GamepadButton::North), l(GamepadButton::East))));
            });
        });
    }
}
