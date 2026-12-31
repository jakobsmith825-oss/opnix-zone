//! Changing what is in hand for what lies on the ground.

use coldstart::{
    data::stuff::Rare,
    sim::{Game, Input, bag::Item, body::{Hand, Life}, game::Ask, loot::thing},
};
use glam::Vec3;
use oz_core::rng::Rng;

/// Somebody who looks down at a thing at their feet, with two guns already.
fn before(new: Item, bag: usize) -> Game {
    let mut g = Game::new(5, Life::new("TEST"));
    (g.clock, g.first_fell, g.met) = (200.0, true, u64::MAX);
    g.move_to(Vec3::new(700.0, 1.0, 480.0));
    let mut rng = Rng::new(9);
    for n in 0..2 { g.hero.life.guns[n] = Some(thing(&mut rng, 3, 1.0, Rare::Plain, Some(0))) }
    for _ in 0..bag { g.hero.life.bag.items.push(thing(&mut rng, 3, 1.0, Rare::Plain, Some(0))) }
    g.hero.life.hand = Hand::Gun(1);
    g.hero.dress();
    for _ in 0..30 { g.step(&Input::default()) }
    g.foes.clear();
    let at = g.hero.at + g.hero.dir() * 1.2 + Vec3::Y * 0.3;
    g.ask(Ask::Toss { at, vel: Vec3::ZERO, item: new });
    for _ in 0..40 { g.step(&Input { yaw: g.hero.yaw, pitch: -0.9, ..Input::default() }) }
    g
}

#[test]
fn held_it_is_swapped_and_the_old_one_lies_there() {
    let new = thing(&mut Rng::new(77), 6, 1.0, Rare::Great, Some(0));
    for bag in [0, 3, 300] {
        let mut g = before(new, bag);
        let old = g.hero.life.guns[1].unwrap();
        let other = g.hero.life.guns[0];
        let p = g.prompt().expect("nothing is offered");
        assert!(p.hold.is_some_and(|h| h.starts_with("SWAP IT FOR")), "{}", p.tap);
        for _ in 0..60 { g.step(&Input { hold: true, yaw: g.hero.yaw, pitch: -0.9, ..Input::default() }) }
        assert_eq!((g.hero.life.guns, g.hero.life.hand), ([other, Some(new)], Hand::Gun(1)), "with {bag} in the bag");
        assert_eq!(g.hero.life.bag.items.len(), bag);
        assert_eq!(g.drops.iter().filter(|d| matches!(d.what, coldstart::sim::loot::Loot::Item(i) if i == old)).count(), 1);
        assert!(!g.drops.iter().any(|d| matches!(d.what, coldstart::sim::loot::Loot::Item(i) if i == new)));
    }
}
