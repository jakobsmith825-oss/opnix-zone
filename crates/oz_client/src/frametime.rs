//! `OPNIX_FRAMETIME=secs`: a developer's frame-cost probe. Once the match is live it counts
//! frames for that many seconds (after a 3 s settle) and prints the mean, 95th percentile and
//! worst frame time, the meshes in the world and how many of their triangles are drawn, for
//! comparing art passes. With `OZ_TOUR` set the camera visits the same views every run.

use bevy::{prelude::*, render::view::ViewVisibility};
use oz_sim::prelude::*;

pub struct FrameTimePlugin;

impl Plugin for FrameTimePlugin {
    fn build(&self, app: &mut App) {
        if std::env::var("OPNIX_FRAMETIME").is_ok() {
            app.add_systems(Last, probe);
        }
        if std::env::var("OPNIX_SPIKES").is_ok() {
            app.add_systems(Last, spikes);
        }
    }
}

/// `OPNIX_SPIKES=ms`: prints every frame longer than that with the screen it fell on, in the
/// menus too, for finding hitches when a mode or map changes.
fn spikes(time: Res<Time<Real>>, screen: Res<crate::ui::Screen>, phase: Res<State<MatchPhase>>, state: Option<Res<MatchState>>, mut limit: Local<Option<f32>>) {
    let limit = *limit.get_or_insert_with(|| std::env::var("OPNIX_SPIKES").ok().and_then(|s| s.parse().ok()).unwrap_or(50.0));
    let ms = time.delta_secs() * 1000.0;
    if ms > limit {
        eprintln!("SPIKE at {:.2} s: {ms:.0} ms, {:?} {:?} {:?}", time.elapsed_secs(), *screen, phase.get(), state.map(|s| s.phase));
    }
}

#[derive(Default)]
struct Probe {
    clock: f32,
    frames: Vec<f32>,
    /// Triangles that passed culling (camera or any shadow view), summed over frames.
    drawn: u64,
    done: bool,
}

/// What a mesh is part of, for the breakdown.
type Belongs<'w, 's> = Query<'w, 's, (Option<&'static ChildOf>, Has<oz_sim::war::vehicle::VehicleBody>, Has<Player>, Option<&'static crate::statics::Tier>, Has<crate::bushes::Bush>, Option<&'static Name>)>;

fn probe(time: Res<Time<Real>>, state: Option<Res<MatchState>>, meshes: Query<(Entity, &Mesh3d, &ViewVisibility)>, belongs: Belongs, assets: Res<Assets<Mesh>>, mut probe: Local<Probe>) {
    let Some(state) = state else { return };
    if probe.done || !matches!(state.phase, Phase::Live | Phase::Night) {
        return;
    }
    let span = std::env::var("OPNIX_FRAMETIME").ok().and_then(|s| s.parse().ok()).unwrap_or(10.0f32);
    let dt = time.delta_secs();
    probe.clock += dt;
    if probe.clock < 3.0 {
        return;
    }
    let triangles = |mesh: &Mesh3d| assets.get(&mesh.0).map_or(0, |m| m.indices().map_or(m.count_vertices(), |i| i.len()) as u64 / 3);
    probe.frames.push(dt);
    probe.drawn += meshes.iter().filter(|(.., seen)| seen.get()).map(|(_, mesh, _)| triangles(mesh)).sum::<u64>();
    if probe.clock >= 3.0 + span {
        let count = probe.frames.len();
        let mean = probe.frames.iter().sum::<f32>() / count as f32;
        probe.frames.sort_by(f32::total_cmp);
        let at = |f: f32| probe.frames[((count - 1) as f32 * f) as usize] * 1000.0;
        let total: u64 = meshes.iter().map(|(_, mesh, _)| triangles(mesh)).sum();
        eprintln!(
            "FRAMETIME frames {count} mean {:.1} ms p95 {:.1} ms worst {:.1} ms meshes {} triangles {}k drawn {}k",
            mean * 1000.0, at(0.95), at(1.0), meshes.iter().count(), total / 1000, probe.drawn / count as u64 / 1000
        );
        // Who they belong to: meshes and triangles, all and drawn.
        let mut kinds = std::collections::BTreeMap::<String, [u64; 4]>::new();
        for (entity, mesh, seen) in &meshes {
            let (mut at, mut kind) = (entity, String::from("other"));
            while let Ok((parent, vehicle, player, tier, bush, name)) = belongs.get(at) {
                if vehicle || player || bush || tier.is_some() || name.is_some() {
                    kind = if vehicle { "vehicles".into() } else if player { "players".into() } else if bush { "bushes".into() } else if let Some(name) = name { name.to_string() } else { format!("statics {:?}", tier.unwrap()) };
                    break;
                }
                let Some(parent) = parent else { break };
                at = parent.parent();
            }
            let n = triangles(mesh);
            let sums = kinds.entry(kind).or_default();
            (sums[0], sums[1]) = (sums[0] + 1, sums[1] + n / 100);
            if seen.get() {
                (sums[2], sums[3]) = (sums[2] + 1, sums[3] + n / 100);
            }
        }
        for (kind, [all, k, drawn, dk]) in kinds {
            eprintln!("  {kind:18} {all:5} meshes {:5}k triangles, drawn {drawn:5} {:5}k", k / 10, dk / 10);
        }
        probe.done = true;
    }
}
