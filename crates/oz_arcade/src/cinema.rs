//! Light that goes from one thing to the next: what the sun shines on lights what stands beside it, wet ground mirrors the
//! street, things have a shadow right where they touch, and the air shines around lamps.
//!
//! It is worked out from the picture, its depth and its normals, after everything solid is drawn and before anything one
//! can see through. In two steps: what takes many looks at half the size, then all of it laid over the picture.
//! A game asks for it with [`Easel::cinema`](crate::easel::Easel::cinema), and gets it at the two best qualities.

use crate::weather::Weather;
use bevy::{
    asset::{embedded_asset, load_embedded_asset},
    core_pipeline::{
        Core3d, Core3dSystems, FullscreenShader,
        core_3d::{main_opaque_pass_3d, main_transparent_pass_3d},
        prepass::ViewPrepassTextures,
    },
    prelude::*,
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        extract_component::{ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin, UniformComponentPlugin},
        render_asset::RenderAssets,
        render_resource::{
            binding_types::{sampler, texture_2d, texture_depth_2d, uniform_buffer},
            *,
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        texture::{CachedTexture, GpuImage, TextureCache},
        view::{ViewTarget, ViewUniform, ViewUniformOffset, ViewUniforms},
    },
};

/// How much of each there is. 0 is none of it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cinema {
    /// Light that is thrown back from what is near.
    pub bounce: f32,
    /// How deep the shadow right beside a thing is, 0 to 1.
    pub touch: f32,
    /// How much of a mirror water is, 0 to 1. (Where it stands says [`Land`](crate::weather::Land).)
    pub mirror: f32,
    /// How much the air shines around lamps.
    pub haze: f32,
}

/// Whose air shines: not more than these.
const LAMPS: usize = 16;

/// What the shader has to know.
#[derive(Component, Clone, Copy, ExtractComponent, ShaderType)]
#[extract_app(RenderApp)]
pub(crate) struct Numbers {
    land: Vec4,
    sun: Vec4,
    low: Vec4,
    high: Vec4,
    much: Vec4,
    lamps: [Vec4; LAMPS * 2],
}

impl Numbers {
    /// `sky`: what is seen low and high. Each lamp is where it is, its color, how strong and how far.
    pub(crate) fn new(cinema: &Cinema, weather: &Weather, (sun, shines): (Vec3, bool), sky: [Vec3; 2], lamps: impl Iterator<Item = (Vec3, Vec3, f32, f32)>) -> Self {
        /// What a lamp's strength is in the shader's numbers.
        const STRENGTH: f32 = 1.0 / 430.0;
        let (land, wet) = weather.lies();
        let mut all = [Vec4::ZERO; LAMPS * 2];
        let mut many = 0;
        for (at, color, power, reach) in lamps.take(LAMPS) {
            (all[many * 2], all[many * 2 + 1]) = (at.extend(reach), (color * power * STRENGTH).extend(0.0));
            many += 1;
        }
        let sun = sun.normalize_or(Vec3::Y).extend(if shines { cinema.touch } else { 0.0 });
        Self { land, sun, low: sky[0].extend(wet), high: sky[1].extend(cinema.mirror), much: Vec4::new(cinema.bounce, cinema.haze, many as f32, 0.0), lamps: all }
    }
}

/// The pictures it looks at: where water stands, and noise.
#[derive(Component, Clone, ExtractComponent)]
#[extract_app(RenderApp)]
pub(crate) struct Maps {
    pub(crate) noise: Handle<Image>,
    pub(crate) land: Handle<Image>,
}

#[derive(Resource)]
struct Pipelines {
    first: BindGroupLayoutDescriptor,
    second: BindGroupLayoutDescriptor,
    sampler: Sampler,
    gather: CachedRenderPipelineId,
    compose: CachedRenderPipelineId,
}

/// What the first step found.
#[derive(Component)]
struct Found(CachedTexture);

fn make_pipelines(mut commands: Commands, device: Res<RenderDevice>, assets: Res<AssetServer>, whole: Res<FullscreenShader>, cache: Res<PipelineCache>) {
    let float = || texture_2d(TextureSampleType::Float { filterable: true });
    let smooth = || sampler(SamplerBindingType::Filtering);
    let both = (float(), smooth(), texture_depth_2d(), float(), uniform_buffer::<ViewUniform>(true), uniform_buffer::<Numbers>(true), float(), smooth(), float(), smooth());
    let first = BindGroupLayoutDescriptor::new("cinema-first", &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, both));
    let both = (float(), smooth(), texture_depth_2d(), float(), uniform_buffer::<ViewUniform>(true), uniform_buffer::<Numbers>(true), float(), smooth(), float(), smooth(), float());
    let second = BindGroupLayoutDescriptor::new("cinema-second", &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, both));
    let shader: Handle<Shader> = load_embedded_asset!(&*assets, "cinema.wesl");
    let pipeline = |label: &'static str, layout: &BindGroupLayoutDescriptor| {
        cache.queue_render_pipeline(RenderPipelineDescriptor {
            label: Some(label.into()),
            layout: vec![layout.clone()],
            vertex: whole.to_vertex_state(),
            fragment: Some(FragmentState { shader: shader.clone(), entry_point: Some(label.into()), targets: vec![Some(ColorTargetState { format: TextureFormat::Rgba16Float, blend: None, write_mask: ColorWrites::ALL })], ..default() }),
            ..default()
        })
    };
    let (gather, compose) = (pipeline("gather", &first), pipeline("compose", &second));
    let sampler = device.create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..default() });
    commands.insert_resource(Pipelines { first, second, sampler, gather, compose });
}

fn make_room(mut commands: Commands, device: Res<RenderDevice>, mut textures: ResMut<TextureCache>, views: Query<(Entity, &ViewTarget), With<Numbers>>) {
    for (e, target) in &views {
        let whole = target.main_texture().size();
        let found = textures.get(&device, TextureDescriptor {
            label: Some("cinema-found"),
            size: Extent3d { width: whole.width.div_ceil(2).max(1), height: whole.height.div_ceil(2).max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba16Float,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        commands.entity(e).insert(Found(found));
    }
}

type Seen = (&'static ViewTarget, &'static ViewPrepassTextures, &'static ViewUniformOffset, &'static DynamicUniformIndex<Numbers>, &'static Maps, &'static Found);

fn light_up(view: ViewQuery<Seen>, pipelines: Res<Pipelines>, cache: Res<PipelineCache>, views: Res<ViewUniforms>, numbers: Res<ComponentUniforms<Numbers>>, images: Res<RenderAssets<GpuImage>>, mut ctx: RenderContext) {
    let (target, prepass, offset, index, maps, found) = view.into_inner();
    // (Until all is there the picture stays as it was.)
    let (Some(gather), Some(compose)) = (cache.get_render_pipeline(pipelines.gather), cache.get_render_pipeline(pipelines.compose)) else { return };
    let (Some(depth), Some(normal)) = (prepass.depth_only_view(), prepass.normal_view()) else { return };
    let (Some(view), Some(numbers)) = (views.uniforms.binding(), numbers.uniforms().binding()) else { return };
    let (Some(noise), Some(land)) = (images.get(&maps.noise), images.get(&maps.land)) else { return };
    if target.main_texture_format() != TextureFormat::Rgba16Float {
        return;
    }
    let buffers = target.post_process_write();
    let offsets = [offset.offset, index.index()];
    let first = ctx.render_device().create_bind_group("cinema-first", &cache.get_bind_group_layout(&pipelines.first), &BindGroupEntries::sequential((
        buffers.source, &pipelines.sampler, depth, normal, view.clone(), numbers.clone(), &noise.texture_view, &noise.sampler, &land.texture_view, &land.sampler,
    )));
    let second = ctx.render_device().create_bind_group("cinema-second", &cache.get_bind_group_layout(&pipelines.second), &BindGroupEntries::sequential((
        buffers.source, &pipelines.sampler, depth, normal, view, numbers, &noise.texture_view, &noise.sampler, &land.texture_view, &land.sampler, &found.0.default_view,
    )));
    for (label, to, pipeline, bindings) in [("cinema-gather", &found.0.default_view, gather, &first), ("cinema-compose", buffers.destination, compose, &second)] {
        let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
            label: Some(label),
            color_attachments: &[Some(RenderPassColorAttachment { view: to, depth_slice: None, resolve_target: None, ops: Operations::default() })],
            ..default()
        });
        pass.set_render_pipeline(pipeline);
        pass.set_bind_group(0, bindings, &offsets);
        pass.draw(0..3, 0..1);
    }
}

pub(crate) struct CinemaPlugin;

impl Plugin for CinemaPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "cinema.wesl");
        app.add_plugins((ExtractComponentPlugin::<Numbers>::default(), ExtractComponentPlugin::<Maps>::default(), UniformComponentPlugin::<Numbers>::default()));
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render
                .add_systems(RenderStartup, make_pipelines)
                .add_systems(Render, make_room.in_set(RenderSystems::PrepareResources))
                .add_systems(Core3d, light_up.after(main_opaque_pass_3d).before(main_transparent_pass_3d).in_set(Core3dSystems::MainPass).run_if(resource_exists::<Pipelines>));
        }
    }
}
