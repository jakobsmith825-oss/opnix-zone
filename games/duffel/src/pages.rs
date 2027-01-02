//! The hideout: stash bags to open, guns to choose, points to spend. And what is said before a
//! trip and after it.

use crate::{
    goals::{GOALS, Prize, Station, Step, TOP_STAGE},
    items::{Item as Thing, Part, Rarity, What, gun},
    kit::{COST, Kit, MANY_SKILLS, RANKS, SIDE, STASH, Skill, TOP_LEVEL, need},
    round::{RECORDS, Round, Rules},
    shelf::{self, Aim, ORDER, Shelf},
    walker::End,
};
use oz_arcade::{prelude::*, shell::{SORT_ACT, TAB_ACT}};

pub const RESULT: u8 = 0;
pub const HIDEOUT: u8 = 1;
pub const BAGS: u8 = 2;
pub const LOADOUT: u8 = 3;
pub const THINGS: u8 = 4;
pub const SKILLS: u8 = 5;
pub const SCRAP: u8 = 6;
pub const SHOP: u8 = 7;
/// Parts go on guns here, at the workbench.
pub const MODIFY: u8 = 8;
/// What can be built at home, and what there is to be won.
pub const UPGRADES: u8 = 9;
pub const CHALLENGES: u8 = 10;

// What the choices on these pages are called by.
const RULES: u16 = 1;
const RESPEC: u16 = 2;
const RESPEC_YES: u16 = 3;
const RESET: u16 = 4;
const RESET_YES: u16 = 5;
pub(crate) const KEY: u16 = 6;
pub(crate) const LAST: u16 = 7;
/// Asks before all that is marked is taken apart, and does it.
pub(crate) const SCRAP_MARKED: u16 = 8;
const SCRAP_YES: u16 = 9;
/// By number of the gun: a plain one into the slot that is being filled.
pub(crate) const FIT_PLAIN: u16 = 100;
/// By place in the stash.
pub(crate) const WEAR: u16 = 200;
pub(crate) const SCRAPS: u16 = 300;
/// The same, into the slot that is being filled.
pub(crate) const FIT: u16 = 400;
/// By rarity, and by skill.
const OPEN: u16 = 500;
const LEARN: u16 = 600;
const LEARN_YES: u16 = 700;
/// By place on the counter.
const BUY: u16 = 800;
const BUY_YES: u16 = 900;
/// By station, and by challenge.
const BUILD: u16 = 1000;
const BUILD_YES: u16 = 1100;
const FOLLOW: u16 = 1200;

pub(crate) const MONEY: Vec3 = Vec3::new(1.0, 0.80, 0.35);

/// What cannot be taken back.
const DANGER: Vec3 = Vec3::new(1.0, 0.38, 0.32);

fn accent() -> Vec3 {
    crate::GAME.accent
}
pub(crate) fn magazines(n: u32) -> String {
    if n == 1 { "1 MAGAZINE".into() } else { format!("{n} MAGAZINES") }
}
/// The station that is looked at on this page, so that it can be shown.
pub(crate) fn looked_at(page: u8, cursor: usize) -> Option<Station> {
    Station::ALL.get(cursor).copied().filter(|_| page == UPGRADES)
}
/// Steps of challenges that were reached, and what they brought.
fn steps(reached: &[Step]) -> Vec<Line> {
    if reached.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![gap(), big("CHALLENGES DONE", 20.0, accent())];
    lines.extend(reached.iter().map(|s| pair(s.goal().name, s.prize().name()).color(s.prize().color())));
    lines
}
/// How many more times one gets out with something.
pub(crate) fn extracts(left: i32) -> String {
    if left == 1 { "1 EXTRACT".into() } else { format!("{left} EXTRACTS") }
}
/// What a slot that is locked wants.
pub(crate) fn needs(slot: usize) -> &'static str {
    if slot == SIDE { "NEEDS ENCUMBRANCE 1" } else { "NEEDS ENCUMBRANCE 5" }
}
pub(crate) fn slot_name(slot: usize) -> &'static str {
    ["PRIMARY", "SECOND PRIMARY", "SIDEARM"][slot]
}
fn standing(kit: &Kit) -> Vec<Line> {
    let share = if kit.level >= TOP_LEVEL { 1.0 } else { kit.xp as f32 / need(kit.level) as f32 };
    vec![
        big(format!("LEVEL {}", kit.level), 24.0, accent()),
        bar(share, accent()),
        pair("XP TO THE NEXT", if kit.level >= TOP_LEVEL { "-".into() } else { (need(kit.level) - kit.xp).to_string() }),
        pair("SKILL POINTS", kit.points().to_string()),
        pair("STASH BAGS TO OPEN", kit.bags.iter().sum::<u32>().to_string()),
    ]
}

fn wearing(kit: &Kit) -> Vec<Line> {
    let mut lines = vec![big("CURRENT LOADOUT", 20.0, accent())];
    for slot in ORDER {
        let text = match kit.arm(slot) {
            Some(arm) => pair(gun(arm.gun).name, kit.left(slot).map_or("NEVER WEARS OUT".into(), extracts)).color(arm.color()),
            None if kit.opens(slot) => pair(slot_name(slot), "EMPTY"),
            None => continue,
        };
        lines.push(text);
        for part in Part::ALL {
            if let Some(item) = kit.arm(slot).and(kit.parts[slot][part as usize]).and_then(|p| kit.item(p)) {
                lines.push(pair(format!("  {}", item.name()), extracts(item.left)).color(item.rarity.color()).size(14.0));
            }
        }
    }
    if kit.takes_keys() > 0 {
        lines.push(pair("VAN KEYS", format!("{} IN YOUR POCKET", kit.takes_keys())).color(crate::scene::NEXT_ONE));
    }
    lines.push(pair("ROOM FOR STASH BAGS", kit.perks().bags.to_string()));
    lines
}

pub fn setup(world: &World) -> Vec<Item<Act>> {
    if !world.resource::<Room>().online() {
        return Vec::new();
    }
    vec![Item::new("PLAYERS", Act::Own(RULES)).turns(if world.resource::<Rules>().free { "AGAINST EACH OTHER" } else { "TOGETHER" })]
}

pub fn own(world: &World) -> Vec<Item<Act>> {
    vec![Item::new("HIDEOUT", Act::Go(Page::Game(HIDEOUT))).value(waiting(world.resource::<Kit>()))]
}

fn van_keys(many: u8) -> String {
    if many == 1 { "VAN KEY".into() } else { format!("{many} VAN KEYS") }
}

fn take_last(kit: &Kit) -> Item<Act> {
    Item::new("TAKE LAST LOADOUT", Act::Own(LAST)).value(if kit.last.is_none() { "NO TRIP YET" } else { "" }).lock(kit.last.is_none())
}

/// What one had along on the last trip.
pub(crate) fn last_time(kit: &Kit) -> Vec<Line> {
    let mut lines = vec![big("LAST TIME YOU HAD", 20.0, accent())];
    let Some(last) = &kit.last else {
        lines.push(line("NOTHING YET. GO ON A TRIP FIRST."));
        return lines;
    };
    for slot in ORDER {
        let Some(had) = last.slots[slot] else { continue };
        let arm = crate::items::Arm { rarity: had.from_bag.map_or(Rarity::Common, |f| f.0), ..crate::items::Arm::plain(had.gun) };
        lines.push(line(gun(had.gun).name).color(arm.color()));
        lines.extend(Part::ALL.iter().filter_map(|p| had.parts[*p as usize].map(|(rarity, _)| line(format!("  {}", p.title())).color(rarity.color()).size(14.0))));
    }
    if last.keys > 0 {
        lines.push(line(van_keys(last.keys)).color(crate::scene::NEXT_ONE));
    }
    lines.extend([gap(), line("WHAT IS GONE IS REPLACED BY WHAT COMES CLOSEST, OR BY A PLAIN GUN.").size(14.0)]);
    lines
}

/// What there is to do at home.
fn waiting(kit: &Kit) -> String {
    let bags: u32 = kit.bags.iter().sum();
    match (bags, kit.points()) {
        (0, 0) => String::new(),
        (0, points) => format!("{points} SKILL POINTS"),
        (1, _) => "1 STASH BAG".into(),
        (bags, _) => format!("{bags} STASH BAGS"),
    }
}

/// What a city is about, in as few words as will do.
const THE_CITY: [&str; 5] = [
    "DO THE JOB, OR FIND A VAN KEY WHILE YOU SEARCH. VANS LEAD ON OR HOME, SEWERS ONLY HOME.",
    "THE KINGPIN HOLDS EVERY FIFTH DISTRICT. FURTHER IN: WORSE GANGS, BETTER LOOT.",
    "XP COMES FROM FIGHTING, SEARCHING AND JOBS. THE VAULT ALWAYS HOLDS LEGENDARY AND EXOTIC BAGS.",
    "IN AN OUTBREAK, DESTROY EVERY NEST: THE LAST ONE LEAVES LEGENDARY BAGS. CURES WORK ON YOU AND ON FRIENDS.",
    "IF YOU DIE YOU KEEP YOUR XP, AND LOSE YOUR BAGS, CASH AND BAG GUNS.",
];

fn the_city() -> Vec<Line> {
    let mut lines = vec![gap(), big("THE CITY", 20.0, accent())];
    lines.extend(THE_CITY.iter().flat_map(|words| [line(*words).size(14.0), gap()]));
    lines.pop();
    lines
}

/// How this raid goes, for the pause menu.
pub fn raid(world: &World) -> Vec<Line> {
    let r = world.resource::<crate::round::Round>();
    let left = (crate::city::LOCKDOWN_SECONDS - r.city.time).max(0.0) as u32;
    let mut lines = vec![
        big(format!("DISTRICT {}: {}", r.city.depth, r.place.quarter.name()), 20.0, accent()),
        line(r.city.job.words(r.city.depth)),
        pair("TIME LEFT", format!("{}:{:02}", left / 60, left % 60)),
        pair("STASH BAGS", format!("{} OF {}", r.me.bags.len(), r.me.perks.bags)),
        pair("VAN KEYS", r.me.keys.to_string()),
        pair("CASH", format!("${}", r.me.cash)),
        pair("XP THIS RAID", r.me.xp().to_string()),
    ];
    lines.extend(the_city());
    lines
}

pub fn brief(world: &World) -> Vec<Line> {
    let mut lines = wearing(world.resource::<Kit>());
    lines.extend(the_city());
    if world.resource::<Room>().online() {
        lines.extend([gap(), line(if world.resource::<Rules>().free { "EVERYONE FOR THEMSELVES: YOU START APART, AND YOU CAN SHOOT EACH OTHER." } else { "TOGETHER: WHO GOES DOWN CAN BE HELPED UP AGAIN BY A FRIEND." })]);
    }
    lines
}

/// All about one thing out of a bag.
pub(crate) fn about(kit: &Kit, thing: Thing, slot: Option<usize>) -> Vec<Line> {
    let mut lines = vec![big(thing.name(), 24.0, thing.rarity.color()), line(thing.rarity.name()).color(thing.rarity.color()), pair("LASTS FOR", extracts(thing.left)), bar(thing.left as f32 / thing.rarity.lasts() as f32, thing.rarity.color())];
    match thing.what {
        What::Part(part) => lines.push(line(part.about())),
        What::Gun(n) => lines.extend(numbers(&slot.and_then(|s| kit.arm(s)).unwrap_or(crate::items::Arm { rarity: thing.rarity, ..crate::items::Arm::plain(n) }))),
    }
    if let Some(slot) = slot {
        lines.push(pair("WORN", slot_name(slot)));
    }
    lines.extend([gap(), line("EACH TIME YOU GET OUT WITH IT TAKES ONE OFF. AT NONE IT IS GONE. THE RARER, THE FEWER. DIE WITH IT AND IT IS GONE AT ONCE.").size(14.0)]);
    lines
}

pub(crate) fn numbers(arm: &crate::items::Arm) -> Vec<Line> {
    let (g, s) = (gun(arm.gun), arm.stats());
    let measure = |name: &str, k: f32, words: String| [pair(name, words).size(15.0), bar(k.clamp(0.02, 1.0), accent())];
    let mut lines = Vec::new();
    lines.extend(measure("DAMAGE", (s.damage * g.pellets as f32 / 200.0).sqrt(), if g.pellets > 1 { format!("{} X {:.0}", g.pellets, s.damage) } else { format!("{:.0}", s.damage) }));
    lines.extend(measure("SHOTS A SECOND", (g.per_second / 24.0).sqrt(), format!("{:.1}", g.per_second)));
    lines.extend(measure("ACCURACY", 1.0 - (s.spread / 0.14).sqrt(), format!("{:.0}", 100.0 * (1.0 - (s.spread / 0.14).sqrt()).max(0.0))));
    lines.extend(measure("CALM", 1.0 - s.kick / 0.07, format!("{:.0}", 100.0 * (1.0 - s.kick / 0.07).max(0.0))));
    lines.extend(measure("RANGE", s.range_metres / 60.0, format!("{:.0} M", s.range_metres)));
    lines.extend(measure("MAGAZINE", (s.mag as f32 / 200.0).sqrt(), s.mag.to_string()));
    lines
}

/// What it would do as `then`, beside what it does `now`: better is green, worse is red.
pub(crate) fn compared(now: &crate::items::Arm, then: &crate::items::Arm) -> Vec<Line> {
    const NOTICED: f32 = 0.002;
    let (before, mut lines) = (numbers(now), numbers(then));
    for i in (1..lines.len()).step_by(2) {
        let more = lines[i].bar.unwrap_or(0.0) - before[i].bar.unwrap_or(0.0);
        if more.abs() > NOTICED {
            let ink = if more > 0.0 { crate::board::GREEN } else { DANGER };
            (lines[i - 1].color, lines[i].color) = (ink, ink);
        }
    }
    lines
}

pub fn page(world: &World, which: u8) -> View<Act> {
    let kit = world.resource::<Kit>();
    let cursor = world.resource::<Shell>().cursor();
    let mut v = View::new("", accent());
    // (The hideout stands behind all of them, and is to be seen.)
    (v.clear, v.low) = (true, true);
    match which {
        RESULT => return result(world),
        HIDEOUT => {
            v.title = "HIDEOUT".into();
            v.sub = "WHAT YOU BRING HOME IS OPENED, WORN AND LEARNT HERE".into();
            let bags: u32 = kit.bags.iter().sum();
            v.items = vec![
                Item::new("STASH BAGS", Act::Go(Page::Game(BAGS))).value(if bags > 0 { format!("{bags} TO OPEN") } else { String::new() }),
                Item::new("CURRENT LOADOUT", Act::Go(Page::Game(LOADOUT))),
                Item::new("MODIFY WEAPONS", Act::Go(Page::Game(MODIFY))),
                take_last(kit),
                Item::new("STASH", Act::Go(Page::Game(THINGS))).value(format!("{} OF {STASH}", STASH - kit.room())),
                Item::new("SCRAP", Act::Go(Page::Game(SCRAP))).value(if kit.ammo > 0 { magazines(kit.ammo) } else { String::new() }),
                Item::new("SHOP", Act::Go(Page::Game(SHOP))).value(format!("${}", kit.cash)),
                Item::new("SKILLS", Act::Go(Page::Game(SKILLS))).value(if kit.points() > 0 { format!("{} POINTS", kit.points()) } else { String::new() }),
                Item::new("UPGRADES", Act::Go(Page::Game(UPGRADES))).value(format!("{} OF {}", kit.built.iter().map(|n| *n as u32).sum::<u32>(), Station::ALL.len() * TOP_STAGE as usize)),
                Item::new("CHALLENGES", Act::Go(Page::Game(CHALLENGES))).value(format!("{} OF {} DONE", GOALS.iter().map(|g| g.next(&kit.tally).unwrap_or(g.steps.len())).sum::<usize>(), GOALS.iter().map(|g| g.steps.len()).sum::<usize>())),
                Item::new("RESET CHARACTER", Act::Own(RESET)).color(DANGER),
            ];
            // (Short, so that one sees the hideout above it: what else there is to know comes with each choice.)
            let on = |act: Act| v.items.get(cursor).is_some_and(|i| i.act == act);
            v.side = if on(Act::Own(LAST)) && kit.last.is_some() {
                last_time(kit)
            } else if on(Act::Go(Page::Game(LOADOUT))) {
                wearing(kit)
            } else {
                standing(kit)
            };
            v.side.push(pair("VAN KEYS", kit.keys.to_string()));
            if kit.ammo > 0 {
                v.side.push(pair("FROM SCRAP", format!("{}, {} GO ALONG", magazines(kit.ammo), kit.takes_ammo())));
            }
        }
        SHOP => {
            (v.title, v.sub) = ("SHOP".into(), format!("YOU HAVE ${}. OTHER GUNS AFTER EACH TRIP", kit.cash));
            let shop = kit.shop();
            for (i, item) in shop.iter().enumerate() {
                let sold = kit.sold[i];
                v.items.push(Item::new(item.name(), Act::Own(BUY + i as u16)).value(if sold { "SOLD".into() } else { format!("${}", kit.asks(item)) }).color(item.rarity.color()).lock(sold || kit.cash < kit.asks(item)));
            }
            if let Some(item) = shop.get(cursor) {
                v.side = about(kit, *item, None);
            }
            v.side.extend([gap(), line("MONEY IS FOUND WHERE YOU SEARCH: MOST IN REGISTERS, SAFES AND CASH MACHINES, AND MORE FURTHER IN. YOU KEEP IT ONLY IF YOU GET OUT.").size(14.0)]);
        }
        BAGS => {
            v.title = "STASH BAGS".into();
            v.sub = if kit.room() < 3 { "THE STASH IS FULL: SCRAP SOMETHING FIRST" } else { "ONE FOR EACH LEVEL, AND ALL YOU GET OUT OF THE CITY" }.into();
            v.items = Rarity::ALL.iter().rev().map(|r| Item::new(format!("OPEN {}", r.name()), Act::Own(OPEN + *r as u16)).value(format!("{}", kit.bags[*r as usize])).color(r.color()).lock(kit.bags[*r as usize] == 0)).collect();
            if !kit.fresh.is_empty() {
                v.side = vec![big("INSIDE", 22.0, accent())];
                for item in &kit.fresh {
                    v.side.push(pair(item.name(), extracts(item.left)).color(item.rarity.color()).size(19.0));
                    v.side.push(line(item.rarity.name()).color(item.rarity.color()).size(13.0));
                }
                v.items.push(Item::new("CURRENT LOADOUT", Act::Go(Page::Game(LOADOUT))));
            }
        }
        UPGRADES => {
            (v.title, v.sub) = ("UPGRADES".into(), format!("YOU HAVE ${}. WHAT YOU BUILD STAYS", kit.cash));
            for station in Station::ALL {
                let stage = kit.built[station as usize];
                let item = Item::new(station.name(), Act::Own(BUILD + station as u16)).mark(stage > 0).lock(kit.may_build(station).is_err());
                v.items.push(item.value(station.costs(stage).map_or("TOP LEVEL".into(), |cost| if stage == 0 { format!("${cost}") } else { format!("LEVEL {stage}   ${cost}") })));
            }
            if let Some(station) = looked_at(UPGRADES, cursor) {
                let stage = kit.built[station as usize];
                v.side = vec![big(station.name(), 24.0, accent()), line(station.about()), pair("LEVEL", format!("{stage} OF {TOP_STAGE}")), bar(stage as f32 / TOP_STAGE as f32, accent()), pair("NOW", station.does(stage))];
                if stage < TOP_STAGE {
                    v.side.push(pair("NEXT", station.does(stage + 1)).color(crate::board::GREEN));
                }
                if let Err(why) = kit.may_build(station).or_else(|why| if stage < TOP_STAGE { Err(why) } else { Ok(0) }) {
                    v.side.push(line(why).color(DANGER));
                }
            }
        }
        CHALLENGES => {
            (v.title, v.sub) = ("CHALLENGES".into(), "THEY COUNT EVEN IF YOU DIE. CHOOSE ONE TO SEE IT IN THE CITY".into());
            for (i, goal) in GOALS.iter().enumerate() {
                let item = Item::new(goal.name, Act::Own(FOLLOW + i as u16)).value(goal.stands(&kit.tally).0).mark(kit.follows == Some(i as u8));
                v.items.push(if let Some(next) = goal.next(&kit.tally) { item.color(goal.steps[next].1.color()) } else { item });
            }
            if let Some(goal) = GOALS.get(cursor) {
                let (words, share) = goal.stands(&kit.tally);
                v.side = vec![big(goal.name, 24.0, accent()), line(goal.about), pair("SO FAR", words), bar(share, accent())];
                let next = goal.next(&kit.tally).unwrap_or(goal.steps.len());
                for (i, (needs, prize)) in goal.steps.iter().enumerate() {
                    v.side.push(pair(format!("{needs}{}", if i < next { ", DONE" } else { "" }), prize.name()).color(prize.color()));
                }
                for (_, prize) in goal.steps {
                    if let Prize::Gun(n) = prize && let Some(power) = gun(*n).power {
                        v.side.push(line(format!("{}: {} IT NEVER WEARS OUT.", gun(*n).name, power.about())).size(14.0));
                    }
                }
            }
        }
        THINGS | SCRAP | LOADOUT | MODIFY => shelf::page(world, shelf::Aim::of(which), &mut v),
        _ => {
            v.title = "SKILLS".into();
            v.sub = format!("{} POINTS LEFT. ONE COMES WITH EACH LEVEL", kit.points());
            for skill in Skill::ALL {
                let rank = kit.skills[skill as usize];
                let dots: String = (0..RANKS).map(|i| if i < rank { '#' } else { '-' }).collect();
                v.items.push(Item::new(format!("{}: {}", skill.branch(), skill.name()), Act::Own(LEARN + skill as u16)).value(format!("{dots}  {rank}")).mark(rank > 0).lock(kit.may_learn(skill).is_err()));
            }
            v.items.push(Item::new("RESPEC: TAKE ALL POINTS BACK", Act::Own(RESPEC)).lock(kit.skills == [0; MANY_SKILLS]));
            v.side = match Skill::ALL.get(cursor) {
                Some(skill) => {
                    let rank = kit.skills[*skill as usize];
                    let mut lines = vec![big(skill.name(), 24.0, accent()), pair("NOW", format!("{rank} OF {RANKS}")), bar(rank as f32 / RANKS as f32, accent()), line(skill.about(rank))];
                    if rank < RANKS {
                        lines.extend([gap(), pair("NEXT", format!("COSTS {}", COST[rank as usize])).color(accent()), line(skill.about(rank + 1))]);
                    }
                    if let Err(why) = kit.may_learn(*skill) {
                        lines.extend([gap(), line(why).color(Vec3::new(1.0, 0.5, 0.35))]);
                    }
                    lines
                }
                None => vec![line("ALL POINTS COME BACK, AND YOU SPEND THEM ANEW. THERE ARE NEVER ENOUGH FOR EVERYTHING.")],
            };
            v.side.extend([gap(), pair("SKILL POINTS", kit.points().to_string())]);
        }
    }
    v
}

fn result(world: &World) -> View<Act> {
    let (round, kit) = (world.resource::<Round>(), world.resource::<Kit>());
    let mut v = View::new("", accent());
    // (Nobody is taken along again before they have said so.)
    let room = world.resource::<Room>();
    let next = match (room.hosting(), room.all_ready()) {
        (true, true) => Item::new("AGAIN", Act::Begin),
        (true, false) => Item::new("AGAIN", Act::None).value("OTHERS NOT READY YET").lock(true),
        (false, _) => Item::new(if room.am_ready() { "READY!" } else { "READY TO GO AGAIN" }, Act::Ready).mark(room.am_ready()),
    };
    v.items = vec![Item::new("HIDEOUT", Act::Go(Page::Game(HIDEOUT))).value(waiting(kit)), next, Item::new("BACK", Act::Back)];
    let Some(last) = &round.last else { return v };
    let out = last.end == End::Out;
    v.title = if out { "YOU GOT OUT" } else { "YOU DIED IN THERE" }.into();
    v.sub = match (&last.by, out) {
        (_, true) if last.bags.is_empty() && last.sent.is_empty() && last.keys == 0 && last.cash == 0 => "WITH NOTHING BUT YOUR LIFE".into(),
        (_, true) if last.by_van => "WITH THE WINDOWS DOWN AND THE RADIO ON".into(),
        (_, true) => "YOU SMELL OF SEWER, AND OF FREEDOM".into(),
        (Some(by), _) => format!("BROUGHT DOWN BY {by}"),
        _ => "THE CITY WAS CLOSED WITH YOU IN IT".into(),
    };
    let mut side = vec![big("THIS TRIP", 22.0, accent()), pair("ALIVE FOR", clock_full(last.seconds)), pair("BROUGHT DOWN", if last.looters > 0 { format!("{}, {} OF THEM LOOTERS", last.kills, last.looters) } else { last.kills.to_string() })];
    side.extend([pair("DISTRICT REACHED", last.depth.to_string()), pair("JOBS DONE", last.jobs.to_string())]);
    side.push(pair(if out { "XP, WITH 40% FOR GETTING OUT" } else { "XP" }, format!("{:+}", last.xp)));
    if last.cash > 0 {
        side.push(pair("CASH", if out { format!("+${}", last.cash) } else { format!("${} LOST", last.cash) }).color(MONEY));
    }
    side.extend(steps(&last.outcome.steps));
    if !last.outcome.kept.is_empty() {
        side.push(pair("KEPT LIKE NEW BY THE TOOL SHOP", last.outcome.kept.len().to_string()).color(crate::board::GREEN));
    }
    side.extend(ruined(kit, &last.outcome.worn, out));
    side.extend([gap(), big(format!("LEVEL {}", kit.level), 20.0, accent()), bar(if kit.level >= TOP_LEVEL { 1.0 } else { kit.xp as f32 / need(kit.level) as f32 }, accent())]);
    for (level, bag) in &last.outcome.levels {
        side.push(pair(format!("LEVEL {level}"), format!("{} STASH BAG", bag.name())).color(bag.color()));
    }
    if !last.bags.is_empty() || last.keys > 0 {
        side.extend([gap(), big("BROUGHT HOME", 20.0, accent())]);
        side.extend(last.bags.iter().map(|b| line(format!("{} STASH BAG", b.name())).color(b.color())));
    }
    if last.keys > 0 {
        side.push(line(van_keys(last.keys)).color(crate::scene::NEXT_ONE));
    }
    if !last.sent.is_empty() {
        side.extend([gap(), big("SENT HOME BY VAN", 20.0, accent())]);
        side.extend(last.sent.iter().map(|b| line(format!("{} STASH BAG", b.name())).color(b.color())));
    }
    let gone = &last.outcome.lost;
    if !gone.is_empty() || last.lost_bags > 0 || last.lost_keys > 0 {
        side.extend([gap(), big("GONE", 20.0, Vec3::new(1.0, 0.45, 0.3))]);
        if last.lost_bags > 0 {
            side.push(pair(if last.lost_bags == 1 { "1 STASH BAG".into() } else { format!("{} STASH BAGS", last.lost_bags) }, "LOST"));
        }
        if last.lost_keys > 0 {
            side.push(pair(van_keys(last.lost_keys), "LOST"));
        }
        side.extend(gone.iter().map(|i| pair(i.name(), "LOST").color(i.rarity.color())));
    }
    v.side = side;
    v
}

fn clock_full(seconds: f32) -> String {
    format!("{}:{:02}", seconds as u32 / 60, seconds as u32 % 60)
}

/// After getting out: what that was the last time for, and what the next time will be.
fn ruined(kit: &Kit, worn: &[Thing], out: bool) -> Vec<Line> {
    let mut lines = Vec::new();
    if !out {
        return lines;
    }
    if !worn.is_empty() {
        lines.extend([gap(), big("RUINED, NO LONGER USABLE", 20.0, DANGER)]);
        lines.extend(worn.iter().map(|i| pair(i.name(), i.rarity.name()).color(i.rarity.color())));
    }
    let last: Vec<Thing> = (0..STASH).filter(|p| kit.worn_at(*p).is_some()).filter_map(|p| kit.item(p)).filter(|i| i.left == 1).collect();
    if !last.is_empty() {
        lines.extend([gap(), big("ONE EXTRACT LEFT", 18.0, Vec3::new(1.0, 0.75, 0.30))]);
        lines.extend(last.iter().map(|i| pair(i.name(), i.rarity.name()).color(i.rarity.color()).size(14.0)));
    }
    lines
}

/// A choice was made on one of these pages.
pub fn act(world: &mut World, what: u16, by: i32) {
    if what == RULES {
        let mut rules = world.resource_mut::<Rules>();
        rules.free = !rules.free;
        return;
    }
    if what == TAB_ACT || what == SORT_ACT {
        let aim = if let Some(Page::Game(page)) = world.resource::<Shell>().page() { Aim::of(page) } else { Aim::Look };
        let mut shelf = world.resource_mut::<Shelf>();
        if what == TAB_ACT { shelf.turn_to(by, aim) } else { shelf.sort_by(by) }
        world.resource_mut::<Shell>().top();
        return;
    }
    let mut note = None;
    let mut sure = None;
    let slot = world.resource::<Shelf>().slot;
    let mut kit = world.resource_mut::<Kit>();
    match what {
        RESPEC => sure = Some(("TAKE ALL SKILL POINTS BACK?".to_string(), "EVERY SKILL STARTS FROM NOTHING. GUNS YOU CAN NO LONGER CARRY STAY AT HOME".to_string(), RESPEC_YES)),
        RESPEC_YES => kit.respec(),
        RESET => {
            let about = format!("LEVEL {}, SKILLS, CASH, UPGRADES, CHALLENGES, {} THINGS IN THE STASH, {} STASH BAGS, VAN KEYS AND YOUR RECORDS ARE GONE FOR GOOD. SETTINGS STAY", kit.level, STASH - kit.room(), kit.bags.iter().sum::<u32>());
            sure = Some(("START OVER WITH A NEW CHARACTER?".to_string(), about, RESET_YES));
        }
        RESET_YES => {
            *kit = Kit::default();
            note = Some("A NEW CHARACTER, AND TWO STASH BAGS TO BEGIN WITH".to_string());
        }
        LAST => {
            let missing = kit.wear_last();
            note = Some(if missing.is_empty() { "ALL OF IT IS ON AGAIN".to_string() } else { format!("NOT AS IT WAS: {}", missing.join(", ")) });
        }
        KEY => kit.turn_keys(if by == 0 { 1 } else { by }),
        FIT_PLAIN..WEAR => {
            kit.fit_plain(slot, (what - FIT_PLAIN) as u8);
        }
        FIT..OPEN => {
            if !kit.fit(slot, (what - FIT) as usize) {
                note = Some("IT DOES NOT GO THERE".to_string());
            }
        }
        WEAR..SCRAPS => {
            if !kit.wear((what - WEAR) as usize) {
                note = Some("NO PLACE FOR IT YET. ENCUMBRANCE HELPS".to_string());
            }
        }
        SCRAPS..FIT => {
            if let Some(marked) = kit.marked.get_mut((what - SCRAPS) as usize) {
                *marked = !*marked;
            }
        }
        SCRAP_MARKED => {
            let marked = kit.all_marked();
            let (dollars, mags) = kit.marked_brings();
            let worn = marked.iter().filter(|p| kit.worn_at(**p).is_some()).count();
            let question = match marked[..] {
                [] => None,
                [one] => kit.item(one).map(|i| format!("SCRAP {}?", i.name())),
                _ => Some(format!("SCRAP {} THINGS?", marked.len())),
            };
            let warning = match worn {
                0 => String::new(),
                1 => "ONE OF THEM YOU WEAR. ".into(),
                n => format!("{n} OF THEM YOU WEAR. "),
            };
            sure = question.map(|question| (question, format!("{warning}FOR ${dollars} AND {}. NOTHING OF IT COMES BACK", magazines(mags)), SCRAP_YES));
        }
        SCRAP_YES => {
            let (dollars, mags) = kit.scrap_marked();
            note = Some(format!("+${dollars}, +{}", magazines(mags)));
        }
        OPEN..LEARN => {
            if kit.open(Rarity::of((what - OPEN) as usize)).is_none() {
                note = Some("NO ROOM IN THE STASH, OR NO SUCH BAG".to_string());
            }
        }
        BUY..BUY_YES => match kit.may_buy((what - BUY) as usize) {
            Ok(item) => sure = Some((format!("BUY {} FOR ${}?", item.name(), kit.asks(&item)), format!("{}. ${} ARE LEFT AFTER THAT", item.rarity.name(), kit.cash - kit.asks(&item)), what - BUY + BUY_YES)),
            Err(why) => note = Some(why),
        },
        BUILD..BUILD_YES => {
            if let Some(station) = Station::ALL.get((what - BUILD) as usize) {
                match kit.may_build(*station) {
                    Ok(cost) => {
                        let next = kit.built[*station as usize] + 1;
                        sure = Some((format!("BUILD {} {next} FOR ${cost}?", station.name()), format!("{}. ${} ARE LEFT AFTER THAT", station.does(next), kit.cash - cost), what - BUILD + BUILD_YES));
                    }
                    Err(why) => note = Some(why),
                }
            }
        }
        BUILD_YES..FOLLOW => {
            if let Some(station) = Station::ALL.get((what - BUILD_YES) as usize) && kit.build(*station) {
                note = Some(format!("{}: {}", station.name(), station.does(kit.built[*station as usize])));
            }
        }
        FOLLOW.. => {
            let which = Some((what - FOLLOW) as u8);
            kit.follows = if kit.follows == which { None } else { which };
        }
        BUY_YES..BUILD => {
            if kit.buy((what - BUY_YES) as usize) {
                note = Some("IT IS IN YOUR STASH".to_string());
            }
        }
        // (Points are few: nothing is spent by a slip of the finger.)
        LEARN..LEARN_YES => {
            if let Some(skill) = Skill::ALL.get((what - LEARN) as usize) {
                match kit.may_learn(*skill) {
                    Ok(cost) => {
                        let rank = kit.skills[*skill as usize] + 1;
                        let about = format!("{}. {} OF {} POINTS ARE LEFT AFTER THAT", skill.about(rank), kit.points() - cost, kit.points());
                        sure = Some((format!("SPEND {cost} {} ON {} {rank}?", if cost == 1 { "POINT" } else { "POINTS" }, skill.name()), about, what - LEARN + LEARN_YES));
                    }
                    Err(why) => note = Some(why),
                }
            }
        }
        _ => {
            if let Some(skill) = Skill::ALL.get((what - LEARN_YES) as usize) {
                kit.learn(*skill);
            }
        }
    }
    let kit = kit.clone();
    let mut profile = world.resource_mut::<Profile>();
    if what == RESET_YES {
        RECORDS.iter().for_each(|record| profile.set(record, 0));
    }
    kit.save(&mut profile);
    let mut shell = world.resource_mut::<Shell>();
    if let Some(note) = note {
        shell.say(note);
    }
    if let Some((question, about, yes)) = sure {
        shell.sure(question, about, Act::Own(yes));
    }
}

pub fn pack(world: &World) -> Vec<u8> {
    vec![world.resource::<Rules>().free as u8]
}
pub fn unpack(world: &mut World, bytes: &[u8]) {
    world.resource_mut::<Rules>().free = bytes.first() == Some(&1);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Choosing a skill only asks; only a yes spends.
    #[test]
    fn points_are_only_spent_after_a_yes() {
        let mut w = World::new();
        w.init_resource::<Shelf>();
        w.insert_resource(Kit { level: 5, ..default() });
        w.insert_resource(Profile::default());
        w.init_resource::<Shell>();
        let skill = Skill::Stamina;
        act(&mut w, LEARN + skill as u16, 0);
        assert!(w.resource::<Kit>().points() == 5 && w.resource::<Shell>().page() == Some(Page::Sure));
        act(&mut w, LEARN_YES + skill as u16, 0);
        assert!(w.resource::<Kit>().points() == 4 && w.resource::<Kit>().skills[skill as usize] == 1);
    }

    /// A station is asked for first, then paid for once; a challenge is followed, and not any more.
    #[test]
    fn stations_are_built_after_a_yes() {
        let mut w = World::new();
        w.init_resource::<Shelf>();
        w.insert_resource(Kit { cash: 600, follows: None, ..default() });
        w.insert_resource(Profile::default());
        w.init_resource::<Shell>();
        let clinic = Station::Clinic as u16;
        act(&mut w, BUILD + clinic, 0);
        assert!(w.resource::<Kit>().cash == 600 && w.resource::<Shell>().page() == Some(Page::Sure));
        act(&mut w, BUILD_YES + clinic, 0);
        act(&mut w, BUILD_YES + clinic, 0);
        assert!(w.resource::<Kit>().cash == 100 && w.resource::<Kit>().built[clinic as usize] == 1);
        act(&mut w, FOLLOW + 3, 0);
        assert_eq!(w.resource::<Kit>().follows, Some(3));
        act(&mut w, FOLLOW + 3, 0);
        assert_eq!(w.resource::<Kit>().follows, None);
    }

    /// What fell to pieces is said once, by name; so is what will the next time.
    #[test]
    fn what_is_ruined_is_shown() {
        use crate::items::RIFLE;
        let mut kit = Kit::default();
        kit.stash[0] = Some(Thing { left: 1, ..Thing::new(What::Gun(RIFLE), Rarity::Exotic) });
        kit.stash[1] = Some(Thing { left: 2, ..Thing::new(What::Part(Part::ALL[0]), Rarity::Rare) });
        assert!(kit.wear(0) && kit.wear(1));
        let out = kit.settle(&crate::kit::Haul { alive: true, bags: vec![], xp: 0, brought_keys: 0, keys: 0, cash: 0, ammo: 0, tally: default() });
        assert!(out.worn.len() == 1 && kit.item(0).is_none() && kit.item(1).is_some());
        // (A title and one line for each of the two, and the gaps between.)
        assert_eq!(ruined(&kit, &out.worn, true).len(), 6);
        assert!(ruined(&kit, &out.worn, false).is_empty());
    }

    /// Several are marked, one is not any more; a yes takes apart those that are, and nothing else.
    #[test]
    fn what_is_marked_is_scrapped_together() {
        let mut kit = Kit::default();
        (0..4).for_each(|p| kit.stash[p] = Some(Thing::new(What::Part(Part::ALL[p % 4]), Rarity::Rare)));
        let one = crate::kit::scrap(&kit.item(0).unwrap());
        let mut w = World::new();
        w.init_resource::<Shelf>();
        w.insert_resource(kit);
        w.insert_resource(Profile::default());
        w.init_resource::<Shell>();
        act(&mut w, SCRAP_MARKED, 0);
        assert!(w.resource::<Shell>().page() != Some(Page::Sure));
        [0, 1, 2, 1].iter().for_each(|p| act(&mut w, SCRAPS + p, 0));
        act(&mut w, SCRAP_MARKED, 0);
        assert!(w.resource::<Kit>().room() == STASH - 4 && w.resource::<Shell>().page() == Some(Page::Sure));
        act(&mut w, SCRAP_YES, 0);
        let kit = w.resource::<Kit>();
        assert!(kit.item(0).is_none() && kit.item(1).is_some() && kit.item(2).is_none() && kit.item(3).is_some());
        assert!((kit.cash, kit.ammo) == (one.0 * 2, one.1 * 2) && kit.all_marked().is_empty());
    }

    /// Nothing is lost by asking; after a yes everything is new, in the save too.
    #[test]
    fn a_character_is_only_reset_after_a_yes() {
        let mut w = World::new();
        w.init_resource::<Shelf>();
        let mut kit = Kit { level: 9, xp: 50, bags: [3, 2, 1, 1, 0], keys: 2, ..default() };
        assert!(kit.open(Rarity::Rare).is_some() && kit.learn(Skill::Stamina));
        let mut profile = Profile::default();
        kit.save(&mut profile);
        RECORDS.iter().for_each(|record| profile.set(record, 7));
        w.insert_resource(kit.clone());
        w.insert_resource(profile);
        w.init_resource::<Shell>();
        act(&mut w, RESET, 0);
        assert!(*w.resource::<Kit>() == kit && w.resource::<Shell>().page() == Some(Page::Sure));
        act(&mut w, RESET_YES, 0);
        let fresh = Kit::default();
        let saved = Kit::load(w.resource::<Profile>());
        for kit in [w.resource::<Kit>(), &saved] {
            assert!(kit.keys == 0 && (kit.level, kit.xp, kit.skills, kit.bags, kit.slots) == (1, 0, fresh.skills, fresh.bags, fresh.slots) && kit.room() == STASH && kit.fresh.is_empty());
        }
        assert!(RECORDS.iter().all(|record| w.resource::<Profile>().get(record) == 0));
    }
}
