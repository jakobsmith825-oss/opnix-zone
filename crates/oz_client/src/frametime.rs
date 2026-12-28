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

fn probe(time: Res<Time<Real>>, state: Option<Res<MatchState>>, meshes: Query<(&Mesh3d, &ViewVisibility)>, assets: Res<Assets<Mesh>>, mut probe: Local<Probe>) {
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
    probe.drawn += meshes.iter().filter(|(_, seen)| seen.get()).map(|(mesh, ..)| triangles(mesh)).sum::<u64>();
    if probe.clock >= 3.0 + span {
        let count = probe.frames.len();
        let mean = probe.frames.iter().sum::<f32>() / count as f32;
        probe.frames.sort_by(f32::total_cmp);
        let at = |f: f32| probe.frames[((count - 1) as f32 * f) as usize] * 1000.0;
        let total: u64 = meshes.iter().map(|(mesh, ..)| triangles(mesh)).sum();
        eprintln!(
            "FRAMETIME frames {count} mean {:.1} ms p95 {:.1} ms worst {:.1} ms meshes {} triangles {}k drawn {}k",
            mean * 1000.0, at(0.95), at(1.0), meshes.iter().count(), total / 1000, probe.drawn / count as u64 / 1000
        );
        probe.done = true;
    }
}
