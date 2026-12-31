//! One descent on this machine: begins when the menus say so, and hands the rules the player's
//! hands in every frame.

use crate::{
    delve::{Delve, End, Fx, Hands, autopilot},
    pages::RESULT,
    place::Place,
};
use oz_arcade::prelude::*;

pub const TOUCH: Do = Do::first(0);
pub const HOOD: Do = Do::first(1);

/// How long the end is looked at before the page about it comes.
const END_SECONDS: f32 = 3.0;

/// How the last one went, for the page after it.
#[derive(Clone, Copy)]
pub struct Last {
    pub end: End,
    pub seconds: f32,
    pub lit: usize,
    pub best: bool,
}

#[derive(Resource)]
pub struct Round {
    no: u32,
    pub place: Place,
    pub delve: Delve,
    /// What happened in this frame.
    pub fx: Vec<Fx>,
    pub bot: bool,
    /// Seconds since it ended.
    pub after: f32,
    pub last: Option<Last>,
}

impl Default for Round {
    fn default() -> Self {
        let place = Place::default();
        Self { no: 0, delve: Delve::new(&place), place, fx: Vec::new(), bot: false, after: 0.0, last: None }
    }
}

pub fn run(mut round: ResMut<Round>, mut room: ResMut<Room>, mut shell: ResMut<Shell>, mut profile: ResMut<Profile>, play: Res<Play>, time: Res<Time>) {
    let r = &mut *round;
    if r.no != room.round() {
        (r.no, r.after, r.delve) = (room.round(), 0.0, Delve::new(&r.place));
    }
    // (After a hitch nobody is suddenly somewhere else.)
    let dt = time.delta_secs().min(0.05);
    let hands = if r.bot { autopilot(&r.delve, &r.place) } else { Hands { step: play.step, look: play.look, touch: play.hit(TOUCH), hood: play.hit(HOOD) } };
    r.fx = r.delve.step(&r.place, &hands, dt);
    let Some(end) = r.delve.end else { return };
    if r.after == 0.0 {
        let best = end == End::Free && profile.least("best", (r.delve.seconds * 100.0) as i64);
        r.last = Some(Last { end, seconds: r.delve.seconds, lit: r.delve.lit.iter().filter(|lit| **lit).count(), best });
        profile.save();
        shell.results = Some(RESULT);
    }
    r.after += dt;
    if r.after > END_SECONDS {
        room.finish();
    }
}
