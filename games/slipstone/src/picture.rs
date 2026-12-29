//! How much gets drawn. The settings say how it should look; when the machine cannot keep up,
//! detail goes a step at a time until it can. Also welds scenery together, so that a garden is
//! a few dozen things to draw and not a thousand.

use crate::{
    marbles::{OwnLight, Whirl},
    race::{Phase, Rig, Run, Scene, Source},
    save::Settings,
    stage::{Alive, Backdrop, Bumped, Kit, Part, SceneRoot},
    ui::Overlay,
};
use bevy::{
    anti_alias::fxaa::Fxaa,
    asset::RenderAssetUsages,
    camera::{Hdr, RenderTarget, visibility::RenderLayers},
    light::{CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster, NotShadowReceiver, ShadowFilteringMethod},
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    platform::collections::HashMap,
    post_process::bloom::Bloom,
    prelude::*,
    shader::{Shader, Source as Script},
    render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
    window::PrimaryWindow,
};

/// What is drawn right now.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct Picture {
    /// Of the window's size; the numbers and menus are always sharp.
    pub scale: f32,
    /// Edges: 0 as they come, 1 smoothed after, 2 drawn finer.
    pub smooth: u8,
    pub bloom: f32,
    /// 0 none, 1 near and plain, 2 far and fine.
    pub shadows: u8,
    /// Smoothed shadow edges: nine looks at the shadow map for every pixel, instead of one.
    pub soft: bool,
    pub hdr: bool,
    /// Light worked out by shorter sums.
    pub lite: bool,
    /// Lamps along the course.
    pub lamps: bool,
    /// Grain in the surfaces.
    pub grain: bool,
    pub flecks: usize,
    pub sparks: f32,
}

pub const STEPS: u8 = 6;

impl Picture {
    pub fn new(s: &Settings, slack: u8) -> Self {
        let slack = if s.auto_detail { slack.min(STEPS) as usize } else { 0 };
        let (most, scale) = [(3, 1.0), (2, 1.0), (1, 1.0), (1, 0.8), (0, 0.75), (0, 0.6), (0, 0.45)][slack];
        let q = s.quality.min(most) as usize;
        Self {
            scale: (s.sharpness * scale).clamp(0.3, 1.0),
            smooth: [0, 0, 1, 2][q],
            bloom: if q > 1 { s.bloom } else { 0.0 },
            shadows: if s.shadows { [0, 1, 1, 2][q] } else { 0 },
            soft: q >= 2,
            hdr: q > 0,
            lite: q == 0,
            lamps: q > 0,
            grain: q > 0,
            flecks: if s.weather { [12, 40, 100, 220][q] } else { 0 },
            sparks: s.particles * [0.3, 0.6, 1.0, 1.0][q],
        }
    }
}

/// How the machine is keeping up.
#[derive(Resource, Default)]
pub struct Pace {
    /// Steps of detail given up, and how many of them the picture has followed. (A change makes the
    /// graphics card start over, black for a moment: never while the clock runs.)
    pub slack: u8,
    shown: u8,
    frames: u32,
    spent: f32,
    slow: u32,
    /// Milliseconds a frame before any detail was given up.
    first: f32,
    settle: f32,
    /// Giving up detail did not help: it is not the picture that is slow.
    futile: bool,
}

/// Under this many frames a second, something has to go.
const FLOOR: f32 = 50.0;

impl Pace {
    /// One frame of racing. True when the detail should change.
    pub fn tick(&mut self, dt: f32) -> bool {
        if self.futile {
            return false;
        }
        if self.settle > 0.0 {
            self.settle -= dt;
            return false;
        }
        // (A single long hitch, a level being built, is not the usual pace.)
        self.frames += 1;
        self.spent += dt.min(0.25);
        if self.spent < 1.5 || self.frames < 10 {
            return false;
        }
        let each = self.spent / self.frames as f32;
        (self.frames, self.spent) = (0, 0.0);
        self.slow = if each * FLOOR > 1.0 { self.slow + 1 } else { 0 };
        if self.slow < 2 {
            return false;
        }
        self.slow = 0;
        self.settle = 0.6;
        if self.first == 0.0 {
            self.first = each;
        }
        if self.slack >= STEPS {
            self.futile = true;
            if each > self.first * 0.92 {
                self.slack = 0;
                return true;
            }
            return false;
        }
        // Far too slow: no need to find out one step at a time.
        let short = each * FLOOR;
        self.slack = (self.slack + if short > 2.5 { 3 } else if short > 1.6 { 2 } else { 1 }).min(STEPS);
        true
    }

    /// Someone chose for themselves: start from there.
    pub fn restart(&mut self) {
        *self = Self::default();
    }
}

/// The picture the cameras draw into when it is smaller than the window.
#[derive(Component)]
struct Canvas;

#[derive(Resource, Default)]
struct Small(Option<(Handle<Image>, UVec2)>);

fn keep_up(time: Res<Time<Real>>, mut settings: ResMut<Settings>, mut pace: ResMut<Pace>, scene: Res<Scene>, run: Res<Run>, windows: Query<&Window>, script: Option<Res<crate::shots::Script>>, mut had: Local<Option<(u8, bool, f32, bool)>>) {
    let chosen = (settings.quality, settings.auto_detail, settings.sharpness, settings.shadows);
    match had.replace(chosen) {
        // Last time's steps are remembered, less one: maybe it was only busy.
        None => {
            pace.slack = settings.slack.saturating_sub(1);
            pace.shown = pace.slack;
        }
        Some(old) if old != chosen => pace.restart(),
        _ => {}
    }
    let racing = *scene == Scene::Race && run.phase == Phase::Going && !run.paused && run.source != Source::Demo;
    let busy = script.is_some() && std::env::var_os("SLIPSTONE_AUTO").is_none();
    if settings.auto_detail && racing && !busy && windows.iter().any(|w| w.focused) {
        // (Once a step is due, it waits for the next start or menu before anything more is measured.)
        if pace.slack == pace.shown {
            pace.tick(time.delta_secs());
        }
    } else if !racing && pace.shown != pace.slack {
        pace.shown = pace.slack;
    }
    if settings.slack != pace.slack {
        settings.slack = pace.slack;
        if racing {
            settings.save();
        }
    }
}

fn decide(settings: Res<Settings>, pace: Res<Pace>, mut picture: ResMut<Picture>) {
    picture.set_if_neq(Picture::new(&settings, pace.shown));
}

fn draw_with(
    mut commands: Commands,
    picture: Res<Picture>,
    mut kit: ResMut<Kit>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    cameras: Query<(Entity, Ref<Rig>)>,
    mut suns: Query<(Ref<DirectionalLight>, &mut CascadeShadowConfig)>,
    mut lamps: Query<(Ref<PointLight>, &mut Visibility), Without<OwnLight>>,
    mut map: ResMut<DirectionalLightShadowMap>,
) {
    let fresh = picture.is_changed();
    for (e, rig) in &cameras {
        if !fresh && !rig.is_added() {
            continue;
        }
        let mut camera = commands.entity(e);
        camera.insert((if picture.smooth == 2 { Msaa::Sample4 } else { Msaa::Off }, Fxaa { enabled: picture.smooth == 1, ..default() }, if picture.soft { ShadowFilteringMethod::Gaussian } else { ShadowFilteringMethod::Hardware2x2 }));
        if picture.bloom > 0.0 {
            camera.insert(Bloom { intensity: 0.16 * picture.bloom, ..Bloom::NATURAL });
        } else {
            camera.remove::<Bloom>();
        }
        if picture.hdr {
            camera.insert(Hdr);
        } else {
            camera.remove::<Hdr>();
        }
    }
    for (sun, mut cascades) in &mut suns {
        if fresh || sun.is_added() {
            *cascades = match picture.shadows {
                2 => CascadeShadowConfigBuilder { num_cascades: 3, minimum_distance: 0.1, maximum_distance: 130.0, first_cascade_far_bound: 16.0, overlap_proportion: 0.2 },
                _ => CascadeShadowConfigBuilder { num_cascades: 1, minimum_distance: 0.1, maximum_distance: 45.0, first_cascade_far_bound: 45.0, overlap_proportion: 0.1 },
            }
            .build();
        }
    }
    for (lamp, mut seen) in &mut lamps {
        if fresh || lamp.is_added() {
            seen.set_if_neq(if picture.lamps { Visibility::Inherited } else { Visibility::Hidden });
        }
    }
    if fresh {
        let size = if picture.shadows == 2 { 2048 } else { 1024 };
        if map.size != size {
            map.size = size;
        }
        kit.set_grain(&mut materials, picture.grain);
    }
}

fn sun(picture: Res<Picture>, mut suns: Query<&mut DirectionalLight>) {
    for mut sun in &mut suns {
        if sun.shadow_maps_enabled != (picture.shadows > 0) {
            sun.shadow_maps_enabled = picture.shadows > 0;
        }
    }
}

/// Points the cameras at a small picture, or at the window.
fn shrink(
    mut commands: Commands,
    picture: Res<Picture>,
    mut small: ResMut<Small>,
    mut images: ResMut<Assets<Image>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cameras: Query<&mut RenderTarget, With<Rig>>,
    overlay: Query<Entity, With<Overlay>>,
    canvas: Query<Entity, With<Canvas>>,
) {
    let (Ok(window), Ok(overlay)) = (windows.single(), overlay.single()) else { return };
    let whole = window.physical_size();
    let want = (picture.scale < 0.99 && whole.x > 16 && whole.y > 16).then(|| (whole.as_vec2() * picture.scale).as_uvec2().max(UVec2::splat(16)));
    if small.0.as_ref().map(|s| s.1) != want {
        for e in &canvas {
            commands.entity(e).despawn();
        }
        small.0 = want.map(|size| {
            let mut image = Image::new_fill(Extent3d { width: size.x, height: size.y, depth_or_array_layers: 1 }, TextureDimension::D2, &[0; 4], TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default());
            image.texture_descriptor.usage |= TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT;
            image.sampler = bevy::image::ImageSampler::linear();
            let image = images.add(image);
            commands.spawn((
                Canvas,
                ImageNode::new(image.clone()),
                Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
                GlobalZIndex(-1000),
                UiTargetCamera(overlay),
            ));
            (image, size)
        });
    }
    for mut target in &mut cameras {
        let now = match &*target {
            RenderTarget::Image(i) => Some(i.handle.id()),
            _ => None,
        };
        let want = small.0.as_ref().map(|s| s.0.clone());
        if now != want.as_ref().map(Handle::id) {
            *target = want.map_or_else(RenderTarget::default, |i| RenderTarget::Image(i.into()));
        }
    }
}

// ---- Lighter light ------------------------------------------------------------------------

/// Where Bevy keeps what every lit surface is drawn with.
const LIGHTING: &str = "embedded://bevy_pbr/render/pbr_functions.wesl";
const LIT_BY: &str = "fn apply_pbr_lighting(";

/// The same with our own in the place of its largest function. None if it is not there any more:
/// a new Bevy, then, and the picture is only slower.
fn lighter(all: &str) -> Option<String> {
    (all.matches(LIT_BY).count() == 1).then(|| all.replace(LIT_BY, "fn apply_full_lighting(") + include_str!("lite.wesl"))
}

/// Full lighting is half of all the work on a computer without much of a graphics card. What is
/// drawn with it is made anew by itself when it changes.
fn lighten(picture: Res<Picture>, server: Res<AssetServer>, mut shaders: ResMut<Assets<Shader>>, mut held: Local<Option<(Handle<Shader>, Script)>>, mut lite: Local<bool>) {
    if picture.lite == *lite {
        return;
    }
    if held.is_none() {
        let handle: Handle<Shader> = server.load(LIGHTING);
        let Some(shader) = shaders.get(&handle) else { return };
        *held = Some((handle, shader.source.clone()));
    }
    let Some((handle, full)) = &*held else { return };
    *lite = picture.lite;
    let new = if picture.lite { lighter(full.as_str()).map(|s| Script::Wesl(s.into())) } else { Some(full.clone()) };
    match (new, shaders.get_mut(handle)) {
        (Some(new), Some(mut shader)) => shader.source = new,
        _ => warn!("no lighter light: {LIGHTING} is not what it was"),
    }
}

// ---- Welding ------------------------------------------------------------------------------

#[derive(Default)]
struct Weld {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
    from: Vec<Entity>,
}

impl Weld {
    fn add(&mut self, mesh: &Mesh, at: &Transform, grained: bool) -> bool {
        let floats = |id| match mesh.attribute(id) {
            Some(VertexAttributeValues::Float32x3(v)) => Some(v),
            _ => None,
        };
        let (Some(positions), Some(normals)) = (floats(Mesh::ATTRIBUTE_POSITION), floats(Mesh::ATTRIBUTE_NORMAL)) else { return false };
        // Surfaces with grain have more to them than this; they are one mesh each already.
        if grained || mesh.attribute(Mesh::ATTRIBUTE_COLOR).is_some() || mesh.primitive_topology() != PrimitiveTopology::TriangleList {
            return false;
        }
        let first = self.positions.len() as u32;
        self.positions.extend(positions.iter().map(|p| at.transform_point(Vec3::from(*p)).to_array()));
        let thin = at.scale.recip();
        self.normals.extend(normals.iter().map(|n| (at.rotation * (Vec3::from(*n) * thin)).normalize_or(Vec3::Y).to_array()));
        match mesh.attribute(Mesh::ATTRIBUTE_UV_0) {
            Some(VertexAttributeValues::Float32x2(v)) => self.uvs.extend(v),
            _ => self.uvs.resize(self.positions.len(), [0.0; 2]),
        }
        let flip = at.scale.x * at.scale.y * at.scale.z < 0.0;
        let start = self.indices.len();
        match mesh.indices() {
            Some(i) => self.indices.extend(i.iter().map(|i| i as u32 + first)),
            None => self.indices.extend(first..first + positions.len() as u32),
        }
        if flip {
            self.indices[start..].chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
        }
        true
    }

    fn mesh(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
            .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// Things that never move apart become one: same parent, same paint, same neighborhood.
fn weld(
    mut commands: Commands,
    scene: Res<Scene>,
    roots: Query<(Entity, Has<Backdrop>), Or<(Added<SceneRoot>, Added<Backdrop>)>>,
    children: Query<&Children>,
    still: Query<
        (&Mesh3d, &MeshMaterial3d<StandardMaterial>, &Transform, &ChildOf, Has<NotShadowCaster>, Has<NotShadowReceiver>, Option<&RenderLayers>),
        (Without<Alive>, Without<Part>, Without<Bumped>, Without<Whirl>, Without<Children>),
    >,
    mut meshes: ResMut<Assets<Mesh>>,
    materials: Res<Assets<StandardMaterial>>,
    kit: Res<crate::stage::Kit>,
) {
    for (root, far) in &roots {
        // (While building, the course is made anew with every change: not worth it.)
        if !far && *scene == Scene::Edit {
            continue;
        }
        let side = if far { 110.0 } else { 40.0 };
        let mut welds: HashMap<_, Weld> = HashMap::default();
        for e in children.iter_descendants(root) {
            let Ok((mesh, paint, at, parent, dark, flat, layers)) = still.get(e) else { continue };
            // Glass is sorted by distance, one by one.
            if materials.get(&paint.0).is_none_or(|m| matches!(m.alpha_mode, AlphaMode::Blend)) {
                continue;
            }
            let Some(mesh) = meshes.get(&mesh.0) else { continue };
            // What is under a turning hub goes round with it, wherever it is.
            let near = if parent.parent() == root { (at.translation / side).round().as_ivec3() * IVec3::new(1, 0, 1) } else { IVec3::ZERO };
            let weld = welds.entry((parent.parent(), paint.0.id(), dark, flat, layers.map(|l| l.iter().collect::<Vec<_>>()), near)).or_default();
            if weld.add(mesh, at, kit.grained(&paint.0)) {
                weld.from.push(e);
            }
        }
        for ((parent, _, dark, flat, layers, _), mut weld) in welds {
            if weld.from.len() < 2 {
                continue;
            }
            let from = std::mem::take(&mut weld.from);
            let Ok((_, paint, ..)) = still.get(from[0]) else { continue };
            let mut one = commands.spawn((Mesh3d(meshes.add(weld.mesh())), paint.clone(), Transform::default(), ChildOf(parent)));
            if dark {
                one.insert(NotShadowCaster);
            }
            if flat {
                one.insert(NotShadowReceiver);
            }
            if let Some(layers) = layers {
                one.insert(RenderLayers::from_layers(&layers));
            }
            for e in from {
                commands.entity(e).despawn();
            }
        }
    }
}

pub struct PicturePlugin;

impl Plugin for PicturePlugin {
    fn build(&self, app: &mut App) {
        let settings = app.world().resource::<Settings>();
        let picture = Picture::new(settings, settings.slack.saturating_sub(1));
        app.insert_resource(picture)
            .init_resource::<Pace>()
            .init_resource::<Small>()
            .add_systems(PreUpdate, (keep_up, decide, lighten, shrink).chain())
            .add_systems(PostUpdate, (weld.after(crate::stage::rebuild), draw_with, sun).before(TransformSystems::Propagate).before(bevy::asset::AssetEventSystems));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detail_goes_until_it_runs_and_comes_back_if_that_was_not_it() {
        // A machine where every step helps: stops as soon as it runs.
        let mut p = Pace::default();
        for _ in 0..4000 {
            p.tick([0.040, 0.034, 0.028, 0.018][p.slack.min(3) as usize]);
        }
        assert_eq!(p.slack, 3);
        // One where nothing does: a slow screen, say.
        let mut p = Pace::default();
        for _ in 0..4000 {
            p.tick(0.0333);
        }
        assert_eq!(p.slack, 0);
        // And one that is fine, with a hitch.
        let mut p = Pace::default();
        for i in 0..4000 {
            p.tick(if i == 900 { 3.0 } else { 0.0166 });
        }
        assert_eq!(p.slack, 0);
    }

    #[test]
    fn welded_things_keep_their_shape() {
        let cube = Mesh::from(Cuboid::from_length(1.0));
        let mut w = Weld::default();
        assert!(w.add(&cube, &Transform::from_xyz(3.0, 0.0, 0.0).with_scale(Vec3::new(2.0, 1.0, 1.0)), false));
        assert!(w.add(&cube, &Transform::from_xyz(-3.0, 0.0, 0.0).with_scale(Vec3::new(-1.0, 1.0, 1.0)), false));
        for t in w.indices.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(w.positions[i as usize]));
            assert!((b - a).cross(c - a).dot(Vec3::from(w.normals[t[0] as usize])) > 0.0);
        }
        assert_eq!(w.mesh().count_vertices(), 48);
    }
}
