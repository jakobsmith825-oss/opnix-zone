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
    while ((g.steps - from) as f64) < seconds * 60.0 && !over(g, p) {
        let i = p.plays(g);
        g.step(&i);
        p.hears(&g.news);
        g.news.clear();
        while loud && said < p.story.len() { let (t, w) = &p.story[said]; println!("{:7.0} d{} h{:4.0} at {:5.0} {:4.0} {:5.0} L{} hp{:3.0} | {w}", (g.steps - from) as f64 / 60.0, g.day(), t % 1140.0, g.hero.at.x, g.hero.at.y, g.hero.at.z, g.hero.life.level, g.hero.life.health); said += 1 }
        if loud && (g.steps - from).is_multiple_of(3600) { println!("{:7.0} .. at {:.0} L{} hp{:.0} tok{} light{} patch{} | {}", (g.steps - from) as f64 / 60.0, g.hero.at, g.hero.life.level, g.hero.life.health, g.hero.life.bag.has(coldstart::data::stuff::Stuff::Token), g.hero.life.bag.has(coldstart::data::stuff::Stuff::Light), g.hero.life.bag.has(coldstart::data::stuff::Stuff::Patch), p.now()) }
    }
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
