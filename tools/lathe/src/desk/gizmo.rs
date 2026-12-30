//! Handles in the view: arrows to move by, rings to turn by, knobs to size by. They are drawn
//! flat over the picture, and hold on to whatever has a place: nodes, pieces of a model, joints.

use super::theme::{AXES, HOT};
use bevy_egui::egui::{self, Color32, Pos2, Rect, Stroke, pos2};
use glam::{EulerRot, Quat, Vec2, Vec3};

/// What the handles do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tool {
    /// Only choose.
    Pick,
    /// Move.
    #[default]
    Move,
    /// Turn.
    Turn,
    /// Make larger or smaller.
    Size,
}

/// The eye the desk looks with: goes round a point, or flies.
#[derive(Clone, Copy, Debug)]
pub struct Orbit {
    /// What it looks at.
    pub at: Vec3,
    /// Around, in radians.
    pub yaw: f32,
    /// Up and down, in radians; below zero looks down.
    pub pitch: f32,
    /// How far away.
    pub far: f32,
    /// Nothing gets smaller with distance.
    pub flat: bool,
    /// Where it is going; it gets there softly.
    pub(super) aim: Option<(Vec3, f32, f32, f32)>,
}

impl Default for Orbit {
    fn default() -> Self {
        Self { at: Vec3::new(0.0, 1.0, 0.0), yaw: 0.6, pitch: -0.42, far: 16.0, flat: false, aim: None }
    }
}

/// How wide the desk sees, in degrees, on a screen of 16 to 9.
pub const WIDE: f32 = 85.0;

impl Orbit {
    /// Near something small.
    pub const NEAR: Orbit = Orbit { at: Vec3::new(0.0, 0.8, 0.0), yaw: 0.6, pitch: -0.35, far: 4.5, flat: false, aim: None };
    /// How it is turned.
    pub fn turn(&self) -> Quat {
        Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.0)
    }
    /// As the drawing wants it.
    pub fn sight(&self) -> oz_lathe::eye::View {
        let turn = self.turn();
        // (Flat, it stands further back: nothing may be behind it.)
        let far = if self.flat { self.far + 60.0 } else { self.far };
        let tall = 2.0 * self.far * (WIDE.to_radians() * 0.5).tan() * 9.0 / 16.0;
        oz_lathe::eye::View { at: self.at + turn * Vec3::Z * far, turn, wide: WIDE, flat: self.flat.then_some(tall), steered: true, inside: 0, clear: None }
    }
    /// Goes there softly: a point, and how much of it should be in the view.
    pub fn go(&mut self, at: Vec3, wide: f32) {
        // (If it is just turning somewhere, that goes on.)
        let (yaw, pitch) = self.aim.map_or((self.yaw, self.pitch), |a| (a.1, a.2));
        self.aim = Some((at, yaw, pitch, (wide * 1.3).clamp(0.5, 400.0)));
    }
    /// Looks along one of the axes, flat, or from a corner.
    pub fn look(&mut self, yaw: f32, pitch: f32, flat: bool) {
        self.flat = flat;
        self.aim = Some((self.at, yaw, pitch, self.far));
    }
    /// A frame passes.
    pub fn ease(&mut self, dt: f32) {
        let Some((at, yaw, pitch, far)) = self.aim else { return };
        let k = 1.0 - (-14.0 * dt).exp();
        let off = (yaw - self.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        self.at = self.at.lerp(at, k);
        self.yaw += off * k;
        self.pitch += (pitch - self.pitch) * k;
        self.far += (far - self.far) * k;
        if self.at.distance(at) < 0.002 * self.far && off.abs() < 1e-3 && (pitch - self.pitch).abs() < 1e-3 && (far / self.far - 1.0).abs() < 1e-3 {
            (self.at, self.yaw, self.pitch, self.far) = (at, yaw, pitch, far);
            self.aim = None;
        }
    }
    /// Turned by hand, in radians.
    pub fn spin(&mut self, by: Vec2) {
        self.aim = None;
        self.yaw = (self.yaw - by.x).rem_euclid(std::f32::consts::TAU);
        self.pitch = (self.pitch - by.y).clamp(-1.55, 1.55);
    }
    /// The same, but the eye stays where it is and the world goes round.
    pub fn glance(&mut self, by: Vec2) {
        let eye = self.at + self.turn() * Vec3::Z * self.far;
        self.spin(by);
        self.at = eye - self.turn() * Vec3::Z * self.far;
    }
    /// Pushed aside, in shares of what is seen from top to bottom.
    pub fn slide(&mut self, by: Vec2) {
        self.aim = None;
        let tall = 2.0 * self.far * (WIDE.to_radians() * 0.5).tan() * 9.0 / 16.0;
        self.at += self.turn() * Vec3::new(-by.x, by.y, 0.0) * tall;
    }
    /// Nearer or further.
    pub fn zoom(&mut self, by: f32) {
        self.aim = None;
        self.far = (self.far * (-by).exp()).clamp(0.3, 600.0);
    }
    /// Flies: right, up and ahead, in metres.
    pub fn fly(&mut self, by: Vec3) {
        self.aim = None;
        self.at += self.turn() * Vec3::new(by.x, 0.0, -by.z) + Vec3::Y * by.y;
    }
}

/// From the world to the screen and back, for one view.
#[derive(Clone, Copy)]
pub struct Lens {
    /// Where on the screen the view is.
    pub rect: Rect,
    at: Vec3,
    turn: Quat,
    /// Half of what is seen from top to bottom at a distance of one metre, or at any if flat.
    half: f32,
    flat: bool,
}

impl Lens {
    /// For this view, in that part of the screen.
    pub fn new(rect: Rect, v: &oz_lathe::eye::View) -> Self {
        // (As the easel does it, for views higher than wide too.)
        let side = (v.wide.to_radians() * 0.5).tan();
        let tall = if rect.width() < rect.height() { (side * rect.height() / rect.width().max(1.0) * 0.8).min(0.6f32.tan()) } else { side * 9.0 / 16.0 };
        Self { rect, at: v.at, turn: v.turn, half: v.flat.map_or(tall, |f| f * 0.5), flat: v.flat.is_some() }
    }
    /// Where a place is on the screen; none if it is behind.
    pub fn spot(&self, p: Vec3) -> Option<Pos2> {
        let v = self.turn.inverse() * (p - self.at);
        if v.z > -0.05 {
            return None;
        }
        let k = self.rect.height() * 0.5 / (self.half * if self.flat { 1.0 } else { -v.z });
        let c = self.rect.center();
        Some(pos2(c.x + v.x * k, c.y - v.y * k))
    }
    /// How many metres one point of the screen is at a place.
    pub fn grain(&self, p: Vec3) -> f32 {
        let deep = -(self.turn.inverse() * (p - self.at)).z;
        self.half * if self.flat { 1.0 } else { deep.max(0.05) } / (self.rect.height() * 0.5)
    }
    /// From where and which way one looks through a point of the screen.
    pub fn ray(&self, p: Pos2) -> (Vec3, Vec3) {
        let k = self.half / (self.rect.height() * 0.5);
        let off = Vec3::new((p.x - self.rect.center().x) * k, (self.rect.center().y - p.y) * k, 0.0);
        if self.flat { (self.at + self.turn * off, self.turn * Vec3::NEG_Z) } else { (self.at, (self.turn * (off + Vec3::NEG_Z)).normalize()) }
    }
    /// Which way it looks.
    pub fn ahead(&self) -> Vec3 {
        self.turn * Vec3::NEG_Z
    }
}

/// Where a ray meets a plane; not if it runs along it or meets it behind.
pub fn meets(ray: (Vec3, Vec3), on: Vec3, normal: Vec3) -> Option<Vec3> {
    let k = ray.1.dot(normal);
    let t = (on - ray.0).dot(normal) / k;
    (k.abs() > 1e-5 && t > 0.0).then(|| ray.0 + ray.1 * t)
}

/// How far along a ray a box is that is turned and sized like this; its corners are `low` and `high`.
pub fn hits(ray: (Vec3, Vec3), at: &oz_lathe::scene::Spot, low: Vec3, high: Vec3) -> Option<f32> {
    let (from, way) = (at.inward(ray.0), at.inward(ray.0 + ray.1) - at.inward(ray.0));
    let (mut near, mut far) = (0.0f32, f32::MAX);
    for i in 0..3 {
        let (a, b) = ((low[i] - from[i]) / way[i], (high[i] - from[i]) / way[i]);
        if way[i].abs() < 1e-9 {
            if from[i] < low[i] || from[i] > high[i] {
                return None;
            }
            continue;
        }
        near = near.max(a.min(b));
        far = far.min(a.max(b));
    }
    (near <= far && far > 0.0).then_some(near)
}

/// Which handle is held, and how it all was when it was taken.
#[derive(Clone, Copy, Debug)]
pub(super) struct Grip {
    /// 0 to 2 the axes, 3 the middle, 4 to 6 the planes across an axis.
    part: usize,
    from: Vec3,
    start: Pos2,
    angle: f32,
}

/// What the hand has done to the thing since it was taken.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pull {
    /// Moved so far, in the world.
    By(Vec3),
    /// Turned around this axis of the world by so many degrees.
    Around(Vec3, f32),
    /// Times so much along each of its own axes.
    Times(Vec3),
}

/// The handles.
#[derive(Default)]
pub struct Gizmo {
    /// What they do.
    pub tool: Tool,
    /// Along the thing's own axes instead of the world's.
    pub own: bool,
    /// Goes in steps.
    pub snap: bool,
    /// How large a step is, in metres.
    pub step: f32,
    pub(super) grip: Option<Grip>,
}

/// How long the arrows are, in points of the screen.
const LONG: f32 = 78.0;
/// How near the hand must come to one.
const NEAR: f32 = 9.0;
/// One step of turning, in degrees.
const NOTCH: f32 = 15.0;

fn far(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_sq().max(1e-6)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

impl Gizmo {
    /// Whether one of them is held.
    pub fn held(&self) -> bool {
        self.grip.is_some()
    }
    /// Lets go.
    pub fn let_go(&mut self) {
        self.grip = None;
    }
    /// The axes they lie along.
    fn axes(&self, turn: Quat) -> [Vec3; 3] {
        // (Sizing only makes sense along a thing's own.)
        if self.own || self.tool == Tool::Size { [turn * Vec3::X, turn * Vec3::Y, turn * Vec3::Z] } else { [Vec3::X, Vec3::Y, Vec3::Z] }
    }

    /// Draws them at a place and follows the hand. `fine`: no steps, or steps if there are none.
    /// Gives what has been done so far while one is held, and whether the hand is over one.
    pub fn show(&mut self, painter: &egui::Painter, lens: &Lens, at: Vec3, turn: Quat, hand: Option<Pos2>, down: bool, pressed: bool, fine: bool) -> (Option<Pull>, bool) {
        if self.tool == Tool::Pick {
            return (None, false);
        }
        let Some(middle) = lens.spot(at) else { return (None, self.held()) };
        let axes = self.axes(turn);
        let long = LONG * lens.grain(at);
        let snap = self.snap != fine;
        let ring = |i: usize| -> Vec<Pos2> {
            let (a, b) = (axes[(i + 1) % 3], axes[(i + 2) % 3]);
            // (Only the half that faces the eye.)
            (0..=64).map(|k| k as f32 / 64.0 * std::f32::consts::TAU).map(|t| a * t.cos() + b * t.sin()).filter(|v| v.dot(lens.ahead()) < 0.12).filter_map(|v| lens.spot(at + v * long)).collect()
        };
        // Which one is under the hand?
        let mut over = None;
        if let (Some(p), None) = (hand, self.grip) {
            let mut best = NEAR;
            if self.tool != Tool::Turn && p.distance(middle) < 10.0 {
                over = Some(3);
            } else {
                for i in 0..3 {
                    let d = if self.tool == Tool::Turn {
                        ring(i).windows(2).filter(|w| w[0].distance(w[1]) < 30.0).map(|w| far(p, w[0], w[1])).fold(f32::MAX, f32::min)
                    } else {
                        lens.spot(at + axes[i] * long).map_or(f32::MAX, |tip| far(p, middle, tip))
                    };
                    if d < best {
                        (best, over) = (d, Some(i));
                    }
                }
                if over.is_none() && self.tool == Tool::Move {
                    over = (0..3).find(|i| self.patch(lens, at, &axes, long, *i).is_some_and(|c| inside(p, &c))).map(|i| i + 4);
                }
            }
        }
        if let (Some(part), Some(p), true) = (over, hand, pressed) {
            self.grip = Some(Grip { part, from: at, start: p, angle: 0.0 });
        }
        if !down {
            self.grip = None;
        }
        let lit = self.grip.map(|g| g.part).or(over);
        self.draw(painter, lens, at, middle, &axes, long, lit, &ring);
        let (Some(g), Some(p)) = (self.grip, hand) else { return (None, over.is_some()) };
        let ray = lens.ray(p);
        let first = lens.ray(g.start);
        let axis = axes[g.part % 4 % 3];
        let to_step = |v: f32| if snap { (v / self.step.max(1e-3)).round() * self.step } else { v };
        let pull = match self.tool {
            Tool::Move if g.part < 3 => {
                // The plane through the axis that looks at the eye the most.
                let normal = axis.cross(lens.ahead()).cross(axis).normalize_or(lens.ahead());
                let by = meets(ray, g.from, normal).zip(meets(first, g.from, normal)).map_or(0.0, |(a, b)| (a - b).dot(axis));
                Pull::By(axis * to_step(by))
            }
            Tool::Move => {
                let normal = if g.part >= 4 { axes[g.part - 4] } else { lens.ahead() };
                let by = meets(ray, g.from, normal).zip(meets(first, g.from, normal)).map_or(Vec3::ZERO, |(a, b)| a - b);
                let by = axes.iter().map(|a| *a * to_step(by.dot(*a))).sum::<Vec3>();
                Pull::By(by.clamp_length_max(5_000.0))
            }
            Tool::Turn => {
                let c = lens.spot(g.from).unwrap_or(middle);
                let (a, b) = (g.start - c, p - c);
                let mut degrees = (a.angle() - b.angle()).to_degrees();
                // (Seen from behind it goes the other way round.)
                if axis.dot(lens.ahead()) > 0.0 {
                    degrees = -degrees;
                }
                // More than half a turn at once is a hand going round further.
                let was = g.angle;
                degrees = was + (degrees - was + 180.0).rem_euclid(360.0) - 180.0;
                if let Some(g) = &mut self.grip {
                    g.angle = degrees;
                }
                Pull::Around(axis, if snap { (degrees / NOTCH).round() * NOTCH } else { degrees })
            }
            _ => {
                let k = if g.part == 3 {
                    1.0 + ((p.x - g.start.x) - (p.y - g.start.y)) / 120.0
                } else {
                    let tip = lens.spot(at + axis * long).unwrap_or(middle);
                    let way = (tip - middle).normalized();
                    1.0 + (p - g.start).dot(way) / LONG
                };
                let k = if snap { ((k * 4.0).round() / 4.0).max(0.25) } else { k.max(0.02) };
                Pull::Times(if g.part == 3 { Vec3::splat(k) } else { Vec3::ONE.with_x(if g.part == 0 { k } else { 1.0 }).with_y(if g.part == 1 { k } else { 1.0 }).with_z(if g.part == 2 { k } else { 1.0 }) })
            }
        };
        (Some(pull), true)
    }

    /// The small square between two arrows: moves along both.
    fn patch(&self, lens: &Lens, at: Vec3, axes: &[Vec3; 3], long: f32, i: usize) -> Option<[Pos2; 4]> {
        let (a, b) = (axes[(i + 1) % 3] * long, axes[(i + 2) % 3] * long);
        let c = [a * 0.22 + b * 0.22, a * 0.42 + b * 0.22, a * 0.42 + b * 0.42, a * 0.22 + b * 0.42].map(|o| lens.spot(at + o));
        // (From the side it is only a line.)
        (axes[i].dot(lens.ahead()).abs() > 0.15).then_some([c[0]?, c[1]?, c[2]?, c[3]?])
    }

    #[allow(clippy::too_many_arguments)]
    fn draw(&self, painter: &egui::Painter, lens: &Lens, at: Vec3, middle: Pos2, axes: &[Vec3; 3], long: f32, lit: Option<usize>, ring: &dyn Fn(usize) -> Vec<Pos2>) {
        let ink = |i: usize| if lit == Some(i) { HOT } else { AXES[i % 4 % 3] };
        for i in 0..3 {
            let c = ink(i);
            let stroke = Stroke::new(if lit == Some(i) { 4.0 } else { 2.6 }, c);
            if self.tool == Tool::Turn {
                for w in ring(i).windows(2).filter(|w| w[0].distance(w[1]) < 30.0) {
                    painter.line_segment([w[0], w[1]], stroke);
                }
                continue;
            }
            let Some(tip) = lens.spot(at + axes[i] * long) else { continue };
            if tip.distance(middle) < 8.0 {
                continue;
            }
            painter.line_segment([middle, tip], stroke);
            let way = (tip - middle).normalized();
            if self.tool == Tool::Size {
                painter.rect_filled(Rect::from_center_size(tip, egui::Vec2::splat(11.0)), 2.0, c);
            } else {
                let side = way.rot90() * 6.0;
                painter.add(egui::Shape::convex_polygon(vec![tip + way * 13.0, tip + side, tip - side], c, Stroke::NONE));
            }
            if self.tool == Tool::Move && let Some(p) = self.patch(lens, at, axes, long, i) {
                let c = ink(i + 4);
                let c = if lit == Some(i + 4) { c } else { AXES[i] };
                painter.add(egui::Shape::convex_polygon(p.to_vec(), c.gamma_multiply(if lit == Some(i + 4) { 0.8 } else { 0.35 }), Stroke::new(1.0, c)));
            }
        }
        if self.tool != Tool::Turn {
            painter.circle(middle, if lit == Some(3) { 8.0 } else { 6.0 }, if lit == Some(3) { HOT } else { Color32::WHITE }, Stroke::new(1.0, Color32::BLACK));
        }
    }
}

fn inside(p: Pos2, c: &[Pos2; 4]) -> bool {
    let side = |i: usize| { let (a, b) = (c[i], c[(i + 1) % 4]); (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x) };
    let s = [side(0), side(1), side(2), side(3)];
    s.iter().all(|v| *v >= 0.0) || s.iter().all(|v| *v <= 0.0)
}

/// The edges of a box as pairs of its corners.
pub fn edges(low: Vec3, high: Vec3) -> [(Vec3, Vec3); 12] {
    let c = |i: usize| Vec3::new(if i & 1 == 0 { low.x } else { high.x }, if i & 2 == 0 { low.y } else { high.y }, if i & 4 == 0 { low.z } else { high.z });
    [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)].map(|(a, b)| (c(a), c(b)))
}

/// A net of lines on the floor, fading out: where zero is, and how large a metre.
pub fn floor(painter: &egui::Painter, lens: &Lens, middle: Vec3, reach: f32, side: bool) {
    // As many lines whatever the distance: one, five or 25 metres apart.
    let step = [0.25f32, 1.0, 5.0, 25.0, 100.0].into_iter().find(|s| reach / s < 26.0).unwrap_or(100.0);
    let n = (reach / step).ceil() as i32;
    let (cx, cy) = ((middle.x / step).round(), (if side { middle.y } else { middle.z } / step).round());
    let place = |a: f32, b: f32| if side { Vec3::new(a, b, 0.0) } else { Vec3::new(a, 0.0, b) };
    for i in -n..=n {
        for along in [true, false] {
            let k = if along { cy } else { cx } + i as f32;
            let ink = if k == 0.0 { AXES[if along { 0 } else if side { 1 } else { 2 }] } else { Color32::from_gray(170) };
            let strong = if k == 0.0 { 0.65 } else if k as i32 % 5 == 0 { 0.26 } else { 0.12 };
            // In pieces, so that what is behind the eye is only left out where it is.
            let mut last: Option<Pos2> = None;
            for j in -n..=n {
                let m = if along { cx } else { cy } + j as f32;
                let p = lens.spot(if along { place(m * step, k * step) } else { place(k * step, m * step) });
                if let (Some(a), Some(b)) = (last, p) {
                    let fade = 1.0 - (i as f32 / n as f32).powi(2).max((j as f32 / n as f32).powi(2));
                    if (lens.rect.expand(60.0).contains(a) || lens.rect.expand(60.0).contains(b)) && fade > 0.02 {
                        painter.line_segment([a, b], Stroke::new(1.0, ink.gamma_multiply(strong * fade)));
                    }
                }
                last = p;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_egui::egui::vec2;

    fn lens(flat: bool) -> Lens {
        let o = Orbit { flat, ..Orbit::default() };
        Lens::new(Rect::from_min_size(pos2(200.0, 50.0), vec2(800.0, 450.0)), &o.sight())
    }

    #[test]
    fn what_is_seen_at_a_point_is_hit_through_it() {
        for flat in [false, true] {
            let l = lens(flat);
            for p in [Vec3::ZERO, Vec3::new(3.0, 1.0, -4.0), Vec3::new(-2.0, 0.5, 2.0)] {
                let (from, way) = l.ray(l.spot(p).unwrap());
                assert!((p - from).cross(way).length() < 0.01, "{flat} {p}");
            }
        }
    }

    #[test]
    fn a_box_is_hit_where_it_is() {
        let at = oz_lathe::scene::Spot { at: Vec3::new(0.0, 0.0, -5.0), turn: Quat::from_rotation_y(0.7), size: Vec3::splat(2.0) };
        let half = Vec3::splat(0.5);
        assert!(hits((Vec3::ZERO, Vec3::NEG_Z), &at, -half, half).is_some_and(|t| t > 3.0 && t < 4.2));
        assert!(hits((Vec3::ZERO, Vec3::X), &at, -half, half).is_none());
        assert!(hits((Vec3::ZERO, Vec3::Z), &at, -half, half).is_none(), "behind");
    }

    #[test]
    fn an_arrow_moves_along_itself_only() {
        let ctx = egui::Context::default();
        let l = lens(false);
        let mut g = Gizmo { step: 0.5, ..Gizmo::default() };
        let (from, tip) = (l.spot(Vec3::X * 0.8).unwrap(), l.spot(Vec3::X * 2.8).unwrap());
        let mut last = None;
        let mut out = ctx.run_ui(Default::default(), |ui| {
            let p = ui.painter().clone();
            g.show(&p, &l, Vec3::ZERO, Quat::IDENTITY, Some(from), true, true, false);
            last = g.show(&p, &l, Vec3::ZERO, Quat::IDENTITY, Some(tip), true, false, false).0;
        });
        out.textures_delta.clear();
        let Some(Pull::By(v)) = last else { panic!("{last:?}") };
        assert!((v - Vec3::X * 2.0).length() < 0.1, "{v}");
    }
}
