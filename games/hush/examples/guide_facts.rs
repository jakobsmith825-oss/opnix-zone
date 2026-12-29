//! Writes everything the game knows as JSON, for the printed guide (`games/hush/guide`):
//! `cargo run -p hush --example guide_facts > facts.json`. It reads the same tables the game
//! plays by, so nothing can be left out of the book or be written down wrong.

use hush::data::{
    arms::{Blow, Element, Special, Weapon},
    boons::BOONS,
    charms::CHARMS,
    deeds::DEEDS,
    events::{Cost, EVENTS, Gift},
    foes::{Able, Kind, Move, Omen},
    gear::{Held, NAMED, STUFF, Slot, TRAITS, Thing, Use, What},
    help::HELP,
    leaves::BOOKS,
    lords::entrance,
    magic::{Spell, Work},
    people::{CALLINGS, PEOPLES},
    perks::Perk,
    quests::{Goal, Pay, Quest},
    regions::{self, REGIONS},
    riddles::RIDDLES,
    skills::{Branch, SKILLS},
    story,
    suits::{Burden, PLACES, SUITS, Suit, Weight},
    depths::MENACES,
    words::WORDS,
};
use hush::{client::{icons, options::Do}, sim::menu::{Icon, icon_of}};
use oz_engine::canvas::Canvas;
use oz_input::hands::{Action, ActionMap, Devices, map::Slot as Side};
use hush::sim::{hero, save::FAVOURS, wardrobe::DYES};
use serde_json::{Value, json};

/// One of the pictures in the pack, as rows of `rrggbbaa`.
fn picture(icon: Icon) -> Vec<String> {
    const SIDE: i32 = 12;
    let mut c = Canvas::default();
    c.fit(SIDE, SIDE);
    icons::draw(&mut c, 0, 0, 1, icon);
    c.data.chunks(SIDE as usize * 4).map(|row| row.iter().map(|b| format!("{b:02x}")).collect()).collect()
}

fn perks(list: &[(Perk, i32)]) -> Vec<String> {
    list.iter().map(|(perk, amount)| perk.text(*amount)).collect()
}

/// The element's name, or nothing for plain iron.
fn element(e: Element) -> Value {
    if e == Element::None { Value::Null } else { json!(e.name()) }
}

fn special(s: Special) -> &'static str {
    match s {
        Special::None => "",
        Special::Round => "hits all round",
        Special::Shove => "throws them back",
        Special::Pierce => "goes through a line",
        Special::Wound => "opens a wound",
        Special::Ground => "shakes the ground",
        Special::Wave => "sends a wave",
        Special::Hook => "drags them closer",
        Special::Fan => "three at once",
        Special::Embers => "sets the floor alight",
        Special::Ring => "rings everything near",
    }
}

fn blow(b: &Blow) -> Value {
    json!({ "path": format!("{:?}", b.path), "harm": b.harm, "does": special(b.special) })
}

fn work(w: &Work) -> String {
    let percent = |share: f32| format!("{:.0}%", share * 100.0);
    match *w {
        Work::Bolt { harm, count, blast, pierce, .. } => {
            let many = if count > 1 { format!("{count} bolts of {harm}") } else { format!("a bolt of {harm}") };
            format!("{many}{}{}", if blast > 0.0 { format!(", bursting {blast} m wide") } else { String::new() }, if pierce { ", through everything" } else { "" })
        }
        Work::Nova { harm, radius, .. } => format!("{harm} to all within {radius} m"),
        Work::Cone { harm, reach, arc } => format!("{harm} in a {reach} m cone, {arc}° to each side"),
        Work::Chain { harm, leaps } => format!("{harm}, leaping to {leaps} foes"),
        Work::Heal(share) => format!("heals {}", percent(share)),
        Work::Balm(share) => format!("heals {} over 10 s", percent(share)),
        Work::Share(share) => format!("heals you and friends near {}", percent(share)),
        Work::Ward(harm) => format!("a ward against {harm} harm"),
        Work::Drain { harm, share } => format!("draws {harm}, and {} of it is yours", percent(share)),
        Work::Field { harm, radius, secs } => format!("{harm} each half second, {radius} m wide, {secs} s"),
        Work::Blink(metres) => format!("a {metres} m step"),
        Work::Fury { might, secs } => format!("+{might}% harm for {secs} s"),
        Work::Slow { share, secs } => format!("foes at {} speed for {secs} s", percent(share)),
        Work::Friend { secs } => format!("something fights for you, {secs} s"),
        Work::Pull(metres) => format!("pulls foes in from {metres} m"),
        Work::Unseen(secs) => format!("unseen for {secs} s"),
        Work::Sight => "shows the floor's map and what is hidden near".into(),
        Work::Rush { harm, reach, .. } => format!("{harm} along {reach} m, with you in it"),
        Work::Raise(metres) => format!("gets fallen friends up within {metres} m"),
        Work::Taunt { reach, secs } => format!("all within {reach} m come for you, {secs} s"),
        Work::Pay(share) => format!("costs {} of the life you have left", percent(share)),
        Work::Chance(all) => format!("one of these: {}", all.iter().map(work).collect::<Vec<_>>().join("; ")),
    }
}

fn cost(c: Cost) -> String {
    match c {
        Cost::Nothing => "free".into(),
        Cost::Gold(n) => format!("{n} gold a floor down"),
        Cost::Life(n) => format!("{n}% life"),
        Cost::Spirit(n) => format!("{n}% spirit"),
        Cost::Oil(n) => format!("{n}% oil"),
        Cost::Tonic => "a tonic".into(),
        Cost::Forever(n) => format!("{n} life, for good"),
    }
}

fn gift(g: Gift) -> String {
    match g {
        Gift::Nothing => "nothing".into(),
        Gift::Gold(n) => format!("{n} gold a floor down"),
        Gift::Gear => "gear".into(),
        Gift::Named => "a named thing".into(),
        Gift::Charm => "a charm".into(),
        Gift::Book => "a spell".into(),
        Gift::Lesson(n) => format!("a lesson ({n})"),
        Gift::Point => "a skill point".into(),
        Gift::Heal => "all your life back".into(),
        Gift::Spirit => "all your spirit back".into(),
        Gift::Oil => "a full lamp".into(),
        Gift::Tonics(n) => format!("{n} tonic{}", if n == 1 { "" } else { "s" }),
        Gift::Map => "the map of the floor".into(),
        Gift::Fight => "a fight".into(),
    }
}

fn able(a: &Able) -> String {
    match a {
        Able::Rises => "gets up again once".into(),
        Able::Throws(m) => format!("throws ({})", format!("{m:?}").to_lowercase()),
        Able::Shy(_) => "keeps its distance".into(),
        Able::Flies => "flies".into(),
        Able::Douses => "drinks the lamp".into(),
        Able::Dives => "goes under, comes up beside you".into(),
        Able::Shelled => "shelled in front".into(),
        Able::Stone => "stone while looked at".into(),
        Able::Hides => "looks like something else".into(),
        Able::Mends => "heals the others".into(),
        Able::Calls => "wakes everything near".into(),
        Able::Bursts => "goes off when it dies".into(),
        Able::Blinks => "steps through the dark".into(),
        Able::Steals => "steals gold and runs".into(),
        Able::Copies => "swings what you swing".into(),
        Able::Roots => "holds your feet".into(),
        Able::Splits => "splits in two".into(),
        Able::Fences => "parries what it sees".into(),
        Able::Silent => "never marks its blows".into(),
        Able::Rings(kind) => format!("raises {}", kind.facts().name.to_lowercase()),
        Able::Darkens => "puts the lamp out near the end".into(),
        Able::Dodges => "dodges".into(),
        Able::Kindles => "sets the floor on fire".into(),
    }
}

/// A blow as its mark, and the seconds one has.
fn marks(m: &Move) -> Vec<Value> {
    let mark = |omen: Omen, after: f32| json!({ "mark": format!("{omen:?}"), "after": after });
    std::iter::once(mark(m.omen, m.wind)).chain(m.then.iter().map(|(omen, after)| mark(*omen, *after))).collect()
}

fn foe(kind: Kind) -> Value {
    let f = kind.facts();
    let homes: Vec<&str> = REGIONS.iter().filter(|r| r.foes.contains(&kind) || r.lord == kind).map(|r| r.name).collect();
    json!({
        "id": format!("{kind:?}"), "name": f.name, "lord": kind.is_lord(), "homes": homes,
        "wanders": regions::WANDERERS.contains(&kind),
        "hits": f.hits, "bite": f.bite, "sturdy": f.sturdy, "pace": f.pace, "tall": f.tall, "open": f.open,
        "weak": element(f.weak), "able": f.able.iter().map(able).collect::<Vec<_>>(), "beaten": f.beaten,
        "moves": f.moves.iter().filter(|part| !part.is_empty()).map(|part| part.iter().map(marks).collect::<Vec<_>>()).collect::<Vec<_>>(),
        "entrance": entrance(kind).map(|e| json!({ "title": e.title, "says": e.says, "turns": e.turns, "taunts": e.taunts })),
    })
}

fn what(w: What) -> String {
    match w {
        What::Arm(w) => w.facts().name.into(),
        What::Worn(s) => s.name().into(),
        What::Held(h) => h.name().into(),
        What::Charm(_) => "CHARM".into(),
        What::Piece(suit, slot) => format!("{}, {}", suit.facts().name, slot.name()),
    }
}

fn goal(g: &Goal) -> Value {
    let floor = |n: u16| REGIONS[regions::of(n)].name;
    match *g {
        Goal::Talk(who) => json!({ "do": "talk", "who": who.name() }),
        Goal::Meet(who, n) => json!({ "do": "meet", "who": who.name(), "floor": n, "place": floor(n) }),
        Goal::Find(n) => json!({ "do": "find", "floor": n, "place": floor(n) }),
        Goal::Fell(kind) => json!({ "do": "fell", "who": kind.facts().name }),
        Goal::Hunt(kind, n) => json!({ "do": "hunt", "who": kind.facts().name, "many": n }),
        Goal::Ring(n) => json!({ "do": "ring", "many": n }),
        Goal::Reach(n) => json!({ "do": "reach", "floor": n }),
        Goal::Answer(n) => json!({ "do": "answer", "many": n }),
        Goal::Mend(n) => json!({ "do": "mend", "many": n }),
        Goal::Carry(n) => json!({ "do": "carry", "many": n }),
    }
}

fn pay(p: &Pay) -> String {
    match *p {
        Pay::Nothing => "thanks".into(),
        Pay::Gold(n) => format!("{n} gold"),
        Pay::Named(n) => NAMED[usize::from(n)].name.into(),
        Pay::Charm(n) => CHARMS[usize::from(n)].name.into(),
        Pay::Point => "a skill point".into(),
        Pay::Bread(n) => format!("{n} loaves"),
    }
}

fn main() {
    let arms = Weapon::ALL.map(|w| {
        let f = w.facts();
        // As the pack reckons it: a whole string, over the time a string takes.
        let harm: f32 = f.string.iter().map(|b| b.harm).sum::<f32>() * f.harm;
        let secs: f32 = f.string.iter().map(|b| f.wind * b.wind + f.rest * b.rest * 0.55).sum();
        json!({
            "id": format!("{w:?}"), "picture": picture(Icon::Arm(w)), "name": f.name, "about": f.about, "harm": f.harm, "shake": f.shake, "breath": f.breath,
            "wind": f.wind, "rest": f.rest, "reach": f.reach, "arc": f.arc, "element": element(f.element), "shoots": f.shot > 0.0,
            "two_hands": f.two_hands, "each_second": harm / secs, "string": f.string.iter().map(blow).collect::<Vec<_>>(), "heavy": blow(&f.heavy),
        })
    });
    let spells: Vec<Value> = Spell::all().map(|s| {
        let f = s.facts();
        json!({ "picture": picture(Icon::Spell(s)), "name": f.name, "about": f.about, "cost": f.cost, "say": f.say, "element": element(f.element), "does": work(&f.work), "from": f.from })
    }).collect();
    let callings: Vec<Value> = CALLINGS.iter().map(|c| json!({
        "name": c.name, "about": c.about, "perks": perks(c.perks), "suit": c.suit.facts().name, "arms": c.arms.map(|a| a.facts().name), "off": what(c.off),
        "spells": c.spells.iter().map(|s| s.facts().name).collect::<Vec<_>>(), "branch": c.branch.name(),
        "art": { "name": c.art.name, "about": c.art.about, "cry": c.art.cry, "element": element(c.art.element), "does": c.art.works.iter().map(work).collect::<Vec<_>>() },
    })).collect();
    let (binds, devices) = (ActionMap::<Do>::default(), Devices::default());
    let button = |a: Do, slot: Side| binds.get(a, slot).map_or("-".into(), |b| devices.label(b));
    let pad = |a: Do| button(a, Side::Pad);
    let hands: Vec<Value> = Do::all().iter().map(|a| json!({
        "id": a.id(), "does": a.title(), "keys": button(*a, Side::Keys),
        // The pad has no button for some: they are had another way.
        "pad": match a {
            Do::North | Do::South | Do::West | Do::East => "LEFT STICK".into(),
            Do::Art => format!("{} AND {}", pad(Do::Block), pad(Do::Heavy)),
            Do::Map => format!("{}, THEN THE MAP", pad(Do::Pack)),
            Do::Ping => format!("{}, AT NOTHING", pad(Do::Act)),
            Do::Say => format!("{} TWICE", pad(Do::Act)),
            _ => pad(*a),
        },
    })).collect();
    let branches: Vec<Value> = Branch::ALL.iter().map(|b| {
        let mine: Vec<_> = SKILLS.iter().filter(|s| s.branch == *b).collect();
        json!({ "name": b.name(), "about": b.about(), "skills": mine.iter().map(|s| json!({
            "name": s.name, "about": s.about, "at": [s.at.0, s.at.1], "needs": s.needs.iter().map(|n| mine[usize::from(*n)].name).collect::<Vec<_>>(),
            "ranks": s.ranks, "perks": perks(s.perks), "bars": s.bars.map(|n| mine[usize::from(n)].name),
        })).collect::<Vec<_>>() })
    }).collect();
    let deed_of = |n: usize| DEEDS.iter().find(|d| usize::from(d.gives) == n);
    let quest_of = |n: usize| Quest::ALL.iter().find(|q| q.facts().pay.contains(&Pay::Named(n as u8))).map(|q| q.facts().name);
    let named: Vec<Value> = NAMED.iter().enumerate().map(|(i, n)| json!({
        "picture": picture(icon_of(&Thing { id: 0, what: n.what, tier: 0, plus: 0, traits: Vec::new(), named: None, fresh: false, kept: false })), "name": n.name, "what": what(n.what), "tale": n.tale, "perks": perks(n.perks), "from": n.from,
        "deed": deed_of(i).map(|d| d.hint), "quest": quest_of(i),
    })).collect();
    let charms: Vec<Value> = CHARMS.iter().enumerate().map(|(i, c)| json!({
        "picture": picture(Icon::Charm(i as u8)), "name": c.name, "about": c.about, "perks": perks(c.perks), "from": c.from,
        "quest": Quest::ALL.iter().find(|q| q.facts().pay.contains(&Pay::Charm(i as u8))).map(|q| q.facts().name),
    })).collect();
    let quests: Vec<Value> = Quest::ALL.iter().map(|q| {
        let f = q.facts();
        json!({
            "name": f.name, "giver": f.giver.name(), "ask": f.ask, "main": f.main, "from": f.from, "pay": f.pay.iter().map(pay).collect::<Vec<_>>(), "thanks": f.thanks,
            "steps": f.steps.iter().map(|s| json!({ "goal": goal(&s.goal), "ask": s.ask, "thing": s.thing, "said": s.said })).collect::<Vec<_>>(),
        })
    }).collect();
    let places: Vec<Value> = REGIONS.iter().enumerate().map(|(i, r)| json!({
        "name": r.name, "about": r.about, "layout": format!("{:?}", r.layout), "foes": r.foes.iter().map(|k| k.facts().name).collect::<Vec<_>>(),
        "lord": r.lord.facts().name, "tablets": r.tablets, "aside": i >= regions::COUNT,
        "stair": (i >= regions::COUNT).then(|| regions::WAYS_ASIDE[i - regions::COUNT]),
        "first": if i < regions::COUNT { i as u16 * regions::FLOORS + 1 } else { regions::WAYS_ASIDE[i - regions::COUNT] + 1 },
    })).collect();
    let events: Vec<Value> = EVENTS.iter().map(|e| json!({ "name": e.name, "scene": e.scene, "picks": e.picks.iter().map(|p| json!({
        "name": p.name, "cost": cost(p.cost), "gift": gift(p.gift), "said": p.said, "or": p.other.map(|(g, said)| json!({ "gift": gift(g), "said": said })),
    })).collect::<Vec<_>>() })).collect();
    let suits: Vec<Value> = Suit::ALL.iter().zip(&SUITS).map(|(suit, f)| json!({
        "id": format!("{suit:?}"), "name": f.name, "about": f.about, "weight": f.weight.name(), "from": f.from, "until": f.until,
        "pieces": PLACES.iter().zip(f.pieces).map(|(slot, name)| json!({ "place": slot.name(), "name": name, "picture": picture(Icon::Piece(*suit, *slot)) })).collect::<Vec<_>>(),
        "together": f.together.iter().map(|t| json!({ "pieces": t.pieces, "does": perks(t.perks) })).collect::<Vec<_>>(),
    })).collect();
    let depths: Vec<Value> = MENACES.iter().map(|m| json!({
        "from": m.from, "warning": m.warning, "wind": m.wind, "open": m.open, "patience": m.patience, "pace": m.pace, "at_once": m.at_once, "once_more": m.once_more, "company": m.company, "great": m.great,
    })).collect();
    let dyes = DYES.map(|(name, _)| name);
    let weights = [Weight::Light, Weight::Middling, Weight::Heavy].map(|w| json!({ "name": w.name(), "stones": w.stones(), "perks": perks(w.perks()) }));
    let burdens = Burden::ALL.map(|b| json!({ "name": b.name(), "perks": perks(b.perks()) }));
    let all = json!({
        "suits": suits, "depths": depths, "dyes": dyes,
        "weights": weights, "burdens": burdens,
        "arms": arms, "spells": spells, "peoples": PEOPLES.iter().map(|p| json!({ "name": p.name, "about": p.about, "perks": perks(p.perks) })).collect::<Vec<_>>(),
        "hands": hands, "callings": callings, "branches": branches, "named": named, "charms": charms, "quests": quests, "places": places, "events": events,
        "stuff": STUFF, "traits": TRAITS.iter().map(|t| json!({ "name": t.name, "arms": t.on_arms, "worn": t.on_worn, "perks": perks(t.perks) })).collect::<Vec<_>>(),
        "slots": Slot::ALL.map(|s| json!({ "name": s.name(), "first": perks(&s.worth(0)), "last": perks(&s.worth(STUFF.len() as i32 - 1)) })),
        "held": Held::ALL.map(|h| json!({ "picture": picture(Icon::Held(h)), "name": h.name(), "about": h.about(), "first": perks(&h.worth(0)), "last": perks(&h.worth(STUFF.len() as i32 - 1)) })),
        "uses": Use::ALL.map(|u| { let (name, does, price, most) = u.facts(); json!({ "picture": picture(Icon::Use(u)), "name": name, "does": does, "price": price, "most": most }) }),
        "boons": BOONS.iter().map(|b| json!({ "name": b.name, "about": b.about, "perks": perks(b.perks), "bargain": b.bargain })).collect::<Vec<_>>(),
        "deeds": DEEDS.iter().map(|d| json!({ "name": d.name(), "hint": d.hint, "done": d.done })).collect::<Vec<_>>(),
        "foes": Kind::all().map(foe).collect::<Vec<_>>(),
        "books": BOOKS.iter().map(|b| json!({ "name": b.name, "by": b.by, "leaves": b.leaves })).collect::<Vec<_>>(),
        "riddles": RIDDLES.iter().map(|r| json!({ "asks": r.asks, "answer": r.answers[0] })).collect::<Vec<_>>(),
        "help": HELP.iter().map(|t| json!({ "name": t.name, "lines": t.lines.iter().map(|l| l.0).collect::<Vec<_>>() })).collect::<Vec<_>>(),
        "favours": FAVOURS.iter().map(|(who, call, does, most, first)| json!({ "who": who.name(), "call": call, "does": does, "most": most, "first": first })).collect::<Vec<_>>(),
        "words": WORDS.iter().map(|w| w.says).collect::<Vec<_>>(),
        "story": { "opening": story::OPENING, "wren": story::WREN, "mae": story::MAE_BEFORE, "small_room": story::SMALL_ROOM, "endings": story::ENDINGS, "after_bell": story::AFTER_BELL },
        "timing": { "dodge": hero::DODGE, "safe": hero::SAFE, "clean": hero::CLEAN, "perfect": hero::PERFECT, "answer": hero::ANSWER, "walk": hero::WALK, "run": hero::RUN },
    });
    println!("{all:#}");
}
