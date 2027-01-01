//! Small pictures of shapes, for lists and bags: a [`Sculpt`] is drawn once, without the screen, and then
//! shown as often as one likes. They are made on a thread of their own.

use crate::easel::Sculpt;
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

/// The pictures there are, by name. A page of a menu names one with [`crate::ui::Item::picture`].
#[derive(Resource, Default)]
pub struct Snaps(HashMap<String, Handle<Image>>);

impl Snaps {
    pub fn get(&self, name: &str) -> Option<&Handle<Image>> {
        self.0.get(name)
    }
    pub fn add(&mut self, name: impl Into<String>, image: Handle<Image>) {
        self.0.insert(name.into(), image);
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

type Made = Arc<Mutex<Option<Vec<(String, Image)>>>>;

/// Pictures that are being made.
#[derive(Resource)]
pub struct Darkroom(Made);

/// Makes pictures beside the game; they are all in [`Snaps`] as soon as the last one is ready. Until then a
/// page does without.
pub fn develop(app: &mut App, make: impl FnOnce() -> Vec<(String, Image)> + Send + 'static) {
    let made = Made::default();
    app.insert_resource(Darkroom(made.clone())).add_systems(Update, hang_up.run_if(resource_exists::<Darkroom>));
    let job = std::thread::Builder::new().name("pictures".into()).spawn(move || {
        let pictures = make();
        if let Ok(mut made) = made.lock() {
            *made = Some(pictures);
        }
    });
    if let Err(e) = job {
        warn!("no pictures for the lists: {e}");
    }
}

fn hang_up(mut commands: Commands, room: Res<Darkroom>, mut snaps: ResMut<Snaps>, mut images: ResMut<Assets<Image>>) {
    let Some(made) = room.0.try_lock().ok().and_then(|mut made| made.take()) else { return };
    made.into_iter().for_each(|(name, image)| snaps.add(name, images.add(image)));
    commands.remove_resource::<Darkroom>();
}

/// One corner of a triangle to draw.
#[derive(Clone, Copy)]
pub(crate) struct Corner {
    pub at: Vec3,
    pub normal: Vec3,
    pub color: Vec3,
}

/// Three of them, and whether they shine by themselves or are polished.
#[derive(Clone, Copy)]
pub(crate) struct Facet {
    pub corners: [Corner; 3],
    pub shines: bool,
    pub polished: bool,
}

/// So many points across each pixel, for smooth edges.
const FINER: usize = 3;
/// How much of the picture stays empty at each edge.
const MARGIN: f32 = 0.05;
/// Where the light comes from: from above, over one's left shoulder; and a weaker, cool one from behind.
const KEY_LIGHT: Vec3 = Vec3::new(-0.45, 0.75, 0.60);
const BACK_LIGHT: Vec3 = Vec3::new(0.75, 0.25, -0.55);

/// A square picture of it, turned like this and seen from +Z, as large as fits; what is not there can be seen through.
/// All of it is `tint` times its own color.
pub fn snap(sculpt: &Sculpt, turn: Quat, tint: Vec3, pixels: usize) -> Image {
    let facets: Vec<Facet> = sculpt
        .facets()
        .into_iter()
        .map(|mut f| {
            for c in &mut f.corners {
                (c.at, c.normal, c.color) = (turn * c.at, turn * c.normal, c.color * tint);
            }
            f
        })
        .collect();
    let (mut low, mut high) = (Vec2::INFINITY, Vec2::NEG_INFINITY);
    for c in facets.iter().flat_map(|f| f.corners) {
        (low, high) = (low.min(c.at.xy()), high.max(c.at.xy()));
    }
    let fine = pixels * FINER;
    let scale = fine as f32 * (1.0 - 2.0 * MARGIN) / (high - low).max_element().max(1e-4);
    let middle = (low + high) * 0.5;
    let place = |at: Vec3| Vec2::new((at.x - middle.x) * scale, (middle.y - at.y) * scale) + fine as f32 * 0.5;
    let mut depth = vec![f32::NEG_INFINITY; fine * fine];
    let mut light = vec![Vec3::ZERO; fine * fine];
    for f in &facets {
        let p = f.corners.map(|c| place(c.at));
        let area = (p[1] - p[0]).perp_dot(p[2] - p[0]);
        if area.abs() < 1e-6 || !area.is_finite() {
            continue;
        }
        let from = p[0].min(p[1]).min(p[2]).max(Vec2::ZERO);
        let to = p[0].max(p[1]).max(p[2]).min(Vec2::splat(fine as f32 - 1.0));
        for y in from.y as usize..=to.y.max(0.0) as usize {
            for x in from.x as usize..=to.x.max(0.0) as usize {
                let q = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let share = [(p[1] - q).perp_dot(p[2] - q) / area, (p[2] - q).perp_dot(p[0] - q) / area, (p[0] - q).perp_dot(p[1] - q) / area];
                if share.iter().any(|s| *s < 0.0) {
                    continue;
                }
                let mix = |of: fn(&Corner) -> Vec3| (0..3).map(|i| of(&f.corners[i]) * share[i]).sum::<Vec3>();
                let near = mix(|c| c.at).z;
                let i = y * fine + x;
                if near > depth[i] {
                    depth[i] = near;
                    light[i] = lit(mix(|c| c.normal).normalize_or(Vec3::Z), mix(|c| c.color), f);
                }
            }
        }
    }
    let mut bytes = Vec::with_capacity(pixels * pixels * 4);
    for y in 0..pixels {
        for x in 0..pixels {
            let (mut sum, mut seen) = (Vec3::ZERO, 0);
            for i in (0..FINER * FINER).map(|k| (y * FINER + k / FINER) * fine + x * FINER + k % FINER) {
                if depth[i] > f32::NEG_INFINITY {
                    (sum, seen) = (sum + light[i], seen + 1);
                }
            }
            let c = Color::linear_rgb(sum.x / seen.max(1) as f32, sum.y / seen.max(1) as f32, sum.z / seen.max(1) as f32).to_srgba();
            let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            bytes.extend([byte(c.red), byte(c.green), byte(c.blue), byte(seen as f32 / (FINER * FINER) as f32)]);
        }
    }
    let size = Extent3d { width: pixels as u32, height: pixels as u32, depth_or_array_layers: 1 };
    let mut image = Image::new(size, TextureDimension::D2, bytes, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default());
    image.sampler = ImageSampler::linear();
    image
}

/// What one sees of a place that looks this way.
fn lit(normal: Vec3, color: Vec3, f: &Facet) -> Vec3 {
    if f.shines {
        return color.min(Vec3::splat(1.6));
    }
    // (Both sides of a thin plate are seen.)
    let n = if normal.z < 0.0 { -normal } else { normal };
    let key = n.dot(KEY_LIGHT.normalize()).max(0.0);
    let back = n.dot(BACK_LIGHT.normalize()).max(0.0);
    let gleam = n.dot((KEY_LIGHT.normalize() + Vec3::Z).normalize()).max(0.0);
    // (What is black has to stand out from dark glass.)
    let color = color + 0.02;
    let edge = (1.0 - n.z).powi(3);
    color * (0.40 + 1.15 * key) + Vec3::new(0.45, 0.60, 0.90) * (back * 0.25 * color + 0.07 * edge) + if f.polished { Vec3::new(1.0, 0.93, 0.82) * 0.28 * gleam.powi(24) } else { Vec3::splat(0.03 * gleam.powi(8)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_in_front_is_seen_and_the_corners_are_empty() {
        let mut s = Sculpt::new();
        s.ball(Vec3::ZERO, Vec3::ONE, Vec3::X).ball(Vec3::Z * 2.0, Vec3::splat(0.4), Vec3::Y);
        let image = snap(&s, Quat::IDENTITY, Vec3::ONE, 40);
        let at = |x: usize, y: usize| image.data.as_ref().map(|d| d[(y * 40 + x) * 4..][..4].to_vec()).unwrap();
        assert_eq!((at(0, 0)[3], at(39, 39)[3]), (0, 0));
        let (middle, side) = (at(20, 20), at(8, 20));
        assert!(middle[3] == 255 && middle[1] > middle[0] && side[3] == 255 && side[0] > side[1]);
        // Turned around, the small one is hidden.
        let image = snap(&s, Quat::from_rotation_y(std::f32::consts::PI), Vec3::ONE, 40);
        let d = image.data.unwrap();
        assert!(d[(20 * 40 + 20) * 4] > d[(20 * 40 + 20) * 4 + 1]);
    }

    #[test]
    fn nothing_makes_an_empty_picture() {
        assert!(snap(&Sculpt::new(), Quat::IDENTITY, Vec3::ONE, 8).data.unwrap().iter().all(|b| *b == 0));
    }
}
