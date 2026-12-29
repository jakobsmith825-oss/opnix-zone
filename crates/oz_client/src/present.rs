//! What is drawn small is shown large, in one go.
//!
//! Add [`PresentPlugin`], draw the world to a small image ([`fit`] says how small,
//! `view::target_image` makes one), put that in [`Picture`], and [`Picture::lay`] whatever is
//! drawn over it. No other camera should look at the window.
//!
//! The world, the sheet of words and whatever is inset are each a small picture. Laid out as a page
//! by the engine they would be painted over one another at the full size of the screen and
//! then copied, four or five times over every pixel there is; on a wide screen that costs
//! more than the world does. Here every pixel of the screen is written once, straight to it.
//!
//! A game whose words are Bevy's own UI lays no sheet: it puts [`Over`] on the 2D camera the UI
//! belongs to ([`over`] makes one), and what that camera draws is the sheet.

use bevy::{
    asset::{load_internal_asset, weak_handle},
    core_pipeline::{core_2d::graph::{Core2d, Node2d}, fullscreen_vertex_shader::fullscreen_shader_vertex_state},
    ecs::query::QueryItem,
    prelude::*,
    render::{
        Extract, Render, RenderApp, RenderSet,
        camera::{CameraOutputMode, CameraRenderGraph},
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        render_asset::RenderAssets,
        render_graph::{NodeRunError, RenderGraphApp, RenderGraphContext, RenderLabel, RenderSubGraph, ViewNode, ViewNodeRunner},
        render_resource::{binding_types::{texture_2d, uniform_buffer_sized}, *},
        renderer::{RenderContext, RenderDevice, RenderQueue},
        texture::GpuImage,
        view::ViewTarget,
    },
};
use std::{num::NonZeroU64, ops::Range};

const SHADER: Handle<Shader> = weak_handle!("5b0c2c1e-7a4d-4b8e-9d57-2f6a1e0c9b34");
const HOW: u64 = 48;

#[derive(Clone, Debug, Hash, PartialEq, Eq, RenderSubGraph)]
struct Show;
#[derive(Clone, Debug, Hash, PartialEq, Eq, RenderLabel)]
struct ShowAll;
#[derive(Clone, Debug, Hash, PartialEq, Eq, RenderLabel)]
struct ShowUnder;

/// On a 2D camera whose picture is laid over the world, and which puts nothing on the screen by itself.
#[derive(Component, Clone, Copy, Default, ExtractComponent)]
pub struct Over;

/// A camera for the UI, with the world under it.
pub fn over(order: isize) -> impl Bundle {
    (Over, Camera2d, Camera { order, output_mode: CameraOutputMode::Skip, clear_color: ClearColorConfig::Custom(Color::NONE), ..default() }, Msaa::Off)
}

/// The eye that looks at nothing but the finished picture.
#[derive(Component, Clone, Copy, ExtractComponent)]
struct Shown;

/// Everything there is to show. All of it belongs to the game; this only puts it on the screen.
#[derive(Resource, Default)]
pub struct Picture {
    /// The world, drawn small, and how many of the window's pixels each of its own covers.
    /// While it is no image at all there is only `ClearColor`.
    pub world: Handle<Image>,
    pub each: u32,
    /// The same for the sheet over it.
    pub sheet_each: u32,
    /// One more small picture over both, and where in the window: left, top, width, height.
    pub inset: Option<(Handle<Image>, [i32; 4])>,
    sent: Vec<u8>,
    wide: u32,
    rows: Range<u32>,
    turn: u32,
}

impl Picture {
    /// Lays a sheet of straight-alpha sRGB pixels, `wide` across, over the world. Only the rows
    /// that are not as they were are sent to the graphics card; a sheet that is the same costs
    /// nothing at all.
    pub fn lay(&mut self, wide: u32, data: &[u8]) {
        let each = wide.max(1) as usize * 4;
        if self.sent.len() != data.len() || self.wide != wide {
            (self.rows, self.wide) = (0..(data.len() / each) as u32, wide);
        } else {
            let rows = || self.sent.chunks_exact(each).zip(data.chunks_exact(each));
            let Some(first) = rows().position(|(a, b)| a != b) else { return };
            let last = rows().rposition(|(a, b)| a != b).unwrap_or(first);
            self.rows = first as u32..last as u32 + 1;
        }
        self.turn = self.turn.wrapping_add(1);
        self.sent.clear();
        self.sent.extend_from_slice(data);
    }

    fn size(&self) -> UVec2 {
        if self.wide == 0 { UVec2::ZERO } else { UVec2::new(self.wide, (self.sent.len() / (self.wide as usize * 4)) as u32) }
    }
}

/// How large to draw the world for about so many `rows` (0: every one there is), so that each
/// of its pixels covers the same whole number of the window's. Gives that number, and the size.
pub fn fit(window: UVec2, rows: u32, coarser: u32) -> (u32, UVec2) {
    let window = window.max(UVec2::ONE);
    let rows = if rows == 0 { window.y } else { rows.min(window.y) };
    let each = ((window.y as f32 / rows as f32).round() as u32).max(1) + coarser;
    (each, UVec2::new(window.x.div_ceil(each), window.y.div_ceil(each)))
}

pub struct PresentPlugin;

/// The same, for a game with an [`Over`] camera and no sheet.
pub struct PresentOverPlugin;

impl Plugin for PresentOverPlugin {
    fn build(&self, app: &mut App) {
        load_internal_asset!(app, SHADER, "present.wgsl", Shader::from_wgsl);
        app.init_resource::<Picture>();
        app.add_plugins(ExtractComponentPlugin::<Over>::default());
        let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
        render.init_resource::<Laid>().add_systems(ExtractSchedule, take).add_systems(Render, send_over.in_set(RenderSet::PrepareResources));
        render.add_render_graph_node::<ViewNodeRunner<UnderNode>>(Core2d, ShowUnder).add_render_graph_edge(Core2d, Node2d::Upscaling, ShowUnder);
    }

    fn finish(&self, app: &mut App) {
        PresentPlugin.finish(app);
    }
}

impl Plugin for PresentPlugin {
    fn build(&self, app: &mut App) {
        load_internal_asset!(app, SHADER, "present.wgsl", Shader::from_wgsl);
        app.init_resource::<Picture>();
        app.add_plugins(ExtractComponentPlugin::<Shown>::default());
        app.add_systems(Startup, |mut commands: Commands| {
            commands.spawn((Shown, Camera { order: 1, clear_color: ClearColorConfig::None, ..default() }, CameraRenderGraph::new(Show), Projection::Orthographic(OrthographicProjection::default_2d()), Msaa::Off));
        });
        let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
        render.init_resource::<Laid>().add_systems(ExtractSchedule, take).add_systems(Render, send.in_set(RenderSet::PrepareResources));
        render.add_render_sub_graph(Show).add_render_graph_node::<ViewNodeRunner<ShowNode>>(Show, ShowAll);
    }

    fn finish(&self, app: &mut App) {
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render.init_resource::<Press>();
        }
    }
}

/// The sheet as the graphics card has it, and what of it is new.
#[derive(Resource, Default)]
struct Laid {
    turn: u32,
    size: UVec2,
    rows: Range<u32>,
    data: Vec<u8>,
    texture: Option<(Texture, TextureView, UVec2)>,
    how: [u32; 12],
    world: Option<AssetId<Image>>,
    inset: Option<AssetId<Image>>,
    pipeline: Option<(TextureFormat, CachedRenderPipelineId)>,
}

fn take(mut laid: ResMut<Laid>, picture: Extract<Res<Picture>>, back: Extract<Res<ClearColor>>) {
    let laid = &mut *laid;
    let (size, turn, rows) = (picture.size(), picture.turn, picture.rows.clone());
    if turn != laid.turn || size != laid.size {
        // Whatever was missed, all of it is sent again.
        let rows = if turn == laid.turn.wrapping_add(1) && size == laid.size { rows } else { 0..size.y };
        laid.rows = if laid.rows.is_empty() { rows } else { laid.rows.start.min(rows.start)..laid.rows.end.max(rows.end) };
        laid.rows.end = laid.rows.end.min(size.y);
        (laid.turn, laid.size) = (turn, size);
        let each = size.x as usize * 4;
        laid.data.resize(each * size.y as usize, 0);
        let part = laid.rows.start as usize * each..laid.rows.end as usize * each;
        if part.start < part.end {
            laid.data[part.clone()].copy_from_slice(&picture.sent[part]);
        }
    }
    let frame = picture.inset.as_ref().map_or([0.0; 4], |(_, f)| f.map(|n| n as f32)).map(f32::to_bits);
    (laid.world, laid.inset) = (Some(picture.world.id()), picture.inset.as_ref().map(|(i, _)| i.id()));
    let back = back.0.to_linear().to_f32_array().map(f32::to_bits);
    laid.how = [picture.each.max(1), picture.sheet_each.max(1), 0, 0, frame[0], frame[1], frame[2], frame[3], back[0], back[1], back[2], back[3]];
}

fn send(mut laid: ResMut<Laid>, press: Res<Press>, device: Res<RenderDevice>, queue: Res<RenderQueue>, cache: Res<PipelineCache>, views: Query<&ViewTarget, With<Shown>>) {
    let laid = &mut *laid;
    let size = laid.size;
    if size.x == 0 || size.y == 0 {
        return;
    }
    if laid.texture.as_ref().is_none_or(|t| t.2 != size) {
        let texture = device.create_texture(&TextureDescriptor {
            label: Some("the sheet"), size: Extent3d { width: size.x, height: size.y, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8UnormSrgb, usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST, view_formats: &[],
        });
        let view = texture.create_view(&TextureViewDescriptor::default());
        laid.texture = Some((texture, view, size));
        laid.rows = 0..size.y;
    }
    if let Some((texture, ..)) = &laid.texture && !laid.rows.is_empty() {
        let (from, to) = (laid.rows.start, laid.rows.end);
        let each = size.x * 4;
        queue.write_texture(
            TexelCopyTextureInfo { texture, mip_level: 0, origin: Origin3d { x: 0, y: from, z: 0 }, aspect: TextureAspect::All }, &laid.data[(from * each) as usize..(to * each) as usize],
            TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(each), rows_per_image: None }, Extent3d { width: size.x, height: to - from, depth_or_array_layers: 1 },
        );
        laid.rows = 0..0;
    }
    let bytes: Vec<u8> = laid.how.iter().flat_map(|n| n.to_le_bytes()).collect();
    queue.write_buffer(&press.how, 0, &bytes);
    laid.make_ready(&press, &cache, views.iter().next());
}

fn send_over(mut laid: ResMut<Laid>, press: Res<Press>, queue: Res<RenderQueue>, cache: Res<PipelineCache>, images: Res<RenderAssets<GpuImage>>, views: Query<&ViewTarget, With<Over>>) {
    let laid = &mut *laid;
    laid.how[1..4].copy_from_slice(&[1, 1, u32::from(laid.world.is_none_or(|id| images.get(id).is_none()))]);
    let bytes: Vec<u8> = laid.how.iter().flat_map(|n| n.to_le_bytes()).collect();
    queue.write_buffer(&press.how, 0, &bytes);
    laid.make_ready(&press, &cache, views.iter().next());
}

impl Laid {
    /// The press is made for the kind of screen there is.
    fn make_ready(&mut self, press: &Press, cache: &PipelineCache, view: Option<&ViewTarget>) {
        let Some(view) = view else { return };
        let format = view.out_texture_format();
        if self.pipeline.is_none_or(|p| p.0 != format) {
            self.pipeline = Some((format, cache.queue_render_pipeline(press.pipeline(format))));
        }
    }
}

#[derive(Resource)]
struct Press {
    layout: BindGroupLayout,
    how: Buffer,
}

impl FromWorld for Press {
    fn from_world(world: &mut World) -> Self {
        let device = world.resource::<RenderDevice>();
        let small = || texture_2d(TextureSampleType::Float { filterable: false });
        let layout = device.create_bind_group_layout("present-layout", &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (small(), small(), small(), uniform_buffer_sized(false, NonZeroU64::new(HOW)))));
        let how = device.create_buffer(&BufferDescriptor { label: Some("present-how"), size: HOW, usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST, mapped_at_creation: false });
        Self { layout, how }
    }
}

impl Press {
    fn pipeline(&self, format: TextureFormat) -> RenderPipelineDescriptor {
        RenderPipelineDescriptor {
            label: Some("present".into()), layout: vec![self.layout.clone()], vertex: fullscreen_shader_vertex_state(),
            fragment: Some(FragmentState { shader: SHADER, shader_defs: Vec::new(), entry_point: "fragment".into(), targets: vec![Some(ColorTargetState { format, blend: None, write_mask: ColorWrites::ALL })] }),
            primitive: PrimitiveState::default(), depth_stencil: None, multisample: MultisampleState::default(), push_constant_ranges: Vec::new(), zero_initialize_workgroup_memory: false,
        }
    }
}

#[derive(Default)]
struct ShowNode;

impl ViewNode for ShowNode {
    type ViewQuery = (&'static ViewTarget, &'static Shown);

    fn run(&self, _: &mut RenderGraphContext, ctx: &mut RenderContext, (target, _): QueryItem<Self::ViewQuery>, world: &World) -> Result<(), NodeRunError> {
        let (press, laid, images) = (world.resource::<Press>(), world.resource::<Laid>(), world.resource::<RenderAssets<GpuImage>>());
        let of = |id: Option<AssetId<Image>>| id.and_then(|id| images.get(id));
        let pipeline = laid.pipeline.and_then(|(_, id)| world.resource::<PipelineCache>().get_render_pipeline(id));
        let ready = (pipeline, of(laid.world), &laid.texture);
        let bindings = if let (Some(_), Some(scene), Some((_, sheet, _))) = ready {
            let inset = of(laid.inset).map_or(&scene.texture_view, |f| &f.texture_view);
            Some(ctx.render_device().create_bind_group("present-bindings", &press.layout, &BindGroupEntries::sequential((&scene.texture_view, sheet, inset, press.how.as_entire_binding()))))
        } else {
            None
        };
        // Black until there is something to show.
        let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor { label: Some("present"), color_attachments: &[Some(target.out_texture_color_attachment(Some(LinearRgba::BLACK)))], depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None });
        if let (Some(pipeline), Some(bindings)) = (pipeline, &bindings) {
            pass.set_render_pipeline(pipeline);
            pass.set_bind_group(0, bindings, &[]);
            pass.draw(0..3, 0..1);
        }
        Ok(())
    }
}

#[derive(Default)]
struct UnderNode;

impl ViewNode for UnderNode {
    type ViewQuery = (&'static ViewTarget, &'static Over);

    fn run(&self, _: &mut RenderGraphContext, ctx: &mut RenderContext, (target, _): QueryItem<Self::ViewQuery>, world: &World) -> Result<(), NodeRunError> {
        let (press, laid, images) = (world.resource::<Press>(), world.resource::<Laid>(), world.resource::<RenderAssets<GpuImage>>());
        let of = |id: Option<AssetId<Image>>| id.and_then(|id| images.get(id)).map(|i| &i.texture_view);
        let sheet = target.main_texture_view();
        let scene = of(laid.world).unwrap_or(sheet);
        let bindings = ctx.render_device().create_bind_group("present-bindings", &press.layout, &BindGroupEntries::sequential((scene, sheet, of(laid.inset).unwrap_or(scene), press.how.as_entire_binding())));
        let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor { label: Some("present"), color_attachments: &[Some(target.out_texture_color_attachment(Some(LinearRgba::BLACK)))], depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None });
        if let Some(pipeline) = laid.pipeline.and_then(|(_, id)| world.resource::<PipelineCache>().get_render_pipeline(id)) {
            pass.set_render_pipeline(pipeline);
            pass.set_bind_group(0, &bindings, &[]);
            pass.draw(0..3, 0..1);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_changed_is_sent() {
        let mut p = Picture::default();
        let mut data = vec![0; 8 * 4 * 6];
        p.lay(8, &data);
        assert_eq!((p.size(), p.rows.clone(), p.turn), (UVec2::new(8, 6), 0..6, 1));
        p.lay(8, &data);
        assert_eq!(p.turn, 1, "the same again is nothing new");
        data[8 * 4 * 2 + 5] = 9;
        data[8 * 4 * 4] = 9;
        p.lay(8, &data);
        assert_eq!((p.rows.clone(), p.turn), (2..5, 2));
        p.lay(4, &data);
        assert_eq!((p.size(), p.rows.clone()), (UVec2::new(4, 12), 0..12));
    }

    #[test]
    fn pixels_are_whole() {
        assert_eq!(fit(UVec2::new(3440, 1440), 480, 0), (3, UVec2::new(1147, 480)));
        assert_eq!(fit(UVec2::new(1920, 1080), 0, 0), (1, UVec2::new(1920, 1080)));
        assert_eq!(fit(UVec2::new(1920, 1080), 480, 1), (3, UVec2::new(640, 360)));
    }
}
