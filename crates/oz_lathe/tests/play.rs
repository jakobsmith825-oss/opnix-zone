//! Plays small games through without a screen.

use glam::{Vec2, Vec3};
use oz_lathe::{
    edit::Edit,
    eye::Eye,
    kinds::Kind,
    net::{self, Mirror},
    project::Project,
    scene::{Node, Scene},
    script::{Engine, facts},
    stage::{Hands, Person, Show, Stage},
    value::{Cell, Value},
};
use std::{collections::BTreeMap, sync::Arc};

fn hands(x: f32, y: f32) -> Hands {
    Hands { step: Vec2::new(x, y), ..Hands::default() }
}
/// The usual project with more in its main scene.
fn with(change: impl FnOnce(&mut Project, &mut Scene)) -> Engine {
    let mut p = Project::fresh("TRY");
    let mut main = p.scenes["main"].clone();
    change(&mut p, &mut main);
    p.scenes.insert("main".into(), main);
    let mut e = Engine::new(Arc::new(p), 1, BTreeMap::new());
    e.stage_mut().join(Person::new(0, "ANN", Vec3::ONE));
    e.open("main");
    assert_eq!(e.said(), vec![]);
    e
}
fn run(e: &mut Engine, steps: usize) {
    (0..steps).for_each(|_| e.step());
}
fn at(e: &Engine, name: &str) -> Vec3 {
    let s = e.stage();
    let id = s.find(0, name).unwrap_or_else(|| panic!("no {name}"));
    s.lives[&id].spot.at
}
fn var(e: &Engine, name: &str, what: &str) -> String {
    let id = e.stage().find(0, name).unwrap();
    e.variables(id).into_iter().find(|v| v.0 == what).map_or("nil".into(), |v| v.1)
}

#[test]
fn a_walker_walks_jumps_and_lands() {
    let mut e = with(|_, _| {});
    run(&mut e, 30);
    let from = at(&e, "Hero");
    assert!(from.y.abs() < 0.05, "it stands on the ground: {from}");
    e.hands(0, hands(0.0, 1.0));
    run(&mut e, 60);
    let to = at(&e, "Hero");
    assert!((from.z - to.z - 5.6).abs() < 0.6, "about 6 metres a second: {from} {to}");
    let mut h = hands(0.0, 0.0);
    (h.held, h.taps[0]) = (1, 1);
    e.hands(0, h);
    let mut top: f32 = 0.0;
    for _ in 0..80 {
        e.step();
        top = top.max(at(&e, "Hero").y);
    }
    assert!((top - 2.0).abs() < 0.2, "two metres high: {top}");
    assert!(at(&e, "Hero").y < 0.05);
}

#[test]
fn walkers_go_up_stairs_and_ramps_along_walls_and_never_stick() {
    let mut e = with(|_, m| {
        for i in 0..8 {
            m.add(1, Node::new(Kind::Solid, format!("Stair{i}")).put(0.0, 0.15 + i as f32 * 0.3, 2.0 - i as f32 * 0.4).with("size", [4.0, 0.3, 0.4]));
        }
        m.add(1, Node::new(Kind::Solid, "Top").put(0.0, 2.25, -4.0).with("size", [4.0, 0.3, 5.7]));
        m.add(1, Node::new(Kind::Solid, "Ramp").put(6.0, 1.0, 0.0).with("shape", "ramp").with("size", [4.0, 2.0, 6.0]));
        m.add(1, Node::new(Kind::Solid, "Wall").put(12.0, 1.0, 0.0).with("size", [1.0, 2.0, 30.0]));
    });
    // Up the stairs.
    run(&mut e, 20);
    e.hands(0, hands(0.0, 1.0));
    run(&mut e, 75);
    assert!(at(&e, "Hero").y > 2.3, "{}", at(&e, "Hero"));
    // Up the ramp, evenly.
    let put = |e: &mut Engine, to: Vec3| {
        let id = e.stage().find(0, "Hero").unwrap();
        e.stage_mut().put(id, Some(to), None);
    };
    put(&mut e, Vec3::new(6.0, 0.02, 5.0));
    let mut last = 5.0;
    for i in 0..60 {
        e.step();
        let h = at(&e, "Hero");
        assert!(i < 20 || last - h.z > 0.07, "sticks at {h} in step {i}");
        last = h.z;
    }
    // Along the wall, pushing into it, for a long time.
    put(&mut e, Vec3::new(10.9, 0.02, 14.0));
    e.hands(0, hands(1.0, 1.0));
    last = 14.0;
    for i in 0..240 {
        e.step();
        let h = at(&e, "Hero");
        assert!(i < 20 || last - h.z > 0.05, "sticks at {h} in step {i}");
        assert!(h.x < 11.17);
        last = h.z;
    }
}

#[test]
fn bodies_fall_and_roll_and_are_pushed() {
    let mut e = with(|_, m| {
        m.add(1, Node::new(Kind::Body, "Ball").put(0.0, 3.0, 0.0).with("shape", "ball"));
        m.add(1, Node::new(Kind::Body, "Crate").put(0.0, 0.5, 3.0));
    });
    run(&mut e, 120);
    let b = at(&e, "Ball");
    assert!((b.y - 0.5).abs() < 0.05, "{b}");
    let c = at(&e, "Crate");
    e.hands(0, hands(0.0, 1.0));
    run(&mut e, 60);
    assert!(at(&e, "Crate").z < c.z - 0.5, "pushed: {} {}", c, at(&e, "Crate"));
}

#[test]
fn a_mover_carries_who_stands_on_it() {
    let mut e = with(|_, m| {
        m.add(1, Node::new(Kind::Mover, "Lift").put(0.0, 0.2, 6.0).with("size", [3.0, 0.4, 3.0]).with("path", vec![Vec3::ZERO, Vec3::new(5.0, 3.0, 0.0)]).with("rest", 1.0).with("way", "once"));
        m.nodes.iter_mut().find(|n| n.kind == Kind::Start).unwrap().place.at.y = 0.6;
    });
    run(&mut e, 300);
    let h = at(&e, "Hero");
    let _ = &h;
    assert!(h.distance(Vec3::new(5.0, 3.4, 6.0)) < 0.3, "{h}");
}

#[test]
fn scripts_see_what_happens_and_labels_show_it() {
    let mut e = with(|p, m| {
        p.scripts.insert("coin".into(), "--- A coin.\nworth = export(\"worth\", 1, \"What it is worth\")\nfunction enter(other)\n  if other.player then\n    local w = world.find(\"Main\")\n    w.score += worth\n    other.player.coins = (other.player.coins or 0) + 1\n    sound.play(\"coin\", self.at)\n    self:remove()\n  end\nend".into());
        p.scripts.insert("rules".into(), "score = 0\ntold = \"\"\nfunction joined(p) told = p.name end\nfunction hurt(n) score -= n return score end\nfunction start() wait(0.5) told = told .. \"!\" end".into());
        m.nodes[0].script = "rules".into();
        for i in 0..3 {
            m.add(1, Node::new(Kind::Zone, format!("Coin{i}")).put(0.0, 0.8, 4.0 - i as f32).runs("coin").var("worth", 10.0));
        }
        m.add(1, Node::new(Kind::Label, "Score").with("text", "SCORE {score}"));
    });
    assert_eq!(var(&e, "Main", "told"), "ANN");
    e.hands(0, hands(0.0, 1.0));
    run(&mut e, 80);
    assert_eq!(e.said(), vec![]);
    assert_eq!((var(&e, "Main", "score"), var(&e, "Main", "told")), ("30".into(), "ANN!".into()));
    assert!(e.stage().find(0, "Coin1").is_none());
    let label = e.stage().find(0, "Score").unwrap();
    assert_eq!(e.stage().lives[&label].shown.as_deref(), Some("SCORE 30"));
    assert_eq!(e.stage().cues.iter().filter(|c| matches!(&c.what, Show::Sound(n, ..) if n == "coin")).count(), 3);
    assert_eq!(e.run(0, "world.find(\"Main\"):hurt(5)"), Ok("25".into()));
}

#[test]
fn what_goes_wrong_is_said_with_its_line_and_the_rest_goes_on() {
    let mut e = with(|_, _| {});
    let set = |e: &mut Engine, text: &str| {
        let mut p = (*e.stage().project).clone();
        p.scripts.insert("bad".into(), text.into());
        let mut main = p.scenes["main"].clone();
        main.nodes[0].script = "bad".into();
        p.scenes.insert("main".into(), main);
        *e = Engine::new(Arc::new(p), 1, BTreeMap::new());
        e.stage_mut().join(Person::new(0, "ANN", Vec3::ONE));
        e.open("main");
        run(e, 5);
        e.said()
    };
    let one = |said: Vec<oz_lathe::script::Said>| {
        assert_eq!(said.len(), 1, "{said:?}");
        (said[0].text.clone(), said[0].place.clone().unwrap_or_default())
    };
    let (text, place) = one(set(&mut e, "x = 1\nfunction tick()\n  nothing.at = 3\nend"));
    assert!(place == ("bad".into(), 3) && text.contains("nil"), "{text} {place:?}");
    let (text, place) = one(set(&mut e, "function start()\n  while true do end\nend"));
    assert!(place == ("bad".into(), 2) && text.contains("never ends"), "{text} {place:?}");
    let (text, place) = one(set(&mut e, "function start(\n  x = = 3\nend"));
    assert!(place.0 == "bad" && !text.is_empty(), "{text} {place:?}");
    let (text, _) = one(set(&mut e, "function start() self.hidden = true sound.play(\"nope\") end"));
    assert!(text.contains("no sound \"nope\""), "{text}");
    let (text, _) = one(set(&mut e, "function tick() wait(1) end"));
    assert!(text.contains("wait"), "{text}");
    let (text, _) = one(set(&mut e, "function start() world.find(\"Ground\").surface = \"cheese\" end"));
    assert!(text.contains("surface"), "{text}");
    assert_eq!(set(&mut e, "function start() assert(io == nil and require == nil and loadstring == nil) end"), vec![]);
}

#[test]
fn waiting_tweens_timers_and_every_go_on_together() {
    let mut e = with(|p, m| {
        p.scripts.insert("t".into(), "n = 0 rung = 0 heard = 0\nfunction start()\n  every(0.1, function() n += 1 return n < 5 end)\n  local door = world.find(\"Door\")\n  door:tween(\"at\", vec(0, 9, 0), 0.5, \"bounce\")\n  door:tween(\"color\", \"red\", 0.5)\n  world.find(\"Clock\"):on(\"done\", function() rung += 1 end)\n  self:on(\"ping\", function(a) heard += a end)\n  wait(1)\n  self:send(\"ping\", 4)\nend".into());
        m.nodes[0].script = "t".into();
        m.add(1, Node::new(Kind::Solid, "Door"));
        m.add(1, Node::new(Kind::Timer, "Clock").with("seconds", 0.25));
    });
    run(&mut e, 90);
    assert_eq!(e.said(), vec![]);
    assert_eq!((var(&e, "Main", "n"), var(&e, "Main", "rung"), var(&e, "Main", "heard")), ("5".into(), "6".into(), "4".into()));
    assert!((at(&e, "Door").y - 9.0).abs() < 1e-3);
    let door = e.stage().find(0, "Door").unwrap();
    assert_eq!(e.stage().lives[&door].node.vec("color"), oz_lathe::value::color("red").unwrap());
}

#[test]
fn a_script_changed_while_it_runs_keeps_what_it_knew() {
    let mut e = with(|p, m| {
        p.scripts.insert("t".into(), "n = 0 step = 1\nfunction tick() n += step end".into());
        m.nodes[0].script = "t".into();
    });
    run(&mut e, 10);
    let mut p = (*e.stage().project).clone();
    p.scripts.insert("t".into(), "n = 0 step = 5\nfunction tick() n += step end".into());
    let mut ground = p.scenes["main"].nodes.iter().find(|n| n.name == "Ground").unwrap().clone();
    ground.set("color", "red");
    *p.scenes.get_mut("main").unwrap().node_mut(ground.id).unwrap() = ground.clone();
    e.renew(Arc::new(p), &[Edit::Node { scene: "main".into(), node: Box::new(ground), before: None }]);
    run(&mut e, 2);
    assert_eq!(var(&e, "Main", "n"), "20", "10 and twice 5");
    let g = e.stage().find(0, "Ground").unwrap();
    assert_eq!(e.stage().lives[&g].node.vec("color"), oz_lathe::value::color("red").unwrap());
}

#[test]
fn walkers_find_their_way_around_a_wall() {
    let mut e = with(|p, m| {
        let mut foe = Scene::new(Node::new(Kind::Walker, "Foe").with("moves", "script").runs("foe").of("foes"));
        foe.add(1, Node::new(Kind::Robot, "Robot"));
        p.scenes.insert("foe".into(), foe);
        p.scripts.insert("foe".into(), "there = false\nfunction start() found = self:go(vec(0, 0, -8)) end\nfunction arrived() there = true end".into());
        m.add(1, Node::new(Kind::Solid, "Wall").put(0.0, 1.0, -4.0).with("size", [12.0, 2.0, 1.0]));
        m.add(1, Node::new(Kind::Scene, "Foe").put(0.0, 0.0, 0.0).with("scene", "foe"));
    });
    // (The scene's node stands around it and has its name too.)
    run(&mut e, 60 * 8);
    let foe = e.stage().group("foes")[0];
    let there = e.variables(foe).into_iter().find(|v| v.0 == "there").unwrap().1;
    assert_eq!(there, "true", "it is at {}", e.stage().lives[&foe].spot.at);
}

#[test]
fn spawners_zones_grids_and_choices() {
    let mut e = with(|p, m| {
        let mut foe = Scene::new(Node::new(Kind::Body, "Rock").of("rocks"));
        foe.add(1, Node::new(Kind::Lamp, "Lamp"));
        p.scenes.insert("rock".into(), foe);
        p.scripts.insert("t".into(), "chosen = \"\" seen = 0\nfunction start()\n  local g = world.find(\"Blocks\")\n  g:put(vec(0, 0, 0), \"grass\") g:take(vec(3, 0, 0))\n  first = g:tile(vec(0, 0, 0))\n  local c = world.find(\"Ask\")\n  c:on(\"choose\", function(i, item, who) chosen = item .. i .. who.name end)\n  world.find(\"Rocks\"):on(\"spawned\", function() seen += 1 end)\nend".into());
        m.nodes[0].script = "t".into();
        m.add(1, Node::new(Kind::Spawner, "Rocks").put(8.0, 3.0, 0.0).with("scene", "rock").with("every", 0.1).with("most", 3.0).with("spread", 2.0));
        m.add(1, Node::new(Kind::Grid, "Blocks").put(-9.0, 0.0, 0.0).with("cells", vec![Cell { at: [3, 0, 0], tile: 0, turn: 0 }]));
        m.add(1, Node::new(Kind::Choices, "Ask").with("items", "TEA | COFFEE"));
    });
    let time = e.stage().time;
    run(&mut e, 60);
    assert!(e.stage().waiting && e.stage().group("rocks").is_empty() && e.stage().time > time, "everybody waits");
    let ask = e.stage().find(0, "Ask").unwrap();
    e.choose(ask, 1, 0);
    run(&mut e, 90);
    assert_eq!(e.said(), vec![]);
    assert_eq!((var(&e, "Main", "chosen"), var(&e, "Main", "seen"), var(&e, "Main", "first")), ("COFFEE2ANN".into(), "3".into(), "grass".into()));
    assert_eq!(e.stage().group("rocks").len(), 3);
    let blocks = e.stage().find(0, "Blocks").unwrap();
    assert_eq!(e.stage().lives[&blocks].laid.as_ref().unwrap().len(), 1);
}

#[test]
fn whoever_falls_comes_back() {
    let mut e = with(|_, _| {});
    e.hands(0, hands(1.0, 0.0));
    let mut low: f32 = 0.0;
    for _ in 0..500 {
        e.step();
        low = low.min(at(&e, "Hero").y);
    }
    assert!(low < -20.0, "it fell to {low}");
    e.hands(0, hands(0.0, 0.0));
    run(&mut e, 200);
    assert!(at(&e, "Hero").y.abs() < 0.1);
}

#[test]
fn every_way_of_looking_sees_the_player() {
    for view in ["follow", "behind", "eyes", "side", "above"] {
        for flat in [false, true] {
            let mut e = with(|p, _| {
                let hero = p.scenes.get_mut("hero").unwrap();
                let c = hero.nodes.iter_mut().find(|n| n.kind == Kind::Camera).unwrap();
                c.set("view", view);
                c.set("flat", flat);
            });
            let mut eye = Eye::default();
            e.hands(0, hands(1.0, 0.0));
            let mut seen = Default::default();
            for _ in 0..90 {
                e.step();
                seen = eye.see(&e.stage(), 0, 0.0, 0.0, 1.0, 1.0 / 60.0);
            }
            let me = at(&e, "Hero") + Vec3::Y;
            let way = (me - seen.at).normalize_or_zero();
            assert!(view == "eyes" || way.dot(seen.turn * Vec3::NEG_Z) > 0.97, "{view} {flat}: {seen:?} {me}");
            assert!(seen.at.is_finite() && seen.turn.is_finite());
        }
    }
}

#[test]
fn a_camera_looks_through_trunks_and_stops_at_walls() {
    // (Behind the hero, who looks along -z.)
    for (size, far) in [([0.6, 5.0, 0.6], 7.0), ([9.0, 5.0, 0.6], 2.45)] {
        let mut e = with(|p, m| {
            let hero = p.scenes.get_mut("hero").unwrap();
            let c = hero.nodes.iter_mut().find(|n| n.kind == Kind::Camera).unwrap();
            c.set("view", "behind");
            c.set("far", 7.0);
            // (They start six metres before the middle.)
            m.add(1, Node::new(Kind::Solid, "Tree").with("size", size).put(0.0, 2.5, 9.0));
        });
        run(&mut e, 60);
        let me = at(&e, "Hero");
        let mut eye = Eye::default();
        let seen = eye.see(&e.stage(), 0, 0.0, 0.0, 1.0, 1.0 / 60.0);
        assert!((seen.at.z - me.z - far).abs() < 0.2, "{size:?}: {seen:?} {me}");
        assert!(seen.clear.is_some_and(|c| c.distance(me) < 3.0));
    }
}

#[test]
fn a_guest_sees_what_the_host_does_and_walks_at_once() {
    let mut e = with(|p, m| {
        p.scripts.insert("t".into(), "score = 0\nfunction start() every(0.5, function() score += 1 end) wait(1) world.spawn(\"rock\", vec(3, 4, 0)) world.find(\"Old\"):remove() world.find(\"Ground\").color = \"red\" end".into());
        p.scenes.insert("rock".into(), Scene::new(Node::new(Kind::Body, "Rock")));
        m.nodes[0].script = "t".into();
        m.add(1, Node::new(Kind::Solid, "Old").put(9.0, 1.0, 0.0));
        m.add(1, Node::new(Kind::Mover, "Lift").put(6.0, 1.0, 0.0));
        m.add(1, Node::new(Kind::Label, "Score"));
    });
    e.join(Person::new(1, "BOB", Vec3::X));
    let mut guest = Stage::new(e.stage().project.clone(), 1);
    guest.me = 1;
    let mut mirror = Mirror::default();
    let mut step = 0u32;
    // What is on its way: six steps each way, a tenth of a second.
    let (mut up, mut down): (Vec<(usize, u32, Hands)>, Vec<(usize, f64, net::Report)>) = (Vec::new(), Vec::new());
    let (mut had, mut most_off) = (0u32, 0.0f32);
    for i in 0..400 {
        let now = i as f64 / 60.0;
        for (_, s, h) in up.extract_if(.., |u| u.0 <= i) {
            had = s;
            e.hands(1, h);
        }
        e.step();
        if i % 5 == 0 {
            down.push((i + 6, now, net::report(&e.stage(), 1, vec![(1, had)])));
        }
        for (_, t, r) in down.extract_if(.., |d| d.0 <= i) {
            let bytes = serde_json::to_vec(&r).unwrap();
            assert!(bytes.len() < 4000, "{}", bytes.len());
            mirror.hear(&mut guest, 1, t, r);
        }
        mirror.show(&mut guest, 1, now - 0.1);
        if mirror.act == 0 {
            continue;
        }
        step += 1;
        let h = if (60..200).contains(&i) { hands(1.0, 0.5) } else { hands(0.0, 0.0) };
        up.push((i + 6, step, h));
        if let Some(p) = guest.person_mut(1) {
            p.hands = h;
        }
        guest.step();
        mirror.stepped(&mut guest, 1, step);
        if i == 70 {
            let me = guest.person(1).unwrap().node;
            assert!(guest.lives[&me].velocity.length() > 3.0, "it goes at once: {}", guest.lives[&me].velocity);
        }
        if i > 90 && i < 200 {
            let me = guest.person(1).unwrap().node;
            // The host is where I was some steps ago.
            if std::env::var_os("SEE").is_some() { eprintln!("{i} {} {}", guest.lives[&me].spot.at, e.stage().lives[&me].spot.at); }
            most_off = most_off.max(guest.lives[&me].spot.at.distance(e.stage().lives[&me].spot.at));
        }
    }
    assert!(most_off < 1.4, "{most_off}");
    let host = e.stage();
    for name in ["Hero", "Rock", "Ground"] {
        let (a, b) = (host.find(0, name).unwrap(), guest.find(0, name).unwrap());
        assert_eq!(a, b);
        assert!(host.lives[&a].spot.at.distance(guest.lives[&b].spot.at) < 0.05, "{name}: {} {}", host.lives[&a].spot.at, guest.lives[&b].spot.at);
    }
    let me = guest.person(1).unwrap().node;
    assert!(host.lives[&me].spot.at.distance(guest.lives[&me].spot.at) < 0.05);
    let (lift, g) = (host.find(0, "Lift").unwrap(), host.find(0, "Ground").unwrap());
    assert!(host.lives[&lift].spot.at.distance(guest.lives[&lift].spot.at) < 1.0);
    assert!(guest.find(0, "Old").is_none());
    assert_eq!(guest.lives[&g].node.vec("color"), oz_lathe::value::color("red").unwrap());
    let label = guest.find(0, "Score").unwrap();
    assert!(guest.lives[&label].shown.as_ref().is_some_and(|s| s.starts_with("SCORE 1")), "{:?}", guest.lives[&label].shown);
}

#[test]
fn a_script_says_what_it_is() {
    let f = facts("--- An enemy.\n--- It bites.\n\nexport(\"speed\", 5, \"How fast\", 0, 20)\nlocal c = export(\"tint\", color(\"red\"), \"Its color, more or less\")\nexport(\"drops\", \"coin\", \"What it leaves\", \"scene\")\nsignal(\"bitten\", \"It bit someone\", \"who: Player\")\n\n--- Takes some health.\nfunction hurt(amount: number, by)\nend\n");
    assert_eq!(f.about, "An enemy.\nIt bites.");
    assert_eq!(f.exports.iter().map(|e| (e.name.as_str(), e.usual.clone())).collect::<Vec<_>>(), vec![("speed", Value::Number(5.0)), ("tint", oz_lathe::value::color("red").unwrap().into()), ("drops", "coin".into())]);
    assert_eq!(f.signals[0].0, "bitten");
    assert_eq!((f.functions[0].0.as_str(), f.functions[0].2.as_str(), f.functions[0].3), ("hurt", "Takes some health.", 10));
    let f = facts("local function aim(at)\nend\nfunction tick()\nend\n");
    assert_eq!((f.functions.len(), f.helpers[0].0.as_str(), f.helpers[0].3), (1, "aim", 1));
}

#[test]
fn balls_on_a_grid_come_to_rest() {
    // (The physics library lost count of a ball's contacts on such ground, and stopped over it.)
    let mut e = with(|_, main| {
        let cells: Vec<Cell> = (-8..8).flat_map(|x| (-8..8).map(move |z| Cell { at: [x, 0, z], tile: 0, turn: 0 })).collect();
        main.add(1, Node::new(Kind::Grid, "Ground").with("cells", cells));
        for i in 0..40 {
            main.add(1, Node::new(Kind::Body, format!("Ball {i}")).with("shape", "ball").with("size", [0.4; 3]).put((i % 7) as f32 * 0.5 - 1.5, 2.0 + i as f32 * 0.3, (i % 5) as f32 * 0.5 - 1.0));
        }
    });
    run(&mut e, 600);
    for i in 0..40 {
        assert!(at(&e, &format!("Ball {i}")).y > 1.1, "ball {i} lies on top");
    }
}

#[test]
fn a_scene_that_is_put_in_is_what_stands_on_its_top() {
    let mut e = with(|p, main| {
        p.scripts.insert("door".into(), "local high = export(\"high\", 1, \"How far.\")\nfunction open() self.at += vec(0, high, 0) end".into());
        p.scenes.insert("door".into(), Scene::new(Node::new(Kind::Solid, "Slab").runs("door").of("doors")));
        p.scripts.insert("go".into(), "function start()\n    world.find(\"Front door\"):open()\n    name = world.find(\"Front door\").kind\n    tall = world.find(\"Front door\").at.y\nend".into());
        main.add(1, Node::new(Kind::Scene, "Front door").with("scene", "door").var("high", 4.0).put(20.0, 0.0, 0.0));
        main.add(1, Node::new(Kind::Group, "Go").runs("go"));
    });
    run(&mut e, 2);
    assert_eq!(e.said(), vec![]);
    assert_eq!(at(&e, "Front door"), Vec3::new(20.0, 4.0, 0.0));
    assert_eq!(var(&e, "Go", "name"), "Solid");
    assert_eq!(var(&e, "Go", "tall"), "4", "a vector's number can be asked for in one go");
}

#[test]
fn a_question_waits_for_its_answer_and_a_table_is_kept() {
    let mut e = with(|p, main| {
        p.scripts.insert("talk".into(), "answer = \"\"\nfunction start()\n    local i, words = ask(\"MARN\", \"WILL YOU HELP?\", { \"YES\", \"NO\" })\n    answer = i .. words\n    save.set(\"bag\", { gold = 12, things = { \"key\", \"rope\" } })\n    local b = save.get(\"bag\")\n    answer ..= b.gold .. b.things[2]\nend".into());
        main.add(1, Node::new(Kind::Group, "Talk").runs("talk"));
    });
    run(&mut e, 30);
    let id = e.stage().lives.iter().find(|(_, l)| l.node.kind == Kind::Choices).map(|(id, _)| *id).expect("it is asked");
    e.choose(id, 1, 0);
    run(&mut e, 3);
    assert_eq!(e.said(), vec![]);
    assert_eq!(var(&e, "Talk", "answer"), "2NO12rope");
    assert!(!e.stage().lives.contains_key(&id), "the question is gone");
}

#[test]
fn a_bot_begins_beside_the_others() {
    let mut e = with(|p, main| {
        p.scripts.insert("bot".into(), "function start() game.bot(\"B\") end".into());
        main.add(1, Node::new(Kind::Group, "Go").runs("bot"));
    });
    run(&mut e, 10);
    let s = e.stage();
    let places: Vec<Vec3> = s.people.iter().map(|p| s.lives[&p.node].spot.at).collect();
    assert_eq!(places.len(), 2);
    assert!(places[0].distance(places[1]) < 3.0, "{places:?}");
}

#[test]
fn a_walker_finds_the_stairs_to_a_deck() {
    let mut e = with(|p, main| {
        p.scripts.insert("climb".into(), "function start() self:go(vec(20, 1.2, 0)) end".into());
        main.add(1, Node::new(Kind::Solid, "Ground").with("size", [40.0, 1.0, 40.0]).put(20.0, -0.5, 0.0));
        main.add(1, Node::new(Kind::Solid, "Deck").with("size", [6.0, 1.2, 6.0]).put(20.0, 0.6, 0.0));
        for i in 0..3 {
            let high = 0.9 - i as f32 * 0.3;
            main.add(1, Node::new(Kind::Solid, "Step").with("size", [3.0, high, 0.7]).put(20.0, high * 0.5, 3.35 + i as f32 * 0.7));
        }
        main.add(1, Node::new(Kind::Walker, "Climber").runs("climb").with("moves", "script").with("speed", 5.0).put(20.0, 0.1, -8.0));
    });
    run(&mut e, 600);
    let there = at(&e, "Climber");
    assert!(there.distance(Vec3::new(20.0, 1.2, 0.0)) < 1.0, "it is at {there}");
}

/// The usual game with a script of its own on its top.
fn scripted(text: &str) -> Engine {
    with(|p, m| {
        p.scripts.insert("own".into(), text.into());
        m.add(1, Node { script: "own".into(), ..Node::new(Kind::Group, "Own") });
    })
}

#[test]
fn an_end_is_told_once_however_much_there_is_to_see() {
    let mut e = scripted("function tick()\n    for i = 1, 600 do fx.burst(self.at) end\n    game.win(\"DONE\")\n    game.lose(\"NOT DONE\")\nend\n");
    run(&mut e, 3);
    assert_eq!(e.stage().ended.as_ref().map(|e| (e.won, e.words.clone())), Some((true, "DONE".into())));
    let ends: Vec<_> = e.stage().cues.iter().filter(|c| matches!(c.what, Show::End(..))).map(|c| c.what.clone()).collect();
    assert_eq!(ends, vec![Show::End(true, "DONE".into())]);
}

#[test]
fn what_no_file_can_hold_is_not_kept_and_takes_nothing_with_it() {
    let mut e = scripted("function start()\n    wait()\n    save.set(\"gold\", 7)\n    save.set(\"bad\", 0 / 0)\nend\nfunction tick()\n    save.best(\"worst\", 1 / 0)\nend\n");
    run(&mut e, 3);
    let said = e.said();
    assert_eq!(said.iter().filter(|s| s.wrong).count(), 2, "{said:?}");
    let kept = e.to_save().unwrap();
    assert_eq!(kept.keys().collect::<Vec<_>>(), ["gold"]);
}

#[test]
fn what_cannot_be_is_said_and_not_done() {
    for (words, line) in [("no place", "world.spawn(\"other\", vec(0 / 0, 0, 0))"), ("gone", "local n = world.spawn(\"other\", vec(0, 0, 0))\n    n:remove()\n    wait(0.1)\n    world.spawn(\"other\", vec(0, 0, 0), n)")] {
        let mut e = with(|p, m| {
            p.scenes.insert("other".into(), Scene::new(Node::new(Kind::Group, "Other")));
            p.scripts.insert("own".into(), format!("function start()\n    wait()\n    {line}\nend\n"));
            m.add(1, Node { script: "own".into(), ..Node::new(Kind::Group, "Own") });
        });
        run(&mut e, 30);
        let said = e.said();
        assert!(said.iter().any(|s| s.wrong && s.text.contains(words)), "{words}: {said:?}");
    }
    let mut e = with(|_, _| {});
    e.hands(0, Hands { step: Vec2::new(f32::NAN, 1e9), yaw: f32::INFINITY, pitch: 99.0, ..Hands::default() });
    run(&mut e, 60);
    let hero = at(&e, "Hero");
    assert!(hero.is_finite() && hero.length() < 20.0, "{hero}");
}

#[test]
fn noise_is_from_0_to_1() {
    let e = scripted("low, high = 1, 0\nfunction start()\n    for i = 1, 2000 do\n        local n = noise(i * 0.37, i * 0.11)\n        low, high = math.min(low, n), math.max(high, n)\n    end\nend\n");
    let (low, high): (f32, f32) = (var(&e, "Own", "low").parse().unwrap(), var(&e, "Own", "high").parse().unwrap());
    assert!((0.0..0.35).contains(&low) && (0.65..=1.0).contains(&high), "{low} {high}");
}

#[test]
fn a_song_a_script_chose_stays_while_the_sun_goes_down() {
    let mut e = scripted("function start()\n    wait()\n    sound.song(\"\")\nend\nfunction tick()\n    world.find(\"Sky\").sun_height -= 0.1\nend\n");
    run(&mut e, 5);
    assert_eq!(e.said(), vec![]);
    let songs: Vec<_> = e.stage().cues.iter().filter(|c| matches!(c.what, Show::Song(_))).map(|c| c.what.clone()).collect();
    assert_eq!(songs.len(), 2, "one as it opens, one by the script: {songs:?}");
}

#[test]
fn joints_go_with_their_node_and_hold_again_after_a_change() {
    let mut e = with(|_, m| {
        let mut chain = Node::new(Kind::Joint, "Chain").put(0.0, 6.0, 0.0);
        for (what, of) in [("how", "rope"), ("a", "Weight")] {
            chain.set(what, of);
        }
        chain.set("length", 2.0);
        m.add(1, chain);
        m.add(1, Node::new(Kind::Body, "Weight").put(0.0, 4.5, 0.0));
    });
    run(&mut e, 120);
    assert!(at(&e, "Weight").y > 2.3, "it hangs: {}", at(&e, "Weight"));
    let id = |e: &Engine, n: &str| e.stage().find(0, n).unwrap();
    let weight = id(&e, "Weight");
    e.stage_mut().set(weight, "size", Value::Vec(Vec3::splat(0.7)));
    run(&mut e, 120);
    assert!(at(&e, "Weight").y > 2.3, "it still hangs when it was made anew: {}", at(&e, "Weight"));
    let chain = id(&e, "Chain");
    e.stage_mut().remove(chain);
    run(&mut e, 180);
    assert!(at(&e, "Weight").y < 1.2, "it falls without its rope: {}", at(&e, "Weight"));
}

#[test]
fn what_a_player_drops_off_the_world_is_gone_and_the_player_stays() {
    let mut e = with(|p, _| {
        let mut hero = p.scenes["hero"].clone();
        let top = hero.top().unwrap().id;
        hero.add(top, Node::new(Kind::Body, "Hat").put(0.0, 3.0, 0.0));
        p.scenes.insert("hero".into(), hero);
    });
    run(&mut e, 5);
    e.stage_mut().person_mut(0).unwrap().hands.step = Vec2::ZERO;
    let (hero, hat) = { let s = e.stage(); (s.person(0).unwrap().node, s.find(0, "Hat").unwrap()) };
    e.stage_mut().put(hero, Some(Vec3::new(5.0, 0.0, 5.0)), None);
    e.stage_mut().put(hat, Some(Vec3::new(0.0, -90.0, 0.0)), None);
    run(&mut e, 10);
    let s = e.stage();
    assert!(!s.lives.contains_key(&hat), "it is gone");
    assert!(s.lives[&hero].spot.at.distance(Vec3::new(5.0, 0.0, 5.0)) < 0.5, "the player is not brought back for it: {}", s.lives[&hero].spot.at);
}

#[test]
fn a_guest_keeps_its_own_hands_and_hears_who_drives_and_how_time_goes() {
    let mut e = with(|_, m| {
        m.add(1, Node::new(Kind::Walker, "Car").put(6.0, 0.1, 0.0));
    });
    e.join(Person::new(1, "BOB", Vec3::X));
    let car = e.stage().find(0, "Car").unwrap();
    {
        let mut s = e.stage_mut();
        s.lives.get_mut(&car).unwrap().owner = Some(1);
        s.person_mut(1).unwrap().node = car;
        s.pace = 0.5;
    }
    let mut guest = Stage::new(e.stage().project.clone(), 1);
    guest.me = 1;
    let mut mirror = Mirror::default();
    mirror.hear(&mut guest, 1, 0.0, net::report(&e.stage(), 1, vec![]));
    mirror.show(&mut guest, 1, 1.0);
    let mut mine = Hands::default();
    mine.taps[0] = 3;
    guest.person_mut(1).unwrap().hands = mine;
    guest.person_mut(1).unwrap().before = mine;
    mirror.hear(&mut guest, 1, 2.0, net::report(&e.stage(), 1, vec![]));
    mirror.show(&mut guest, 1, 3.0);
    let me = guest.person(1).unwrap();
    assert_eq!((me.hands.taps[0], me.before.taps[0]), (3, 3), "or it would jump again by itself");
    assert_eq!((guest.lives[&car].owner, guest.pace), (Some(1), 0.5));
}

#[test]
fn many_cells_laid_at_once_all_reach_the_guests() {
    let e = with(|_, m| {
        m.add(1, Node::new(Kind::Grid, "Floor"));
    });
    let grid = e.stage().find(0, "Floor").unwrap();
    let mut s = e.stage_mut();
    s.cues.clear();
    for i in 0..2_000 {
        s.lay(grid, glam::IVec3::new(i % 50, 0, i / 50), Some((0, 0)));
    }
    let many: usize = s.cues.iter().map(|c| if let Show::Lay(_, cells) = &c.what { cells.len() } else { 0 }).sum();
    assert_eq!(many, 2_000);
}

#[test]
fn scripts_play_hold_and_hear_the_limbs_of_a_model() {
    let mut e = with(|p, m| {
        let mut hero = (oz_lathe::kit::STARTERS.iter().find(|s| s.0 == "hero").unwrap().1)();
        hero.clips = ["idle", "walk", "attack"].map(|n| oz_lathe::moves::make(&hero, n)).to_vec();
        p.models.insert("hero".into(), hero);
        // (Asked of what the model is in, too.)
        let box_ = m.add(1, Node::new(Kind::Group, "Box").runs("box"));
        m.add(box_, Node::new(Kind::Model, "In it").with("model", "hero").with("clip", "walk"));
        p.scripts.insert("box".into(), "function start() self:play(\"attack\") end".into());
        m.add(1, Node::new(Kind::Model, "Doll").put(4.0, 0.0, 0.0).with("model", "hero").with("clip", "walk").runs("doll"));
        p.scripts.insert("doll".into(), r#"
steps, hits, done, far = 0, 0, "", 9
function start()
    self:on("cue", function(name, clip) if name == "step" then steps += 1 elseif name == "hit" then hits += 1 end end)
    self:play("attack", "arm_right")
    local to = self:limb_at("hand_left") + vec(0.1, 0.3, -0.2)
    self:reach("hand_left", to)
    self:aim("head", vec(0, 5, 0))
    self:bend("arm_right", vec(0, 0, 10))
    wait(1)
    far = (self:limb_at("hand_left") - to):length()
    self:reach("hand_left")
end
function clip_done(clip) done = clip end
"#.into());
    });
    run(&mut e, 150);
    assert_eq!(e.said(), vec![]);
    assert_eq!((var(&e, "Doll", "hits"), var(&e, "Doll", "done")), ("1".into(), "attack".into()));
    assert!(var(&e, "Doll", "far").parse::<f32>().unwrap() < 0.05, "{}", var(&e, "Doll", "far"));
    let steps: i32 = var(&e, "Doll", "steps").parse().unwrap();
    assert!((5..=6).contains(&steps), "two in each round of 0.9 seconds: {steps}");
    let s = e.stage();
    let pose = s.lives[&s.find(0, "Doll").unwrap()].node.text("pose");
    assert!(!pose.contains("reach") && pose.contains("head look") && pose.contains("arm_right turn"), "{pose}");
}

#[test]
fn a_wrong_limb_or_movement_is_named_with_what_there_is() {
    let mut e = with(|p, m| {
        p.models.insert("hero".into(), (oz_lathe::kit::STARTERS.iter().find(|s| s.0 == "hero").unwrap().1)());
        m.add(1, Node::new(Kind::Model, "Doll").with("model", "hero").runs("doll"));
        p.scripts.insert("doll".into(), "function start() after(0.02, function() self:play(\"wave\") end) wait() self:reach(\"hand\", vec(0, 1, 0)) end".into());
    });
    run(&mut e, 5);
    let said: Vec<String> = e.said().into_iter().map(|s| s.text).collect();
    assert!(said.iter().any(|s| s.contains("no limb \"hand\"") && s.contains("hand_right")), "{said:?}");
    assert!(said.iter().any(|s| s.contains("no movement \"wave\"") && s.contains("walk")), "{said:?}");
}

#[test]
fn near_finds_what_does_not_move_if_its_group_is_named() {
    let mut e = with(|p, m| {
        for i in 0..40 {
            m.add(1, Node::new(Kind::Group, format!("Lever {i}")).of("levers").put(i as f32 * 2.0, 0.0, 0.0));
        }
        m.add(1, Node::new(Kind::Group, "Eye").runs("eye"));
        p.scripts.insert("eye".into(), "function start() all = #world.near(vec(), 5, \"levers\") none = #world.near(vec(), 1, \"doors\") end".into());
    });
    run(&mut e, 3);
    assert_eq!((var(&e, "Eye", "all"), var(&e, "Eye", "none")), ("3".into(), "0".into()));
}

#[test]
fn a_scene_that_is_only_looked_at_follows_changes_in_place() {
    let mut p = Project::fresh("T");
    let mut main = p.scenes["main"].clone();
    let holder = main.add(1, Node { place: oz_lathe::scene::Place { at: Vec3::new(1.0, 0.0, 0.0), ..Default::default() }, ..Node::new(Kind::Group, "Holder") });
    let block = main.add(holder, Node { place: oz_lathe::scene::Place { at: Vec3::new(0.0, 2.0, 0.0), ..Default::default() }, ..Node::new(Kind::Solid, "Block") });
    p.scenes.insert("main".into(), main.clone());
    let mut s = Stage::new(Arc::new(p.clone()), 1);
    s.open("main");
    let change = |p: &mut Project, node: Node| {
        let e = Edit::Node { scene: "main".into(), node: Box::new(node), before: None };
        p.change(&e);
        e
    };
    // The one others stand in is moved, and one of them gets another color and is hidden.
    let a = change(&mut p, Node { place: oz_lathe::scene::Place { at: Vec3::new(5.0, 1.0, 0.0), ..Default::default() }, ..main.node(holder).unwrap().clone() });
    let b = change(&mut p, Node { hidden: true, ..main.node(block).unwrap().clone().with("color", Vec3::X) });
    s.lend();
    assert!(s.follow(Arc::new(p.clone()), &[a, b]));
    let mut fresh = Stage::new(Arc::new(p.clone()), 1);
    fresh.open("main");
    for name in ["Holder", "Block"] {
        let of = |s: &Stage| s.lives[&s.find(0, name).unwrap()].clone();
        let (now, new) = (of(&s), of(&fresh));
        assert!(now.spot.at.distance(new.spot.at) < 1e-4, "{name}: {} and {}", now.spot.at, new.spot.at);
        assert_eq!((now.node.hidden, now.node.get("color")), (new.node.hidden, new.node.get("color")), "{name}");
    }
    // What is new, gone or stands elsewhere needs a new stage.
    let mut moved = main.node(block).unwrap().clone();
    moved.parent = 1;
    let e = change(&mut p, moved);
    assert!(!s.follow(Arc::new(p.clone()), &[e]));
    assert!(!s.follow(Arc::new(p), &[Edit::Cut { scene: "main".into(), id: block }]));
}

#[test]
fn a_land_is_kept_for_the_next_time_but_never_mixed_up_with_another() {
    let high = |tall: f32| {
        let mut p = Project::fresh("T");
        let mut main = Scene::new(Node::new(Kind::Group, "All"));
        main.add(1, Node::new(Kind::Land, "Land").with("high", tall).with("flat", 0.0));
        p.scenes.insert("main".into(), main);
        let mut s = Stage::new(Arc::new(p), 1);
        s.open("main");
        s.solidify();
        [3.0, 17.0, 31.0].map(|x| s.ray(Vec3::new(x, 90.0, x), Vec3::NEG_Y, 200.0, &[], None).expect("there is ground").1)
    };
    let (low, tall) = (high(2.0), high(20.0));
    assert_ne!(low, tall);
    assert_eq!((high(2.0), high(20.0)), (low, tall));
}

#[test]
fn a_scene_that_does_not_run_can_be_felt() {
    use oz_lathe::stage::Stage;
    let p = std::sync::Arc::new(Project::fresh("T"));
    let mut s = Stage::new(p, 1);
    s.open("main");
    s.solidify();
    let (_, far, up) = s.ray(Vec3::new(3.0, 9.0, 3.0), Vec3::NEG_Y, 50.0, &[], None).expect("there is ground");
    assert!(far > 5.0 && up.y > 0.9, "{far} {up}");
    assert_eq!(s.time, 0.0, "and nothing went on by it");
}

#[test]
fn a_menu_stops_the_game_tells_its_script_and_goes_on() {
    let mut e = with(|p, main| {
        p.scripts.insert("menu".into(), "got = \"\"\nfunction start()\n    for _, n in { \"Play\", \"Loud\", \"Sound\", \"Name\", \"Pages\", \"Bag\" } do\n        local w = self:find(n)\n        for _, s in { \"press\", \"change\", \"choose\" } do pcall(function() w:on(s, function(v) got ..= n .. \":\" .. (if type(v) == \"table\" or type(v) == \"userdata\" then \"-\" else tostring(v)) .. \" \" end) end) end\n    end\nend".into());
        p.scenes.insert("next".into(), Scene::new(Node::new(Kind::Group, "There")));
        let menu = main.add(1, Node::new(Kind::Menu, "Menu").runs("menu"));
        main.add(menu, Node::new(Kind::Slider, "Loud").with("high", 10.0));
        main.add(menu, Node::new(Kind::Switch, "Sound"));
        main.add(menu, Node::new(Kind::Field, "Name").with("most", 4.0));
        main.add(menu, Node::new(Kind::Tabs, "Pages"));
        main.add(menu, Node::new(Kind::Slots, "Bag").with("items", "coin*3 | key"));
        main.add(menu, Node::new(Kind::Button, "Play").with("does", "shut"));
        main.add(menu, Node::new(Kind::Button, "On").with("does", "go").with("scene", "next"));
        main.add(1, Node::new(Kind::Button, "Loose"));
    });
    let find = |e: &Engine, n: &str| e.stage().find(0, n).unwrap();
    run(&mut e, 3);
    assert!(e.stage().waiting, "everybody waits");
    for (name, value) in [("Loud", Value::from(99.0)), ("Sound", false.into()), ("Name", "ABCDEFG".into()), ("Pages", 2.0.into()), ("Bag", 1.0.into()), ("Bag", 77.0.into()), ("Loose", true.into()), ("Play", true.into())] {
        let id = find(&e, name);
        e.handle(id, value, 0);
    }
    run(&mut e, 2);
    assert_eq!(e.said(), vec![]);
    assert_eq!(var(&e, "Menu", "got").trim(), "Loud:10 Sound:false Name:ABCD Pages:2 Bag:1 Play:-");
    assert!(!e.stage().waiting, "the button has shut it");
    // What is shut cannot be pressed.
    let on = find(&e, "On");
    e.handle(on, true.into(), 0);
    run(&mut e, 2);
    assert_eq!(e.stage().scene, "main");
    let menu = find(&e, "Menu");
    e.stage_mut().set(menu, "open", true.into());
    e.handle(on, true.into(), 0);
    run(&mut e, 2);
    assert_eq!(e.stage().scene, "next");
}

/// A grid that is lit, with a sea in it, and a script on its side.
fn world_of_cells(text: &str) -> Engine {
    with(|p, m| {
        let water = p.tiles.entry("sea".into()).or_default().tiles.iter_mut().find(|t| t.name == "water").unwrap();
        *water = water.clone().wet();
        p.scripts.insert("own".into(), text.into());
        m.add(1, Node::new(Kind::Grid, "World").put(100.0, 0.0, 100.0).with("cell", 1.0).with("tiles", "sea").with("lit", true));
        m.add(1, Node { script: "own".into(), ..Node::new(Kind::Group, "Own") });
    })
}

#[test]
fn a_script_raises_a_world_asks_it_and_keeps_it() {
    let mut e = world_of_cells(
        r#"
        local w = world.find("World")
        out = ""
        local function say(...) for _, v in { ... } do out ..= tostring(v) .. " " end out ..= "| " end
        function start()
            say(w:fill(vec(0, 0, 0), vec(19, 9, 19), "stone"), w:top(3, 3))
            say(w:vein(vec(0, 0, 0), vec(19, 9, 19), "brick", { over = "stone", above = 0.6, large = 4 }) > 0, #w:all("brick") > 0)
            -- A room deep down, with a light in it.
            w:fill(vec(5, 3, 5), vec(9, 5, 9))
            w:put(vec(7, 3, 7), "light")
            wait(0.3)
            local lamps, sky = w:light(vec(5, 5, 5))
            say(lamps > 0, sky)
            w:mark()
            w:take(vec(7, 9, 7))
            w:put(vec(1, 10, 1), "wood", 3)
            w:put(vec(18, 10, 18), "wood")
            local hit = w:ray(w.at + vec(1.5, 14, 1.5), vec(0, -1, 0), 9)
            say(hit.tile, hit.cell, hit.before, hit.far)
            say(#w:all("wood"), w:all("wood", vec(19, 10, 19), 40)[1], #w:all("wood", vec(0, 10, 0), 5))
            local kept = w:pack()
            w:fill(vec(0, 0, 0), vec(19, 10, 19))
            say(w:tile(vec(3, 3, 3)) == nil)
            w:fill(vec(0, 0, 0), vec(19, 9, 19), "stone")
            say(w:unpack(kept), w:tile(vec(1, 10, 1)), w:turns(vec(1, 10, 1)), w:tile(vec(7, 9, 7)) == nil, w:unpack("what is this"))
        end
        "#,
    );
    run(&mut e, 60);
    assert_eq!(e.said(), vec![]);
    assert_eq!(var(&e, "Own", "out").trim(), "4000 9 | true true | true 0 | wood 1, 10, 1 1, 11, 1 3 | 2 18, 10, 18 1 | true | true wood 3 true false |");
}

#[test]
fn walkers_swim_where_it_is_wet() {
    let mut e = world_of_cells(
        r#"
        local w = world.find("World")
        function start()
            w:fill(vec(0, 0, 0), vec(9, 0, 9), "stone")
            w:fill(vec(0, 1, 0), vec(9, 6, 9), "water")
            wait(0.2)
            local hero = players()[1].node
            hero.at = w.at + vec(5, 1.1, 5)
            wait(0.3)
            swam, low = hero.swims, hero.at.y
            players()[1]:aim(hero.at + vec(9, 0, 0))
        end
        "#,
    );
    run(&mut e, 20);
    // (Up is where the button for jumping goes.)
    e.hands(0, Hands { held: 1, ..Hands::default() });
    run(&mut e, 180);
    assert_eq!(e.said(), vec![]);
    assert_eq!(var(&e, "Own", "swam"), "true");
    assert!(at(&e, "Hero").y > 4.0, "one comes up again: {}", at(&e, "Hero"));
    let s = e.stage();
    let led = s.person(0).unwrap().led;
    assert!(led.0 == 1 && (led.1 + std::f32::consts::FRAC_PI_2).abs() < 1e-3, "a script turns their eyes: {led:?}");
}

#[test]
fn a_guest_hears_of_a_whole_world() {
    let mut e = world_of_cells("function start() world.find('World'):fill(vec(0, 0, 0), vec(39, 19, 39), 'stone') end");
    e.join(Person::new(1, "BOB", Vec3::X));
    let grid = e.stage().find(0, "World").unwrap();
    let mut guest = Stage::new(e.stage().project.clone(), 1);
    guest.me = 1;
    let mut mirror = Mirror::default();
    mirror.hear(&mut guest, 1, 0.0, net::report(&e.stage(), 1, vec![]));
    mirror.show(&mut guest, 1, 1.0);
    run(&mut e, 5);
    for c in std::mem::take(&mut e.stage_mut().cues) {
        match c.what {
            Show::Pieces(id, pieces) => guest.replace(id, pieces),
            Show::Lay(..) => panic!("so much is not told cell by cell"),
            _ => {}
        }
    }
    assert_eq!(guest.lives[&grid].laid.as_ref().map(|l| l.len()), Some(32_000));
}

#[test]
fn quick_slots_are_chosen_while_one_plays() {
    let mut e = with(|p, m| {
        p.scripts.insert("bar".into(), "got = '' function start() self.at = 2 got = 'at ' .. self.at end function choose(i, item) got ..= ' choose ' .. i .. ' ' .. tostring(item) end function look(i, item) got ..= ' look ' .. i .. ' ' .. tostring(item) end".into());
        m.add(1, Node { script: "bar".into(), ..Node::new(Kind::Slots, "Bar").with("items", "coin*3 | key | gem").with("many", 3.0).with("quick", true) });
    });
    let bar = e.stage().find(0, "Bar").unwrap();
    run(&mut e, 2);
    e.handle(bar, 3.0.into(), 0);
    run(&mut e, 2);
    e.handle(bar, (-1.0).into(), 0);
    run(&mut e, 2);
    assert_eq!(e.said(), vec![]);
    assert_eq!(var(&e, "Bar", "got").trim(), "at 2 choose 3 gem look 1 coin");
}

#[test]
fn the_ground_gives_way_where_it_is_dug_and_holds_where_it_is_laid() {
    let mut e = world_of_cells(
        r#"
        local w = world.find("World")
        local function height() return math.round((players()[1].node.at.y - w.at.y) * 10) / 10 end
        function start()
            w:fill(vec(0, 0, 0), vec(20, 3, 20), "stone")
            wait(0.2)
            local hero = players()[1].node
            hero.at = w.at + vec(8.4, 4.2, 8.4):floor() + vec(0.5, 0.1, 0.5)
            wait(0.4)
            out = height() .. " "
            for x = 7, 9 do for z = 7, 9 do w:take(vec(x, 3, z)) end end
            wait(0.6)
            out ..= height() .. " "
            hero.at += vec(0, 3, 0)
            for x = 7, 9 do for z = 7, 9 do w:put(vec(x, 3, z), "wood") end end
            wait(0.8)
            out ..= height()
        end
        "#,
    );
    run(&mut e, 150);
    assert_eq!(e.said(), vec![]);
    assert_eq!(var(&e, "Own", "out").trim(), "4 3 4");
}

#[test]
fn long_work_takes_as_many_steps_as_it_needs() {
    let mut e = scripted("function start() local n = 0 for i = 1, 60 do for k = 1, 400000 do n += k end breathe() end steps = world.time() * 60 done = true end");
    let began = std::time::Instant::now();
    while var(&e, "Own", "done") != "true" && began.elapsed().as_secs() < 30 {
        e.step();
    }
    assert_eq!(e.said(), vec![], "it is not stopped for being long");
    assert_eq!(var(&e, "Own", "done"), "true");
    assert!(var(&e, "Own", "steps").parse::<f32>().unwrap() > 5.0, "and not all of it is in one step");
}

#[test]
fn a_script_knows_what_the_mouse_points_at() {
    let mut e = scripted("function tick() local at = players()[1]:over(1) seen = at and `{at.x} {at.y} {at.z}` or 'nothing' end");
    let mut aim = |mouse| {
        e.hands(0, Hands { mouse, ..Hands::default() });
        run(&mut e, 2);
        assert_eq!(e.said(), vec![]);
        var(&e, "Own", "seen").trim_matches('"').to_string()
    };
    assert_eq!(aim(None), "nothing", "a controller points at nothing");
    let eye = Vec3::new(2.0, 11.0, 5.0);
    assert_eq!(aim(Some((eye, Vec3::NEG_Y))), "2 1 5");
    assert_eq!(aim(Some((eye, Vec3::Y))), "nothing", "up in the sky is no ground");
    // Whatever comes over the wire is made harmless.
    assert_eq!(aim(Some((Vec3::splat(f32::NAN), Vec3::ZERO))), "nothing");
}

/// Does all that can be done to the node Own.
const TRY: &str = r#"
after(0.5, function()
    local own, who = world.find("Own"), players()[1]
    if own and own.press then own:press(who) end
    for _, name in { "enter", "touch", "hurt" } do
        local f = own and own.alive and own[name]
        if f then f(own, if name == "hurt" then 60 else who.node) end
        wait(0.1)
    end
end)
"#;

#[test]
fn every_example_of_the_guide_runs() {
    use oz_lathe::guide;
    for c in guide::CHAPTERS.iter().filter(|c| !c.code.is_empty()) {
        let mut e = with(|p, m| {
            p.scripts.insert("own".into(), c.code.into());
            p.scripts.insert("try".into(), TRY.into());
            for what in ["enemy", "tower"] {
                p.scenes.insert(what.into(), Scene::new(Node::new(Kind::Walker, what).with("moves", "script")));
            }
            // (The buttons it says it needs.)
            for name in ["fire", "build", "dig"].into_iter().filter(|n| c.code.contains(&format!("\"{n}\""))) {
                if !p.about.actions.iter().any(|a| a.id == name) {
                    p.about.actions.push(oz_lathe::project::Action { id: name.into(), ..p.about.actions[0].clone() });
                }
            }
            m.add(1, Node { script: "own".into(), ..Node::new(c.on, "Own") });
            m.add(1, Node { script: "try".into(), ..Node::new(Kind::Group, "Try") });
        });
        run(&mut e, 60);
        // Every button at once, now and then.
        for i in 0..240 {
            let (held, mouse) = (if i % 20 < 10 { !0 } else { 0 }, Some((Vec3::new(2.0, 9.0, 2.0), Vec3::NEG_Y)));
            e.stage_mut().people[0].hands = Hands { held, mouse, ..Hands::default() };
            e.step();
        }
        assert_eq!(e.said(), vec![], "{}", c.title);
    }
}

#[test]
fn a_property_can_be_read_though_a_function_has_its_name() {
    let mut e = with(|p, m| {
        p.scripts.insert("own".into(), "goes = tostring(self.on)\nself.on = not self.on\nnow = tostring(self.on)\nself:on(\"arrive\", function() end)\nfar = self:far(vec(3, 0, 4))\nwrong = select(2, pcall(function() self:nothing() end))".into());
        m.add(1, Node { script: "own".into(), ..Node::new(Kind::Mover, "Lift") });
    });
    run(&mut e, 3);
    assert_eq!((var(&e, "Lift", "goes"), var(&e, "Lift", "now"), var(&e, "Lift", "far")), ("true".into(), "false".into(), "5".into()));
    assert!(var(&e, "Lift", "wrong").contains("no function 'nothing'"), "{}", var(&e, "Lift", "wrong"));
}

#[test]
fn who_makes_a_game_sees_who_will_play() {
    let mut p = Project::fresh("TRY");
    // (One that would bring in the scene it stands in is left alone.)
    let main = p.scenes.get_mut("main").unwrap();
    main.add(1, Node::new(Kind::Start, "Round").with("scene", "main"));
    let mut s = Stage::new(Arc::new(p), 1);
    s.open("main");
    let before = s.lives.len();
    s.show_players();
    let kinds: Vec<Kind> = s.lives.values().skip(before).map(|l| l.node.kind).collect();
    assert_eq!(kinds, [Kind::Walker, Kind::Robot], "the player, without their camera");
    let start = s.lives.values().find(|l| l.node.kind == Kind::Start).unwrap().spot.at;
    assert_eq!(s.lives.values().find(|l| l.node.kind == Kind::Walker).unwrap().spot.at, start);
}
