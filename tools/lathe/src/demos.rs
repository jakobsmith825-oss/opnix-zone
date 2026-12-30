//! Whole small games made with LATHE, each a different kind. They are here to be opened, changed
//! and learnt from, and a test plays every one of them.

pub mod coin_dash;
pub mod dust_rally;
pub mod emberhop;
pub mod lanternwood;
pub mod last_watch;
pub mod moonboxes;
pub mod papertrail;
pub mod swarm;
pub mod topple;
pub mod wyrmgate;

use oz_lathe::{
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
    Demo { id: "coin_dash", kind: "3D PLATFORMER", teaches: "PLAYERS, COINS, ENEMIES, MOVING PLATFORMS, CO-OP", make: coin_dash::make },
    Demo { id: "lanternwood", kind: "OPEN WORLD RPG", teaches: "QUESTS, TALKING, SHOPS, A BAG, LEVELS, SPELLS, A DUNGEON, A BOSS, SAVING", make: lanternwood::make },
    Demo { id: "wyrmgate", kind: "BOSS FIGHT", teaches: "MODELS WITH BONES, MOVEMENTS FROM CODE, HANDS THAT TAKE HOLD, A DRAGON THAT LOOKS AT YOU", make: wyrmgate::make },
    Demo { id: "emberhop", kind: "PIXEL SIDE-SCROLLER", teaches: "SPRITES, A FLAT WORLD, LEVELS OF TILES, STOMPING", make: emberhop::make },
    Demo { id: "papertrail", kind: "PAPER PUPPETS", teaches: "2D MODELS WITH LIMBS, SPRITES ON THEM, TILE LAYERS, A MAIN MENU, A TALK, A BOOK", make: papertrail::make },
    Demo { id: "last_watch", kind: "FIRST-PERSON SHOOTER", teaches: "THEIR OWN EYES, A RIFLE, WAVES, ENEMIES THAT FIND THEIR WAY", make: last_watch::make },
    Demo { id: "swarm", kind: "HUNDREDS AGAINST YOU", teaches: "CROWDS, ONE SCRIPT FOR MANY, CHOOSING WHAT GROWS", make: swarm::make },
    Demo { id: "topple", kind: "PHYSICS TOY", teaches: "BODIES, TOWERS, A CANNON, AIMING", make: topple::make },
    Demo { id: "moonboxes", kind: "PUZZLE", teaches: "A BOARD OF CELLS, TAKING BACK, NO PHYSICS AT ALL", make: moonboxes::make },
    Demo { id: "dust_rally", kind: "RACING", teaches: "LAND WITH A ROAD, CARS, RIVALS, PLACES", make: dust_rally::make },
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
    use oz_lathe::{script::{Engine, check}, stage::Person};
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

    #[test]
    fn every_key_and_button_a_game_names_is_there() {
        for p in DEMOS.iter().map(|d| (d.make)()).chain([Project::fresh("NEW")]) {
            for a in &p.about.actions {
                assert!(a.keys.iter().all(|k| oz_input::bind::Bind::parse(k).is_some()), "{} {}: {:?}", p.about.title, a.id, a.keys);
                assert!(oz_input::pad::button_named(&a.pad).is_some(), "{} {}: {}", p.about.title, a.id, a.pad);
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
