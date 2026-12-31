//! Movements that make themselves: a model's limbs are known by their names, so it can be made to
//! walk, fly or strike without a single key set by hand. What comes out are keys like any others.

use crate::model::{Clip, Cue, Ease, Key, Model};
use glam::Vec3;

/// What a limb is, as its name says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Carries: `leg`, and `fore` and `hind` of what has four.
    Leg,
    /// The lower half of one: `shin`, `foot`.
    Shin,
    /// Swings: `arm`.
    Arm,
    /// The lower half of one: `hand`, `elbow`.
    Hand,
    /// Nods: `head`, `neck`.
    Head,
    /// Opens: `jaw`.
    Jaw,
    /// Wags: `tail`.
    Tail,
    /// Beats: `wing`, `ear`, `fin`.
    Wing,
    /// Goes round: `wheel`, `gear`.
    Wheel,
    /// Goes round and stands up: `spinner`, `rotor`.
    Rotor,
}

/// What a limb is; nothing if its name does not say.
pub fn role(limb: &str) -> Option<Role> {
    /// The beginnings of names, and what they mean.
    const NAMES: &[(&str, Role)] = &[
        ("leg", Role::Leg), ("fore", Role::Leg), ("hind", Role::Leg), ("thigh", Role::Leg), ("shin", Role::Shin), ("foot", Role::Shin), ("knee", Role::Shin), ("arm", Role::Arm), ("hand", Role::Hand), ("elbow", Role::Hand),
        ("head", Role::Head), ("neck", Role::Head), ("jaw", Role::Jaw), ("tail", Role::Tail), ("wing", Role::Wing), ("ear", Role::Wing), ("fin", Role::Wing), ("wheel", Role::Wheel), ("gear", Role::Wheel), ("spinner", Role::Rotor), ("rotor", Role::Rotor),
    ];
    NAMES.iter().find(|(n, _)| limb.starts_with(n)).map(|n| n.1)
}

/// The movements that can be made: their names, how many seconds each takes, and whether it goes
/// on and on.
pub const MOVES: &[(&str, f32, bool)] = &[("idle", 2.4, true), ("walk", 0.9, true), ("run", 0.56, true), ("jump", 0.7, false), ("attack", 0.55, false), ("fly", 0.7, true), ("dance", 1.2, true), ("hurt", 0.4, false), ("fall", 1.0, false)];

/// Whether anything of a model has a name that says how it moves.
pub fn can_move(m: &Model) -> bool {
    m.limbs.iter().any(|l| role(&l.name).is_some())
}

/// A movement for the limbs a model has.
pub fn make(m: &Model, name: &str) -> Clip {
    let (seconds, again) = MOVES.iter().find(|k| k.0 == name).map_or((1.0, true), |k| (k.1, k.2));
    let mut keys = Vec::new();
    // (When, of 1; degrees; metres.)
    let mut set = |limb: &str, all: &[(f32, [f32; 3], [f32; 3])]| keys.extend(all.iter().map(|(t, turn, shift)| Key { at: t * seconds, limb: limb.into(), turn: Vec3::from(*turn), shift: Vec3::from(*shift), ease: Ease::Soft, picture: None }));
    const HERE: [f32; 3] = [0.0; 3];
    let tall = { let (lo, hi) = m.bounds(); (hi.y - lo.y).clamp(0.2, 6.0) };
    let fours = m.limbs.iter().any(|l| l.name.starts_with("fore"));
    let has = |r: Role| m.limbs.iter().any(|l| role(&l.name) == Some(r));
    // All of it.
    let bob = tall * 0.02;
    match name {
        "idle" => set("", &[(0.0, HERE, HERE), (0.5, HERE, [0.0, bob * if has(Role::Leg) { 0.35 } else { 1.0 }, 0.0])]),
        "walk" if has(Role::Leg) => set("", &[(0.0, HERE, HERE), (0.25, HERE, [0.0, bob, 0.0]), (0.5, HERE, HERE), (0.75, HERE, [0.0, bob, 0.0])]),
        "run" if has(Role::Leg) => set("", &[(0.0, [-8.0, 0.0, 0.0], HERE), (0.25, [-8.0, 0.0, 0.0], [0.0, bob * 2.6, 0.0]), (0.5, [-8.0, 0.0, 0.0], HERE), (0.75, [-8.0, 0.0, 0.0], [0.0, bob * 2.6, 0.0])]),
        "jump" => set("", &[(0.0, [-6.0, 0.0, 0.0], [0.0, -bob * 2.0, 0.0]), (0.2, [6.0, 0.0, 0.0], HERE), (1.0, HERE, HERE)]),
        "attack" => set("", &[(0.0, HERE, HERE), (0.25, [6.0, -14.0, 0.0], [0.0, 0.0, bob]), (0.45, [-10.0, 18.0, 0.0], [0.0, 0.0, -bob * 4.0]), (1.0, HERE, HERE)]),
        "fly" => set("", &[(0.0, HERE, [0.0, -bob * 1.5, 0.0]), (0.5, HERE, [0.0, bob * 1.5, 0.0])]),
        "dance" => set("", &[(0.0, [0.0, -14.0, -5.0], HERE), (0.25, HERE, [0.0, bob * 2.5, 0.0]), (0.5, [0.0, 14.0, 5.0], HERE), (0.75, HERE, [0.0, bob * 2.5, 0.0])]),
        "hurt" => set("", &[(0.0, HERE, HERE), (0.25, [14.0, 0.0, 5.0], [0.0, 0.0, bob * 3.0]), (1.0, HERE, HERE)]),
        "fall" => set("", &[(0.0, HERE, HERE), (0.55, [84.0, 0.0, 0.0], [0.0, bob * 2.0, tall * 0.3]), (0.68, [80.0, 0.0, 0.0], [0.0, bob * 4.0, tall * 0.3]), (0.8, [88.0, 0.0, 0.0], [0.0, bob * 2.0, tall * 0.3]), (1.0, [88.0, 0.0, 0.0], [0.0, bob * 2.0, tall * 0.3])]),
        _ => {}
    }
    for l in &m.limbs {
        let Some(role) = role(&l.name) else { continue };
        let left = l.name.ends_with("_left");
        let hind = l.name.starts_with("hind");
        // On four legs those across from each other go together.
        let first = left != (fours && hind);
        let side = if left { -1.0 } else { 1.0 };
        let swing = |by: f32| -> [(f32, [f32; 3], [f32; 3]); 2] { let a = if first { by } else { -by }; [(0.0, [a, 0.0, 0.0], HERE), (0.5, [-a, 0.0, 0.0], HERE)] };
        let round = |turns: f32, axis: usize| -> Vec<(f32, [f32; 3], [f32; 3])> { (0..=8).map(|k| { let mut t = HERE; t[axis] = -360.0 * turns * k as f32 / 8.0; (k as f32 / 8.0 * 0.999, t, HERE) }).collect() };
        let whole = set_of(name, role);
        match (role, whole) {
            (Role::Leg, Step::Walk) => set(&l.name, &swing(28.0)),
            (Role::Leg, Step::Run) => set(&l.name, &swing(50.0)),
            // The lower leg folds while it comes forward.
            (Role::Shin, Step::Walk) => set(&l.name, &if first { [(0.0, HERE, HERE), (0.75, [-34.0, 0.0, 0.0], HERE)] } else { [(0.25, [-34.0, 0.0, 0.0], HERE), (0.5, HERE, HERE)] }),
            (Role::Shin, Step::Run) => set(&l.name, &if first { [(0.0, [-10.0, 0.0, 0.0], HERE), (0.75, [-80.0, 0.0, 0.0], HERE)] } else { [(0.25, [-80.0, 0.0, 0.0], HERE), (0.5, [-10.0, 0.0, 0.0], HERE)] }),
            (Role::Arm, Step::Walk) => set(&l.name, &swing(-22.0)),
            (Role::Arm, Step::Run) => set(&l.name, &swing(-46.0)),
            (Role::Hand, Step::Walk) => set(&l.name, &[(0.0, [14.0, 0.0, 0.0], HERE)]),
            (Role::Hand, Step::Run) => set(&l.name, &[(0.0, [64.0, 0.0, 0.0], HERE)]),
            (Role::Arm, Step::Rest) => set(&l.name, &[(0.0, HERE, HERE), (0.5, [2.0, 0.0, 4.0 * side], HERE)]),
            (Role::Head, Step::Rest) => set(&l.name, &[(0.0, HERE, HERE), (0.3, [2.0, 7.0, 0.0], HERE), (0.75, [-2.0, -6.0, 0.0], HERE)]),
            (Role::Head, Step::Walk | Step::Run) => set(&l.name, &[(0.0, [3.0, 0.0, 0.0], HERE), (0.25, [-1.0, 0.0, 0.0], HERE), (0.5, [3.0, 0.0, 0.0], HERE), (0.75, [-1.0, 0.0, 0.0], HERE)]),
            (Role::Jaw, Step::Rest) => set(&l.name, &[(0.0, HERE, HERE), (0.5, [-5.0, 0.0, 0.0], HERE)]),
            (Role::Jaw, Step::Strike) => set(&l.name, &[(0.0, HERE, HERE), (0.3, [-34.0, 0.0, 0.0], HERE), (0.5, HERE, HERE)]),
            (Role::Tail, Step::Rest) => set(&l.name, &[(0.0, [0.0, -9.0, 0.0], HERE), (0.5, [0.0, 9.0, 0.0], HERE)]),
            (Role::Tail, _) => set(&l.name, &[(0.0, [4.0, -18.0, 0.0], HERE), (0.5, [-4.0, 18.0, 0.0], HERE)]),
            (Role::Wing, Step::Fly) => set(&l.name, &[(0.0, [0.0, 0.0, 42.0 * side], HERE), (0.42, [0.0, 0.0, -34.0 * side], HERE)]),
            (Role::Wing, Step::Rest) => set(&l.name, &[(0.0, HERE, HERE), (0.5, [0.0, 0.0, 6.0 * side], HERE)]),
            (Role::Wing, _) => set(&l.name, &[(0.0, HERE, HERE), (0.5, [0.0, 0.0, 14.0 * side], HERE)]),
            (Role::Wheel, Step::Walk) => set(&l.name, &round(1.0, 0)),
            (Role::Wheel, Step::Run) => set(&l.name, &round(2.0, 0)),
            (Role::Rotor, Step::Rest | Step::Walk | Step::Run | Step::Fly) => set(&l.name, &round(if name == "idle" { 4.0 } else { 3.0 }, 1)),
            (Role::Leg, Step::Air) => set(&l.name, &[(0.0, [if first { 34.0 } else { -4.0 }, 0.0, 0.0], HERE), (0.3, [if first { 44.0 } else { -26.0 }, 0.0, 0.0], HERE), (1.0, [8.0, 0.0, 0.0], HERE)]),
            (Role::Shin, Step::Air) => set(&l.name, &[(0.0, [-50.0, 0.0, 0.0], HERE), (1.0, [-12.0, 0.0, 0.0], HERE)]),
            (Role::Arm, Step::Air) => set(&l.name, &[(0.0, [-30.0, 0.0, 10.0 * side], HERE), (0.3, [120.0, 0.0, 24.0 * side], HERE), (1.0, [30.0, 0.0, 20.0 * side], HERE)]),
            (Role::Leg, Step::Fly) => set(&l.name, &[(0.0, [-24.0, 0.0, 0.0], HERE), (0.5, [-16.0, 0.0, 0.0], HERE)]),
            (Role::Arm, Step::Fly) => set(&l.name, &[(0.0, [-20.0, 0.0, 22.0 * side], HERE), (0.5, [-12.0, 0.0, 30.0 * side], HERE)]),
            // The right one strikes; the left one keeps the balance.
            (Role::Arm, Step::Strike) if !left => set(&l.name, &[(0.0, HERE, HERE), (0.28, [168.0, 0.0, 12.0], HERE), (0.46, [38.0, 0.0, -8.0], HERE), (0.62, [26.0, 0.0, -10.0], HERE), (1.0, HERE, HERE)]),
            (Role::Arm, Step::Strike) => set(&l.name, &[(0.0, HERE, HERE), (0.3, [30.0, 0.0, -14.0], HERE), (0.46, [-34.0, 0.0, -20.0], HERE), (1.0, HERE, HERE)]),
            (Role::Leg, Step::Strike) => set(&l.name, &[(0.0, HERE, HERE), (0.45, [if first { 24.0 } else { -22.0 }, 0.0, 0.0], HERE), (1.0, HERE, HERE)]),
            (Role::Arm, Step::Dance) => set(&l.name, &[(0.0, [150.0, 0.0, 30.0 * side], HERE), (0.25, [110.0, 0.0, 60.0 * side], HERE), (0.5, [150.0, 0.0, 10.0 * side], HERE), (0.75, [110.0, 0.0, 60.0 * side], HERE)]),
            (Role::Leg, Step::Dance) => set(&l.name, &swing(16.0)),
            (Role::Head, Step::Dance) => set(&l.name, &[(0.0, [0.0, 0.0, 12.0], HERE), (0.5, [0.0, 0.0, -12.0], HERE)]),
            (Role::Arm, Step::Hurt) => set(&l.name, &[(0.0, HERE, HERE), (0.25, [40.0, 0.0, 50.0 * side], HERE), (1.0, HERE, HERE)]),
            (Role::Head, Step::Hurt) => set(&l.name, &[(0.0, HERE, HERE), (0.25, [26.0, 0.0, 0.0], HERE), (1.0, HERE, HERE)]),
            _ => {}
        }
    }
    // What goes round does so evenly.
    keys.iter_mut().filter(|k| matches!(role(&k.limb), Some(Role::Wheel | Role::Rotor))).for_each(|k| k.ease = Ease::Even);
    let cue = |at: f32, name: &str| Cue { at: at * seconds, name: name.into() };
    // Feet come down, and blows land.
    let cues = match name {
        "walk" | "run" if has(Role::Leg) => vec![cue(0.0, "step"), cue(0.5, "step")],
        "attack" => vec![cue(0.46, "hit")],
        "fly" if has(Role::Wing) => vec![cue(0.1, "flap")],
        _ => Vec::new(),
    };
    Clip { name: name.into(), seconds, again, keys, cues }
}

/// Which way of moving a limb takes part in.
#[derive(Clone, Copy, PartialEq)]
enum Step {
    Rest,
    Walk,
    Run,
    Air,
    Strike,
    Fly,
    Dance,
    Hurt,
}
fn set_of(name: &str, role: Role) -> Step {
    match (name, role) {
        // (What has wings and stands uses them to jump.)
        ("jump", Role::Wing) | ("fly", _) => Step::Fly,
        ("walk", _) => Step::Walk,
        ("run", _) => Step::Run,
        ("jump", _) => Step::Air,
        ("attack", _) => Step::Strike,
        ("dance", _) => Step::Dance,
        ("hurt" | "fall", _) => Step::Hurt,
        _ => Step::Rest,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walker() -> Model {
        Model::default().limb("leg_left", "", [-0.2, 0.5, 0.0]).limb("leg_right", "", [0.2, 0.5, 0.0]).limb("arm_right", "", [0.4, 1.0, 0.0]).limb("hat", "", [0.0; 3])
    }

    #[test]
    fn legs_go_against_each_other_and_unknown_limbs_stay() {
        let c = make(&walker(), "walk");
        let foot = |limb: &str, t: f32| (c.pose(limb, t).0 * Vec3::NEG_Y).z;
        assert!(foot("leg_left", 0.0) < -0.3 && foot("leg_right", 0.0) > 0.3, "one in front (-z), one behind");
        assert!(foot("leg_left", 0.45) > 0.3);
        assert!(!c.keys.iter().any(|k| k.limb == "hat"));
        assert!(can_move(&walker()) && !can_move(&Model::default().limb("hat", "", [0.0; 3])));
    }

    #[test]
    fn every_movement_moves_a_walker_and_keys_are_in_time() {
        for (name, seconds, _) in MOVES {
            let c = make(&walker(), name);
            assert!(c.keys.iter().any(|k| k.turn != Vec3::ZERO || k.shift != Vec3::ZERO), "{name}");
            assert!(c.keys.iter().all(|k| k.at >= 0.0 && k.at <= *seconds), "{name}");
        }
    }

    #[test]
    fn a_wheel_goes_all_the_way_round_and_never_back() {
        let c = make(&Model::default().limb("wheel_left", "", [0.0; 3]), "walk");
        let mut last = c.pose("wheel_left", 0.0).0;
        for i in 1..40 {
            let now = c.pose("wheel_left", c.seconds * i as f32 / 41.0).0;
            let by = (last.inverse() * now).to_scaled_axis().x;
            assert!((-1.0..=1e-3).contains(&by), "{i}: {by}");
            last = now;
        }
    }
}
