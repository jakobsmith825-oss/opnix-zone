//! What stands around the course: floating islands, a city, ice, smokestacks, asteroids. And
//! the decorations a level can place itself.

use crate::{
    geometry::Patch,
    level::{Kind, Piece, Skin, TINTS},
    look::{self, fbm, look},
    physics::Course,
    stage::{Alive, Builder, put, size},
};
use bevy::{pbr::NotShadowCaster, prelude::*, render::mesh::VertexAttributeValues};
use oz_core::rng::Rng;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Names of the decoration styles, in order.
pub const STYLES: [&str; 10] = ["TREE", "PINE", "ROCK", "CRYSTAL", "PILLAR", "FLAG", "MUSHROOM", "ARROW SIGN", "TOWER", "PLANET"];

/// A ball knocked out of shape, with hard faces.
fn boulder(seed: u32, rough: f32, squash: Vec3, detail: u32) -> Mesh {
    let ball = Sphere::new(1.0).mesh().ico(detail).unwrap();
    let mut patch = Patch::new(Skin::Wall);
    if let (Some(VertexAttributeValues::Float32x3(points)), Some(indices)) = (ball.attribute(Mesh::ATTRIBUTE_POSITION), ball.indices()) {
        let at = |i: usize| {
            let p = Vec3::from(points[i]);
            p * squash * (1.0 + rough * (fbm(p * 1.6 + 4.0, seed, 4) - 0.5) * 2.0)
        };
        let indices: Vec<usize> = indices.iter().collect();
        for t in indices.chunks(3) {
            let [a, b, c] = [at(t[0]), at(t[1]), at(t[2])];
            let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
            let first = patch.positions.len() as u32;
            for p in [a, b, c] {
                patch.positions.push(p);
                patch.normals.push(n);
                patch.uvs.push(Vec2::new(p.x + p.y, p.z) * 0.5);
            }
            patch.indices.extend([first, first + 1, first + 2]);
        }
    }
    patch.mesh()
}

/// A floating island: turf on top, rock hanging below.
fn island(seed: u32) -> [Mesh; 2] {
    const N: usize = 28;
    let edge = |i: usize| {
        let a = (i % N) as f32 / N as f32 * TAU;
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        d * (0.78 + 0.44 * fbm(d * 1.7 + 3.0, seed, 3))
    };
    let mut top = Patch::new(Skin::Accent);
    let mut under = Patch::new(Skin::Wall);
    let tri = |patch: &mut Patch, a: Vec3, b: Vec3, c: Vec3| {
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let first = patch.positions.len() as u32;
        for p in [a, b, c] {
            patch.positions.push(p);
            patch.normals.push(n);
            patch.uvs.push(Vec2::new(p.x + p.y * 0.7, p.z) * 4.0);
        }
        patch.indices.extend([first, first + 1, first + 2]);
    };
    let hill = |p: Vec3, k: f32| p * k + Vec3::Y * (0.16 * (1.0 - k * k) + 0.05 * fbm(p * k * 4.0, seed + 9, 3));
    for i in 0..N {
        let (a, b) = (edge(i), edge(i + 1));
        for (k0, k1) in [(0.0, 0.45), (0.45, 0.8), (0.8, 1.0)] {
            let [p, q, r, s] = [hill(a, k0), hill(b, k0), hill(b, k1), hill(a, k1)];
            tri(&mut top, p, r, s);
            if k0 > 0.0 {
                tri(&mut top, p, q, r);
            }
        }
        // A lip of turf, then rock narrowing to a jagged point.
        let lip = |p: Vec3| hill(p, 1.0) - Vec3::Y * 0.05 + p * 0.02;
        tri(&mut top, hill(a, 1.0), lip(b), lip(a));
        tri(&mut top, hill(a, 1.0), hill(b, 1.0), lip(b));
        let depth = |p: Vec3, k: f32, y: f32| p * k * (0.8 + 0.45 * fbm(p * 5.0 + y * 3.0, seed + 5, 3)) - Vec3::Y * (y * (0.7 + 0.6 * fbm(p * 3.0, seed + 6, 2)));
        let rings = [lip(a), depth(a, 0.92, 0.22), depth(a, 0.62, 0.55), depth(a, 0.28, 1.0), Vec3::new(0.0, -1.35, 0.0)];
        let other = [lip(b), depth(b, 0.92, 0.22), depth(b, 0.62, 0.55), depth(b, 0.28, 1.0), Vec3::new(0.0, -1.35, 0.0)];
        for j in 0..4 {
            tri(&mut under, rings[j], other[j], other[j + 1]);
            if j < 3 {
                tri(&mut under, rings[j], other[j + 1], rings[j + 1]);
            }
        }
    }
    [top.mesh(), under.mesh()]
}

/// Lit windows of a dark building.
fn windows(seed: u32) -> [Image; 2] {
    use bevy::render::render_resource::TextureFormat;
    const N: usize = 128;
    let (mut wall, mut glow) = (Vec::new(), Vec::new());
    for y in 0..N {
        for x in 0..N {
            let (cx, cy) = (x / 8, y / 8);
            let inside = (2..7).contains(&(x % 8)) && (2..6).contains(&(y % 8));
            let n = look::noise(Vec3::new(cx as f32 + 0.5, cy as f32 + 0.5, 0.5) * 7.3, seed);
            let floor = look::noise(Vec3::new(0.5, cy as f32 * 3.1 + 0.5, 0.5), seed + 1);
            let on = inside && n > 0.62 - floor * 0.2;
            let c = match (n * 97.0) as i32 % 5 {
                0 => [90, 200, 255],
                1 => [255, 120, 220],
                _ => [255, 190, 110],
            };
            let k = 0.35 + 0.65 * (n * 31.0).fract();
            glow.extend(if on { [(c[0] as f32 * k) as u8, (c[1] as f32 * k) as u8, (c[2] as f32 * k) as u8, 255] } else { [0, 0, 0, 255] });
            wall.extend(if inside { [20, 24, 36, 255] } else { [44, 46, 62, 255] });
        }
    }
    [look::with_mips(wall, N, TextureFormat::Rgba8UnormSrgb), look::with_mips(glow, N, TextureFormat::Rgba8UnormSrgb)]
}

struct Scatter<'a> {
    rng: Rng,
    course: &'a Course,
    /// Keep well clear, so nothing is in the way of building.
    clear: bool,
}

impl Scatter<'_> {
    /// Somewhere at least `gap` metres away from the course (seen from above).
    fn spot(&mut self, near: f32, far: f32, gap: f32) -> Option<Vec3> {
        let (near, far, gap) = if self.clear { (near + 95.0, far + 110.0, gap + 70.0) } else { (near, far, gap) };
        for _ in 0..12 {
            let (a, r) = (self.rng.range(0.0, TAU), self.rng.range(near, far));
            let at = self.course.centre + Vec3::new(a.cos() * r, 0.0, a.sin() * r);
            if self.course.level.pieces.iter().all(|p| p.pos().with_y(0.0).distance(at.with_y(0.0)) > gap) {
                return Some(at);
            }
        }
        None
    }
}

pub fn backdrop(b: &mut Builder, course: &Course, clear: bool) {
    let world = course.level.world;
    let l = look(world);
    let (floor, mid, reach) = (course.floor, course.centre.y, course.reach.clamp(25.0, 160.0));
    let mut s = Scatter { rng: Rng::new(world as u64 * 77 + 5), course, clear };
    let (cube, cylinder, ball, cone, torus) = (b.kit.cube.clone(), b.kit.cylinder.clone(), b.kit.ball.clone(), b.kit.cone.clone(), b.kit.torus.clone());
    match world {
        0 => {
            let shapes: Vec<[Handle<Mesh>; 2]> = (0..4).map(|i| island(i * 13 + 1).map(|m| b.meshes.add(m))).collect();
            let grass = b.kit.paint(b.materials, Vec3::new(0.16, 0.42, 0.10), 0.0, 0.95);
            let rock = b.kit.paint(b.materials, Vec3::new(0.34, 0.27, 0.22), 0.0, 0.95);
            for i in 0..34 {
                let far = i % 3 == 0;
                let r = s.rng.range(4.0, 13.0) * if far { 2.4 } else { 1.0 };
                let Some(at) = s.spot(reach * 0.2, reach + if far { 210.0 } else { 80.0 }, r + 9.0) else { continue };
                let at = at.with_y(mid + s.rng.range(-26.0, 14.0));
                let [top, under] = shapes[i % 4].clone();
                let turned = Transform::from_translation(at).with_rotation(Quat::from_rotation_y(s.rng.range(0.0, TAU))).with_scale(Vec3::new(r, r * 0.9, r));
                b.add(&top, grass.clone(), turned);
                b.add(&under, rock.clone(), turned);
                for _ in 0..(r * 0.5) as i32 {
                    let (a, d) = (s.rng.range(0.0, TAU), s.rng.range(0.1, 0.62) * r);
                    let tree = Transform::from_translation(at + Vec3::new(a.cos() * d, r * 0.10, a.sin() * d));
                    let h = s.rng.range(1.6, 3.4) * if far { 2.0 } else { 1.0 };
                    if s.rng.chance(0.5) { round_tree(b, tree, h, s.rng.next_u64() as usize) } else { pine(b, tree, h) }
                }
            }
            // Cloud banks.
            let white = b.kit.cached_public(b.materials, "cloud", || StandardMaterial { base_color: Color::linear_rgb(0.95, 0.97, 1.0), emissive: LinearRgba::rgb(0.16, 0.19, 0.24), perceptual_roughness: 1.0, reflectance: 0.0, ..default() });
            let puff = b.meshes.add(boulder(5, 0.12, Vec3::ONE, 3));
            for _ in 0..26 {
                let Some(at) = s.spot(reach * 0.3, reach + 240.0, 22.0) else { continue };
                let at = at.with_y(floor - s.rng.range(4.0, 26.0));
                for _ in 0..6 {
                    let k = s.rng.range(3.5, 9.0);
                    let e = b.add(&puff, white.clone(), Transform::from_translation(at + Vec3::new(s.rng.range(-13.0, 13.0), s.rng.range(-1.5, 2.0), s.rng.range(-7.0, 7.0))).with_scale(Vec3::new(k * 1.5, k * 0.62, k)));
                    b.commands.entity(e).insert(NotShadowCaster);
                }
            }
        }
        1 => {
            let water = b.kit.cached_public(b.materials, "water", || StandardMaterial { base_color: Color::linear_rgb(0.006, 0.010, 0.022), metallic: 0.4, perceptual_roughness: 0.12, reflectance: 0.9, ..default() });
            let plane = b.kit.plane.clone();
            b.add(&plane, water, Transform::from_translation(course.centre.with_y(floor - 10.0)).with_scale(Vec3::new(2_600.0, 1.0, 2_600.0)));
            let faces: Vec<Handle<StandardMaterial>> = (0..3)
                .map(|i| {
                    let [wall, glow] = windows(i * 7 + 3).map(|m| b.images.add(m));
                    b.materials.add(StandardMaterial { base_color_texture: Some(wall), emissive: LinearRgba::rgb(5.0, 5.0, 5.0), emissive_texture: Some(glow), perceptual_roughness: 0.35, metallic: 0.3, ..default() })
                })
                .collect();
            let neon: Vec<_> = [Vec3::new(0.05, 0.85, 1.0), Vec3::new(1.0, 0.1, 0.6), Vec3::new(0.6, 0.2, 1.0), Vec3::new(1.0, 0.45, 0.05)].into_iter().map(|c| b.glow(c, 9.0)).collect();
            for i in 0..150 {
                let far = i % 3 > 0;
                let (w, d) = (s.rng.range(8.0, 20.0), s.rng.range(8.0, 20.0));
                let Some(at) = s.spot(reach * 0.4, reach + if far { 300.0 } else { 110.0 }, w.max(d) * 0.75 + 11.0) else { continue };
                let h = (mid - floor + 10.0) + s.rng.range(-14.0, 26.0) + if far { s.rng.range(0.0, 55.0) } else { 0.0 };
                let base = floor - 10.0;
                let mut p = Patch::new(Skin::Wall);
                p.cuboid(Vec3::ZERO, Vec3::new(w, h, d) * 0.5);
                p.uvs.iter_mut().for_each(|uv| *uv *= 0.16);
                let mesh = b.meshes.add(p.mesh());
                b.add(&mesh, faces[i % 3].clone(), Transform::from_translation(at.with_y(base + h * 0.5)));
                let n = neon[s.rng.below(4)].clone();
                match s.rng.below(4) {
                    0 => {
                        for (x, z, sx, sz) in [(0.0, 0.5, 1.0, 0.0), (0.0, -0.5, 1.0, 0.0), (0.5, 0.0, 0.0, 1.0), (-0.5, 0.0, 0.0, 1.0)] {
                            b.add(&cube, n.clone(), Transform::from_translation(at.with_y(base + h - 0.4) + Vec3::new(x * w, 0.0, z * d)).with_scale(Vec3::new(sx * w + 0.25, 0.3, sz * d + 0.25)));
                        }
                    }
                    1 => {
                        // A sign down the corner.
                        b.add(&cube, n, Transform::from_translation(at.with_y(base + h * 0.72) + Vec3::new(w * 0.5, 0.0, d * 0.5)).with_scale(Vec3::new(0.8, h * 0.35, 0.8)));
                    }
                    2 => {
                        b.add(&cylinder, n.clone(), Transform::from_translation(at.with_y(base + h + 4.0)).with_scale(Vec3::new(0.16, 8.0, 0.16)));
                        b.add(&ball, neon[1].clone(), Transform::from_translation(at.with_y(base + h + 8.2)).with_scale(Vec3::splat(0.7)));
                    }
                    _ => {}
                }
            }
            // Traffic between the towers.
            for i in 0..46 {
                let Some(at) = s.spot(reach * 0.5, reach + 180.0, 14.0) else { continue };
                let way = [Vec3::X, Vec3::Z][i % 2] * if s.rng.chance(0.5) { 120.0 } else { -120.0 };
                let holder = b.holder(Transform::from_translation(at.with_y(mid + s.rng.range(-20.0, 8.0)) - way * 0.5));
                let m = neon[if i % 3 == 0 { 3 } else { 0 }].clone();
                let k = s.rng.unit();
                b.within(holder, |b| {
                    let e = b.add(&cube, m, if i % 2 == 0 { size(1.8, 0.12, 0.3) } else { size(0.3, 0.12, 1.8) });
                    b.commands.entity(e).insert((Alive::Drift(k, way), NotShadowCaster));
                });
            }
        }
        2 => {
            let ice = b.kit.cached_public(b.materials, "glacier", || StandardMaterial { base_color: Color::linear_rgb(0.42, 0.66, 0.86), perceptual_roughness: 0.22, reflectance: 0.8, emissive: LinearRgba::rgb(0.01, 0.03, 0.05), ..default() });
            let snow = b.kit.paint(b.materials, Vec3::new(0.86, 0.91, 0.97), 0.0, 0.9);
            let shapes: Vec<_> = (0..4).map(|i| b.meshes.add(boulder(i * 5 + 40, 0.55, Vec3::ONE, 3))).collect();
            for i in 0..44 {
                let far = i % 2 == 0;
                let r = s.rng.range(4.0, 10.0) * if far { 2.6 } else { 1.0 };
                let Some(at) = s.spot(reach * 0.4, reach + if far { 230.0 } else { 70.0 }, r + 10.0) else { continue };
                let h = (mid - floor) + s.rng.range(4.0, 26.0) + if far { 28.0 } else { 0.0 };
                let turned = Quat::from_rotation_y(s.rng.range(0.0, TAU)) * Quat::from_rotation_z(s.rng.range(-0.12, 0.12));
                b.add(&shapes[i % 4], ice.clone(), Transform::from_translation(at.with_y(floor - 14.0)).with_rotation(turned).with_scale(Vec3::new(r, h + 14.0, r)));
                b.add(&shapes[(i + 1) % 4], snow.clone(), Transform::from_translation(at.with_y(floor - 12.0)).with_rotation(turned).with_scale(Vec3::new(r * 1.7, 9.0, r * 1.7)));
                if !far {
                    for _ in 0..3 {
                        let lean = Quat::from_rotation_y(s.rng.range(0.0, TAU)) * Quat::from_rotation_z(s.rng.range(0.15, 0.5));
                        b.add(&cone, ice.clone(), Transform::from_translation(at.with_y(floor - 5.0)).with_rotation(lean) * put(0.0, h * 0.3, 0.0) * size(r * 0.7, h * 0.7, r * 0.7));
                    }
                }
            }
        }
        3 => {
            let rock = b.kit.paint(b.materials, Vec3::new(0.055, 0.045, 0.045), 0.1, 0.85);
            let iron = b.kit.surface(b.materials, 3, Skin::Wall, 0);
            let hot = b.glow(Vec3::new(1.0, 0.28, 0.04), 10.0);
            let shapes: Vec<_> = (0..4).map(|i| b.meshes.add(boulder(i * 5 + 60, 0.7, Vec3::ONE, 3))).collect();
            for i in 0..34 {
                let r = s.rng.range(5.0, 16.0);
                let Some(at) = s.spot(reach * 0.4, reach + 170.0, r + 10.0) else { continue };
                let h = s.rng.range(10.0, 34.0);
                b.add(&shapes[i % 4], rock.clone(), Transform::from_translation(at.with_y(floor - 14.0)).with_rotation(Quat::from_rotation_y(s.rng.range(0.0, TAU))).with_scale(Vec3::new(r, h, r)));
            }
            let pipe = {
                let mut p = Patch::new(Skin::Wall);
                crate::geometry::round(&mut p, &[(1.0, -0.5, Vec2::X), (1.0, 0.5, Vec2::X)], Some(0.5));
                b.meshes.add(p.mesh())
            };
            for i in 0..26 {
                let r = s.rng.range(2.0, 5.0);
                let Some(at) = s.spot(reach * 0.4, reach + 120.0, r + 9.0) else { continue };
                let h = (mid - floor) + s.rng.range(10.0, 40.0);
                b.add(&pipe, iron.clone(), Transform::from_translation(at.with_y(floor - 12.0 + h * 0.5)).with_scale(Vec3::new(r, h, r)));
                b.add(&torus, hot.clone(), Transform::from_translation(at.with_y(floor - 12.2 + h)).with_scale(Vec3::new(r, r * 0.8, r)));
                if i % 2 == 0 {
                    let y = floor - 12.0 + h * s.rng.range(0.5, 0.8);
                    b.add(&torus, hot.clone(), Transform::from_translation(at.with_y(y)).with_scale(Vec3::new(r * 1.02, r * 0.4, r * 1.02)));
                }
            }
            for _ in 0..10 {
                let Some(at) = s.spot(0.0, reach + 60.0, 0.0) else { continue };
                b.light(at.with_y(floor - 2.0), Vec3::new(1.0, 0.30, 0.05), 5_000_000.0, 70.0);
            }
        }
        _ => {
            let shapes: Vec<_> = (0..5).map(|i| b.meshes.add(boulder(i * 5 + 80, 0.6, Vec3::new(1.0, 0.75, 0.85), 4))).collect();
            let rock = b.kit.paint(b.materials, Vec3::new(0.13, 0.11, 0.15), 0.1, 0.95);
            let crystal = b.glow(Vec3::new(0.55, 0.25, 1.0), 2.5);
            for i in 0..80 {
                let r = s.rng.range(1.2, 7.0) * if i % 4 == 0 { 2.5 } else { 1.0 };
                let Some(at) = s.spot(reach * 0.2, reach + 230.0, r + 9.0) else { continue };
                let at = at.with_y(mid + s.rng.range(-50.0, 50.0));
                let holder = b.holder(Transform::from_translation(at));
                b.commands.entity(holder).insert(Alive::Turn(Vec3::new(s.rng.range(-1.0, 1.0), 1.0, s.rng.range(-1.0, 1.0)).normalize(), s.rng.range(50.0, 160.0)));
                let mesh = shapes[i % 5].clone();
                b.within(holder, |b| {
                    b.add(&mesh, rock.clone(), Transform::from_scale(Vec3::splat(r)));
                    if i % 3 == 0 {
                        for k in 0..5 {
                            let turned = Quat::from_rotation_y(k as f32 * 1.3) * Quat::from_rotation_z(0.5 + k as f32 * 0.4);
                            b.add(&cone, crystal.clone(), Transform::from_rotation(turned) * put(0.0, r * 0.95, 0.0) * size(r * 0.24, r * 0.7, r * 0.24));
                        }
                    }
                });
            }
            // An old station, turning.
            let steel = b.kit.paint(b.materials, Vec3::new(0.5, 0.52, 0.58), 0.8, 0.35);
            let glow = b.glow(l.trim, 5.0);
            let hub = b.holder(Transform::from_translation(course.centre + Vec3::new(-reach - 90.0, 34.0, -reach * 0.4)).with_rotation(Quat::from_rotation_x(0.6)));
            b.within(hub, |b| {
                let ring = b.holder(Transform::default());
                b.commands.entity(ring).insert(Alive::Turn(Vec3::Y, 70.0));
                b.within(ring, |b| {
                    b.add(&torus, steel.clone(), size(34.0, 34.0, 34.0));
                    b.add(&torus, glow.clone(), size(34.0, 8.0, 34.0) * put(0.0, 0.36, 0.0));
                    b.add(&cylinder, steel.clone(), size(9.0, 16.0, 9.0));
                    for i in 0..4 {
                        b.add(&cube, steel.clone(), Transform::from_rotation(Quat::from_rotation_y(i as f32 * FRAC_PI_2)) * put(0.0, 0.0, 17.0) * size(2.0, 2.0, 34.0));
                    }
                });
            });
        }
    }
}

fn round_tree(b: &mut Builder, at: Transform, h: f32, seed: usize) {
    let bark = b.paint(Vec3::new(0.24, 0.13, 0.07), 0.0, 0.9);
    let leaf = [Vec3::new(0.20, 0.50, 0.10), Vec3::new(0.34, 0.56, 0.10), Vec3::new(0.85, 0.32, 0.42), Vec3::new(0.92, 0.55, 0.10)][seed % 7 % 4];
    let leaf = b.paint(leaf, 0.0, 0.85);
    let (cylinder, ball) = (b.kit.cylinder.clone(), b.kit.rough_ball.clone());
    b.add(&cylinder, bark, at * put(0.0, h * 0.25, 0.0) * size(h * 0.10, h * 0.5, h * 0.10));
    for (x, y, z, k) in [(0.0, 0.72, 0.0, 0.62), (0.20, 0.58, 0.08, 0.42), (-0.18, 0.60, 0.12, 0.40), (0.02, 0.56, -0.2, 0.42)] {
        b.add(&ball, leaf.clone(), at * put(x * h, y * h, z * h) * size(k * h, k * h * 0.9, k * h));
    }
}

fn pine(b: &mut Builder, at: Transform, h: f32) {
    let bark = b.paint(Vec3::new(0.20, 0.11, 0.06), 0.0, 0.9);
    let leaf = b.paint(Vec3::new(0.07, 0.30, 0.14), 0.0, 0.85);
    let (cylinder, cone) = (b.kit.cylinder.clone(), b.kit.cone.clone());
    b.add(&cylinder, bark, at * put(0.0, h * 0.12, 0.0) * size(h * 0.09, h * 0.24, h * 0.09));
    for (y, k) in [(0.36, 0.52), (0.58, 0.40), (0.80, 0.26)] {
        b.add(&cone, leaf.clone(), at * put(0.0, y * h, 0.0) * size(k * h, 0.36 * h, k * h));
    }
}

/// A decoration piece.
pub fn decor(b: &mut Builder, p: &Piece) {
    debug_assert_eq!(p.kind, Kind::Decor);
    let h = p.m(1);
    let at = p.transform() * Transform::from_rotation(Quat::from_rotation_y(p.p[2] as f32 * TAU / 8.0));
    let paint = |default: Vec3| if p.tint == 0 { default } else { Vec3::from(TINTS[p.tint as usize].1) };
    let (cube, cylinder, ball, cone, torus) = (b.kit.cube.clone(), b.kit.cylinder.clone(), b.kit.ball.clone(), b.kit.cone.clone(), b.kit.torus.clone());
    match p.p[0] {
        0 => round_tree(b, at, h, (p.at.x + p.at.z).unsigned_abs() as usize),
        1 => pine(b, at, h),
        2 => {
            let mesh = b.meshes.add(boulder((p.at.x * 7 + p.at.z) as u32, 0.6, Vec3::new(1.0, 0.8, 0.9), 3));
            let m = b.paint(paint(Vec3::new(0.36, 0.33, 0.32)), 0.0, 0.9);
            b.add(&mesh, m, at * put(0.0, h * 0.3, 0.0) * size(h * 0.5, h * 0.5, h * 0.5));
        }
        3 => {
            let m = b.glow(paint(Vec3::new(0.35, 0.75, 1.0)), 1.6);
            for i in 0..5 {
                let k = [1.0, 0.7, 0.6, 0.5, 0.65][i];
                let turned = Quat::from_rotation_y(i as f32 * 1.35) * Quat::from_rotation_z(if i == 0 { 0.05 } else { 0.42 });
                b.add(&cone, m.clone(), at * Transform::from_rotation(turned) * put(0.0, h * k * 0.5, 0.0) * size(h * 0.24, h * k, h * 0.24));
            }
        }
        4 => {
            let m = b.paint(paint(Vec3::new(0.75, 0.70, 0.62)), 0.0, 0.6);
            b.add(&cylinder, m.clone(), at * put(0.0, h * 0.5, 0.0) * size(h * 0.16, h, h * 0.16));
            for y in [0.03, 0.97] {
                b.add(&cube, m.clone(), at * put(0.0, h * y, 0.0) * size(h * 0.26, h * 0.06, h * 0.26));
            }
        }
        5 => {
            let pole = b.paint(Vec3::splat(0.6), 0.9, 0.3);
            let cloth = b.glow(paint(Vec3::new(1.0, 0.25, 0.2)), 0.5);
            b.add(&cylinder, pole, at * put(0.0, h * 0.5, 0.0) * size(0.1, h, 0.1));
            for i in 0..4 {
                let k = i as f32;
                b.add(&cube, cloth.clone(), at * put(h * (0.07 + 0.11 * k), h * 0.86 - h * 0.01 * k, (k * 1.1).sin() * h * 0.02) * Transform::from_rotation(Quat::from_rotation_y((k * 1.1).cos() * 0.3)) * size(h * 0.115, h * (0.24 - 0.03 * k), 0.04));
            }
        }
        6 => {
            let stalk = b.paint(Vec3::new(0.85, 0.80, 0.70), 0.0, 0.8);
            let c = paint(Vec3::new(0.85, 0.10, 0.10));
            let (cap, spot) = (b.glow(c, 0.25), b.glow(Vec3::new(1.0, 0.95, 0.85), 0.7));
            b.add(&cylinder, stalk, at * put(0.0, h * 0.35, 0.0) * size(h * 0.18, h * 0.7, h * 0.18));
            b.add(&ball, cap, at * put(0.0, h * 0.72, 0.0) * size(h * 0.8, h * 0.45, h * 0.8));
            for i in 0..6 {
                let a = i as f32 * TAU / 6.0;
                b.add(&ball, spot.clone(), at * put(a.cos() * h * 0.27, h * 0.86, a.sin() * h * 0.27) * size(h * 0.12, h * 0.06, h * 0.12));
            }
        }
        7 => {
            let pole = b.paint(Vec3::splat(0.12), 0.8, 0.4);
            let m = b.glow(paint(Vec3::new(1.0, 0.75, 0.1)), 4.0);
            b.add(&cube, pole.clone(), at * put(0.0, h * 0.3, 0.0) * size(0.12, h * 0.6, 0.12));
            b.add(&cube, pole, at * put(0.0, h * 0.75, 0.0) * size(h * 0.12, h * 0.42, h * 0.62));
            for s in [-1.0, 1.0] {
                for (dz, lean) in [(0.0, 0.7), (0.0, -0.7)] {
                    b.add(&cube, m.clone(), at * put(s * h * 0.07, h * 0.75 + h * 0.085 * if lean > 0.0 { 1.0 } else { -1.0 }, dz - h * 0.10) * Transform::from_rotation(Quat::from_rotation_x(-lean)) * size(0.03, h * 0.05, h * 0.26));
                }
            }
        }
        8 => {
            let m = b.kit.surface(b.materials, 1, Skin::Wall, p.tint);
            let glow = b.glow(paint(Vec3::new(0.1, 0.85, 1.0)), 6.0);
            for (i, k) in [0.5, 0.36, 0.22].into_iter().enumerate() {
                let y = h * (0.18 + 0.32 * i as f32);
                b.add(&cube, m.clone(), at * put(0.0, y, 0.0) * size(h * k, h * 0.36, h * k));
                b.add(&cube, glow.clone(), at * put(0.0, y + h * 0.17, 0.0) * size(h * k + 0.05, h * 0.015, h * k + 0.05));
            }
            b.add(&cylinder, glow, at * put(0.0, h * 1.08, 0.0) * size(0.08, h * 0.16, 0.08));
        }
        _ => {
            let mesh = b.meshes.add(boulder((p.at.x + 3) as u32, 0.08, Vec3::ONE, 4));
            let c = paint(Vec3::new(0.9, 0.45, 0.25));
            let (m, ring) = (b.paint(c, 0.0, 0.7), b.glow(c, 0.6));
            let hub = b.holder(at * put(0.0, h, 0.0));
            b.commands.entity(hub).insert(Alive::Turn(Vec3::new(0.2, 1.0, 0.1).normalize(), 24.0));
            b.within(hub, |b| {
                b.add(&mesh, m, size(h * 0.4, h * 0.4, h * 0.4));
                b.add(&torus, ring, size(h * 0.72, h * 0.12, h * 0.72));
            });
        }
    }
}
