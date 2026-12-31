//! One's own two hands, and what is in them: how it is held, brought up to the eye, fired, reloaded,
//! swung and put away.

use super::{Play, easel::{Easel, key}, props, riders::{self, Shown}, sky::Eye};
use crate::{
    data::{blades::{BladeKind, Path}},
    sim::{Game, arms::SWAP, bag::Item, body::{Do, Hand}},
};
use bevy::prelude::*;
use oz_core::{arsenal::{GunClass, muzzle_distance, sight_line}, model::{BlockModel, Paint as P}, noise::smooth, spring::Spring, swing::{Pose, Way, pose}};

/// The gun is drawn smaller than life so that it frames the view instead of filling it.
const GUN_SIZE: f32 = 0.62;
/// A charm is a little larger in the hand than it would be, or nobody would see what it is.
const CHARM_IN_HAND: f32 = 1.5;
/// Where it rests, and where a tube does: up on the shoulder.
const GUN_AT: Vec3 = Vec3::new(0.205, -0.19, -0.48);
const TUBE_AT: Vec3 = Vec3::new(0.27, -0.1, -0.24);
/// How far ahead of the eye the rear sight is.
const RELIEF: f32 = 0.21;
/// A blade's poses are written for arms of their own length; here they are drawn this much smaller.
const ARMS_SIZE: f32 = 0.66;
const BLADE_SIZE: f32 = 0.86;
/// How quickly a blade follows the hand's next pose: in rest, in a run, on guard, and in a blow.
const FOLLOWS: (f32, f32, f32, f32) = (16.0, 11.0, 26.0, 90.0);
/// How many places of its way an edge shows for each picture.
const EDGE_STEPS: i32 = 8;

/// How much of a turn of the head the hands lag behind by, and at most.
const SWAYS: f32 = 0.6;
const SWAY_MOST: f32 = 0.06;

/// What the hands do by themselves.
#[derive(Resource, Default)]
pub struct Feel {
    pub recoil: f32,
    /// How far the gun is drawn in from a wall.
    tuck: f32,
    side: f32,
    bob: f32,
    stride: f32,
    /// What lags behind the head, sideways and up; what a landing, a sidestep and a jump do.
    sway: [Spring; 2],
    pull: Vec2,
    was: Vec2,
    land: Spring,
    tilt: Spring,
    float: Spring,
    /// Where the blade is, how hard it was stopped, and which way it goes across the picture.
    hand: Option<Pose>,
    jar: f32,
    slash: Vec2,
    struck: f32,
    /// How hard one sets off or stops, that the hands are late for.
    went: f32,
    heave: f32,
    /// How far the head goes with a blow: turned, and nodded.
    pub carry: Vec2,
    fell: f32,
    since_shot: f32,
    shots: u32,
    /// Where the muzzle is in the world, for flashes and tracers.
    pub muzzle: Vec3,
    flash: f32,
    lower: f32,
    pub sway_level: f32,
    /// Which way they look who sit in something, as it is drawn: to the left, and up.
    pub looks: Vec2,
}

/// The gun that is in one's hands.
fn in_hand(game: &Game) -> Option<&crate::data::guns::Gun> {
    let Hand::Gun(n) = game.hero.life.hand else { return None };
    game.hero.built[usize::from(n)].as_ref()
}

/// Whoever plays, if they sit in something: held just as everybody else sees them.
pub fn aboard(game: &Game, rolling: &super::glide::Rolling, f: &Feel) -> Option<Shown> {
    let (h, (_, seat)) = (&game.hero, game.hero.seat?);
    if h.down.is_some() { return None }
    let gun = in_hand(game).filter(|_| seat != 0).map(|g| {
        let whole = g.stats.reload / game.reload_haste().max(0.1);
        (riders::held(g).0, riders::Works { kick: Vec2::new(0.036, 0.040) * f.recoil, load: h.arms.reload.map(|t| (t / whole.max(0.1)).clamp(0.0, 1.0)) })
    });
    Some(riders::shown(rolling, game.my_car()?, game.me, seat, f.looks, gun))
}

/// One's own body in a car, without the head one looks out of, and what it holds.
fn rides(game: &Game, outside: bool, eye: &Eye, f: &mut Feel, s: &Shown, easel: &mut Easel, meshes: &mut Assets<Mesh>) {
    let h = &game.hero;
    let gun = s.gun.and_then(|t| in_hand(game).map(|g| (t, g)));
    if let Some((t, gun)) = gun { f.muzzle = t.transform_point(Vec3::new(0.0, 0.03, -muzzle_distance(&gun.def, &gun.parts) - 0.05)) }
    // Seen from outside it is drawn with everybody else.
    if outside { return }
    if let Some((_, gun)) = gun && gun.has_tube() && h.arms.aim > super::hud::THROUGH_TUBE { f.muzzle = eye.at + eye.dir() * 1.5 - Vec3::Y * 0.12; return }
    static MINE: std::sync::Mutex<Option<(u8, u8, crate::data::bodies::Body)>> = std::sync::Mutex::new(None);
    let paint = h.life.paint;
    let Ok(mut mine) = MINE.lock() else { return };
    if mine.as_ref().is_none_or(|m| (m.0, m.1) != (paint, game.me)) { *mine = Some((paint, game.me, super::ride::seated(&crate::data::bodies::person(paint, riders::looks_of(game.me))))) }
    let Some((.., body)) = &*mine else { return };
    riders::body(easel, meshes, body, key("oneself in a car"), key(("oneself in a car", paint, game.me)), s, &s.rides.stance, false);
    let Some((t, gun)) = gun else { return };
    let (load, haste) = (h.arms.reload, game.reload_haste().max(0.1));
    let k = load.map(|t| (t / (gun.stats.reload / haste).max(0.1)).clamp(0.0, 1.0));
    let cycle = (-f.since_shot * 16.0).exp() * f32::from(u8::from(f.since_shot < 0.5));
    riders::own_gun(easel, meshes, gun, t, riders::loads(k).1, slides(cycle, k));
    flashes(gun, h.arms.shots, eye, f, easel, meshes);
}

/// How far back the slide of a gun is: from a shot, and at the end of a reload.
fn slides(cycle: f32, load: Option<f32>) -> f32 {
    cycle.max(load.map_or(0.0, |k| ((k - 0.80) * 9.0).clamp(0.0, 1.0) * ((0.95 - k) * 9.0).clamp(0.0, 1.0) * 2.0)).min(1.0)
}

/// The fire before the muzzle.
fn flashes(gun: &crate::data::guns::Gun, shots: u32, eye: &Eye, f: &Feel, easel: &mut Easel, meshes: &mut Assets<Mesh>) {
    if f.flash <= 0.0 { return }
    let p = if gun.element == crate::data::stuff::Element::None { P::Spark } else { gun.element.paint() };
    let s = (0.06 + 0.12 * f.flash) * if shots.is_multiple_of(2) { 1.0 } else { 1.3 } * (f32::from(gun.stats.muzzle_flash) / 100.0).clamp(0.25, 1.0);
    easel.light(meshes, key("flash"), key(("shard", p)), Transform { translation: f.muzzle, rotation: eye.turn * Quat::from_rotation_z(shots as f32 * 2.4), scale: Vec3::new(s, s, s * 2.8) }, move || BlockModel::new().shard(p, [0.0; 3], [1.0; 3]));
}

fn palm(side: f32) -> BlockModel {
    let mut hand = BlockModel::new().cube(P::Dark, [side * 0.034, -0.005, 0.02], [0.03, 0.095, 0.085]).cube(P::Bone, [side * 0.051, 0.0, 0.025], [0.008, 0.06, 0.055]);
    for i in 0..4 {
        let y = 0.032 - i as f32 * 0.024;
        hand = hand.cube(P::Bone, [side * 0.026, y, -0.032], [0.03, 0.02, 0.03]).cube(P::Dark, [-side * 0.006, y, -0.044], [0.05, 0.019, 0.019]).cube(P::Bone, [-side * 0.031, y, -0.026], [0.018, 0.018, 0.032]);
    }
    hand.segment(P::Bone, [side * 0.026, 0.045, 0.03], [-side * 0.008, 0.052, -0.012], 0.022)
}
/// A forearm from the wrist back along +Z, in one's own colours.
fn sleeve(cloth: P) -> BlockModel {
    BlockModel::new().cube(P::Iron, [0.0, 0.0, 0.05], [0.06, 0.06, 0.1]).cube(P::Bone, [0.0, 0.0, 0.14], [0.085, 0.085, 0.1]).cube(cloth, [0.0, 0.0, 0.38], [0.11, 0.11, 0.42]).cube(cloth, [0.0, 0.0, 0.2], [0.125, 0.125, 0.05]).cube(P::Walnut, [0.0, 0.0, 0.1], [0.09, 0.09, 0.02])
}

fn rest(kind: BladeKind) -> Pose {
    match kind {
        BladeKind::Rebar => pose(0.36, -0.36, -0.42, 7.0, 11.0, 0.0),
        BladeKind::Sledge | BladeKind::FireAxe => pose(0.52, -0.52, -0.80, 20.0, 58.0, -14.0),
        BladeKind::Bat | BladeKind::Pipe | BladeKind::Crowbar => pose(0.48, -0.44, -0.76, 18.0, 58.0, -14.0),
        BladeKind::Knife => pose(0.34, -0.32, -0.58, 14.0, 34.0, -14.0),
        _ => pose(0.50, -0.46, -0.76, 16.0, 56.0, -12.0),
    }
}

/// Drawn back, where it lands and where it ends, for this blade.
fn blow(path: Path, kind: BladeKind) -> [Pose; 3] {
    let way = match path { Path::Right => Way::Right, Path::Left => Way::Left, Path::Over => Way::Over, Path::Slam => Way::Slam, Path::Up => Way::Up, Path::Thrust => Way::Thrust, Path::Spin => Way::Spin };
    let long = matches!(kind, BladeKind::Sledge | BladeKind::FireAxe);
    // A knife is close in and all wrist; a heavy head wants to go on.
    let (wide, wrist, lift) = match kind { BladeKind::Knife => (0.72, 1.25, 0.05), BladeKind::Sledge | BladeKind::FireAxe => (1.18, 1.0, -0.05), BladeKind::Bat | BladeKind::Pipe | BladeKind::Crowbar => (1.12, 0.85, -0.03), _ => (1.0, 1.0, 0.0) };
    oz_core::swing::blow(way, long).map(|p| Pose { at: Vec3::new(p.at.x * wide, p.at.y + lift, p.at.z), turn: Vec3::new(p.turn.x, p.turn.y, p.turn.z * wrist) })
}

/// A pose as a place before the eye. Blades are made standing up; a pose has them lie ahead.
fn placed(p: Pose) -> Transform {
    Transform { translation: p.at * ARMS_SIZE, rotation: p.quat() * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2), scale: Vec3::splat(BLADE_SIZE) }
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub fn take_up(time: Res<Time>, play: Res<Play>, eye: Res<Eye>, mut feel: ResMut<Feel>, mut fx: ResMut<super::fx::Fx>, mut easel: ResMut<Easel>, mut meshes: ResMut<Assets<Mesh>>) {
    let (Some(game), true) = (&play.game, play.on) else { return };
    let game: &Game = game;
    let dt = time.delta_secs().min(0.05);
    let now = time.elapsed_secs();
    let h = &game.hero;
    let f = &mut *feel;
    let (easel, meshes) = (&mut *easel, &mut *meshes);
    // Everything that is felt eases by itself.
    let look = Vec2::new(eye.yaw, eye.pitch);
    let moved = if f.was == Vec2::ZERO { Vec2::ZERO } else { (look - f.was) / dt.max(1e-3) };
    f.was = look;
    f.pull = (f.pull + (moved * dt) * SWAYS).clamp_length_max(SWAY_MOST) * (-12.0 * dt).exp();
    let sway = Vec2::new(f.sway[0].update(f.pull.x, 260.0, 0.5, dt), f.sway[1].update(f.pull.y, 260.0, 0.5, dt));
    let pace = Vec2::new(h.vel.x, h.vel.z).length();
    let walks = if h.on_ground && h.seat.is_none() { (pace / 5.0).min(1.6) } else { 0.0 };
    f.stride += (walks - f.stride) * (1.0 - (-8.0 * dt).exp());
    f.bob += pace * dt * 1.55;
    let ahead = crate::sim::body::flat(eye.yaw);
    let side = h.vel.x * -ahead.y + h.vel.z * ahead.x;
    f.tilt.update(side / crate::sim::body::WALK, 80.0, 0.65, dt);
    f.float.update(if h.on_ground { 0.0 } else { (h.vel.y / 7.0).clamp(-1.4, 1.0) }, 110.0, 0.55, dt);
    let went = h.vel.x * ahead.x + h.vel.z * ahead.y;
    f.heave = (f.heave + (went - f.went).clamp(-1.5, 1.5) * 0.16) * (-7.5 * dt).exp();
    f.went = went;
    f.carry *= (-10.0 * dt).exp();
    let holds = h.hitstop > 0.0;
    if !holds { f.jar *= (-13.0 * dt).exp() }
    f.recoil *= (-11.0 * dt).exp();
    f.side *= (-10.0 * dt).exp();
    f.since_shot += dt;
    f.flash = (f.flash - dt * 16.0).max(0.0);
    if h.on_ground && f.fell < -3.0 { f.land.velocity += (-f.fell / 9.0).min(1.3) * 22.0 }
    f.fell = if h.on_ground { 0.0 } else { h.vel.y };
    let land = f.land.update(0.0, 150.0, 0.55, dt);
    let busy = play.film.camera.is_some() || game.task.is_some() || h.emote.is_some() || h.rides.is_some() || h.perch.is_some() || game.fiddle.is_some() || play.pages_open() || h.down.is_some() || h.resting;
    f.lower += (f32::from(u8::from(busy)) - f.lower) * (1.0 - (-10.0 * dt).exp());
    let root = Transform::from_translation(eye.at).with_rotation(eye.turn);
    let cloth = crate::data::bodies::PAINTS[usize::from(h.life.paint) % 8];
    let arm = |easel: &mut Easel, meshes: &mut Assets<Mesh>, side: usize, grip: Transform, elbow: Vec3| {
        let s = if side == 0 { -1.0 } else { 1.0 };
        easel.light(meshes, key(("palm", side)), key(("palm", side)), root * grip, || palm(s));
        let wrist = grip.transform_point(Vec3::new(0.0, 0.0, 0.05));
        let way = (elbow - wrist).normalize_or(Vec3::Z);
        easel.light(meshes, key(("sleeve", side)), key(("sleeve", cloth)), root * Transform { translation: wrist, rotation: Quat::from_rotation_arc(Vec3::Z, way), scale: grip.scale }, || sleeve(cloth));
    };
    // A shot that was fired since the last frame.
    if let Some(gun) = in_hand(game) && h.arms.shots != f.shots {
        if f.shots != 0 || h.arms.shots == 1 {
            let kick = (gun.stats.recoil * 26.0).clamp(0.35, 2.2);
            f.recoil = (f.recoil + kick).min(3.0);
            f.side = if h.arms.shots.is_multiple_of(2) { 0.012 } else { -0.012 } * kick;
            (f.since_shot, f.flash) = (0.0, 1.0);
        }
        f.shots = h.arms.shots;
    }
    // In a car one has all of oneself, just as others see it.
    if let Some(s) = aboard(game, &play.rolling, f) {
        rides(game, play.outside || play.film.camera.is_some(), &eye, f, &s, easel, meshes);
        return;
    }
    // From outside one is seen whole, and has no loose arms.
    if play.outside { return }
    if f.lower > 0.98 { return }
    let aim = play.aims;
    let idle = 1.0 - aim;
    let level = f.sway_level;
    let (tilt, float) = (f.tilt.value * level, f.float.value);
    let breath = Vec3::new((now * 0.9).sin() * 0.006, (now * 1.8).sin() * 0.004, 0.0) * idle;
    let lower = Vec3::new(0.05, -0.55, 0.1) * smooth(f.lower);
    let strikes = if let Do::Strike { n, heavy, .. } = h.now { Some((n, heavy)) } else { None };
    let blade_out = h.life.hand == Hand::Blade || strikes.is_some() || h.block.is_some();
    if blade_out {
        let kind = h.blade.seed.kind;
        let home = rest(kind);
        let (mut hand, mut quick) = (home, FOLLOWS.0);
        let mut spun = 0.0;
        if let Some((n, heavy)) = strikes {
            let (b, wind, back) = game.timing(n, heavy);
            let ways = blow(b.path, kind);
            // The rules go sixty times a second; what is seen of them is drawn between.
            let t = if holds { h.t } else { (h.t + (play.between - 1.0) * super::STEP).max(0.0) };
            let arc = |t: f32| oz_core::swing::swing(home, ways, t, wind, back);
            (hand, quick) = (arc(t), FOLLOWS.3);
            f.slash = (ways[2].at - ways[0].at).truncate().normalize_or_zero();
            if t < f.struck { f.struck = 0.0 }
            if h.t >= wind && f.struck < wind {
                // The body goes with the blade, whether or not it finds anything.
                f.carry += f.slash * if heavy { 0.018 } else { 0.008 };
            }
            if holds && f.jar < 0.5 && h.t >= wind {
                // What it met slows it, and the arm behind it feels that.
                f.jar = if heavy { 1.0 } else { 0.6 };
                f.carry += f.slash * 0.030 * f.jar;
            }
            if b.path == Path::Spin { spun = smooth((t - wind * 0.4) / 0.3) * (1.0 - smooth((t - wind - 0.12) / 0.2)) * 0.05 }
            let from = wind * oz_core::swing::DRAWS;
            if t > from && t < wind + 0.12 && t > f.struck {
                let start = f.struck.max(from);
                let long = kind.facts().reach * 0.3;
                for i in 1..=EDGE_STEPS {
                    let p = root * placed(arc(start + (t - start) * i as f32 / EDGE_STEPS as f32));
                    fx.edge(p.transform_point(Vec3::Y * long), p.transform_point(Vec3::Y * long * 0.45), h.blade.element, if heavy { 1.3 } else { 0.8 });
                }
            } else if t >= wind + 0.12 { fx.edge_ends() }
            f.struck = t.max(f.struck);
        } else {
            f.struck = 0.0;
            match h.now {
                Do::Dodge { .. } => hand = pose(0.44, -0.46, -0.50, 26.0, 60.0, -20.0),
                Do::Stagger { .. } => hand = pose(0.52, -0.56, -0.44, -20.0, 30.0, -30.0),
                _ if h.block.is_some() => (hand, quick) = (pose(0.24, -0.16, -0.56, 66.0, 20.0, -20.0), FOLLOWS.2),
                _ if play.runs > 0.01 => (hand, quick) = (home.to(Pose { at: home.at + Vec3::new(0.05, -0.09, 0.06), turn: home.turn + Vec3::new(16.0, 18.0, -10.0) }, play.runs), FOLLOWS.1),
                _ => {}
            }
        }
        let drawn = if h.life.hand == Hand::Blade { (1.0 - h.arms.drawn / SWAP).clamp(0.0, 1.0) } else { 0.0 };
        hand.at.y -= 0.7 * drawn;
        let held = f.hand.unwrap_or(hand).to(hand, 1.0 - (-quick * dt).exp());
        f.hand = Some(held);
        let pump = f.bob.sin() * play.runs * (0.35 + 0.65 * level);
        let bob = Vec3::new(f.bob.sin() * 0.013, -(f.bob * 2.0).cos().abs() * 0.014, 0.0) * f.stride * level;
        // Held in what it hit, shivering, and then thrown a little back the way it came.
        let shiver = if holds { (now * 170.0).sin() * 0.007 * f.jar } else { 0.0 };
        let thrown = (-f.slash * 0.036 * f.jar).extend(0.03 * f.jar + 0.05 * f.recoil);
        let mut t = placed(held);
        t.translation += bob + breath + lower + thrown + Vec3::new(sway.x * 0.5 - tilt * 0.006 + shiver, -sway.y * 0.4 - land * 0.04 - float * 0.03 - f.heave.abs() * 0.023 - pump.abs() * 0.013 - shiver, f.heave * 0.05 - pump * 0.055);
        // The point of it comes round last.
        t.rotation = Quat::from_euler(EulerRot::YXZ, spun - sway.x * 1.6, sway.y * 1.4 + float * 0.05 + pump * 0.14, -sway.x * 1.2 - tilt * 0.03) * t.rotation;
        if let Item::Blade { seed, .. } = h.life.blade { easel.light(meshes, key("blade in hand"), key(("blade", seed.kind, seed.rare)), root * t, || props::blade(seed.kind, seed.rare)) }
        // Held like a post: the fingers go round it.
        let grip = |down: f32| Transform { translation: t.transform_point(Vec3::new(0.0, down, 0.0)), rotation: t.rotation, scale: Vec3::splat(0.82) };
        arm(easel, meshes, 1, grip(0.0), Vec3::new(0.34, -0.55, -0.05));
        if matches!(kind, BladeKind::Sledge | BladeKind::FireAxe | BladeKind::Bat | BladeKind::Rebar) { arm(easel, meshes, 0, grip(if kind == BladeKind::Rebar { 0.42 } else { -0.1 }), Vec3::new(-0.25, -0.55, -0.1)) }
        return;
    }
    (f.hand, f.struck) = (None, 0.0);
    let Hand::Gun(n) = h.life.hand else { return };
    let Some(gun) = &h.built[usize::from(n)] else { return };
    let sight = sight_line(&gun.def, &gun.parts);
    let tube = gun.def.class == GunClass::Launcher;
    let turned = Quat::from_rotation_arc(sight.dir(), Vec3::NEG_Z);
    let aimed = Vec3::new(0.0, 0.0, -RELIEF) - turned * sight.rear * GUN_SIZE;
    let sprint = play.runs * idle;
    let settled = sway * (1.0 - 0.8 * aim);
    // Coming up: quick at first, a little past the mark, and settled.
    let drawn = { let u = (1.0 - h.arms.drawn / (SWAP * 1.4)).clamp(0.0, 1.0); u * u * (2.4 * u - 1.4) };
    let tuck = { let far = game.places.ray(eye.at, eye.dir(), 0.9).map_or(0.9, |s| s.far); ((0.8 - far) / 0.6).clamp(0.0, 1.0) * idle };
    f.tuck += (tuck - f.tuck) * (1.0 - (-12.0 * dt).exp());
    let tuck = f.tuck;
    // Reloading: down and over, magazine out, magazine in, and up again.
    let whole = gun.stats.reload / game.reload_haste().max(0.1);
    let load = h.arms.reload.map(|t| (t / whole.max(0.1)).clamp(0.0, 1.0));
    let (tip, mag) = riders::loads(load);
    let sprint = sprint * (1.0 - tip);
    // It turns with each stride as well as moving: the muzzle draws a flat figure eight.
    let walks = f.stride * level;
    let gait = Vec3::new((f.bob * 2.0).sin() * 0.007, f.bob.sin() * (0.012 + 0.05 * sprint), f.bob.cos() * (0.012 + 0.03 * sprint)) * walks * idle;
    let steps = walks * idle.max(0.12);
    let at = (if tube { TUBE_AT } else { GUN_AT }).lerp(aimed, aim) + breath + lower
        + Vec3::new(
            f.bob.sin() * (0.012 + 0.014 * sprint) * steps + settled.x * 0.5 + 0.04 * sprint - tilt * 0.012 * idle + f.side,
            ((f.bob * 2.0).cos() * 0.008 - f.bob.cos().abs() * 0.007 * (1.0 + sprint)) * steps - drawn * 0.3 - land * 0.05 - float * 0.03 * idle - settled.y * 0.5 - 0.06 * sprint,
            f.recoil * 0.036 + 0.04 * sprint,
        )
        + Vec3::new(-0.08, 0.02, -0.02) * tip + Vec3::new(0.03, -0.1, 0.26) * tuck;
    let rotation = Quat::from_rotation_y(0.55 * sprint + f.side * 1.6 + gait.y - settled.x * 0.7)
        * Quat::from_rotation_x(f.recoil * 0.055 * (1.0 - 0.5 * aim) - 0.9 * drawn - 0.35 * sprint + 0.34 * tip + 0.85 * tuck + gait.x + settled.y * 0.7 + float * 0.05 * idle - land * 0.06)
        * Quat::from_rotation_z(-0.62 * tip + settled.x * 1.6 + 0.25 * sprint + gait.z - tilt * 0.045 * idle + 0.35 * drawn + (now * 0.7).sin() * 0.012 * idle)
        * Quat::IDENTITY.slerp(turned, aim);
    let t = Transform { translation: at, rotation, scale: Vec3::splat(GUN_SIZE) };
    let cycle = (-f.since_shot * 16.0).exp() * f32::from(u8::from(f.since_shot < 0.5));
    let slide = slides(cycle, load);
    let seed = gun.seed;
    // Through a tube one sees what it shows, not the gun it is on.
    let through = gun.has_tube() && aim > super::hud::THROUGH_TUBE;
    if through { f.muzzle = eye.at + eye.dir() * 1.5 - Vec3::Y * 0.12; return }
    if gun.seed.worked.charm > 0 {
        // It hangs down, and swings with every step, turn and shot.
        let which = gun.seed.worked.charm;
        let from = t.transform_point(Vec3::from(props::charm_at(gun)));
        let swing = Quat::from_rotation_z(-sway.x * 7.0 + (f.bob * 1.0).sin() * 0.30 * f.stride - f.side * 16.0) * Quat::from_rotation_x(sway.y * 5.0 + (f.bob * 2.0).cos() * 0.16 * f.stride - f.recoil * 0.45);
        easel.light(meshes, key("charm"), key(("charm", which)), root * Transform { translation: from, rotation: Quat::from_rotation_y(-0.35) * swing, scale: Vec3::splat(GUN_SIZE * CHARM_IN_HAND) }, || props::charm(which));
    }
    for part in 0..3 {
        let off = match part { 1 => Vec3::new(0.0, -0.36 * mag, 0.05 * mag), 2 => Vec3::Z * 0.075 * slide, _ => Vec3::ZERO };
        easel.light(meshes, key(("gun in hand", part)), key(("gun part", seed, part)), root * t * Transform::from_translation(off), || props::gun_part(gun, part));
    }
    let long = muzzle_distance(&gun.def, &gun.parts);
    f.muzzle = (root * t).transform_point(Vec3::new(0.0, 0.03, -long - 0.05));
    flashes(gun, h.arms.shots, &eye, f, easel, meshes);
    // The right hand never lets go; the left one sees to the magazine.
    let grip = t.transform_point(Vec3::new(0.0, -0.06, 0.02));
    arm(easel, meshes, 1, Transform { translation: grip, rotation, scale: Vec3::splat(0.74) }, grip + Vec3::new(0.14, -0.26, 0.42));
    let short = matches!(gun.def.class, GunClass::Pistol);
    let fore = if short { Vec3::new(-0.03, -0.1, 0.0) } else { Vec3::new(0.0, -0.03, -(long * 0.55).min(0.42)) };
    let left = fore.lerp(Vec3::new(0.0, -0.22 - 0.3 * mag, -0.02), tip);
    let hold = t.transform_point(left);
    arm(easel, meshes, 0, Transform { translation: hold, rotation: rotation * Quat::from_rotation_z(if short { 0.4 } else { 1.3 } * (1.0 - tip)), scale: Vec3::splat(0.74) }, hold + Vec3::new(-0.16, -0.26, 0.4));
}
