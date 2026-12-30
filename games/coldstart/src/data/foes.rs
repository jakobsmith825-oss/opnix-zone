//! What is out there. Every one of them was built to do a job, and most are still at it.

use super::stuff::Element;
use serde::{Deserialize, Serialize};

/// What they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[rustfmt::skip]
pub enum Kind {
    Husk, Runner, Crawler, Boiler, Screamer, Warden, Lineman, Hound, Tick, Hauler, Mannequin, Lamphead,
    Strider, Usher, Kite, Rustler, Collector, Choir, Concierge, Foreman, Dummy,
}

/// How one is put together: which joints it has, and how it goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Build {
    /// On two legs.
    Man,
    /// On its arms: there are no legs any more.
    Crawl,
    /// On four.
    Beast,
    /// Small and round, on many.
    Mite,
    /// Three long legs and a head up among the wires.
    Tripod,
    /// In the air.
    Flyer,
}

/// How an attack is made.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum How {
    /// A blow at arm's length.
    Swipe,
    /// It throws itself this many metres.
    Lunge(f32),
    /// Shakes everything within so many metres. A shield is no help.
    Slam(f32),
    /// Sends something off: metres a second.
    Shot(f32),
    /// A beam that is warm first and hot after.
    Beam,
    /// Goes up, and itself with it.
    Blast(f32),
    /// Calls the others.
    Scream,
}

/// One thing it can do.
#[derive(Clone, Copy, Debug)]
pub struct Attack {
    pub how: How,
    pub harm: f32,
    /// Seconds you have, and seconds it needs afterwards.
    pub wind: f32,
    pub rest: f32,
    /// From how far it is begun.
    pub from: f32,
    pub element: Element,
}

const fn a(how: How, harm: f32, wind: f32, rest: f32, from: f32) -> Attack {
    Attack { how, harm, wind, rest, from, element: Element::None }
}

/// All there is to know of a kind.
pub struct Facts {
    pub name: &'static str,
    pub about: &'static str,
    pub build: Build,
    pub tall: f32,
    pub wide: f32,
    pub health: f32,
    /// How much it takes to stagger it.
    pub poise: f32,
    /// Share of a hit from the front its plate stops; acid eats this.
    pub plate: f32,
    pub walk: f32,
    pub run: f32,
    pub sees: f32,
    /// How much worse it is than one [`Kind::Husk`]: what the night pays for it, and what it is worth.
    pub threat: f32,
    /// How far out it begins to turn up, in levels.
    pub from_level: u8,
    pub great: bool,
    pub attacks: &'static [Attack],
}

const HUSK: Facts = Facts {
    name: "HUSK", about: "IT WAS SOMEBODY'S BODY ONCE, WAITING FOR SOMEBODY. NOBODY WAS EVER PUT IN.", build: Build::Man, tall: 1.8, wide: 0.36, health: 85.0, poise: 2.4, plate: 0.0, walk: 1.0, run: 2.9, sees: 24.0, threat: 1.0,
    from_level: 1, great: false, attacks: &[a(How::Swipe, 13.0, 0.55, 0.8, 1.7), a(How::Lunge(2.6), 16.0, 0.75, 1.1, 3.6)],
};

static FACTS: [Facts; 21] = [
    HUSK,
    Facts { name: "RUNNER", about: "A COURIER. IT STILL HAS SOMETHING FOR YOU.", health: 60.0, poise: 1.4, walk: 1.6, run: 6.4, threat: 1.3, from_level: 2, attacks: &[a(How::Swipe, 11.0, 0.38, 0.5, 1.7), a(How::Lunge(4.5), 15.0, 0.55, 0.9, 5.5)], ..HUSK },
    Facts { name: "CRAWLER", about: "LOOK DOWN.", build: Build::Crawl, tall: 0.7, health: 55.0, walk: 0.8, run: 3.2, threat: 0.8, attacks: &[a(How::Swipe, 12.0, 0.45, 0.7, 1.5), a(How::Lunge(3.0), 18.0, 0.6, 1.2, 3.8)], ..HUSK },
    Facts { name: "BOILER", about: "IT KEPT A WHOLE STREET WARM. THE VALVE WENT YEARS AGO.", tall: 1.95, wide: 0.55, health: 130.0, poise: 4.5, run: 2.3, threat: 1.8, from_level: 3, attacks: &[Attack { element: Element::Fire, ..a(How::Blast(4.2), 48.0, 1.2, 0.1, 2.4) }], ..HUSK },
    Facts { name: "SCREAMER", about: "SHE READ THE NEWS.", health: 65.0, walk: 0.9, run: 3.4, sees: 34.0, threat: 2.0, from_level: 3, attacks: &[a(How::Scream, 0.0, 1.5, 7.0, 26.0), a(How::Swipe, 10.0, 0.5, 0.8, 1.7)], ..HUSK },
    Facts { name: "WARDEN", about: "THE CURFEW IS STILL THE LAW. GO ROUND IT.", tall: 2.05, wide: 0.46, health: 210.0, poise: 7.0, plate: 0.65, walk: 1.2, run: 3.1, threat: 3.2, from_level: 4, attacks: &[Attack { element: Element::Shock, ..a(How::Swipe, 24.0, 0.7, 0.9, 2.3) }, a(How::Slam(3.4), 28.0, 1.0, 1.3, 2.8)], ..HUSK },
    Facts { name: "LINEMAN", about: "HE KEEPS THE LINES UP. YOU ARE STANDING ON ONE.", tall: 2.1, health: 95.0, walk: 1.2, run: 3.2, sees: 34.0, threat: 2.2, from_level: 3, attacks: &[Attack { element: Element::Shock, ..a(How::Shot(17.0), 17.0, 0.9, 1.6, 22.0) }, a(How::Swipe, 14.0, 0.5, 0.8, 1.8)], ..HUSK },
    Facts { name: "HOUND", about: "GOOD BOY.", build: Build::Beast, tall: 0.95, wide: 0.42, health: 62.0, poise: 1.6, walk: 2.0, run: 7.4, sees: 30.0, threat: 1.5, from_level: 2, attacks: &[a(How::Lunge(5.0), 15.0, 0.42, 0.7, 5.8), a(How::Swipe, 11.0, 0.35, 0.55, 1.7)], ..HUSK },
    Facts { name: "TICK", about: "THEY CLEANED THE WINDOWS.", build: Build::Mite, tall: 0.4, wide: 0.24, health: 16.0, poise: 0.4, walk: 2.2, run: 5.2, threat: 0.35, attacks: &[a(How::Lunge(2.4), 6.0, 0.32, 0.6, 2.8)], ..HUSK },
    Facts { name: "HAULER", about: "FOUR HUNDRED BOXES A SHIFT. IT HAS RUN OUT OF BOXES.", tall: 2.7, wide: 0.8, health: 520.0, poise: 16.0, plate: 0.25, walk: 1.3, run: 4.4, threat: 6.0, from_level: 5, attacks: &[a(How::Lunge(9.0), 44.0, 0.95, 1.7, 11.0), a(How::Slam(4.4), 38.0, 0.95, 1.2, 3.2), a(How::Swipe, 30.0, 0.65, 0.8, 2.7)], ..HUSK },
    Facts { name: "MANNEQUIN", about: "IT DOES NOT MOVE. NOT WHILE YOU LOOK.", health: 110.0, poise: 3.0, walk: 0.0, run: 8.5, sees: 40.0, threat: 2.4, from_level: 4, attacks: &[a(How::Swipe, 26.0, 0.30, 1.1, 1.5)], ..HUSK },
    Facts { name: "LAMPHEAD", about: "A STREET LAMP, WHERE NO LAMP WAS YESTERDAY.", tall: 3.7, wide: 0.42, health: 230.0, poise: 8.0, walk: 0.0, run: 3.8, sees: 11.0, threat: 4.0, from_level: 6, attacks: &[a(How::Swipe, 34.0, 0.7, 0.9, 3.4), a(How::Slam(4.0), 30.0, 1.0, 1.2, 3.6)], ..HUSK },
    Facts { name: "STRIDER", about: "THREE LEGS, ONE LIGHT, NO HURRY. IT COUNTED THE CROWDS.", build: Build::Tripod, tall: 7.4, wide: 1.5, health: 1500.0, poise: 40.0, plate: 0.35, walk: 1.8, run: 3.6, sees: 60.0, threat: 14.0, from_level: 5, great: true, attacks: &[Attack { element: Element::Fire, ..a(How::Beam, 34.0, 1.5, 2.0, 32.0) }, a(How::Slam(5.5), 46.0, 1.2, 1.3, 6.0)] },
    Facts { name: "USHER", about: "IT WILL SEE YOU TO THE DOOR.", tall: 1.9, health: 120.0, poise: 3.2, walk: 1.4, run: 5.0, threat: 2.2, from_level: 2, attacks: &[a(How::Swipe, 15.0, 0.42, 0.32, 1.9), a(How::Swipe, 15.0, 0.30, 0.32, 1.9), a(How::Lunge(4.0), 22.0, 0.55, 1.0, 4.8)], ..HUSK },
    Facts { name: "KITE", about: "IT TOOK PICTURES AT WEDDINGS.", build: Build::Flyer, tall: 0.5, wide: 0.4, health: 48.0, poise: 1.0, walk: 2.4, run: 5.6, sees: 38.0, threat: 1.6, from_level: 3, attacks: &[a(How::Shot(22.0), 10.0, 0.6, 1.1, 20.0)], ..HUSK },
    Facts { name: "RUSTLER", about: "HAS A NAME, AND A GUN, AND WANTS YOURS.", health: 100.0, poise: 2.4, walk: 1.6, run: 4.8, sees: 42.0, threat: 2.0, attacks: &[a(How::Shot(70.0), 9.0, 0.5, 0.35, 30.0), a(How::Shot(70.0), 9.0, 0.16, 0.9, 30.0), a(How::Swipe, 14.0, 0.45, 0.7, 1.8)], ..HUSK },
    Facts { name: "COLLECTOR", about: "IT GATHERS WHAT IS LEFT OF PEOPLE. IT HAS NOTICED YOU HAVE SOME.", tall: 3.2, wide: 0.6, health: 900.0, poise: 22.0, walk: 1.6, run: 5.4, sees: 50.0, threat: 10.0, from_level: 9, great: true, attacks: &[a(How::Lunge(8.0), 46.0, 0.75, 1.0, 9.5), a(How::Swipe, 34.0, 0.5, 0.5, 3.2), a(How::Slam(5.0), 40.0, 1.0, 1.2, 4.0)], ..HUSK },
    Facts { name: "CHOIR", about: "SEVEN VOICES. ONE OF THEM IS YOURS.", build: Build::Flyer, tall: 2.6, wide: 0.9, health: 640.0, poise: 14.0, plate: 0.0, walk: 1.4, run: 3.0, sees: 44.0, threat: 9.0, from_level: 11, great: true, attacks: &[Attack { element: Element::Frost, ..a(How::Shot(13.0), 26.0, 0.8, 0.7, 26.0) }, a(How::Scream, 0.0, 1.8, 6.0, 26.0)] },
    Facts { name: "THE CONCIERGE", about: "YOU DO NOT HAVE A RESERVATION.", tall: 2.6, wide: 0.6, health: 1250.0, poise: 24.0, plate: 0.2, walk: 1.6, run: 5.2, sees: 60.0, threat: 12.0, great: true, attacks: &[a(How::Swipe, 26.0, 0.5, 0.3, 2.8), a(How::Lunge(8.0), 38.0, 0.7, 0.9, 9.5), a(How::Slam(5.0), 40.0, 1.05, 1.0, 4.2), a(How::Shot(24.0), 20.0, 0.6, 0.6, 24.0)], ..HUSK },
    Facts { name: "THE FOREMAN", about: "NOBODY EVER TOLD IT THE JOB WAS FINISHED.", tall: 3.3, wide: 0.95, health: 1700.0, poise: 34.0, plate: 0.35, walk: 1.5, run: 4.8, sees: 60.0, threat: 14.0, great: true, attacks: &[Attack { element: Element::Fire, ..a(How::Slam(6.0), 48.0, 1.05, 1.0, 4.6) }, a(How::Lunge(10.0), 46.0, 0.85, 1.3, 12.0), a(How::Swipe, 34.0, 0.6, 0.5, 3.2), Attack { element: Element::Fire, ..a(How::Shot(18.0), 28.0, 0.8, 0.8, 26.0) }], ..HUSK },
    Facts { name: "PRACTICE DUMMY", about: "IT HOLDS NOTHING AGAINST YOU.", health: 1.0e9, poise: 1.0e9, walk: 0.0, run: 0.0, sees: 0.0, threat: 0.0, attacks: &[], ..HUSK },
];

impl Kind {
    #[rustfmt::skip]
    pub const ALL: [Kind; 21] = [
        Self::Husk, Self::Runner, Self::Crawler, Self::Boiler, Self::Screamer, Self::Warden, Self::Lineman, Self::Hound, Self::Tick, Self::Hauler, Self::Mannequin, Self::Lamphead,
        Self::Strider, Self::Usher, Self::Kite, Self::Rustler, Self::Collector, Self::Choir, Self::Concierge, Self::Foreman, Self::Dummy,
    ];
    pub fn facts(self) -> &'static Facts {
        &FACTS[self as usize]
    }
    /// Where the head is, from the feet, and how large.
    pub fn head(self) -> (f32, f32) {
        let f = self.facts();
        match f.build {
            Build::Man => (f.tall - 0.14 * f.tall / 1.8, 0.17 * f.tall / 1.8),
            Build::Crawl => (0.45, 0.2),
            Build::Beast => (0.75, 0.22),
            Build::Mite => (0.2, 0.0),
            Build::Tripod => (f.tall - 0.6, 0.75),
            Build::Flyer => (f.tall * 0.5, f.wide * 0.45),
        }
    }
    /// How high over the ground it stays.
    pub fn aloft(self) -> f32 {
        match self { Kind::Kite => 3.4, Kind::Choir => 1.6, _ => 0.0 }
    }
}

/// Now and then one of them is more than its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[rustfmt::skip]
pub enum Twist { Plated, Fevered, Livewire, Weeping, Quiet, Swollen, Twin }

impl Twist {
    pub const ALL: [Twist; 7] = [Self::Plated, Self::Fevered, Self::Livewire, Self::Weeping, Self::Quiet, Self::Swollen, Self::Twin];

    pub fn name(self) -> &'static str {
        ["PLATED", "FEVERED", "LIVEWIRE", "WEEPING", "QUIET", "SWOLLEN", "TWICE-MADE"][self as usize]
    }
    pub fn element(self) -> Element {
        match self { Twist::Fevered => Element::Fire, Twist::Livewire => Element::Shock, Twist::Weeping => Element::Acid, _ => Element::None }
    }
}

/// What walks about here, and how often: by the level of the place, and whether it is dark in the
/// way that counts.
pub fn who_walks(level: u8, curfew: bool, chance: f32) -> Kind {
    use Kind::*;
    let shares: [(Kind, f32); 15] = [
        (Husk, 10.0), (Runner, if curfew { 6.0 } else { 3.0 }), (Crawler, 3.0), (Tick, 1.5), (Hound, if curfew { 3.0 } else { 1.5 }), (Boiler, 1.4), (Screamer, 1.0), (Lineman, 1.6), (Kite, 1.0), (Warden, if curfew { 1.8 } else { 0.8 }),
        (Mannequin, 0.9), (Hauler, 0.5), (Lamphead, 0.6), (Collector, 0.18), (Choir, 0.15),
    ];
    let here = |k: Kind| k.facts().from_level <= level;
    let all: f32 = shares.iter().filter(|(k, _)| here(*k)).map(|(_, s)| s).sum();
    let mut left = chance.clamp(0.0, 0.9999) * all;
    for (kind, share) in shares {
        if here(kind) {
            left -= share;
            if left < 0.0 {
                return kind;
            }
        }
    }
    Husk
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_can_do_something_and_leaves_time_to_answer() {
        for k in Kind::ALL {
            let f = k.facts();
            assert!(k == Kind::Dummy || !f.attacks.is_empty(), "{}", f.name);
            for a in f.attacks {
                assert!(a.wind >= 0.15, "{}", f.name);
            }
        }
    }

    #[test]
    fn it_begins_with_husks_and_gets_worse() {
        assert!((0..100).all(|i| who_walks(1, false, i as f32 / 100.0).facts().from_level <= 1));
        assert!((0..400).any(|i| who_walks(12, true, i as f32 / 400.0) == Kind::Choir));
    }
}
