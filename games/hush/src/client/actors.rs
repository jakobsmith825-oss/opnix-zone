//! Everything that moves of itself: foes and how they draw back, what flies, what lies to
//! be picked up, and the bits, rings and smoke of it all.

use super::{
    Play, eye::Eye,
    fair::hash,
    beings::{self, HEAD, LEFT, LEG_L, LEG_R, RIGHT, TRUNK},
    flesh::{Clay, Shape, Stain, v},
    models, steel,
    scene::{Lamp, v3},
};
use crate::{
    data::{
        arms::Element,
        foes::{Body, Kind, Missile, Omen},
        gear::What,
        regions::{Layout, REGIONS},
    },
    sim::{Fx, game::Loot, foe::{Foe, State}, map::turn},
};
use bevy::{pbr::{NotShadowCaster, NotShadowReceiver}, prelude::*, render::view::NoFrustumCulling};
use oz_client::art::{Art, Baked, MeshBuilder};
use oz_core::{model::{BlockModel, Paint as P}, worldgen::srgb_to_linear, rng::Rng};
use std::{collections::HashMap, f32::consts::{PI, TAU}};

/// Lights that come and go: burning floors, shots, a great blow.
#[derive(Resource, Default)]
pub struct Shines(pub Vec<Lamp>);

/// What everyone is made of: it takes the light with a dull, damp sheen.
#[derive(Resource)]
pub struct Flesh(pub Handle<StandardMaterial>);

impl Flesh {
    pub fn spawn(&self, commands: &mut Commands, root: Entity, baked: &Baked, art: &Art) {
        commands.entity(root).insert(Visibility::Inherited).with_children(|p| {
            if let Some(m) = &baked.lit {
                p.spawn((Mesh3d(m.clone()), MeshMaterial3d(self.0.clone())));
            }
            if let Some(m) = &baked.unlit {
                p.spawn((Mesh3d(m.clone()), MeshMaterial3d(art.unlit.clone()), NotShadowCaster));
            }
        });
    }
}

struct Actor {
    root: Entity,
    limbs: [Entity; 6],
    joints: [Vec3; 6],
    /// Everything with a skin, and the skin.
    skins: Vec<(Entity, Handle<StandardMaterial>)>,
    white: bool,
    at: Vec2,
    yaw: f32,
    walked: f32,
    scale: f32,
    /// The limbs ease to where they should be.
    pose: [Quat; 6],
    lift: f32,
    tip: f32,
    glow: f32,
}

#[derive(Resource, Default)]
pub struct Cast {
    foes: HashMap<u32, Actor>,
    shots: HashMap<u32, Entity>,
    drops: HashMap<u32, Entity>,
    friend: Option<Entity>,
    rigs: HashMap<Kind, ([Baked; 6], [Vec3; 6], f32)>,
    baked: HashMap<String, Baked>,
    white: Option<Handle<StandardMaterial>>,
}

pub fn rgb(element: Element) -> [f32; 3] {
    match element {
        Element::None => [0.95, 0.90, 0.80],
        Element::Fire => [1.0, 0.50, 0.16],
        Element::Frost => [0.45, 0.80, 1.0],
        Element::Toll => [1.0, 0.78, 0.34],
        Element::Blood => [0.86, 0.12, 0.12],
        Element::Light => [1.0, 0.98, 0.74],
    }
}

const RARE: [[f32; 3]; 5] = [[0.75, 0.72, 0.66], [0.40, 0.85, 0.42], [0.36, 0.62, 1.0], [0.72, 0.42, 1.0], [1.0, 0.68, 0.22]];

fn rig<'a>(cast: &'a mut Cast, meshes: &mut Assets<Mesh>, kind: Kind) -> &'a ([Baked; 6], [Vec3; 6], f32) {
    cast.rigs.entry(kind).or_insert_with(|| {
        let rig = beings::made(kind);
        (rig.parts.each_ref().map(|p| p.shape.bake(meshes)), rig.parts.each_ref().map(|p| p.at), rig.scale)
    })
}

fn embody(commands: &mut Commands, cast: &mut Cast, art: &Art, flesh: &Handle<StandardMaterial>, meshes: &mut Assets<Mesh>, foe: &Foe) -> Actor {
    let (parts, joints, scale) = rig(cast, meshes, foe.kind).clone();
    let root = commands.spawn((Transform::from_translation(v3(foe.at, 0.0)), Visibility::Hidden)).id();
    let mut skins = Vec::new();
    let mut n = 0;
    let limbs = parts.map(|baked| {
        let e = commands.spawn((Transform::from_translation(joints[n]), Visibility::Inherited)).id();
        n += 1;
        for (mesh, skin) in [(&baked.lit, flesh), (&baked.unlit, &art.unlit)] {
            if let Some(mesh) = mesh {
                let m = commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(skin.clone()))).id();
                commands.entity(e).add_child(m);
                skins.push((m, skin.clone()));
            }
        }
        commands.entity(root).add_child(e);
        e
    });
    Actor { root, limbs, joints, skins, white: false, at: foe.at, yaw: foe.yaw, walked: 0.0, scale, pose: [Quat::IDENTITY; 6], lift: 0.0, tip: 0.0, glow: 0.0 }
}

/// How a body stands: a turn for each limb, how high it is, how far it tips over.
#[derive(Default)]
struct Pose {
    limbs: [Quat; 6],
    lift: f32,
    tip: f32,
    /// How quickly it gets there, a second.
    fast: f32,
    squash: f32,
}

fn xyz(x: f32, y: f32, z: f32) -> Quat {
    Quat::from_euler(EulerRot::YXZ, y, x, z)
}
fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn pose(foe: &Foe, walked: f32, speed: f32, now: f32) -> Pose {
    let body = foe.kind.facts().body;
    let seed = foe.id as f32 * 1.3;
    let breath = (now * 1.9 + seed).sin();
    let mut p = Pose { fast: 14.0, squash: 1.0, ..Pose::default() };
    let stride = (walked * if body == Body::Beast || body == Body::Stag { 2.6 } else { 2.9 } / foe.tall().max(0.6).sqrt()).sin();
    let gait = (speed / 2.0).min(1.0);
    let winged = matches!(body, Body::Moth | Body::Wisp);
    match body {
        Body::Man | Body::Child => {
            p.limbs[TRUNK] = xyz(-0.10 * gait - 0.02 + breath * 0.012, stride * 0.10 * gait, 0.0);
            p.limbs[HEAD] = xyz(breath * 0.03, (now * 0.7 + seed).sin() * 0.12, 0.0);
            p.limbs[LEFT] = xyz(0.42 - stride * 0.5 * gait + breath * 0.04, 0.0, -0.14);
            p.limbs[RIGHT] = xyz(0.62 + stride * 0.35 * gait + breath * 0.04, 0.0, 0.14);
            p.limbs[LEG_L] = xyz(stride * 0.75 * gait, 0.0, 0.0);
            p.limbs[LEG_R] = xyz(-stride * 0.75 * gait, 0.0, 0.0);
            p.lift = (stride * stride) * 0.04 * gait;
        }
        Body::Robe | Body::Hole => {
            p.limbs[TRUNK] = xyz(-0.08 * gait, breath * 0.03, (now * 1.1 + seed).sin() * 0.03);
            p.limbs[HEAD] = xyz(0.06 + breath * 0.04, (now * 0.6 + seed).sin() * 0.16, 0.0);
            p.limbs[LEFT] = xyz(0.5 + breath * 0.08, 0.0, -0.2);
            p.limbs[RIGHT] = xyz(0.55 - breath * 0.08, 0.0, 0.2);
            p.lift = 0.08 + breath * 0.05;
        }
        Body::Beast | Body::Stag => {
            let s = |k: f32| (walked * 2.6 / foe.tall().max(0.6).sqrt() + k).sin() * 0.7 * gait;
            p.limbs[LEFT] = xyz(s(0.0), 0.0, 0.0);
            p.limbs[RIGHT] = xyz(s(0.9), 0.0, 0.0);
            p.limbs[LEG_L] = xyz(s(PI), 0.0, 0.0);
            p.limbs[LEG_R] = xyz(s(PI + 0.9), 0.0, 0.0);
            p.limbs[HEAD] = xyz(breath * 0.05 - 0.05 * gait, (now * 0.8 + seed).sin() * 0.14, 0.0);
            p.limbs[TRUNK] = xyz(s(0.4) * 0.06, 0.0, 0.0);
            p.lift = (s(0.5)).abs() * 0.08;
        }
        Body::Moth | Body::Wisp => {
            let beat = (now * if body == Body::Moth { 17.0 } else { 7.0 } + seed).sin();
            p.limbs[LEFT] = xyz(0.0, 0.0, -beat * 0.75);
            p.limbs[RIGHT] = xyz(0.0, 0.0, beat * 0.75);
            p.limbs[TRUNK] = xyz(-0.12 * gait, 0.0, breath * 0.05);
            p.lift = (now * 2.3 + seed).sin() * 0.12 * foe.tall() / 1.6;
            p.fast = 60.0;
        }
        Body::Crab => {
            p.limbs[LEG_L] = xyz(0.0, stride * 0.22 * gait, stride.abs() * 0.12 * gait);
            p.limbs[LEG_R] = xyz(0.0, stride * 0.22 * gait, -stride.abs() * 0.12 * gait);
            p.limbs[LEFT] = xyz(breath * 0.05, 0.12, 0.0);
            p.limbs[RIGHT] = xyz(-breath * 0.05, -0.12, 0.0);
            p.lift = stride.abs() * 0.05 * gait;
        }
        Body::Chest => {
            p.limbs[HEAD] = xyz(if foe.hidden { 0.0 } else { 0.35 + (walked * 5.0).sin().abs() * 0.35 }, 0.0, 0.0);
            p.limbs[LEG_L] = xyz(stride * 0.8 * gait, 0.0, 0.0);
            p.limbs[LEG_R] = xyz(-stride * 0.8 * gait, 0.0, 0.0);
            p.lift = if foe.hidden { -0.04 } else { 0.16 + stride.abs() * 0.12 * gait };
        }
    }
    match foe.state {
        State::Wind { mv, blow, t, long } => {
            let left = long - t;
            // Back while there is time; through in the last tenth of a second.
            let swing = 0.11f32.min(long * 0.4);
            let back = ease(t / (long - swing).max(0.05) * 1.35);
            let through = 1.0 - (left / swing).clamp(0.0, 1.0);
            let through = through * through;
            let which = (foe.next + blow) % 3;
            // A shiver before it comes.
            let shiver = if left < 0.3 && left > swing { (now * 70.0).sin() * 0.03 } else { 0.0 };
            p.fast = if through > 0.0 { 60.0 } else { 18.0 };
            strike(&mut p, body, mv.omen, which, back, through, shiver);
        }
        State::Rest { t } => {
            p.fast = 9.0;
            strike(&mut p, body, Omen::Ring, 0, 0.0, ease(t * 3.0) * 0.8, 0.0);
            p.lift -= 0.02;
        }
        State::Reel { .. } => {
            p.fast = 12.0;
            let sway = (now * 3.1 + seed).sin();
            p.tip = 0.30;
            p.limbs[TRUNK] = xyz(0.22, sway * 0.12, sway * 0.08);
            p.limbs[HEAD] = xyz(0.45, sway * 0.4, sway * 0.2);
            if !winged && matches!(body, Body::Man | Body::Robe | Body::Hole | Body::Child) {
                p.limbs[LEFT] = xyz(-0.35, 0.0, -0.7 - sway * 0.1);
                p.limbs[RIGHT] = xyz(-0.35, 0.0, 0.7 - sway * 0.1);
                p.limbs[LEG_L] = xyz(0.55, 0.0, -0.1);
                p.limbs[LEG_R] = xyz(-0.35, 0.0, 0.1);
            }
            p.lift = -0.14 * foe.tall() / 1.8;
        }
        State::Flinch { .. } => {
            p.fast = 26.0;
            p.tip = 0.24;
            p.limbs[HEAD] = xyz(0.35, 0.3, 0.0);
        }
        State::Rise { t } => {
            // A heap, until it is not.
            let up = ease((t - 0.6) / 1.2);
            p.squash = 0.14 + 0.86 * up;
            p.fast = 30.0;
        }
        State::Dead { t } => {
            p.fast = 10.0;
            let down = ease(t / 0.45);
            p.tip = if winged || body == Body::Crab { 0.0 } else { 1.45 * down };
            p.lift = -(t - 1.2).max(0.0) * foe.tall() * 0.8 - if winged { down * foe.tall() * 0.55 } else { 0.0 };
            p.squash = if matches!(body, Body::Crab | Body::Robe | Body::Hole | Body::Chest) { 1.0 - 0.7 * down } else { 1.0 };
            p.limbs[LEFT] = xyz(2.2, 0.0, -0.5);
            p.limbs[RIGHT] = xyz(1.6, 0.0, 0.7);
        }
        _ => {}
    }
    if foe.stone {
        // Caught as it was.
        p = Pose { limbs: [xyz(-0.1, 0.2, 0.0), xyz(0.1, -0.3, 0.0), xyz(2.3, 0.0, -0.3), xyz(1.5, 0.0, 0.3), xyz(0.4, 0.0, 0.0), xyz(-0.4, 0.0, 0.0)], fast: 40.0, squash: 1.0, ..Pose::default() };
    } else if foe.hidden && matches!(body, Body::Man | Body::Beast) {
        p = Pose { limbs: [xyz(-0.35, 0.0, 0.0), xyz(-0.5, 0.0, 0.0), xyz(0.9, 0.0, 0.5), xyz(0.9, 0.0, -0.5), Quat::IDENTITY, Quat::IDENTITY], fast: 40.0, squash: 1.0, ..Pose::default() };
    }
    p
}

/// A blow, from drawn back (`back`) to gone through (`through`).
fn strike(p: &mut Pose, body: Body, omen: Omen, which: usize, back: f32, through: f32, shiver: f32) {
    let mix = |rest: f32, up: f32, down: f32| {
        let a = rest + (up - rest) * back;
        a + (down - a) * through
    };
    match body {
        Body::Man | Body::Robe | Body::Child | Body::Hole => match (omen, which) {
            (Omen::Diamond, _) => {
                // Both hands back, then straight out.
                p.limbs[RIGHT] = xyz(mix(0.6, -0.55, 1.55) + shiver, 0.0, mix(0.1, 0.5, 0.0));
                p.limbs[LEFT] = xyz(mix(0.4, 1.0, 1.45), 0.0, mix(-0.1, -0.3, 0.05));
                p.limbs[TRUNK] = xyz(mix(0.0, 0.15, -0.35), mix(0.0, -0.6, 0.35), 0.0);
                p.limbs[LEG_L] = xyz(mix(0.0, 0.3, 0.7), 0.0, 0.0);
                p.limbs[LEG_R] = xyz(mix(0.0, -0.3, -0.6), 0.0, 0.0);
            }
            (Omen::Triangle, _) => {
                p.limbs[RIGHT] = xyz(mix(0.6, 3.0, 0.6) + shiver, 0.0, mix(0.1, 0.25, 0.1));
                p.limbs[LEFT] = xyz(mix(0.4, 3.0, 0.6) + shiver, 0.0, mix(-0.1, -0.25, -0.1));
                p.limbs[TRUNK] = xyz(mix(0.0, 0.32, -0.62), 0.0, 0.0);
                p.limbs[HEAD] = xyz(mix(0.0, 0.3, -0.2), 0.0, 0.0);
                p.lift += mix(0.0, 0.16, -0.10);
            }
            (Omen::Dart, _) => {
                p.limbs[LEFT] = xyz(mix(0.4, 1.55, 1.55), 0.0, mix(-0.1, 0.1, 0.1));
                p.limbs[RIGHT] = xyz(mix(0.6, 1.2, 1.7) + shiver, 0.0, mix(0.1, 0.9, 0.1));
                p.limbs[TRUNK] = xyz(mix(0.0, 0.1, -0.1), mix(0.0, -0.5, 0.0), 0.0);
            }
            (_, 0) => {
                // Over the head.
                p.limbs[RIGHT] = xyz(mix(0.6, 2.9, 0.55) + shiver, 0.0, mix(0.1, 0.1, -0.15));
                p.limbs[LEFT] = xyz(mix(0.4, 0.9, 0.2), 0.0, -0.3);
                p.limbs[TRUNK] = xyz(mix(0.0, 0.22, -0.42), mix(0.0, -0.35, 0.3), 0.0);
                p.limbs[LEG_L] = xyz(mix(0.0, 0.1, 0.45), 0.0, 0.0);
                p.limbs[LEG_R] = xyz(mix(0.0, -0.1, -0.45), 0.0, 0.0);
            }
            (_, 1) => {
                // From the right, all the way across.
                p.limbs[RIGHT] = xyz(mix(0.6, 1.2, 1.35), mix(0.0, -1.5, 1.1) + shiver, mix(0.1, 0.6, 0.0));
                p.limbs[LEFT] = xyz(0.5, 0.0, -0.4);
                p.limbs[TRUNK] = xyz(-0.1, mix(0.0, -0.75, 0.65), 0.0);
            }
            _ => {
                p.limbs[RIGHT] = xyz(mix(0.6, 1.5, 1.2), mix(0.0, 1.5, -1.0) + shiver, mix(0.1, -0.2, 0.3));
                p.limbs[LEFT] = xyz(mix(0.4, 1.0, 0.3), 0.0, -0.3);
                p.limbs[TRUNK] = xyz(-0.1, mix(0.0, 0.75, -0.6), 0.0);
            }
        },
        Body::Beast | Body::Stag => {
            // Down on its haunches, and then not.
            p.tip = mix(0.0, 0.22, -0.18);
            p.limbs[HEAD] = xyz(mix(0.0, 0.42, -0.55) + shiver, 0.0, mix(0.0, if which == 1 { 0.4 } else { -0.4 }, 0.0));
            p.limbs[LEFT] = xyz(mix(0.0, 0.5, 1.1), 0.0, 0.0);
            p.limbs[RIGHT] = xyz(mix(0.0, 0.3, 1.1), 0.0, 0.0);
            p.limbs[LEG_L] = xyz(mix(0.0, 0.7, -0.7), 0.0, 0.0);
            p.limbs[LEG_R] = xyz(mix(0.0, 0.7, -0.7), 0.0, 0.0);
            p.lift -= back * (1.0 - through) * 0.12;
        }
        Body::Moth | Body::Wisp => {
            p.tip = mix(0.0, 0.55, -0.6);
            p.lift += mix(0.0, 0.28, -0.12);
        }
        Body::Crab => {
            p.limbs[LEFT] = xyz(mix(0.0, 1.1, -0.35) + shiver, mix(0.12, 0.5, -0.2), 0.0);
            p.limbs[RIGHT] = xyz(mix(0.0, 1.1, -0.35) - shiver, mix(-0.12, -0.5, 0.2), 0.0);
            p.tip = mix(0.0, 0.24, -0.16);
        }
        Body::Chest => {
            p.limbs[HEAD] = xyz(mix(0.3, 1.5, 0.05) + shiver, 0.0, 0.0);
            p.tip = mix(0.0, 0.3, -0.35);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn act(
    mut commands: Commands, time: Res<Time>, play: Res<Play>, mut cast: ResMut<Cast>, art: Res<Art>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>,
    skin: Res<Flesh>, mut shines: ResMut<Shines>, mut bits: ResMut<Bits>, mut at: Query<&mut Transform>, mut seen: Query<&mut Visibility>, mut skins: Query<&mut MeshMaterial3d<StandardMaterial>>,
) {
    let cast = &mut *cast;
    shines.0.clear();
    let Some(game) = &play.game else {
        for a in cast.foes.drain() {
            commands.entity(a.1.root).despawn();
        }
        for e in cast.shots.drain().chain(cast.drops.drain()).map(|(_, e)| e).chain(cast.friend.take()) {
            commands.entity(e).despawn();
        }
        return;
    };
    let white = cast.white.get_or_insert_with(|| materials.add(StandardMaterial { base_color: Color::srgb(1.0, 0.96, 0.88), unlit: true, ..default() })).clone();
    let (dt, now) = (time.delta_secs(), time.elapsed_secs());
    let hero = game.body.at;
    let still = game.hitstop > 0.0;

    // Those who are here have bodies; those who are gone do not.
    cast.foes.retain(|id, a| {
        let here = game.foes.iter().any(|f| f.id == *id);
        if !here {
            commands.entity(a.root).despawn();
        }
        here
    });
    for foe in &game.foes {
        if !cast.foes.contains_key(&foe.id) {
            if foe.at.distance(hero) > 46.0 {
                continue;
            }
            let actor = embody(&mut commands, cast, &art, &skin.0, &mut meshes, foe);
            cast.foes.insert(foe.id, actor);
            continue;
        }
        let a = cast.foes.get_mut(&foe.id).expect("it was just looked for");
        let under = matches!(foe.state, State::Under { .. });
        let far = foe.at.distance(hero) > 52.0;
        if let Ok(mut v) = seen.get_mut(a.root) {
            v.set_if_neq(if under || far { Visibility::Hidden } else { Visibility::Inherited });
        }
        if far {
            a.at = foe.at;
            continue;
        }
        let jump = foe.at.distance(a.at) > 2.5;
        let k = if jump { 1.0 } else { 1.0 - (-28.0 * dt).exp() };
        let before = a.at;
        a.at = a.at.lerp(foe.at, k);
        let speed = if jump || dt == 0.0 { 0.0 } else { a.at.distance(before) / dt };
        a.walked += if jump { 0.0 } else { a.at.distance(before) };
        a.yaw += turn(a.yaw, foe.yaw) * (1.0 - (-18.0 * dt).exp());
        if jump && !under {
            bits.puff(v3(before, 0.8), [0.1, 0.08, 0.16], 14);
            bits.puff(v3(foe.at, 0.8), [0.1, 0.08, 0.16], 14);
        }
        let want = pose(foe, a.walked, speed, now);
        // Hit, it is knocked where it stands, and the world waits a moment for it.
        let jolt = if still { (now * 90.0 + foe.id as f32).sin() * 0.05 * (1.0 - foe.struck * 8.0).max(0.0) } else { 0.0 };
        let e = 1.0 - (-want.fast * dt).exp();
        a.lift += (want.lift - a.lift) * e;
        a.tip += (want.tip - a.tip) * e;
        for i in 0..6 {
            a.pose[i] = a.pose[i].slerp(want.limbs[i], e);
            if let Ok(mut t) = at.get_mut(a.limbs[i]) {
                t.rotation = a.pose[i];
                t.translation = a.joints[i];
                if i == HEAD || i == LEFT || i == RIGHT {
                    // The head and the arms go with the trunk.
                    t.translation = a.pose[TRUNK] * a.joints[i];
                    t.rotation = a.pose[TRUNK] * a.pose[i];
                }
            }
        }
        if let Ok(mut t) = at.get_mut(a.root) {
            let size = a.scale * if foe.small { 0.65 } else { 1.0 };
            t.translation = v3(a.at, a.lift) + Vec3::new(jolt, 0.0, -jolt);
            t.rotation = Quat::from_rotation_y(a.yaw) * Quat::from_rotation_x(a.tip);
            t.scale = Vec3::new(size, size * want.squash.max(0.02), size);
        }
        let flash = foe.struck < 0.07 && foe.alive();
        if flash != a.white {
            a.white = flash;
            for (e, skin) in &a.skins {
                if let Ok(mut m) = skins.get_mut(*e) {
                    m.0 = if flash { white.clone() } else { skin.clone() };
                }
            }
        }
        // What ails it is seen on it.
        a.glow += dt;
        if a.glow > 0.09 && foe.alive() && !under {
            a.glow = 0.0;
            let high = hash((now * 100.0) as i32, foe.id as i32, 1) * foe.tall();
            let around = v3(a.at, high) + Vec3::new(hash((now * 90.0) as i32, 5, 2) - 0.5, 0.0, hash((now * 80.0) as i32, 6, 3) - 0.5) * foe.wide() * 1.6;
            if foe.burn > 0.0 {
                bits.ember(around);
            }
            if foe.chill > 0.0 {
                bits.push(Bit { at: around, pace: Vec3::Y * -0.3, life: 0.6, size: 0.05, color: [0.6, 0.85, 1.0], fall: 0.2, ..Bit::default() });
            }
            if foe.bleed > 0.0 {
                bits.push(Bit { at: around, pace: Vec3::ZERO, life: 0.6, size: 0.05, color: [0.6, 0.03, 0.04], fall: 6.0, ..Bit::default() });
            }
            if foe.kind == Kind::LateShadow || foe.kind.facts().body == Body::Hole {
                bits.push(Bit { at: around, pace: Vec3::Y * 0.7, life: 0.7, size: 0.10, color: [0.008, 0.008, 0.02], fall: -0.4, ..Bit::default() });
            }
        }
        if foe.burn > 0.0 {
            shines.0.push(Lamp { at: v3(a.at, 1.4), color: [1.0, 0.5, 0.2], power: 0.5, reach: 6.0 });
        }
        if foe.kind == Kind::LanternStag || matches!(foe.kind, Kind::Bellfounder | Kind::SlagHulk | Kind::Candlewight | Kind::EelWisp) {
            let color = if matches!(foe.kind, Kind::LanternStag) { [0.5, 1.0, 0.5] } else if foe.kind == Kind::EelWisp { [0.4, 0.9, 1.0] } else { [1.0, 0.5, 0.2] };
            shines.0.push(Lamp { at: v3(a.at, foe.tall() * 0.9), color, power: if foe.kind.is_lord() { 1.0 } else { 0.35 }, reach: if foe.kind.is_lord() { 12.0 } else { 5.0 } });
        }
    }

    // What flies.
    cast.shots.retain(|id, e| {
        let here = game.shots.iter().any(|s| s.id == *id);
        if !here {
            commands.entity(*e).despawn();
        }
        here
    });
    for s in &game.shots {
        let high = 1.25;
        let spot = v3(s.at, high);
        if let Some(e) = cast.shots.get(&s.id) {
            if let Ok(mut t) = at.get_mut(*e) {
                t.translation = spot;
                if s.missile != Missile::Arrow {
                    t.rotate_local_z(dt * 9.0);
                }
            }
            let hot = rgb(if s.missile == Missile::Coal { Element::Fire } else { s.element });
            if s.missile != Missile::Arrow || s.element != Element::None {
                shines.0.push(Lamp { at: spot, color: hot, power: 0.35, reach: 5.5 });
                bits.push(Bit { at: spot, pace: Vec3::ZERO, life: 0.28, size: 0.07, color: hot, ..Bit::default() });
            }
        } else {
            let baked = cast.baked.entry(format!("{:?}{:?}", s.missile, s.element)).or_insert_with(|| {
                let tip = match s.element {
                    Element::Fire => P::Glow,
                    Element::Frost => P::Blue,
                    Element::Light | Element::Toll => P::Spark,
                    Element::Blood => P::Red,
                    Element::None => P::Iron,
                };
                let m = if s.missile == Missile::Spark || s.missile == Missile::Wisp && !s.theirs { BlockModel::new().shard(tip, [0.0; 3], [0.10, 0.10, 0.20]).shard(P::White, [0.0; 3], [0.05, 0.05, 0.13]) } else { models::shot(s.missile) };
                art.bake(&m, &mut meshes)
            });
            let e = commands.spawn(Transform::from_translation(spot).looking_to(v3(s.way, 0.0), Vec3::Y)).id();
            art.spawn(&mut commands, e, baked);
            cast.shots.insert(s.id, e);
        }
    }

    // What lies there.
    cast.drops.retain(|id, e| {
        let here = game.drops.iter().any(|d| d.id == *id);
        if !here {
            commands.entity(*e).despawn();
        }
        here
    });
    for d in &game.drops {
        let hop = if d.age < 0.4 { (d.age / 0.4 * PI).sin() * 0.7 } else { 0.0 };
        let rare = rarity(&d.loot);
        if let Some(r) = rare {
            let c = RARE[usize::from(r.min(4))];
            let tall = 1.3 + f32::from(r) * 0.5;
            bits.beam(v3(d.at, 0.0), tall, c, 0.10 + 0.05 * f32::from(r));
            if r >= 2 {
                shines.0.push(Lamp { at: v3(d.at, 0.7), color: c, power: 0.3, reach: 4.0 });
            }
        }
        if let Some(e) = cast.drops.get(&d.id) {
            if let Ok(mut t) = at.get_mut(*e) {
                t.translation = v3(d.at, 0.42 + hop + (now * 2.0 + d.id as f32).sin() * 0.05);
                t.rotate_y(dt * 1.6);
            }
        } else {
            let (key, model) = looks(&d.loot);
            let baked = cast.baked.entry(key).or_insert_with(|| model.bake(&mut meshes));
            let e = commands.spawn(Transform::from_translation(v3(d.at, 0.4))).id();
            skin.spawn(&mut commands, e, baked, &art);
            cast.drops.insert(d.id, e);
        }
    }

    match (&game.friend, cast.friend) {
        (Some(f), Some(e)) => {
            let spot = v3(f.at, 1.7 + (now * 3.0).sin() * 0.15);
            if let Ok(mut t) = at.get_mut(e) {
                let way = spot - t.translation;
                if way.length() > 0.02 {
                    t.rotation = Quat::from_rotation_y(f32::atan2(-way.x, -way.z));
                }
                t.translation = spot;
                t.scale = Vec3::new(0.6 + (now * 20.0).sin() * 0.25, 0.6, 0.6);
            }
            shines.0.push(Lamp { at: spot, color: [1.0, 0.95, 0.7], power: 0.5, reach: 8.0 });
        }
        (Some(f), None) => {
            let m = BlockModel::new().shard(P::Spark, [0.0; 3], [0.10, 0.10, 0.24]).cube(P::White, [-0.32, 0.05, 0.0], [0.5, 0.02, 0.32]).cube(P::White, [0.32, 0.05, 0.0], [0.5, 0.02, 0.32]);
            let e = commands.spawn(Transform::from_translation(v3(f.at, 1.7))).id();
            art.spawn(&mut commands, e, &art.bake(&m, &mut meshes));
            cast.friend = Some(e);
        }
        (None, Some(e)) => {
            commands.entity(e).despawn();
            cast.friend = None;
        }
        _ => {}
    }

    // Places that burn, or worse.
    for (i, f) in game.fields.iter().enumerate() {
        let c = rgb(f.element);
        let k = f.left.min(1.0);
        bits.disc(v3(f.at, 0.05), f.radius, c, 0.16 * k);
        bits.ring(v3(f.at, 0.06), f.radius, 0.10, c, 0.6 * k);
        shines.0.push(Lamp { at: v3(f.at, 0.9), color: c, power: 0.7 * k, reach: f.radius * 2.6 + 2.0 });
        let n = (now * 60.0) as i32;
        for j in 0..2 {
            let (a, r) = (hash(n, i as i32, j) * TAU, hash(n, i as i32, j + 7).sqrt() * f.radius);
            let spot = v3(f.at + Vec2::from_angle(a) * r, 0.1);
            if f.element == Element::Fire {
                bits.ember(spot);
            } else {
                bits.push(Bit { at: spot, pace: Vec3::Y * 0.8, life: 0.9, size: 0.06, color: c, fall: -0.3, ..Bit::default() });
            }
        }
    }
}

fn rarity(loot: &Loot) -> Option<u8> {
    match loot {
        Loot::Gold(_) | Loot::Use(_) => None,
        Loot::Book(_) => Some(2),
        Loot::Thing(_, _, traits, named) => Some(if named.is_some() { 4 } else { traits.len().min(3) as u8 }),
    }
}

fn looks(loot: &Loot) -> (String, Shape) {
    let mut s = Shape::default();
    let mut c = Clay::new(0.008, 0.002);
    let key = match loot {
        Loot::Gold(_) => {
            // Coins, thumbed smooth.
            for i in 0..9 {
                let a = i as f32 * 2.4;
                let p = v(a.cos() * 0.07 * (i as f32 / 4.0).min(1.5), -0.27 + (i % 3) as f32 * 0.016, a.sin() * 0.07 * (i as f32 / 4.0).min(1.5));
                s.tube(&[(p, 0.045), (p + v(0.004, 0.012, 0.003), 0.045)], 8, Stain(0x9a_70_26, 0.30));
            }
            "gold".to_string()
        }
        Loot::Use(u) => {
            use crate::data::gear::Use;
            let ink = match u {
                Use::Tonic => 0x6e_16_14,
                Use::Cordial => 0x24_48_62,
                Use::Oil | Use::Firepot => 0x7a_48_14,
                Use::Bread => 0x6e_50_2e,
                Use::Bellcord => 0x5a_1a_1a,
                Use::Saltbag => 0x86_82_78,
                Use::Whistle => 0x56_58_5e,
            };
            c.lathe(v(0.0, -0.12, 0.0), &[(0.0, 0.060), (0.04, 0.085), (0.13, 0.078), (0.17, 0.030), (0.22, 0.028)], 1.0, Stain(ink, 0.25)).lathe(v(0.0, 0.10, 0.0), &[(0.0, 0.022), (0.045, 0.026)], 1.0, steel::HAFT);
            c.fire(0.0105, &mut s);
            s.tube(&[(v(-0.03, 0.055, 0.0), 0.034), (v(0.03, 0.055, 0.0), 0.034)], 6, steel::ROPE);
            format!("{u:?}")
        }
        Loot::Book(_) => {
            c.slab(Vec3::ZERO, v(0.15, 0.20, 0.045), 0.012, Quat::IDENTITY, Stain(0x30_1c_2c, 0.44)).slab(v(0.16, 0.0, 0.0), v(0.05, 0.18, 0.030), 0.004, Quat::IDENTITY, Stain(0x6e_64_50, 0.4));
            c.fire(0.0125, &mut s);
            s.chain(v(-0.15, 0.10, -0.05), v(0.17, 0.10, -0.05), 0.0, steel::IRON).chain(v(-0.15, -0.10, -0.05), v(0.17, -0.10, -0.05), 0.0, steel::IRON);
            s.ember(v(0.0, 0.0, -0.055), 0.016, 0x9a_60_c0);
            "book".into()
        }
        Loot::Thing(What::Arm(w), ..) => {
            s = steel::weapon(*w).moved(Transform::from_scale(Vec3::splat(0.8)));
            format!("{w:?}")
        }
        Loot::Thing(What::Worn(slot), ..) => {
            if *slot as usize == 0 {
                s = steel::shield();
            } else {
                // Folded, and tied with string.
                let ink = [0x2c_1d_15, 0x22_22_2e, 0x3a_3a_42, 0x2c_1d_15, 0x34_28_1e][*slot as usize % 5];
                c.slab(Vec3::ZERO, v(0.17, 0.055, 0.12), 0.04, Quat::IDENTITY, Stain(ink, 0.4)).slab(v(0.01, 0.07, 0.0), v(0.15, 0.035, 0.105), 0.03, Quat::from_rotation_y(0.2), Stain(ink, 0.5));
                c.fire(0.014, &mut s);
                s.tube(&[(v(-0.02, 0.10, -0.125), 0.009), (v(-0.02, 0.112, 0.125), 0.009)], 4, steel::ROPE);
            }
            format!("{slot:?}")
        }
        Loot::Thing(What::Charm(_), ..) => {
            let ring: Vec<_> = (0..=10).map(|i| { let a = i as f32 / 10.0 * TAU; (v(a.cos() * 0.085, a.sin() * 0.085, 0.0), 0.015) }).collect();
            s.tube(&ring, 5, steel::BRONZE);
            s.tube(&[(v(0.0, 0.05, 0.0), 0.012), (v(0.0, -0.02, 0.0), 0.030), (v(0.0, -0.05, 0.0), 0.006)], 6, steel::BONE);
            s.chain(v(0.0, 0.09, 0.0), v(0.0, 0.28, 0.0), 0.0, steel::IRON);
            "charm".into()
        }
    };
    (key, s)
}

// ---- bits --------------------------------------------------------------------------------

#[derive(Clone, Copy)]
pub struct Bit {
    pub at: Vec3,
    pub pace: Vec3,
    pub age: f32,
    pub life: f32,
    pub size: f32,
    pub color: [f32; 3],
    /// Metres a second, each second: down.
    pub fall: f32,
    pub grow: f32,
}

impl Default for Bit {
    fn default() -> Self {
        Self { at: Vec3::ZERO, pace: Vec3::ZERO, age: 0.0, life: 1.0, size: 0.05, color: [1.0; 3], fall: 0.0, grow: 0.0 }
    }
}

struct Wave {
    at: Vec3,
    radius: f32,
    color: [f32; 3],
    age: f32,
}

type Corner = (Vec3, [f32; 4]);

/// Everything small and brief, drawn as two meshes made again each frame: one of solid
/// bits and one of light laid over the world.
#[derive(Resource)]
pub struct Bits {
    all: Vec<Bit>,
    waves: Vec<Wave>,
    light: Vec<Corner>,
    rng: Rng,
    /// Points of a blade's way through the air, as pairs, with their ages.
    pub trail: Vec<(Vec3, Vec3, f32)>,
    pub trail_color: [f32; 3],
    /// How far a trail is from fading, for those that end.
    dust: f32,
}

impl Default for Bits {
    fn default() -> Self {
        Self { all: Vec::new(), waves: Vec::new(), light: Vec::new(), rng: Rng::new(7), trail: Vec::new(), trail_color: [1.0; 3], dust: 0.0 }
    }
}

impl Bits {
    pub fn push(&mut self, bit: Bit) {
        if self.all.len() < 900 {
            self.all.push(bit);
        }
    }
    fn way(&mut self) -> Vec3 {
        Vec3::new(self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0)).normalize_or(Vec3::Y)
    }
    pub fn ember(&mut self, at: Vec3) {
        let k = self.rng.range(0.0, 1.0);
        let pace = Vec3::new(self.rng.range(-0.4, 0.4), self.rng.range(0.8, 2.2), self.rng.range(-0.4, 0.4));
        self.push(Bit { at, pace, life: 0.35 + k * 0.5, size: 0.05 + k * 0.08, color: [1.0, 0.35 + k * 0.4, 0.08], fall: -1.2, ..Bit::default() });
    }
    pub fn puff(&mut self, at: Vec3, color: [f32; 3], many: u32) {
        for _ in 0..many {
            let way = self.way();
            let life = self.rng.range(0.3, 0.8);
            self.push(Bit { at: at + way * 0.3, pace: way * 1.6, life, size: 0.12, color, fall: -0.4, grow: 0.1, ..Bit::default() });
        }
    }
    fn chips(&mut self, at: Vec3, from: Vec2, element: Element, many: u8) {
        for i in 0..many {
            let way = self.way();
            let pace = (way + v3(from, 0.0) * 0.8 + Vec3::Y * 0.5) * self.rng.range(1.5, 5.0);
            let c = rgb(element);
            let color = if element == Element::None && i % 3 != 0 { [0.42, 0.38, 0.34] } else { c };
            let life = self.rng.range(0.25, 0.75);
            let size = self.rng.range(0.025, 0.075);
            self.push(Bit { at: at + way * 0.12, pace, life, size, color, fall: if element == Element::Fire { 2.0 } else { 9.0 }, ..Bit::default() });
        }
    }
    pub fn quad(&mut self, p: [Corner; 4]) {
        for i in [0, 1, 2, 0, 2, 3] {
            self.light.push(p[i]);
        }
    }
    pub fn ring(&mut self, at: Vec3, radius: f32, thick: f32, c: [f32; 3], a: f32) {
        let n = 28;
        let ink = [c[0], c[1], c[2], a];
        for i in 0..n {
            let (u, v) = (Vec2::from_angle(i as f32 / n as f32 * TAU), Vec2::from_angle((i + 1) as f32 / n as f32 * TAU));
            let (r0, r1) = ((radius - thick).max(0.0), radius);
            self.quad([(at + v3(u * r0, 0.0), ink), (at + v3(v * r0, 0.0), ink), (at + v3(v * r1, 0.0), ink), (at + v3(u * r1, 0.0), ink)]);
        }
    }
    fn disc(&mut self, at: Vec3, radius: f32, c: [f32; 3], a: f32) {
        let n = 20;
        for i in 0..n {
            let (u, v) = (Vec2::from_angle(i as f32 / n as f32 * TAU), Vec2::from_angle((i + 1) as f32 / n as f32 * TAU));
            for p in [Vec2::ZERO, v, u] {
                self.light.push((at + v3(p * radius, 0.0), [c[0], c[1], c[2], a]));
            }
        }
    }
    fn beam(&mut self, at: Vec3, tall: f32, c: [f32; 3], wide: f32) {
        for turn in [0.0f32, PI / 2.0] {
            let side = Vec3::new(turn.cos(), 0.0, turn.sin()) * wide;
            let (low, high) = ([c[0], c[1], c[2], 0.55], [c[0], c[1], c[2], 0.0]);
            self.quad([(at - side, low), (at + side, low), (at + side + Vec3::Y * tall, high), (at - side + Vec3::Y * tall, high)]);
        }
    }
}

#[derive(Component)]
pub struct BitMesh(bool);

pub fn set_up(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    beings::begin();
    commands.insert_resource(Flesh(materials.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 0.62, reflectance: 0.28, ..default() })));
    for light in [false, true] {
        let material = materials.add(StandardMaterial { base_color: Color::WHITE, unlit: true, alpha_mode: if light { AlphaMode::Add } else { AlphaMode::Opaque }, cull_mode: None, double_sided: true, ..default() });
        commands.spawn((BitMesh(light), Mesh3d(meshes.add(MeshBuilder::default().build())), MeshMaterial3d(material), Transform::IDENTITY, NoFrustumCulling, NotShadowCaster, NotShadowReceiver));
    }
}

#[allow(clippy::too_many_arguments)]
pub fn bits(time: Res<Time>, play: Res<Play>, eye: Res<Eye>, mut bits: ResMut<Bits>, mut shines: ResMut<Shines>, holders: Query<(&BitMesh, &Mesh3d)>, mut meshes: ResMut<Assets<Mesh>>) {
    let b = &mut *bits;
    let dt = time.delta_secs();
    for fx in &play.fx {
        match fx {
            Fx::Chips { at, high, element, many, from } => b.chips(v3(*at, *high), *from, *element, *many),
            Fx::Harm { at, high, great, element, .. } => {
                shines.0.push(Lamp { at: v3(*at, high * 0.7), color: rgb(*element), power: if *great { 1.6 } else { 0.7 }, reach: 5.0 });
                let c = rgb(*element);
                let spot = v3(*at, high * 0.62);
                let to = (eye.at - spot).normalize_or_zero();
                // A star where it landed.
                let size = if *great { 0.75 } else { 0.42 };
                b.push(Bit { at: spot + to * 0.5, pace: Vec3::ZERO, life: 0.08, size, color: [c[0], c[1], c[2]], ..Bit::default() });
            }
            Fx::Wave { at, radius, element } => b.waves.push(Wave { at: v3(*at, 0.08), radius: *radius, color: rgb(*element), age: 0.0 }),
            Fx::Enter => {
                b.all.clear();
                b.waves.clear();
                b.trail.clear();
            }
            _ => {}
        }
    }
    // The air of the place: dust in the lamp, ash, snow of salt.
    if let Some(floor) = play.floor() {
        b.dust += dt * 22.0;
        while b.dust > 1.0 {
            b.dust -= 1.0;
            let at = eye.at + Vec3::new(b.rng.range(-7.0, 7.0), b.rng.range(-1.6, 2.6), b.rng.range(-7.0, 7.0));
            let (color, fall, size) = if floor.number == 0 { ([0.75, 0.62, 0.35], 0.02, 0.016) } else {
                match REGIONS[floor.region].layout {
                    Layout::Foundry => ([1.0, 0.42, 0.12], -0.25, 0.022),
                    Layout::Naves => ([0.9, 0.92, 1.0], 0.12, 0.022),
                    Layout::Wood => ([0.4, 0.95, 0.7], -0.02, 0.022),
                    Layout::Halls => ([0.25, 0.5, 0.5], 0.3, 0.018),
                    Layout::Islands => ([0.5, 0.5, 0.75], -0.10, 0.03),
                    _ => ([0.42, 0.36, 0.28], 0.03, 0.014),
                }
            };
            let pace = Vec3::new(b.rng.range(-0.2, 0.2), b.rng.range(-0.15, 0.1), b.rng.range(-0.2, 0.2));
            let life = b.rng.range(2.0, 4.5);
            b.push(Bit { at, pace, life, size, color, fall, ..Bit::default() });
        }
    }
    let slow = if play.game.as_ref().is_some_and(|g| g.hitstop > 0.0) { 0.15 } else { 1.0 };
    let dt = dt * slow;
    for bit in &mut b.all {
        bit.age += dt;
        bit.pace.y -= bit.fall * dt;
        bit.at += bit.pace * dt;
        if bit.at.y < 0.02 && bit.fall > 1.0 {
            (bit.at.y, bit.pace) = (0.02, bit.pace * 0.4);
            bit.pace.y = bit.pace.y.abs() * 0.4;
        }
    }
    b.all.retain(|bit| bit.age < bit.life);
    let mut waves = std::mem::take(&mut b.waves);
    for w in &mut waves {
        w.age += dt;
        let t = w.age / 0.5;
        let out = 1.0 - (1.0 - t).powi(2);
        b.ring(w.at, w.radius * out, 0.35 + 0.5 * (1.0 - t), w.color, 0.75 * (1.0 - t));
        b.ring(w.at + Vec3::Y * 0.3, w.radius * out * 0.94, 0.12, w.color, 0.4 * (1.0 - t));
    }
    waves.retain(|w| w.age < 0.5);
    b.waves = waves;
    // The way a blade went.
    let c = b.trail_color;
    for p in &mut b.trail {
        p.2 += dt;
    }
    b.trail.retain(|p| p.2 < 0.13);
    let trail = b.trail.clone();
    for w in trail.windows(2) {
        let a = |age: f32| ((1.0 - age / 0.13) * 0.62).max(0.0);
        let (p, q) = (w[0], w[1]);
        if p.0.distance(q.0) > 0.6 {
            continue;
        }
        b.quad([(p.1, [c[0], c[1], c[2], 0.0]), (q.1, [c[0], c[1], c[2], 0.0]), (q.0, [c[0], c[1], c[2], a(q.2)]), (p.0, [c[0], c[1], c[2], a(p.2)])]);
    }

    let (right, up) = (eye.turn * Vec3::X, eye.turn * Vec3::Y);
    for (kind, mesh) in &holders {
        let Some(mesh) = meshes.get_mut(&mesh.0) else { continue };
        let (mut positions, mut colors) = (Vec::new(), Vec::new());
        if kind.0 {
            for (p, c) in &b.light {
                positions.push(p.to_array());
                colors.push([srgb_to_linear(c[0]), srgb_to_linear(c[1]), srgb_to_linear(c[2]), c[3]]);
            }
        } else {
            for bit in &b.all {
                let left = 1.0 - bit.age / bit.life;
                let half = (bit.size + bit.grow * bit.age) * left.sqrt() * 0.5;
                let (r, u) = (right * half, up * half);
                let c = [srgb_to_linear(bit.color[0]), srgb_to_linear(bit.color[1]), srgb_to_linear(bit.color[2]), 1.0];
                for p in [-r - u, r - u, r + u, -r - u, r + u, -r + u] {
                    positions.push((bit.at + p).to_array());
                    colors.push(c);
                }
            }
        }
        if positions.is_empty() {
            // A mesh cannot have nothing in it.
            positions = vec![[0.0, -99.0, 0.0]; 3];
            colors = vec![[0.0; 4]; 3];
        }
        let n = positions.len();
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; n]);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; n]);
    }
    b.light.clear();
}
