//! The way home, for whoever got out: by van along the same road as between two districts, only that
//! this one holds; or down the sewer. Both end in the [`crate::hideout`].
//!
//! Everybody has a clock of their own for it ([`crate::walker::Walker::home`]): the city goes on meanwhile.

use crate::{
    art::up,
    hideout::{self, DEN, GATE, HATCH, PARKS_Z, SHELF},
    place::Way,
    ride,
    round::Round,
    people::{Crowd, Dress, Figure, PLAYERS, Stance, person},
};
use oz_arcade::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

/// On the road; down the ladder; and through the tunnel. After that one is in the hideout.
const ROAD_SECONDS: f32 = 4.8;
const LADDER_SECONDS: f32 = 2.3;
const TUNNEL_SECONDS: f32 = 4.2;
const DEN_SECONDS: f32 = 8.2;
/// From here on it can be skipped.
pub const SKIP_AFTER_SECONDS: f32 = 0.8;
const FADE_SECONDS: f32 = 0.35;

/// In the hideout, from when one is there: the gate is up, the van stands, the gate is down again.
const GATE_SECONDS: f32 = 0.9;
const PARKED: f32 = 2.3;
const SHUT: (f32, f32) = (2.6, 3.5);
/// And when whoever it is begins to walk: out of the van, or off the ladder.
const OUT_OF_VAN: f32 = 2.9;
const OUT_OF_HATCH: f32 = 1.5;
/// How long the bags are put away.
const STOWS_SECONDS: f32 = 1.1;
const WALK: f32 = 2.7;
const HURRY: f32 = 3.4;

/// Far from every city, and from the road.
const TUNNEL: Vec3 = Vec3::new(-1200.0, 0.0, 1400.0);
/// How long one piece of the tunnel is, and where in it one walks.
pub const PIECE_METRES: f32 = 12.0;
const PATH_X: f32 = 1.25;

/// What happens for the ears.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Go,
    Gate,
    Door,
    Hatch,
    Drip,
    Stows,
}

/// Seconds until one is in the hideout.
pub fn arrives(way: Way) -> f32 {
    if way == Way::Van { ROAD_SECONDS } else { LADDER_SECONDS + TUNNEL_SECONDS }
}
/// Seconds for all of it.
pub fn whole(way: Way) -> f32 {
    arrives(way) + DEN_SECONDS
}

/// What is heard between two frames.
pub fn cues(way: Way, before: f32, now: f32) -> impl Iterator<Item = Cue> {
    let den = arrives(way);
    let stows = den + stowing(way);
    let all = match way {
        Way::Van => [(0.05, Cue::Go), (den + 0.1, Cue::Gate), (den + SHUT.0, Cue::Gate), (den + OUT_OF_VAN - 0.2, Cue::Door), (stows, Cue::Stows), (stows + 0.5, Cue::Stows)],
        Way::Sewer => [(0.1, Cue::Hatch), (LADDER_SECONDS + 0.6, Cue::Drip), (LADDER_SECONDS + 2.7, Cue::Drip), (den + 0.1, Cue::Hatch), (stows, Cue::Stows), (stows + 0.5, Cue::Stows)],
    };
    all.into_iter().filter(move |(at, _)| before < *at && *at <= now).map(|(_, cue)| cue)
}

/// How fast the van's engine turns, 0..1.
pub fn engine(way: Way, t: f32) -> f32 {
    let t = t - arrives(way);
    if way == Way::Sewer { 0.0 } else if t < 0.0 { 1.0 } else { (0.45 * (1.0 - (t - PARKED) / 0.5)).clamp(0.0, 0.45) }
}

/// How black it is: at the beginning, and wherever the picture changes.
pub fn dark(way: Way, t: f32) -> f32 {
    let cut = |at: f32| 1.0 - (t - at).abs() / FADE_SECONDS;
    (1.0 - t / 0.4).max(cut(arrives(way))).clamp(0.0, 1.0)
}

/// Whether the evening sky is over it, or a roof.
pub fn is_outdoors(way: Way, t: f32) -> bool {
    way == Way::Van && t < ROAD_SECONDS
}

/// The few words there are on the way: none on the road, nor on the ladder.
pub fn words(way: Way, t: f32) -> &'static str {
    match way {
        _ if t > arrives(way) + 1.0 => "HOME SWEET HOME",
        Way::Sewer if t > LADDER_SECONDS && t < arrives(way) => "UNDER THE CITY. DON'T ASK ABOUT THE SMELL",
        _ => "",
    }
}

/// Where one walks in the hideout, from corner to corner, to the shelf.
fn path(way: Way) -> &'static [Vec2] {
    const BY_VAN: [Vec2; 4] = [Vec2::new(GATE.x + 1.6, PARKS_Z + 1.4), Vec2::new(-2.3, -3.5), Vec2::new(1.5, -4.3), SHELF];
    const BY_SEWER: [Vec2; 4] = [HATCH, Vec2::new(1.5, 0.6), Vec2::new(1.9, -3.6), SHELF];
    if way == Way::Van { &BY_VAN } else { &BY_SEWER }
}
/// So far along it: where that is, and which way one goes.
fn along(path: &[Vec2], metres: f32) -> (Vec2, f32) {
    let mut left = metres.max(0.0);
    for pair in path.windows(2) {
        let way = pair[1] - pair[0];
        if left < way.length() {
            return (pair[0] + way.normalize_or_zero() * left, way.x.atan2(way.y));
        }
        left -= way.length();
    }
    (*path.last().unwrap_or(&Vec2::ZERO), PI)
}
fn leaves(way: Way) -> f32 {
    if way == Way::Van { OUT_OF_VAN } else { OUT_OF_HATCH }
}
/// When one is at the shelf, after one came into the hideout.
fn stowing(way: Way) -> f32 {
    leaves(way) + path(way).windows(2).map(|p| p[0].distance(p[1])).sum::<f32>() / WALK
}
/// How many metres were walked, or climbed: for steps, and their sound.
pub fn walked(way: Way, t: f32) -> f32 {
    let den = t - arrives(way);
    if den > 0.0 {
        (den.min(stowing(way)) - leaves(way)).max(0.0) * WALK
    } else if way == Way::Van {
        0.0
    } else if t < LADDER_SECONDS {
        t * 2.0
    } else {
        LADDER_SECONDS * 2.0 + (t - LADDER_SECONDS) * HURRY
    }
}

fn ease(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// `stash`: how many bags of each rarity are at home now, those one brings along included.
#[expect(clippy::too_many_arguments, reason = "a picture of all there is")]
pub fn draw(r: &Round, way: Way, t: f32, worn: Dress, stash: [u32; 5], easel: &mut Easel, crowd: &mut Crowd, sparks: &mut Sparks, now: f32, dt: f32) {
    if t > arrives(way) {
        den(r, way, t - arrives(way), worn, stash, easel, crowd, sparks, now, dt);
    } else if way == Way::Van {
        // The same getaway as ever. Then the camera stays where it is, and the van does not.
        const STAYS: f32 = 2.7;
        let z = ride::METRES_PER_SECOND * t;
        ride::getaway(easel, sparks, t, z, 0.0, now, dt);
        easel.put("skyline", Transform::from_translation(ride::STAGE - Vec3::Z * 60.0).with_rotation(Quat::from_rotation_y(PI)), Paint::Own);
        let k = ease((t - STAYS) / 1.2);
        let stood = ride::METRES_PER_SECOND * t.min(STAYS) + 7.5 + 6.0 * k;
        let eye = Vec3::new(-7.0 + 4.0 * k, 2.6 + 0.8 * k, stood);
        easel.eye = Transform::from_translation(ride::STAGE + eye).looking_at(ride::STAGE + Vec3::new(1.4, 1.1, z), Vec3::Y);
    } else {
        tunnel(r, t, worn, easel, crowd, sparks, now, dt);
    }
}

#[expect(clippy::too_many_arguments, reason = "as the one it is a part of")]
fn tunnel(r: &Round, t: f32, worn: Dress, easel: &mut Easel, crowd: &mut Crowd, sparks: &mut Sparks, now: f32, dt: f32) {
    let on = |p: Vec3| TUNNEL + p;
    let gone = (t - LADDER_SECONDS).max(0.0) * HURRY;
    for i in -2..5 {
        let z = i as f32 * PIECE_METRES;
        easel.put("sewer", Transform::from_translation(on(Vec3::Z * z)), Paint::Own);
        // (Every third one is out.)
        if i % 3 != 1 {
            easel.lamp(on(Vec3::new(1.7, 2.1, z)), Vec3::new(1.0, 0.62, 0.28), 300.0, 9.0);
        }
    }
    easel.put("sewer_way", Transform::from_translation(on(Vec3::ZERO)), Paint::Own);
    easel.lamp(on(Vec3::new(PATH_X, 2.9, 0.0)), Vec3::new(0.55, 0.70, 1.0), 380.0, 6.5);
    // Down the ladder, back to the room; then off along the water.
    let climbs = t < LADDER_SECONDS;
    let high = if climbs { 3.1 * (1.0 - ease(t / LADDER_SECONDS)) } else { 0.0 };
    let at = Vec2::new(TUNNEL.x + PATH_X, TUNNEL.z + gone);
    let yaw = if climbs { FRAC_PI_2 } else { FRAC_PI_2 * (1.0 - ease((t - LADDER_SECONDS) / 0.35)) };
    person(easel, crowd, &worn, &Figure { who: PLAYERS, at, ground: high, yaw, stance: if climbs { Stance::Climbs } else { Stance::Stands }, bags: r.me.bags.len(), ..default() }, now, dt);
    if !climbs {
        easel.lamp(up(at + Vec2::Y * 1.6, 1.5), Vec3::new(1.0, 0.94, 0.82), 420.0, 9.0);
    }
    // Drops from above, and somebody small who lives here.
    if sparks.rng.chance(dt * 9.0) {
        let from = on(Vec3::new(sparks.rng.range(-1.9, 1.9), 3.0, gone + sparks.rng.range(-5.0, 8.0)));
        sparks.add(oz_arcade::sparks::Spark { at: from, vel: Vec3::NEG_Y, color: Vec3::new(0.30, 0.42, 0.45), size: 0.018, life: 0.7, fall: 9.0, tail: 0.03, ..default() });
    }
    let rat = on(Vec3::new(2.05, 0.06, 24.0 - t * 2.2));
    easel.put("ball", Transform::from_translation(rat).with_scale(Vec3::new(0.055, 0.05, 0.12)), Paint::Tint(Vec3::splat(0.03)));
    // First from across the water, then before them, until they are past.
    let k = ease((t - LADDER_SECONDS + 0.5) / 1.3);
    let eye = Vec3::new(-1.5, 1.2, 3.1).lerp(Vec3::new(-0.7, 1.35, (gone + 4.6).min(11.5)), k);
    let to = Vec3::new(PATH_X, 1.3 + high * 0.45, 0.2).lerp(Vec3::new(PATH_X, 1.2, gone), k);
    easel.eye = Transform::from_translation(on(eye)).looking_at(on(to), Vec3::Y);
}

#[expect(clippy::too_many_arguments, reason = "as the one it is a part of")]
fn den(r: &Round, way: Way, t: f32, worn: Dress, mut stash: [u32; 5], easel: &mut Easel, crowd: &mut Crowd, sparks: &mut Sparks, now: f32, dt: f32) {
    let on = |p: Vec3| DEN + p;
    let stows = stowing(way);
    // (What is still on one's back is not on the shelf.)
    let stowed = t > stows + STOWS_SECONDS * 0.6;
    if !stowed {
        r.me.bags.iter().for_each(|b| stash[*b as usize] = stash[*b as usize].saturating_sub(1));
    }
    let open = if way == Way::Van { ease(t / GATE_SECONDS) * (1.0 - ease((t - SHUT.0) / (SHUT.1 - SHUT.0))) } else { 0.0 };
    hideout::draw(easel, DEN, hideout::arranged(), stash, open, now);

    if way == Way::Van {
        // In from the dark, and slower and slower.
        let left = (1.0 - t / PARKED).clamp(0.0, 1.0);
        let van = on(Vec3::new(GATE.x, 0.0, PARKS_Z - 15.0 * left * left));
        easel.put("van", Transform::from_translation(van), Paint::Own);
        let lights = (1.0 - (t - PARKED - 0.3) * 3.0).clamp(0.0, 1.0);
        if lights > 0.0 {
            easel.lamp(van + Vec3::new(0.0, 0.9, 3.9), Vec3::new(1.0, 0.93, 0.78), 700.0 * lights, 10.0);
        }
        if t < PARKED && sparks.rng.chance(dt * 18.0) {
            sparks.puff(van + Vec3::new(0.7, 0.25, -2.7), Vec3::splat(0.07), 1, 0.4);
        }
    }

    // Whoever it is, on the way to the shelf.
    let begins = leaves(way);
    let (at, mut yaw) = along(path(way), walked(way, t + arrives(way)));
    let high = if way == Way::Sewer { -2.3 * (1.0 - ease((t - 0.2) / (OUT_OF_HATCH - 0.3))) } else { 0.0 };
    let works = (stows..stows + STOWS_SECONDS).contains(&t);
    // (And then they turn around, and look at what is theirs.)
    yaw += PI * ease((t - stows - STOWS_SECONDS) / 0.5);
    if way == Way::Sewer || t > begins {
        let stance = if works { Stance::Works } else if high < -0.05 { Stance::Climbs } else { Stance::Stands };
        person(easel, crowd, &worn, &Figure { who: PLAYERS, at: at + Vec2::new(DEN.x, DEN.z), ground: DEN.y + high, yaw, stance, bags: if stowed { 0 } else { r.me.bags.len() }, ..default() }, now, dt);
    }
    if stowed && t - dt <= stows + STOWS_SECONDS * 0.6 {
        sparks.puff(on(up(SHELF + Vec2::NEG_Y * 0.9, 1.2)), Vec3::new(0.10, 0.09, 0.07), 5, 0.3);
    }

    // First at how they come in, then over all of it, and always a little on the move.
    let (eye, to) = if way == Way::Van { (Vec3::new(-0.6, 1.5, 4.9), Vec3::new(GATE.x, 1.3, -4.5)) } else { (Vec3::new(-3.0, 2.0, 5.9), up(HATCH, 0.7)) };
    let k = ease((t - begins) / 2.8);
    let drift = Vec3::new((now * 0.21).sin() * 0.35, (now * 0.17).sin() * 0.08, 0.0);
    let (eye, to) = (eye.lerp(hideout::EYE, k) + drift * k, to.lerp(hideout::LOOKS_AT, k));
    easel.eye = Transform::from_translation(on(eye)).looking_at(on(to), Vec3::Y);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ways_end_at_the_shelf() {
        for way in [Way::Van, Way::Sewer] {
            let (at, _) = along(path(way), walked(way, whole(way)));
            assert!(at.distance(SHELF) < 0.01, "{way:?}: {at}");
            assert!(arrives(way) + stowing(way) + STOWS_SECONDS < whole(way), "{way:?} is over before the bags are on the shelf");
            assert!(dark(way, 0.0) == 1.0 && dark(way, arrives(way)) > 0.99 && dark(way, 2.0) == 0.0 && dark(way, whole(way)) == 0.0);
            assert_eq!(cues(way, 0.0, whole(way)).count(), 6);
            // Nobody walks through the furniture, nor through the van.
            for i in 0..200 {
                let (at, _) = along(path(way), i as f32 * 0.1);
                assert!(hideout::FURNISHED.iter().all(|f| !f.blocks(at, 0.25)), "{way:?} at {at}");
                assert!((at - Vec2::new(GATE.x, PARKS_Z)).abs().cmpge(Vec2::new(1.3, 2.7)).any());
            }
        }
    }
}
