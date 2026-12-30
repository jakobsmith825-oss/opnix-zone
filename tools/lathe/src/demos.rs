//! Whole small games made with LATHE, each a different kind. They are here to be opened, changed
//! and learnt from, and a test plays every one of them.

pub mod coin_dash;
pub mod lanternwood;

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
            let wrong: Vec<_> = e.said().into_iter().filter(|s| s.wrong).collect();
            assert_eq!(wrong, vec![], "after {} seconds", step / 60);
            if let Some(end) = &e.stage().ended {
                assert!(end.won, "won");
                return;
            }
        }
        panic!("the story has no end");
    }
}
