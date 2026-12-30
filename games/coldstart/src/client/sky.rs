//! The eye, and the dark it looks into: an ember where the sun was, fog, and what little light there
//! is of either.

use super::Play;
use crate::sim::body::look;
use bevy::{light::{CascadeShadowConfigBuilder, NotShadowCaster}, post_process::bloom::{Bloom, BloomCompositeMode, BloomPrefilter}, prelude::*};
use oz_core::{noise::{fbm, hash3}, rng::Rng};
use oz_engine::{art::MeshBuilder, eye::WorldEye, lod::AsItIs, pace::Worth, retro::Retro};
use std::f32::consts::TAU;

/// Where the world is looked at from.
#[derive(Resource)]
pub struct Eye {
    pub at: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub fov: f32,
    /// How far one sees before the fog has everything.
    pub far: f32,
    pub turn: Quat,
}

impl Default for Eye {
    fn default() -> Self {
        Self { at: Vec3::Y * 2.0, yaw: 0.0, pitch: 0.0, roll: 0.0, fov: 72.0, far: 120.0, turn: Quat::IDENTITY }
    }
}

impl Eye {
    pub fn dir(&self) -> Vec3 {
        look(self.yaw, self.pitch)
    }
    /// Where a place is in the picture, from 0 to 1 across and down, if it is ahead.
    pub fn on_screen(&self, at: Vec3, aspect: f32) -> Option<Vec2> {
        let p = self.turn.inverse() * (at - self.at);
        if p.z > -0.1 {
            return None;
        }
        let t = (self.fov.to_radians() / 2.0).tan();
        Some(Vec2::new(p.x / -p.z / (t * aspect) * 0.5 + 0.5, 0.5 - p.y / -p.z / t * 0.5))
    }
}

/// What was the sun.
#[derive(Component)]
pub struct Ember;
/// The lamp on somebody's head.
#[derive(Component)]
pub struct HeadLamp;
/// The dome everything is under.
#[derive(Component)]
pub struct Dome;

/// The ember as it is seen.
#[derive(Component)]
pub struct Sun;

/// Where the ember hangs: low, and it does not move.
pub const EMBER: Vec3 = Vec3::new(-0.62, 0.20, -0.76);
/// Metres to the dome.
const DOME: f32 = 300.0;

pub fn set_up(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    commands.insert_resource(GlobalAmbientLight { color: Color::srgb(0.5, 0.6, 0.9), brightness: 40.0, ..default() });
    commands.spawn((
        Ember, DirectionalLight { color: Color::srgb(1.0, 0.50, 0.26), illuminance: 0.0, shadow_maps_enabled: false, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 2, maximum_distance: 70.0, first_cascade_far_bound: 16.0, ..default() }.build(), Transform::from_translation(EMBER + Vec3::Y * 0.42).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        WorldEye { rows: 0, detail: std::env::var("COLDSTART_DETAIL").ok().and_then(|d| d.parse().ok()) }, bevy::camera::Hdr, Projection::Perspective(PerspectiveProjection { fov: 1.2, near: 0.03, far: 380.0, ..default() }),
        Bloom { intensity: 0.24, low_frequency_boost: 0.5, high_pass_frequency: 0.8, prefilter: BloomPrefilter { threshold: 1.1, threshold_softness: 0.4 }, composite_mode: BloomCompositeMode::Additive, ..Bloom::NATURAL },
        Retro { levels: 255.0, strength: 0.0, grain: 0.018, ..default() }, DistanceFog { color: Color::BLACK, falloff: FogFalloff::Linear { start: 4.0, end: 120.0 }, ..default() }, Transform::default(),
    )).with_children(|eye| {
        eye.spawn((HeadLamp, SpotLight { intensity: 0.0, range: 46.0, radius: 0.0, inner_angle: 0.05, outer_angle: 0.62, color: Color::srgb(1.0, 0.9, 0.72), shadow_maps_enabled: false, shadow_depth_bias: 0.05, ..default() }, Transform::from_xyz(0.10, 0.12, -0.62)));
    });
    let sky = materials.add(StandardMaterial { base_color: Color::WHITE, unlit: true, fog_enabled: false, cull_mode: None, ..default() });
    commands.spawn((Dome, Mesh3d(meshes.add(dome())), MeshMaterial3d(sky), AsItIs, NotShadowCaster, Transform::default()));
    let red = materials.add(StandardMaterial { base_color: Color::linear_rgb(1.9, 3.9, 0.8), unlit: true, fog_enabled: false, cull_mode: None, alpha_mode: AlphaMode::Add, ..default() });
    commands.spawn((Dome, Sun, Mesh3d(meshes.add(ember())), MeshMaterial3d(red), AsItIs, NotShadowCaster, Transform::default()));
}

/// The colour of the far away, and of the sky over it, for how much of the grey there is (0 at
/// night, 1 in the grey hours).
pub fn haze(grey: f32) -> LinearRgba {
    let (night, day) = (Vec3::new(0.0075, 0.011, 0.020), Vec3::new(0.075, 0.066, 0.088));
    let c = night.lerp(day, grey);
    LinearRgba::rgb(c.x, c.y, c.z)
}

/// Stars, the ember in its haze, and cloud across it. In white: the material dims it.
fn dome() -> Mesh {
    let mut m = MeshBuilder::default();
    let mut face = |a: Vec3, b: Vec3, c: Vec3, tint: &dyn Fn(Vec3) -> (oz_core::model::Paint, f32)| {
        for p in [a, b, c] {
            let (paint, t) = tint(p);
            m.corner(p * DOME, -p, paint, t);
        }
    };
    use oz_core::model::Paint as P;
    let ember = EMBER.normalize();
    let (across, up) = (48, 14);
    let at = |i: usize, k: usize| { let (a, e) = (i as f32 / across as f32 * TAU, (k as f32 / up as f32).powf(1.4) * 1.5 - 0.06); Vec3::new(a.cos() * e.cos(), e.sin(), a.sin() * e.cos()) };
    let sky = |p: Vec3| {
        let near = p.dot(ember).max(0.0);
        let cloud = 0.65 + 0.35 * fbm(3, p.x / (p.y + 0.35) * 1.6, p.z / (p.y + 0.35) * 1.6, 4);
        (P::White, (0.030 * (1.0 - p.y).max(0.0).powi(5) + 0.0035 + 0.05 * near.powi(24)) * cloud)
    };
    for k in 0..up {
        for i in 0..across {
            let (a, b, c, d) = (at(i, k), at(i + 1, k), at(i + 1, k + 1), at(i, k + 1));
            face(a, b, c, &sky);
            face(a, c, d, &sky);
        }
    }
    let mut rng = Rng::new(41);
    for i in 0..520 {
        let p = Vec3::new(rng.range(-1.0, 1.0), rng.range(0.10, 1.0), rng.range(-1.0, 1.0)).normalize();
        if p.dot(ember) > 0.93 {
            continue;
        }
        let s = 0.0016 + 0.0022 * hash3(i, 1, 1).powi(4);
        let (u, v) = (p.any_orthonormal_vector() * s, p.cross(p.any_orthonormal_vector()) * s);
        let tint = |_: Vec3| (if i % 5 == 0 { P::Aether } else { P::White }, 0.15 + 0.9 * hash3(i, 2, 2).powi(3));
        let q = p * 0.98;
        face(q - u, q + v, q + u, &tint);
        face(q - u, q + u, q - v, &tint);
    }
    m.build()
}

/// The ember, and the red round it: laid over the sky as light.
fn ember() -> Mesh {
    use oz_core::model::Paint;
    let mut m = MeshBuilder::default();
    let ember = EMBER.normalize();
    let side = ember.cross(Vec3::Y).normalize();
    let high = side.cross(ember);
    /// Rings from the middle out: how wide, and how bright on that edge.
    const RINGS: [(f32, f32); 10] = [(0.0, 0.40), (0.015, 0.40), (0.030, 0.38), (0.045, 0.36), (0.058, 0.33), (0.066, 0.26), (0.070, 0.055), (0.12, 0.026), (0.22, 0.009), (0.42, 0.0)];
    const SIDES: usize = 48;
    for w in RINGS.windows(2) {
        for i in 0..SIDES {
            let at = |(r, t): (f32, f32), i: usize| {
                let a = i as f32 / SIDES as f32 * TAU;
                let p = (ember + (side * a.cos() + high * a.sin()) * r).normalize();
                // Its face is crusted over: darker lands on what still glows.
                let crust = if r < 0.069 { 0.55 + 0.9 * fbm(9, a.cos() * r * 40.0, a.sin() * r * 40.0, 3) } else { 1.0 };
                (p * DOME * 0.97, t * crust)
            };
            let (a, b, c, d) = (at(w[0], i), at(w[1], i), at(w[1], i + 1), at(w[0], i + 1));
            for (p, t) in [a, b, c, a, c, d] {
                m.corner(p, -p.normalize(), Paint::Red, t * 1.9);
            }
        }
    }
    m.build()
}

/// Puts the camera where the eye is, and the weather round it.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn see(
    play: Res<Play>, worth: Res<Worth>, mut eye: ResMut<Eye>, mut ambient: ResMut<GlobalAmbientLight>,
    mut cameras: Query<(&mut Transform, &mut Projection, &mut DistanceFog, &mut Camera), With<WorldEye>>,
    mut ember: Query<&mut DirectionalLight, With<Ember>>, mut lamp: Query<&mut SpotLight, With<HeadLamp>>, mut dome: Query<&mut Transform, (With<Dome>, Without<WorldEye>)>,
    skies: Query<&MeshMaterial3d<StandardMaterial>, (With<Dome>, Without<Sun>)>, mut materials: ResMut<Assets<StandardMaterial>>,
) {
    eye.turn = Quat::from_euler(EulerRot::YXZ, eye.yaw, eye.pitch, eye.roll);
    let grey = play.grey;
    let base = haze(grey);
    let far = eye.far;
    if let Ok((mut at, mut lens, mut fog, mut camera)) = cameras.single_mut() {
        *at = Transform::from_translation(eye.at).with_rotation(eye.turn);
        if let Projection::Perspective(p) = &mut *lens {
            p.fov = eye.fov.to_radians();
        }
        fog.color = Color::LinearRgba(base);
        fog.falloff = FogFalloff::Linear { start: 3.0, end: far };
        fog.directional_light_color = Color::srgba(1.0, 0.3, 0.12, 0.35 * grey);
        fog.directional_light_exponent = 14.0;
        camera.clear_color = ClearColorConfig::Custom(Color::LinearRgba(base));
    }
    ambient.color = Color::srgb(0.62, 0.68, 1.0);
    ambient.brightness = 34.0 + 230.0 * grey + play.night_eyes * 30.0;
    if let Ok(mut light) = ember.single_mut() {
        light.illuminance = 2600.0 * grey;
        light.shadow_maps_enabled = worth.moon_shadows() && grey > 0.05;
    }
    if let Ok(mut l) = lamp.single_mut() {
        l.intensity = 1_500_000.0 * play.head_lamp;
        l.shadow_maps_enabled = worth.lamp_shadows() && play.head_lamp > 0.05;
    }
    for mut d in &mut dome {
        d.translation = eye.at;
    }
    if let Some(mut m) = skies.single().ok().and_then(|m| materials.get_mut(&m.0)) {
        let k = 0.35 + 0.65 * grey;
        m.base_color = Color::linear_rgb(k * 1.5, k * 1.35, k * 1.6);
    }
}
