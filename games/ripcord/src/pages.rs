//! The pages of the game: the first top, the bag, people, shops, packs and what a battle brought.

use crate::{
    arenas::{ARENAS, OWNABLE},
    battle::Kind,
    city::{self, Shop},
    folk::{self, DISTRICTS, EACH, HOMES, Side},
    kit::{Build, MOST_LEVEL, RANKS, TALENT_LIST, TALENTS, TRICKS, grown},
    parts::{self, Id, SLOTS, STAT_NAMES, Slot},
    purse::{self, BOUNTIES, PACKS, STARTERS, TOP_LEVEL},
    rules::{Rare, Rule, Tribe},
    story::{self, CHAPTERS},
    town::{Near, Say, Town, take},
};
use oz_arcade::{controls::Menu, prelude::*, shell::TAB_ACT};
use oz_core::rng::Rng;

pub const START: u8 = 0;
pub const BAG: u8 = 1;
pub const PICK: u8 = 2;
pub const TALK: u8 = 3;
pub const RESULT: u8 = 4;
pub const PACK_SHOP: u8 = 5;
pub const REVEAL: u8 = 6;
pub const PARTS: u8 = 7;
pub const DISH_SHOP: u8 = 8;
pub const BENCH: u8 = 9;
pub const GIVE: u8 = 10;
pub const CAFE: u8 = 11;
pub const TALE: u8 = 12;

/// What the entries do. (Those that come in numbers begin at a round one.)
const STARTER: u16 = 10;
const SLOT: u16 = 20;
const TOP: u16 = 30;
const ALBUM: u16 = 31;
const FORGET: u16 = 32;
const PLAY: u16 = 33;
const DISH: u16 = 34;
const NEXT: u16 = 35;
const MELT: u16 = 36;
const TRIBE: u16 = 37;
const GIVING: u16 = 38;
const AGAIN: u16 = 39;
const PRIZE: u16 = 40;
const ON: u16 = 50;
const DRINK: u16 = 60;
const TALENT: u16 = 100;
const TRICK: u16 = 120;
const ARENA: u16 = 140;
const PACK: u16 = 180;
const WITH: u16 = 200;
const FIT: u16 = 10_000;
const BETTER: u16 = 20_000;
const BUY: u16 = 30_000;
const HAND: u16 = 40_000;

const TABS: [&str; 7] = ["TOP", "ALBUM", "TALENTS", "TRICKS", "DISHES", "TASKS", "STORY"];
const GOLD: Vec3 = Vec3::new(1.0, 0.78, 0.3);
const GREY: Vec3 = Vec3::splat(0.6);
const GOOD: Vec3 = Vec3::new(0.45, 1.0, 0.5);

/// Where one is in these pages.
#[derive(Resource, Default)]
pub struct Pages {
    pub tab: usize,
    slot: usize,
    tribe: usize,
    /// What came out of a pack, and which of it is on show.
    pub pack: Vec<(Id, bool)>,
    pub shown: usize,
    /// Seconds since the one on show came up.
    pub age: f32,
    /// Which pack it was, for the picture.
    pub of: usize,
}

impl Pages {
    pub fn on_show(&self) -> Option<Id> {
        self.pack.get(self.shown).map(|p| p.0)
    }
    /// The part under the cursor where one is chosen.
    pub fn under(&self, p: &Profile, at: usize) -> Option<Id> {
        purse::owned(p, Slot::ALL[self.slot]).get(at).copied()
    }
}

// ---- Words -----------------------------------------------------------------------------------------

/// All there is to say about a part, as good as it is at this level.
pub fn about(id: Id, level: u8) -> Vec<Line> {
    let p = id.part();
    let mut out = vec![big(p.name, 22.0, p.rare.color()), line(format!("{}  {}  {}", p.rare.name(), p.tribe.name(), id.slot().name())).size(14.0).color(p.tribe.color().lerp(Vec3::ONE, 0.35))];
    let stats: Vec<String> = p.stats.iter().zip(STAT_NAMES).filter(|(s, _)| **s != 0).map(|(s, name)| format!("{name} {:+.1}", *s as f32 * if *s > 0 { grown(level) } else { 1.0 }).replace(".0", "")).collect();
    if !stats.is_empty() {
        out.push(line(stats.join("   ")).size(15.0));
    }
    out.extend(p.rules.iter().map(|r| line(Rule { then: r.then.times(grown(level)), ..*r }.told()).size(15.0).color(GOLD)));
    out.extend(p.twists.iter().map(|t| line(t.told()).size(15.0).color(GOOD)));
    out
}

fn numbers(b: &Build, was: Option<&Build>) -> Vec<Line> {
    let old = was.map(Build::stats);
    b.stats()
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let d = old.map_or(0.0, |o| s - o[i]);
            let (text, ink) = if d.abs() < 0.05 { (format!("{s:.0}"), Vec3::ONE) } else { (format!("{s:.0}   {d:+.0}"), if d > 0.0 { GOOD } else { Vec3::new(1.0, 0.4, 0.35) }) };
            pair(STAT_NAMES[i], text).size(15.0).color(ink)
        })
        .collect()
}

/// What families are awake in a top, and what is missing for the next.
fn families(b: &Build) -> Vec<Line> {
    let mut out = Vec::new();
    for tribe in Tribe::ALL {
        let n = b.tribe(tribe);
        for (need, gift) in [3, 5].into_iter().zip(tribe.gifts()) {
            if n >= need {
                out.push(line(format!("{need} {}: {}", tribe.name(), gift.told())).size(14.0).color(tribe.color().lerp(Vec3::ONE, 0.3)));
            } else if n + 1 == need {
                out.push(line(format!("{n} OF {need} {}: {}", tribe.name(), gift.told())).size(14.0).color(GREY));
            }
        }
    }
    out
}

fn money(p: &Profile) -> String {
    format!("{} COINS     {} SCRAP", purse::coins(p), purse::scrap(p))
}

pub fn setup(_: &World) -> Vec<Item<Act>> {
    Vec::new()
}

pub fn brief(world: &World) -> Vec<Line> {
    let p = world.resource::<Profile>();
    let accent = oz_arcade::game::game().accent;
    let mut out = vec![big("WHIRL CITY", 24.0, accent), line("IN THIS TOWN TOPS DECIDE EVERYTHING, AND OVERWIND IS BUYING THE DISHES. WALK ABOUT, PLAY ITS PEOPLE, TAKE THEIR PARTS, MAKE A NAME."), gap()];
    if purse::begun(p) {
        let (level, xp) = purse::level(p);
        out.extend([pair("CHAPTER", CHAPTERS[story::now(p)].name), pair("THEY CALL YOU", purse::RANKS[purse::rank(p)].0), pair("LEVEL", level.to_string()), bar(if level < TOP_LEVEL { xp as f32 / purse::step(level) as f32 } else { 1.0 }, accent), pair("COINS", purse::coins(p).to_string()), pair("PARTS", format!("{} OF {}", purse::known(p), parts::count())), pair("BADGES", format!("{} OF {DISTRICTS}", purse::badges(p))), pair("PEOPLE BEATEN", format!("{} OF {}", purse::people(p), folk::FOLK)), pair("BATTLES WON", format!("{} OF {}", p.get("wins"), p.get("fights")))]);
    } else {
        out.push(line("YOU ARE NEW HERE. YOUR FIRST TOP IS ON THE HOUSE."));
    }
    out
}

// ---- Pages -----------------------------------------------------------------------------------------

pub fn page(world: &World, n: u8) -> View<Act> {
    let accent = oz_arcade::game::game().accent;
    let (p, r, s, at) = (world.resource::<Profile>(), world.resource::<Town>(), world.resource::<Pages>(), world.resource::<Shell>().cursor());
    let own = |label: &str, n: u16| Item::new(label, Act::Own(n));
    let mut v = View::new("", accent);
    match n {
        START => {
            v.title = "YOUR FIRST TOP".into();
            v.sub = "ALL THREE CAN WIN. TAKE THE ONE THAT SOUNDS LIKE YOU".into();
            v.clear = true;
            v.items = STARTERS.iter().enumerate().map(|(i, s)| own(s.0, STARTER + i as u16).value(["ATTACK", "GUARD", "STAMINA"][i])).collect();
            let (name, about, places) = STARTERS[at.min(2)];
            let b = Build::of(places);
            v.side = vec![big(name, 24.0, accent), line(about), gap()];
            v.side.extend(numbers(&b, None));
            v.side.push(gap());
            v.side.extend(b.parts.iter().flat_map(|id| id.part().rules.iter().map(|r| line(format!("{}: {}", id.part().name, r.told())).size(13.0).color(GOLD))));
            v.low = true;
        }
        BAG => {
            v.title = "THE BAG".into();
            v.sub = money(p);
            v.tabs = TABS.iter().enumerate().map(|(i, t)| (t.to_string(), i == s.tab)).collect();
            v.turners = world.resource::<Menu>().turners();
            bag(&mut v, p, s, at);
        }
        PICK => {
            let slot = Slot::ALL[s.slot];
            v.title = slot.name().into();
            v.sub = slot.about().into();
            v.clear = true;
            let now = purse::build(p);
            let all = purse::owned(p, slot);
            v.items = all.iter().map(|id| part_row(p, *id, FIT).mark(now.part(slot) == *id)).collect();
            if let Some(id) = all.get(at) {
                let mut then = now;
                (then.parts[s.slot], then.levels[s.slot]) = (*id, purse::part_level(p, *id));
                v.side = about(*id, then.levels[s.slot]);
                v.side.push(gap());
                v.side.extend(numbers(&then, Some(&now)));
                v.side.push(gap());
                v.side.extend(families(&then));
            }
        }
        TALK => talk(&mut v, world, p, r),
        CAFE => {
            v.title = Shop::Cafe.name().into();
            v.sub = money(p);
            v.items = purse::DRINKS.iter().enumerate().map(|(i, d)| {
                let left = purse::left(p, d.cup);
                let known = d.lasts == 0 && (0..folk::ALLEYS).all(|k| purse::court(p, k));
                let value = if left > 0 { format!("WARM FOR {left} MORE") } else if known { "NOTHING NEW".into() } else { format!("{} COINS", d.price) };
                own(d.name, DRINK + i as u16).value(value).lock(left > 0 || known || purse::coins(p) < d.price)
            }).collect();
            v.items.push(Item::new("THANKS, THAT IS ALL", Act::Back));
            if let Some(d) = purse::DRINKS.get(at) {
                v.side = vec![big(d.name, 22.0, accent), line(d.about), gap()];
            }
            let k = (city::epoch() as usize * 3) % folk::CHATTER.len();
            v.side.extend([line("HEARD AT THE NEXT TABLE:").size(14.0).color(GREY), line(format!("\"{}\"", folk::CHATTER[k])).size(15.0), line(format!("\"{}\"", folk::CHATTER[(k + 11) % folk::CHATTER.len()])).size(15.0)]);
        }
        TALE => {
            let c = &CHAPTERS[story::now(p)];
            v.clear = true;
            v.low = true;
            v.title = c.name.into();
            v.sub = format!("{} TELLS YOU", folk::person(c.who).name);
            v.items = vec![own("GO ON", ON)];
            v.side = c.told.iter().flat_map(|t| [line(*t).size(16.0), gap()]).collect();
            v.side.push(line(c.todo).size(17.0).color(GOLD));
        }
        RESULT => result(&mut v, p, r, at),
        PACK_SHOP => {
            v.title = Shop::Packs.name().into();
            v.sub = money(p);
            v.items = PACKS.iter().enumerate().map(|(i, k)| {
                let free = purse::free_packs(p, i);
                own(k.name, PACK + i as u16).value(if free > 0 { format!("YOU HAVE {free}") } else { format!("{} COINS", k.price) }).lock(free == 0 && purse::coins(p) < k.price).mark(free > 0)
            }).collect();
            v.items.push(own("TRIBE", TRIBE).turns(Tribe::ALL[s.tribe].name()).color(Tribe::ALL[s.tribe].color()));
            let k = &PACKS[if at < PACKS.len() { at } else { 1 }];
            v.side = vec![big(k.name, 22.0, accent), line(k.about), gap()];
            v.side.extend(Rare::ALL.into_iter().zip(k.odds).filter(|(_, o)| *o > 0).map(|(r, o)| pair(r.name(), format!("{:.1}%", o as f32 / 10.0)).size(16.0).color(r.color())));
            v.side.extend([gap(), line("THE CHANCE OF EACH PART.").size(14.0).color(GREY), line(format!("SOMETHING EPIC OR BETTER WITHIN {} PACKS, FOR CERTAIN.", purse::dry(p))).size(14.0).color(GOLD), line("ONLY WHAT YOU WIN IN THE TOWN PAYS HERE.").size(14.0).color(GREY)]);
        }
        REVEAL => {
            v.clear = true;
            v.low = true;
            v.title = PACKS[s.of % PACKS.len()].name.into();
            v.items = vec![own(if s.shown + 1 < s.pack.len() { "NEXT" } else { "DONE" }, NEXT)];
            if let Some((id, new)) = s.pack.get(s.shown).filter(|_| s.age > 1.1) {
                v.sub = if *new { "NEW! " } else { "ONE MORE OF THESE" }.into();
                v.side = about(*id, purse::part_level(p, *id));
            } else {
                v.sub = format!("{} OF {}", s.shown + 1, s.pack.len());
            }
        }
        PARTS => {
            v.title = Shop::Parts.name().into();
            v.sub = money(p);
            let wares = purse::wares(purse::today());
            v.items = wares.iter().map(|id| {
                let price = id.part().rare.price();
                own(id.part().name, BUY + id.0).color(id.part().rare.color()).value(format!("{price} COINS")).lock(purse::coins(p) < price).mark(purse::has(p, *id) > 0)
            }).collect();
            if let Some(id) = wares.get(at) {
                v.side = about(*id, 1);
                v.side.extend([gap(), line(match purse::has(p, *id) { 0 => "YOU DO NOT HAVE THIS ONE.".into(), n => format!("YOU HAVE {n}.") }).size(14.0).color(GREY)]);
            }
            v.side.push(line("OTHER PARTS EVERY DAY.").size(14.0).color(GREY));
        }
        DISH_SHOP => {
            v.title = Shop::Arenas.name().into();
            v.sub = money(p);
            v.items = (0..OWNABLE as u8).map(|n| {
                let have = purse::has_arena(p, n);
                let price = purse::arena_price(n);
                arena_row(n, ARENA).value(if have { "YOURS".into() } else { format!("{price} COINS") }).lock(!have && purse::coins(p) < price)
            }).collect();
            v.side = about_arena(at as u8);
        }
        BENCH => {
            v.title = Shop::Bench.name().into();
            v.sub = money(p);
            let list = bench(p);
            v.items = vec![own("MELT ALL SPARE PARTS", MELT).value(format!("+{} SCRAP", purse::spares(p))).lock(purse::spares(p) == 0)];
            v.items.extend(list.iter().map(|id| {
                let cost = purse::upgrade_cost(p, *id);
                own(id.part().name, BETTER + id.0).color(id.part().rare.color()).value(cost.map_or("AS GOOD AS IT GETS".into(), |c| format!("LV {}   {c} SCRAP", purse::part_level(p, *id)))).lock(cost.is_none_or(|c| purse::scrap(p) < c))
            }));
            match at.checked_sub(1).and_then(|i| list.get(i)) {
                Some(id) => {
                    let level = purse::part_level(p, *id);
                    v.side = about(*id, level);
                    if level < MOST_LEVEL {
                        v.side.extend([gap(), big(format!("AT LEVEL {}", level + 1), 18.0, GOOD)]);
                        v.side.extend(about(*id, level + 1).into_iter().skip(2));
                    }
                }
                None => v.side = vec![big("SCRAP", 22.0, accent), line("PARTS YOU HAVE TWICE MELT DOWN. SCRAP MAKES THE OTHERS BETTER, UP TO LEVEL 5: MORE OF WHAT THEY GIVE AND DO.")],
            }
        }
        _ => {
            v.title = "GIVE A SPARE PART".into();
            v.sub = "WHAT YOU HAVE TWICE".into();
            let all = spare(p);
            v.items = all.iter().map(|id| part_row(p, *id, HAND)).collect();
            if all.is_empty() {
                v.items.push(Item::new("YOU HAVE NOTHING TWICE", Act::Back));
            }
            if let Some(id) = all.get(at) {
                v.side = about(*id, 1);
            }
        }
    }
    v
}

fn spare(p: &Profile) -> Vec<Id> {
    Slot::ALL.into_iter().flat_map(|s| purse::owned(p, s)).filter(|id| purse::has(p, *id) > 1).collect()
}

/// What can be worked on: what is in the top first, then all the rest.
fn bench(p: &Profile) -> Vec<Id> {
    let mut out = purse::build(p).parts.to_vec();
    let mut rest: Vec<Id> = parts::all().filter(|id| purse::has(p, *id) > 0 && !out.contains(id)).collect();
    rest.sort_by_key(|id| (std::cmp::Reverse(id.part().rare), id.0));
    out.extend(rest);
    out
}

fn part_row(p: &Profile, id: Id, act: u16) -> Item<Act> {
    let new = p.get(&format!("new{}", id.0)) > 0;
    let level = purse::part_level(p, id);
    let n = purse::has(p, id);
    let mut value = if new { "NEW   ".to_string() } else { String::new() };
    if level > 1 {
        value += &format!("LV {level}   ");
    }
    if n > 1 {
        value += &format!("X{n}   ");
    }
    Item::new(id.part().name, Act::Own(act + id.0)).color(id.part().rare.color()).value(value + id.part().tribe.name())
}

fn arena_row(n: u8, act: u16) -> Item<Act> {
    let a = &ARENAS[n as usize];
    Item::new(a.name, Act::Own(act + n as u16)).color(a.rare.color())
}

fn about_arena(n: u8) -> Vec<Line> {
    let a = &ARENAS[(n as usize).min(OWNABLE - 1)];
    vec![big(a.name, 22.0, a.rare.color()), line(a.rare.name()).size(14.0).color(a.rare.color()), line(a.about), gap(), pair("ACROSS", format!("{:.1} M", a.radius * 2.0)), pair("GATES", a.gates.len().to_string()), pair("SLOPE", if a.pull > 2.0 { "STEEP" } else if a.pull > 1.0 { "GENTLE" } else { "FLAT" })]
}

fn bag(v: &mut View<Act>, p: &Profile, s: &Pages, at: usize) {
    let own = |label: &str, n: u16| Item::new(label, Act::Own(n));
    let accent = v.accent;
    match s.tab {
        0 => {
            v.clear = true;
            let b = purse::build(p);
            v.items = vec![own("TOP", TOP).turns(format!("{} OF {}", purse::chosen(p) + 1, purse::TOPS))];
            v.items.extend(Slot::ALL.map(|slot| {
                let id = b.part(slot);
                own(slot.name(), SLOT + slot as u16).turns(id.part().name).color(id.part().rare.color())
            }));
            if (1..=SLOTS).contains(&at) {
                v.side = about(b.parts[at - 1], b.levels[at - 1]);
                v.side.push(gap());
            } else {
                v.side = vec![big("THIS TOP", 22.0, accent)];
            }
            v.side.extend(numbers(&b, None));
            v.side.push(gap());
            v.side.extend(families(&b));
            v.side.push(line("THREE PARTS OF ONE TRIBE WAKE SOMETHING, FIVE WAKE MORE.").size(13.0).color(GREY));
        }
        1 => {
            let slot = Slot::ALL[s.slot];
            v.items = vec![own("SLOT", ALBUM).turns(slot.name())];
            let all: Vec<Id> = parts::of_slot(slot).collect();
            v.items.extend(all.iter().map(|id| {
                let part = id.part();
                let have = purse::has(p, *id) > 0;
                Item::new(if have { part.name } else { "? ? ?" }, Act::None).color(if have { part.rare.color() } else { part.rare.color() * 0.25 }).value(if have { part.tribe.name() } else { part.rare.name() }).lock(!have)
            }));
            match at.checked_sub(1).and_then(|i| all.get(i)) {
                Some(id) if purse::has(p, *id) > 0 => v.side = about(*id, purse::part_level(p, *id)),
                Some(id) => v.side = vec![big("? ? ?", 22.0, GREY), line(format!("{} {}. SOMEBODY IN TOWN HAS IT, OR A PACK.", id.part().rare.name(), id.part().tribe.name()))],
                None => {
                    v.side = vec![big("EVERY PART THERE IS", 22.0, accent), pair("YOU HAVE", format!("{} OF {}", purse::known(p), parts::count())), gap()];
                    v.side.extend(Rare::ALL.map(|r| {
                        let of = |own: bool| parts::all().filter(|id| id.part().rare == r && (!own || purse::has(p, *id) > 0)).count();
                        pair(r.name(), format!("{} OF {}", of(true), of(false))).color(r.color())
                    }));
                }
            }
        }
        2 => {
            let has = purse::talents(p);
            let left = purse::points_left(p);
            v.items = (0..TALENTS).map(|i| own(TALENT_LIST[i].name, TALENT + i as u16).value(format!("{} OF {RANKS}", has[i])).lock(left < 1 || has[i] >= RANKS).mark(has[i] > 0)).collect();
            v.items.push(own("TAKE ALL POINTS BACK", FORGET).lock(has == [0; TALENTS]));
            let (level, xp) = purse::level(p);
            v.side = vec![big(format!("LEVEL {level}"), 22.0, accent), bar(if level < TOP_LEVEL { xp as f32 / purse::step(level) as f32 } else { 1.0 }, accent), pair("POINTS TO SPEND", left.to_string()).color(if left > 0 { GOOD } else { GREY }), gap()];
            if let Some(t) = TALENT_LIST.get(at) {
                v.side.extend([big(t.name, 20.0, GOLD), line(format!("{}, EACH TIME.", t.about))]);
            }
            v.side.extend([gap(), line("EVERY LEVEL BRINGS A POINT AND A PACK.").size(14.0).color(GREY)]);
        }
        3 => {
            let (level, now) = (purse::level(p).0, purse::trick(p));
            v.items = TRICKS.iter().enumerate().map(|(i, t)| own(t.name, TRICK + i as u16).value(if t.level > level { format!("LEVEL {}", t.level) } else if i == now as usize { "YOURS".into() } else { String::new() }).lock(t.level > level).mark(i == now as usize)).collect();
            if let Some(t) = TRICKS.get(at) {
                v.side = vec![big(t.name, 22.0, accent), pair("COSTS", format!("{:.0} CHARGE", t.cost)), gap()];
                v.side.extend(t.does.iter().map(|e| line(e.told()).color(GOLD)));
            }
            v.side.extend([gap(), line("A SMALL MOVE OF YOUR OWN, WHATEVER TOP YOU PLAY. IT TAKES CHARGE FROM YOUR SPECIAL.").size(14.0).color(GREY)]);
        }
        4 => {
            let now = purse::my_arena(p);
            v.items = (0..OWNABLE as u8).map(|n| arena_row(n, ARENA).value(if n == now { "LAID OUT" } else if purse::has_arena(p, n) { "" } else { "NOT YOURS YET" }).lock(!purse::has_arena(p, n)).mark(n == now)).collect();
            v.side = about_arena(at as u8);
            v.side.extend([gap(), line("WHOEVER ASKS FOR A BATTLE LAYS OUT THE DISH. PICK ONE THAT SUITS YOUR TOP.").size(14.0).color(GREY)]);
        }
        6 => {
            let now = story::now(p);
            v.items = (0..=now).rev().map(|n| Item::new(CHAPTERS[n].name, Act::None).value(if n == now { "NOW" } else { "DONE" }).mark(n < now)).collect();
            let c = &CHAPTERS[now - at.min(now)];
            v.side = vec![big(c.name, 22.0, accent), line(folk::person(c.who).name).size(14.0).color(GREY), gap()];
            v.side.extend(c.told.iter().map(|t| line(*t).size(15.0)));
            v.side.extend([gap(), line(c.todo).color(GOLD)]);
        }
        _ => {
            v.items = purse::bounties(p).iter().map(|(n, done)| Item::new(BOUNTIES[*n].name, Act::None).value(format!("{done} OF {}", BOUNTIES[*n].need))).collect();
            if let Some((n, done)) = purse::bounties(p).get(at) {
                let b = &BOUNTIES[*n];
                v.side = vec![big(b.name, 22.0, accent), bar(*done as f32 / b.need as f32, accent), pair("PAYS", format!("{} COINS{}", b.coins, b.pack.map_or(String::new(), |k| format!(" AND A {}", PACKS[k].name)))), gap()];
            }
            let (rank, rep) = (purse::rank(p), purse::rep(p));
            v.side.push(big(format!("THEY CALL YOU {}", purse::RANKS[rank].0), 20.0, GOLD));
            if let Some(next) = purse::RANKS.get(rank + 1) {
                v.side.push(pair(format!("UNTIL {}", next.0), format!("{rep} OF {}", next.1)).size(15.0));
            }
            v.side.push(gap());
            for d in 0..DISTRICTS {
                let (t, have) = (HOMES[d], purse::has_badge(p, d));
                let chief = folk::person((d * EACH + EACH - 1) as u8).name;
                v.side.push(pair(format!("{}: {chief}", DISTRICT_NAMES[d]), if have { "YOURS".into() } else { format!("{} OF {}", purse::beaten_in(p, d).min(purse::FOLLOWERS), purse::FOLLOWERS) }).size(15.0).color(if have { t.color().lerp(Vec3::ONE, 0.3) } else { GREY }));
            }
        }
    }
}

pub const DISTRICT_NAMES: [&str; DISTRICTS] = ["THE YARD", "HIGH TERRACE", "COLD STORE", "POWER ROW", "FOUNDRY LANE", "THE UNDERSIDE"];

fn talk(v: &mut View<Act>, world: &World, p: &Profile, r: &Town) {
    let room = world.resource::<Room>();
    let own = |label: &str, n: u16| Item::new(label, Act::Own(n));
    v.clear = true;
    v.low = true;
    let dish = own("THE DISH", DISH).turns(ARENAS[purse::my_arena(p) as usize].name);
    match r.talk {
        Some(Near::Folk(n)) => {
            let who = folk::person(n);
            let beaten = purse::beaten(p, n);
            let card = folk::card(n, beaten);
            v.title = who.name.into();
            v.sub = who.says.into();
            let no = purse::refusal(p, n).or_else(|| (p.get(&format!("rest{n}")) > city::epoch()).then(|| "I NEED A FEW MINUTES TO MEND MY TOP.".into()));
            v.items.push(own(if beaten > 0 { "PLAY AGAIN" } else { "PLAY" }, PLAY).lock(no.is_some()));
            for (id, pose) in &r.others {
                if pose.at.distance(r.me.at) < 14.0 && !r.playing(crate::battle::Who::Player(*id)) {
                    v.items.push(own(&format!("TWO AGAINST TWO WITH {}", room.name(*id)), WITH + *id as u16).lock(no.is_some()));
                }
            }
            v.items.push(dish);
            v.items.push(Item::new("NOT NOW", Act::Back));
            let title: String = if folk::side(n) == Side::Alley { format!("PLAYS IN {}. WINNING COUNTS DOUBLE FOR YOUR NAME", folk::COURTS[city::site_of(n) - city::HIDDEN]) } else if folk::side(n) == Side::Corpo { "OVERWIND. THEY PAY FIVE TIMES WHAT OTHERS DO".into() } else if n == folk::LAST { "THE LAST ONE".into() } else if folk::champion(n) { format!("CHAMPION OF {}", DISTRICT_NAMES[folk::district(n)]) } else { DISTRICT_NAMES[folk::district(n)].into() };
            v.side = vec![big(format!("LEVEL {}", card.level), 22.0, v.accent), line(title).size(15.0)];
            if let Some(no) = no {
                v.side.push(line(no).color(GOLD));
            }
            if folk::eager(n, r.t) {
                v.side.push(line("ITCHING FOR A BATTLE: HALF AS MUCH AGAIN IF YOU WIN").size(14.0).color(GOOD));
            }
            let wager = purse::wager(p, n);
            if wager > 0 {
                v.side.push(line(format!("LOSE, AND YOU PAY {wager} COINS")).size(14.0).color(Vec3::new(1.0, 0.45, 0.35)));
            }
            v.side.extend([gap(), line("AT STAKE: THREE OF THESE, YOU KEEP ONE").size(14.0).color(GREY)]);
            v.side.extend(card.build.parts.iter().map(|id| pair(id.part().name, if purse::has(p, *id) > 0 { id.part().rare.name().to_string() } else { format!("NEW   {}", id.part().rare.name()) }).size(16.0).color(id.part().rare.color())));
            if beaten > 0 {
                v.side.push(line(format!("YOU BEAT THEM {} TIME{}. THEY LEARNED FROM IT.", beaten, if beaten > 1 { "S" } else { "" })).size(14.0).color(GREY));
            }
        }
        Some(Near::Friend(id)) => {
            v.title = room.name(id);
            v.sub = "YOUR FRIEND".into();
            v.items = vec![own("PLAY AGAINST THEM", PLAY), dish, own("GIVE A SPARE PART", GIVING), Item::new("NOT NOW", Act::Back)];
            let level = r.others.iter().find(|o| o.0 == id).map_or(1, |o| o.1.level);
            v.side = vec![big(format!("LEVEL {level}"), 22.0, room.color(id)), line("NOTHING IS AT STAKE BETWEEN FRIENDS, BUT BOTH ARE PAID."), gap(), line("TO PLAY TOGETHER, STAND NEXT TO EACH OTHER AND TALK TO SOMEBODY, OR JOIN AT THE GREAT DISH ON THE PLAZA.").size(14.0).color(GREY)];
        }
        _ => v.items = vec![Item::new("GO ON", Act::Back)],
    }
}

fn result(v: &mut View<Act>, p: &Profile, r: &Town, at: usize) {
    let own = |label: &str, n: u16| Item::new(label, Act::Own(n));
    v.clear = true;
    v.low = true;
    let Some(last) = &r.last else {
        v.items = vec![Item::new("GO ON", Act::Back)];
        return;
    };
    v.title = match last.badge {
        Some(d) => format!("{} IS YOURS", DISTRICT_NAMES[d]),
        None if last.won => "YOU WIN".into(),
        None => "NOT THIS TIME".into(),
    };
    let choosing = last.won && !last.prize.is_empty() && last.taken.is_none();
    v.sub = if choosing { "TAKE ONE OF THEIR PARTS".into() } else if let Some(id) = last.taken { format!("{} IS IN YOUR BAG", id.part().name) } else if last.won { "THE STREET SAW IT".into() } else if last.lost > 0 { format!("THAT COST YOU {} COINS. YOUR PARTS STAY YOURS", last.lost) } else { "NOTHING LOST. YOUR PARTS STAY YOURS".into() };
    if choosing {
        v.items = last.prize.iter().enumerate().map(|(i, id)| own(id.part().name, PRIZE + i as u16).color(id.part().rare.color()).value(if purse::has(p, *id) > 0 { "" } else { "NEW" })).collect();
        if let Some(id) = last.prize.get(at) {
            v.side = about(*id, purse::part_level(p, *id));
            v.side.push(gap());
        }
    } else {
        v.items = vec![Item::new("GO ON", Act::Back)];
        if !last.won && matches!(last.kind, Kind::Trainer(_)) {
            v.items.push(own("AGAIN", AGAIN));
        }
        v.items.push(own("OPEN THE BAG", NEXT));
    }
    let w = &last.reward;
    v.side.extend([pair("COINS", format!("+{}", w.coins)).color(GOLD), pair("EXPERIENCE", format!("+{}", w.xp))]);
    if w.rep != 0 {
        v.side.push(pair("REPUTATION", format!("{:+}", w.rep)).color(Vec3::new(0.75, 0.6, 1.0)));
    }
    if let Some(k) = w.rank {
        v.side.push(big(format!("NOW THEY CALL YOU {}", purse::RANKS[k].0), 19.0, Vec3::new(0.8, 0.65, 1.0)));
    }
    let (level, xp) = purse::level(p);
    v.side.push(bar(if level < TOP_LEVEL { xp as f32 / purse::step(level) as f32 } else { 1.0 }, v.accent));
    if w.levels > 0 {
        v.side.push(big(format!("LEVEL {level}! A POINT FOR A TALENT"), 19.0, GOOD));
    }
    v.side.extend(w.bounties.iter().map(|b| line(format!("TASK DONE: {b}")).color(GOOD)));
    v.side.extend(w.packs.iter().map(|k| pair(PACKS[*k].name, "+1").color(GOLD)));
    if !choosing {
        let t = &last.tally;
        v.side.push(gap());
        v.side.extend([("SMASHES", t.smashes), ("PARRIES", t.parries), ("SLAMS", t.slams), ("DODGES", t.dodges), ("PERFECT RIPS", t.perfects)].into_iter().filter(|x| x.1 > 0).map(|(name, n)| pair(name, n.to_string()).size(15.0)));
    }
}

// ---- What pressing does ------------------------------------------------------------------------------

pub fn act(world: &mut World, n: u16, by: i32) {
    world.resource_scope(|world, mut shell: Mut<Shell>| {
        world.resource_scope(|world, mut p: Mut<Profile>| {
            world.resource_scope(|world, mut s: Mut<Pages>| {
                world.resource_scope(|world, mut r: Mut<Town>| {
                    let mut room = world.resource_mut::<Room>();
                    press(&mut shell, &mut p, &mut s, &mut r, &mut room, n, by);
                    p.save();
                });
            });
        });
    });
}

fn round(n: usize, by: i32, of: usize) -> usize {
    (n as i32 + if by == 0 { 1 } else { by.signum() }).rem_euclid(of as i32) as usize
}

fn press(shell: &mut Shell, p: &mut Profile, s: &mut Pages, r: &mut Town, room: &mut Room, n: u16, by: i32) {
    let page = shell.page();
    match n {
        TAB_ACT => {
            s.tab = if by.abs() > 100 { round(s.tab, by, TABS.len()) } else { (by as usize).saturating_sub(1).min(TABS.len() - 1) };
            // (A new page, so the cursor starts at its top.)
            shell.back();
            shell.go(Page::Game(BAG));
        }
        STARTER..SLOT => {
            purse::begin(p, (n - STARTER) as usize);
            shell.back();
        }
        TOP => p.set("top", round(purse::chosen(p) as usize, by, purse::TOPS as usize) as i64),
        ALBUM => s.slot = round(s.slot, by, SLOTS),
        FORGET => purse::unlearn(p),
        NEXT if page == Some(Page::Game(REVEAL)) => {
            s.age = 0.0;
            s.shown += 1;
            if s.shown >= s.pack.len() {
                s.pack.clear();
                shell.back();
            }
        }
        NEXT => {
            shell.back();
            shell.go(Page::Game(BAG));
        }
        DISH => purse::turn_arena(p, if by == 0 { 1 } else { by }),
        TRIBE => s.tribe = round(s.tribe, by, Tribe::ALL.len()),
        MELT => {
            let n = purse::melt(p);
            shell.say(format!("{n} SCRAP"));
        }
        GIVING => shell.go(Page::Game(GIVE)),
        PLAY => {
            let arena = purse::my_arena(p);
            match r.talk {
                Some(Near::Folk(foe)) => {
                    r.eager = folk::eager(foe, r.t);
                    room.say(&Say::Duel { foe, beaten: purse::beaten(p, foe).min(99) as u8, arena });
                }
                Some(Near::Friend(to)) => {
                    room.say(&Say::Ask { to, arena });
                    shell.say("ASKED. NOW THEY HAVE TO SAY YES");
                }
                _ => {}
            }
            shell.back();
        }
        AGAIN => {
            shell.back();
            if let Some(Kind::Trainer(foe)) = r.last.as_ref().map(|l| l.kind) {
                room.say(&Say::Duel { foe, beaten: purse::beaten(p, foe).min(99) as u8, arena: purse::my_arena(p) });
            }
        }
        ON => shell.back(),
        DRINK..TALENT => {
            if let Some(words) = purse::drink(p, (n - DRINK) as usize) {
                shell.say(words);
            }
        }
        PRIZE..ON => {
            if let Some(last) = &mut r.last {
                take(last, (n - PRIZE) as usize, p);
            }
        }
        SLOT..TOP => {
            let slot = (n - SLOT) as usize % SLOTS;
            if by == 0 {
                s.slot = slot;
                shell.go(Page::Game(PICK));
            } else {
                let all = purse::owned(p, Slot::ALL[slot]);
                let now = purse::build(p).parts[slot];
                if let Some(k) = all.iter().position(|id| *id == now) {
                    purse::fit(p, all[round(k, by, all.len())]);
                }
            }
        }
        TALENT..TRICK => {
            purse::learn(p, (n - TALENT) as usize % TALENTS);
        }
        TRICK..ARENA => p.set("trick", (n - TRICK) as i64),
        ARENA..PACK => {
            let k = ((n - ARENA) as usize).min(OWNABLE - 1) as u8;
            if purse::has_arena(p, k) {
                p.set("arena", k as i64);
                shell.say(format!("{} IS LAID OUT WHEN YOU PLAY", ARENAS[k as usize].name));
            } else if purse::pay(p, purse::arena_price(k)) {
                p.set(&format!("arena{k}"), 1);
                p.set("arena", k as i64);
                shell.say("YOURS. IT IS LAID OUT WHEN YOU PLAY");
            }
        }
        PACK..WITH => {
            let k = (n - PACK) as usize;
            let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
            if let Some(out) = purse::open(p, k, Some(Tribe::ALL[s.tribe]), &mut Rng::new(seed)) {
                (s.pack, s.shown, s.age, s.of) = (out, 0, 0.0, k);
                shell.go(Page::Game(REVEAL));
            }
        }
        WITH..FIT => {
            if let Some(Near::Folk(foe)) = r.talk {
                r.eager = folk::eager(foe, r.t);
                room.say(&Say::Pair { foe, beaten: purse::beaten(p, foe).min(99) as u8, with: (n - WITH) as u8, arena: purse::my_arena(p) });
                shell.back();
                shell.say("ASKED. NOW THEY HAVE TO SAY YES");
            }
        }
        FIT..BETTER => {
            let id = Id(n - FIT);
            purse::fit(p, id);
            p.set(&format!("new{}", id.0), 0);
            shell.back();
        }
        BETTER..BUY => {
            if purse::upgrade(p, Id(n - BETTER)) {
                shell.say(format!("{} IS BETTER NOW", Id(n - BETTER).part().name));
            }
        }
        BUY..HAND => {
            let id = Id(n - BUY);
            if purse::wares(purse::today()).contains(&id) && purse::buy(p, id) {
                shell.say(format!("{} IS IN YOUR BAG", id.part().name));
            }
        }
        HAND.. => {
            let id = Id(n - HAND);
            if let (Some(Near::Friend(to)), true) = (r.talk, purse::has(p, id) > 1) {
                p.set(&format!("part{}", id.0), purse::has(p, id) - 1);
                room.say(&Say::Give { to, part: id });
                shell.say(format!("{} IS THEIRS NOW", id.part().name));
            }
        }
        _ => {}
    }
}
