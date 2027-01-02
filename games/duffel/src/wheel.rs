//! The wheel of medicine: hold the button, point at one of four, let go. A short press takes what fits best.
//! The right mouse button, or the one that drops things on a pad, drops the one that is pointed at.

use crate::{
    round::{FOCUS, LAY},
    walker::{Extra, State, Walker},
};
use oz_arcade::{controls::Menu, prelude::*};

/// Held for longer than this it is the wheel; anything shorter takes what fits best.
const HOLD_SECONDS: f32 = 0.20;
/// How far the mouse has to go to mean one of them, and how much farther it is remembered, in radians of looking.
const MEANT: f32 = 0.055;
const FAR: f32 = 0.16;
/// The same for a stick.
const PUSHED: f32 = 0.45;
/// A stick is let go of a little sooner than the button: so long it still counts.
const LINGERS_SECONDS: f32 = 0.25;
/// The thumb that pushed the stick also presses the button to drop: for that it counts for longer.
const DROPS_SECONDS: f32 = 1.5;

/// What lies where, from the top on, clockwise: what heals is above and to the left.
pub const LAID: [Extra; 4] = [Extra::Medkit, Extra::Dose, Extra::Cure, Extra::Bandage];

/// And in which direction that is (right, up).
const SIDES: [Vec2; 4] = [Vec2::Y, Vec2::X, Vec2::NEG_Y, Vec2::NEG_X];

#[derive(Clone, Copy, Debug, Default)]
pub struct Wheel {
    /// Seconds the button is down by now.
    held: f32,
    at: Vec2,
    meant: Option<usize>,
    lingers: f32,
    /// What was pointed at last, and for how long that can still be dropped.
    last: Option<(usize, f32)>,
    /// One of these was dropped: letting go on it does not take another one.
    dropped: Option<usize>,
}

/// What came of a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    Nothing,
    /// Only a short press.
    Tapped,
    /// Let go on this one.
    Takes(Extra),
    /// Dropped this one; the wheel stays open.
    Drops(Extra),
}

impl Wheel {
    pub fn open(&self) -> bool {
        self.held > HOLD_SECONDS
    }
    pub fn meant(&self) -> Option<Extra> {
        self.meant.map(|i| LAID[i])
    }
    /// What can be dropped now.
    pub fn droppable(&self) -> Option<Extra> {
        self.last.map(|(i, _)| LAID[i])
    }
    /// Keeps in mind what is pointed at.
    fn remember(&mut self, dt: f32) {
        self.last = self.meant.map(|i| (i, DROPS_SECONDS)).or(self.last.map(|(i, left)| (i, left - dt)).filter(|l| l.1 > 0.0));
        if self.meant.is_some() && self.meant != self.dropped {
            self.dropped = None;
        }
    }
    /// The button to drop was pressed.
    fn drop(&mut self) -> Option<Extra> {
        let (i, _) = self.last?;
        (self.last, self.dropped) = (Some((i, DROPS_SECONDS)), Some(i));
        Some(LAID[i])
    }
    /// The button was let go of.
    fn end(&self) -> Turn {
        if !self.open() {
            return Turn::Tapped;
        }
        self.meant.filter(|i| self.dropped != Some(*i)).map_or(Turn::Nothing, |i| Turn::Takes(LAID[i]))
    }
    /// The mouse's own wheel: on, clockwise, to the next one there is any of.
    fn scrolled(&mut self, notches: i32, me: &Walker) {
        let many = LAID.len();
        for _ in 0..notches.unsigned_abs() {
            let step = if notches > 0 { 1 } else { many - 1 };
            let from = self.meant.unwrap_or(if notches > 0 { many - 1 } else { 0 });
            let Some(next) = (1..=many).map(|n| (from + n * step) % many).find(|i| me.has(LAID[*i]) > 0) else { return };
            // (As if the mouse had gone there: from there it goes on.)
            (self.meant, self.at) = (Some(next), SIDES[next] * MEANT * 1.6);
        }
    }
    /// The mouse went so far (right, up).
    fn moved(&mut self, by: Vec2) {
        self.at = (self.at + by).clamp_length_max(FAR);
        self.meant = (self.at.length() > MEANT).then(|| side(self.at));
    }
    /// A stick is pushed so far.
    fn pushed(&mut self, push: Vec2, dt: f32) {
        if push.length() > PUSHED {
            (self.meant, self.lingers) = (Some(side(push)), LINGERS_SECONDS);
        } else {
            self.lingers -= dt;
            if self.lingers < 0.0 {
                self.meant = None;
            }
        }
    }
}

/// What drops the one that is pointed at. (A mouse is in the hand that points, and has nothing to aim at then.)
pub fn drops_with(pad: bool) -> Do {
    if pad { LAY } else { FOCUS }
}

/// Which of the four is there.
fn side(to: Vec2) -> usize {
    if to.y.abs() >= to.x.abs() { if to.y > 0.0 { 0 } else { 2 } } else if to.x > 0.0 { 1 } else { 3 }
}

/// One frame of the button. While the wheel is open it has the mouse or the sticks for itself: `play` loses them.
#[expect(clippy::too_many_arguments, reason = "it stands between all of these")]
pub fn turn(wheel: &mut Option<Wheel>, play: &mut Play, (hit, held): (bool, bool), notches: i32, menu: &Menu, settings: &Settings, me: &Walker, dt: f32) -> Turn {
    if me.state != State::Up || me.asks.is_some() || me.home.is_some() {
        *wheel = None;
        return Turn::Nothing;
    }
    if hit {
        *wheel = Some(Wheel::default());
    }
    let Some(w) = wheel else { return Turn::Nothing };
    if !held {
        return wheel.take().unwrap_or_default().end();
    }
    w.held += dt;
    if w.open() {
        // (Up is up here, however one likes to look around.)
        let pad = menu.device.is_pad();
        let up = if settings.on(if pad { "look_flip" } else { "mouse_flip" }) { -1.0 } else { 1.0 };
        let look = play.look * Vec2::new(1.0, up);
        if pad {
            // The thumb on the right is on the button: the left stick does it, or the right one for who can.
            let speed = crate::round::LOOK_A_SECOND * Vec2::new(settings.get("look_x"), settings.get("look_y"));
            let right = look / (speed * dt.max(1e-4));
            w.pushed(if play.step.length() > right.length() { play.step } else { right }, dt);
            play.step = Vec2::ZERO;
        } else {
            w.moved(look);
            w.scrolled(notches, me);
        }
        play.look = Vec2::ZERO;
        // (A mouse that is in the middle means nothing: only a thumb has to leave its stick.)
        w.remember(if pad { dt } else { DROPS_SECONDS });
        if play.hit(drops_with(pad)) && let Some(extra) = w.drop() {
            return Turn::Drops(extra);
        }
    }
    Turn::Nothing
}

/// The open wheel, in the middle of the screen.
pub fn draw(hud: &mut Hud, w: &Wheel, me: &Walker, ink: impl Fn(Extra) -> Vec3, pad: bool, drop: &str) {
    const WHITE: Vec3 = Vec3::new(0.92, 0.94, 0.98);
    const GREY: Vec3 = Vec3::new(0.60, 0.62, 0.68);
    const AWAY: Vec2 = Vec2::new(168.0, 92.0);
    const CARD: Vec2 = Vec2::new(184.0, 78.0);
    /// Behind what the buttons do.
    const HINTS: Rect = Rect { min: Vec2::new(-180.0, -188.0), max: Vec2::new(180.0, -138.0) };
    hud.rise();
    for (i, extra) in LAID.into_iter().enumerate() {
        let middle = [Vec2::NEG_Y, Vec2::X, Vec2::Y, Vec2::NEG_X][i] * AWAY;
        let (many, useless) = (me.has(extra), me.useless(extra));
        let (chosen, color) = (w.meant == Some(i), if useless.is_none() { ink(extra) } else { GREY });
        let size = CARD * if chosen { 1.08 } else { 1.0 };
        hud.plate(At::Middle, middle - size * 0.5, size, if chosen { color * 0.30 } else { Vec3::splat(0.012) }, 0.92, 12.0);
        hud.rim(At::Middle, middle - size * 0.5, size, if chosen { WHITE } else { color }, if chosen { 1.0 } else { 0.55 }, 12.0, if chosen { 3.0 } else { 1.5 });
        crate::board::lean(hud, At::Middle, middle + Vec2::new(0.0, -31.0), 17.0, if useless.is_none() { WHITE } else { GREY }, 1.0, extra.name(), true, 0.5);
        crate::board::lean(hud, At::Middle, middle + Vec2::new(0.0, -8.0), 14.0, color, 1.0, if many == 0 { "NONE LEFT".to_string() } else { format!("YOU HAVE {many}") }, false, 0.5);
        crate::board::lean(hud, At::Middle, middle + Vec2::new(0.0, 12.0), 13.0, GREY, 1.0, useless.filter(|_| many > 0).map_or_else(|| extra.does(), String::from), false, 0.5);
    }
    // (A dot shows where the mouse is by now.)
    if !pad {
        hud.disc(At::Middle, Vec2::new(w.at.x, -w.at.y) / FAR * 42.0, 5.0, WHITE, 0.95, 0.0);
    }
    hud.plate(At::Middle, HINTS.min, HINTS.size(), Vec3::ZERO, 0.72, 10.0);
    crate::board::lean(hud, At::Middle, Vec2::new(0.0, -183.0), 14.0, WHITE, 0.95, if pad { "POINT WITH THE LEFT STICK, THEN LET GO" } else { "POINT OR SCROLL, THEN LET GO" }, false, 0.5);
    let (ink, words) = match w.droppable().filter(|e| me.has(*e) > 0) {
        Some(extra) => (WHITE, format!("{drop}: DROP THE {}", extra.name())),
        None => (GREY, format!("{drop}: DROP IT FOR A FRIEND")),
    };
    crate::board::lean(hud, At::Middle, Vec2::new(0.0, -161.0), 14.0, ink, 0.95, words, false, 0.5);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn up_is_up_and_the_middle_is_nothing() {
        let mut w = Wheel::default();
        w.moved(Vec2::new(0.01, 0.01));
        assert_eq!(w.meant(), None);
        for (to, what) in [(Vec2::Y, Extra::Medkit), (Vec2::X, Extra::Dose), (Vec2::NEG_Y, Extra::Cure), (Vec2::NEG_X, Extra::Bandage)] {
            let mut w = Wheel::default();
            w.moved(to);
            assert_eq!(w.meant(), Some(what));
            // Back across the middle with a movement as long: the one on the other side.
            w.moved(-to * FAR * 2.0);
            assert_ne!(w.meant(), Some(what));
        }
    }

    /// The mouse's own wheel goes round all there is any of, and the mouse goes on from there.
    #[test]
    fn it_can_be_scrolled() {
        let place = crate::place::Place::new(3);
        let mut me = Walker::new(&place, &crate::kit::Kit::default(), 0, 0);
        (me.medkits, me.bandages, me.cures, me.doses) = (1, 1, 1, 0);
        let mut w = Wheel { held: 1.0, ..default() };
        let mut seen = Vec::new();
        for notches in [1, 1, 1, 1, -1, -2] {
            w.scrolled(notches, &me);
            w.moved(Vec2::ZERO);
            seen.extend(w.meant());
        }
        assert_eq!(seen, [Extra::Medkit, Extra::Cure, Extra::Bandage, Extra::Medkit, Extra::Bandage, Extra::Medkit]);
        assert_eq!(w.end(), Turn::Takes(Extra::Medkit));
        (me.medkits, me.bandages, me.cures) = (0, 0, 0);
        let mut w = Wheel::default();
        w.scrolled(3, &me);
        assert_eq!(w.meant(), None);
    }

    /// What was dropped is not taken as well, and the thumb has time to get to the button.
    #[test]
    fn dropping_is_not_taking() {
        let mut w = Wheel { held: 1.0, ..default() };
        assert_eq!((w.drop(), w.end()), (None, Turn::Nothing));
        w.pushed(Vec2::NEG_X, 0.016);
        w.remember(0.016);
        assert_eq!(w.end(), Turn::Takes(Extra::Bandage));
        w.pushed(Vec2::ZERO, LINGERS_SECONDS * 2.0);
        w.remember(LINGERS_SECONDS * 2.0);
        assert_eq!((w.meant(), w.drop(), w.drop()), (None, Some(Extra::Bandage), Some(Extra::Bandage)));
        w.pushed(Vec2::NEG_X, 0.016);
        w.remember(0.016);
        assert_eq!(w.end(), Turn::Nothing);
        // Another one is taken as ever.
        w.pushed(Vec2::Y, 0.016);
        w.remember(0.016);
        assert_eq!(w.end(), Turn::Takes(Extra::Medkit));
        w.pushed(Vec2::ZERO, DROPS_SECONDS);
        w.remember(DROPS_SECONDS);
        assert_eq!(w.drop(), None);
    }

    /// A stick springs back before the button is up, and it is still meant; but not for ever.
    #[test]
    fn a_stick_lingers() {
        let mut w = Wheel::default();
        w.pushed(Vec2::NEG_X, 0.016);
        w.pushed(Vec2::ZERO, 0.1);
        assert_eq!(w.meant(), Some(Extra::Bandage));
        w.pushed(Vec2::ZERO, LINGERS_SECONDS);
        assert_eq!(w.meant(), None);
    }
}
