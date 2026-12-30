//! Stops games in the middle of a line, looks around in them and goes on.

use glam::Vec3;
use oz_lathe::{
    debug::{From, Go, Stop, Stops, Why, stop_line},
    edit::Edit,
    doc::Shelf,
    project::Project,
    script::Engine,
    stage::Person,
};
use std::{collections::BTreeMap, sync::Arc};

/// A game whose ground runs this script, with stops on these lines.
fn game(text: &str, stops: &[Stop]) -> Engine {
    let mut p = Project::fresh("TRY");
    p.scripts.insert("t".into(), text.into());
    let main = p.scenes.get_mut("main").unwrap();
    main.nodes[0].script = "t".into();
    let stops = Stops::from([("t".to_string(), stops.to_vec())]);
    let mut e = Engine::watched(Arc::new(p), 1, BTreeMap::new(), &stops);
    e.stage_mut().join(Person::new(0, "ANN", Vec3::ONE));
    e.open("main");
    e
}
fn line(e: &Engine) -> u32 {
    e.halted().unwrap_or_else(|| panic!("it runs; it said {:?}", e.said())).frames[0].line
}
fn is(e: &Engine, name: &str) -> String {
    e.seen(0).into_iter().find(|s| s.name == name).map_or("not there".into(), |s| s.text)
}

const COUNT: &str = "hp = 10
local around = 3
function hurt(by)
    local left = hp - by
    hp = left
    return left
end
function start()
    local sum = 0
    for i = 1, 3 do
        sum += i
    end
    hurt(sum)
    wait(0.1)
    sum = around
    hp = sum
end
function tick(dt)
    local t = dt
end
";

#[test]
fn it_stops_shows_everything_and_goes_on() {
    let mut e = game(COUNT, &[Stop::at(5)]);
    let h = e.halted().expect("in start, before anything is seen");
    assert_eq!(h.why, Why::Stop);
    let calls: Vec<(String, u32)> = h.frames.iter().map(|f| (f.function.clone(), f.line)).collect();
    assert_eq!(calls, [("hurt".into(), 5), ("start".into(), 13)]);
    assert_eq!((is(&e, "by"), is(&e, "left"), is(&e, "hp")), ("6".into(), "4".into(), "10".into()));
    let from = |n: &str| e.seen(1).into_iter().find(|s| s.name == n).map(|s| s.from);
    assert_eq!((from("sum"), from("around"), from("hp")), (Some(From::Here), Some(From::Around), Some(From::Node)));
    // Steps are left out while it stands still.
    let clock = e.stage().time;
    (0..5).for_each(|_| e.step());
    assert_eq!((e.stage().time, line(&e)), (clock, 5));
    // What it is can be asked and changed.
    assert_eq!(e.answer(0, "left * 2 + by").map(|s| s.text), Ok("14".into()));
    assert_eq!(e.answer(1, "sum").map(|s| s.text), Ok("6".into()));
    assert!(e.answer(0, "nobody.x").is_err() && e.answer(0, "1 +").is_err());
    assert!(e.answer(0, "wait(1)").is_err());
    e.answer(0, "left = 77").unwrap();
    assert_eq!(is(&e, "left"), "77");
    e.go(Go::On);
    assert!(e.halted().is_none());
    assert_eq!(e.answer(0, "1").map(|s| s.text), Err("the game does not stand still".into()));
    let top = e.stage().top;
    assert!(e.variables(top).contains(&("hp".into(), "77".into())));
    (0..20).for_each(|_| e.step());
    assert!(e.variables(top).contains(&("hp".into(), "3".into())), "and what waited has gone on");
    assert_eq!(e.said(), vec![]);
}

#[test]
fn it_goes_on_line_by_line() {
    let mut e = game(COUNT, &[Stop::at(9)]);
    let mut go = |how: Go| {
        e.go(how);
        line(&e)
    };
    assert_eq!([go(Go::Over), go(Go::Over)], [10, 11]);
    let mut at = 11;
    while at != 13 {
        at = go(Go::Over);
        assert!((10..=13).contains(&at));
    }
    assert_eq!([go(Go::Into), go(Go::Over), go(Go::Out)], [4, 5, 14]);
    // Over something that waits: the others go on, this one is waited for.
    e.go(Go::Over);
    let mut steps = 0;
    while e.halted().is_none() {
        e.step();
        steps += 1;
        assert!(steps < 30);
    }
    assert_eq!((line(&e), steps > 3), (15, true));
    e.go(Go::Out);
    (0..5).for_each(|_| e.step());
    assert!(e.halted().is_none(), "nobody called it, so out of it is on");
}

#[test]
fn stops_can_ask_first_tell_and_be_moved() {
    let when = Stop { when: "i == 2".into(), ..Stop::at(11) };
    let mut e = game(COUNT, &[when]);
    assert_eq!((line(&e), is(&e, "i"), is(&e, "sum")), (11, "2".into(), "1".into()));
    e.go(Go::On);
    assert!(e.halted().is_none());
    let tell = Stop { tell: "sum + i".into(), ..Stop::at(11) };
    let e = game(COUNT, std::slice::from_ref(&tell));
    assert!(e.halted().is_none());
    let said: Vec<String> = e.said().into_iter().map(|s| s.text).collect();
    assert_eq!(said, ["sum + i = 1", "sum + i = 3", "sum + i = 6"]);
    // While it runs: another one, for a function that has long been made.
    let mut e = game(COUNT, &[]);
    e.step();
    assert!(e.halted().is_none());
    e.set_stops(&Stops::from([("t".into(), vec![Stop::at(19)])]));
    e.step();
    assert_eq!((line(&e), is(&e, "dt")), (19, "0.02".into()));
    e.set_stops(&Stops::new());
    e.go(Go::On);
    e.step();
    assert!(e.halted().is_none());
    e.halt_next();
    e.step();
    assert_eq!((line(&e), e.halted().unwrap().why.clone()), (19, Why::Asked));
}

#[test]
fn it_stops_where_something_goes_wrong_but_not_where_that_is_caught() {
    let text = "function start()
    local ok = pcall(function() error(\"caught\") end)
    local who = nil
    print(who.name)
end
function tick(dt)
    local n = {} + 1
end
";
    let mut e = game(text, &[]);
    let h = e.halted().unwrap();
    assert!(matches!(&h.why, Why::Wrong(w) if w.contains("nil")), "{:?}", h.why);
    assert_eq!((line(&e), is(&e, "ok"), is(&e, "who")), (4, "false".into(), "nil".into()));
    e.go(Go::Over);
    let said = e.said();
    assert_eq!((said.len(), said[0].place.clone()), (1, Some(("t".into(), 4))));
    e.step();
    assert_eq!(line(&e), 7, "in what happens at every step too");
    e.stop_at_errors(false);
    e.go(Go::On);
    let mut e = game("function start() self:play(5, 5, 5) self.at = \"x\" end", &[]);
    assert!(matches!(&e.halted().unwrap().why, Why::Wrong(_)), "and in what the engine does");
    e.go(Go::On);
    assert_eq!(e.said().len(), 1);
}

#[test]
fn one_script_is_followed_into_another() {
    let mut p = Project::fresh("TRY");
    p.scripts.insert("a".into(), "function start()\n    local b = self:find(\"B\")\n    b:hello(5)\n    done = true\nend\n".into());
    p.scripts.insert("b".into(), "got = 0\nfunction hello(n)\n    got = n\n    wait()\n    got = n + 1\nend\n".into());
    let main = p.scenes.get_mut("main").unwrap();
    main.nodes[0].script = "a".into();
    let b = main.add(1, oz_lathe::scene::Node::new(oz_lathe::kinds::Kind::Group, "B"));
    main.nodes.iter_mut().find(|n| n.id == b).unwrap().script = "b".into();
    let mut e = Engine::watched(Arc::new(p), 1, BTreeMap::new(), &Stops::from([("a".into(), vec![Stop::at(3)])]));
    e.open("main");
    assert_eq!(line(&e), 3);
    let b = e.seen(0).into_iter().find(|s| s.name == "b").unwrap();
    assert_eq!((b.sort, b.deep), ("node", true));
    assert!(e.inside(&b).iter().any(|s| s.name == "got" && s.text == "0"));
    e.go(Go::Into);
    let h = e.halted().unwrap();
    let calls: Vec<(&str, u32)> = h.frames.iter().map(|f| (&*f.script, f.line)).collect();
    assert_eq!(calls, [("b", 3), ("a", 3)]);
    assert_ne!(h.frames[0].who, h.frames[1].who);
    assert_eq!(is(&e, "n"), "5");
    assert!(e.seen(1).iter().any(|s| s.name == "b"));
    e.go(Go::Over);
    assert_eq!(line(&e), 4);
}

#[test]
fn it_can_be_left_alone_or_changed_while_it_stands() {
    // Left while it stands still, deep inside.
    for stop in [2, 4, 5, 9, 11, 19] {
        let mut e = game(COUNT, &[Stop::at(stop)]);
        e.step();
        assert!(e.halted().is_some(), "{stop}");
        drop(e);
    }
    drop(game("function start() local x = nil + 1 end", &[]));
    // A loop that never ends still does.
    let e = game("function start() while true do end end", &[]);
    assert!(e.halted().is_some_and(|h| matches!(&h.why, Why::Wrong(w) if w.contains("never ends"))));
    // The script is written anew while it stands; that counts when it goes on.
    let mut e = game(COUNT, &[Stop::at(5)]);
    let mut p = (*e.stage().project).clone();
    let text = COUNT.replace("local t = dt", "ran = true");
    p.scripts.insert("t".into(), text.clone());
    e.renew(Arc::new(p), &[Edit::Thing { shelf: Shelf::Scripts, name: "t".into(), text: Some(text) }]);
    assert_eq!(line(&e), 5);
    e.go(Go::On);
    e.step();
    let top = e.stage().top;
    assert!(e.variables(top).contains(&("ran".into(), "true".into())));
}

#[test]
fn a_stop_lands_where_something_is_done() {
    assert_eq!(stop_line(COUNT, 3), Some(3));
    assert_eq!(stop_line("-- a\n\nx = 1\n", 1), Some(3));
    assert_eq!(stop_line("x = = 1", 1), None);
}

#[test]
fn a_script_taken_with_use_shows_its_own_variables() {
    let mut p = Project::fresh("TRY");
    p.scripts.insert("book".into(), "PRICE = 7\nfunction cost(many)\n    return many * PRICE\nend\n".into());
    p.scripts.insert("t".into(), "gold = 50\nlocal book = use(\"book\")\nfunction start()\n    gold -= book.cost(3)\nend\n".into());
    p.scenes.get_mut("main").unwrap().nodes[0].script = "t".into();
    let mut e = Engine::watched(Arc::new(p), 1, BTreeMap::new(), &Stops::from([("book".to_string(), vec![Stop::at(3)])]));
    e.open("main");
    let h = e.halted().unwrap();
    assert_eq!((h.frames[0].function.as_str(), h.frames[1].function.as_str()), ("cost", "start"));
    assert_eq!((is(&e, "PRICE"), is(&e, "gold")), ("7".into(), "not there".into()));
    assert!(e.seen(1).iter().any(|s| s.name == "gold" && s.text == "50"));
    // And it is changed there.
    e.answer(0, "PRICE = 10").unwrap();
    e.go(Go::On);
    assert!(e.halted().is_none());
    assert_eq!(e.variables(1).into_iter().find(|v| v.0 == "gold").map(|v| v.1), Some("20".into()));
}

#[test]
fn the_script_itself_is_called_that() {
    let e = game("hp = 3\nhp = 4\n", &[Stop::at(2)]);
    assert_eq!(e.halted().unwrap().frames[0].function, "*");
}
