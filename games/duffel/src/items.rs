//! What one can own: guns, what is screwed onto them, and the stash bags they come out of.
//! Whatever comes from a bag wears out: the rarer it is, the sooner.

use oz_core::rng::Rng;
use oz_arcade::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Legendary,
    Exotic,
}

impl Rarity {
    pub const ALL: [Rarity; 5] = [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Legendary, Rarity::Exotic];

    pub fn of(n: usize) -> Self {
        Self::ALL[n.min(4)]
    }
    pub fn name(self) -> &'static str {
        ["COMMON", "UNCOMMON", "RARE", "LEGENDARY", "EXOTIC"][self as usize]
    }
    /// Grey, green, blue, purple, gold.
    pub fn color(self) -> Vec3 {
        [Vec3::new(0.62, 0.65, 0.70), Vec3::new(0.25, 0.85, 0.35), Vec3::new(0.22, 0.52, 1.0), Vec3::new(0.70, 0.30, 1.0), Vec3::new(1.0, 0.72, 0.12)][self as usize]
    }
    /// How many times one gets out of the city with something of it; after the last it is worn out.
    pub fn lasts(self) -> i32 {
        [6, 5, 4, 3, 2][self as usize]
    }
    /// How much more damage a gun of it does.
    fn force(self) -> f32 {
        [1.0, 1.10, 1.22, 1.36, 1.55][self as usize]
    }
}

/// What leaves the barrel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Load {
    Bullet,
    Flame,
    /// Flies to where it was aimed, and bursts there.
    Grenade,
    /// Bursts on whatever it meets.
    Rocket,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Class {
    Primary,
    Sidearm,
}

/// What one looks through at home, kind by kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    AssaultRifles,
    Smgs,
    Shotguns,
    Marksman,
    Heavy,
    Launchers,
    Sidearms,
    Sights,
    Grips,
    Magazines,
    Muzzles,
}

impl Kind {
    pub const ALL: [Kind; 11] = [Kind::AssaultRifles, Kind::Smgs, Kind::Shotguns, Kind::Marksman, Kind::Heavy, Kind::Launchers, Kind::Sidearms, Kind::Sights, Kind::Grips, Kind::Magazines, Kind::Muzzles];

    pub fn name(self) -> &'static str {
        ["ASSAULT RIFLES", "SMGS", "SHOTGUNS", "MARKSMAN", "HEAVY", "LAUNCHERS", "SIDEARMS", "SIGHTS", "GRIPS", "MAGAZINES", "MUZZLES"][self as usize]
    }
}

/// What only special guns do, beside shooting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    /// A kill fills the magazine.
    Refill,
    /// A kill heals.
    Leech,
    /// Who is hit burns on.
    Burn,
    /// What is hit passes it on to others who stand near.
    Chain,
    /// Shots go through people.
    Pierce,
    /// A kill pays.
    Midas,
}
/// How much of each.
pub const LEECH_HEALTH: f32 = 14.0;
pub const MIDAS_DOLLARS: f32 = 12.0;
pub const BURN_SECONDS: f32 = 3.0;
pub const BURN_A_SECOND: f32 = 20.0;
pub const CHAIN_METRES: f32 = 6.5;
pub const CHAIN_SHARE: f32 = 0.5;
/// So many people one shot goes through at most, and what is left of it after each.
pub const PIERCES: usize = 4;
pub const PIERCE_LEAVES: f32 = 0.85;

impl Power {
    pub fn about(self) -> String {
        match self {
            Power::Refill => "EVERY KILL FILLS THE MAGAZINE.".into(),
            Power::Leech => format!("EVERY KILL GIVES YOU {LEECH_HEALTH:.0} HEALTH."),
            Power::Burn => format!("WHOEVER IT HITS BURNS FOR {BURN_SECONDS:.0} SECONDS."),
            Power::Chain => "LIGHTNING JUMPS FROM WHOEVER IT HITS TO TWO OTHERS NEARBY.".into(),
            Power::Pierce => format!("SHOTS GO THROUGH UP TO {PIERCES} ENEMIES."),
            Power::Midas => format!("EVERY KILL PAYS ${MIDAS_DOLLARS:.0}, AND MORE FURTHER IN."),
        }
    }
    pub fn color(self) -> Vec3 {
        match self {
            Power::Refill => Vec3::new(0.95, 0.90, 0.80),
            Power::Leech => Vec3::new(1.0, 0.28, 0.48),
            Power::Burn => Vec3::new(1.0, 0.36, 0.06),
            Power::Chain => Vec3::new(0.30, 0.82, 1.0),
            Power::Pierce => Vec3::new(0.70, 1.0, 0.40),
            Power::Midas => Vec3::new(1.0, 0.74, 0.10),
        }
    }
}

pub struct Gun {
    pub name: &'static str,
    /// The gun it is made from, by name, for its looks and its sound. Empty: it is one of its own.
    pub made_from: &'static str,
    pub power: Option<Power>,
    pub kind: Kind,
    pub class: Class,
    pub load: Load,
    /// Of one bullet; for what bursts, in the middle of it.
    pub damage: f32,
    pub per_second: f32,
    /// Fires on as long as the trigger is held.
    pub auto: bool,
    pub pellets: u8,
    pub mag: u16,
    /// How many more magazines one sets out with.
    pub spare_mags: u16,
    pub reload_seconds: f32,
    /// How far shots stray at best, in radians, and how much more after each.
    pub spread: f32,
    pub kick: f32,
    pub metres_per_second: f32,
    pub range_metres: f32,
    /// How far away it is heard.
    pub loud_metres: f32,
    /// How large its burst is; 0 for what does not.
    pub burst_metres: f32,
    /// How much one is slowed down by carrying it in hand.
    pub weight: f32,
    /// The plainest it is ever found.
    pub from: Rarity,
    /// From this level on one always has a plain one that never wears out.
    pub given_at: Option<u32>,
}

const G: Gun = Gun {
    name: "", made_from: "", power: None, kind: Kind::AssaultRifles, class: Class::Primary, load: Load::Bullet, damage: 10.0, per_second: 5.0, auto: true, pellets: 1, mag: 30, spare_mags: 4, reload_seconds: 1.8, spread: 0.03, kick: 0.012,
    metres_per_second: 62.0, range_metres: 26.0, loud_metres: 30.0, burst_metres: 0.0, weight: 0.06, from: Rarity::Common, given_at: None,
};

pub const GUNS: &[Gun] = &[
    Gun { name: "PISTOL", kind: Kind::Sidearms, class: Class::Sidearm, damage: 17.0, per_second: 5.0, auto: false, mag: 12, spare_mags: 6, reload_seconds: 1.2, spread: 0.025, kick: 0.03, range_metres: 22.0, loud_metres: 24.0, weight: 0.0, given_at: Some(1), ..G },
    Gun { name: "SMG", kind: Kind::Smgs, damage: 11.0, per_second: 11.0, mag: 30, spare_mags: 5, reload_seconds: 1.6, spread: 0.055, kick: 0.013, range_metres: 20.0, loud_metres: 26.0, weight: 0.03, given_at: Some(1), ..G },
    Gun { name: "SHOTGUN", kind: Kind::Shotguns, damage: 10.0, per_second: 1.25, auto: false, pellets: 9, mag: 6, spare_mags: 5, reload_seconds: 2.4, spread: 0.13, kick: 0.05, range_metres: 13.0, loud_metres: 34.0, given_at: Some(3), ..G },
    Gun { name: "ASSAULT RIFLE", damage: 17.0, per_second: 8.0, mag: 30, spare_mags: 4, reload_seconds: 2.0, spread: 0.03, kick: 0.014, range_metres: 28.0, loud_metres: 34.0, given_at: Some(6), ..G },
    Gun { name: "MARKSMAN RIFLE", kind: Kind::Marksman, damage: 58.0, per_second: 1.7, auto: false, mag: 8, spare_mags: 4, reload_seconds: 2.3, spread: 0.006, kick: 0.06, metres_per_second: 95.0, range_metres: 42.0, loud_metres: 42.0, weight: 0.10, given_at: Some(10), ..G },
    Gun { name: "REVOLVER", kind: Kind::Sidearms, class: Class::Sidearm, damage: 44.0, per_second: 2.2, auto: false, mag: 6, spare_mags: 5, reload_seconds: 2.0, spread: 0.018, kick: 0.07, metres_per_second: 75.0, range_metres: 26.0, loud_metres: 36.0, weight: 0.0, from: Rarity::Uncommon, ..G },
    Gun { name: "MACHINE PISTOL", kind: Kind::Sidearms, class: Class::Sidearm, damage: 10.0, per_second: 14.0, mag: 20, spare_mags: 6, reload_seconds: 1.3, spread: 0.07, kick: 0.018, range_metres: 16.0, loud_metres: 24.0, weight: 0.0, from: Rarity::Uncommon, ..G },
    Gun { name: "BURST CARBINE", damage: 24.0, per_second: 6.0, mag: 24, spare_mags: 4, reload_seconds: 1.9, spread: 0.018, kick: 0.016, metres_per_second: 72.0, range_metres: 32.0, loud_metres: 34.0, from: Rarity::Uncommon, ..G },
    Gun { name: "LMG", kind: Kind::Heavy, damage: 18.0, per_second: 11.0, mag: 100, spare_mags: 2, reload_seconds: 4.2, spread: 0.05, kick: 0.006, range_metres: 30.0, loud_metres: 40.0, weight: 0.18, from: Rarity::Rare, ..G },
    Gun { name: "FLAMETHROWER", kind: Kind::Heavy, load: Load::Flame, damage: 7.0, per_second: 20.0, mag: 120, spare_mags: 2, reload_seconds: 3.0, spread: 0.13, kick: 0.0, metres_per_second: 18.0, range_metres: 12.0, loud_metres: 20.0, weight: 0.12, from: Rarity::Legendary, ..G },
    Gun { name: "GRENADE LAUNCHER", kind: Kind::Launchers, load: Load::Grenade, damage: 95.0, per_second: 1.5, auto: false, mag: 6, spare_mags: 2, reload_seconds: 3.4, spread: 0.02, kick: 0.05, metres_per_second: 19.0, range_metres: 24.0, loud_metres: 34.0, burst_metres: 4.0, weight: 0.12, from: Rarity::Legendary, ..G },
    Gun { name: "RPG", kind: Kind::Launchers, load: Load::Rocket, damage: 170.0, per_second: 0.8, auto: false, mag: 1, spare_mags: 5, reload_seconds: 2.6, spread: 0.01, kick: 0.05, metres_per_second: 30.0, range_metres: 45.0, loud_metres: 50.0, burst_metres: 5.5, weight: 0.20, from: Rarity::Exotic, ..G },
    Gun { name: "MINIGUN", kind: Kind::Heavy, damage: 13.0, per_second: 24.0, mag: 200, spare_mags: 1, reload_seconds: 5.0, spread: 0.075, kick: 0.002, range_metres: 28.0, loud_metres: 46.0, weight: 0.28, from: Rarity::Exotic, ..G },
    // Those from here on are won, never found.
    Gun { name: "LAST WORD", made_from: "REVOLVER", power: Some(Power::Refill), kind: Kind::Sidearms, class: Class::Sidearm, damage: 42.0, per_second: 2.8, auto: false, mag: 6, spare_mags: 6, reload_seconds: 1.9, spread: 0.015, kick: 0.06, metres_per_second: 80.0, range_metres: 28.0, loud_metres: 34.0, weight: 0.0, from: Rarity::Exotic, ..G },
    Gun { name: "MERCY", made_from: "SMG", power: Some(Power::Leech), kind: Kind::Smgs, damage: 10.5, per_second: 12.0, mag: 36, spare_mags: 5, reload_seconds: 1.5, spread: 0.045, kick: 0.011, range_metres: 22.0, loud_metres: 24.0, weight: 0.02, from: Rarity::Exotic, ..G },
    Gun { name: "DRAGON", made_from: "SHOTGUN", power: Some(Power::Burn), kind: Kind::Shotguns, damage: 8.0, per_second: 1.5, auto: false, pellets: 9, mag: 7, spare_mags: 5, reload_seconds: 2.2, spread: 0.13, kick: 0.05, range_metres: 14.0, loud_metres: 34.0, from: Rarity::Exotic, ..G },
    Gun { name: "STORMCALLER", made_from: "ASSAULT RIFLE", power: Some(Power::Chain), damage: 14.0, per_second: 7.0, mag: 30, spare_mags: 4, reload_seconds: 2.0, spread: 0.025, kick: 0.013, range_metres: 28.0, loud_metres: 34.0, from: Rarity::Exotic, ..G },
    Gun { name: "LONG GOODBYE", made_from: "MARKSMAN RIFLE", power: Some(Power::Pierce), kind: Kind::Marksman, damage: 56.0, per_second: 1.8, auto: false, mag: 8, spare_mags: 4, reload_seconds: 2.2, spread: 0.005, kick: 0.055, metres_per_second: 100.0, range_metres: 46.0, loud_metres: 40.0, weight: 0.09, from: Rarity::Exotic, ..G },
    Gun { name: "MIDAS", made_from: "MACHINE PISTOL", power: Some(Power::Midas), kind: Kind::Sidearms, class: Class::Sidearm, damage: 9.5, per_second: 14.0, mag: 24, spare_mags: 6, reload_seconds: 1.2, spread: 0.06, kick: 0.016, range_metres: 18.0, loud_metres: 22.0, weight: 0.0, from: Rarity::Exotic, ..G },
];
/// So many of them are found in the city and in bags; the rest are special.
pub const FOUND: u8 = 13;
pub const LAST_WORD: u8 = 13;
pub const MERCY: u8 = 14;
pub const DRAGON: u8 = 15;
pub const STORMCALLER: u8 = 16;
pub const GOODBYE: u8 = 17;
pub const MIDAS: u8 = 18;

impl Gun {
    /// Whose looks and sound it has.
    pub fn looks(&self) -> &'static str {
        if self.made_from.is_empty() { self.name } else { self.made_from }
    }
}
pub const PISTOL: u8 = 0;
pub const SMG: u8 = 1;
pub const SHOTGUN: u8 = 2;
pub const RIFLE: u8 = 3;
pub const MARKSMAN: u8 = 4;
pub const LMG: u8 = 8;

pub fn gun(n: u8) -> &'static Gun {
    &GUNS[(n as usize).min(GUNS.len() - 1)]
}

/// What can be put on a gun: one of each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Part {
    Sight,
    Grip,
    Magazine,
    Muzzle,
}

impl Part {
    pub const ALL: [Part; 4] = [Part::Sight, Part::Grip, Part::Magazine, Part::Muzzle];

    pub fn title(self) -> &'static str {
        ["SIGHT", "GRIP", "MAGAZINE", "MUZZLE"][self as usize]
    }
    pub fn name(self, rarity: Rarity) -> &'static str {
        let names = match self {
            Part::Sight => ["IRON SIGHT", "RED DOT", "HOLO SIGHT", "LONG SCOPE", "HAWK EYE"],
            Part::Grip => ["TAPED GRIP", "ANGLED GRIP", "RUBBER GRIP", "BIPOD GRIP", "DEAD CALM GRIP"],
            Part::Magazine => ["TAPED MAG", "LONG MAG", "QUICK MAG", "DRUM MAG", "BOTTOMLESS DRUM"],
            Part::Muzzle => ["OLD BRAKE", "FLASH HIDER", "SUPPRESSOR", "HEAVY SUPPRESSOR", "GHOST BARREL"],
        };
        names[rarity as usize]
    }
    pub fn about(self) -> &'static str {
        match self {
            Part::Sight => "SHOTS STRAY LESS AND REACH FARTHER",
            Part::Grip => "KEEPS THE GUN CALM WHILE IT FIRES",
            Part::Magazine => "MORE ROUNDS, FASTER RELOAD",
            Part::Muzzle => "HEARD FROM LESS FAR AWAY, HITS A LITTLE HARDER",
        }
    }
    /// How much it does, 0..1.
    fn worth(rarity: Rarity) -> f32 {
        [0.12, 0.22, 0.34, 0.47, 0.62][rarity as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum What {
    Gun(u8),
    Part(Part),
}

/// Something out of a bag.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub what: What,
    pub rarity: Rarity,
    /// How many more times one gets out with it.
    pub left: i32,
}

impl Item {
    pub fn new(what: What, rarity: Rarity) -> Self {
        Self { what, rarity, left: rarity.lasts() }
    }
    pub fn name(&self) -> &'static str {
        match self.what {
            What::Gun(n) => gun(n).name,
            What::Part(part) => part.name(self.rarity),
        }
    }
    pub fn kind(&self) -> Kind {
        match self.what {
            What::Gun(n) => gun(n).kind,
            What::Part(part) => [Kind::Sights, Kind::Grips, Kind::Magazines, Kind::Muzzles][part as usize],
        }
    }
    /// As one number, for the save. Never 0.
    pub fn pack(&self) -> i64 {
        let what = match self.what {
            What::Gun(n) => n as i64,
            What::Part(part) => 100 + part as i64,
        };
        1 | what << 1 | (self.rarity as i64) << 12 | (self.left.max(0) as i64) << 16
    }
    pub fn unpack(n: i64) -> Option<Self> {
        if n & 1 == 0 || n < 0 {
            return None;
        }
        let what = match (n >> 1 & 0x7ff) as usize {
            n if n < FOUND as usize => What::Gun(n as u8),
            n if (100..104).contains(&n) => What::Part(Part::ALL[n - 100]),
            _ => return None,
        };
        let rarity = Rarity::of((n >> 12 & 0xf) as usize);
        // (Older saves counted seconds: those are as good as new.)
        Some(Self { what, rarity, left: (n >> 16).min(rarity.lasts() as i64) as i32 }).filter(|i| i.left > 0)
    }
}

/// So many things are in a stash bag at least; now and then one more.
const IN_A_BAG: usize = 2;
const ONE_MORE: f32 = 0.35;

/// How likely each rarity is in a bag of each: a better bag is better on the whole, and never worse
/// than one step below itself.
const ODDS: [[f32; 5]; 5] = [[0.73, 0.23, 0.034, 0.0055, 0.0005], [0.30, 0.57, 0.11, 0.018, 0.002], [0.0, 0.42, 0.48, 0.09, 0.01], [0.0, 0.0, 0.50, 0.45, 0.05], [0.0, 0.0, 0.0, 0.65, 0.35]];

pub fn roll(odds: &[f32; 5], rng: &mut Rng) -> Rarity {
    let mut at = rng.unit() * odds.iter().sum::<f32>();
    for (i, share) in odds.iter().enumerate() {
        at -= share;
        if at < 0.0 {
            return Rarity::of(i);
        }
    }
    Rarity::of(odds.iter().rposition(|share| *share > 0.0).unwrap_or(0))
}

/// What is in a bag. It is only known once it is opened.
pub fn open(bag: Rarity, rng: &mut Rng) -> Vec<Item> {
    let count = IN_A_BAG + rng.chance(ONE_MORE) as usize;
    (0..count)
        .map(|i| {
            let rarity = roll(&ODDS[bag as usize], rng);
            // (The first is always a gun: nobody wants to open two bags of grips.)
            let what = if i == 0 || rng.chance(0.3) {
                let fits: Vec<u8> = (0..FOUND).filter(|n| gun(*n).from <= rarity).collect();
                // What is only found this rare comes more often.
                let own: Vec<u8> = fits.iter().copied().filter(|n| gun(*n).from == rarity && rarity > Rarity::Common).collect();
                let from = if !own.is_empty() && rng.chance(0.6) { &own } else { &fits };
                What::Gun(from[rng.below(from.len())])
            } else {
                What::Part(Part::ALL[rng.below(4)])
            };
            Item::new(what, rarity)
        })
        .collect()
}

/// A gun as it is taken into the city.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Arm {
    pub gun: u8,
    pub rarity: Rarity,
    pub parts: [Option<Rarity>; 4],
}

/// What it does with all that is on it.
#[derive(Clone, Copy, Debug)]
pub struct Stats {
    pub damage: f32,
    pub mag: u16,
    pub reload_seconds: f32,
    pub spread: f32,
    pub kick: f32,
    pub range_metres: f32,
    pub loud_metres: f32,
}

impl Arm {
    pub const fn plain(gun: u8) -> Self {
        Self { gun, rarity: Rarity::Common, parts: [None; 4] }
    }
    /// One that never wears out: plain, or special.
    pub fn own(n: u8) -> Self {
        Self { rarity: if gun(n).power.is_some() { Rarity::Exotic } else { Rarity::Common }, ..Self::plain(n) }
    }
    /// Special guns have a color of their own.
    pub fn color(&self) -> Vec3 {
        gun(self.gun).power.map_or(self.rarity.color(), Power::color)
    }
    pub fn stats(&self) -> Stats {
        let g = gun(self.gun);
        let [sight, grip, mag, muzzle] = self.parts.map(|part| part.map_or(0.0, Part::worth));
        // (What holds one rocket holds one.)
        let more = if g.mag == 1 { 0.0 } else { mag * 1.2 };
        Stats {
            damage: g.damage * self.rarity.force() * (1.0 + 0.2 * muzzle),
            mag: (g.mag as f32 * (1.0 + more)).round() as u16,
            reload_seconds: g.reload_seconds * (1.0 - 0.5 * mag),
            spread: g.spread * (1.0 - 0.75 * sight),
            kick: g.kick * (1.0 - 0.9 * grip),
            range_metres: g.range_metres * (1.0 + 0.4 * sight),
            loud_metres: g.loud_metres * (1.0 - muzzle),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rarer_the_shorter_and_the_stronger() {
        assert!(Rarity::ALL.windows(2).all(|two| two[0].lasts() > two[1].lasts() && two[0].force() < two[1].force()));
    }

    #[test]
    fn everything_survives_the_save() {
        for rarity in Rarity::ALL {
            for what in (0..FOUND).map(What::Gun).chain(Part::ALL.map(What::Part)) {
                let item = Item { left: 1, ..Item::new(what, rarity) };
                assert_eq!(Item::unpack(item.pack()), Some(item));
                assert_eq!(Item::unpack(Item { left: 2000, ..item }.pack()), Some(Item::new(what, rarity)));
            }
        }
        for bad in [0, -5, 1 << 40, i64::MAX, 1 | 55 << 1 | 9 << 16] {
            let _ = Item::unpack(bad);
        }
        assert_eq!(Item::unpack(0), None);
    }

    #[test]
    fn better_bags_hold_better_things_and_every_gun_comes_out_of_some() {
        let mut rng = Rng::new(1);
        let mut found = vec![0; FOUND as usize];
        let mut mean = [0.0; 5];
        for bag in Rarity::ALL {
            for _ in 0..3000 {
                let items = open(bag, &mut rng);
                assert!(items.len() >= IN_A_BAG && matches!(items[0].what, What::Gun(_)));
                for item in items {
                    mean[bag as usize] += item.rarity as usize as f32;
                    if let What::Gun(n) = item.what {
                        found[n as usize] += 1;
                        assert!(item.rarity >= gun(n).from, "a {:?} {}", item.rarity, item.name());
                    }
                }
            }
        }
        assert!(mean.windows(2).all(|two| two[0] < two[1]), "{mean:?}");
        assert!(found.iter().all(|n| *n > 20), "{found:?}");
    }

    #[test]
    fn special_guns_are_never_found() {
        assert!(GUNS.iter().enumerate().all(|(n, g)| g.power.is_some() == (n >= FOUND as usize) && GUNS.iter().any(|other| other.name == g.looks() && other.power.is_none())));
        assert_eq!(Item::unpack(Item::new(What::Gun(MERCY), Rarity::Exotic).pack()), None);
    }

    #[test]
    fn parts_help() {
        let bare = Arm::plain(RIFLE).stats();
        let full = Arm { gun: RIFLE, rarity: Rarity::Exotic, parts: [Some(Rarity::Exotic); 4] }.stats();
        assert!(full.spread < bare.spread * 0.6 && full.kick < bare.kick * 0.6 && full.mag > bare.mag && full.reload_seconds < bare.reload_seconds && full.loud_metres < bare.loud_metres * 0.5 && full.damage > bare.damage);
    }
}
