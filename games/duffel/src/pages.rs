//! The hideout: stash bags to open, guns to choose, points to spend. And what is said before a
//! trip and after it.

use crate::{
    items::{Item as Thing, Part, Rarity, What, gun},
    kit::{COST, Kit, MANY_SKILLS, Pick, RANKS, SIDE, SLOTS, STASH, Skill, TOP_LEVEL, need, price, scrap},
    round::{RECORDS, Round, Rules},
    walker::End,
};
use oz_arcade::prelude::*;

pub const RESULT: u8 = 0;
pub const HIDEOUT: u8 = 1;
pub const BAGS: u8 = 2;
pub const LOADOUT: u8 = 3;
pub const THINGS: u8 = 4;
pub const SKILLS: u8 = 5;
pub const SCRAP: u8 = 6;
pub const SHOP: u8 = 7;

// What the choices on these pages are called by.
const RULES: u16 = 1;
const RESPEC: u16 = 2;
const RESPEC_YES: u16 = 3;
const RESET: u16 = 4;
const RESET_YES: u16 = 5;
const KEY: u16 = 6;
const LAST: u16 = 7;
/// Asks before all that is marked is taken apart, and does it.
const SCRAP_MARKED: u16 = 8;
const SCRAP_YES: u16 = 9;
/// By slot: the gun, and then each part.
const TURN: u16 = 100;
const EACH: u16 = 5;
/// By place in the stash.
const WEAR: u16 = 200;
const SCRAPS: u16 = 300;
/// By rarity, and by skill.
const OPEN: u16 = 500;
const LEARN: u16 = 600;
const LEARN_YES: u16 = 700;
/// By place on the counter.
const BUY: u16 = 800;
const BUY_YES: u16 = 900;

const MONEY: Vec3 = Vec3::new(1.0, 0.80, 0.35);

/// What cannot be taken back.
const DANGER: Vec3 = Vec3::new(1.0, 0.38, 0.32);

fn accent() -> Vec3 {
    crate::GAME.accent
}
fn magazines(n: u32) -> String {
    if n == 1 { "1 MAGAZINE".into() } else { format!("{n} MAGAZINES") }
}
/// How many more times one gets out with something.
fn extracts(left: i32) -> String {
    if left == 1 { "1 EXTRACT".into() } else { format!("{left} EXTRACTS") }
}
fn slot_name(slot: usize) -> &'static str {
    ["PRIMARY", "SECOND PRIMARY", "SIDEARM"][slot]
}
/// The slots as they stand on a page.
const ORDER: [usize; SLOTS] = [0, 1, SIDE];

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
    let mut lines = vec![big("YOU TAKE ALONG", 20.0, accent())];
    for slot in ORDER {
        let text = match kit.arm(slot) {
            Some(arm) => pair(gun(arm.gun).name, kit.left(slot).map_or("NEVER WEARS OUT".into(), extracts)).color(arm.rarity.color()),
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
fn last_time(kit: &Kit) -> Vec<Line> {
    let mut lines = vec![big("LAST TIME YOU HAD", 20.0, accent())];
    let Some(last) = &kit.last else {
        lines.push(line("NOTHING YET. GO ON A TRIP FIRST."));
        return lines;
    };
    for slot in ORDER {
        let Some(had) = last.slots[slot] else { continue };
        let rarity = had.from_bag.map_or(Rarity::Common, |f| f.0);
        lines.push(line(gun(had.gun).name).color(rarity.color()));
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

pub fn brief(world: &World) -> Vec<Line> {
    let mut lines = wearing(world.resource::<Kit>());
    lines.extend([
        gap(),
        big("THE CITY", 20.0, accent()),
        line(format!("THE GOAL: FIVE DISTRICTS IN, THE KINGPIN RUNS IT ALL. GET THERE AND TAKE THEM OUT. DEEPEST SO FAR: DISTRICT {}.", world.resource::<Profile>().get("deepest").max(1))),
        gap(),
        line("EACH DISTRICT HAS A JOB. IT PAYS WITH A GOOD STASH BAG AND A VAN KEY. A KEY MAY ALSO TURN UP WHILE YOU SEARCH."),
        gap(),
        line("WITH A KEY, A VAN TAKES YOU TO THE NEXT DISTRICT OR HOME, AS YOU LIKE. FURTHER IN: WORSE GANGS, BETTER LOOT, AND A ROAD TO FIGHT THROUGH. EITHER WAY ALL YOUR STASH BAGS GO TO THE HIDEOUT, AND ARE SAFE. A SEWER ONLY LEADS HOME, AND WANTS NO KEY."),
        gap(),
        line("THE GUARDED VAULT ALWAYS HOLDS RARE BAGS OR BETTER. CUT ITS DOOR OPEN, OR BLOW IT OPEN."),
        gap(),
        line("GUN CASES, SAFES AND CASH MACHINES ARE LOCKED: EACH NEEDS ITS OWN SKILL, AND IS WORTH IT."),
        gap(),
        line("SOME DISTRICTS BELONG TO THE DEAD. THEY CRAWL OUT OF NESTS INSIDE HOUSES (N ON THE MAP), UNTIL YOU GO IN AND DESTROY THOSE. EACH BITE RAISES YOUR INFECTION, AND ONLY A CURE TAKES IT AWAY. AT 100% YOU TURN INTO ONE OF THEM. KNOCK A TURNED FRIEND DOWN AND GIVE THEM A CURE: THEY RETURN WITH ALL THEY HAD."),
        gap(),
        line("IF YOU DIE YOU KEEP YOUR XP, BUT LOSE YOUR BAGS, YOUR CASH AND ALL THAT CAME OUT OF ONE AND WAS IN YOUR HANDS. EACH DISTRICT IS CLOSED AFTER 15 MINUTES."),
        gap(),
        line("GUNS AND PARTS FROM BAGS LAST FOR A NUMBER OF EXTRACTS: COMMON 6, UNCOMMON 5, RARE 4, LEGENDARY 3, GOLD EXOTIC 2. DRIVING ON TO THE NEXT DISTRICT DOES NOT COUNT."),
    ]);
    if world.resource::<Room>().online() {
        lines.extend([gap(), line(if world.resource::<Rules>().free { "EVERYONE FOR THEMSELVES: YOU START APART, AND YOU CAN SHOOT EACH OTHER." } else { "TOGETHER: WHO GOES DOWN CAN BE HELPED UP AGAIN BY A FRIEND." })]);
    }
    lines
}

/// All about one thing out of a bag.
fn about(kit: &Kit, thing: Thing, slot: Option<usize>) -> Vec<Line> {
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

fn numbers(arm: &crate::items::Arm) -> Vec<Line> {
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
                Item::new("WHAT YOU TAKE ALONG", Act::Go(Page::Game(LOADOUT))),
                take_last(kit),
                Item::new("STASH", Act::Go(Page::Game(THINGS))).value(format!("{} OF {STASH}", STASH - kit.room())),
                Item::new("SCRAP", Act::Go(Page::Game(SCRAP))).value(if kit.ammo > 0 { magazines(kit.ammo) } else { String::new() }),
                Item::new("SHOP", Act::Go(Page::Game(SHOP))).value(format!("${}", kit.cash)),
                Item::new("SKILLS", Act::Go(Page::Game(SKILLS))).value(if kit.points() > 0 { format!("{} POINTS", kit.points()) } else { String::new() }),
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
                v.items.push(Item::new(item.name(), Act::Own(BUY + i as u16)).value(if sold { "SOLD".into() } else { format!("${}", price(item)) }).color(item.rarity.color()).lock(sold || kit.cash < price(item)));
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
                v.items.push(Item::new("WHAT YOU TAKE ALONG", Act::Go(Page::Game(LOADOUT))));
            }
        }
        LOADOUT => {
            (v.title, v.sub) = ("WHAT YOU TAKE ALONG".into(), "LEFT AND RIGHT CHOOSE WHAT IS IN EACH PLACE. +2: TWO MORE YOU HAVE NOT PUT ON".into());
            for slot in ORDER {
                if !kit.opens(slot) {
                    v.items.push(Item::new(slot_name(slot), Act::None).value(if slot == SIDE { "NEEDS ENCUMBRANCE 1" } else { "NEEDS ENCUMBRANCE 5" }).lock(true));
                    continue;
                }
                let (text, color) = kit.arm(slot).map_or(("EMPTY", Vec3::splat(0.4)), |arm| (gun(arm.gun).name, arm.rarity.color()));
                v.items.push(Item::new(slot_name(slot), Act::Own(TURN + slot as u16 * EACH)).turns(text).color(color));
                if kit.arm(slot).is_none() {
                    continue;
                }
                for part in Part::ALL {
                    let item = kit.parts[slot][part as usize].and_then(|p| kit.item(p));
                    let (many, spare) = (kit.part_choices(slot, part).len() - 1, kit.spare(part));
                    let mut i = Item::new(format!("   {}", part.title()), Act::Own(TURN + slot as u16 * EACH + 1 + part as u16)).turns(item.map_or(if many == 0 { "YOU HAVE NONE" } else { "NOTHING" }, |i| i.name())).lock(many == 0).more(if spare > 0 { format!("+{spare}") } else { String::new() });
                    if let Some(item) = item {
                        i = i.color(item.rarity.color());
                    }
                    v.items.push(i);
                }
            }
            let keys = if kit.keys == 0 { "YOU HAVE NONE".to_string() } else if kit.takes_keys() == 0 { "ALL STAY HERE".into() } else { format!("TAKE {}", kit.takes_keys()) };
            v.items.push(Item::new(format!("VAN KEYS   {} HERE", kit.keys), Act::Own(KEY)).turns(keys).color(crate::scene::NEXT_ONE).lock(kit.keys == 0));
            v.items.push(take_last(kit));
            // What is under the cursor.
            if v.items.get(cursor).is_some_and(|i| i.act == Act::Own(KEY)) {
                v.side = vec![big("VAN KEYS", 24.0, crate::scene::NEXT_ONE), pair("AT HOME", kit.keys.to_string()), line(format!("UP TO {} GO INTO YOUR POCKET. WITH ONE THERE ANY VAN TAKES YOU ON OR HOME, FROM THE FIRST MINUTE.", crate::kit::KEYS_ALONG)), gap(), line("EACH DRIVE TO THE NEXT DISTRICT USES ONE UP. GET OUT AND THE OTHERS COME BACK HERE. DIE AND ALL YOU HAD WITH YOU ARE GONE.")];
            } else if v.items.get(cursor).is_some_and(|i| i.act == Act::Own(LAST)) {
                v.side = last_time(kit);
            } else if let Some(Act::Own(n)) = v.items.get(cursor).map(|i| i.act).filter(|a| matches!(a, Act::Own(TURN..WEAR))) {
                let (slot, part) = ((n - TURN) / EACH, (n - TURN) % EACH);
                let slot = slot as usize;
                let place = if part == 0 { if let Some(Pick::Stash(p)) = kit.slots[slot] { Some(p) } else { None } } else { kit.parts[slot][part as usize - 1] };
                v.side = match (place.and_then(|p| kit.item(p)), kit.arm(slot)) {
                    (Some(item), _) => about(kit, item, Some(slot)),
                    (None, Some(arm)) if part == 0 => {
                        let mut lines = vec![big(gun(arm.gun).name, 24.0, arm.rarity.color()), line("A PLAIN ONE. IT NEVER WEARS OUT, AND YOU ALWAYS GET ANOTHER.")];
                        lines.extend(numbers(&arm));
                        lines
                    }
                    (None, _) if part > 0 => vec![big(Part::ALL[part as usize - 1].title(), 24.0, accent()), line(Part::ALL[part as usize - 1].about())],
                    _ => vec![line("NOTHING HERE")],
                };
            }
        }
        THINGS | SCRAP => {
            let scraps = which == SCRAP;
            v.title = if scraps { "SCRAP" } else { "STASH" }.into();
            v.sub = if scraps { format!("MARK AS MANY AS YOU LIKE, THEN SCRAP THEM TOGETHER. YOU HAVE ${} AND {}", kit.cash, magazines(kit.ammo)) } else { format!("{} OF {STASH}. CHOOSE SOMETHING TO WEAR IT, OR TO TAKE IT OFF", STASH - kit.room()) };
            let mut places: Vec<usize> = (0..STASH).filter(|p| kit.item(*p).is_some()).collect();
            // Guns first, and the best of them.
            places.sort_by_key(|p| kit.item(*p).map(|i| (matches!(i.what, What::Part(_)), std::cmp::Reverse(i.rarity), i.name())));
            let marked = kit.all_marked();
            let (dollars, mags) = kit.marked_brings();
            // (On top, where it is at hand however long the list is.)
            let above = (scraps && !places.is_empty()) as usize;
            if above > 0 {
                v.items.push(Item::new(format!("SCRAP ALL MARKED   {}", marked.len()), Act::Own(SCRAP_MARKED)).value(if marked.is_empty() { "MARK SOMETHING FIRST".into() } else { format!("${dollars}") }).color(MONEY).lock(marked.is_empty()));
            }
            for p in &places {
                let Some(item) = kit.item(*p) else { continue };
                let worn = kit.worn_at(*p);
                v.items.push(Item::new(item.name(), Act::Own(if scraps { SCRAPS } else { WEAR } + *p as u16)).value(format!("{}{}{}", if scraps && kit.marked[*p] { "MARKED   " } else { "" }, if worn.is_some() { "WORN   " } else { "" }, if scraps { format!("${}", scrap(&item).0) } else { extracts(item.left) })).color(item.rarity.color()).mark(if scraps { kit.marked[*p] } else { worn.is_some() }));
            }
            if above > 0 && cursor == 0 {
                const MOST_LINES: usize = 9;
                v.side = vec![big("MARKED", 24.0, accent()), pair("THEY BRING", format!("${dollars} AND {}", magazines(mags))).color(MONEY), gap()];
                v.side.extend(marked.iter().take(MOST_LINES).filter_map(|p| kit.item(*p)).map(|i| line(i.name()).color(i.rarity.color())));
                if marked.len() > MOST_LINES {
                    v.side.push(line(format!("AND {} MORE", marked.len() - MOST_LINES)));
                }
            } else if let Some(p) = places.get(cursor.wrapping_sub(above)) {
                v.side = kit.item(*p).map(|i| about(kit, i, kit.worn_at(*p))).unwrap_or_default();
                if let Some(item) = kit.item(*p).filter(|_| scraps) {
                    let (dollars, mags) = scrap(&item);
                    v.side.splice(2..2, [pair("SCRAP BRINGS", format!("${dollars} AND {}", magazines(mags))).color(MONEY), gap()]);
                }
            }
            if places.is_empty() {
                v.items.push(Item::new("NOTHING YET", Act::Back));
                v.side = vec![line("OPEN A STASH BAG FIRST.")];
            } else if !scraps {
                v.items.push(Item::new("SCRAP SOMETHING", Act::Go(Page::Game(SCRAP))));
            }
        }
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
    side.push(pair(if out { "XP, WITH 40% FOR GETTING OUT" } else { "XP" }, format!("+{}", last.xp)));
    if last.cash > 0 {
        side.push(pair("CASH", if out { format!("+${}", last.cash) } else { format!("${} LOST", last.cash) }).color(MONEY));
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
    let mut note = None;
    let mut sure = None;
    let mut kit = world.resource_mut::<Kit>();
    match what {
        RESPEC => sure = Some(("TAKE ALL SKILL POINTS BACK?".to_string(), "EVERY SKILL STARTS FROM NOTHING. GUNS YOU CAN NO LONGER CARRY STAY AT HOME".to_string(), RESPEC_YES)),
        RESPEC_YES => kit.respec(),
        RESET => {
            let about = format!("LEVEL {}, SKILLS, CASH, {} THINGS IN THE STASH, {} STASH BAGS, VAN KEYS AND YOUR RECORDS ARE GONE FOR GOOD. SETTINGS STAY", kit.level, STASH - kit.room(), kit.bags.iter().sum::<u32>());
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
        TURN..WEAR => {
            let (slot, part) = (((what - TURN) / EACH) as usize, (what - TURN) % EACH);
            if slot < SLOTS {
                let by = if by == 0 { 1 } else { by };
                if part == 0 { kit.turn(slot, by) } else { kit.turn_part(slot, Part::ALL[part as usize - 1], by) }
            }
        }
        WEAR..SCRAPS => {
            if !kit.wear((what - WEAR) as usize) {
                note = Some("NO PLACE FOR IT YET. ENCUMBRANCE HELPS".to_string());
            }
        }
        SCRAPS..OPEN => {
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
            Ok(item) => sure = Some((format!("BUY {} FOR ${}?", item.name(), price(&item)), format!("{}. ${} ARE LEFT AFTER THAT", item.rarity.name(), kit.cash - price(&item)), what - BUY + BUY_YES)),
            Err(why) => note = Some(why),
        },
        BUY_YES.. => {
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
        w.insert_resource(Kit { level: 5, ..default() });
        w.insert_resource(Profile::default());
        w.init_resource::<Shell>();
        let skill = Skill::Stamina;
        act(&mut w, LEARN + skill as u16, 0);
        assert!(w.resource::<Kit>().points() == 5 && w.resource::<Shell>().page() == Some(Page::Sure));
        act(&mut w, LEARN_YES + skill as u16, 0);
        assert!(w.resource::<Kit>().points() == 4 && w.resource::<Kit>().skills[skill as usize] == 1);
    }

    /// What fell to pieces is said once, by name; so is what will the next time.
    #[test]
    fn what_is_ruined_is_shown() {
        use crate::items::RIFLE;
        let mut kit = Kit::default();
        kit.stash[0] = Some(Thing { left: 1, ..Thing::new(What::Gun(RIFLE), Rarity::Exotic) });
        kit.stash[1] = Some(Thing { left: 2, ..Thing::new(What::Part(Part::ALL[0]), Rarity::Rare) });
        assert!(kit.wear(0) && kit.wear(1));
        let out = kit.settle(&crate::kit::Haul { alive: true, bags: vec![], xp: 0, brought_keys: 0, keys: 0, cash: 0, ammo: 0 });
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
        let one = scrap(&kit.item(0).unwrap());
        let mut w = World::new();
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
