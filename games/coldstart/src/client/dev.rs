//! Pictures taken by script, for whoever works on the game. `COLDSTART_SHOW=<scene>` sets one up,
//! `OPNIX_SHOT=<file>` is where its picture goes; the game then closes. Set `COLDSTART_HOME` as well, so
//! that nobody's lives are touched.

use super::{Play, pages::{Front, Open}};
use crate::{
    data::{bodies, foes::Kind, skills::Skill, stuff::{Heap, Rare, Stuff}},
    sim::{Game, bag::Item, body::{Life, toward}, chunk::CarKind, foe::Mood, game::{Mate, Page, Pose, WorldSave}, loot},
};
use bevy::prelude::*;
use oz_core::rng::Rng;
use oz_input::hands::Devices;

/// Someone who has been out there for a while.
fn veteran() -> Life {
    let mut l = Life::new("ROWAN");
    let mut rng = Rng::new(41);
    (l.level, l.points, l.paint) = (14, 2, 2);
    for (n, s) in l.skills.iter_mut().enumerate() { *s = (3 + (n as u8 * 5) % 6, 40.0) }
    for n in 0..13 { l.bag.items.push(loot::thing(&mut rng, 10 + n % 6, 1.0, [Rare::Plain, Rare::Good, Rare::Fine, Rare::Great, Rare::Storied][usize::from(n) % 5], None)) }
    for s in Stuff::ALL.into_iter().filter(|s| *s != Stuff::Ember) { l.bag.put(Heap { what: s, many: 6 }); }
    for n in 0..400 { if l.guns[1].is_some() { break } let i = loot::thing(&mut rng, 14, 1.0, if n % 2 == 0 { Rare::Great } else { Rare::Storied }, Some(0)); if let Item::Gun { .. } = i { if l.guns[0].is_some_and(|g| g.level() == 1) { l.guns[0] = Some(i) } else { l.guns[1] = Some(i) } } }
    l.pages = vec![0, 3, 7, 12, 20];
    (l.felled, l.nights, l.walked, l.driven) = (212, 9, 18_400.0, 41_000.0);
    let _ = Skill::ALL;
    l
}

#[derive(Default)]
pub struct Script { frames: u32, done: bool }

pub fn drive(time: Res<Time>, mut d: ResMut<Devices>, mut play: ResMut<Play>, mut s: Local<Script>) {
    let Ok(scene) = std::env::var("COLDSTART_SHOW") else { return };
    let mut parts = scene.split(':');
    let name = parts.next().unwrap_or_default().to_string();
    let more: Vec<f32> = parts.next().unwrap_or_default().split(',').filter_map(|p| p.parse().ok()).collect();
    let at = |n: usize, usual: f32| more.get(n).copied().unwrap_or(usual);
    s.frames += 1;
    if s.frames < 3 { return }
    let _ = (&time, &mut d);
    if s.done { hold(&name, &mut play); return }
    s.done = true;
    let life = veteran();
    match &*name {
        "title" => return,
        "lives" => { play.desk.lives[0] = Some(super::new_kept(&life)); play.desk.front = Front::Lives { join: false }; return }
        "new" => { play.desk.front = Front::New { slot: 0, join: false }; return }
        "join" => { play.desk.lives[0] = Some(super::new_kept(&life)); play.desk.front = Front::Join { slot: 0 }; play.desk.code = "K7Q4".into(); return }
        "settings" => { play.desk.settings = true; return }
        _ => {}
    }
    let fresh = matches!(&*name, "first");
    let mut g = Game::open(WorldSave { seed: 1, clock: if matches!(&*name, "night" | "camp") { 900.0 } else { 240.0 }, ..WorldSave::default() }, if fresh { Life::new("ROWAN") } else { life });
    // `at:x,z,yaw`: somewhere in particular.
    let place = |g: &mut Game, x: f32, z: f32, yaw: f32| { g.need_land(Vec3::new(x, 0.0, z)); let y = g.places.support(Vec3::new(x, g.places.ground(x, z) + 1.0, z), 0.3, 2.0); g.move_to(Vec3::new(x, y + 0.05, z)); g.hero.yaw = yaw };
    match &*name {
        "at" | "more" | "fire" | "pit" | "zoo" | "zoo2" | "omen" | "fight" | "juice" | "night" | "friends" | "car" | "build" | "camp" => place(&mut g, at(0, 32.0), at(1, 50.0), at(2, 0.0)),
        _ => {}
    }
    if let Some(n) = name.strip_prefix("omen").map(|_| at(4, 1.0) as u32) {
        // The first day that ends in such a night, at midnight.
        let day = (0..400).find(|d| crate::data::nights::Night::of(g.places.world.seed, *d) as u32 == n).unwrap_or(0);
        g.clock = f64::from(day) * crate::sim::game::DAY_SECONDS + crate::sim::game::GREY_SECONDS + 60.0;
    }
    let face = |g: &Game| crate::sim::body::flat(g.hero.yaw);
    // `more:x,z,yaw,pitch,n`: the later kinds, six at a time.
    if &*name == "more" {
        g.first_fell = true;
        g.hero.life.hand = crate::sim::body::Hand::Blade;
        let n = at(4, 0.0) as usize;
        let f = face(&g);
        let side = Vec2::new(-f.y, f.x);
        for (i, k) in Kind::ALL.into_iter().skip(Kind::Bellhop as usize + n * 6).take(6).enumerate() {
            let s = i as f32 * 1.5 - 3.75;
            let d = if k.facts().great || k.facts().tall > 3.0 { 9.0 } else { 5.4 };
            let p = g.hero.at + Vec3::new(f.x, 0.0, f.y) * d + Vec3::new(side.x, 0.0, side.y) * s * d / 5.4;
            let p = Vec3::new(p.x, g.places.ground(p.x, p.z), p.z);
            let to = g.hero.at;
            let e = g.spawn(k, 6, p);
            e.yaw = toward(Vec2::new(to.x - p.x, to.z - p.z)) + 0.25;
            e.mind.calm = true;
            e.mind.wait = 1000.0;
        }
    }
    // `fire:x,z,yaw,pitch,n`: with so many embers in the great fire.
    if &*name == "fire" { g.embers = at(4, 10.0) as u16; g.first_fell = true }
    if &*name == "pit" {
        g.first_fell = true;
        g.hero.life.hand = crate::sim::body::Hand::Gun(1);
        g.bout = Some(crate::sim::pit::Bout { round: 4, left: 0, wait: 0.2 });
        (g.hero.heat, g.hero.hot) = (100.0, crate::sim::ember::HOT_SECONDS);
    }
    if let "zoo" | "zoo2" = &*name {
        let f = face(&g);
        let side = Vec2::new(-f.y, f.x);
        let who: &[(Kind, f32, f32)] = if &*name == "zoo" { &[(Kind::Magpie, 3.4, -1.7), (Kind::Nurse, 4.6, -0.6), (Kind::Postmaster, 4.8, 0.8), (Kind::Doorman, 4.6, 2.3), (Kind::Photographer, 5.0, -2.2), (Kind::Vendor, 6.4, -3.9)] } else { &[(Kind::Plough, 6.0, -2.8), (Kind::Champion, 5.4, 0.2), (Kind::Matron, 7.4, 3.6)] };
        for (k, d, s) in who {
            let p = g.hero.at + Vec3::new(f.x, 0.0, f.y) * *d + Vec3::new(side.x, 0.0, side.y) * *s;
            let p = Vec3::new(p.x, g.places.ground(p.x, p.z), p.z);
            let to = g.hero.at;
            let e = g.spawn(*k, 6, p);
            e.yaw = toward(Vec2::new(to.x - p.x, to.z - p.z)) + s * 0.06;
            e.mind.calm = true;
        }
    }
    if matches!(&*name, "fight" | "juice" | "night") {
        let f = face(&g);
        let side = Vec2::new(-f.y, f.x);
        for (n, k) in [Kind::Husk, Kind::Lamphead, Kind::Usher, Kind::Runner, Kind::Strider].into_iter().enumerate() {
            let p = g.hero.at + Vec3::new(f.x, 0.0, f.y) * (4.5 + n as f32 * 1.9) + Vec3::new(side.x, 0.0, side.y) * [0.6, -2.2, 2.8, -1.0, 4.0][n];
            let p = Vec3::new(p.x, g.places.ground(p.x, p.z), p.z);
            let level = 9 + n as u8;
            let to = g.hero.at;
            let e = g.spawn(k, level, p);
            e.yaw = toward(Vec2::new(to.x - p.x, to.z - p.z));
            e.mood = Mood::Hunt;
            if n == 0 { e.health *= 0.6; e.plate = 0.4 }
        }
    }
    if matches!(&*name, "friends" | "camp" | "party" | "map" | "trade") {
        let f = face(&g);
        for (n, who) in ["WREN", "MOSS", "TIN"].into_iter().enumerate() {
            let p = g.hero.at + Vec3::new(f.x, 0.0, f.y) * (3.5 + n as f32) + Vec3::new(-f.y, 0.0, f.x) * (n as f32 * 1.7 - 1.7);
            let at = Vec3::new(p.x, g.places.ground(p.x, p.z), p.z);
            let gun = g.hero.life.guns[n % 2].and_then(|i| if let Item::Gun { seed, .. } = i { Some(seed) } else { None });
            let down = (n == 2).then_some(31.0);
            g.mates.push(Mate { id: n as u8 + 1, name: who.into(), paint: n as u8 * 2 + 1, level: 12, at, down: down.is_some(), stories: false, back_to_back: false, since: 0.0, pose: Pose { at, yaw: g.hero.yaw + 2.6, health: 80.0 - 20.0 * n as f32, gun, down, lamp: n == 0, ..Pose::default() } });
        }
        let at = g.hero.at + Vec3::new(f.x, 0.4, f.y) * 9.0;
        g.pings.push(crate::sim::together::Pinged { who: 1, at, what: crate::sim::together::Pointed::Chest, left: 99.0 });
        g.marks.push((2, g.hero.at + Vec3::new(120.0, 0.0, -90.0)));
    }
    if name == "map" { let at = g.hero.at; for (n, d) in [(-190.0, 60.0), (210.0, 130.0), (80.0, -170.0)].into_iter().enumerate() { let p = at + Vec3::new(d.0, 0.0, d.1); for _ in 0..=n { g.next_note(p) } } g.set_mark(at + Vec3::new(520.0, 0.0, 300.0)) }
    if name == "car" {
        // On the road, on the way out, with somebody beside one.
        let kind = [CarKind::Hatch, CarKind::Pickup, CarKind::Van, CarKind::Truck, CarKind::Bike][at(4, 1.0) as usize % 5];
        let id = g.new_id();
        let mut c = crate::sim::car::Car::new(id, kind, g.hero.at + Vec3::Y * 0.2, g.hero.yaw, 1.0);
        (c.fuel, c.used, c.lamps) = (20.0, true, true);
        c.vel = face(&g) * 17.0;
        g.cars.push(c);
        g.settle(g.me, crate::sim::game::Ask::Sit { car: id, seat: 0 });
    }
    if name == "trade" {
        g.trade_with(1);
        let (a, b) = (g.hero.life.bag.items[0], g.hero.life.bag.items[4]);
        let theirs = crate::sim::trade::Offer { heaps: vec![Heap { what: Stuff::Shell, many: 24 }, Heap { what: Stuff::Patch, many: 2 }], items: vec![b] };
        g.settle(1, crate::sim::game::Ask::Table(crate::sim::trade::Says::Come(0)));
        g.settle(1, crate::sim::game::Ask::Table(crate::sim::trade::Says::Lay(theirs)));
        g.lay_item(a);
        g.lay_heap(Stuff::Light, 30);
    }
    let _ = bodies::LOOKS;
    play.look = Vec2::new(g.hero.yaw, at(3, 0.0));
    play.enter(g);
    play.look = Vec2::new(play.game.as_ref().map_or(0.0, |g| g.hero.yaw), at(3, 0.0));
    play.open = match &*name {
        "gear" => Some(Open::Pack(0)), "stuff" => Some(Open::Pack(1)), "map" => Some(Open::Pack(2)), "self" => Some(Open::Pack(3)), "party" => Some(Open::Pack(4)), "notes" => Some(Open::Pack(5)), "trade" => Some(Open::World(Page::Trade)),
        "pause" => Some(Open::Pause), "bench" => Some(Open::World(Page::Bench)), "cook" => Some(Open::World(Page::Cook)), "chest" => Some(Open::World(Page::Chest(crate::sim::game::Keep::Stash))), "teacher" => Some(Open::World(Page::Teacher)),
        "board" => { let at = play.game.as_ref().map_or(Vec3::ZERO, |g| g.hero.at); Some(Open::World(Page::Quests(at))) }
        _ => None,
    };
    if name == "build" { play.build = Some((at(4, 0.0) as usize, 0)) }
    if name == "map" && let Some(g) = &mut play.game { for x in -22_i32..=22 { for z in -20_i32..=20 { if x * x + z * z > 330 { continue } g.seen.insert(IVec2::new(x, z)); } } }
}

/// What has to stay as it is until the picture is taken.
fn hold(name: &str, play: &mut Play) {
    play.black = 0.0;
    if let Some(g) = &mut play.game && matches!(name, "fight" | "juice" | "night" | "friends") { g.hero.life.health = g.hero.life.health.max(60.0) }
    if name == "juice" && let Some(g) = &mut play.game {
        // One after the other is shot at, falls, and leaves something.
        let n = g.steps;
        if n % 7 == 0 && n > 30 && let Some(f) = g.foes.iter().filter(|f| f.alive() && f.wild()).min_by(|a, b| a.at.distance(g.hero.at).total_cmp(&b.at.distance(g.hero.at))) {
            let blow = crate::sim::game::Blow { foe: f.id, harm: f.most * 0.4, shake: 9.0, element: crate::data::stuff::Element::None, takes: false, push: Vec2::ZERO, head: n % 14 == 0, at: f.head().0, blade: false };
            g.settle(g.me, crate::sim::game::Ask::Blow(blow));
        }
        if n == 60 { let at = g.hero.at + Vec3::new(face_of(g).x, 0.6, face_of(g).y) * 3.0; for i in g.hero.life.bag.items.iter().take(4).copied().collect::<Vec<_>>() { g.settle(g.me, crate::sim::game::Ask::Toss { at, vel: Vec3::new(0.4, 2.0, 0.6), item: i }); g.news.push(crate::sim::game::News::Got(crate::sim::loot::Loot::Item(i))) } }
        if n == 75 { g.news.push(crate::sim::game::News::Level(9)) }
    }
    if name == "friends" && let Some(g) = &mut play.game { for m in &mut g.mates { m.since = 0.0 } }
}

fn face_of(g: &Game) -> Vec2 {
    crate::sim::body::flat(g.hero.yaw)
}
