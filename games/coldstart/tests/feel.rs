//! How it is to move and to fight: a run goes over into aiming and a blow without a halt, and back.

use coldstart::{
    data::foes::Kind,
    sim::{Game, Input, body::{Do, Life, RUN, WALK, flat}, game::STEP},
};
use glam::{Vec2, Vec3};

/// The way that is free for a long run from there.
const OPEN: f32 = std::f32::consts::PI;

fn out_there() -> Game {
    let mut g = Game::new(5, Life::new("TEST"));
    g.clock = 200.0;
    g.first_fell = true;
    g.met = u64::MAX;
    g.move_to(Vec3::new(700.0, 1.0, 480.0));
    go(&mut g, &Input::default(), 0.5);
    g.foes.clear();
    g
}

fn go(g: &mut Game, input: &Input, seconds: f32) {
    for _ in 0..(seconds / STEP) as usize { g.step(input) }
}

fn pace(g: &Game) -> f32 { Vec2::new(g.hero.vel.x, g.hero.vel.z).length() }

/// The button that aims ends a run at once, whatever the feet were at, and the run goes on after it.
#[test]
fn a_run_goes_over_into_aiming() {
    let mut g = out_there();
    let run = Input { go: Vec2::Y, run: true, yaw: OPEN, ..Input::default() };
    go(&mut g, &run, 1.0);
    assert!(g.hero.run && pace(&g) > RUN * 0.9, "it does not run: {}", pace(&g));
    let aim = Input { aim: true, ..run };
    g.step(&aim);
    assert!(!g.hero.run && g.hero.arms.aims, "aiming waits for something");
    let mut was = pace(&g);
    for _ in 0..30 {
        g.step(&aim);
        assert!((pace(&g) - was).abs() < 1.2, "the pace jumps from {was} to {}", pace(&g));
        was = pace(&g);
    }
    assert!(g.hero.arms.aim > 0.99, "half a second on, it is not at the eye");
    assert!(was < WALK * 0.7, "aiming does not slow: {was}");
    go(&mut g, &run, 0.6);
    assert!(g.hero.run && pace(&g) > RUN * 0.85, "the run does not go on: {} at {}, {:?}", pace(&g), g.hero.at, g.places.blocked(g.hero.at + Vec3::Y * 0.4, 0.5, 1.5));
}

/// Somebody who runs and pulls the trigger shoots, and does not run while they do.
#[test]
fn a_shot_out_of_a_run_comes_at_once() {
    let mut g = out_there();
    let run = Input { go: Vec2::Y, run: true, yaw: OPEN, ..Input::default() };
    go(&mut g, &run, 1.0);
    let shots = g.hero.arms.shots;
    g.step(&Input { fire: true, fire_held: true, ..run });
    assert!(g.hero.arms.shots > shots, "it waits before it fires");
    g.step(&run);
    assert!(!g.hero.run);
    go(&mut g, &run, 0.5);
    assert!(g.hero.run);
}

/// A reload that was asked for in a run is one.
#[test]
fn one_can_reload_while_running() {
    let mut g = out_there();
    let run = Input { go: Vec2::Y, run: true, yaw: OPEN, ..Input::default() };
    g.step(&Input { fire: true, fire_held: true, ..run });
    go(&mut g, &run, 1.0);
    g.step(&Input { reload: true, ..run });
    go(&mut g, &run, 0.2);
    assert!(g.hero.arms.reload.is_some());
}

/// The feet carry a blow to whoever stands a step too far off, and stop before them.
#[test]
fn a_blow_steps_up_to_whom_it_is_meant_for() {
    let mut g = out_there();
    g.step(&Input { slot: Some(2), ..Input::default() });
    go(&mut g, &Input::default(), 0.5);
    let (from, reach) = (g.hero.at, g.hero.blade.facts().reach);
    let far = reach + 0.9;
    let ahead = flat(g.hero.yaw) * far;
    let id = g.spawn(Kind::Husk, 1, from + Vec3::new(ahead.x, 0.0, ahead.y)).id;
    let was = g.foes.iter().find(|f| f.id == id).map(|f| f.health);
    g.step(&Input { fire: true, ..Input::default() });
    assert!(matches!(g.hero.now, Do::Strike { .. }));
    go(&mut g, &Input::default(), 0.5);
    assert!(from.distance(g.hero.at) > 0.25, "the feet stay where they are");
    let now = g.foes.iter().find(|f| f.id == id).map(|f| f.health);
    assert!(now.is_none() || now < was, "the blow does not reach");
}
