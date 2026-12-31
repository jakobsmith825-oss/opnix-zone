//! The whole of it, played: a player that only does what a player can, from a new life to the morning.

use coldstart::{client::saves::{self, Kept}, player::{Plan, Player}, sim::{Game, body::Life, ember::{HEARTH, fire}, story::{TOLD, WALKED}}};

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
    let mut kept = None;
    let steps = play(&mut g, &mut p, number("HOURS", 10.0) * 3600.0, |g, _| { keeps(g, &mut kept); g.chapter == TOLD });
    println!("seed {seed}: chapter {} embers {} after {:.2} h, day {}, level {}, {} deaths, {} felled; took {:.0} s", g.chapter, g.embers, steps as f64 / 216_000.0, g.day(), g.hero.life.level, p.deaths, g.hero.life.felled, t.elapsed().as_secs_f32());
    assert_eq!(g.chapter, TOLD);
}

/// Metres from the end of a chapter, and from the great fire with the last of it, at which a life is written down.
const NEARLY: f32 = 45.0;

/// With `SAVES=<folder>` a life is written just before each chapter ends, and before the morning, for the
/// real program to go on from: `COLDSTART_HOME=<folder>/<chapter>`, and `COLDSTART_STANDS` as it is printed.
fn keeps(g: &Game, kept: &mut Option<u8>) {
    let Ok(dir) = std::env::var("SAVES") else { return };
    if !g.steps.is_multiple_of(30) || *kept == Some(g.chapter) || g.hero.down.is_some() { return }
    let nearly = if g.chapter == WALKED { fire(g.embers + g.carries()).1 == 0 && g.carries() > 0 && g.hero.at.distance(HEARTH) < NEARLY }
        else { g.quests.iter().any(|q| q.chapter.is_some() && q.at.distance(g.hero.at) < NEARLY) };
    if !nearly { return }
    *kept = Some(g.chapter);
    let to = std::path::Path::new(&dir).join(g.chapter.to_string());
    saves::write(&to, 0, &Kept { life: g.life_to_keep(), world: g.save() }).expect("a life can be written");
    println!("KEPT COLDSTART_HOME={} COLDSTART_STANDS={},{},{}", to.display(), g.hero.at.x, g.hero.at.y, g.hero.at.z);
}

/// What stands round somebody, as letters: for finding out why they cannot go on.
fn drawn(g: &Game) {
    use glam::Vec3;
    let at = g.hero.at;
    println!("at {at:.2} blocked {:?} vel {:?} ground {} crouch {} laden {}", g.places.blocked(at + Vec3::Y * 0.02, 0.3, 1.78), g.hero.vel, g.hero.on_ground, g.hero.crouch, g.hero.laden());
    // Where feet get to from here, in steps of half a metre (`HOP=0.46` without a jump), with a jump where it takes one.
    let far = |n: &str, usual: i32| std::env::var(n).ok().and_then(|v| v.parse().ok()).unwrap_or(usual);
    let half = |v: f32| (v * 2.0).round() as i32;
    let mut been = std::collections::HashMap::from([((half(at.x), half(at.y), half(at.z)), at)]);
    let mut open = vec![at];
    while let Some(p) = open.pop() {
        if been.len() > 60_000 { break }
        for d in [glam::Vec2::X, glam::Vec2::NEG_X, glam::Vec2::Y, glam::Vec2::NEG_Y] {
            let want = glam::Vec2::new((half(p.x) as f32) * 0.5 + d.x * 0.5, half(p.z) as f32 * 0.5 + d.y * 0.5);
            for step in [0.46, number("HOP", 1.2) as f32] {
                let (mut q, _) = g.places.walk(p, want - glam::Vec2::new(p.x, p.z), 0.3, if step > 1.0 { 1.2 } else { 1.78 }, step);
                q.y = g.places.support(q + Vec3::Y * 0.1, 0.24, 0.46);
                let k = (half(q.x), half(q.y), half(q.z));
                if p.y - q.y < 6.0 && q.y > at.y - far("LOW", 1000) as f32 - 0.4 && been.insert(k, q).is_none() { open.push(q) }
            }
        }
    }
    let (lo, hi) = been.values().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.y), a.1.max(p.y)));
    println!("gets to {} places, from {lo:.1} to {hi:.1} up", been.len());
    for z in -far("WIDE", 24)..=far("WIDE", 24) {
        let mut line = String::new();
        for x in -far("WIDE", 24)..=far("WIDE", 24) {
            let p = at + Vec3::new(x as f32 * 0.25, 0.02, z as f32 * 0.25);
            let c = if x == 0 && z == 0 { '@' } else if g.places.blocked(p, 0.02, 1.7).is_some() {
                // How high one would have to get.
                let up = (1..9).find(|n| g.places.blocked(p + Vec3::Y * (*n as f32 * 0.25), 0.02, 1.0).is_none());
                up.map_or('#', |n| (b'0' + n) as char)
            } else if been.values().any(|b| b.distance(p) < 0.3) { '+' } else if g.places.support(p, 0.02, 0.1) < at.y - 0.6 { 'v' } else { '.' };
            line.push(c);
        }
        println!("{line}");
    }
}

/// `AT=426,22.6,-109 SEED=1`: what it looks like there in an untouched world.
#[test]
#[ignore = "for looking"]
fn looks_like() {
    let at: Vec<f32> = std::env::var("AT").unwrap_or("426,22.6,-109".into()).split(',').filter_map(|p| p.parse().ok()).collect();
    let mut g = Game::new(number("SEED", 1.0) as u64, Life::new("ROWAN"));
    let at = glam::Vec3::new(at[0], at[1], at[2]);
    g.need_land(at);
    g.move_to(at);
    for _ in 0..30 { g.step(&coldstart::sim::Input::default()) }
    let k = g.places.at(at).unwrap().clone();
    println!("throne {:?} gates {:?}", k.throne, k.gates.iter().enumerate().filter(|k| k.1.mid.distance(at) < 8.0).map(|(n, k)| (n, k.door, k.mid, k.half, g.places.shut(coldstart::sim::world::chunk_of(at), n as u16))).collect::<Vec<_>>());
    drawn(&g);
    // `CUT=1`: along two lines through it, how high the floor is, and what is in the way of whom.
    if std::env::var("CUT").is_ok() {
        for along in [glam::Vec3::X, glam::Vec3::Z] {
            for n in -16..=16 {
                let p = g.hero.at + along * n as f32 * 0.25;
                let floor = g.places.support(p + glam::Vec3::Y * 0.3, 0.1, 0.46);
                let q = glam::Vec3::new(p.x, floor + 0.02, p.z);
                let tall = (4..13).map(|n| n as f32 * 0.25).take_while(|t| g.places.blocked(q, 0.02, *t).is_none()).last();
                println!("{:.2} {:.2}: floor {floor:.2} head {tall:?} thin {:?} wide {:?} on STEP {:?}", p.x, p.z, g.places.blocked(q, 0.02, 1.78), g.places.blocked(q, 0.3, 1.78), g.places.blocked(q + glam::Vec3::Y * 0.46, 0.3, 1.3));
            }
        }
    }
    // `BY="x,y,z x,y,z"`: how far a stride gets from each of these, to every side.
    for t in std::env::var("BY").unwrap_or_default().split(' ') {
        let t: Vec<f32> = t.split(',').filter_map(|p| p.parse().ok()).collect();
        if let [x, y, z] = t[..] {
            for d in [glam::Vec2::X, glam::Vec2::NEG_X, glam::Vec2::Y, glam::Vec2::NEG_Y] {
                let w = glam::Vec2::new((x + d.x).round(), (z + d.y).round());
                println!("from {x},{y},{z} to {w}: {:.3?} floor {:.2}", g.places.walk(glam::Vec3::new(x, y, z), w - glam::Vec2::new(x, z), 0.3, 1.78, 0.46), g.places.support(g.places.walk(glam::Vec3::new(x, y, z), w - glam::Vec2::new(x, z), 0.3, 1.78, 0.46).0 + glam::Vec3::Y * 0.1, 0.24, 0.46));
            }
        }
    }
    for t in std::env::var("TO").unwrap_or_default().split(' ') {
        let t: Vec<f32> = t.split(',').filter_map(|p| p.parse().ok()).collect();
        if let [x, y, z] = t[..] {
            let t = glam::Vec3::new(x, y, z);
            let w = coldstart::sim::path::find_within(&g.places, g.hero.at, t, 0.3, 1.78, true, 14_000);
            println!("to {t}: {} points, ends {:?} through {:?}", w.points.len(), w.points.last(), w.through);
        }
    }
    if let Some(t) = k.throne {
        let w = coldstart::sim::path::find_within(&g.places, g.hero.at, t, 0.3, 1.78, true, 14_000);
        println!("{:?}", w);
    }
}
