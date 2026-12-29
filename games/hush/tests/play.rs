//! Delvers who play by themselves: they walk to what they want, dodge late or not at all,
//! and hit things. What they get through, and how, is what these tests are about.

mod common;

use common::Bot;
use glam::Vec2;
use hush::{
    data::{foes::Kind, regions, story::{Ending, Who}},
    sim::{
        Game, Input,
        foe::State,
        map::{Prop, toward},
        menu::{MenuInput, Page},
        save::Save,
    },
};

fn at(game: &Game, prop: Prop) -> Option<Vec2> {
    game.floor.find(|p| p == prop).map(|i| game.floor.props[i].at)
}

/// Goes through the talk that opens the game.
fn start(calling: u8, seed: u64) -> Game {
    let mut game = Game::new(Save::new("BOT", 0, calling, seed));
    for _ in 0..4000 {
        if !game.paused() {
            break;
        }
        game.step(&Input { menu: MenuInput { accept: true, ..MenuInput::default() }, ..Input::default() });
    }
    assert!(!game.paused());
    game
}

#[test]
fn a_delver_walks_the_first_floors_and_comes_home_richer() {
    let mut got = 0;
    for seed in 1..=3 {
        let mut game = start(0, seed);
        let mut bot = Bot { dodge: Some(0.16), blows: 0, hurt: 0 };
        game.enter(1);
        // The lever first, when there is a gate, and then the stair.
        for prop in [Prop::Lever, Prop::Down] {
            let Some(to) = at(&game, prop) else { continue };
            assert!(bot.walk(&mut game, to, 400.0) || game.floor.number == 0, "seed {seed}: never got to {prop:?}, at {:?} of {to:?}, life {}", game.body.at, game.body.life);
            if game.floor.number == 0 {
                break;
            }
            for _ in 0..200 {
                let input = Input { yaw: toward(to - game.body.at), act: true, ..Input::default() };
                game.step(&input);
                if prop == Prop::Lever || game.floor.number == 2 {
                    break;
                }
            }
        }
        got += u32::from(game.floor.number == 2);
        assert!(bot.blows > 5, "it never fought");
        assert!(game.save.gold >= 20 && game.save.lesson + game.save.level > 1);
    }
    assert!(got >= 2, "only {got} of 3 got down a floor");
}

/// A guardian, met at the level it is made for.
fn duel(kind: Kind, dodge: Option<f32>, floor: u16) -> (bool, f32, f32) {
    let mut save = Save::new("BOT", 0, 0, 5);
    save.level = regions::level(floor) as u32;
    save.mae_met = true;
    for t in &mut save.pack {
        t.tier = (regions::depth(floor) / 3) as u8;
    }
    let sum = save.sum();
    save.life = save.max_life(&sum);
    let mut game = Game::new(save);
    game.pages.clear();
    game.enter(floor);
    let i = game.foes.iter().position(|f| f.kind == kind).expect("it is on its floor");
    let middle = game.foes[i].at;
    let keep = game.foes[i].id;
    game.foes.retain(|f| f.id == keep);
    game.body.at = middle + Vec2::new(0.0, 6.0);
    let mut bot = Bot { dodge, blows: 0, hurt: 0 };
    let mut secs = 0.0;
    while secs < 400.0 {
        let Some(foe) = game.foes.iter().find(|f| f.id == keep) else { return (true, secs, game.body.life) };
        if game.pages.iter().any(|p| matches!(p.page, Page::MaeChoice | Page::EndChoice | Page::Say { .. })) && matches!(foe.state, State::Reel { t } if t > 100.0) {
            return (true, secs, game.body.life);
        }
        let to = foe.at;
        bot.step(&mut game, to, true);
        if game.dying.is_some() || game.floor.number != floor {
            return (false, secs, foe_life(&game, keep));
        }
        secs += 1.0 / 60.0;
    }
    (false, secs, foe_life(&game, keep))
}
fn foe_life(game: &Game, id: u32) -> f32 {
    game.foes.iter().find(|f| f.id == id).map_or(0.0, |f| f.life / f.max)
}

#[test]
fn guardians_fall_to_those_who_dodge_and_not_to_those_who_do_not() {
    let all: Vec<(usize, Kind)> = regions::REGIONS.iter().map(|r| r.lord).enumerate().collect();
    std::thread::scope(|scope| {
        let runs: Vec<_> = all.iter().map(|(r, kind)| scope.spawn(move || {
            let floor = regions::lords_floor(*r);
            (*kind, duel(*kind, Some(0.14), floor), duel(*kind, None, floor))
        })).collect();
        let mut won = 0;
        for run in runs {
            let (kind, good, bad) = run.join().unwrap();
            println!("{kind:?}: dodging {good:?}, not {bad:?}");
            assert!(!bad.0, "{kind:?} was beaten by someone who never dodged");
            won += u32::from(good.0);
        }
        assert!(won >= 9, "only {won} of 13 can be beaten by dodging");
    });
}

#[test]
fn every_page_can_be_opened_and_turned() {
    let mut game = start(3, 11);
    for who in [Who::Hesk, Who::Bram, Who::Merrin, Who::Odd, Who::Ness, Who::Olla] {
        game.open(Page::Talk(who));
        let rows = game.view().unwrap().rows.len();
        assert!(rows >= 2);
        for _ in 0..rows * 2 {
            game.step(&Input { menu: MenuInput { step: Some((0, 1)), ..MenuInput::default() }, ..Input::default() });
        }
        game.pages.clear();
    }
    game.open(Page::Book(Default::default()));
    for _ in 0..12 {
        for step in [(1, 0), (0, 1), (0, 1), (-1, 0), (0, -1)] {
            game.step(&Input { menu: MenuInput { step: Some(step), ..MenuInput::default() }, ..Input::default() });
            let v = game.view().unwrap();
            assert!(v.rows.is_empty() && v.nodes.is_empty() || v.at < v.rows.len().max(v.nodes.len()));
        }
        game.step(&Input { menu: MenuInput { accept: true, ..MenuInput::default() }, ..Input::default() });
        game.step(&Input { menu: MenuInput { tab: 1, ..MenuInput::default() }, ..Input::default() });
    }
    game.step(&Input { menu: MenuInput { back: true, ..MenuInput::default() }, ..Input::default() });
    assert!(!game.paused());
}

#[test]
fn the_pack_says_what_is_new_and_what_is_better() {
    let mut game = start(0, 3);
    let on = game.save.arm().unwrap().clone();
    for (id, tier) in [(9001, 6), (9002, 0)] {
        let mut t = on.clone();
        (t.id, t.tier, t.fresh, t.plus) = (id, tier, true, 0);
        game.save.pack.push(t);
    }
    let me = game.save.arm().unwrap().id;
    game.save.pack.iter_mut().find(|t| t.id == me).unwrap().tier = 3;
    game.open(Page::Book(Default::default()));
    let rows = game.view().unwrap().rows;
    assert!(rows.iter().any(|r| r.better == 1) && rows.iter().any(|r| r.better == -1));
    assert!(rows.iter().filter(|r| r.on).all(|r| r.better == 0), "what is on is not better than itself");
    for _ in 0..rows.len() {
        game.step(&Input { menu: MenuInput { step: Some((1, 0)), ..MenuInput::default() }, ..Input::default() });
    }
    assert!(game.view().unwrap().rows.iter().all(|r| !r.fresh), "it was looked at");
}

#[test]
fn a_clean_dodge_and_a_perfect_block_give_an_opening() {
    let mut game = start(0, 3);
    game.enter(1);
    game.foes.truncate(1);
    let at = game.body.at + game.body.ahead() * 1.6;
    game.foes[0].at = at;
    game.foes[0].wake();
    let yaw = game.body.yaw;
    let harm = game.foes[0].harm;
    // Untouched.
    game.step(&Input { yaw, dodge: true, ..Input::default() });
    let life = game.body.life;
    game.take_blow(Some(0), harm, true, at, false);
    assert!(game.body.life == life && game.body.answer > 1.0);
    // Shield up just in time, and shield up too soon.
    for _ in 0..60 {
        game.step(&Input { yaw, ..Input::default() });
        game.foes[0].state = State::Rest { t: 1.0 };
    }
    game.body.answer = 0.0;
    game.step(&Input { yaw, block: true, ..Input::default() });
    let life = game.body.life;
    game.take_blow(Some(0), harm, false, game.body.at + game.body.ahead(), false);
    assert!(game.body.life == life && game.body.answer > 1.0);
    for _ in 0..40 {
        game.foes[0].state = State::Rest { t: 1.0 };
        game.step(&Input { yaw, block: true, ..Input::default() });
    }
    let life = game.body.life;
    game.take_blow(Some(0), harm, false, game.body.at + game.body.ahead(), false);
    assert!(game.body.life < life && game.body.life > life - harm * 0.7, "a plain block stops most of it");
}

#[test]
fn the_story_can_be_ended_three_ways() {
    for (ending, page) in [(Ending::Ring, 0), (Ending::Cut, 1), (Ending::Sing, 2)] {
        let mut game = start(1, 4);
        game.save.mae_spared = true;
        game.save.freed = vec![Who::Rook, Who::Vex, Who::Orin];
        game.save.bells = (0..9).collect();
        game.enter(27);
        game.open(Page::EndChoice);
        for _ in 0..page {
            game.step(&Input { menu: MenuInput { step: Some((0, 1)), ..MenuInput::default() }, ..Input::default() });
        }
        game.step(&Input { menu: MenuInput { accept: true, ..MenuInput::default() }, ..Input::default() });
        assert_eq!(game.save.ending, Some(ending));
        assert!(game.in_town());
        assert_eq!(game.floor.find(|p| p == Prop::Person(Who::Wren)).is_some(), ending != Ending::Ring);
    }
}

#[test]
fn falling_costs_half_and_someone_carries_you_home() {
    let mut game = start(0, 8);
    game.enter(2);
    game.save.gold = 100;
    game.body.life = 0.0;
    for _ in 0..200 {
        game.step(&Input::default());
    }
    assert!(game.in_town() && game.save.gold == 50 && game.save.falls == 1 && game.paused());
}
