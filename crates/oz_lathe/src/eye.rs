//! What each player sees the world from: follows whoever a camera follows, softly, and never
//! from inside a wall.

use crate::{kinds::Kind, scene::Id, stage::Stage};
use glam::{EulerRot, Quat, Vec3};

/// A view of the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// Where the eye is.
    pub at: Vec3,
    /// How it is turned; it looks along -z.
    pub turn: Quat,
    /// Degrees seen from side to side.
    pub wide: f32,
    /// Metres seen from top to bottom, if nothing gets smaller with distance.
    pub flat: Option<f32>,
    /// The player turns it by hand; otherwise forward is wherever it looks.
    pub steered: bool,
    /// Whose eyes these are: they do not see themselves.
    pub inside: Id,
    /// What must be seen: whatever stands between the eye and this place is to be drawn
    /// see-through.
    pub clear: Option<Vec3>,
}

impl Default for View {
    fn default() -> Self {
        let at = Vec3::new(0.0, 6.0, 12.0);
        Self { at, turn: Quat::from_rotation_x(-0.42), wide: 80.0, flat: None, steered: false, inside: 0, clear: None }
    }
}

impl View {
    /// Radians to the left it looks.
    pub fn yaw(&self) -> f32 {
        let ahead = self.turn * Vec3::NEG_Z;
        // (Looking straight down, up on the screen is forward.)
        let ahead = if ahead.y.abs() > 0.95 { self.turn * Vec3::Y } else { ahead };
        (-ahead.x).atan2(-ahead.z)
    }
}

/// One player's eye, which remembers where it was.
#[derive(Default)]
pub struct Eye {
    camera: Id,
    focus: Option<Vec3>,
    far: f32,
    /// The mouse is a pointer in what it saw last, not a head that turns.
    pub points: bool,
}

/// How near a wall the eye may come.
const NOSE: f32 = 0.25;
/// A trunk or a post up to so many metres wide is looked through, not dodged: an eye that jumps
/// for every tree one walks past makes seasick.
const THIN: f32 = 1.3;
/// More thin things than this are not looked for in one line.
const MOST_THIN: usize = 8;

/// Whether something is so thin that seeing through it is better than going around it.
fn thin(stage: &Stage, id: Id) -> bool {
    stage.lives.get(&id).is_some_and(|l| l.node.kind == Kind::Solid && {
        let size = l.node.vec("size") * l.spot.size;
        size.x.max(size.z) < THIN
    })
}

impl Eye {
    /// What somebody sees now, with their hands turned this way. `k` is how far between the last
    /// step and this one it is shown.
    pub fn see(&mut self, stage: &Stage, person: u8, yaw: f32, pitch: f32, k: f32, dt: f32) -> View {
        self.points = false;
        let node = stage.person(person).map_or(0, |p| p.node);
        let usable = |l: &crate::stage::Live| l.node.kind == Kind::Camera && l.node.on("on") && !l.node.hidden;
        let mine = stage.lives.iter().find(|(_, l)| usable(l) && l.owner == Some(person));
        let Some((id, l)) = mine.or_else(|| stage.lives.iter().find(|(_, l)| usable(l) && l.owner.is_none())) else { return View::default() };
        if *id != self.camera {
            *self = Self { camera: *id, focus: None, far: l.node.number("far"), points: false };
        }
        let n = &l.node;
        let spot = l.was.toward(&l.spot, k);
        let at_of = |id: Id| stage.lives.get(&id).map(|l| (l.was.at.lerp(l.spot.at, k), l.velocity));
        let after = n.text("after");
        // Whom it looks after: somebody by name, its player, or everybody.
        let mut whom: Vec<(Vec3, Vec3)> = if !after.is_empty() {
            stage.near(*id, &after).and_then(at_of).into_iter().collect()
        } else if l.owner.is_some() {
            at_of(node).into_iter().collect()
        } else {
            stage.people.iter().filter_map(|p| at_of(p.node)).collect()
        };
        let view = n.text("view");
        let wide = n.number("wide");
        let somebody = !whom.is_empty();
        if whom.is_empty() {
            whom.push((self.focus.unwrap_or(spot.at), Vec3::ZERO));
        }
        let many = whom.len() as f32;
        let middle = whom.iter().map(|w| w.0).sum::<Vec3>() / many;
        let spread = whom.iter().map(|w| w.0.distance(middle)).fold(0.0, f32::max);
        let ahead = whom.iter().map(|w| w.1).sum::<Vec3>() / many * Vec3::new(1.0, if view == "side" { 0.25 } else { 0.0 }, 1.0);
        let ahead = ahead.clamp_length_max(8.0) / 8.0 * n.number("ahead");
        let target = middle + if somebody { Vec3::Y * n.number("lift") + ahead } else { Vec3::ZERO };
        let soft = n.number("soft");
        let was = self.focus.filter(|f| f.distance(target) < 40.0).unwrap_or(target);
        let hold = if soft < 0.01 || view == "eyes" { 1.0 } else { 1.0 - (-dt / soft).exp() };
        // From behind only the height is soft: sideways it would feel like a delay.
        let mut focus = was.lerp(target, hold);
        if view == "behind" {
            focus = target.with_y(focus.y);
        }
        self.focus = Some(focus);
        let far = n.number("far") + spread * 1.5;
        let flat = n.on("flat").then(|| 2.0 * far * (wide.to_radians() * 0.5).tan() * 9.0 / 16.0);
        let through = n.on("through");
        self.points = n.on("points");
        let base = View { wide, flat, clear: (through && somebody).then_some(focus), ..View::default() };
        let hand = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);
        match view.as_str() {
            "eyes" => View { at: focus, turn: hand, steered: true, inside: node, flat: None, clear: None, ..base },
            "behind" => {
                let back = hand * Vec3::Z;
                let mut but = vec![node];
                but.extend(stage.branch(node));
                but.extend(stage.lives.iter().filter(|(_, l)| matches!(l.node.kind, Kind::Walker | Kind::Body)).map(|(id, _)| *id));
                let mut hit = stage.ray(focus, back, far + NOSE, &but, None);
                for _ in 0..MOST_THIN {
                    let Some(h) = hit.filter(|h| through && thin(stage, h.0)) else { break };
                    but.push(h.0);
                    hit = stage.ray(focus, back, far + NOSE, &but, None);
                }
                let room = hit.map_or(far, |h| (h.1 - NOSE).max(0.3));
                // In at once, out softly.
                self.far = if room < self.far { room } else { self.far + (room - self.far) * (1.0 - (-5.0 * dt).exp()) };
                View { at: focus + back * self.far, turn: hand, steered: true, inside: if self.far < 0.9 { node } else { 0 }, ..base }
            }
            "follow" => View { at: focus - spot.ahead() * far, turn: spot.turn, ..base },
            "side" => View { at: focus + Vec3::Z * far, turn: Quat::IDENTITY, ..base },
            "above" => {
                let turn = Quat::from_rotation_x(if n.on("flat") { -std::f32::consts::FRAC_PI_2 } else { -1.13 });
                View { at: focus + turn * Vec3::Z * far, turn, ..base }
            }
            _ if !after.is_empty() && somebody => {
                let way = (focus - spot.at).normalize_or(Vec3::NEG_Z);
                View { at: spot.at, turn: Quat::from_euler(EulerRot::YXZ, (-way.x).atan2(-way.z), way.y.clamp(-1.0, 1.0).asin(), 0.0), ..base }
            }
            _ => View { at: spot.at, turn: spot.turn, ..base },
        }
    }
}
