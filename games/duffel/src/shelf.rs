//! The stash as one looks through it: kind by kind, in some order, with a picture of everything. Scrapping
//! looks the same, and marks things instead of putting them on; so does choosing what to take along, slot by slot,
//! and putting parts on a gun.

use crate::{
    items::{Arm, Item as Thing, Kind, Part, Rarity, What, gun},
    kit::{Kit, Pick, SIDE, SLOTS, STASH, scrap},
    pages, pictures,
};
use oz_arcade::{
    controls::Menu,
    tiles::Pack,
};
use oz_arcade::prelude::*;
use std::cmp::Reverse;

/// The slots as they stand beside each other.
pub(crate) const ORDER: [usize; SLOTS] = [0, 1, SIDE];

/// How things are laid out in the stash.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Order {
    #[default]
    Rarity,
    Kind,
    Name,
    Extracts,
    Scrap,
}

impl Order {
    const ALL: [Order; 5] = [Order::Rarity, Order::Kind, Order::Name, Order::Extracts, Order::Scrap];

    fn name(self) -> &'static str {
        ["RARITY", "TYPE", "A TO Z", "EXTRACTS", "VALUE"][self as usize]
    }
}

/// What one looks at: all of it, one kind, or the stash bags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    All,
    Of(Kind),
    Bags,
}

/// What somebody looks through it for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aim {
    Look,
    Scrap,
    /// To put a gun into one slot.
    Along,
    /// To put parts on the gun that is in it.
    Modify,
}

impl Aim {
    /// On this page.
    pub fn of(page: u8) -> Self {
        match page {
            pages::SCRAP => Aim::Scrap,
            pages::LOADOUT => Aim::Along,
            pages::MODIFY => Aim::Modify,
            _ => Aim::Look,
        }
    }
    /// Goes slot by slot, and not kind by kind.
    fn by_slot(self) -> bool {
        matches!(self, Aim::Along | Aim::Modify)
    }
}

/// Where somebody was when they last looked through the stash.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Shelf {
    pub tab: Tab,
    pub order: Order,
    /// Which slot it is about, where one chooses what to take along or puts parts on.
    pub slot: usize,
}

/// One picture on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    /// Takes apart all that is marked.
    Scrap,
    /// A place in the stash.
    Thing(usize),
    Bags(Rarity),
    Keys,
    /// All one had on the last time.
    Last,
    /// A gun that is always there.
    Plain(u8),
    /// On to the workbench.
    Modify,
}

/// (Nobody takes bags apart.)
fn tabs(aim: Aim) -> Vec<Tab> {
    let all = [Tab::All].into_iter().chain(Kind::ALL.map(Tab::Of));
    if aim == Aim::Scrap { all.collect() } else { all.chain([Tab::Bags]).collect() }
}

impl Shelf {
    /// The next kind or the last one (`by` is beyond 100), or the nth counted from 1.
    pub fn turn_to(&mut self, by: i32, aim: Aim) {
        if aim.by_slot() {
            let now = ORDER.iter().position(|s| *s == self.slot).unwrap_or(0) as i32;
            let n = if by.abs() > 100 { now + by.signum() } else { by - 1 };
            self.slot = ORDER[n.rem_euclid(SLOTS as i32) as usize];
            return;
        }
        let tabs = tabs(aim);
        let now = tabs.iter().position(|t| *t == self.tab).unwrap_or(0) as i32;
        let n = if by.abs() > 100 { now + by.signum() } else { by - 1 };
        self.tab = tabs[n.rem_euclid(tabs.len() as i32) as usize];
    }
    /// The next order, or the nth counted from 1.
    pub fn sort_by(&mut self, n: i32) {
        let n = if n == 0 { self.order as i32 + 1 } else { n - 1 };
        self.order = Order::ALL[n.rem_euclid(Order::ALL.len() as i32) as usize];
    }
    /// All there is to see now, in order.
    pub fn entries(&self, kit: &Kit, search: &str, aim: Aim) -> Vec<Entry> {
        let fits = |words: &[&str]| search.split_whitespace().all(|part| words.iter().any(|w| w.contains(part)));
        if aim.by_slot() && !kit.opens(self.slot) || aim == Aim::Modify && kit.arm(self.slot).is_none() {
            return Vec::new();
        }
        let tab = if aim.by_slot() || aim == Aim::Scrap && self.tab == Tab::Bags { Tab::All } else { self.tab };
        // (Only what goes into this slot, or on the gun in it.)
        let goes = |i: &Thing| match i.what {
            What::Gun(n) => aim != Aim::Modify && (aim != Aim::Along || gun(n).class == Kit::class(self.slot)),
            What::Part(_) => aim != Aim::Along,
        };
        let mut things: Vec<(usize, Thing)> = (0..STASH)
            .filter_map(|p| Some((p, kit.item(p)?)))
            .filter(|(_, i)| goes(i) && (tab == Tab::All || tab == Tab::Of(i.kind())) && fits(&[i.name(), i.rarity.name(), i.kind().name()]))
            .collect();
        // (What is alike otherwise stays in the same order: the best of it first.)
        things.sort_by_key(|(p, i)| (i.kind(), Reverse(i.rarity), i.name(), Reverse(i.left), *p));
        match self.order {
            Order::Rarity => things.sort_by_key(|(_, i)| Reverse(i.rarity)),
            Order::Kind => {}
            Order::Name => things.sort_by_key(|(_, i)| i.name()),
            Order::Extracts => things.sort_by_key(|(_, i)| i.left),
            Order::Scrap => things.sort_by_key(|(_, i)| Reverse(scrap(i).0)),
        }
        if aim == Aim::Modify {
            // (What is on it comes first, and then part by part.)
            things.sort_by_key(|(p, i)| (kit.worn_at(*p) != Some(self.slot), if let What::Part(part) = i.what { part as u8 } else { 0 }));
            return things.into_iter().map(|(p, _)| Entry::Thing(p)).collect();
        }
        if aim == Aim::Along {
            let mut all: Vec<Entry> = things.into_iter().map(|(p, _)| Entry::Thing(p)).collect();
            // (Special guns first of all, plain ones last.)
            let special: Vec<Entry> = kit.plain(Kit::class(self.slot)).filter(|n| gun(*n).power.is_some() && fits(&[gun(*n).name, "SPECIAL", gun(*n).kind.name()])).map(Entry::Plain).collect();
            all.splice(0..0, special);
            let plain = kit.plain(Kit::class(self.slot)).filter(|n| gun(*n).power.is_none()).filter(|n| fits(&[gun(*n).name, "PLAIN", gun(*n).kind.name()])).map(Entry::Plain);
            all.extend(plain);
            if kit.arm(self.slot).is_some() && search.is_empty() {
                all.push(Entry::Modify);
            }
            if kit.last.is_some() {
                all.insert(0, Entry::Last);
            }
            if kit.keys > 0 && fits(&["VAN KEYS"]) {
                all.push(Entry::Keys);
            }
            return all;
        }
        let mut all: Vec<Entry> = things.into_iter().map(|(p, _)| Entry::Thing(p)).collect();
        if aim == Aim::Scrap {
            if (0..STASH).any(|p| kit.item(p).is_some()) {
                all.insert(0, Entry::Scrap);
            }
        } else if matches!(tab, Tab::All | Tab::Bags) {
            all.extend(Rarity::ALL.into_iter().rev().filter(|r| kit.bags[*r as usize] > 0 && fits(&["STASH BAGS", r.name()])).map(Entry::Bags));
            if kit.keys > 0 && fits(&["VAN KEYS"]) {
                all.push(Entry::Keys);
            }
        }
        all
    }
}

fn picture_of(thing: &Thing) -> String {
    match thing.what {
        What::Gun(n) => pictures::of_gun(n, thing.rarity),
        What::Part(part) => pictures::of_part(part, thing.rarity),
    }
}

/// The guns one has on, slot by slot. Pressing one takes it off.
fn belt(kit: &Kit, filled: Option<usize>) -> Vec<Vec<Item<Act>>> {
    ORDER
        .into_iter()
        .map(|slot: usize| {
            debug_assert!(slot < SLOTS);
            if !kit.opens(slot) {
                return vec![Item::new("LOCKED", Act::None).lock(true)];
            }
            let Some(arm) = kit.arm(slot) else { return vec![Item::new("", Act::None).lock(true)] };
            let mut held = Item::new("", Act::None).picture(pictures::of_gun(arm.gun, arm.rarity)).color(arm.color()).mark(filled == Some(slot));
            if let Some(Pick::Stash(place)) = kit.slots[slot] {
                held = Item { act: Act::Own(pages::WEAR + place as u16), ..held }.value(kit.left(slot).map_or(String::new(), |left| left.to_string()));
            }
            vec![held]
        })
        .collect()
}

/// The parts on the gun in this slot, a line each.
fn fitted(kit: &Kit, slot: usize) -> Vec<Line> {
    Part::ALL
        .into_iter()
        .map(|part| match kit.parts[slot][part as usize].and_then(|p| kit.item(p)) {
            Some(item) => pair(part.title(), item.name()).color(item.rarity.color()),
            None => pair(part.title(), "NONE"),
        })
        .collect()
}

/// The page itself.
pub fn page(world: &World, aim: Aim, v: &mut View<Act>) {
    let (kit, shell, menu) = (world.resource::<Kit>(), world.resource::<Shell>(), world.resource::<Menu>());
    let shelf = *world.resource::<Shelf>();
    let entries = shelf.entries(kit, &shell.search, aim);
    let (scraps, along, modify) = (aim == Aim::Scrap, aim == Aim::Along, aim == Aim::Modify);
    let arm = kit.arm(shelf.slot);
    let on = entries.get(shell.cursor().min(entries.len().saturating_sub(1))).copied();
    let (dollars, mags) = kit.marked_brings();
    let marked = kit.all_marked();
    let tabs = tabs(aim);
    let tab = if tabs.contains(&shelf.tab) { shelf.tab } else { Tab::All };
    v.title = match aim { Aim::Look => "STASH", Aim::Scrap => "SCRAP", Aim::Along => "CURRENT LOADOUT", Aim::Modify => "MODIFY WEAPONS" }.into();
    v.tabs = tabs
        .iter()
        .map(|t| (match t { Tab::All => "ALL", Tab::Of(kind) => kind.name(), Tab::Bags => "BAGS" }.to_string(), *t == tab))
        .collect();
    if aim.by_slot() {
        v.tabs = ORDER.iter().map(|s| (pages::slot_name(*s).to_string(), *s == shelf.slot)).collect();
    }
    v.items = entries
        .iter()
        .map(|entry| match *entry {
            Entry::Scrap => Item::new(format!("SCRAP {} MARKED", marked.len()), Act::Own(pages::SCRAP_MARKED)).lock(marked.is_empty()).color(pages::MONEY).value(if dollars > 0 { format!("${dollars}") } else { String::new() }),
            Entry::Thing(p) => {
                let Some(item) = kit.item(p) else { return Item::new("", Act::None) };
                let worn = kit.worn_at(p).is_some();
                let (chosen, tag) = if scraps && kit.marked[p] { (true, "SCRAP") } else if modify && worn { if kit.worn_at(p) == Some(shelf.slot) { (true, "ON") } else { (false, "IN USE") } } else { (worn && !scraps, if worn { "WORN" } else { "" }) };
                let (act, value) = match aim {
                    Aim::Scrap => (pages::SCRAPS, format!("${}", scrap(&item).0)),
                    Aim::Look => (pages::WEAR, item.left.to_string()),
                    Aim::Along | Aim::Modify => (pages::FIT, item.left.to_string()),
                };
                Item::new(item.name(), Act::Own(act + p as u16)).picture(picture_of(&item)).color(item.rarity.color()).value(value).more(tag).mark(chosen)
            }
            Entry::Bags(rarity) => Item::new("STASH BAG", Act::Go(Page::Game(pages::BAGS))).picture(pictures::of_bag(rarity)).color(rarity.color()).value(format!("X{}", kit.bags[rarity as usize])),
            Entry::Last => Item::new("TAKE LAST LOADOUT", Act::Own(pages::LAST)),
            Entry::Modify => Item::new("MODIFY", Act::Go(Page::Game(pages::MODIFY))).color(accent()),
            Entry::Plain(n) => {
                let on = kit.slots[shelf.slot] == Some(Pick::Plain(n));
                Item::new(gun(n).name, Act::Own(pages::FIT_PLAIN + n as u16)).picture(pictures::of_gun(n, Arm::own(n).rarity)).color(Arm::own(n).color()).more(if on { "WORN" } else { "" }).mark(on)
            }
            Entry::Keys if along => Item::new("VAN KEYS", Act::Own(pages::KEY)).picture(pictures::OF_KEY).color(crate::scene::NEXT_ONE).value(format!("{} OF {}", kit.takes_keys(), kit.keys)).mark(kit.takes_keys() > 0),
            Entry::Keys => Item::new("VAN KEYS", Act::Go(Page::Game(pages::LOADOUT))).picture(pictures::OF_KEY).color(crate::scene::NEXT_ONE).value(format!("X{}", kit.keys)),
        })
        .collect();
    let mut verb = "";
    v.side = match on {
        None => vec![line(if aim.by_slot() && !kit.opens(shelf.slot) { pages::needs(shelf.slot) } else { "NOTHING CHOSEN" })],
        Some(Entry::Modify) => {
            verb = "TO THE WORKBENCH";
            let mut lines = vec![big("MODIFY", 24.0, accent()), line("PUT SIGHTS, GRIPS, MAGAZINES AND MUZZLES ON IT AT THE WORKBENCH."), gap()];
            lines.extend(fitted(kit, shelf.slot));
            lines
        }
        // (What it would do with this on it, or without.)
        Some(Entry::Thing(p)) if modify => {
            let on = kit.worn_at(p) == Some(shelf.slot);
            verb = if on { "TAKE OFF" } else if kit.worn_at(p).is_some() { "MOVE HERE" } else { "PUT ON" };
            let (Some(item), Some(arm)) = (kit.item(p), arm) else { return };
            let What::Part(part) = item.what else { return };
            let mut then = arm;
            then.parts[part as usize] = (!on).then_some(item.rarity);
            let mut lines = vec![big(item.name(), 22.0, item.rarity.color()), pair(part.title(), format!("{}, {}", item.rarity.name(), pages::extracts(item.left))).color(item.rarity.color()).size(14.0)];
            lines.extend(if on { pages::numbers(&arm) } else { pages::compared(&arm, &then) });
            lines
        }
        Some(Entry::Last) => {
            verb = "PUT ALL OF IT ON";
            pages::last_time(kit)
        }
        Some(Entry::Plain(n)) => {
            let on = kit.slots[shelf.slot] == Some(Pick::Plain(n));
            verb = if !on { "PUT ON" } else if shelf.slot == 0 { "" } else { "TAKE OFF" };
            let arm = kit.arm(shelf.slot).filter(|_| on).unwrap_or(Arm::own(n));
            let about = gun(n).power.map_or("A PLAIN ONE. IT NEVER WEARS OUT.".into(), |power| format!("SPECIAL: {} IT NEVER WEARS OUT.", power.about()));
            let mut lines = vec![big(gun(n).name, 24.0, arm.color()), line(about).size(14.0)];
            lines.extend(pages::numbers(&arm));
            lines
        }
        Some(Entry::Keys) if along => {
            verb = "ONE MORE, OR NONE";
            vec![big("VAN KEYS", 24.0, crate::scene::NEXT_ONE), pair("AT HOME", kit.keys.to_string()), pair("YOU TAKE ALONG", kit.takes_keys().to_string()), gap(), line(format!("UP TO {} GO WITH YOU. WITH ONE ANY VAN TAKES YOU ON, OR HOME.", crate::kit::KEYS_ALONG)).size(14.0), line("EACH DRIVE TO THE NEXT DISTRICT USES ONE UP. DIE AND ALL YOU TOOK ARE GONE.").size(14.0)]
        }
        Some(Entry::Scrap) => {
            const MOST_LINES: usize = 12;
            verb = if marked.is_empty() { "" } else { "SCRAP THEM" };
            let mut lines = vec![big("SCRAP ALL MARKED", 22.0, accent())];
            if marked.is_empty() {
                lines.push(line("MARK AS MANY THINGS AS YOU LIKE, THEN COME BACK HERE."));
            } else {
                lines.extend([pair("THEY BRING", format!("${dollars} AND {}", pages::magazines(mags))).color(pages::MONEY), gap()]);
                lines.extend(marked.iter().take(MOST_LINES).filter_map(|p| kit.item(*p)).map(|i| line(i.name()).color(i.rarity.color())));
                if marked.len() > MOST_LINES {
                    lines.push(line(format!("AND {} MORE", marked.len() - MOST_LINES)));
                }
            }
            lines
        }
        Some(Entry::Thing(p)) => {
            let worn = kit.worn_at(p);
            verb = match (scraps, kit.marked[p], worn) {
                (true, false, _) => "MARK",
                (true, true, _) => "UNMARK",
                (_, _, None) => "PUT ON",
                (_, _, Some(slot)) if along && slot != shelf.slot => "MOVE HERE",
                _ => "TAKE OFF",
            };
            let mut lines = kit.item(p).map(|i| pages::about(kit, i, worn)).unwrap_or_default();
            if let Some(item) = kit.item(p) {
                // (Why each thing is gone one day is told where it is worn; here there is a picture instead.)
                lines.truncate(lines.len().saturating_sub(2));
                if let (true, What::Gun(_), Some(slot)) = (along, item.what, worn) {
                    lines.extend(fitted(kit, slot).into_iter().map(|l| l.size(14.0)));
                }
                let (dollars, mags) = scrap(&item);
                lines.push(pair("SCRAP BRINGS", format!("${dollars} AND {}", pages::magazines(mags))).color(pages::MONEY).size(14.0));
            }
            lines
        }
        Some(Entry::Bags(rarity)) => {
            verb = "GO AND OPEN";
            vec![big("STASH BAG", 24.0, rarity.color()), line(rarity.name()).color(rarity.color()), pair("YOU HAVE", kit.bags[rarity as usize].to_string()), gap(), line("WHAT IS IN IT YOU ONLY SEE ONCE IT IS OPEN.")]
        }
        Some(Entry::Keys) => {
            verb = "CHOOSE HOW MANY";
            vec![big("VAN KEYS", 24.0, crate::scene::NEXT_ONE), pair("AT HOME", kit.keys.to_string()), pair("YOU TAKE ALONG", kit.takes_keys().to_string()), gap(), line("WITH ONE IN YOUR POCKET ANY VAN TAKES YOU ON, OR HOME.")]
        }
    };
    v.foot = vec![(menu.accept(), verb.to_string()), (menu.back(), "BACK".into())];
    if verb.is_empty() {
        v.foot.remove(0);
    }
    v.pack = Some(Box::new(Pack {
        sorts: Order::ALL.iter().map(|o| (o.name().to_string(), *o == shelf.order)).collect(),
        corner: match arm.filter(|_| modify) {
            Some(arm) => gun(arm.gun).name.into(),
            None => format!("{}/{STASH}   {}   ${}", STASH - kit.room(), pages::magazines(kit.ammo), kit.cash),
        },
        empty: if aim.by_slot() && !kit.opens(shelf.slot) { pages::needs(shelf.slot) } else if modify && arm.is_none() { "NO GUN HERE YET. CHOOSE ONE IN YOUR CURRENT LOADOUT" } else if modify && shell.search.is_empty() { "NO PARTS YET. THEY COME OUT OF STASH BAGS" } else if shell.search.is_empty() { "NONE OF THESE YET. THEY COME OUT OF STASH BAGS" } else { "NOTHING IS CALLED THAT" }.into(),
        belt: if modify { Vec::new() } else { belt(kit, along.then_some(shelf.slot)) },
        stage: modify,
        ..default()
    }));
}

fn accent() -> Vec3 {
    crate::GAME.accent
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::FOUND;

    fn full() -> Kit {
        let mut kit = Kit { keys: 2, ..default() };
        for n in 0..FOUND as usize {
            kit.stash[n] = Some(Thing::new(What::Gun(n as u8), Rarity::Exotic));
        }
        for (i, part) in Part::ALL.into_iter().enumerate() {
            kit.stash[20 + i] = Some(Thing::new(What::Part(part), Rarity::of(i)));
        }
        kit
    }

    /// Everything is under ALL and under exactly one kind, whatever the order.
    #[test]
    fn everything_has_one_place_on_the_shelf() {
        let kit = full();
        for order in Order::ALL {
            let count = |tab| Shelf { tab, order, ..default() }.entries(&kit, "", Aim::Look).iter().filter(|e| matches!(e, Entry::Thing(_))).count();
            assert_eq!(count(Tab::All), STASH - kit.room());
            assert_eq!(Kind::ALL.iter().map(|k| count(Tab::Of(*k))).sum::<usize>(), STASH - kit.room());
            assert!(Kind::ALL.iter().all(|k| count(Tab::Of(*k)) > 0));
        }
        // Bags and keys cannot be taken apart; and the button for it is there whatever one looks for.
        let shelf = Shelf { tab: Tab::Bags, ..default() };
        assert!(shelf.entries(&kit, "", Aim::Look).iter().all(|e| matches!(e, Entry::Bags(_) | Entry::Keys)));
        assert!(!shelf.entries(&kit, "", Aim::Scrap).iter().any(|e| matches!(e, Entry::Bags(_) | Entry::Keys)));
        assert_eq!(shelf.entries(&kit, "NO SUCH THING", Aim::Scrap), [Entry::Scrap]);
        assert!(shelf.entries(&Kit { stash: vec![None; STASH], ..default() }, "", Aim::Scrap).is_empty());
    }

    /// Only what one has, and only what goes into the slot that is being filled.
    #[test]
    fn a_slot_is_offered_what_fits_it() {
        let mut kit = full();
        let of = |kit: &Kit, slot| Shelf { slot, ..default() }.entries(kit, "", Aim::Along);
        let guns = of(&kit, 0).iter().filter_map(|e| if let Entry::Thing(p) = e { kit.item(*p) } else { None }).filter_map(|i| if let What::Gun(n) = i.what { Some(n) } else { None }).collect::<Vec<_>>();
        assert!(!guns.is_empty() && guns.iter().all(|n| gun(*n).class == Kit::class(0)));
        assert!(of(&kit, 0).contains(&Entry::Keys) && !of(&kit, 0).contains(&Entry::Last));
        assert!(of(&kit, SIDE).is_empty(), "it is locked");
        // Parts are put on elsewhere, and what is on comes first there.
        let parts = |kit: &Kit| Shelf::default().entries(kit, "", Aim::Modify);
        assert!(of(&kit, 0).contains(&Entry::Modify) && !of(&kit, 0).iter().any(|e| matches!(e, Entry::Thing(p) if *p >= 20)));
        assert_eq!(parts(&kit).len(), Part::ALL.len());
        assert!(kit.fit(0, 22));
        assert_eq!(parts(&kit)[0], Entry::Thing(22));
        kit.stash = vec![None; STASH];
        kit.keys = 0;
        assert!(of(&kit, 0).iter().all(|e| matches!(e, Entry::Plain(_) | Entry::Modify)));
        let mut shelf = Shelf::default();
        shelf.turn_to(-101, Aim::Along);
        assert_eq!((shelf.slot, shelf.tab), (ORDER[SLOTS - 1], Tab::All));
        shelf.turn_to(2, Aim::Along);
        assert_eq!(shelf.slot, ORDER[1]);
    }

    #[test]
    fn a_word_finds_names_kinds_and_rarities() {
        let kit = full();
        let found = |search: &str| Shelf::default().entries(&kit, search, Aim::Look).iter().filter_map(|e| if let Entry::Thing(p) = e { kit.item(*p) } else { None }).map(|i| i.name()).collect::<Vec<_>>();
        assert_eq!(found("FLAME"), ["FLAMETHROWER"]);
        assert_eq!(found("ASSAULT").len(), 2);
        assert_eq!(found("EXOTIC PISTOL").len(), 2);
        assert_eq!(found("COMMON SIGHT"), ["IRON SIGHT"]);
    }

    #[test]
    fn tabs_and_orders_go_around() {
        for aim in [Aim::Look, Aim::Scrap] {
            let mut shelf = Shelf::default();
            shelf.turn_to(-101, aim);
            assert_ne!(shelf.tab, Tab::All);
            shelf.turn_to(101, aim);
            assert_eq!(shelf.tab, Tab::All);
            shelf.turn_to(3, aim);
            assert_eq!(shelf.tab, Tab::Of(Kind::Smgs));
        }
        let mut shelf = Shelf::default();
        (0..Order::ALL.len()).for_each(|_| shelf.sort_by(0));
        assert_eq!(shelf.order, Order::Rarity);
        shelf.sort_by(3);
        assert_eq!(shelf.order, Order::Name);
    }
}
