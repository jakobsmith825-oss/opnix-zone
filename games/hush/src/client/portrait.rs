//! One's own figure, turning in the light of a page: what is worn and held, and the face that
//! was chosen in the mirror. It is looked at by an eye of its own, and only while a page asks.

use super::{
    Play,
    actors::Flesh,
    beings::{self, Outfit},
    eye::WorldEye,
    options::Options,
    puppet::{self, CHEST, HEAD, HEM, HEM2, HIPS, Hide, NECK, Pose, Puppet, WAIST},
    screen::Sheet,
};
use crate::{data::foes::Body, sim::save::Save};
use bevy::{
    core_pipeline::tonemapping::Tonemapping, prelude::*,
    render::{camera::RenderTarget, mesh::skinning::SkinnedMeshInverseBindposes, view::RenderLayers},
};
use oz_client::{art::Art, retro::Retro};
use oz_input::hands::{Bind, Devices};
use std::sync::{Arc, Mutex};

const LAYER: usize = 1;
/// It stands far under everything, where no lamp of the world comes.
const AT: Vec3 = Vec3::new(0.0, -500.0, 0.0);

/// A page wants the figure here.
#[derive(Clone)]
pub struct Figure {
    /// Where on the sheet: left, top, width, height.
    pub at: [i32; 4],
    pub who: Outfit,
    /// Only the face.
    pub near: bool,
}

#[derive(Component)]
pub struct Glass;
#[derive(Component)]
pub struct PortraitEye;

/// Whatever belongs to the figure, so that nobody else hides it or puts it in the world.
#[derive(Component)]
pub struct Sitter;

type Slot = Arc<Mutex<Option<beings::Rig>>>;

#[derive(Resource, Default)]
pub struct Portrait {
    image: Handle<Image>,
    doll: Option<(Outfit, Puppet)>,
    hide: Option<Hide>,
    /// One at a time: whoever turns a knob quickly wants the last of them, not every one.
    making: Option<(Outfit, Slot)>,
    turned: f32,
    pushed: f32,
    idle: f32,
    near: f32,
}

pub fn set_up(mut commands: Commands, mut portrait: ResMut<Portrait>, mut images: ResMut<Assets<Image>>) {
    portrait.image = images.add(oz_client::view::target_image(120, 200));
    let layer = RenderLayers::layer(LAYER);
    commands.spawn((
        PortraitEye, Camera3d::default(), Camera { target: RenderTarget::Image(portrait.image.clone().into()), order: -1, is_active: false, clear_color: ClearColorConfig::Custom(Color::srgb(0.030, 0.027, 0.036)), ..default() },
        Projection::Perspective(PerspectiveProjection { fov: 0.5, near: 0.05, far: 20.0, ..default() }), Msaa::Off, Tonemapping::Reinhard, Retro::default(), Transform::default(), layer.clone(),
    ));
    // Warm from one side, cold from behind, and enough in front to see by.
    for (at, color, power) in [(Vec3::new(-1.1, 2.1, -1.7), Color::srgb(1.0, 0.76, 0.50), 620_000.0), (Vec3::new(1.5, 2.2, 1.2), Color::srgb(0.45, 0.62, 1.0), 520_000.0), (Vec3::new(0.9, 1.3, -2.3), Color::srgb(0.86, 0.86, 1.0), 330_000.0)] {
        commands.spawn((PointLight { intensity: power, color, range: 9.0, radius: 0.0, shadows_enabled: false, ..default() }, Transform::from_translation(AT + at), layer.clone()));
    }
    commands.spawn((Glass, ImageNode::new(portrait.image.clone()), Node { position_type: PositionType::Absolute, ..default() }, GlobalZIndex(11), Visibility::Hidden));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sit(
    mut commands: Commands, time: Res<Time>, sheet: Res<Sheet>, play: Res<Play>, o: Res<Options>, d: Res<Devices>, art: Res<Art>, skin: Res<Flesh>, windows: Query<&Window>, mut portrait: ResMut<Portrait>,
    (mut meshes, mut bones, mut images): (ResMut<Assets<Mesh>>, ResMut<Assets<SkinnedMeshInverseBindposes>>, ResMut<Assets<Image>>),
    mut glass: Query<(&mut Node, &mut Visibility), With<Glass>>, mut eye: Query<(&mut Camera, &mut Transform, &mut Retro), (With<PortraitEye>, Without<WorldEye>)>, world: Query<&Retro, (With<WorldEye>, Without<PortraitEye>)>, mut at: Query<&mut Transform, Without<PortraitEye>>,
) {
    let p = &mut *portrait;
    let (Ok((mut node, mut seen)), Ok((mut camera, mut place, mut retro)), Ok(window)) = (glass.single_mut(), eye.single_mut(), windows.single()) else { return };
    let (dt, now) = (time.delta_secs(), time.elapsed_secs());
    let Some(figure) = sheet.figure.clone().filter(|_| play.black <= 0.5) else {
        seen.set_if_neq(Visibility::Hidden);
        camera.is_active = false;
        p.idle += dt;
        if p.idle > 20.0 && let Some((_, doll)) = p.doll.take() {
            commands.entity(doll.root).despawn();
            p.hide = None;
        }
        return;
    };
    if p.idle > 0.0 {
        (p.turned, p.pushed, p.near) = (0.0, 0.0, f32::from(u8::from(figure.near)));
    }
    p.idle = 0.0;

    // Sculpted out of the way; until it is done the old one stands there.
    let made = p.making.as_ref().and_then(|(fit, slot)| slot.lock().ok().and_then(|mut s| s.take()).map(|rig| (*fit, rig)));
    if let Some((fit, rig)) = made {
        p.making = None;
        let hide = puppet::hide(&rig, Body::Man, &mut meshes, &mut bones);
        let mut doll = Puppet::new(&mut commands, &hide, &skin, &art);
        commands.entity(doll.root).insert((Visibility::Inherited, Transform::from_translation(AT).with_scale(Vec3::splat(doll.scale))));
        for (e, _) in &doll.skins {
            commands.entity(*e).insert((Sitter, super::lod::AsItIs, RenderLayers::layer(LAYER), bevy::render::view::NoFrustumCulling, bevy::pbr::NotShadowCaster));
        }
        if let Some((_, old)) = p.doll.take() {
            doll.like(&old);
            commands.entity(old.root).despawn();
        }
        (p.doll, p.hide) = (Some((fit, doll)), Some(hide));
    }
    if p.making.is_none() && p.doll.as_ref().is_none_or(|(fit, _)| *fit != figure.who) {
        let slot = Slot::default();
        let (fit, to) = (figure.who, slot.clone());
        std::thread::spawn(move || {
            let rig = beings::delver(&fit);
            if let Ok(mut to) = to.lock() {
                *to = Some(rig);
            }
        });
        p.making = Some((fit, slot));
    }

    // Where it is on the glass, in whole pixels of the world's own size.
    let size = sheet.size.max(1);
    let scale = window.scale_factor();
    let [x, y, w, h] = figure.at.map(|n| (n * size) as f32 / scale);
    let want = Node { position_type: PositionType::Absolute, left: Val::Px(x), top: Val::Px(y), width: Val::Px(w), height: Val::Px(h), ..default() };
    node.set_if_neq(want);
    seen.set_if_neq(if p.doll.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    camera.is_active = true;
    let tall = window.physical_height().max(1);
    let each = (tall as f32 / if o.rows() == 0 { tall } else { o.rows().min(tall) } as f32).round().max(1.0);
    let pixels = UVec2::new(((figure.at[2] * size) as f32 / each).ceil() as u32, ((figure.at[3] * size) as f32 / each).ceil() as u32).max(UVec2::splat(8));
    if images.get(&p.image).is_some_and(|i| i.size() != pixels) && let Some(image) = images.get_mut(&p.image) {
        image.resize(bevy::render::render_resource::Extent3d { width: pixels.x, height: pixels.y, depth_or_array_layers: 1 });
    }
    if let Ok(world) = world.single() {
        *retro = world.clone();
        (retro.shadows, retro.highlights) = (Vec3::ONE, Vec3::ONE);
    }

    // It turns by itself, and can be turned: with the other stick, or by dragging.
    let push = o.sticks(&d).1.x * 2.6 * dt + if d.down(Bind::Mouse(MouseButton::Right)) { d.mouse.x * 0.012 } else { 0.0 };
    if push.abs() > 0.0005 {
        p.pushed = 2.5;
        p.turned += push;
    }
    p.pushed -= dt;
    let k = 1.0 - (-7.0 * dt).exp();
    p.near += (f32::from(u8::from(figure.near)) - p.near) * k;
    if p.pushed <= 0.0 {
        if figure.near {
            // Side to side, as one looks at oneself.
            let to = (now * 0.55).sin() * 0.75;
            let gap = (to - p.turned + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            p.turned += gap * (1.0 - (-2.4 * dt).exp());
        } else {
            // Enough to see round the side of everything.
            let to = 0.15 + (now * 0.42).sin() * 0.62;
            let gap = (to - p.turned + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            p.turned += gap * (1.0 - (-1.8 * dt).exp());
        }
    }
    // `HUSH_TURN`: held still, for a picture.
    static HELD: std::sync::LazyLock<Option<f32>> = std::sync::LazyLock::new(|| std::env::var("HUSH_TURN").ok().and_then(|t| t.parse().ok()));
    p.turned = HELD.unwrap_or(p.turned);
    let Some((fit, doll)) = &mut p.doll else { return };
    let breath = (now * 1.7).sin();
    let mut want = Pose::default();
    want.set(HIPS, 0.0, 0.0, (now * 0.6).sin() * 0.02);
    want.set(WAIST, -0.03, 0.0, (now * 0.6).sin() * -0.03);
    want.set(CHEST, -0.03 + breath * 0.022, 0.0, 0.0);
    want.set(NECK, 0.03, 0.0, 0.0);
    want.set(HEAD, 0.03 + (now * 0.43).sin() * 0.03, (now * 0.37).sin() * 0.10 * (1.0 - p.near), 0.0);
    // What is held is held out to be seen.
    want.arm(0, if fit.off.is_none() { 0.55 } else { 0.42 } + breath * 0.02, 0.0, -0.20, 0.85, 0.0);
    want.arm(1, 0.38 + breath * 0.02, 0.0, 0.24, 1.05, 0.0);
    want.leg(0, 0.02, 0.05, -0.07);
    want.leg(1, 0.05, 0.10, 0.09);
    want.set(HEM, (now * 1.1).sin() * 0.03, 0.0, 0.0);
    want.set(HEM2, (now * 1.1 - 0.8).sin() * 0.04, 0.0, 0.0);
    want.fast = 9.0;
    doll.drive(&want, dt, |e, to, turn| {
        if let Ok(mut t) = at.get_mut(e) {
            *t = Transform::from_translation(to).with_rotation(turn);
        }
    });
    if let Ok(mut t) = at.get_mut(doll.root) {
        *t = Transform::from_translation(AT).with_rotation(Quat::from_rotation_y(p.turned)).with_scale(Vec3::splat(doll.scale));
    }
    let aspect = pixels.x as f32 / pixels.y as f32;
    // All of them, with what they carry, whichever way the glass is longer.
    let half = 0.25f32.tan();
    let all = (1.10 / half).max(0.62 / (half * aspect));
    let face = (0.190 / half).max(0.165 / (half * aspect));
    let far = all + (face - all) * p.near;
    let look = AT + Vec3::Y * (0.98 + (1.625 - 0.98) * p.near) * doll.scale;
    *place = Transform::from_translation(look + Vec3::new(0.0, 0.10 * (1.0 - p.near), -far)).looking_at(look, Vec3::Y);
}

/// The figure for one of those at the front, who are nowhere yet.
pub fn of(save: &Save) -> Outfit {
    Outfit { lit: true, ..Outfit::of(save, 0) }
}
