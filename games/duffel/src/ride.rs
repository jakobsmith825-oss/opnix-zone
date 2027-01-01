//! Between two districts: the van gets away, and gives up before the next one. From there on it is
//! played: the road in is held by the gang that has the city.
//!
//! The host's clock ([`crate::city::City::ride`]) counts it down for everybody. Nobody in the next
//! district moves until it is over.

use crate::{
    art::up,
    round::Round,
    scene::{Figure, Stance, person, player},
};
use oz_arcade::prelude::*;

pub const RIDE_SECONDS: f32 = 7.8;
/// From here on it can be skipped, so that whoever still fires does not miss it by accident.
pub const SKIP_AFTER_SECONDS: f32 = 0.8;
/// Seconds from its start: it begins to cough, it stands still, and they get out.
const COUGHS: f32 = 3.2;
const STANDS: f32 = 5.0;
const WALKS: f32 = 5.7;
const FADE_SECONDS: f32 = 0.7;
pub const METRES_PER_SECOND: f32 = 15.0;
const WALK: f32 = 1.9;
/// Far from every city.
pub const STAGE: Vec3 = Vec3::new(-1200.0, 0.0, 0.0);

/// What happens for the ears.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Go,
    Cough,
    Bang,
    Door,
}
const CUES: [(f32, Cue); 6] = [(0.05, Cue::Go), (COUGHS, Cue::Cough), (COUGHS + 0.7, Cue::Cough), (COUGHS + 1.2, Cue::Cough), (STANDS - 0.2, Cue::Bang), (WALKS - 0.2, Cue::Door)];

/// What is heard between two frames.
pub fn cues(before: f32, now: f32) -> impl Iterator<Item = Cue> {
    CUES.into_iter().filter(move |(at, _)| before < *at && *at <= now).map(|(_, cue)| cue)
}

/// How far along the road the van is.
fn driven(t: f32) -> f32 {
    let slow = (t.min(STANDS) - COUGHS).max(0.0);
    METRES_PER_SECOND * (t.min(COUGHS) + slow - slow * slow / (2.0 * (STANDS - COUGHS)))
}
/// How fast its engine turns, 0..1.
pub fn engine(t: f32) -> f32 {
    let gone = ((t - COUGHS) / (STANDS - COUGHS)).clamp(0.0, 1.0);
    if t > STANDS { 0.0 } else { (1.0 - 0.7 * gone) * if gone > 0.0 { 0.75 + 0.25 * (t * 23.0).sin().signum() } else { 1.0 } }
}
/// How black it is.
pub fn dark(t: f32) -> f32 {
    (1.0 - t / 0.4).max((t - (RIDE_SECONDS - FADE_SECONDS)) / FADE_SECONDS).clamp(0.0, 1.0)
}
pub fn words(t: f32) -> &'static str {
    match t {
        t if t < COUGHS => "OUT OF THERE",
        t if t < WALKS => "OF ALL THE VANS IN THE CITY...",
        _ => "THE REST IS ON FOOT",
    }
}

/// The road, and the van on it with somebody who shoots after it: so every ride begins. `ill`: how much it coughs.
pub fn getaway(easel: &mut Easel, sparks: &mut Sparks, t: f32, z: f32, ill: f32, now: f32, dt: f32) {
    for i in -1..5 {
        easel.put("road", Transform::from_translation(STAGE + Vec3::Z * (((z / 40.0).floor() + i as f32) * 40.0)), Paint::Own);
    }
    let fast = if t < STANDS { 1.0 } else { 0.0 };
    let bump = (now * 31.0).sin() * 0.012 * fast + (now * 47.0).sin() * 0.03 * ill;
    let van = STAGE + Vec3::new(1.6, bump, z);
    easel.put("van", Transform::from_translation(van).with_rotation(Quat::from_rotation_x((now * 38.0).sin() * 0.012 * ill)), Paint::Own);
    let lights = if ill > 0.0 && (now * 19.0).sin() > 0.2 { 0.25 } else { 1.0 };
    easel.lamp(van + Vec3::new(0.0, 0.9, 6.0), Vec3::new(1.0, 0.93, 0.78), 900.0 * lights, 14.0);
    easel.lamp(van + Vec3::new(0.0, 1.1, -3.6), Vec3::new(1.0, 0.12, 0.05), 260.0, 7.0);
    if fast > 0.0 && ill == 0.0 && sparks.rng.chance(dt * 30.0) {
        // Dust behind it, and somebody who still shoots after it.
        let aside = sparks.rng.range(-0.8, 0.8);
        sparks.puff(van + Vec3::new(aside, 0.2, -2.8), Vec3::new(0.12, 0.10, 0.09), 1, 0.6);
        if t < 2.0 {
            let from = van + Vec3::new(sparks.rng.range(-3.0, 3.0), 1.2, -26.0);
            let to = van + Vec3::new(sparks.rng.range(-3.0, 3.0), sparks.rng.range(0.4, 2.8), 12.0);
            sparks.line(from.lerp(to, 0.4), from.lerp(to, 0.55), Vec3::new(1.0, 0.45, 0.2) * 2.0, 0.05);
        }
    }
}

pub fn draw(r: &Round, room: &Room, easel: &mut Easel, sparks: &mut Sparks, now: f32, dt: f32) {
    let t = r.rode;
    let on = |p: Vec3| STAGE + p;
    let z = driven(t);
    let end = driven(STANDS);
    easel.put("skyline", Transform::from_translation(on(Vec3::Z * (end + 95.0))), Paint::Own);

    // The van, and what is wrong with it.
    let ill = if (COUGHS..STANDS).contains(&t) { 1.0 } else { 0.0 };
    getaway(easel, sparks, t, z, ill, now, dt);
    let hood = on(Vec3::new(1.6, 1.35, z + 2.2));
    if t > COUGHS && sparks.rng.chance(dt * if t < STANDS { 60.0 } else { 22.0 }) {
        sparks.puff(hood, Vec3::splat(if t < STANDS { 0.03 } else { 0.12 }), 1, 0.7);
    }
    if cues(t - dt, t).any(|c| matches!(c, Cue::Cough | Cue::Bang)) {
        sparks.flash(hood, Vec3::new(1.0, 0.5, 0.15) * 3.0, 0.9, 0.09);
        sparks.burst(hood, Vec3::new(1.0, 0.55, 0.2), 16, 4.0);
    }

    // Whoever came along gets out.
    if t > WALKS {
        let mut all: Vec<(u8, _)> = r.others.iter().filter(|(_, p)| p.state != crate::walker::State::Gone).copied().collect();
        if r.me.state != crate::walker::State::Gone {
            all.push((room.me, r.me.pose()));
        }
        all.sort_by_key(|(id, _)| *id);
        let step = (t - WALKS) * WALK;
        for (i, (id, p)) in all.iter().enumerate() {
            let at = Vec2::new(STAGE.x - 0.5 - i as f32 * 0.95, STAGE.z + end + 1.2 - (i % 2) as f32 * 0.7 + step);
            person(easel, 0.0, &player(room.color(*id), *id), &Figure { at, yaw: 0.0, walked: step + i as f32 * 0.4, stance: Stance::Stands, arm: None, bags: p.bags as usize, time: now });
        }
        easel.lamp(up(Vec2::new(STAGE.x - 0.8, STAGE.z + end - 0.5 + step), 2.6), Vec3::new(1.0, 0.85, 0.7), 260.0, 8.0);
    }

    // First beside it, then behind those who walk.
    let k = ((t - STANDS + 0.6) / 2.2).clamp(0.0, 1.0);
    let k = k * k * (3.0 - 2.0 * k);
    let walked = ((t - WALKS).max(0.0)) * WALK * 0.6;
    let eye = Vec3::new(-7.0, 2.6, z + 7.5).lerp(Vec3::new(-2.6, 2.3, end - 6.0 + walked), k);
    let to = Vec3::new(1.4, 1.1, z).lerp(Vec3::new(-0.4, 3.0, end + 24.0), k);
    easel.eye = Transform::from_translation(on(eye)).looking_at(on(to), Vec3::Y);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_van_goes_on_until_it_stands() {
        let mut last = -1.0;
        for i in 0..100 {
            let z = driven(i as f32 * 0.1);
            assert!(z >= last - 1e-3);
            last = z;
        }
        assert!(driven(STANDS) == driven(RIDE_SECONDS) && dark(0.0) == 1.0 && dark(RIDE_SECONDS) > 0.99 && dark(4.0) == 0.0);
        assert_eq!(cues(-1.0, RIDE_SECONDS).count(), CUES.len());
    }
}
