//! Who goes down: the peoples of Lowmarch and the callings one can have.

use super::{
    arms::Weapon,
    gear::{Held, Slot, What},
    magic::Spell,
    perks::{Perk::*, Perks},
    skills::Branch,
};

pub struct People {
    pub name: &'static str,
    pub about: &'static str,
    pub perks: Perks,
}

pub static PEOPLES: [People; 6] = [
    People { name: "LOWMARCHER", about: "NOBODY SPECIAL, AND QUICK TO LEARN.", perks: &[(Lesson, 15), (Gold, 10)] },
    People { name: "BELLWRIGHT", about: "THEY HEAR A BLOW COMING.", perks: &[(Life, 8), (Parry, 35), (Spirit, -2)] },
    People { name: "MARSHBORN", about: "SLIPPERY. NOTHING HOLDS THEM LONG.", perks: &[(Life, 4), (Unheld, 1), (CleanAir, 1)] },
    People { name: "HOLLOWED", about: "THEY WOKE UP WITH LESS IN THEM. THE DEAD NOTICE THEM LATE.", perks: &[(Life, -8), (Spirit, 8), (Softfoot, 1)] },
    People { name: "MOTHKIN", about: "THEY SEE WHERE THERE IS NOTHING TO SEE BY.", perks: &[(Life, -6), (NightEye, 1), (Nimble, 15)] },
    People { name: "COGLING", about: "WOUND UP, NOT BORN. TONICS RUN STRAIGHT THROUGH.", perks: &[(Life, 6), (Lungs, 35), (Tonic, -30)] },
];

pub struct Calling {
    pub name: &'static str,
    pub about: &'static str,
    pub perks: Perks,
    pub arms: [Weapon; 2],
    /// What the other hand holds.
    pub off: What,
    pub spells: &'static [Spell],
    pub branch: Branch,
}

pub static CALLINGS: [Calling; 6] = [
    Calling { name: "BULWARK", about: "SWORD, MACE AND SHIELD. STANDS THERE. THAT IS THE TRICK OF IT.", perks: &[(Life, 12), (Guard, 15)], arms: [Weapon::Sword, Weapon::Mace], off: What::Worn(Slot::Shield), spells: &[Spell::EMBER, Spell::MEND], branch: Branch::Steel },
    Calling { name: "KNAVE", about: "TWO BLADES AND A BOW. NOT WHERE THE BLOW LANDS.", perks: &[(Clean, 25), (Backstab, 15)], arms: [Weapon::Dagger, Weapon::Bow], off: What::Arm(Weapon::Shortsword), spells: &[Spell::EMBER, Spell::MEND], branch: Branch::Shadow },
    Calling { name: "MAGUS", about: "STAFF, DAGGER AND THE BOOK OF FROST. READS WHILE WALKING.", perks: &[(Life, -6), (Spirit, 8), (Sip, 1)], arms: [Weapon::Staff, Weapon::Dagger], off: What::Held(Held::Book), spells: &[Spell::EMBER, Spell::MEND, Spell::FROST], branch: Branch::Lore },
    Calling { name: "RINGER", about: "HAND BELL, SPEAR AND THE KNELL. SOMEONE HAS TO RING IT.", perks: &[(Life, 4), (Spirit, 3), (Coda, 1)], arms: [Weapon::Handbell, Weapon::Spear], off: What::Worn(Slot::Shield), spells: &[Spell::KNELL, Spell::MEND], branch: Branch::Bell },
    Calling { name: "SEXTON", about: "SCYTHE AND A STEADY HAND. HAS BURIED EVERYONE THEY KNOW.", perks: &[(Feast, 3), (Execute, 10)], arms: [Weapon::Scythe, Weapon::Dagger], off: What::Held(Held::Relic), spells: &[Spell::EMBER, Spell::MEND], branch: Branch::Shadow },
    Calling { name: "LAMPLIGHTER", about: "CHAIN LANTERN AND A FOLDED WARD. STILL DOES THE ROUNDS.", perks: &[(Oil, 60), (Burn, 2)], arms: [Weapon::Lantern, Weapon::Sword], off: What::Held(Held::Buckler), spells: &[Spell::EMBER, Spell::WARD, Spell::MEND], branch: Branch::Lore },
];
