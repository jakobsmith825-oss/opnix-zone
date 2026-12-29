//! Drawing no more than can be seen.
//!
//! Things are sculpted as finely as they look from arm's length, and most of them are never
//! that near. So each mesh gets coarser versions of itself, made on other threads the first
//! time it is used; every few frames each thing takes the one that suits how many pixels it
//! covers, and what the fog has or what is smaller than a pixel is not drawn at all.
//! `Set::Detail` says how generous to be, and `AUTO` lets the frame rate say it.

use super::{eye::{Eye, WorldEye}, options::{Options, Set}};
use bevy::{
    pbr::{DirectionalLightShadowMap, PointLightShadowMap}, prelude::*,
    render::{mesh::{Indices, VertexAttributeValues as V, skinning::SkinnedMesh}, primitives::Aabb, view::RenderLayers},
    tasks::{AsyncComputeTaskPool, Task, block_on, poll_once},
};
use std::{collections::HashMap, sync::Arc};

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

/// How much is worth drawing just now: nought is least and two is most.
#[derive(Resource)]
pub struct Worth {
    pub level: usize,
    slow: f32,
    fast: f32,
    /// How often AUTO has had to come down again, so that it does not go to and fro for ever.
    sorry: f32,
}
impl Default for Worth {
    fn default() -> Self {
        Self { level: 1, slow: 0.0, fast: 0.0, sorry: 1.0 }
    }
}
impl Worth {
    pub fn lights(&self) -> usize {
        [2, 4, 6][self.level]
    }
    pub fn moon_shadows(&self) -> bool {
        self.level > 0
    }
    /// The hand lamp's shadows are what makes a corridor frightening. They go last.
    pub fn lamp_shadows(&self) -> bool {
        self.level > 0
    }
    pub fn mist(&self) -> usize {
        [8, 14, 22][self.level]
    }
}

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

/// The frame rate decides, when it is asked to.
pub fn weigh(o: Res<Options>, time: Res<Time<Real>>, mut w: ResMut<Worth>, mut point: ResMut<PointLightShadowMap>, mut moon: ResMut<DirectionalLightShadowMap>) {
    let ask = o.n(Set::Detail) as usize;
    let was = w.level;
    if ask > 0 {
        w.level = ask - 1;
    } else {
        // One long frame is a door opening. Many are a machine that cannot keep up.
        let dt = time.delta_secs().min(0.1);
        w.slow = if dt > 1.0 / 42.0 { w.slow + dt } else { (w.slow - dt * 2.0).max(0.0) };
        w.fast = if dt < 1.0 / 56.0 { w.fast + dt } else { (w.fast - dt * 4.0).max(0.0) };
        if w.slow > 1.5 && w.level > 0 {
            w.level -= 1;
            w.sorry *= 3.0;
            (w.slow, w.fast) = (0.0, 0.0);
        } else if w.fast > 12.0 * w.sorry && w.level < 2 {
            w.level += 1;
            (w.slow, w.fast) = (0.0, 0.0);
        }
    }
    if was != w.level || w.is_added() {
        point.size = [256, 512, 1024][w.level];
        moon.size = [512, 1024, 2048][w.level];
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
    eye: Res<Eye>, o: Res<Options>, w: Res<Worth>, mut turn: Local<u32>, fog: Query<&DistanceFog, With<WorldEye>>,
    mut all: Query<(Entity, &GlobalTransform, &Aabb, &mut RenderLayers, Option<(&mut Fine, &mut Mesh3d)>, Option<&Reach>, Has<SkinnedMesh>, Option<&AtMost>), (Without<Camera>, Without<super::portrait::Sitter>)>,
) {
    *turn += 1;
    let end = fog.single().ok().map_or(340.0, |f| match f.falloff {
        FogFalloff::Linear { end, .. } => end,
        _ => 340.0,
    });
    // How wide a pixel is, a metre away; coarser machines look with bigger ones.
    let rows = if o.rows() == 0 { 1080.0 } else { o.rows() as f32 };
    let pixel = 1.37 / rows * [1.9, 1.3, 1.0][w.level];
    for (e, at, aabb, mut layers, fine, reach, skinned, most) in &mut all {
        // A third of them each frame is often enough.
        if (e.index() + *turn) % 3 != 0 {
            continue;
        }
        let m = at.affine();
        let scale = m.matrix3.x_axis.length();
        let half = Vec3::from(aabb.half_extents);
        let near = {
            let p = m.inverse().transform_point3(eye.at) - Vec3::from(aabb.center);
            (p - p.clamp(-half, half)).length() * scale
        };
        let small = half.length() * scale < near * pixel * 0.7;
        let gone = near > end || small || reach.is_some_and(|r| near > r.0 * [0.6, 0.85, 1.0][w.level]);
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
