//! What is seen through the windows: nine places to have a studio in.

use crate::{
    ink::{Canvas, cloud, hash, hex},
    shape::*,
    studio::Room,
};
use bevy::{asset::RenderAssetUsages, pbr::{NotShadowCaster, NotShadowReceiver}, prelude::*, render::mesh::{Indices, PrimitiveTopology}};
use std::f32::consts::{PI, TAU};

/// The light and air of a place.
pub struct View {
    pub sky: Vec3,
    /// How much of the sky gets into the room.
    pub spill: f32,
    pub sun: Vec3,
    pub sun_light: f32,
    /// How high the sun or moon stands, radians.
    pub high: f32,
    pub haze: Vec3,
    pub far: f32,
    /// From straight up, over the horizon, to straight down.
    dome: [u32; 3],
}

pub fn look(kind: u8) -> View {
    let v = |sky, spill, sun, sun_light, high, haze, far, dome| View { sky: hex(sky), spill, sun: hex(sun), sun_light, high, haze: hex(haze), far, dome };
    match kind {
        0 => v(0x7f8cff, 0.5, 0xa9b8ff, 60.0, 0.75, 0x1a1a38, 420.0, [0x05060f, 0x2b2350, 0x120d1e]),
        1 => v(0x7f9ac0, 0.45, 0x8fa6c8, 0.0, 0.8, 0x1b2532, 190.0, [0x0a0f18, 0x263445, 0x0f141c]),
        2 => v(0x8fd6b0, 0.7, 0xffc98a, 900.0, 0.5, 0x2f4a44, 130.0, [0x16304a, 0x7a8f78, 0x141c12]),
        3 => v(0xff9a6a, 1.5, 0xff8a4a, 5200.0, 0.28, 0xe08a6a, 700.0, [0x24306a, 0xff9a5a, 0x8a5a4a]),
        4 => v(0x9fc0ff, 0.9, 0xb9ccff, 420.0, 0.6, 0x3a4a6a, 220.0, [0x0a1430, 0x40588a, 0x3a4a6a]),
        5 => v(0x8a9cff, 0.35, 0xfff0dc, 2600.0, 0.55, 0x000000, 4000.0, [0x010104, 0x05040c, 0x010104]),
        6 => v(0xffb37a, 1.1, 0xffb070, 3400.0, 0.34, 0xc98a6a, 600.0, [0x2a2a5a, 0xf2a066, 0x6a4030]),
        7 => v(0x2fb8e0, 0.9, 0x6fe0ff, 700.0, 1.2, 0x06384a, 75.0, [0x1a8aa8, 0x07405a, 0x021420]),
        _ => v(0xbfe0ff, 2.2, 0xfff2d8, 9000.0, 0.85, 0xb8d4e6, 800.0, [0x3a80d0, 0xbfe0f2, 0x4d6b3a]),
    }
}

/// The way to the sun: always in at the first window there is.
pub fn sun_way(room: &Room, high: f32) -> Vec3 {
    let n = room.windows.iter().position(|w| *w > 0).unwrap_or(0);
    let flat = [Vec3::NEG_Z, Vec3::X, Vec3::Z, Vec3::NEG_X][n];
    let side = flat.cross(Vec3::Y);
    ((flat + side * 0.42).normalize() * high.cos() + Vec3::Y * high.sin()).normalize()
}

/// Falls (or rises) for ever, `high` metres round and round.
#[derive(Component)]
pub struct Weather {
    pub speed: f32,
    pub high: f32,
    pub sway: f32,
}

/// Turns slowly.
#[derive(Component)]
pub struct Drift(pub Vec3, pub f32);

pub fn weather(time: Res<Time>, mut falling: Query<(&Weather, &mut Transform), Without<Drift>>, mut drifting: Query<(&Drift, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (w, mut at) in &mut falling {
        at.translation.y = -(t * w.speed).rem_euclid(w.high);
        at.translation.x = (t * 0.7).sin() * w.sway;
    }
    for (d, mut at) in &mut drifting {
        at.rotation *= Quat::from_axis_angle(d.0, d.1 * time.delta_secs());
    }
}

fn dome(view: &View, sun: Vec3, kind: u8) -> Mesh {
    let (rows, around) = (40u32, 64u32);
    let (up, mid, down) = (hex(view.dome[0]), hex(view.dome[1]), hex(view.dome[2]));
    let mut at = Vec::new();
    let mut color = Vec::new();
    for r in 0..=rows {
        let a = r as f32 / rows as f32 * PI;
        for k in 0..=around {
            let b = k as f32 / around as f32 * TAU;
            let dir = Vec3::new(a.sin() * b.cos(), a.cos(), a.sin() * b.sin());
            let mut c = if dir.y > 0.0 { mid.lerp(up, dir.y.powf(0.55)) } else { mid.lerp(down, (-dir.y * 3.0).min(1.0).powf(0.6)) };
            let near = dir.dot(sun).max(0.0);
            c += view.sun * (near.powf(6.0) * 0.25 + near.powf(60.0) * 0.8) * (view.sun_light / 3000.0).min(1.0);
            // Clouds, thin near the top.
            if matches!(kind, 3 | 6 | 8 | 2) && dir.y > 0.02 {
                let q = Vec2::new(dir.x, dir.z) / (dir.y + 0.18) * 2.0;
                let m = ((cloud(q + 40.0, 4096, 5) - 0.5) * 3.2).clamp(0.0, 1.0) * (dir.y * 6.0).min(1.0) * (1.0 - dir.y * 0.7);
                c = c.lerp(view.sun * if kind == 8 { 0.95 } else { 0.55 } + mid * 0.4, m * 0.75);
            }
            at.push((dir * 900.0).to_array());
            color.push(c.extend(1.0).to_array());
        }
    }
    let ring = around + 1;
    let index = (0..rows).flat_map(|r| (0..around).flat_map(move |k| { let i = r * ring + k; [i, i + 1, i + ring + 1, i, i + ring + 1, i + ring] })).collect();
    let n = at.len();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::all())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; n])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, color)
        .with_inserted_indices(Indices::U32(index))
}

/// Somewhere round the room, never in it: `n`th of many, between two distances.
fn around(n: i32, near: f32, far: f32, seed: i32) -> Vec3 {
    let a = n as f32 * 2.399_963 + hash(n, seed) * 0.8;
    let r = near + (far - near) * hash(n, seed + 1).powf(0.7);
    Vec3::new(a.cos() * r, 0.0, a.sin() * r)
}

/// Rolling ground: height by place, coloured by height.
fn ground(s: &mut Shape, reach: f32, cells: i32, height: &dyn Fn(Vec2) -> f32, tone: &dyn Fn(Vec2, f32) -> Vec3) {
    let p = |i: i32, k: i32| {
        // Finer near the house.
        let f = |v: i32| { let t = v as f32 / cells as f32 * 2.0 - 1.0; t.abs().powf(1.8) * t.signum() * reach };
        let q = Vec2::new(f(i), f(k));
        Vec3::new(q.x, height(q), q.y)
    };
    for i in 0..cells {
        for k in 0..cells {
            let c = [p(i, k), p(i, k + 1), p(i + 1, k + 1), p(i + 1, k)];
            let mid = (c[0] + c[2]) * 0.5;
            let color = tone(mid.xz(), mid.y);
            s.tri(Matte, [c[0], c[1], c[2]], color).tri(Matte, [c[0], c[2], c[3]], color);
        }
    }
}

fn pine(s: &mut Shape, at: Vec3, high: f32, tone: Vec3, snow: bool) {
    s.lathe(Matte, at, &[(high * 0.03, 0.0), (high * 0.02, high * 0.4)], 7, 0.0, hex(0x3a2a20));
    for k in 0..5 {
        let y = high * (0.16 + 0.16 * k as f32);
        let r = high * (0.24 - 0.042 * k as f32);
        s.lathe(Matte, at + Vec3::Y * y, &[(r * 0.4, 0.02 * high), (r, 0.0), (r * 0.42, high * 0.13), (0.0, high * 0.23)], 9, 0.12, tone * (0.75 + 0.12 * k as f32));
        if snow {
            s.lathe(Matte, at + Vec3::Y * (y + high * 0.012), &[(r * 0.8, high * 0.05), (r * 0.4, high * 0.135), (0.0, high * 0.235)], 9, 0.1, Vec3::splat(0.75));
        }
    }
}

pub fn raise(commands: &mut Commands, root: Entity, room: &Room, looks: &Looks, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>) {
    if room.windows == [0; 4] {
        return;
    }
    let kind = room.outside;
    let view = look(kind);
    let sun = sun_way(room, view.high);
    let sky = materials.add(StandardMaterial { unlit: true, fog_enabled: false, cull_mode: None, ..default() });
    let bright = materials.add(StandardMaterial { base_color: LinearRgba::rgb(5.0, 5.0, 5.0).into(), unlit: true, fog_enabled: false, ..default() });
    let quiet = || (NotShadowCaster, NotShadowReceiver);
    commands.spawn((Mesh3d(meshes.add(dome(&view, sun, kind))), MeshMaterial3d(sky.clone()), quiet(), ChildOf(root)));
    let [w, h, d] = room.size;
    let near = (w * w + d * d).sqrt() * 0.5 + 1.5;
    let mut s = Shape::default();
    let mut far = Shape::default();
    // Sun or moon.
    let (disc, tone) = match kind { 0 | 4 => (16.0, hex(0xe9edff) * 0.7), 3 | 6 => (34.0, hex(0xffc07a)), 5 => (12.0, Vec3::ONE), 8 => (24.0, hex(0xfff6e0)), _ => (0.0, Vec3::ZERO) };
    if disc > 0.0 {
        far.ball(Glow, sun * 700.0, Vec3::splat(disc * 2.0), tone);
    }
    if matches!(kind, 0 | 4 | 5 | 6) {
        for n in 0..if kind == 5 { 1500 } else { 420 } {
            let y = if kind == 5 { hash(n, 4) * 2.0 - 1.0 } else { hash(n, 4).powf(0.8) * 0.95 + 0.05 };
            let a = hash(n, 5) * TAU;
            let r = (1.0f32 - y * y).max(0.0).sqrt();
            let dir = Vec3::new(a.cos() * r, y, a.sin() * r);
            let size = 0.6 + 2.0 * hash(n, 6).powi(6);
            let tint = Vec3::ONE.lerp(if hash(n, 7) > 0.5 { hex(0xffc9a0) } else { hex(0x9fc0ff) }, hash(n, 8));
            let (x, z) = dir.any_orthonormal_pair();
            let p = dir * 800.0;
            far.tri(Glow, [p + x * size, p - x * size * 0.6 + z * size, p - x * size * 0.6 - z * size], tint * (0.15 + 0.7 * hash(n, 9))).tri(Glow, [p + x * size, p - x * size * 0.6 - z * size, p - x * size * 0.6 + z * size], tint * (0.15 + 0.7 * hash(n, 9)));
        }
    }
    match kind {
        0 | 1 => {
            // High up in a tower: roofs below, windows all round.
            let mut wall = Canvas::new(256, 256, hex(0x0b0c14));
            let mut lit = Canvas::new(256, 256, Vec3::ZERO);
            for y in 0..32 {
                for x in 0..32 {
                    let r = hash(x + 5, y * 3 + 1);
                    let at = Vec2::new(x as f32 * 8.0 + 4.0, y as f32 * 8.0 + 4.0);
                    wall.slab(at, Vec2::new(5.0, 5.0), 0.0, hex(0x1a2236), 1.0);
                    // Whole floors are left on, and single rooms.
                    if r > 0.74 || hash(y, 77) > 0.93 {
                        let c = [0xffc98a, 0xffe2b8, 0xffa860, 0xbfd8ff, 0xfff0dc][(hash(x, y + 90) * 4.99) as usize];
                        lit.slab(at, Vec2::new(5.0, 4.4), 0.0, hex(c) * (0.35 + 0.65 * hash(x + 40, y)), 1.0);
                    }
                }
            }
            let tower = materials.add(StandardMaterial { base_color_texture: Some(images.add(wall.image(true))), emissive_texture: Some(images.add(lit.image(true))), emissive: LinearRgba::rgb(3.2, 3.2, 3.2), perceptual_roughness: 0.4, ..default() });
            let mut m = Shape::default();
            for n in 0..340 {
                let p = around(n, near + 16.0, 360.0, 3);
                let far = p.length();
                let wide = 9.0 + 16.0 * hash(n, 11);
                let deep = 9.0 + 16.0 * hash(n, 12);
                let top = -34.0 + 74.0 * hash(n, 13).powf(1.8) * (far / 90.0).clamp(0.3, 1.25) + if hash(n, 14) > 0.93 { 40.0 } else { 0.0 };
                let foot = -95.0;
                m.with(Transform::from_xyz(p.x, 0.0, p.z).with_rotation(Quat::from_rotation_y((hash(n, 15) * 4.0).floor() * PI * 0.5 + 0.12)), |m| {
                    let u = 1.0 / 26.0;
                    for (n, a, b, l) in [(Vec3::Z, Vec3::X, deep, wide), (Vec3::NEG_Z, Vec3::NEG_X, deep, wide), (Vec3::X, Vec3::NEG_Z, wide, deep), (Vec3::NEG_X, Vec3::Z, wide, deep)] {
                        let c = [(-0.5, foot), (0.5, foot), (0.5, top), (-0.5, top)].map(|(x, y)| n * b * 0.5 + a * l * x + Vec3::Y * y);
                        m.quad(Matte, c, Vec3::splat(u));
                    }
                });
                s.slab(Matte, p + Vec3::Y * (top + 0.2), Vec3::new(wide * 1.0, 0.8, deep * 1.0), 0.0, hex(0x10121a));
                if hash(n, 16) > 0.8 {
                    s.stick(Matte, p + Vec3::Y * top, p + Vec3::Y * (top + 9.0), 0.15, hex(0x20222a));
                    far_dot(&mut s, p + Vec3::Y * (top + 9.2), 0.5, hex(0xff3040));
                }
                if hash(n, 17) > 0.86 && far < 170.0 {
                    // A sign down the side of it.
                    let c = hex([0xff4dc4, 0x2fe6ff, 0xff8a3a, 0x9a4dff, 0x3dffb0][(hash(n, 18) * 4.99) as usize]);
                    let way = -p.normalize();
                    s.with(Transform::from_translation(p.with_y(top - 12.0) + way * (wide.max(deep) * 0.72)).looking_to(way, Vec3::Y), |s| {
                        for k in 0..5 {
                            s.slab(Glow, Vec3::new(0.0, 4.5 - k as f32 * 2.3, 0.0), Vec3::new(1.7, 1.6, 0.3), 0.2, c * (0.5 + 0.5 * hash(k, n)));
                        }
                    });
                }
            }
            // Lit from the streets.
            for n in 0..200 {
                let p = around(n, near + 6.0, 260.0, 31).with_y(-92.0);
                s.slab(Glow, p, Vec3::new(24.0 * hash(n, 1) + 2.0, 0.2, 1.2), 0.0, hex(if n % 3 == 0 { 0xff5a3a } else { 0xffc07a }) * 0.6);
            }
            let mut mesh = m.raw();
            // (The windows are counted in metres, not stretched.)
            if let Some(bevy::render::mesh::VertexAttributeValues::Float32x2(uv)) = mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0) {
                uv.iter_mut().for_each(|v| { v[0] /= 80.0; v[1] /= 96.0 });
            }
            if let Some(bevy::render::mesh::VertexAttributeValues::Float32x4(c)) = mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR) {
                c.iter_mut().for_each(|v| *v = [1.0; 4]);
            }
            commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(tower), quiet(), ChildOf(root)));
            // The roof we stand on.
            s.slab(Matte, Vec3::new(0.0, -0.4, 0.0), Vec3::new(w + 9.0, 0.7, d + 9.0), 0.05, hex(0x2a2c33));
            for (x, z, sx, sz) in [(0.0, -1.0, 1.0, 0.0), (0.0, 1.0, 1.0, 0.0), (1.0, 0.0, 0.0, 1.0), (-1.0, 0.0, 0.0, 1.0)] {
                let (hx, hz) = (w * 0.5 + 4.2, d * 0.5 + 4.2);
                s.slab(Metal, Vec3::new(x * hx, 0.95, z * hz), Vec3::new(sx * hx * 2.0 + 0.05, 0.05, sz * hz * 2.0 + 0.05), 0.02, hex(0x3b3e47));
                for k in -4..=4 {
                    let k = k as f32 / 4.0;
                    s.slab(Metal, Vec3::new(x * hx + sx * k * hx, 0.45, z * hz + sz * k * hz), Vec3::new(0.04, 1.0, 0.04), 0.01, hex(0x3b3e47));
                }
            }
        }
        2 | 4 => {
            let snow = kind == 4;
            let hills = move |p: Vec2| { let r = p.length(); (cloud(p * 0.03 + 60.0, 4096, 4) - 0.47) * 13.0 * ((r - near) / 24.0).clamp(0.0, 1.0) + ((r - 90.0) * 0.16).max(0.0) - 0.25 };
            ground(&mut s, 260.0, 70, &hills, &move |p, y| if snow { Vec3::splat(0.72 + 0.1 * hash(p.x as i32, p.y as i32)) * Vec3::new(0.95, 0.98, 1.08) } else { hex(0x2f4a24) * (0.7 + 0.6 * hash(p.x as i32, p.y as i32)) + Vec3::new(0.01, 0.0, 0.0) * y.max(0.0) });
            for n in 0..if snow { 240 } else { 330 } {
                let p = around(n, near + 3.0, 120.0, 41);
                let high = 5.0 + 8.0 * hash(n, 3);
                let p = p.with_y(hills(p.xz()) - 0.2);
                if snow || hash(n, 5) > 0.35 {
                    pine(&mut s, p, high, hex(0x24503a) * (0.6 + 0.6 * hash(n, 4)), snow);
                } else {
                    s.tube(Matte, &[p, p + Vec3::new(0.2, high * 0.4, 0.1), p + Vec3::new(-0.1, high * 0.7, 0.3)], |t| high * 0.035 * (1.2 - t), 7, hex(0x4a3626));
                    for k in 0..7 {
                        let o = Vec3::new(hash(n, k) - 0.5, hash(k, n) * 0.6, hash(n + 7, k) - 0.5) * high * 0.42;
                        s.ball(Matte, p + Vec3::Y * high * 0.72 + o, Vec3::splat(high * 0.34), hex(if hash(n, 9) > 0.6 { 0x8a8a34 } else { 0x3f7034 }) * (0.6 + 0.6 * hash(k, n + 3)));
                    }
                }
            }
            for n in 0..90 {
                let p = around(n, near + 1.0, 40.0, 51);
                let p = p.with_y(hills(p.xz()));
                if snow {
                    s.ball(Matte, p, Vec3::new(1.2, 0.5, 1.0) * (0.4 + hash(n, 3)), Vec3::splat(0.78));
                } else {
                    for k in 0..5 {
                        s.leaf(p, Vec3::new(hash(n, k) - 0.5, 1.0, hash(k, n) - 0.5), 0.7, 0.16, 1.4, hex(0x4d7a34));
                    }
                }
            }
            if snow {
                // A cabin with its lights on, down in the valley.
                let p = Vec3::new(-24.0, 0.0, -34.0);
                let y = hills(p.xz());
                s.with(Transform::from_translation(p.with_y(y)).with_rotation(Quat::from_rotation_y(0.6)), |s| {
                    s.slab(Wood, Vec3::Y * 1.5, Vec3::new(7.0, 3.0, 5.0), 0.05, hex(0x4a3020));
                    for x in [-1.0, 1.0] {
                        s.with(Transform::from_xyz(0.0, 3.9, x * 1.5).with_rotation(Quat::from_rotation_x(x * 0.72)), |s| { s.slab(Matte, Vec3::ZERO, Vec3::new(8.0, 0.3, 4.2), 0.05, Vec3::splat(0.8)); });
                        s.slab(Glow, Vec3::new(x * 1.8, 1.7, 2.52), Vec3::new(1.2, 1.1, 0.05), 0.02, hex(0xffb066) * 0.8);
                    }
                });
            } else {
                for n in 0..70 {
                    let p = around(n, near + 1.0, 26.0, 61);
                    far_dot(&mut s, p.with_y(0.4 + 2.6 * hash(n, 5)), 0.03, hex(0xd8ff6a));
                }
            }
        }
        3 => {
            let way = Vec3::new(sun.x, 0.0, sun.z).normalize();
            let shore = move |p: Vec2| { let a = p.dot(way.xz()); (-(a - near - 12.0) * 0.075).min(0.0) + (cloud(p * 0.12 + 90.0, 4096, 3) - 0.45) * 0.7 * ((p.length() - near) / 8.0).clamp(0.0, 1.0) + ((-a - 20.0) * 0.12).max(0.0) - 0.2 };
            ground(&mut s, 300.0, 72, &shore, &|p, y| hex(0xe8c48a) * (0.75 + 0.2 * hash((p.x * 3.0) as i32, (p.y * 3.0) as i32)) * if y < -0.75 { 0.6 } else { 1.0 });
            let sea = materials.add(StandardMaterial { base_color: LinearRgba::new(0.02, 0.12, 0.17, 0.93).into(), alpha_mode: AlphaMode::Blend, perceptual_roughness: 0.16, reflectance: 0.9, normal_map_texture: Some(images.add(Canvas::bumps(256, 256, 3.0, |x, y| cloud(Vec2::new(x as f32, y as f32) / 256.0 * 8.0, 8, 4)))), ..default() });
            let mut plane = Plane3d::default().mesh().size(1600.0, 1600.0).build();
            if let Some(bevy::render::mesh::VertexAttributeValues::Float32x2(uv)) = plane.attribute_mut(Mesh::ATTRIBUTE_UV_0) {
                uv.iter_mut().for_each(|v| *v = [v[0] * 260.0, v[1] * 260.0]);
            }
            let plane = plane.clone().with_generated_tangents().unwrap_or(plane);
            commands.spawn((Mesh3d(meshes.add(plane)), MeshMaterial3d(sea), Transform::from_xyz(0.0, -0.95, 0.0), quiet(), ChildOf(root)));
            for n in 0..26 {
                let p = around(n, near + 2.5, 46.0, 71);
                if p.xz().dot(way.xz()) > near + 9.0 {
                    continue;
                }
                let p = p.with_y(shore(p.xz()) - 0.1);
                let bend = Vec3::new(hash(n, 1) - 0.5, 0.0, hash(n, 2) - 0.5) * 3.0 + way;
                let high = 5.0 + 3.0 * hash(n, 3);
                let line: Vec<Vec3> = (0..=8).map(|k| { let t = k as f32 / 8.0; p + bend * t * t + Vec3::Y * high * t }).collect();
                s.tube(Matte, &line, |t| 0.19 - 0.09 * t, 9, hex(0x7a5a40));
                for k in 0..13 {
                    let a = k as f32 / 13.0 * TAU;
                    s.leaf(line[8], Vec3::new(a.cos(), 0.35 + 0.4 * hash(k, n), a.sin()), 2.6, 0.5, 1.5, hex(0x2f6a3a) * (0.7 + 0.5 * hash(n, k)));
                }
            }
            // A boat, a long way out.
            s.with(Transform::from_translation(way * 150.0 + way.cross(Vec3::Y) * 40.0 - Vec3::Y * 0.9), |s| {
                s.slab(Matte, Vec3::Y * 0.7, Vec3::new(9.0, 1.6, 2.6), 0.4, hex(0xe9dfc8));
                s.tri(Matte, [Vec3::new(-0.4, 1.8, 0.0), Vec3::new(4.0, 2.0, 0.0), Vec3::new(-0.2, 13.0, 0.0)], Vec3::splat(0.8)).tri(Matte, [Vec3::new(4.0, 2.0, 0.0), Vec3::new(-0.4, 1.8, 0.0), Vec3::new(-0.2, 13.0, 0.0)], Vec3::splat(0.8));
            });
        }
        5 => {
            let mut c = Canvas::new(512, 256, Vec3::ZERO);
            for (n, p) in c.px.iter_mut().enumerate() {
                let (x, y) = ((n % 512) as f32 / 512.0, (n / 512) as f32 / 256.0);
                let warp = cloud(Vec2::new(x * 8.0, y * 8.0), 8, 4);
                let band = ((y * 22.0 + warp * 2.6).sin() * 0.5 + 0.5) * 0.7 + 0.3 * cloud(Vec2::new(x * 16.0, y * 48.0), 16, 4);
                *p = hex(0x6a3a5a).lerp(hex(0xffb98a), band).lerp(hex(0x2a5a8a), (y * 5.0).sin().max(0.0) * 0.4);
            }
            let skin = materials.add(StandardMaterial { base_color_texture: Some(images.add(c.image(true))), perceptual_roughness: 0.9, fog_enabled: false, ..default() });
            let n = room.windows.iter().position(|w| *w > 0).unwrap_or(0);
            let ahead = [Vec3::NEG_Z, Vec3::X, Vec3::Z, Vec3::NEG_X][n];
            let at = ahead * 300.0 + ahead.cross(Vec3::Y) * -90.0 + Vec3::Y * 10.0;
            commands.spawn((Mesh3d(meshes.add(Sphere::new(95.0).mesh().uv(64, 40))), MeshMaterial3d(skin), Transform::from_translation(at).with_rotation(Quat::from_rotation_x(-1.25)), Drift(Vec3::Z, 0.006), quiet(), ChildOf(root)));
            far.with(Transform::from_translation(at).with_rotation(Quat::from_euler(EulerRot::XYZ, 0.35, 0.0, 0.22)), |s| {
                for (r, c) in [(128.0, 0xd8b090), (138.0, 0x9a7a70), (147.0, 0xe8cdb0), (160.0, 0x7a6a78)] {
                    s.lathe(Matte, Vec3::ZERO, &[(r + 7.0, 0.0), (r, 0.05)], 96, 0.0, hex(c)).lathe(Matte, Vec3::ZERO, &[(r, -0.05), (r + 7.0, 0.0)], 96, 0.0, hex(c));
                }
            });
            far.ball(Matte, at + ahead.cross(Vec3::Y) * 190.0 + Vec3::Y * 60.0 - ahead * 60.0, Vec3::splat(26.0), hex(0x9aa0b0));
            for n in 0..60 {
                let p = around(n, near + 30.0, 170.0, 81).with_y((hash(n, 1) - 0.5) * 90.0);
                s.with(Transform::from_translation(p).with_rotation(Quat::from_euler(EulerRot::XYZ, hash(n, 2) * 6.0, hash(n, 3) * 6.0, 0.0)), |s| { s.lathe(Matte, Vec3::ZERO, &[(0.0, -1.0), (0.8, -0.5), (1.0, 0.2), (0.5, 0.9), (0.0, 1.0)], 7, 0.15, hex(0x6a6470) * (0.5 + hash(n, 4))); });
            }
            // The rest of the station.
            for (a, long) in [(0.9, 26.0), (2.6, 34.0), (4.4, 22.0)] {
                let o = Vec3::new(f32::cos(a), -0.1, f32::sin(a));
                s.stick(Metal, o * (near + 1.0) - Vec3::Y * 1.5, o * (near + long) - Vec3::Y * 1.5, 0.35, hex(0x9aa0aa));
                for side in [-1.0, 1.0] {
                    let c = o * (near + long - 6.0) + o.cross(Vec3::Y) * side * 5.5 - Vec3::Y * 1.4;
                    s.with(Transform::from_translation(c).looking_to(o, Vec3::Y), |s| { s.slab(Gloss, Vec3::ZERO, Vec3::new(9.0, 0.08, 4.6), 0.02, hex(0x1c2f6a)); (-4..=4).for_each(|k| { s.slab(Metal, Vec3::new(k as f32 * 1.05, 0.05, 0.0), Vec3::new(0.05, 0.02, 4.6), 0.0, hex(0xc9ccd2)); }); });
                }
            }
        }
        6 => {
            let dunes = move |p: Vec2| { let r = ((p.length() - near) / 26.0).clamp(0.0, 1.0); ((p.x * 0.055 + cloud(p * 0.02 + 30.0, 4096, 3) * 6.0).sin().abs().powf(1.4) * 6.0 - 1.6) * r - 0.2 };
            ground(&mut s, 420.0, 84, &dunes, &|p, y| hex(0xd9955a) * (0.72 + 0.05 * y.clamp(-1.0, 4.0) + 0.1 * hash(p.x as i32, p.y as i32)));
            for n in 0..14 {
                let p = around(n, 150.0, 340.0, 91);
                let r = 16.0 + 26.0 * hash(n, 1);
                let high = 24.0 + 46.0 * hash(n, 2);
                s.lathe(Matte, p - Vec3::Y * 3.0, &[(r * 1.5, 0.0), (r * 1.1, high * 0.35), (r, high * 0.4), (r * 0.94, high * 0.94), (r * 0.8, high), (0.0, high)], 13, 0.13, hex(0xa8553a) * (0.7 + 0.5 * hash(n, 3)));
            }
            for n in 0..30 {
                let p = around(n, near + 3.0, 60.0, 95);
                let p = p.with_y(dunes(p.xz()) - 0.1);
                let high = 1.6 + 2.6 * hash(n, 4);
                let green = hex(0x4d6b3a);
                s.lathe(Matte, p, &[(0.2, 0.0), (0.24, high * 0.4), (0.21, high * 0.9), (0.0, high)], 14, 0.12, green);
                for side in [-1.0, 1.0] {
                    if hash(n, 5 + side as i32) > 0.35 {
                        let y = high * (0.35 + 0.2 * hash(n, 8));
                        s.tube(Matte, &[p + Vec3::Y * y, p + Vec3::new(side * 0.45, y + 0.05, 0.0), p + Vec3::new(side * 0.62, y + 0.3, 0.0), p + Vec3::new(side * 0.62, y + 0.9, 0.0)], |_| 0.13, 10, green);
                    }
                }
            }
        }
        7 => {
            let bed = move |p: Vec2| (cloud(p * 0.09 + 10.0, 4096, 4) - 0.45) * 5.0 * ((p.length() - near) / 9.0).clamp(0.0, 1.0) - 1.1;
            ground(&mut s, 90.0, 60, &bed, &|p, _| hex(0x6aa0a0) * (0.45 + 0.3 * hash(p.x as i32, p.y as i32)));
            for n in 0..130 {
                let p = around(n, near + 1.2, 42.0, 101);
                let p = p.with_y(bed(p.xz()) - 0.1);
                match n % 4 {
                    0 => {
                        let high = 4.0 + 8.0 * hash(n, 2);
                        let line: Vec<Vec3> = (0..=14).map(|k| { let t = k as f32 / 14.0; p + Vec3::new((t * 5.0 + n as f32).sin() * 0.45, high * t, (t * 4.0).cos() * 0.4) }).collect();
                        for q in line.iter().skip(1) {
                            for k in 0..2 {
                                let a = hash(k, (q.y * 9.0) as i32) * TAU;
                                s.leaf(*q, Vec3::new(a.cos(), 0.8, a.sin()), 0.9, 0.2, 0.4, hex(0x3a7a4a) * (0.6 + 0.6 * hash(n, k)));
                            }
                        }
                    }
                    1 => {
                        let c = hex([0xff6a7a, 0xffa860, 0xc77aff, 0xff5fc0][(hash(n, 3) * 3.99) as usize]);
                        for k in 0..9 {
                            let a = k as f32 / 9.0 * TAU;
                            let o = Vec3::new(a.cos() * (0.3 + 0.5 * hash(k, n)), 0.7 + 0.8 * hash(n, k), a.sin() * (0.3 + 0.5 * hash(k, n)));
                            s.stick(Matte, p, p + o, 0.05, c * 0.7).ball(Glow, p + o, Vec3::splat(0.12), c * 0.25);
                        }
                    }
                    2 => { s.ball(Matte, p, Vec3::new(1.6, 1.0, 1.3) * (0.5 + hash(n, 6)), hex(0x3a5560)); }
                    _ => {
                        for k in 0..6 {
                            s.leaf(p, Vec3::new(hash(n, k) - 0.5, 1.5, hash(k, n) - 0.5), 1.1, 0.12, 0.2, hex(0x8a3a5a));
                        }
                    }
                }
            }
            let mut school = Shape::default();
            for n in 0..150 {
                let a = n as f32 / 150.0 * TAU + hash(n, 1) * 0.3;
                let r = near + 8.0 + 7.0 * hash(n, 2);
                let c = hex(if n % 5 == 0 { 0xffc04a } else { 0x9fd8e8 });
                school.with(Transform::from_xyz(a.cos() * r, 1.0 + 3.5 * hash(n, 3), a.sin() * r).with_rotation(Quat::from_rotation_y(-a + PI * 0.5)), |s| {
                    s.ball(Satin, Vec3::ZERO, Vec3::new(0.34, 0.15, 0.07), c).tri(Satin, [Vec3::new(-0.14, 0.0, 0.0), Vec3::new(-0.27, 0.09, 0.0), Vec3::new(-0.27, -0.09, 0.0)], c).tri(Satin, [Vec3::new(-0.14, 0.0, 0.0), Vec3::new(-0.27, -0.09, 0.0), Vec3::new(-0.27, 0.09, 0.0)], c);
                });
            }
            let e = commands.spawn((Transform::IDENTITY, Visibility::Inherited, Drift(Vec3::Y, 0.045), ChildOf(root))).id();
            school.meshes(meshes).spawn(commands, looks, e);
        }
        _ => {
            let hills = move |p: Vec2| { let r = p.length(); (cloud(p * 0.018 + 20.0, 4096, 4) - 0.46) * 26.0 * ((r - near) / 60.0).clamp(0.0, 1.0) + ((r - 160.0) * 0.12).max(0.0) - 0.2 };
            ground(&mut s, 420.0, 80, &hills, &|p, y| hex(0x6a9a3a) * (0.75 + 0.3 * hash(p.x as i32, p.y as i32)) + Vec3::new(0.02, 0.01, 0.0) * (y * 0.2).clamp(0.0, 2.0));
            for n in 0..900 {
                let p = around(n, near + 0.6, 26.0, 111);
                let p = p.with_y(hills(p.xz()));
                let c = [0xff5f6a, 0xffe04a, 0xffffff, 0xb48aff, 0xff9ad0][(hash(n, 3) * 4.99) as usize];
                let y = 0.3 + 0.25 * hash(n, 4);
                s.stick(Matte, p, p + Vec3::Y * y, 0.006, hex(0x4d7a34)).ball(Matte, p + Vec3::Y * y, Vec3::new(0.1, 0.05, 0.1), hex(c));
            }
            for n in 0..34 {
                let p = around(n, near + 12.0, 190.0, 121);
                let p = p.with_y(hills(p.xz()) - 0.3);
                let high = 7.0 + 5.0 * hash(n, 1);
                s.tube(Matte, &[p, p + Vec3::Y * high * 0.5], |t| high * 0.05 * (1.2 - 0.6 * t), 8, hex(0x5a4030));
                for k in 0..10 {
                    let o = Vec3::new(hash(n, k) - 0.5, hash(k, n) * 0.5, hash(n + 7, k) - 0.5) * high * 0.6;
                    s.ball(Matte, p + Vec3::Y * high * 0.6 + o, Vec3::splat(high * 0.42), hex(0x4f8a34) * (0.7 + 0.5 * hash(k, n + 3)));
                }
            }
        }
    }
    for (shape, glow) in [(s, None), (far, Some(bright))] {
        for (finish, mesh) in shape.meshes(meshes).0 {
            let material = match (&glow, finish) { (Some(g), Glow) => g.clone(), (Some(_), _) => looks.finish[Matte as usize].clone(), _ => looks.finish[finish as usize].clone() };
            commands.spawn((Mesh3d(mesh), MeshMaterial3d(material), quiet(), ChildOf(root)));
        }
    }
    // Rain, snow, bubbles, dust: never inside.
    let (count, long, thick, tone, speed, sway) = match kind { 1 => (2600, 0.5, 0.004, hex(0xbfd4ff) * 0.35, 9.5, 0.0), 4 => (2600, 0.035, 0.03, Vec3::splat(0.6), 1.0, 0.7), 7 => (700, 0.04, 0.035, hex(0xbff4ff) * 0.5, -0.7, 0.25), 5 | 0 => (0, 0.0, 0.0, Vec3::ZERO, 0.0, 0.0), _ => (350, 0.012, 0.012, hex(0xffe9b8) * 0.5, 0.06, 0.4) };
    if count > 0 {
        let high = h.max(3.0) + 9.0;
        let mut s = Shape::default();
        for n in 0..count {
            let p = Vec3::new((hash(n, 1) - 0.5) * (w + 34.0), hash(n, 2) * high * 2.0 - 3.0, (hash(n, 3) - 0.5) * (d + 34.0));
            if p.x.abs() < w * 0.5 + 0.8 + sway && p.z.abs() < d * 0.5 + 0.8 {
                continue;
            }
            // (Each is drawn twice, one height apart, so going round does not show.)
            let p = p.with_y(p.y.rem_euclid(high) - 3.0);
            let side = Vec3::new(p.z, 0.0, -p.x).normalize_or(Vec3::X) * thick * 0.5;
            for y in [0.0, high] {
                let p = p + Vec3::Y * y;
                s.quad(Matte, [p - side, p + side, p + side + Vec3::Y * long, p - side + Vec3::Y * long], tone);
            }
        }
        let drops = materials.add(StandardMaterial { unlit: true, cull_mode: None, ..default() });
        commands.spawn((Mesh3d(s.one(meshes)), MeshMaterial3d(drops), Weather { speed, high, sway }, quiet(), bevy::render::view::NoFrustumCulling, ChildOf(root)));
    }
}

fn far_dot(s: &mut Shape, at: Vec3, r: f32, c: Vec3) {
    s.slab(Glow, at, Vec3::splat(r * 2.0), r * 0.5, c);
}
