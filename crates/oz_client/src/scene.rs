//! The static world: terrain, sea, props, sky, and the day/night lighting.
//!
//! Everything here is built once per match from the map recipe. Terrain is
//! split into chunks and everything standing on it is merged into tiles (see
//! `statics`), so the whole map costs few draw calls and culls well.

use crate::{
    ClientSet,
    art::{Art, Baked},
    settings::Settings,
    statics::Statics,
    view::{WorldCamera, spawn_camera},
};
use bevy::{
    asset::RenderAssetUsages,
    light::Skybox,
    light::{CascadeShadowConfigBuilder, NotShadowCaster},
    platform::collections::HashMap,
    prelude::*,
    render::{
        mesh::PrimitiveTopology,
        render_resource::{Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension},
    },
};
use oz_core::{
    model::Part,
    worldgen::{Prop, PropKind, sky_cubemap},
};
use oz_sim::prelude::*;
use std::f32::consts::TAU;

const CHUNK_CELLS: usize = 16;
/// How many different bushes there are.
const BUSH_SHAPES: i32 = 12;

#[derive(Resource)]
pub struct Sky {
    pub day: Handle<Image>,
    pub night: Handle<Image>,
    look: oz_core::worldgen::BiomeLook,
}

/// Where the sun stands, and by night the moon.
const SUN: Vec3 = Vec3::new(-0.54, 0.6, -0.81);

#[derive(Component)]
struct Sun;

pub struct ScenePlugin;

/// Label for building the static world at match start.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct BuildScene;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(MatchPhase::Active), (build_scene, spawn_camera).chain().in_set(BuildScene))
            .init_resource::<Haze>()
            .add_systems(PostUpdate, clear_air.before(bevy::transform::TransformSystems::Propagate).run_if(in_state(MatchPhase::Active)))
            .add_systems(Update, day_night.in_set(ClientSet::Present).run_if(in_state(MatchPhase::Active)));
    }
}

fn cubemap(pixels: Vec<u8>, size: u32) -> Image {
    let mut image = Image::new(Extent3d { width: size, height: size, depth_or_array_layers: 6 }, TextureDimension::D2, pixels, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    image.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::Cube), ..default() });
    image
}

/// Block model for one prop, in prop-local space.
fn prop_model(prop: &Prop) -> BlockModel {
    let s = prop.scale;
    match prop.kind {
        PropKind::Palm => {
            let mut model = BlockModel::new().cylinder(Paint::Wood, [0.0, s * 0.5, 0.0], [0.32, s, 0.32]);
            for n in 0..6 {
                let angle = n as f32 * TAU / 6.0;
                let dir = Vec3::new(angle.cos(), 0.1, angle.sin()).normalize();
                model.parts.push(Part {
                    shape: Shape::Cone,
                    paint: if n % 2 == 0 { Paint::Leaf } else { Paint::LeafLight },
                    pos: Vec3::Y * s + dir * 0.8,
                    size: Vec3::new(1.0, 2.5, 0.5),
                    rot: Quat::from_rotation_arc(Vec3::Y, dir),
                    anim: Anim::None,
                });
            }
            model
        }
        PropKind::Rock => BlockModel::new()
            .shard(Paint::Rock, [0.0, s * 0.24, 0.0], [s, s * 0.65, s * 0.8])
            .shard(Paint::Slate, [s * 0.3, s * 0.38, -s * 0.15], [s * 0.55, s * 0.42, s * 0.5])
            .shard(Paint::Leaf, [-s * 0.2, s * 0.5, s * 0.1], [s * 0.4, s * 0.08, s * 0.35])
            .shard(Paint::Rock, [-s * 0.6, s * 0.05, s * 0.4], [s * 0.3, s * 0.2, s * 0.25]),
        PropKind::Ruin => BlockModel::new().cube(Paint::Concrete, [0.0, 0.9 * s, 0.0], [3.2 * s, 1.8 * s, 0.7 * s]).cube(Paint::Rust, [0.0, 1.84 * s, 0.0], [3.3 * s, 0.12, 0.8 * s]),
        PropKind::Pylon => BlockModel::new().cube(Paint::Concrete, [0.0, 1.9 * s, 0.0], [1.4, 3.8 * s, 1.4]).cube(Paint::Teal, [0.0, 3.8 * s + 0.08, 0.0], [1.5, 0.16, 1.5]).cube(
            Paint::Glow,
            [0.0, 2.6 * s, -0.71],
            [0.5, 0.12, 0.03],
        ),
        PropKind::Crate => BlockModel::new().cube(Paint::Teal, [0.0, 0.55, 0.0], [1.25, 1.1, 1.25]).cube(Paint::Gold, [0.0, 0.56, 0.636], [0.84, 0.16, 0.035]),
        PropKind::Tree => {
            // Three kinds, picked by the tree's own turn: a round broadleaf, a pale birch, a tall poplar.
            let kind = ((prop.yaw * 1000.0) as i32).rem_euclid(3);
            let bark = if kind == 1 { Paint::Cream } else { Paint::Wood };
            let mut model = BlockModel::new().cylinder(bark, [0.0, s * 0.35, 0.0], [0.34, s * 0.7, 0.34]).segment(bark, [0.0, s * 0.5, 0.0], [0.6, s * 0.75, 0.2], 0.14);
            if kind == 1 {
                for k in 0..4 {
                    model = model.cube(Paint::Dark, [0.0, s * (0.15 + 0.13 * k as f32), 0.0], [0.36, 0.05, 0.2 + 0.05 * (k % 2) as f32]);
                }
            }
            // Roots flaring at the foot.
            for k in 0..3 {
                let a = k as f32 * TAU / 3.0 + prop.yaw;
                model = model.segment(Paint::Wood, [0.0, 0.35, 0.0], [a.cos() * 0.45, 0.0, a.sin() * 0.45], 0.12);
            }
            let (light, dark) = if kind == 1 { (Paint::LeafLight, Paint::Lino) } else { (Paint::LeafLight, Paint::Leaf) };
            if kind == 2 {
                // A poplar: a tall narrow column of foliage.
                for n in 0..5 {
                    let y = s * (0.55 + 0.11 * n as f32);
                    let r = s * (0.24 - 0.03 * (n as f32 - 1.5).abs());
                    model = model.shard(if n % 2 == 0 { dark } else { light }, [0.0, y, 0.0], [r, s * 0.16, r]);
                }
            } else {
                for n in 0..7 {
                    let angle = n as f32 * 2.39996 + prop.yaw;
                    let r = if n == 0 { 0.0 } else { s * 0.28 };
                    let at = [angle.cos() * r, s * (0.82 + 0.1 * (n % 3) as f32), angle.sin() * r];
                    let size = s * (0.42 - 0.03 * (n % 3) as f32);
                    model = model.shard(if n % 3 == 0 { light } else { dark }, at, [size, size * 0.8, size]);
                }
            }
            model
        }
        PropKind::Bush => {
            let mut model = BlockModel::new()
                .shard(Paint::Leaf, [0.0, 0.45 * s, 0.0], [1.0 * s, 0.7 * s, 0.9 * s])
                .shard(Paint::LeafLight, [0.35 * s, 0.6 * s, 0.2], [0.6 * s, 0.5 * s, 0.6 * s])
                .shard(Paint::Lino, [-0.3 * s, 0.35 * s, -0.25 * s], [0.55 * s, 0.4 * s, 0.5 * s]);
            // Some flower; some carry berries.
            let bloom = [Paint::Coral, Paint::Mustard, Paint::Cream, Paint::Purple][((prop.yaw * 100.0) as i32).rem_euclid(4) as usize];
            if ((prop.yaw * 37.0) as i32).rem_euclid(3) != 0 {
                for n in 0..6 {
                    let a = n as f32 * 2.1 + prop.yaw;
                    model = model.shard(bloom, [a.cos() * 0.42 * s, (0.55 + 0.12 * (n % 3) as f32) * s, a.sin() * 0.38 * s], [0.1, 0.1, 0.1]);
                }
            }
            model
        }
        PropKind::Lamp => BlockModel::new()
            .cylinder(Paint::Dark, [0.0, 0.25, 0.0], [0.28, 0.5, 0.28])
            .cylinder(Paint::Dark, [0.0, 1.9, 0.0], [0.12, 3.8, 0.12])
            .segment(Paint::Dark, [0.0, 3.6, 0.0], [0.5, 3.8, 0.0], 0.07)
            .cube(Paint::Dark, [0.5, 3.75, 0.0], [0.4, 0.12, 0.24])
            .cube(Paint::Glow, [0.5, 3.67, 0.0], [0.3, 0.04, 0.18]),
    }
}

/// Walls hanging down from the outer edges of a piece of ground.
fn hem(chunk: &mut oz_core::worldgen::TerrainChunk) {
    const DEEP: f32 = 1.2;
    let (low, high) = chunk.positions.iter().fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(l, h), p| (l.min(Vec2::new(p[0], p[2])), h.max(Vec2::new(p[0], p[2]))));
    for i in (0..chunk.positions.len()).step_by(3) {
        for (j, k) in [(0, 1), (1, 2), (2, 0)] {
            let (a, b) = (Vec3::from(chunk.positions[i + j]), Vec3::from(chunk.positions[i + k]));
            let on = |v: f32, w: f32, edge: f32| (v - edge).abs() < 0.01 && (w - edge).abs() < 0.01;
            if on(a.x, b.x, low.x) || on(a.x, b.x, high.x) || on(a.z, b.z, low.y) || on(a.z, b.z, high.y) {
                let (c, d) = (a - Vec3::Y * DEEP, b - Vec3::Y * DEEP);
                let (normal, color) = (chunk.normals[i], chunk.colors[i]);
                for p in [b, a, c, b, c, d] {
                    chunk.positions.push(p.to_array());
                    chunk.normals.push(normal);
                    chunk.colors.push(color);
                }
            }
        }
    }
}

fn build_scene(
    mut commands: Commands,
    map: Res<Map>,
    rules: Res<Rules>,
    content: Res<Content>,
    art: Res<Art>,
    surfaces: Res<crate::surfaces::Surfaces>,
    settings: Res<Settings>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut heights: crate::sky::Heights,
) {
    let look = rules.recipe.biome.look();

    // Terrain chunks.
    // (A very large map takes bigger ones.)
    let cells = if map.war.is_some() { CHUNK_CELLS * 2 } else { CHUNK_CELLS };
    let chunks = map.chunks_per_side(cells);
    let layout = rules.recipe.layout;
    let built = oz_core::spread::spread(chunks * chunks, |i| {
        let (cx, cz) = (i % chunks, i / chunks);
        // Plainer versions for the distance; all hang a hem over their edges, so none of
        // them leaves a gap beside another.
        let (mut levels, mut bounds, mut flat) = (Vec::new(), None, false);
        for step in [1, 2, 4, 8, 16].into_iter().filter(|step| cells / step >= 2) {
            let (mut chunk, off) = if step == 1 { (map.chunk(cx, cz, cells), 0.0) } else { map.plain_chunk(cx, cz, cells, step) };
            if step == 1 {
                // Level ground shades nothing but itself.
                let box_of = crate::art::bounds_of(&chunk.positions)?;
                // (The bed of the open sea is never seen.)
                if box_of.center.y + box_of.half_extents.y < map.water - 0.3 {
                    return None;
                }
                flat = box_of.half_extents.y < 0.5;
                hem(&mut chunk);
                bounds = crate::art::bounds_of(&chunk.positions);
            } else {
                hem(&mut chunk);
            }
            // (Where the land is drawn in big squares anyway, the next level may be no plainer.)
            if levels.last().is_some_and(|(_, _, n)| *n == chunk.positions.len()) {
                continue;
            }
            let n = chunk.positions.len();
            let mesh = Mesh::new(PrimitiveTopology::TriangleList, crate::art::fixed_usage())
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, chunk.positions)
                .with_inserted_attribute(crate::art::NORMAL, bevy::render::mesh::VertexAttributeValues::Snorm16x4(chunk.normals.iter().map(crate::art::small_normal).collect()))
                .with_inserted_attribute(crate::art::COLOR, bevy::render::mesh::VertexAttributeValues::Unorm16x4(chunk.colors.iter().map(crate::art::small_color).collect()))
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![crate::surfaces::ground_uv(layout); n]);
            levels.push((off, mesh, n));
        }
        Some((levels, bounds?, flat))
    });
    for (levels, bounds, flat) in built.into_iter().flatten() {
        let levels: Vec<_> = levels.into_iter().map(|(off, mesh, _)| (off, meshes.add(mesh))).collect();
        let mut ground = commands.spawn((MatchEntity, Name::new("ground"), Mesh3d(levels[0].1.clone()), crate::lod::Lod { levels, now: 0 }, bounds, MeshMaterial3d(surfaces.material.clone()), Transform::IDENTITY));
        if flat {
            ground.insert(NotShadowCaster);
        }
    }

    // The sea, and over open country the sky.
    let slab = art.primitive(Shape::Cube);
    heights.build(&mut commands, &map, slab, &mut meshes, &mut images);

    // Props, architecture and dressing, merged into tiles the GPU can skip (see `statics`).
    let mut statics = Statics::default();
    // Bushes stand on their own so they can shake when someone pushes through (see `bushes`).
    // They come in a few shapes, shared, so a hedge draws as one batch.
    // (Far off the flowers go, and further off all but the main clump.)
    let mut bushes: HashMap<i32, (Baked, crate::lod::Lod)> = HashMap::default();
    for prop in &map.props {
        if matches!(prop.kind, PropKind::Bush) {
            let shape = ((prop.yaw * 100.0) as i32).rem_euclid(BUSH_SHAPES);
            let (baked, lod) = bushes.entry(shape).or_insert_with(|| {
                let whole = prop_model(&Prop { yaw: shape as f32 * 0.77, scale: 1.0, ..*prop });
                let mut bake = |clumps: usize| {
                    let mut model = whole.clone();
                    model.parts.truncate(clumps);
                    art.bake(&model, &mut meshes)
                };
                let (all, leaves, clump) = (bake(usize::MAX), bake(3), bake(1));
                let levels = [(0.0, &all), (0.1, &leaves), (0.42, &clump)].into_iter().filter_map(|(off, b)| Some((off, b.lit.clone()?))).collect();
                (all, crate::lod::Lod { levels, now: 0 })
            });
            let entity = commands
                .spawn((
                    MatchEntity,
                    crate::bushes::Bush { yaw: prop.yaw, radius: 0.75 * prop.scale, shake: 0.0, heard: 0.0 },
                    Transform::from_translation(prop.pos).with_rotation(Quat::from_rotation_y(prop.yaw)).with_scale(Vec3::splat(prop.scale)),
                    Visibility::Inherited,
                ))
                .id();
            if let Some(mesh) = &baked.lit {
                commands.spawn((Mesh3d(mesh.clone()), lod.clone(), MeshMaterial3d(art.lit.clone()), ChildOf(entity)));
            }
            continue;
        }
        // Boxy props stay axis-aligned so they match their collision boxes.
        let yaw = if matches!(prop.kind, PropKind::Palm | PropKind::Rock | PropKind::Lamp) { prop.yaw } else { 0.0 };
        let turn = Quat::from_rotation_y(yaw);
        for part in oz_core::flush::settled(&prop_model(prop)) {
            statics.part(&part, Transform::from_translation(prop.pos).with_rotation(turn));
        }
    }
    // Every wall, floor, stair and trim, drawn a hair larger than it collides (thin pieces
    // more), and the dressing on them, with any faces that still share a plane
    // moved apart, so nothing laid flush ever flickers.
    let (blocks, dressing) = map.drawn().split_at(map.blocks.len());
    statics.blocks(&map, blocks);
    // Sloped roofs, caps and curved shells, with collision supplied by the map.
    for roof in &map.roofs {
        statics.roof(roof);
    }
    // Dressing: trims, frames, cushions, wires and flowers.
    for part in dressing {
        statics.part(part, Transform::IDENTITY);
    }
    // Roads, pavements and painted ground, lying on the terrain.
    for (paint, triangle) in &map.paving {
        statics.paving(*triangle, *paint);
    }
    statics.spawn(&art, &mut commands, &mut meshes, &surfaces.material, &art.unlit);

    // The objective.
    if rules.objective_hp > 0.0 {
        let root = commands.spawn((MatchEntity, Transform::from_translation(map.ground(map.core.x, map.core.y)), Visibility::Inherited)).id();
        let baked = art.bake(&content.objective_model, &mut meshes);
        art.spawn(&mut commands, root, &baked);
    }

    // Sky and lights.
    let size = 256;
    commands.insert_resource(Sky {
        day: images.add(cubemap(sky_cubemap(&look, false, size), size)),
        night: images.add(cubemap(sky_cubemap(&look, true, size), size)),
        look,
    });
    commands.insert_resource(GlobalAmbientLight { color: Color::srgb(0.71, 0.82, 1.0), brightness: 420.0, ..default() });
    crate::lighting::spawn_lamps(&mut commands, &map.lights, ());
    commands.spawn((
        MatchEntity,
        Sun,
        DirectionalLight { color: Color::srgb(1.0, 0.76, 0.54), illuminance: 6500.0, shadow_maps_enabled: settings.shadows, ..default() },
        // Two short cascades: crisp shadows near the player, nothing wasted on the horizon.
        CascadeShadowConfigBuilder { num_cascades: 2, maximum_distance: 70.0, first_cascade_far_bound: 18.0, ..default() }.build(),
        Transform::from_translation(SUN).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

/// Where the haze begins and ends for somebody on the ground.
#[derive(Resource, Default)]
struct Haze(Vec2);

/// The haze lies low: from up in the air you see further through it.
fn clear_air(haze: Res<Haze>, map: Res<Map>, mut cameras: Query<(&Transform, &mut DistanceFog), With<WorldCamera>>) {
    if map.war.is_none() || haze.0.y <= 0.0 {
        return;
    }
    if let Ok((eye, mut fog)) = cameras.single_mut() {
        let up = ((eye.translation.y - map.height(eye.translation.x, eye.translation.z) - 8.0) / 80.0).clamp(0.0, 1.0);
        let wanted = haze.0 * (1.0 + 0.65 * up * up * (3.0 - 2.0 * up));
        if !matches!(fog.falloff, FogFalloff::Linear { end, .. } if (end - wanted.y).abs() < 0.5) {
            fog.falloff = FogFalloff::Linear { start: wanted.x, end: wanted.y };
        }
    }
}

/// Blends lighting, fog, sky and sea between day and night from `MatchState::daylight`.
fn day_night(
    state: Res<MatchState>,
    rules: Res<Rules>,
    sky: Res<Sky>,
    settings: Res<Settings>,
    mut ambient: ResMut<GlobalAmbientLight>,
    (map, firmament, mut heights): (Res<Map>, Res<crate::sky::Firmament>, crate::sky::Heights),
    mut suns: Query<(&mut DirectionalLight, &mut Visibility), With<Sun>>,
    mut cameras: Query<(&Transform, &mut Skybox, &mut DistanceFog), With<WorldCamera>>,
    mut last: Local<Option<(f32, oz_core::worldgen::Weather, oz_core::worldgen::Layout)>>,
    lamp: Res<crate::tactical::Lamp>,
    stage: Res<crate::showroom::Stage>,
    mut haze: ResMut<Haze>,
) {
    // The town's sun does not shine on the showroom (nor cost it the town's shadows).
    if let Ok((_, mut shown)) = suns.single_mut() {
        shown.set_if_neq(if *stage == crate::showroom::Stage::Hidden { Visibility::Inherited } else { Visibility::Hidden });
    }
    let day = state.daylight.clamp(0.0, 1.0);
    let layout = rules.recipe.layout;
    let settled = last.is_some_and(|(was, weather, map)| (day - was).abs() < 0.002 && weather == state.weather && map == layout);
    if settled && !settings.is_changed() && !sky.is_added() && !sky.is_changed() && !lamp.is_changed() {
        return;
    }
    *last = Some((day, state.weather, layout));
    // The sky light comes from the core lighting rig: sun or moon, fill, fog and sky.
    let rig = oz_core::lighting::rig(layout, day, state.weather, sky.look.fog);
    if let Ok((mut sun, _)) = suns.single_mut() {
        sun.color = Color::srgb(rig.sun[0], rig.sun[1], rig.sun[2]);
        sun.illuminance = rig.sun_lux;
        sun.shadow_maps_enabled = settings.shadows && rig.sun_shadows;
    }
    ambient.color = Color::srgb(rig.ambient[0], rig.ambient[1], rig.ambient[2]);
    ambient.brightness = rig.ambient_brightness;
    if let Ok((_, mut skybox, mut fog)) = cameras.single_mut() {
        // Cross-fade through black: dim the day sky, swap, brighten the night sky.
        let image = if rig.night_sky { &sky.night } else { &sky.day };
        // (The open maps' sky is drawn by `sky`.)
        if map.horde.is_none() {
            skybox.image = None;
        } else if skybox.image.as_ref() != Some(image) {
            skybox.image = Some(image.clone());
        }
        skybox.brightness = rig.sky_brightness;
        let [r, g, b] = rig.fog;
        // The horde murk is given in linear light, the open maps' haze in sRGB.
        fog.color = if oz_core::lighting::murk(layout).is_some() { Color::linear_rgb(r, g, b) } else { Color::srgb(r, g, b) };
        fog.falloff = FogFalloff::Linear { start: rig.fog_start, end: rig.fog_end };
        haze.0 = Vec2::new(rig.fog_start, rig.fog_end);
        // The haze brightens toward the sun (or the moon through the murk).
        let [r, g, b] = rig.glare;
        fog.directional_light_color = Color::linear_rgb(r, g, b);
        fog.directional_light_exponent = 14.0;
    }
    let grey = match state.weather {
        oz_core::worldgen::Weather::Clear => 0.0,
        oz_core::worldgen::Weather::Fog => 0.45,
        oz_core::worldgen::Weather::Overcast => 0.75,
        oz_core::worldgen::Weather::Rain => 1.0,
    };
    heights.paint(&firmament, crate::sky::heavens(&sky.look, &map, day, grey, SUN));
}
