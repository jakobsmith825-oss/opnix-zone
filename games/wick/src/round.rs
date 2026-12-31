//! One night as this machine sees it: the house, its own player, and the others.
//!
//! Alone or together is the same here. This machine moves its own player and [`Room::say`]s what
//! they did; whoever hosts hears it, moves the house on and [`Room::tell`]s everyone what came of
//! it. Alone, one hosts a room with nobody else in it.

use crate::{
    house::{Did, End, House, News},
    pages::RESULT,
    place::Place,
    walker::{Fall, Fx, Hands, Pose, Walker, autopilot},
};
use oz_arcade::prelude::*;

pub const TOUCH: Do = Do::first(0);
pub const HOOD: Do = Do::first(1);
pub const RUN: Do = Do::first(2);
pub const STRIKE: Do = Do::first(3);

/// How long the end is looked at before the page about it comes.
const END_SECONDS: f32 = 3.0;

/// How the last one went, for the page after it.
#[derive(Clone)]
pub struct Last {
    pub end: End,
    /// What brought this player down, if they were still down.
    pub fall: Option<Fall>,
    pub seconds: f32,
    pub lit: usize,
    pub best: bool,
    /// Everybody's name and color, and whether they got out.
    pub rows: Vec<(String, Vec3, bool)>,
}

#[derive(Resource)]
pub struct Round {
    no: u32,
    pub place: Place,
    pub house: House,
    /// A guest: the newest copy the host sent.
    newest: Option<House>,
    pub me: Walker,
    pub others: Vec<(u8, Pose)>,
    /// What happened in this frame: to this player, and to everyone.
    pub fx: Vec<Fx>,
    pub news: Vec<News>,
    pub bot: bool,
    /// Always the same night, for scripts.
    pub seed: Option<u64>,
    /// Seconds since it ended.
    pub after: f32,
    pub last: Option<Last>,
}

impl Default for Round {
    fn default() -> Self {
        let place = Place::default();
        Self { no: 0, house: House::new(&place, 1, 0), newest: None, me: Walker::new(&place, 0), place, others: Vec::new(), fx: Vec::new(), news: Vec::new(), bot: false, seed: None, after: 0.0, last: None }
    }
}

/// The profile keeps the quickest way out alone and together apart.
pub fn best_key(players: usize) -> &'static str {
    if players > 1 { "best_together" } else { "best" }
}

pub fn run(mut round: ResMut<Round>, mut room: ResMut<Room>, shell: Option<ResMut<Shell>>, mut profile: ResMut<Profile>, play: Res<Play>, time: Res<Time>) {
    let r = &mut *round;
    if r.no != room.round() {
        // Another night each time. (A guest's own is replaced by the host's at once.)
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_micros() as u64);
        (r.no, r.after, r.newest) = (room.round(), 0.0, None);
        (r.house, r.me) = (House::new(&r.place, room.here().count(), r.seed.unwrap_or(seed)), Walker::new(&r.place, room.me));
    }
    // (After a hitch nobody is suddenly somewhere else.)
    let dt = time.delta_secs().min(0.05);
    r.others = room.others();

    // This player.
    let hands = if r.bot {
        autopilot(&r.me, &r.house, &r.others, &r.place)
    } else {
        Hands { step: play.step, look: play.look, touch: play.hit(TOUCH), holds: play.held(TOUCH), hood: play.hit(HOOD), run: play.held(RUN), strike: play.hit(STRIKE) }
    };
    let (fx, dids) = r.me.step(&r.place, &r.house, &r.others, &hands, dt);
    r.fx = fx;
    for did in dids {
        room.say(&did);
    }
    room.pose(&r.me.pose());

    // The house.
    if room.hosting() {
        let dids: Vec<(u8, Did)> = room.hear();
        let mut bodies = r.others.clone();
        bodies.push((room.me, r.me.pose()));
        for news in r.house.step(&r.place, &bodies, room.here().count(), dids, dt) {
            room.tell(&news);
        }
        room.publish(|| r.house.clone());
    } else {
        if let Some((_, newest)) = room.learn::<House>().filter(|(_, h)| h.fits(&r.place)) {
            r.newest = Some(newest);
        }
        if let Some(newest) = &r.newest {
            r.house.follow(newest, dt);
        }
    }

    // What came of it all.
    r.news = room.news();
    for news in &r.news {
        r.fx.extend(r.me.hear(&r.place, news, room.me));
    }
    let Some(end) = r.house.end else { return };
    if r.after == 0.0 {
        finish(r, end, &room, &mut profile);
        if let Some(mut shell) = shell {
            shell.results = Some(RESULT);
        }
    }
    r.after += dt.max(f32::EPSILON);
    if r.after > END_SECONDS && room.hosting() {
        room.finish();
    }
}

fn finish(r: &mut Round, end: End, room: &Room, profile: &mut Profile) {
    let free = end == End::Free;
    let out = |id: u8| free && if id == room.me { !r.me.down() } else { r.others.iter().any(|(other, p)| *other == id && !p.down) };
    let rows: Vec<_> = room.seats().iter().map(|s| (s.name.clone(), room.color(s.id), out(s.id))).collect();
    let best = out(room.me) && profile.least(best_key(rows.len()), (r.house.seconds * 100.0) as i64);
    r.last = Some(Last { end, fall: r.me.fallen.map(|(fall, _)| fall), seconds: r.house.seconds, lit: r.house.lit.iter().filter(|lit| **lit).count(), best, rows });
    profile.save();
}

#[cfg(test)]
mod tests {
    use super::*;
    use oz_arcade::pair::{Pair, once};

    /// Two machines, real sockets, a whole night.
    #[test]
    fn host_and_guest_share_one_night() {
        let mut pair = Pair::new(&crate::GAME, |w| w.insert_resource(Round { bot: true, seed: Some(4), ..default() }));
        let mut heard = [0, 0];
        let frame = |w: &mut World| {
            if w.resource::<Room>().playing() {
                once(w, run);
            }
        };
        pair.until(200, frame, |p| p.host.resource::<Round>().others.len() == 1 && p.guest.resource::<Round>().others.len() == 1);
        // The guest lights one, and the host has it too.
        pair.until(3000, frame, |p| p.guest.resource::<Round>().house.lit.contains(&true));
        // One of them lies on the floor: the other machine sees that, and the night goes on.
        pair.guest.resource_mut::<Round>().me.dread = 2.0;
        pair.until(60, frame, |p| p.host.resource::<Round>().others.iter().any(|(_, o)| o.down));
        pair.until(
            12_000,
            |w| {
                frame(w);
                let i = w.resource::<Room>().me as usize;
                heard[i] += w.resource::<Round>().news.len();
                w.resource_mut::<Round>().news.clear();
            },
            |p| p.host.resource::<Round>().last.is_some() && p.guest.resource::<Round>().last.is_some(),
        );
        let last = |w: &World| w.resource::<Round>().last.clone().unwrap();
        let (a, b) = (last(&pair.host), last(&pair.guest));
        assert_eq!((a.end, a.lit, a.rows.len()), (b.end, b.lit, b.rows.len()));
        assert_eq!(a.rows.iter().map(|r| r.2).collect::<Vec<_>>(), b.rows.iter().map(|r| r.2).collect::<Vec<_>>());
        assert!(heard[0] > 0 && heard[1].abs_diff(heard[0]) <= 2, "{heard:?}");
        // And both are back in the room after it.
        pair.until(400, frame, |p| !p.host.resource::<Room>().playing() && !p.guest.resource::<Room>().playing());
    }
}
