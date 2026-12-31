//! Whole small games made with gos-engine, each a different kind. They are here to be opened, changed
//! and learnt from, and a test plays every one of them.

pub mod brightholm;
pub mod coin_dash;
pub mod dust_rally;
pub mod emberhop;
pub mod hearthroad;
pub mod lanternwood;
pub mod last_watch;
pub mod moonboxes;
pub mod papertrail;
pub mod swarm;
pub mod topple;
pub mod wyrmgate;

use gos_core::{
    kinds::Kind,
    project::Project,
    scene::{Id, Node, Scene},
};

/// One of them.
pub struct Demo {
    /// What it is called on the command line and as a folder.
    pub id: &'static str,
    /// What kind of game, in a few words.
    pub kind: &'static str,
    /// What can be learnt from it.
    pub teaches: &'static str,
    /// The game.
    pub make: fn() -> Project,
}

/// All of them.
pub const DEMOS: &[Demo] = &[
    Demo { id: "brightholm", kind: "Block world", teaches: "A world of cells that changes, light in caves, day and night, a bag, making things, building, saving", make: brightholm::make },
    Demo { id: "hearthroad", kind: "Tower defence", teaches: "Building with a pointer or a pad, towers that grow, waves, hundreds from one script, stars, a menu of its own", make: hearthroad::make },
    Demo { id: "coin_dash", kind: "3D platformer", teaches: "Players, coins, enemies, moving platforms, co-op", make: coin_dash::make },
    Demo { id: "lanternwood", kind: "Open world RPG", teaches: "Quests, talking, shops, a bag, levels, spells, a dungeon, a boss, saving", make: lanternwood::make },
    Demo { id: "wyrmgate", kind: "Boss fight", teaches: "Models with bones, movements from code, hands that take hold, a dragon that looks at you", make: wyrmgate::make },
    Demo { id: "emberhop", kind: "Pixel side-scroller", teaches: "Sprites, a flat world, levels of tiles, stomping", make: emberhop::make },
    Demo { id: "papertrail", kind: "Paper puppets", teaches: "2D models with limbs, sprites on them, tile layers, a main menu, a talk, a book", make: papertrail::make },
    Demo { id: "last_watch", kind: "First-person shooter", teaches: "Their own eyes, a rifle, waves, enemies that find their way", make: last_watch::make },
    Demo { id: "swarm", kind: "Hundreds against you", teaches: "Crowds, one script for many, choosing what grows", make: swarm::make },
    Demo { id: "topple", kind: "Physics toy", teaches: "Bodies, towers, a cannon, aiming", make: topple::make },
    Demo { id: "moonboxes", kind: "Puzzle", teaches: "A board of cells, taking back, no physics at all", make: moonboxes::make },
    Demo { id: "dust_rally", kind: "Racing", teaches: "Land with a road, cars, rivals, places", make: dust_rally::make },
];

/// By its name.
pub fn find(id: &str) -> Option<&'static Demo> {
    DEMOS.iter().find(|d| d.id == id)
}

/// A node, short.
pub fn n(kind: Kind, name: &str) -> Node {
    Node::new(kind, name)
}
/// A plain block of this size and color.
pub fn block(name: &str, size: [f32; 3], color: &str, surface: &str) -> Node {
    n(Kind::Solid, name).with("size", size).with("color", color).with("surface", surface)
}
/// Another scene, put in here.
pub fn put(scene: &str, name: &str) -> Node {
    n(Kind::Scene, name).with("scene", scene)
}
/// A scene with this on top.
pub fn scene(top: Node, inside: impl FnOnce(&mut Scene)) -> Scene {
    let mut s = Scene::new(top);
    inside(&mut s);
    s
}
/// The number of the node on top of a scene.
pub const TOP: Id = 1;

#[cfg(test)]
mod tests {
    use super::*;
    use gos_core::{script::{Engine, check}, stage::Person};
    use std::{collections::BTreeMap, sync::Arc};

    #[test]
    fn every_demo_starts_and_runs_without_a_word_of_complaint() {
        for d in DEMOS {
            let p = (d.make)();
            for (name, s) in &p.scenes {
                for n in &s.nodes {
                    assert!(n.props.keys().all(|k| n.kind.prop(k).is_some()), "{} {name}: {} has something that is no property: {:?}", d.id, n.name, n.props);
                }
            }
            let p = Arc::new(p.sane());
            assert_eq!(Project::unpack(&p.pack()).as_ref(), Some(&*p), "{} comes back from its file as it was", d.id);
            for (name, text) in &p.scripts {
                assert_eq!(check(name, text), None, "{}", d.id);
            }
            let scenes: Vec<String> = p.scenes.iter().filter(|(_, s)| s.nodes.iter().any(|n| n.kind == Kind::Start)).map(|s| s.0.clone()).collect();
            for s in scenes {
                let mut e = Engine::new(p.clone(), 1, BTreeMap::new());
                for who in 0..p.about.most.min(2) {
                    e.join(Person::new(who, "ANN", glam::Vec3::ONE));
                }
                e.open(&s);
                (0..600).for_each(|_| e.step());
                assert_eq!(e.said().into_iter().filter(|s| s.wrong).collect::<Vec<_>>(), vec![], "{} {s}", d.id);
                assert!(e.stage().ended.is_none() || p.about.most == 0, "{} {s} is over before anybody did a thing", d.id);
            }
        }
    }

    #[test]
    fn the_whole_story_of_lanternwood_can_be_played() {
        let mut p = lanternwood::make();
        p.scripts.insert("tour".into(), include_str!("demos/lanternwood/tour.luau").into());
        for s in ["vale", "crypt"] {
            p.scenes.get_mut(s).unwrap().add(TOP, n(Kind::Group, "Tour").runs("tour"));
        }
        let mut e = Engine::new(Arc::new(p.sane()), 1, BTreeMap::new());
        e.join(Person::new(0, "ANN", glam::Vec3::ONE));
        e.join(Person::new(1, "BOB", glam::Vec3::ONE));
        e.open("vale");
        let mut dice = oz_core::rng::Rng::new(3);
        /// So many steps the story may take: ten minutes.
        const LONG: usize = 60 * 600;
        for step in 0..LONG {
            // Somebody hammers on everything, and answers whatever is asked.
            if step % 7 == 0 {
                let mut s = e.stage_mut();
                for who in 0..2 {
                    let h = &mut s.person_mut(who).unwrap().hands;
                    let key = dice.below(9);
                    h.taps[key] = h.taps[key].wrapping_add(1);
                    h.step = glam::Vec2::new(dice.range(-1.0, 1.0), dice.range(-1.0, 1.0));
                    h.yaw = dice.range(-3.0, 3.0);
                }
            }
            let open = e.stage().lives.iter().find(|(_, l)| l.node.kind == Kind::Choices && l.node.on("open")).map(|(id, l)| (*id, l.node.text("items").split('|').count(), l.node.text("title")));
            if let Some((id, many, title)) = open {
                // (Not to the stone that forgets everything.)
                let index = if title == "THE FIRST STONE" || title == "OLD MARN" || dice.chance(0.6) { 0 } else { dice.below(many) };
                e.choose(id, index, 0);
            }
            e.step();
            let wrong: Vec<_> = e.said().into_iter().inspect(|s| println!("{}", s.text)).filter(|s| s.wrong).collect();
            assert_eq!(wrong, vec![], "after {} seconds", step / 60);
            if let Some(end) = &e.stage().ended {
                assert!(end.won, "won");
                return;
            }
        }
        panic!("the story has no end");
    }

    /// Plays a demo from a scene of its own with a script that plays it, until it is over.
    fn play(id: &str, tour: &str, seconds: usize, people: u8) {
        let mut p = (find(id).unwrap().make)();
        p.scripts.insert("tour".into(), tour.into());
        let scenes: Vec<String> = p.scenes.iter().filter(|(_, s)| s.nodes.iter().any(|n| n.kind == Kind::Start)).map(|s| s.0.clone()).collect();
        for s in scenes {
            p.scenes.get_mut(&s).unwrap().add(TOP, n(Kind::Group, "Tour").runs("tour"));
        }
        let start = p.about.start.clone();
        let mut e = Engine::new(Arc::new(p.sane()), 1, BTreeMap::new());
        (0..people).for_each(|who| e.join(Person::new(who, "ANN", glam::Vec3::ONE)));
        e.open(&start);
        for step in 0..seconds * 60 {
            let open = e.stage().lives.iter().find(|(_, l)| l.node.kind == Kind::Choices && l.node.on("open")).map(|(id, _)| *id);
            if let Some(id) = open {
                e.choose(id, step % 3, 0);
            }
            e.step();
            // (Seen with `--nocapture`: how it goes.)
            if step % 1200 == 0 {
                let s = e.stage();
                let words: Vec<_> = s.lives.values().filter(|l| l.node.kind == Kind::Label).filter_map(|l| l.shown.clone()).collect();
                println!("{id} {} s: {:?} {words:?}", step / 60, s.people.first().and_then(|p| s.lives.get(&p.node)).map(|l| l.spot.at));
            }
            let wrong: Vec<_> = e.said().into_iter().inspect(|s| println!("{}", s.text)).filter(|s| s.wrong).collect();
            assert_eq!(wrong, vec![], "{id} after {} seconds", step / 60);
            if let Some(end) = &e.stage().ended {
                assert!(end.won, "{id} is won, not lost with {}, after {} seconds", end.words, step / 60);
                return;
            }
        }
        panic!("{id} has no end within {seconds} seconds");
    }

    #[test]
    fn a_bot_lights_the_tower_of_brightholm() {
        play("brightholm", include_str!("demos/brightholm/tour.luau"), 400, 0);
    }

    #[test]
    fn emberhop_can_be_won() {
        play("emberhop", include_str!("demos/emberhop/tour.luau"), 240, 0);
    }
    #[test]
    fn papertrail_can_be_won() {
        play("papertrail", include_str!("demos/papertrail/tour.luau"), 240, 0);
    }
    #[test]
    fn last_watch_can_be_won() {
        play("last_watch", include_str!("demos/last_watch/tour.luau"), 400, 0);
    }
    #[test]
    fn wyrmgate_can_be_won() {
        play("wyrmgate", include_str!("demos/wyrmgate/tour.luau"), 300, 0);
    }
    #[test]
    fn swarm_can_be_won() {
        play("swarm", include_str!("demos/swarm/tour.luau"), 260, 0);
    }
    #[test]
    fn topple_can_be_won() {
        play("topple", include_str!("demos/topple/tour.luau"), 300, 0);
    }
    #[test]
    fn dust_rally_can_be_won() {
        play("dust_rally", include_str!("demos/dust_rally/tour.luau"), 300, 0);
    }

    /// What a variable of a node's script holds, as it is written.
    fn holds(e: &Engine, node: &str, name: &str) -> String {
        let id = e.stage().find(0, node).unwrap_or(0);
        e.variables(id).iter().find(|v| v.0 == name).map_or(String::new(), |v| v.1.trim_matches('"').to_string())
    }

    /// Plays HEARTHROAD with a bot until it is over: whether it won, and how many waves came.
    fn hold_the_road(how: &str, builds: bool) -> (bool, usize) {
        /// Three times as fast, all waves are over in so many seconds.
        const LONG: usize = 60 * 420;
        let mut p = hearthroad::make();
        p.scripts.insert("tour".into(), include_str!("demos/hearthroad/tour.luau").into());
        p.scenes.get_mut("valley").unwrap().add(TOP, n(Kind::Group, "Tour").runs("tour").var("how", how).var("builds", builds));
        let mut e = Engine::new(Arc::new(p.sane()), 1, BTreeMap::new());
        e.join(Person::new(0, "ANN", glam::Vec3::ONE));
        e.open("valley");
        let began = std::time::Instant::now();
        let mut slowest = 0.0f32;
        for step in 0..LONG {
            let one = std::time::Instant::now();
            e.step();
            slowest = slowest.max(one.elapsed().as_secs_f32());
            let said = e.said();
            said.iter().for_each(|s| println!("{}", s.text));
            assert!(!said.iter().any(|s| s.wrong), "after {} seconds", step / 60);
            if step % 60 == 0 && holds(&e, "Tour", "done") == "true" {
                println!("{} seconds played in {:?}, the slowest step {:.1} ms", step / 60, began.elapsed(), slowest * 1000.0);
                return (holds(&e, "Tour", "won") == "true", holds(&e, "Keep", "wave").parse().unwrap_or(0));
            }
        }
        panic!("it has no end");
    }

    #[test]
    fn the_hearth_is_held_with_towers_and_lost_without() {
        assert_eq!(hold_the_road("normal", true), (true, 15), "sensible towers win");
        assert_eq!(hold_the_road("hard", true), (true, 15), "even when it is hard");
        let (won, waves) = hold_the_road("easy", false);
        assert!(!won && waves < 6, "nothing built is lost soon, even when it is easy: {waves}");
    }

    /// Everything is built, made stronger and sold with a stick, with keys and with a pointer.
    #[test]
    fn towers_are_built_by_stick_by_keys_and_by_pointer() {
        let p = Arc::new(hearthroad::make().sane());
        let mut e = Engine::new(p.clone(), 1, BTreeMap::new());
        e.join(Person::new(0, "ANN", glam::Vec3::ONE));
        e.join(Person::new(1, "BOB", glam::Vec3::X));
        e.open("valley");
        let mut hands = [gos_core::stage::Hands::default(), gos_core::stage::Hands::default()];
        fn run(e: &mut Engine, hands: &[gos_core::stage::Hands; 2], steps: usize) {
            for _ in 0..steps {
                (0..2).for_each(|who| e.hands(who, hands[who as usize]));
                e.step();
            }
            assert_eq!(e.said().into_iter().filter(|s| s.wrong).collect::<Vec<_>>(), vec![]);
        }
        let press = |e: &mut Engine, hands: &mut [gos_core::stage::Hands; 2], who: usize, id: &str| {
            let i = p.about.actions.iter().position(|a| a.id == id).unwrap_or_else(|| panic!("no action {id}"));
            hands[who].taps[i] = hands[who].taps[i].wrapping_add(1);
            hands[who].held |= 1 << i;
            run(e, hands, 2);
            hands[who].held = 0;
            run(e, hands, 2);
        };
        let coins = |e: &Engine| holds(e, "Keep", "coins").parse::<i32>().unwrap();
        run(&mut e, &hands, 30);
        // The menu of its own begins it.
        let normal = e.stage().find(0, "Normal").unwrap();
        e.handle(normal, gos_core::value::Value::Flag(true), 0);
        run(&mut e, &hands, 30);
        assert_eq!(holds(&e, "Keep", "playing"), "true");
        assert_eq!(coins(&e), 180);
        // A bow where the hand begins, then the hand goes one place on for a stick held shortly.
        press(&mut e, &mut hands, 0, "build");
        assert_eq!((holds(&e, "Keep", "built").as_str(), coins(&e)), ("1", 130));
        let cell = |e: &Engine| holds(e, "Hand", "cell").parse::<i32>().unwrap();
        let was = cell(&e);
        hands[0].step.x = 1.0;
        run(&mut e, &hands, 6);
        hands[0].step.x = 0.0;
        run(&mut e, &hands, 2);
        assert_eq!(cell(&e), was + 1, "one push, one place");
        press(&mut e, &mut hands, 0, "tower_3");
        press(&mut e, &mut hands, 0, "build");
        assert_eq!((holds(&e, "Keep", "built").as_str(), coins(&e)), ("2", 60));
        // The other one points at the bow with a mouse and makes it stronger, then sells it.
        let first = glam::Vec3::new((8.0 - 10.5) * 2.0, 0.0, (2.0 - 5.0) * 2.0);
        let eye = glam::Vec3::new(0.0, 30.0, 25.0);
        hands[1].mouse = Some((eye, (first - eye).normalize()));
        run(&mut e, &hands, 4);
        press(&mut e, &mut hands, 1, "point");
        assert_eq!(coins(&e), 60, "a tower that is there is chosen, not built over");
        press(&mut e, &mut hands, 1, "upgrade");
        assert_eq!(coins(&e), 15);
        press(&mut e, &mut hands, 1, "sell");
        assert_eq!(coins(&e), 15, "asked once more");
        press(&mut e, &mut hands, 1, "sell");
        assert_eq!(coins(&e), 15 + 66);
        // And builds one where it points.
        hands[1].mouse = Some((eye, (first - glam::Vec3::X * 4.0 - eye).normalize()));
        run(&mut e, &hands, 4);
        press(&mut e, &mut hands, 1, "point");
        press(&mut e, &mut hands, 1, "point");
        assert_eq!((holds(&e, "Keep", "built").as_str(), coins(&e)), ("3", 31));
        // Time stands still, goes on, and they come.
        press(&mut e, &mut hands, 0, "hold");
        assert_eq!(holds(&e, "Keep", "held"), "true");
        press(&mut e, &mut hands, 0, "hold");
        press(&mut e, &mut hands, 0, "next");
        run(&mut e, &hands, 120);
        assert_eq!(holds(&e, "Keep", "wave"), "1");
        assert!(e.stage().lives.values().any(|l| l.node.name == "shade" && !l.node.hidden), "somebody comes");
    }

    /// It rises, is lit, and what is dug and laid on it is there again after it was kept.
    #[test]
    fn an_island_of_blocks_rises_and_is_kept() {
        let p = Arc::new(brightholm::make().sane());
        let play = |kept: BTreeMap<String, gos_core::value::Value>, menu: &str, more: &str| {
            let mut p = (*p).clone();
            p.scripts.insert("hands".into(), format!("function start() wait(0.2) local isle = world.find('Isle') isle:find('{menu}'):send('press', players()[1]) while not isle.ready do wait(0.1) end\n{more}\nend"));
            p.scenes.get_mut("isle").unwrap().add(TOP, n(Kind::Group, "Hands").runs("hands"));
            let mut e = Engine::new(Arc::new(p), 1, kept);
            e.join(Person::new(0, "ANN", glam::Vec3::ONE));
            e.open("isle");
            let began = std::time::Instant::now();
            (0..60 * 22).for_each(|_| e.step());
            println!("{menu}: {:?} for {} cells", began.elapsed(), e.stage().lives.values().find_map(|l| l.laid.as_ref()).map_or(0, |l| l.len()));
            assert_eq!(e.said().into_iter().map(|s| (s.text, s.place)).collect::<Vec<_>>(), vec![]);
            e
        };
        let e = play(BTreeMap::new(), "New", "local c = isle:find('Ground'):cell(isle.spawn) isle:lay(c, 'brick') isle:dig(c - vec(0, 1, 0), true)\nisle:touched()");
        let kept = e.to_save().expect("it is kept by itself");
        assert!(e.stage().lives.values().any(|l| l.node.name == "Hog"), "hogs graze there");
        let bricks = |e: &Engine| { let s = e.stage(); let l = s.lives.values().find(|l| l.laid.is_some()).unwrap(); l.laid.as_ref().unwrap().iter().filter(|c| c.1.0 == 11).count() };
        assert_eq!(bricks(&e), 1);
        // A friend who comes gets all of it in one message, and one can only be so large.
        let told = bincode::serialize(&gos_core::net::laid(&e.stage())).unwrap().len();
        println!("to a guest: {} KB", told / 1024);
        assert!((1_000..2_000_000).contains(&told), "{told}");
        let e = play(kept, "Continue", "");
        assert_eq!(bricks(&e), 1, "what was built is there again");
    }

    /// Everybody has a bag of their own, sees what the others build, and one who comes later comes in too.
    #[test]
    fn friends_live_on_one_island() {
        let mut p = brightholm::make().sane();
        p.scripts.insert("hands".into(), r#"
            function start()
                wait(0.2)
                local isle = world.find("Isle")
                isle:find("New"):send("press", players()[1])
                while not isle.ready do wait(0.1) end
                wait(1)
                local a, b = players()[1].node, players()[2].node
                here = tostring(a.here) .. tostring(b.here)
                a:gain("planks", 5)
                bags = a:has("planks") .. " " .. b:has("planks")
                while #players() < 3 do wait(0.1) end
                wait(1)
                late = tostring(players()[3].node.here)
            end"#.into());
        p.scenes.get_mut("isle").unwrap().add(TOP, n(Kind::Group, "Hands").runs("hands"));
        let mut e = two(p, "isle");
        (0..60 * 14).for_each(|_| e.step());
        e.join(Person::new(2, "CID", glam::Vec3::X));
        (0..60 * 4).for_each(|_| e.step());
        assert_eq!(e.said(), vec![]);
        let id = e.stage().find(0, "Hands").unwrap();
        let all = e.variables(id);
        let of = |name: &str| all.iter().find(|v| v.0 == name).map_or("nil", |v| v.1.trim_matches('"'));
        assert_eq!((of("here"), of("bags"), of("late")), ("truetrue", "5 0", "true"));
    }

    #[test]
    fn every_key_and_button_a_game_names_is_there() {
        for p in DEMOS.iter().map(|d| (d.make)()).chain([Project::fresh("NEW")]) {
            for a in &p.about.actions {
                assert!(a.keys.iter().all(|k| oz_input::bind::Bind::parse(k).is_some()), "{} {}: {:?}", p.about.title, a.id, a.keys);
                assert!(a.pad.is_empty() || oz_input::pad::button_named(&a.pad).is_some(), "{} {}: {}", p.about.title, a.id, a.pad);
            }
        }
    }

    /// A demo with two players in it, at one of its scenes.
    fn two(p: Project, scene: &str) -> Engine {
        let mut e = Engine::new(Arc::new(p.sane()), 1, BTreeMap::new());
        for who in 0..2 {
            e.join(Person::new(who, "ANN", glam::Vec3::ONE));
        }
        e.open(scene);
        (0..60).for_each(|_| e.step());
        e
    }

    #[test]
    fn it_is_lost_when_the_last_one_on_their_feet_leaves() {
        for id in ["last_watch", "swarm"] {
            let mut p = (DEMOS.iter().find(|d| d.id == id).unwrap().make)();
            p.scripts.insert("knock".into(), "function start()\n    wait(3.5)\n    local h = players()[1].node\n    for i = 1, 40 do h:hurt(500, h.at) wait(0.05) end\nend\n".into());
            let scene = p.about.start.clone();
            p.scenes.get_mut(&scene).unwrap().add(TOP, n(Kind::Group, "Knock").runs("knock"));
            let mut e = two(p, &scene);
            (0..240).for_each(|_| e.step());
            assert!(e.stage().ended.is_none(), "{id}: one still stands");
            e.leave(1);
            (0..240).for_each(|_| e.step());
            assert_eq!(e.stage().ended.as_ref().map(|e| e.won), Some(false), "{id}: {:?}", e.said());
        }
    }

    #[test]
    fn those_who_come_into_the_crypt_together_all_have_room() {
        let mut p = lanternwood::make();
        p.scripts.insert("go".into(), "function start()\n    wait(0.2)\n    use(\"book\").data.came = \"vale\"\n    if self.scene ~= \"crypt\" then world.go(\"crypt\") end\nend\n".into());
        p.scenes.get_mut("vale").unwrap().add(TOP, n(Kind::Group, "Go").runs("go"));
        let mut e = Engine::new(Arc::new(p.sane()), 1, BTreeMap::new());
        for who in 0..4 {
            e.join(Person::new(who, "ANN", glam::Vec3::ONE));
        }
        e.open("vale");
        (0..90).for_each(|_| e.step());
        let s = e.stage();
        assert_eq!(s.scene, "crypt");
        for p in &s.people {
            let at = s.lives[&p.node].spot.at;
            assert!(s.room(at + glam::Vec3::Y * 0.1, 0.5, 1.4), "{} stands in the rock at {at}", p.id);
        }
    }
}
