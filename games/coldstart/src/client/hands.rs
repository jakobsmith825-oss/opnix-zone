//! One's own two hands, and what is in them: how it is held, brought up to the eye, fired, reloaded,
//! swung and put away.

use super::{Play, easel::{Easel, key}, props, sky::Eye};
use crate::{
    data::blades::{BladeKind, Path},
    sim::{Game, arms::SWAP, bag::Item, body::{DODGE, Do, Hand}},
};
use bevy::prelude::*;
use oz_core::{arsenal::{GunClass, muzzle_distance, sight_line}, model::{BlockModel, Paint as P}, noise::smooth};

/// The gun is drawn smaller than life so that it frames the view instead of filling it.
const GUN_SIZE: f32 = 0.62;
/// A charm is a little larger in the hand than it would be, or nobody would see what it is.
const CHARM_IN_HAND: f32 = 1.5;
/// Where it rests, and where a tube does: up on the shoulder.
const GUN_AT: Vec3 = Vec3::new(0.205, -0.19, -0.48);
const TUBE_AT: Vec3 = Vec3::new(0.27, -0.1, -0.24);
/// How far ahead of the eye the rear sight is.
const RELIEF: f32 = 0.21;
/// Where the blade is held.
const BLADE_AT: Vec3 = Vec3::new(0.27, -0.27, -0.52);

/// What the hands do by themselves.
#[derive(Resource, Default)]
pub struct Feel {
    pub recoil: f32,
    side: f32,
    bob: f32,
    stride: f32,
    sway: Vec2,
    was: Vec2,
    land: f32,
    fell: f32,
    since_shot: f32,
    shots: u32,
    /// Where the muzzle is in the world, for flashes and tracers.
    pub muzzle: Vec3,
    flash: f32,
    lower: f32,
    pub sway_level: f32,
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

/// How a thing is held: where, and how it is turned (nodding, turning, leaning).
#[derive(Clone, Copy)]
struct Held(Vec3, Vec3);
impl Held {
    fn mix(self, o: Held, k: f32) -> Held {
        Held(self.0.lerp(o.0, k), self.1.lerp(o.1, k))
    }
    fn turn(self) -> Quat {
        Quat::from_euler(EulerRot::YXZ, self.1.y, self.1.x, self.1.z)
    }
}

fn rest(kind: BladeKind) -> Held {
    match kind {
        BladeKind::Rebar => Held(Vec3::new(0.24, -0.26, -0.36), Vec3::new(-1.36, 0.06, 0.0)),
        BladeKind::Sledge | BladeKind::FireAxe => Held(Vec3::new(0.24, -0.34, -0.5), Vec3::new(-0.25, 0.3, 0.55)),
        BladeKind::Knife => Held(Vec3::new(0.21, -0.2, -0.42), Vec3::new(-0.95, 0.25, 0.1)),
        _ => Held(BLADE_AT, Vec3::new(-0.5, 0.25, 0.12)),
    }
}

/// Drawn back, and all the way through, for each way a blow can go.
fn blow(path: Path) -> (Held, Held) {
    match path {
        Path::Right => (Held(Vec3::new(0.44, -0.06, -0.38), Vec3::new(-0.25, -0.5, -1.0)), Held(Vec3::new(-0.34, -0.2, -0.58), Vec3::new(-1.35, 0.9, 1.45))),
        Path::Left => (Held(Vec3::new(-0.34, -0.06, -0.42), Vec3::new(-0.25, 0.6, 1.1)), Held(Vec3::new(0.42, -0.22, -0.56), Vec3::new(-1.35, -0.8, -1.4))),
        Path::Over => (Held(Vec3::new(0.16, 0.2, -0.36), Vec3::new(0.55, 0.1, -0.15)), Held(Vec3::new(0.03, -0.32, -0.62), Vec3::new(-2.0, 0.05, 0.12))),
        Path::Slam => (Held(Vec3::new(0.05, 0.3, -0.3), Vec3::new(0.9, 0.0, 0.0)), Held(Vec3::new(0.0, -0.42, -0.66), Vec3::new(-2.15, 0.0, 0.0))),
        Path::Up => (Held(Vec3::new(0.3, -0.44, -0.42), Vec3::new(-2.3, -0.3, -0.5)), Held(Vec3::new(-0.06, 0.12, -0.56), Vec3::new(0.2, 0.3, 0.5))),
        Path::Thrust => (Held(Vec3::new(0.26, -0.2, -0.16), Vec3::new(-1.5, 0.05, 0.0)), Held(Vec3::new(0.05, -0.12, -0.88), Vec3::new(-1.57, 0.0, 0.0))),
        Path::Spin => (Held(Vec3::new(0.46, -0.12, -0.3), Vec3::new(-0.9, -1.0, -1.2)), Held(Vec3::new(-0.46, -0.16, -0.42), Vec3::new(-1.5, 1.7, 1.3))),
    }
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
    f.sway += ((moved * 0.010).clamp_length_max(0.09) - f.sway) * (1.0 - (-9.0 * dt).exp());
    let pace = Vec2::new(h.vel.x, h.vel.z).length();
    let walks = if h.on_ground && h.seat.is_none() { (pace / 5.0).min(1.6) } else { 0.0 };
    f.stride += (walks - f.stride) * (1.0 - (-8.0 * dt).exp());
    f.bob += pace * dt * 1.55;
    f.recoil *= (-11.0 * dt).exp();
    f.side *= (-10.0 * dt).exp();
    f.since_shot += dt;
    f.flash = (f.flash - dt * 16.0).max(0.0);
    if h.on_ground && f.fell < -3.0 { f.land = (-f.fell * 0.09).min(1.0) }
    f.fell = if h.on_ground { 0.0 } else { h.vel.y };
    f.land *= (-7.0 * dt).exp();
    let busy = play.film.camera.is_some() || game.task.is_some() || h.emote.is_some() || h.rides.is_some() || play.pages_open() || h.down.is_some() || h.resting || h.seat.is_some_and(|s| s.1 == 0);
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
    if h.seat.is_some_and(|s| s.1 == 0) {
        // Both hands on the wheel.
        let Some(c) = game.my_car() else { return };
        let bike = c.kind == crate::sim::chunk::CarKind::Bike;
        let mid = if bike { c.out(Vec3::new(0.0, 1.06, -0.4)) } else { c.out(crate::sim::car::Car::wheel_at(c.kind)) };
        let (yaw, back) = (Quat::from_euler(EulerRot::YXZ, c.yaw, c.pitch, c.roll), eye.turn.inverse());
        for side in 0..2 {
            let s = if side == 0 { -1.0 } else { 1.0 };
            let a = -c.steer * 1.6;
            let off = if bike { Vec3::new(s * 0.33, 0.0, 0.0) } else { Quat::from_rotation_x(-0.45) * Quat::from_rotation_z(a) * Vec3::new(s * 0.18, 0.03, 0.0) };
            let at = back * (mid + yaw * off - eye.at);
            let turned = back * yaw * Quat::from_rotation_x(0.2) * Quat::from_rotation_z(if bike { 0.0 } else { a - s * 0.3 });
            arm(easel, meshes, side, Transform { translation: at, rotation: turned, scale: Vec3::splat(0.8) }, at + back * (yaw * Vec3::new(s * 0.12, -0.24, 0.5)));
        }
        return;
    }
    if f.lower > 0.98 { return }
    let idle = 1.0 - h.arms.aim;
    let sprint = if h.run && pace > 6.0 { 1.0_f32.min((pace - 6.0) / 1.5) } else { 0.0 };
    let level = f.sway_level;
    let gait = Vec3::new((f.bob).sin() * 0.013, -(f.bob * 2.0).cos().abs() * 0.011, 0.0) * f.stride * level * idle.max(0.12);
    let breath = Vec3::new((now * 0.9).sin() * 0.004, (now * 1.8).sin() * 0.003, 0.0) * idle;
    let lower = Vec3::new(0.05, -0.55, 0.1) * smooth(f.lower) + Vec3::Y * -0.05 * f.land;
    let strikes = if let Do::Strike { n, heavy, .. } = h.now { Some((n, heavy)) } else { None };
    let blade_out = h.life.hand == Hand::Blade || strikes.is_some() || h.block.is_some();
    if blade_out {
        let kind = h.blade.seed.kind;
        let mut held = rest(kind);
        let drawn = if h.life.hand == Hand::Blade { 1.0 - (h.arms.drawn / SWAP).clamp(0.0, 1.0) } else { 0.0 };
        if let Some((n, heavy)) = strikes {
            let (b, wind, back) = game.timing(n, heavy);
            let (up, through) = blow(b.path);
            let draw = wind * 0.58;
            let swing = (wind - draw) + (back * 0.3).min(0.11);
            let t = h.t;
            held = if t < draw { held.mix(up, smooth(t / draw)) } else if t < draw + swing { let k = (t - draw) / swing; up.mix(through, 1.0 - (1.0 - k).powi(2)) } else { through.mix(held, smooth((t - draw - swing) / (wind + back - draw - swing).max(0.05))) };
            if t > draw && t < draw + swing * 0.9 {
                // The edge leaves a line in the air.
                let tip = root * Transform { translation: held.0, rotation: held.turn(), scale: Vec3::ONE };
                let long = kind.facts().reach * 0.3;
                fx.tracer(tip.transform_point(Vec3::Y * long * 0.4), tip.transform_point(Vec3::Y * long), h.blade.element, if heavy { 1.6 } else { 0.8 });
            }
        } else if let Some(t) = h.block {
            let up = Held(Vec3::new(0.12, -0.1, -0.42), Vec3::new(-0.15, 0.2, 1.05));
            held = held.mix(up, smooth((t / 0.09).clamp(0.0, 1.0)));
            // Whatever hits it pushes it back.
            held.0.z += f.recoil * 0.05;
        } else {
            held.1 += Vec3::new(-0.35, 0.5, 0.2) * sprint;
        }
        held.0 += gait * 1.5 + breath + lower + Vec3::new(f.sway.x * 0.5, -f.sway.y * 0.4, 0.0) + Vec3::Y * -0.4 * smooth(drawn);
        held.1 += Vec3::new(f.sway.y, f.sway.x, f.sway.x * 1.4) * 0.8;
        if let Do::Dodge { .. } = h.now { let k = (h.t / DODGE * std::f32::consts::PI).sin(); held.0.y -= 0.1 * k; held.1.z += 0.3 * k }
        let t = Transform { translation: held.0, rotation: held.turn(), scale: Vec3::splat(0.86) };
        if let Item::Blade { seed, .. } = h.life.blade { easel.light(meshes, key("blade in hand"), key(("blade", seed.kind, seed.rare)), root * t, || props::blade(seed.kind, seed.rare)) }
        // Held like a post: the fingers go round it.
        let grip = |down: f32| Transform { translation: t.transform_point(Vec3::new(0.0, down, 0.0)), rotation: t.rotation, scale: Vec3::splat(0.82) };
        arm(easel, meshes, 1, grip(0.0), Vec3::new(0.34, -0.55, -0.05));
        if matches!(kind, BladeKind::Sledge | BladeKind::FireAxe | BladeKind::Bat | BladeKind::Rebar) { arm(easel, meshes, 0, grip(if kind == BladeKind::Rebar { 0.42 } else { -0.1 }), Vec3::new(-0.25, -0.55, -0.1)) }
        return;
    }
    let Hand::Gun(n) = h.life.hand else { return };
    let Some(gun) = &h.built[usize::from(n)] else { return };
    let sight = sight_line(&gun.def, &gun.parts);
    let tube = gun.def.class == GunClass::Launcher;
    // A shot that was fired since the last frame.
    if h.arms.shots != f.shots {
        if f.shots != 0 || h.arms.shots == 1 {
            let kick = (gun.stats.recoil * 26.0).clamp(0.35, 2.2);
            f.recoil = (f.recoil + kick).min(3.0);
            f.side = if h.arms.shots.is_multiple_of(2) { 0.012 } else { -0.012 } * kick;
            (f.since_shot, f.flash) = (0.0, 1.0);
        }
        f.shots = h.arms.shots;
    }
    let turned = Quat::from_rotation_arc(sight.dir(), Vec3::NEG_Z);
    let aimed = Vec3::new(0.0, 0.0, -RELIEF) - turned * sight.rear * GUN_SIZE;
    let aim = smooth(h.arms.aim);
    let drawn = (1.0 - (h.arms.drawn / SWAP).clamp(0.0, 1.0)).powi(2);
    let tuck = { let far = game.places.ray(eye.at, eye.dir(), 0.9).map_or(0.9, |s| s.far); ((0.8 - far) / 0.6).clamp(0.0, 1.0) * idle };
    // Reloading: down and over, magazine out, magazine in, and up again.
    let whole = gun.stats.reload / game.reload_haste().max(0.1);
    let load = h.arms.reload.map(|t| (t / whole.max(0.1)).clamp(0.0, 1.0));
    let tip = load.map_or(0.0, |k| smooth((k * 6.0).min(1.0)) * smooth(((1.0 - k) * 6.0).min(1.0)));
    let at = (if tube { TUBE_AT } else { GUN_AT }).lerp(aimed, aim) + gait + breath + lower
        + Vec3::new(f.sway.x * 0.45 * idle.max(0.15) + 0.04 * sprint + f.side, -f.sway.y * 0.4 * idle.max(0.15) - 0.32 * drawn, f.recoil * 0.036 + 0.05 * sprint)
        + Vec3::new(-0.08, 0.02, -0.02) * tip + Vec3::new(0.03, -0.1, 0.26) * tuck;
    let rotation = Quat::from_rotation_y(0.55 * sprint * idle + f.side * 1.6 - f.sway.x * 0.6 * idle)
        * Quat::from_rotation_x(f.recoil * 0.055 * (1.0 - 0.5 * aim) - 0.9 * drawn - 0.38 * sprint * idle + 0.34 * tip + 0.85 * tuck + f.sway.y * 0.6 * idle - 0.05 * f.land)
        * Quat::from_rotation_z(-0.62 * tip + f.sway.x * 1.3 * idle + 0.25 * sprint * idle + 0.3 * drawn)
        * Quat::IDENTITY.slerp(turned, aim);
    let t = Transform { translation: at, rotation, scale: Vec3::splat(GUN_SIZE) };
    let cycle = (-f.since_shot * 16.0).exp() * f32::from(u8::from(f.since_shot < 0.5));
    let mag = load.map_or(0.0, |k| if k < 0.42 { smooth((k - 0.12) / 0.2) } else { 1.0 - smooth((k - 0.5) / 0.18) });
    let slide = cycle.max(load.map_or(0.0, |k| ((k - 0.80) * 9.0).clamp(0.0, 1.0) * ((0.95 - k) * 9.0).clamp(0.0, 1.0) * 2.0)).min(1.0);
    let seed = gun.seed;
    // Through a tube one sees what it shows, not the gun it is on.
    let through = gun.has_tube() && aim > super::hud::THROUGH_TUBE;
    if through { f.muzzle = eye.at + eye.dir() * 1.5 - Vec3::Y * 0.12; return }
    if gun.seed.worked.charm > 0 {
        // It hangs down, and swings with every step, turn and shot.
        let which = gun.seed.worked.charm;
        let from = t.transform_point(Vec3::from(props::charm_at(gun)));
        let swing = Quat::from_rotation_z(-f.sway.x * 7.0 + (f.bob * 1.0).sin() * 0.30 * f.stride - f.side * 16.0) * Quat::from_rotation_x(f.sway.y * 5.0 + (f.bob * 2.0).cos() * 0.16 * f.stride - f.recoil * 0.45);
        easel.light(meshes, key("charm"), key(("charm", which)), root * Transform { translation: from, rotation: Quat::from_rotation_y(-0.35) * swing, scale: Vec3::splat(GUN_SIZE * CHARM_IN_HAND) }, || props::charm(which));
    }
    for part in 0..3 {
        let off = match part { 1 => Vec3::new(0.0, -0.36 * mag, 0.05 * mag), 2 => Vec3::Z * 0.075 * slide, _ => Vec3::ZERO };
        easel.light(meshes, key(("gun in hand", part)), key(("gun part", seed, part)), root * t * Transform::from_translation(off), || props::gun_part(gun, part));
    }
    let long = muzzle_distance(&gun.def, &gun.parts);
    f.muzzle = (root * t).transform_point(Vec3::new(0.0, 0.03, -long - 0.05));
    if f.flash > 0.0 {
        let p = if gun.element == crate::data::stuff::Element::None { P::Spark } else { gun.element.paint() };
        let s = (0.06 + 0.12 * f.flash) * if h.arms.shots.is_multiple_of(2) { 1.0 } else { 1.3 } * (f32::from(gun.stats.muzzle_flash) / 100.0).clamp(0.25, 1.0);
        easel.light(meshes, key("flash"), key(("shard", p)), Transform { translation: f.muzzle, rotation: eye.turn * Quat::from_rotation_z(h.arms.shots as f32 * 2.4), scale: Vec3::new(s, s, s * 2.8) }, move || BlockModel::new().shard(p, [0.0; 3], [1.0; 3]));
    }
    // The right hand never lets go; the left one sees to the magazine.
    let grip = t.transform_point(Vec3::new(0.0, -0.06, 0.02));
    arm(easel, meshes, 1, Transform { translation: grip, rotation, scale: Vec3::splat(0.74) }, grip + Vec3::new(0.14, -0.26, 0.42));
    let short = matches!(gun.def.class, GunClass::Pistol);
    let fore = if short { Vec3::new(-0.03, -0.1, 0.0) } else { Vec3::new(0.0, -0.03, -(long * 0.55).min(0.42)) };
    let left = fore.lerp(Vec3::new(0.0, -0.22 - 0.3 * mag, -0.02), tip);
    let hold = t.transform_point(left);
    arm(easel, meshes, 0, Transform { translation: hold, rotation: rotation * Quat::from_rotation_z(if short { 0.4 } else { 1.3 } * (1.0 - tip)), scale: Vec3::splat(0.74) }, hold + Vec3::new(-0.16, -0.26, 0.4));
}
