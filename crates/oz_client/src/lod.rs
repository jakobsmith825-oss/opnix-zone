//! Drawing no more than can be seen.
//!
//! Things are sculpted as finely as they look from arm's length, and most of them are never
//! that near. So each mesh gets coarser versions of itself, made on other threads the first
//! time it is used; every few frames each thing takes the one that suits how many pixels it
//! covers, and what the fog has or what is smaller than a pixel is not drawn at all.
//!
//! Add [`LodPlugin`], and run [`make`] and then [`choose`] each frame, after everything has been
//! put in its place. [`crate::pace`] says how generous to be.

use bevy::{
    prelude::*,
    render::{RenderApp, batching::gpu_preprocessing::{GpuPreprocessingMode, GpuPreprocessingSupport}, mesh::{Indices, VertexAttributeValues as V, skinning::SkinnedMesh}, primitives::Aabb, view::RenderLayers},
    tasks::{AsyncComputeTaskPool, Task, block_on, poll_once},
};
use std::{collections::HashMap, sync::Arc};

pub struct LodPlugin;

impl Plugin for LodPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Works>().init_resource::<Looked>();
    }

    /// Things change what they are made of here all the time, and Bevy 0.16 then loses count
    /// of its indirect draws now and again, which is the end of the game. Said one by one they
    /// are never miscounted.
    fn finish(&self, app: &mut App) {
        if let Some(mut can) = app.get_sub_app_mut(RenderApp).and_then(|r| r.world_mut().get_resource_mut::<GpuPreprocessingSupport>()) {
            can.max_supported_mode = can.min(GpuPreprocessingMode::PreprocessingOnly);
        }
    }
}

/// The width of a cell in each version after the first, in metres.
const CELLS: [f32; 5] = [0.011, 0.026, 0.065, 0.150, 0.340];

/// Not drawn at all from further off than this.
#[derive(Component, Clone, Copy)]
pub struct Reach(pub f32);

/// The versions of one thing, finest first.
#[derive(Component, Clone)]
pub struct Fine {
    all: Arc<Vec<Handle<Mesh>>>,
    now: usize,
}

/// No coarser than this one of its versions, however far off.
#[derive(Component, Clone, Copy)]
pub struct AtMost(pub usize);

/// Leaves things as they are.
#[derive(Component)]
pub struct AsItIs;

/// From where, and how closely, everything is looked at. The game says so each frame.
#[derive(Resource)]
pub struct Looked {
    pub at: Vec3,
    /// How wide one pixel is, a metre away.
    pub pixel: f32,
    /// Nothing is seen beyond this.
    pub end: f32,
    /// How much of its [`Reach`] each thing is given.
    pub reach: f32,
    /// What is further off than this is on some other stage, and is left alone.
    pub other: f32,
}
impl Default for Looked {
    fn default() -> Self {
        Self { at: Vec3::ZERO, pixel: 0.003, end: 340.0, reach: 1.0, other: f32::MAX }
    }
}

/// Of what is not looked at from [`Looked`], and is no business of this.
#[derive(Component)]
pub struct Elsewhere;

#[derive(Resource, Default)]
pub struct Works {
    ready: HashMap<AssetId<Mesh>, Arc<Vec<Handle<Mesh>>>>,
    making: HashMap<AssetId<Mesh>, Task<Vec<Mesh>>>,
    /// Those whose versions were made by hand, and are not let go.
    kept: std::collections::HashSet<AssetId<Mesh>>,
}

impl Works {
    pub fn busy(&self) -> bool {
        !self.making.is_empty()
    }

    /// Versions made by hand, finest first: one of them for each of [`CELLS`], and one before.
    pub fn keep(&mut self, all: [&Handle<Mesh>; CELLS.len() + 1]) {
        self.kept.insert(all[0].id());
        self.ready.insert(all[0].id(), Arc::new(all.map(Clone::clone).to_vec()));
    }
}

/// Whatever has appeared gets its coarser versions, as soon as there are any.
pub fn make(
    mut commands: Commands, mut works: ResMut<Works>, mut meshes: ResMut<Assets<Mesh>>, fresh: Query<(Entity, &Mesh3d), (Without<Fine>, Without<AsItIs>)>, all: Query<&Fine>, mut since: Local<u32>,
) {
    let Works { ready, making, kept } = &mut *works;
    let mut wait = 0;
    for (e, m) in &fresh {
        let id = m.0.id();
        if let Some(all) = ready.get(&id) {
            commands.entity(e).insert((Fine { all: all.clone(), now: 0 }, RenderLayers::layer(0)));
            continue;
        }
        wait += 1;
        if making.contains_key(&id) {
            continue;
        }
        let Some(mesh) = meshes.get(&m.0) else { continue };
        if mesh.count_vertices() < 240 {
            commands.entity(e).insert((AsItIs, RenderLayers::layer(0)));
            continue;
        }
        let mesh = mesh.clone();
        making.insert(id, AsyncComputeTaskPool::get().spawn(async move { versions(&mesh) }));
    }
    let done: Vec<_> = making.iter_mut().filter_map(|(id, t)| block_on(poll_once(t)).map(|m| (*id, m))).collect();
    for (id, made) in done {
        making.remove(&id);
        if let Some(first) = meshes.get_strong_handle(id) {
            ready.insert(id, Arc::new(std::iter::once(first).chain(made.into_iter().map(|m| meshes.add(m))).collect()));
        }
    }
    // What nobody uses any more is let go: only this table still holds it.
    *since += 1;
    if *since > 600 && wait == 0 {
        *since = 0;
        let used: std::collections::HashSet<_> = all.iter().map(|f| Arc::as_ptr(&f.all)).collect();
        ready.retain(|id, v| kept.contains(id) || used.contains(&Arc::as_ptr(v)));
    }
}

/// Each thing as fine as it needs to be from here.
#[allow(clippy::type_complexity)]
pub fn choose(
    eye: Res<Looked>, mut turn: Local<u32>,
    mut all: Query<(Entity, &GlobalTransform, &Aabb, &mut RenderLayers, Option<(&mut Fine, &mut Mesh3d)>, Option<&Reach>, Has<SkinnedMesh>, Option<&AtMost>), (Without<Camera>, Without<Elsewhere>)>,
) {
    *turn += 1;
    let (end, pixel) = (eye.end, eye.pixel);
    for (e, at, aabb, mut layers, fine, reach, skinned, most) in &mut all {
        // A third of them each frame is often enough.
        if !(e.index() + *turn).is_multiple_of(3) {
            continue;
        }
        let m = at.affine();
        let scale = m.matrix3.x_axis.length();
        let half = Vec3::from(aabb.half_extents);
        let near = {
            let p = m.inverse().transform_point3(eye.at) - Vec3::from(aabb.center);
            (p - p.clamp(-half, half)).length() * scale
        };
        if near > eye.other {
            if *layers != RenderLayers::layer(0) {
                *layers = RenderLayers::layer(0);
            }
            continue;
        }
        let small = half.length() * scale < near * pixel * 0.7;
        let gone = near > end || small || reach.is_some_and(|r| near > r.0 * eye.reach);
        let want = if gone { RenderLayers::none() } else { RenderLayers::layer(0) };
        if *layers != want {
            *layers = want;
        }
        if let (false, Some((mut f, mut mesh))) = (gone, fine) {
            // What is in the hand has the eye inside its box, and is still not nearer than this.
            let far = if skinned { (near - 0.4).max(0.0) } else { near.max(0.22) };
            let level = CELLS.iter().take(f.all.len() - 1).filter(|c| far * pixel * 2.2 > **c * scale).count().min(most.map_or(usize::MAX, |m| m.0));
            if level != f.now {
                f.now = level;
                mesh.0 = f.all[level].clone();
            }
        }
    }
}

/// The coarser versions of a mesh. One that saves nothing is the last again.
fn versions(mesh: &Mesh) -> Vec<Mesh> {
    let mut out: Vec<Mesh> = Vec::new();
    for cell in CELLS {
        let from = out.last().unwrap_or(mesh);
        out.push(coarser(from, cell).unwrap_or_else(|| from.clone()));
    }
    out
}

/// Corners that share a cell and face the same way become one.
pub fn coarser(mesh: &Mesh, cell: f32) -> Option<Mesh> {
    let Some(V::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { return None };
    let Some(V::Float32x3(normal)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else { return None };
    let color = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) { Some(V::Float32x4(c)) => Some(c), _ => None };
    let uv = match mesh.attribute(Mesh::ATTRIBUTE_UV_0) { Some(V::Float32x2(c)) => Some(c), _ => None };
    let joint = match mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX) { Some(V::Uint16x4(c)) => Some(c), _ => None };
    let weight = match mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT) { Some(V::Float32x4(c)) => Some(c), _ => None };
    let index: Vec<u32> = match mesh.indices() {
        Some(i) => i.iter().map(|i| i as u32).collect(),
        None => (0..at.len() as u32).collect(),
    };
    #[derive(Default)]
    struct Heap {
        at: Vec3,
        n: Vec3,
        c: Vec4,
        many: f32,
        like: usize,
    }
    // Made of separate flat pieces, its corners must still meet, so all in a cell share a place.
    let flat = uv.is_some();
    let mut meet: HashMap<[i32; 3], (Vec3, f32)> = HashMap::new();
    let mut find: HashMap<([i32; 3], u8, u32), u32> = HashMap::new();
    let mut heaps: Vec<Heap> = Vec::new();
    let mut to = Vec::with_capacity(at.len());
    for i in 0..at.len() {
        let (p, n) = (Vec3::from(at[i]), Vec3::from(normal[i]));
        let c = (p / cell).floor().as_ivec3().to_array();
        let a = n.abs();
        let way = if a.x > a.y && a.x > a.z { u8::from(n.x > 0.0) } else if a.y > a.z { 2 + u8::from(n.y > 0.0) } else { 4 + u8::from(n.z > 0.0) };
        let kind = uv.map_or(0, |u| u[i][0].to_bits() ^ u[i][1].to_bits().rotate_left(13));
        let k = *find.entry((c, way, kind)).or_insert_with(|| {
            heaps.push(Heap { like: i, ..Heap::default() });
            heaps.len() as u32 - 1
        });
        let h = &mut heaps[k as usize];
        h.at += p;
        h.n += n;
        h.c += color.map_or(Vec4::ONE, |c| Vec4::from(c[i]));
        h.many += 1.0;
        to.push(k);
        if flat {
            let m = meet.entry(c).or_default();
            m.0 += p;
            m.1 += 1.0;
        }
    }
    let mut kept: Vec<u32> = Vec::with_capacity(index.len() / 2);
    let mut seen = std::collections::HashSet::new();
    let place: Vec<Vec3> = heaps.iter().map(|h| {
        let own = h.at / h.many;
        if flat { meet.get(&(Vec3::from(at[h.like]) / cell).floor().as_ivec3().to_array()).map_or(own, |m| m.0 / m.1) } else { own }
    }).collect();
    for t in index.chunks_exact(3) {
        let [a, b, c] = [to[t[0] as usize], to[t[1] as usize], to[t[2] as usize]];
        if a == b || b == c || a == c {
            continue;
        }
        let area = (place[b as usize] - place[a as usize]).cross(place[c as usize] - place[a as usize]).length();
        let mut key = [a, b, c];
        key.sort_unstable();
        if area > cell * cell * 0.02 && seen.insert(key) {
            kept.extend([a, b, c]);
        }
    }
    if kept.len() * 5 > index.len() * 4 && mesh.indices().is_some() || kept.is_empty() {
        return None;
    }
    let mut out = Mesh::new(mesh.primitive_topology(), mesh.asset_usage)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, place.iter().map(|p| p.to_array()).collect::<Vec<_>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, heaps.iter().map(|h| h.n.normalize_or(Vec3::from(normal[h.like])).to_array()).collect::<Vec<_>>());
    if color.is_some() {
        out.insert_attribute(Mesh::ATTRIBUTE_COLOR, heaps.iter().map(|h| (h.c / h.many).to_array()).collect::<Vec<_>>());
    }
    if let Some(u) = uv {
        out.insert_attribute(Mesh::ATTRIBUTE_UV_0, heaps.iter().map(|h| u[h.like]).collect::<Vec<_>>());
    }
    if let (Some(j), Some(w)) = (joint, weight) {
        out.insert_attribute(Mesh::ATTRIBUTE_JOINT_INDEX, V::Uint16x4(heaps.iter().map(|h| j[h.like]).collect()));
        out.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, heaps.iter().map(|h| w[h.like]).collect::<Vec<_>>());
    }
    out.insert_indices(Indices::U32(kept));
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_coarser_ball_is_still_a_ball() {
        let ball = Sphere::new(0.2).mesh().uv(96, 64).with_removed_attribute(Mesh::ATTRIBUTE_UV_0);
        let many = |m: &Mesh| m.indices().map_or(0, |i| i.len()) / 3;
        let all = versions(&ball);
        assert!(many(&all[2]) * 8 < many(&ball), "{} of {}", many(&all[2]), many(&ball));
        let Some(V::Float32x3(at)) = all[2].attribute(Mesh::ATTRIBUTE_POSITION) else { panic!() };
        assert!(at.iter().all(|p| (Vec3::from(*p).length() - 0.2).abs() < 0.03));
    }
}
