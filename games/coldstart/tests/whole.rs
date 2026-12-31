//! The whole of it, played: a player that only does what a player can, from a new life to the morning.

pub use coldstart::{data, sim};
#[path = "../src/player.rs"]
mod player;
use player::{Plan, Player};
use sim::{Game, body::Life, story::TOLD};

/// Plays so many seconds of the world, or until it is over. Says how many steps it took.
fn play(g: &mut Game, p: &mut Player, seconds: f64, mut over: impl FnMut(&Game, &Player) -> bool) -> u64 {
    let mut said = 0;
    let loud = std::env::var("LOUD").is_ok();
    let from = g.steps;
    let mut took = (0.0, 0.0);
    while ((g.steps - from) as f64) < seconds * 60.0 && !over(g, p) {
        let t = std::time::Instant::now();
        let i = p.plays(g);
        let u = std::time::Instant::now();
        g.step(&i);
        took.0 += (u - t).as_secs_f64();
        took.1 += u.elapsed().as_secs_f64();
        p.hears(&g.news);
        g.news.clear();
        while loud && said < p.story.len() { let (t, w) = &p.story[said]; println!("{:7.0} d{} h{:4.0} at {:5.0} {:4.0} {:5.0} L{} hp{:3.0} | {w}", (g.steps - from) as f64 / 60.0, g.day(), t % 1140.0, g.hero.at.x, g.hero.at.y, g.hero.at.z, g.hero.life.level, g.hero.life.health); said += 1 }
        if loud && (g.steps - from).is_multiple_of(3600) { println!("{:7.0} .. at {:.0} L{} hp{:.0} tok{} light{} patch{} kg{:.0}{} | {}", (g.steps - from) as f64 / 60.0, g.hero.at, g.hero.life.level, g.hero.life.health, g.hero.life.bag.has(coldstart::data::stuff::Stuff::Token), g.hero.life.bag.has(coldstart::data::stuff::Stuff::Light), g.hero.life.bag.has(coldstart::data::stuff::Stuff::Patch), g.hero.life.bag.kilograms(), if g.hero.laden() { " LADEN" } else { "" }, p.now()) }
    }
    if std::env::var("DRAWN").is_ok() { drawn(g) }
    if loud { println!("thought {:.0} s, stepped {:.0} s", took.0, took.1) }
    g.steps - from
}

fn number(name: &str, usual: f64) -> f64 { std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(usual) }

/// `SEED=3 HOURS=8 LOUD=1 cargo test --release -p coldstart --test whole whole_story -- --ignored --nocapture`
#[test]
#[ignore = "plays for many minutes"]
fn whole_story() {
    let seed = number("SEED", 1.0) as u64;
    let mut g = Game::new(seed, Life::new("ROWAN"));
    let mut p = Player::new(Plan::Story, seed);
    let t = std::time::Instant::now();
    let steps = play(&mut g, &mut p, number("HOURS", 10.0) * 3600.0, |g, _| g.chapter == TOLD);
    println!("seed {seed}: chapter {} embers {} after {:.2} h, day {}, level {}, {} deaths, {} felled; took {:.0} s", g.chapter, g.embers, steps as f64 / 216_000.0, g.day(), g.hero.life.level, p.deaths, g.hero.life.felled, t.elapsed().as_secs_f32());
    assert_eq!(g.chapter, TOLD);
}

/// What stands round somebody, as letters: for finding out why they cannot go on.
fn drawn(g: &Game) {
    use glam::Vec3;
    let at = g.hero.at;
    println!("at {at:.2} blocked {:?} vel {:?} ground {} crouch {} laden {}", g.places.blocked(at + Vec3::Y * 0.02, 0.3, 1.78), g.hero.vel, g.hero.on_ground, g.hero.crouch, g.hero.laden());
    for z in -12..=12 {
        let mut line = String::new();
        for x in -12..=12 {
            let p = at + Vec3::new(x as f32 * 0.25, 0.02, z as f32 * 0.25);
            let c = if x == 0 && z == 0 { '@' } else if g.places.blocked(p, 0.02, 1.7).is_some() {
                // How high one would have to get.
                let up = (1..9).find(|n| g.places.blocked(p + Vec3::Y * (*n as f32 * 0.25), 0.02, 1.0).is_none());
                up.map_or('#', |n| (b'0' + n) as char)
            } else if g.places.support(p, 0.02, 0.1) < at.y - 0.6 { 'v' } else { '.' };
            line.push(c);
        }
        println!("{line}");
    }
}
