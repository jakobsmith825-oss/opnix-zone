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
    people::{Crowd, Dress, Figure, Ladder, PLAYERS, RUNG_METRES, Stance, person},
};
use oz_arcade::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// On the road; down the ladder; and through the tunnel. After that one is in the hideout.
const ROAD_SECONDS: f32 = 4.8;
const LADDER_SECONDS: f32 = 2.9;
const TUNNEL_SECONDS: f32 = 4.4;
const DEN_SECONDS: f32 = 10.0;
/// From here on it can be skipped.
pub const SKIP_AFTER_SECONDS: f32 = 0.8;
const FADE_SECONDS: f32 = 0.35;

/// In the hideout, from when one is there: the gate is up, the van stands, the gate is down again.
const GATE_SECONDS: f32 = 0.9;
const PARKED: f32 = 2.3;
const SHUT: (f32, f32) = (2.6, 3.5);
/// And when whoever it is begins to walk: out of the van, or off the ladder.
const OUT_OF_VAN: f32 = 2.9;
const OUT_OF_HATCH: f32 = 2.05;
/// How long the bags are put away.
const STOWS_SECONDS: f32 = 1.1;
const WALK: f32 = 2.2;
const HURRY: f32 = 2.5;
/// Nobody is at their pace at once, nor stands at once.
const SETS_OFF_SECONDS: f32 = 0.7;
/// Metres a second on a ladder, and how deep one is in the hatch when one is in the hideout.
const CLIMB: f32 = 0.8;
const DEPTH: f32 = 1.9;
/// So far before whoever is on it a ladder stands, and so high one holds on to that in the hatch.
const AHEAD: f32 = 0.42;
pub const LADDER_HIGH: f32 = 0.95;

/// Far from every city, and from the road.
const TUNNEL: Vec3 = Vec3::new(-1200.0, 0.0, 1400.0);
/// How long one piece of the tunnel is, and where in it one walks.
pub const PIECE_METRES: f32 = 12.0;
const PATH_X: f32 = 1.25;
pub const LADDER_X: f32 = PATH_X + AHEAD;
/// Where the ladder in the hatch is.
pub const LADDER_Z: f32 = HATCH.y - AHEAD;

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
fn length(path: &[Vec2]) -> f32 {
    path.windows(2).map(|p| p[0].distance(p[1])).sum()
}
/// So far along it: where that is, and which way one goes. Corners are cut, as people do.
fn along(path: &[Vec2], metres: f32) -> (Vec2, f32) {
    const CUTS_METRES: f32 = 0.55;
    let whole = length(path);
    let metres = metres.clamp(0.0, whole);
    let point = |metres: f32| {
        let mut left = metres;
        for pair in path.windows(2) {
            let long = pair[0].distance(pair[1]);
            if left < long {
                return pair[0].lerp(pair[1], left / long);
            }
            left -= long;
        }
        path.last().copied().unwrap_or_default()
    };
    let cut = CUTS_METRES.min(metres).min(whole - metres);
    let (from, to) = (point(metres - cut), point(metres + cut));
    // (At either end there is no way yet, or none any more: a little further in there is.)
    let way = point((metres + cut).max(0.05)) - point((metres - cut).min(whole - 0.05));
    // At the shelf they turn to it.
    let turns = ease(1.0 - (whole - metres) / 0.6);
    let heads = way.x.atan2(way.y);
    (from.midpoint(to), heads + ((PI - heads + PI).rem_euclid(TAU) - PI) * turns)
}
/// How far one is after so many seconds, who sets off slowly; and who also stops slowly after `whole` metres.
fn paced(seconds: f32, speed: f32, whole: f32) -> f32 {
    let gets = |s: f32| speed * if s < SETS_OFF_SECONDS { s.max(0.0).powi(2) / (2.0 * SETS_OFF_SECONDS) } else { s - SETS_OFF_SECONDS * 0.5 };
    let ends = whole / speed + SETS_OFF_SECONDS;
    if seconds < ends * 0.5 { gets(seconds) } else { whole - gets(ends - seconds) }
}
fn leaves(way: Way) -> f32 {
    if way == Way::Van { OUT_OF_VAN } else { OUT_OF_HATCH }
}
/// When one is at the shelf, after one came into the hideout.
fn stowing(way: Way) -> f32 {
    leaves(way) + length(path(way)) / WALK + SETS_OFF_SECONDS
}
/// How many metres one walked in the hideout.
fn inside(way: Way, t: f32) -> f32 {
    paced(t - arrives(way) - leaves(way), WALK, length(path(way)))
}
/// How many metres from the ladder one is in the tunnel.
fn tunnelled(t: f32) -> f32 {
    paced(t - LADDER_SECONDS, HURRY, f32::MAX)
}
/// How many steps were made, on the ground and on rungs: for their sound.
pub fn steps(way: Way, t: f32) -> f32 {
    const STEP_METRES: f32 = 1.05;
    let den = t - arrives(way);
    let rungs = |seconds: f32| seconds * CLIMB / RUNG_METRES;
    match way {
        Way::Van => if den > 0.0 { inside(way, t) / STEP_METRES } else { 0.0 },
        Way::Sewer if t < LADDER_SECONDS => rungs(t),
        Way::Sewer if den < 0.0 => rungs(LADDER_SECONDS) + tunnelled(t) / STEP_METRES,
        Way::Sewer => 1000.0 + rungs(den.min(DEPTH / CLIMB)) + inside(way, t) / STEP_METRES,
    }
}

fn ease(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// `home`: how it is there now, with the bags one brings along on the shelf already.
#[expect(clippy::too_many_arguments, reason = "a picture of all there is")]
pub fn draw(r: &Round, way: Way, t: f32, worn: Dress, home: &hideout::Home, easel: &mut Easel, crowd: &mut Crowd, sparks: &mut Sparks, now: f32, dt: f32) {
    if t > arrives(way) {
        den(r, way, t - arrives(way), worn, home, easel, crowd, sparks, now, dt);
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
    let gone = tunnelled(t);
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
    let high = (LADDER_SECONDS - t).max(0.0) * CLIMB;
    let at = Vec2::new(TUNNEL.x + PATH_X, TUNNEL.z + gone);
    let yaw = if climbs { FRAC_PI_2 } else { FRAC_PI_2 * (1.0 - ease((t - LADDER_SECONDS) / 0.8)) };
    person(easel, crowd, &worn, &Figure { who: PLAYERS, at, ground: high, yaw, stance: if climbs { Stance::Climbs } else { Stance::Stands }, bags: r.me.bags.len(), ladder: Ladder { ahead: AHEAD, ..default() }, ..default() }, now, dt);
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
fn den(r: &Round, way: Way, t: f32, worn: Dress, home: &hideout::Home, easel: &mut Easel, crowd: &mut Crowd, sparks: &mut Sparks, now: f32, dt: f32) {
    let on = |p: Vec3| DEN + p;
    let stows = stowing(way);
    // (What is still on one's back is not on the shelf.)
    let stowed = t > stows + STOWS_SECONDS * 0.6;
    let mut home = *home;
    if !stowed {
        r.me.bags.iter().for_each(|b| home.bags[*b as usize] = home.bags[*b as usize].saturating_sub(1));
    }
    let open = if way == Way::Van { ease(t / GATE_SECONDS) * (1.0 - ease((t - SHUT.0) / (SHUT.1 - SHUT.0))) } else { 0.0 };
    hideout::draw(easel, DEN, &hideout::arranged(&home), &home, open, now);

    if way == Way::Van {
        // In from the dark, and slower and slower.
        let left = (1.0 - t / PARKED).clamp(0.0, 1.0);
        let along = PARKS_Z - 15.0 * left * left;
        let van = on(Vec3::new(GATE.x, 0.0, along));
        crate::cars::put_van(easel, Transform::from_translation(van), along);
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
    let (at, mut yaw) = along(path(way), inside(way, t + arrives(way)));
    let high = if way == Way::Sewer { (t * CLIMB - DEPTH).min(0.0) } else { 0.0 };
    // (Up the last rungs they already go ahead, between the sides of the ladder, and out onto the floor.)
    let ladder = Ladder { ahead: at.y - LADDER_Z, lowest: f32::MIN, highest: 0.0, hands: LADDER_HIGH };
    let works = (stows..stows + STOWS_SECONDS).contains(&t);
    // (On the ladder they look at the ladder.)
    if way == Way::Sewer {
        let gone = inside(way, t + arrives(way));
        yaw = PI + ((yaw - PI + PI).rem_euclid(TAU) - PI) * ease(gone / 0.8);
    }
    // (And then they turn around, and look at what is theirs.)
    yaw += PI * ease((t - stows - STOWS_SECONDS) / 0.5);
    if way == Way::Sewer || t > begins {
        let stance = if works { Stance::Works } else if high < 0.0 { Stance::Climbs } else { Stance::Stands };
        person(easel, crowd, &worn, &Figure { who: PLAYERS, at: at + Vec2::new(DEN.x, DEN.z), ground: DEN.y + high, yaw, stance, bags: if stowed { 0 } else { r.me.bags.len() }, ladder, ..default() }, now, dt);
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
        let full = hideout::Home::default();
        for way in [Way::Van, Way::Sewer] {
            let (at, _) = along(path(way), inside(way, whole(way)));
            assert!(at.distance(SHELF) < 0.01, "{way:?}: {at}");
            assert!(arrives(way) + stowing(way) + STOWS_SECONDS < whole(way), "{way:?} is over before the bags are on the shelf");
            assert!(dark(way, 0.0) == 1.0 && dark(way, arrives(way)) > 0.99 && dark(way, 2.0) == 0.0 && dark(way, whole(way)) == 0.0);
            assert_eq!(cues(way, 0.0, whole(way)).count(), 6);
            // Nobody walks through the furniture, nor through the van.
            for i in 0..200 {
                let (at, _) = along(path(way), i as f32 * 0.1);
                assert!(hideout::arranged(&full).iter().all(|f| !f.blocks(at, 0.25)), "{way:?} at {at}");
                assert!((at - Vec2::new(GATE.x, PARKS_Z)).abs().cmpge(Vec2::new(1.3, 2.7)).any());
            }
        }
    }
}
