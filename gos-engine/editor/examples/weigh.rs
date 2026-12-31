//! Weighs all demos without a screen: how long it takes until one can play, how long a step of
//! 1/60 second takes, and how long it takes to say what is to be drawn.
//!
//! `cargo run --release -p gos-engine --example weigh`, or with a part of a name behind it. There are
//! 16.7 ms for a whole picture, and the graphics want most of them.

use glam::{Vec2, Vec3};
use gos_engine::{demos::DEMOS, draw::{Drawer, How}};
use oz_arcade::prelude::{Easel, Sparks};
use gos_core::{eye::Eye, script::Engine, stage::{Hands, Person}};
use std::{sync::Arc, time::Instant};

/// Seconds of play that are weighed.
const SECONDS: usize = 15;
/// Steps in one.
const RATE: usize = 60;

/// The mean, and what all but one in a hundred stay under.
fn sum(mut all: Vec<f64>) -> (f64, f64) {
    let mean = all.iter().sum::<f64>() / all.len() as f64;
    all.sort_by(f64::total_cmp);
    (mean, all[all.len() * 99 / 100])
}

fn main() {
    let only = std::env::args().nth(1).unwrap_or_default();
    println!("{:<12} {:>6} {:>7} {:>8} {:>15} {:>15} {:>6}", "", "make", "open", "nodes", "step  (99%)", "draw  (99%)", "drawn");
    for d in DEMOS.iter().filter(|d| d.id.contains(&only)) {
        let ms = |t: Instant| t.elapsed().as_secs_f64() * 1e3;
        let t = Instant::now();
        let p = Arc::new((d.make)());
        let made = ms(t);
        let t = Instant::now();
        let mut e = Engine::new(p.clone(), 1, Default::default());
        e.open(&p.about.start);
        e.join(Person::new(0, "ONE", Vec3::ONE));
        let opened = ms(t);
        let (mut easel, mut sparks, mut drawer, mut eye) = (Easel::default(), Sparks::default(), Drawer::default(), Eye::default());
        let (mut steps, mut draws, mut drawn) = (Vec::new(), Vec::new(), 0);
        for i in 0..SECONDS * RATE {
            // (Walks in circles and presses what there is now and then.)
            let turn = i as f32 / RATE as f32 * 0.7;
            let taps = i % 40 == 0;
            e.hands(0, Hands { step: Vec2::from_angle(turn), yaw: turn * 0.5, held: if taps { !0 } else { 0 }, taps: [taps as u8; 16], ..Default::default() });
            let t = Instant::now();
            e.step();
            steps.push(ms(t));
            let t = Instant::now();
            let stage = e.stage();
            let view = eye.see(&stage, 0, turn * 0.5, 0.0, 1.0, 1.0 / RATE as f32);
            drawer.draw(&stage, &view, How { k: 1.0, dt: 1.0 / RATE as f32 }, &mut easel, &mut sparks);
            draws.push(ms(t));
            drawn = easel.sweep();
        }
        // (The slowest ones, and when they were: with WHEN set.)
        if std::env::var_os("WHEN").is_some() {
            for (what, all) in [("step", &steps), ("draw", &draws)] {
                let mut order: Vec<usize> = (0..all.len()).collect();
                order.sort_by(|a, b| all[*b].total_cmp(&all[*a]));
                println!("    {what}: {}", order.iter().take(14).map(|i| format!("{i}={:.1}", all[*i])).collect::<Vec<_>>().join(" "));
            }
        }
        let ((s, sl), (w, wl)) = (sum(steps), sum(draws));
        println!("{:<12} {made:>6.0} {opened:>7.0} {:>8} {s:>7.2} ({sl:>5.2}) {w:>7.2} ({wl:>5.2}) {drawn:>6}", d.id, e.stage().lives.len());
        for l in e.said().into_iter().filter(|l| l.wrong).take(2) {
            println!("    {}", l.text);
        }
    }
}
