//! What happens in the world besides the happenings: the nights, a siege at home, everybody great, what is
//! played for fun, the pit, and people one meets. All of it by somebody who has only the buttons.

mod player;

use coldstart::{
    data::{foes::Kind, nights::Night, stuff::{Stuff, heap}},
    sim::{
        Input,
        body::xz,
        chunk::Station,
        deeds::Thing,
        fairground,
        foe::Side,
        game::{DAY_SECONDS, GREY_SECONDS, Page},
        pastime::{self, VAULT},
        pit,
        world::{Land, chunk_of},
    },
};
use glam::{IVec2, Vec2, Vec3};
use player::{Player, in_land};

const SEED: u64 = 3;
const NOON: f64 = 200.0;

/// Beside something, on whichever side there is room, and a few steps off.
fn beside(p: &Player, at: Vec3, far: f32) -> Vec3 {
    (0..32).map(|n| at + Vec3::new((n as f32 * 0.2).sin(), 0.0, (n as f32 * 0.2).cos()) * far).map(|q| Vec3::new(q.x, p.g.places.support(q + Vec3::Y * 0.5, 0.3, 1.0), q.z)).filter(|q| p.g.places.blocked(*q + Vec3::Y * 0.4, 0.4, 1.3).is_none()).find(|q| (q.y - at.y).abs() < 2.0).unwrap_or(at + Vec3::Z * far)
}
fn at_the_fair(what: Station, luck: u64) -> (Player, Vec3) {
    let mut p = Player::at(SEED, NOON, Vec3::new(fairground::AT.x as f32 * 64.0 + 32.0, 0.5, fairground::AT.y as f32 * 64.0 + 32.0), luck);
    let at = p.g.places.chunk(fairground::AT).stations.iter().find(|s| s.0 == what).unwrap_or_else(|| panic!("no {what:?}")).1;
    let by = beside(&p, at, 3.0);
    p.g.move_to(by);
    p.waits(0.2);
    (p, at)
}
fn out_there(what: Station, reach: i32, seed: u64) -> (Player, Vec3) {
    let mut p = Player::at(seed, NOON, Vec3::new(32.0, 0.5, 48.0), 7);
    let mut all: Vec<IVec2> = (-reach..=reach).flat_map(|x| (-reach..=reach).map(move |z| IVec2::new(x, z))).collect();
    all.sort_by_key(|c| c.length_squared());
    let at = all.into_iter().filter(|c| *c != fairground::AT).find_map(|c| p.g.places.chunk(c).stations.iter().find(|s| s.0 == what).map(|s| s.1)).unwrap_or_else(|| panic!("no {what:?}"));
    p.g.need_land(at);
    let by = beside(&p, at, 3.0);
    let life = player::traveller(coldstart::sim::world::level_at(xz(at)) + 1, 7);
    p.g.hero.life = life;
    p.g.hero.dress();
    p.g.move_to(by);
    p.waits(0.2);
    (p, at)
}
fn tokens(p: &Player) -> u16 { p.g.hero.life.bag.has(Stuff::Token) }

#[test]
fn a_race_is_won_on_foot_and_one_that_is_left_ends() {
    let (mut p, post) = at_the_fair(Station::Race, 1);
    assert!(p.presses(Thing::Station(Station::Race, post), post, 20.0).is_some(), "{:?}", p.g.prompt());
    p.waits(0.2);
    assert!(p.g.pastime.is_some());
    let had = tokens(&p);
    p.hurries = true;
    for _ in 0..60 * 215 {
        let Some(to) = p.g.next_ring() else { break };
        if p.g.pastime.is_none() { break }
        p.goes(to, 1.5);
    }
    p.hurries = false;
    p.waits(1.0);
    println!("race: {:?} {:?}", p.log.paid, p.log.toasts);
    assert!(p.g.pastime.is_none() && tokens(&p) > had, "{:?} {:?}", p.log.paid, p.log.toasts);
    // The second is not run.
    let (mut p, post) = at_the_fair(Station::Race, 2);
    p.presses(Thing::Station(Station::Race, post), post, 20.0).expect("a race");
    p.waits(215.0);
    assert!(p.g.pastime.is_none(), "{:?}", p.g.pastime);
    assert!(p.log.toasts.iter().any(|t| t == "OUT OF TIME"), "{:?}", p.log.toasts);
}

#[test]
fn the_range_pays_who_hits_and_not_who_does_not() {
    let (mut p, at) = at_the_fair(Station::Range, 3);
    p.presses(Thing::Station(Station::Range, at), at, 20.0).expect("a range");
    let had = tokens(&p);
    let mut n = 0_u32;
    while let Some(q) = p.g.pastime.clone() {
        n += 1;
        assert!(n < 60 * 80, "it never ends");
        let mut i = Input { aim: true, ..Input::default() };
        let to = (0..pastime::TARGETS).filter(|n| q.flat & 1 << n == 0).filter_map(|n| pastime::target(q.at, n, q.t)).find(|t| !t.2 && t.1 > 0.6);
        if let Some((to, ..)) = to {
            let d = (to - p.g.hero.eye()).normalize();
            let on = p.g.hero.dir().dot(d) > 0.9997;
            (i.fire, i.fire_held) = (on && n.is_multiple_of(6), on);
        }
        if p.g.hero.loaded() == 0 { i.reload = true }
        p.step(i, to.map(|t| t.0));
    }
    p.waits(0.5);
    println!("range: {:?} {:?}", p.log.paid, p.log.toasts);
    assert!(tokens(&p) > had, "{:?} {:?}", p.log.paid, p.log.toasts);
    let (mut p, at) = at_the_fair(Station::Range, 4);
    p.presses(Thing::Station(Station::Range, at), at, 20.0).expect("a range");
    let had = tokens(&p);
    p.waits(60.0);
    assert!(p.g.pastime.is_none() && tokens(&p) == had);
}

#[test]
fn a_mast_is_held() {
    let mut held = 0;
    for luck in 0..4 {
        let (mut p, at) = out_there(Station::Mast, 40, 7);
        p.g.rng = oz_core::rng::Rng::new(luck);
        p.presses(Thing::Station(Station::Mast, at), at, 20.0).unwrap_or_else(|| panic!("a mast: {:?} at {:.1} for {at:.1}", p.g.prompt(), p.hero()));
        for _ in 0..200 {
            if p.g.pastime.is_none() || p.log.died > 0 { break }
            if p.far(at) > 14.0 { for _ in 0..60 { p.goes(at, 6.0); } } else { p.waits(1.0) }
        }
        assert!(p.g.pastime.is_none(), "it never ends");
        println!("mast: {} felled, {} downs, {:?}", p.log.felled.len(), p.log.downs, p.log.paid);
        assert!(!p.log.felled.is_empty() || p.log.died > 0, "nobody came");
        if p.log.paid.iter().any(|q| q.1.starts_with("THE MAST SPEAKS")) {
            held += 1;
            let left = p.gathers(at, 14.0, 60.0);
            assert!(left.is_empty(), "out of reach {left:?}");
        }
    }
    assert!(held > 0, "nobody can hold it alone");
}

#[test]
fn a_vault_is_opened_by_one_who_runs() {
    let (mut p, first) = out_there(Station::Wheel, 40, 7);
    let wheels: Vec<Vec3> = p.g.places.chunk(chunk_of(first)).stations.iter().filter(|s| s.0 == Station::Wheel).map(|s| s.1).collect();
    p.presses(Thing::Station(Station::Wheel, wheels[0]), wheels[0], 25.0).expect("a wheel");
    p.hurries = true;
    p.presses(Thing::Station(Station::Wheel, wheels[1]), wheels[1], 25.0).expect("the other wheel");
    p.hurries = false;
    p.waits(1.5);
    assert!(p.g.opened(chunk_of(first), VAULT), "too far apart: {:.1} m", wheels[0].distance(wheels[1]));
    let left = p.gathers((wheels[0] + wheels[1]) / 2.0, 16.0, 60.0);
    println!("vault: {} things, out of reach {left:?}", p.log.got.len());
    assert!(p.log.got.len() > 3 && left.is_empty(), "{left:?}");
}

#[test]
fn dice_are_won_and_lost() {
    let (mut p, at) = at_the_fair(Station::Dice, 5);
    let (mut won, mut lost) = (0, 0);
    for _ in 0..12 {
        let had = tokens(&p);
        p.presses(Thing::Station(Station::Dice, at), at, 20.0).expect("a table");
        p.waits(6.0);
        assert!(p.g.pot.is_none(), "they never fall");
        if tokens(&p) > had { won += 1 } else { assert_eq!(tokens(&p) + pastime::STAKE, had); lost += 1 }
    }
    println!("dice: {won} won, {lost} lost");
    assert!(won > 0 && lost > 0);
}

#[test]
fn the_machine_pays_now_and_then() {
    let mut p = Player::at(SEED, NOON, pit::MIDDLE + Vec3::new(30.0, 0.5, 0.0), 6);
    let at = p.g.places.chunk(pit::AT).stations.iter().find(|s| s.0 == Station::Slots).expect("a machine").1;
    let by = beside(&p, at, 2.4);
    p.g.move_to(by);
    p.g.hero.life.bag.put(heap(Stuff::Token, 900));
    let (mut won, mut pulls) = (0, 0);
    for _ in 0..40 {
        let had = tokens(&p);
        p.presses(Thing::Station(Station::Slots, at), at, 10.0).expect("a machine");
        p.waits(1.4);
        pulls += 1;
        if tokens(&p) + pit::PULL > had { won += 1 }
    }
    println!("machine: {won} of {pulls}");
    assert!(won > 0 && won < pulls);
}

#[test]
fn the_magnet_brings_things_up_and_what_is_buried_is_dug_up() {
    let mut maps = 0;
    for luck in 0..12 {
        let (mut p, at) = at_the_fair(Station::Magnet, 20 + luck);
        for _ in 0..pastime_casts(&p, at) {
            let n = p.g.casts_left(at);
            p.presses(Thing::Station(Station::Magnet, at), at, 20.0).expect("water");
            // The line is held, and pulled when it is time: however well, something comes of it.
            for k in 0..60 * 20 { if p.g.task.is_none() && k > 30 { break } p.step(Input { tap: k % 40 == 0, ..Input::default() }, Some(at)) }
            assert!(p.g.casts_left(at) < n, "nothing is thrown: {:?}", p.g.prompt());
        }
        let left = p.gathers(p.hero(), 9.0, 30.0);
        assert!(left.is_empty(), "out of reach {left:?} by {at:.1}");
        assert!(p.g.casts_left(at) == 0);
        if let Some(x) = p.g.hoards.first().copied() {
            maps += 1;
            if maps > 2 { continue }
            // It is a way.
            p.g.move_to(beside(&p, x, 40.0));
            p.g.need_land(x);
            assert!(p.walk_to(x, 2.0, 60.0), "cannot be reached: {x:.0} from {:.0}", p.hero());
            let got = p.log.got.len();
            p.presses(Thing::Hoard(x), x, 20.0).unwrap_or_else(|| panic!("nothing to dig: {:?}", p.g.prompt()));
            for _ in 0..60 * 12 { if p.g.task.is_none() { break } p.step(Input::default(), Some(x)) }
            p.waits(1.0);
            assert!(p.g.hoards.is_empty(), "still buried");
            let left = p.gathers(x, 12.0, 60.0);
            assert!(p.log.got.len() > got + 1 || p.log.died > 0, "{left:?}");
        }
    }
    println!("magnet: {maps} maps");
    assert!(maps > 0);
}
fn pastime_casts(p: &Player, at: Vec3) -> u8 { p.g.casts_left(at) }

#[test]
fn a_firework_goes_up_and_the_wheel_goes_round() {
    let (mut p, at) = at_the_fair(Station::Firework, 8);
    let had = tokens(&p);
    p.presses(Thing::Station(Station::Firework, at), at, 20.0).expect("a firework");
    p.waits(1.0);
    assert!(tokens(&p) < had);
    let (mut p, at) = at_the_fair(Station::Ride, 9);
    let floor = p.hero().y;
    p.presses(Thing::Station(Station::Ride, at), at, 20.0).expect("a seat");
    let mut top = 0.0_f32;
    for _ in 0..70 { p.waits(1.0); top = top.max(p.hero().y - floor) }
    for _ in 0..90 { p.step(Input { tap: true, ..Input::default() }, None); p.waits(0.5); if p.g.hero.rides.is_none() { break } }
    p.waits(1.0);
    println!("wheel: {top:.0} m up");
    assert!(top > 10.0 && p.g.hero.rides.is_none() && p.log.hurt == 0.0 && (p.hero().y - floor).abs() < 2.0);
}

#[test]
fn a_goal_is_scored_with_the_feet() {
    let mut p = Player::at(SEED, NOON, coldstart::sim::ball::MIDDLE + Vec3::new(4.0, 0.5, 3.0), 10);
    let goal = Vec3::new(coldstart::sim::ball::MIDDLE.x + 40.0, 0.0, coldstart::sim::ball::MIDDLE.z);
    let mut goals = 0;
    for n in 0..60 * 120 {
        let b = p.g.ball.at;
        // Behind it, then through it.
        let way = xz(goal - b).normalize_or(Vec2::X);
        let behind = b - Vec3::new(way.x, 0.0, way.y) * 1.3;
        let on = xz(b - p.hero()).normalize_or_zero().dot(way) > 0.8;
        p.goes(if on { b + Vec3::new(way.x, 0.0, way.y) } else { behind }, 0.3);
        if p.log.goals > 0 { goals += 1; break }
        let _ = n;
    }
    println!("ball: {goals} goals, ball at {:.1}", p.g.ball.at);
    assert!(goals > 0, "{:?} {:?}", p.g.ball.at, p.log.toasts);
}

#[test]
fn the_pit_is_fought_paid_and_closes() {
    let mut best = 0;
    for luck in 0..3 {
        let mut p = Player::at(SEED, NOON, pit::MIDDLE + Vec3::new(0.0, 0.5, 9.0), 60 + luck);
        let life = player::traveller(9, 60 + luck);
        p.g.hero.life = life;
        p.g.hero.dress();
        p.g.hero.life.bag.put(heap(Stuff::Light, 400));
        p.g.hero.life.bag.put(heap(Stuff::Heavy, 400));
        let bell = p.g.places.chunk(pit::AT).stations.iter().find(|s| s.0 == Station::Bell).expect("a bell").1;
        p.presses(Thing::Station(Station::Bell, bell), bell, 30.0).expect("a bell");
        p.waits(0.2);
        assert!(p.g.bout.is_some());
        let mut round = 0;
        for _ in 0..60 * 60 * 8 {
            let Some(b) = p.g.bout else { break };
            round = round.max(b.round);
            if round > 6 { break }
            if p.far(pit::MIDDLE) > 13.0 { p.goes(pit::MIDDLE, 6.0); } else if b.wait > 1.0 && p.g.drops.iter().any(|d| d.is_there()) { p.gathers(pit::MIDDLE, 15.0, 3.0); } else { p.waits(0.1) }
        }
        println!("pit: round {round}, {} felled, got {}, downs {}, died {}", p.log.felled.len(), p.log.got.len(), p.log.downs, p.log.died);
        best = best.max(round);
        // Whoever goes away ends it.
        if p.log.died == 0 {
            p.g.foes.retain(|f| f.side == Side::Friend);
            p.hurries = true;
            assert!(p.walk_to(pit::MIDDLE + Vec3::new(0.0, 0.0, 40.0), 8.0, 40.0), "no way out: {:.0}", p.hero());
            p.waits(1.0);
        } else { p.waits(8.0) }
        assert!(p.g.bout.is_none(), "it goes on without anybody");
        assert!(p.g.foes.iter().all(|f| !f.mind.pit), "they stay");
    }
    assert!(best >= 5, "round {best}: nobody gets to the champion");
}

/// The first day that ends in such a night.
fn day_of(n: Night) -> u32 { (0..400).find(|d| Night::of(SEED, *d) == n).expect("one of them") }

#[test]
fn every_night_comes_and_goes_and_can_be_lived_through() {
    for n in Night::ALL {
        let day = day_of(n);
        let evening = f64::from(day) * DAY_SECONDS + GREY_SECONDS - 61.0;
        // Out in the open, by one who fights.
        let mut p = Player::at(SEED, evening, in_land(SEED, Land::Homes, true), 80 + n as u64);
        p.waits(3.0);
assert!(p.log.sirens == 1, "{n:?} is not announced");
        p.waits(60.0);
        assert_eq!((p.g.omen(), p.log.curfews), (Some(n), 1));
        let mut most = 0;
        for _ in 0..90 { p.waits(1.0); most = most.max(p.g.foes.iter().filter(|f| f.alive() && f.wild()).count()); if p.log.died > 0 { break } }
        println!("{n:?}: {} felled, at most {most}, hurt {:.0}, downs {}, died {}", p.log.felled.len(), p.log.hurt, p.log.downs, p.log.died);
        assert!(n == Night::Quiet || most > 1, "{n:?}: nobody comes");
        if n == Night::Hounds { assert!(p.log.felled.contains(&Kind::Hound) || p.g.foes.iter().any(|f| f.kind == Kind::Hound), "no hounds") }
        // Morning.
        let morning = f64::from(day + 1) * DAY_SECONDS;
        for _ in 0..400 { if p.g.clock > morning + 2.0 { break } p.waits(1.0) }
        assert!(p.g.omen().is_none());
        assert_eq!(p.log.dawns, 1);
    }
}

#[test]
fn who_is_home_at_curfew_is_safe_or_holds_it() {
    let day = 0;
    let mut p = Player::at(SEED, f64::from(day) * DAY_SECONDS + GREY_SECONDS - 5.0, in_land(SEED, Land::Homes, false), 90);
    // A house somewhere in the homes, with its door shut behind one.
    let c = chunk_of(p.hero());
    let (at, _) = (-3..=3).flat_map(|x| (-3..=3).map(move |z| IVec2::new(x, z))).find_map(|o| { let k = p.g.places.chunk(c + o); let gates = k.gates.clone(); k.homes.first().map(|h| ((h.min + h.max) / 2.0, gates)) }).expect("a house");
    p.g.need_land(at);
    let floor = p.g.places.support(at + Vec3::Y * 0.2, 0.3, 1.0);
    p.g.move_to(p.g.places.free_near(Vec3::new(at.x, floor, at.z), 0.3, 1.8, 4.0).unwrap_or(at));
    for _ in 0..200 { p.waits(1.0); if p.log.died > 0 { break } }
    println!("in a house: {} felled, hurt {:.0}, downs {}, died {}", p.log.felled.len(), p.log.hurt, p.log.downs, p.log.died);
    // And in the sanctuary nobody comes at all.
    let mut p = Player::at(SEED, GREY_SECONDS - 5.0, Vec3::new(32.0, 0.5, 48.0), 91);
    p.waits(200.0);
    assert!(p.log.hurt == 0.0, "hurt at home: {:.0}", p.log.hurt);
}

const GREAT: [Kind; 10] = [Kind::Strider, Kind::Collector, Kind::Choir, Kind::Concierge, Kind::Foreman, Kind::Matron, Kind::Champion, Kind::Conductor, Kind::Locomotive, Kind::Chandelier];

#[test]
fn everybody_great_can_be_beaten_alone() {
    let mut never = Vec::new();
    for kind in GREAT {
        let (mut won, mut lost, mut best) = (0, 0, 1.0_f32);
        for luck in 0..4 {
            let at = in_land(SEED, Land::Farms, true);
            let mut p = Player::at(SEED, NOON, at, 100 + luck);
            let level = p.g.hero.life.level;
            let far = beside(&p, at, 24.0);
            let id = p.g.comes_in(kind, level, far).id;
            let from = p.g.steps;
            let done = p.puts_down(&[id], 240.0);
            let left = p.g.foes.iter().find(|f| f.id == id).map_or(0.0, |f| f.health / f.most);
            if done { won += 1; p.waits(1.0); assert!(!p.g.drops.is_empty() || !p.log.got.is_empty(), "{kind:?} leaves nothing"); let left = p.gathers(p.hero(), 40.0, 40.0); if !left.is_empty() { println!("  {kind:?}: out of reach {left:?}") } } else { lost += 1; best = best.min(left) }
            println!("{kind:?} level {level}: {} in {:.0} s, {left:.2} left, downs {}, died {}, hurt {:.0}", if done { "down" } else { "stands" }, (p.g.steps - from) as f32 / 60.0, p.log.downs, p.log.died, p.log.hurt);
        }
        println!("{kind:?}: won {won}, lost {lost}");
        if won == 0 { never.push((kind, best)) }
    }
    assert!(never.is_empty(), "{never:?}");
}

#[test]
fn people_can_be_talked_to_and_traded_with() {
    let mut p = Player::at(SEED, NOON, Vec3::new(32.0, 0.5, 48.0), 11);
    p.waits(2.0);
    let c = chunk_of(p.hero());
    let people: Vec<(u16, Vec3)> = p.g.places.chunk(c).people.iter().enumerate().map(|(n, q)| (n as u16, q.at)).collect();
    assert!(!people.is_empty());
    let mut shops = 0;
    for (n, at) in people {
        p.log.opened.clear();
        p.log.said.clear();
        let said = p.presses(Thing::Person(c, n), at + Vec3::Y * 1.2, 25.0);
        p.waits(0.2);
        println!("{:?} {:?} {:?}", said.as_ref().map(|s| &s.tap), p.log.opened, p.log.said);
        assert!(said.is_some(), "no way to {n} at {at:.1}");
        if p.log.opened.iter().any(|q| matches!(q, Page::Shop { .. })) { shops += 1 }
        assert!(!p.log.opened.is_empty() || !p.log.said.is_empty(), "{n} says nothing");
    }
    assert!(shops > 0, "nobody sells anything");
}
