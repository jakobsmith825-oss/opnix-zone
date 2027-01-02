//! What weather does to things that stand outside: dirt along the walls, moss in the cracks, puddles, what has run down a
//! facade. A [`Land`] says where there is how much of it; the shader breaks it up so that no edge is a line and no two
//! places look alike. What is made with [`Sculpt::still`](crate::easel::Sculpt::still) gets it.

use crate::sky::with_mips;
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat},
    shader::ShaderRef,
};

/// A map of the ground, seen from above: X to the right, Z down.
#[derive(Clone, Default)]
pub struct Land {
    /// The corner it begins at, in metres, and how large it is.
    pub from: Vec2,
    pub size: Vec2,
    /// How many points it has each way.
    pub wide: u32,
    pub high: u32,
    /// For each: how much grass grows there, how much earth lies there, how wet it is, and how seldom anybody sweeps.
    pub points: Vec<[u8; 4]>,
    /// The colors of these.
    pub grass: Vec3,
    pub earth: Vec3,
    pub moss: Vec3,
    /// How dirty all of it is, and how wet: 0 to 1.
    pub dirt: f32,
    pub wet: f32,
}

/// The material of what stands outside.
pub type WeatherMaterial = ExtendedMaterial<StandardMaterial, Weather>;

/// What the shader has to know.
#[derive(Clone, Debug, Default, Reflect, ShaderType)]
pub struct WeatherNumbers {
    land: Vec4,
    grass: Vec4,
    earth: Vec4,
    moss: Vec4,
}

/// Weather on top of a material.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Weather {
    #[texture(100)]
    #[sampler(101)]
    noise: Handle<Image>,
    #[texture(102)]
    #[sampler(103)]
    land: Handle<Image>,
    #[uniform(104)]
    numbers: WeatherNumbers,
}

impl MaterialExtension for Weather {
    fn fragment_shader() -> ShaderRef {
        "embedded://oz_arcade/weather.wesl".into()
    }
}

impl Weather {
    pub(crate) fn new(land: &Land, noise: Handle<Image>, images: &mut Assets<Image>) -> Self {
        let size = Extent3d { width: land.wide.max(1), height: land.high.max(1), depth_or_array_layers: 1 };
        let mut points = land.points.clone();
        points.resize((size.width * size.height) as usize, [0; 4]);
        let mut image = Image::new(size, TextureDimension::D2, points.into_flattened(), TextureFormat::Rgba8Unorm, RenderAssetUsages::RENDER_WORLD);
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor { address_mode_u: ImageAddressMode::ClampToEdge, address_mode_v: ImageAddressMode::ClampToEdge, mag_filter: ImageFilterMode::Linear, min_filter: ImageFilterMode::Linear, ..default() });
        let over = Vec2::ONE / land.size.max(Vec2::splat(0.01));
        let numbers = WeatherNumbers { land: Vec4::new(land.from.x, land.from.y, over.x, over.y), grass: land.grass.extend(0.0), earth: land.earth.extend(land.dirt), moss: land.moss.extend(land.wet) };
        Self { noise, land: images.add(image), numbers }
    }
}

impl Weather {
    /// Where its map lies (as the shader wants it), and how wet all of it is.
    pub(crate) fn lies(&self) -> (Vec4, f32) {
        (self.numbers.land, self.numbers.moss.w)
    }
    pub(crate) fn maps(&self) -> crate::cinema::Maps {
        crate::cinema::Maps { noise: self.noise.clone(), land: self.land.clone() }
    }
}

/// How many points the picture of noise has each way.
const NOISE: usize = 1024;

/// Clouds, pebbles, fine grain and cracks: what all unevenness is made of. It fits onto itself at the edges.
pub(crate) fn noise() -> Image {
    use oz_core::texture::{cells, fbm, fissures};
    let workers = std::thread::available_parallelism().map_or(2, |n| n.get()).min(8);
    let mut data = vec![0u8; NOISE * NOISE * 4];
    let rows = NOISE.div_ceil(workers);
    std::thread::scope(|scope| {
        for (part, out) in data.chunks_mut(rows * NOISE * 4).enumerate() {
            scope.spawn(move || {
                for (i, p) in out.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                    let (u, v) = ((i % NOISE) as f32 / NOISE as f32, (part * rows + i / NOISE) as f32 / NOISE as f32);
                    let (near, id) = cells(u, v, 40, 5);
                    // (Noise keeps to the middle; here it uses all there is.)
                    let wide = |f: f32| ((f - 0.5) * 1.9 + 0.5).clamp(0.0, 1.0);
                    let stone = (near * 2.2).clamp(0.0, 1.0) * (0.35 + 0.65 * id);
                    *p = [wide(fbm(u, v, 4, 7, 11)), stone, wide(fbm(u, v, 24, 6, 23)), fissures(u, v, 4, 41, 0.022).max(fissures(u, v, 11, 57, 0.03) * 0.5)].map(|f| (f * 255.0) as u8);
                }
            });
        }
    });
    with_mips(data, NOISE, TextureFormat::Rgba8Unorm)
}

pub(crate) struct WeatherPlugin;

impl Plugin for WeatherPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "weather.wesl");
        app.add_plugins(MaterialPlugin::<WeatherMaterial>::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_fits_onto_itself() {
        let data = noise().data.unwrap();
        let at = |x: usize, y: usize, c: usize| data[(y * NOISE + x) * 4 + c] as i32;
        for i in (0..NOISE).step_by(7) {
            // (Clouds: the last point of a row is next to the first.)
            assert!((at(0, i, 0) - at(NOISE - 1, i, 0)).abs() < 24 && (at(i, 0, 0) - at(i, NOISE - 1, 0)).abs() < 24);
        }
        let all: Vec<i32> = (0..NOISE * NOISE).map(|i| data[i * 4] as i32).collect();
        assert!(all.iter().min() < Some(&40) && all.iter().max() > Some(&215), "it uses all there is");
    }
}
