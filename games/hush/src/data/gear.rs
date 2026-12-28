//! What is worn and carried, and what makes one sword unlike the next: traits, and the
//! things with a name of their own.

use super::{
    arms::Weapon,
    charms::CHARMS,
    perks::{Perk::*, Perks},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Slot {
    Shield,
    Coat,
    Cap,
    Gloves,
    Boots,
}

impl Slot {
    pub const ALL: [Slot; 5] = [Slot::Shield, Slot::Coat, Slot::Cap, Slot::Gloves, Slot::Boots];

    pub fn name(self) -> &'static str {
        ["SHIELD", "COAT", "CAP", "GLOVES", "BOOTS"][self as usize]
    }

    /// What one of this tier is worth by itself.
    pub fn worth(self, tier: i32) -> Vec<(super::perks::Perk, i32)> {
        match self {
            Slot::Shield => vec![(Guard, 6 + tier * 3)],
            Slot::Coat => vec![(Armour, 2 + tier), (Life, tier * 4)],
            Slot::Cap => vec![(Spirit, 1 + tier), (Life, tier * 2)],
            Slot::Gloves => vec![(Might, 1 + tier), (Shake, tier)],
            Slot::Boots => vec![(Breath, 3 + tier * 3)],
        }
    }
}

/// What the tiers are made of, one for each region.
pub const STUFF: [&str; 10] = ["OLD", "IRON", "TARRED", "BRASS", "THORNWOOD", "KILN", "TOWN", "SALT", "ROPEBOUND", "QUIET"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Trait(pub u8);

pub struct TraitFacts {
    pub name: &'static str,
    pub on_arms: bool,
    pub on_worn: bool,
    pub perks: Perks,
}

const fn t(name: &'static str, on_arms: bool, on_worn: bool, perks: Perks) -> TraitFacts {
    TraitFacts { name, on_arms, on_worn, perks }
}

pub static TRAITS: [TraitFacts; 18] = [
    t("KEEN", true, false, &[(Might, 12)]),
    t("QUICK", true, false, &[(Haste, 10)]),
    t("HEAVY", true, false, &[(Shake, 25), (Heavy, 15)]),
    t("BURNING", true, false, &[(Burn, 3)]),
    t("FREEZING", true, false, &[(Chill, 3)]),
    t("WEEPING", true, false, &[(Bleed, 3)]),
    t("TOLLING", true, false, &[(Toll, 3)]),
    t("THIRSTY", true, false, &[(Leech, 1)]),
    t("STEADY", true, true, &[(Ease, 10)]),
    t("PATIENT", true, true, &[(Riposte, 20)]),
    t("CRUEL", true, true, &[(Execute, 15)]),
    t("LUCKY", true, true, &[(Gold, 20), (Find, 1)]),
    t("STOUT", false, true, &[(Life, 12)]),
    t("DEEP", false, true, &[(Spirit, 5)]),
    t("LIGHT", false, true, &[(Nimble, 10), (Stride, 3)]),
    t("THORNED", false, true, &[(Thorns, 40)]),
    t("BRIGHT", false, true, &[(Lore, 10)]),
    t("LISTENING", false, true, &[(Parry, 12), (Clean, 8)]),
];

impl Trait {
    pub fn facts(self) -> &'static TraitFacts {
        &TRAITS[usize::from(self.0) % TRAITS.len()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum What {
    Arm(Weapon),
    Worn(Slot),
    Charm(u8),
}

/// One thing in the pack.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Thing {
    pub id: u32,
    pub what: What,
    pub tier: u8,
    /// Bram's work on it.
    pub plus: u8,
    pub traits: Vec<Trait>,
    pub named: Option<u8>,
    pub fresh: bool,
    /// Marked as not for selling.
    pub kept: bool,
}

pub struct Named {
    pub name: &'static str,
    pub what: What,
    pub tale: &'static str,
    pub perks: Perks,
    /// The region it can be found in, or none: it is given or won, never found.
    pub from: Option<u8>,
}

const fn n(name: &'static str, what: What, from: Option<u8>, perks: Perks, tale: &'static str) -> Named {
    Named { name, what, tale, perks, from }
}
use What::{Arm, Worn};

/// Places in [`NAMED`] the story hands out.
pub mod given {
    pub const ORINS_PEN: u8 = 24;
    pub const VALES_BLADE: u8 = 25;
    pub const DROWNED_STAFF: u8 = 26;
    pub const STRAW_CROWN: u8 = 27;
    pub const WHAT_YOU_WERE: u8 = 28;
    pub const MAES_KNIFE: u8 = 29;
}

pub static NAMED: [Named; 30] = [
    n("SEXTON'S APOLOGY", Arm(Weapon::Mace), Some(1), &[(Shake, 40), (Feast, 5)], "SCRATCHED ON THE HAFT, SMALL: SORRY. SORRY. SORRY."),
    n("THE LONG GOODBYE", Arm(Weapon::Spear), Some(1), &[(Might, 14), (Bleed, 4)], "ROOK'S BROTHER CARRIED IT DOWN. ROOK CARRIED IT HALF WAY BACK."),
    n("HER OTHER SHOE", Worn(Slot::Boots), Some(1), &[(Nimble, 25), (Burst, 1)], "ONE BOOT. IT FITS EITHER FOOT. NOBODY COMES LOOKING."),
    n("WET MATCHES", Arm(Weapon::Lantern), Some(2), &[(Burn, 5), (Wildfire, 1)], "THEY LIGHT UNDER WATER. ONLY UNDER WATER, UNTIL NOW."),
    n("THE FERRYMAN'S SHARE", Worn(Slot::Coat), Some(2), &[(Life, 30), (Gold, 40)], "TWO COINS SEWN IN THE COLLAR, WHERE EYES WOULD BE."),
    n("LOW TIDE", Arm(Weapon::Hooks), Some(2), &[(Chill, 5), (Undertow, 1)], "THEY PULL. THEY HAVE ALWAYS PULLED."),
    n("NINE MINUTES EARLY", Arm(Weapon::Dagger), Some(3), &[(Haste, 22), (Longshadow, 1)], "IT ARRIVES BEFORE YOU DECIDE TO."),
    n("THE STOPPED HAND", Worn(Slot::Gloves), Some(3), &[(Stillness, 1), (Parry, 20)], "A CLOCK'S. THE LONG ONE."),
    n("OVERTIME", Arm(Weapon::Axe), Some(3), &[(Might, 18), (Ease, 25)], "THE WARDEN'S SPARE. IT DOES NOT TIRE, AND NOW NOR DO YOU."),
    n("WINTER ANTLER", Arm(Weapon::Bow), Some(4), &[(Chill, 5), (Backstab, 30)], "STRUNG WITH A SINGLE WHITE HAIR."),
    n("COAT OF WINGS", Worn(Slot::Coat), Some(4), &[(Nimble, 30), (NightEye, 1), (Stride, 8)], "TEN THOUSAND MOTHS AGREED TO THIS. ASK THEM WHY."),
    n("VEX'S EMPTY CHAIR", Worn(Slot::Shield), Some(4), &[(Mirror, 1), (Guard, 20)], "THE SEAT OF IT, ANYWAY. SOMEONE SAT HERE FOR A LONG TIME AND WON."),
    n("THE TENTH BELL", Arm(Weapon::Handbell), Some(5), &[(Echo, 1), (Toll, 5)], "POURED, BROKEN AND BURIED. THEY ONLY EVER TOLD THE TOWN ABOUT NINE."),
    n("KILNHEART", Worn(Slot::Gloves), Some(5), &[(Burn, 5), (Halo, 1)], "YOUR HANDS WILL NEVER BE COLD AGAIN. THINK ABOUT THAT."),
    n("SLAGTOOTH", Arm(Weapon::Greatblade), Some(5), &[(Heavy, 35), (Quake, 1)], "NOBODY FORGED IT. IT WAS WHAT WAS LEFT."),
    n("THE GOOD SCISSORS", Arm(Weapon::Hooks), Some(6), &[(Bleed, 5), (Rhythm, 1)], "FOR CLOTH ONLY. SOMEBODY'S MOTHER IS GOING TO BE FURIOUS."),
    n("SUNDAY CAP", Worn(Slot::Cap), Some(6), &[(Lesson, 25), (Sip, 2)], "WORN ONCE A WEEK FOR FORTY YEARS, AND ONCE MORE."),
    n("A RECEIPT", Worn(Slot::Shield), Some(6), &[(Thorns, 150), (Guard, 10)], "PAID IN FULL. THEY WILL WANT TO SEE IT."),
    n("LOT'S WIFE", Arm(Weapon::Scythe), Some(7), &[(Execute, 40), (Reaper, 1)], "DO NOT LOOK BACK AT WHAT IT CUT."),
    n("THE HIGH NOTE", Arm(Weapon::Staff), Some(7), &[(Lore, 25), (Twin, 1)], "ONLY CHILDREN AND DOGS CAN HEAR IT. AND THEM."),
    n("KNEELING BOOTS", Worn(Slot::Boots), Some(7), &[(Breath, 30), (Mending, 6)], "WORN THROUGH AT THE TOES."),
    n("SLACK ROPE", Worn(Slot::Gloves), Some(8), &[(Unheld, 1), (Haste, 12)], "NINE KNOTS, EACH ONE CUT."),
    n("THE UNRUNG", Arm(Weapon::Sword), Some(8), &[(Might, 20), (Shake, 30), (Softfoot, 1)], "IT MAKES NO SOUND WHEN IT LANDS. NOTHING IT TOUCHES DOES EITHER."),
    n("WHAT THE DARK WORE", Worn(Slot::Coat), Some(9), &[(Armour, 12), (Glass, 1)], "PUT IT ON. THERE. NOW IT HAS SOMEONE."),
    n("ORIN'S PEN", Arm(Weapon::Staff), None, &[(Lore, 30), (Thrift, 25), (Bloodink, 1)], "THE BOOK WAS NEVER BLANK. HE WAS WRITING IN WHAT WAS LEFT."),
    n("THE OTHER VALE", Arm(Weapon::Greatblade), None, &[(Might, 22), (Riposte, 40), (Wrath, 1)], "TWO SISTERS ORDERED TWO SWORDS. ONE WAS NEVER COLLECTED."),
    n("DEBTS OF THE DROWNED", Arm(Weapon::Staff), None, &[(Chill, 5), (Lore, 15), (Undertow, 1)], "EVERY NAME IN THE LEDGER, CARVED SMALLER AND SMALLER."),
    n("STRAW CROWN", Worn(Slot::Cap), None, &[(Might, 15), (Haste, 10), (Clean, 25), (Parry, 25)], "ITCHES. AS IT SHOULD."),
    n("WHAT YOU WERE", Arm(Weapon::Sword), None, &[(Might, 25), (Leech, 2), (Rhythm, 1)], "YOUR OWN SWORD, FROM THE LAST TIME. YOU LEFT IT IN SOMEONE."),
    n("MAE'S KNIFE", Arm(Weapon::Dagger), None, &[(Might, 20), (Riposte, 60), (Clean, 30), (Longshadow, 1)], "FOR CUTTING TONGUES OUT OF BELLS, AND BREAD. MOSTLY BREAD."),
];

impl Thing {
    pub fn name(&self) -> String {
        let plus = if self.plus > 0 { format!(" +{}", self.plus) } else { String::new() };
        if let Some(named) = self.named {
            return format!("{}{plus}", NAMED[usize::from(named) % NAMED.len()].name);
        }
        let stuff = STUFF[usize::from(self.tier).min(STUFF.len() - 1)];
        let first = self.traits.first().map_or(String::new(), |t| format!("{} ", t.facts().name));
        match self.what {
            What::Arm(w) => format!("{first}{stuff} {}{plus}", w.facts().name),
            What::Worn(s) => format!("{first}{stuff} {}{plus}", s.name()),
            What::Charm(c) => CHARMS[usize::from(c) % CHARMS.len()].name.into(),
        }
    }

    pub fn about(&self) -> &'static str {
        match (self.named, self.what) {
            (Some(named), _) => NAMED[usize::from(named) % NAMED.len()].tale,
            (_, What::Arm(w)) => w.facts().about,
            (_, What::Charm(c)) => CHARMS[usize::from(c) % CHARMS.len()].about,
            _ => "",
        }
    }

    /// 0 plain, 1 one trait, 2 two, 3 three, 4 a name of its own.
    pub fn rarity(&self) -> u8 {
        if self.named.is_some() || matches!(self.what, What::Charm(_)) { 4 } else { self.traits.len().min(3) as u8 }
    }

    /// Tier with Bram's work on it.
    pub fn strength(&self) -> f32 {
        f32::from(self.tier) + f32::from(self.plus) * 0.34
    }

    /// A weapon's harm for each blow, before whoever swings it.
    pub fn harm(&self) -> f32 {
        if let What::Arm(w) = self.what { w.facts().harm * (1.0 + 0.24 * self.strength()) } else { 0.0 }
    }

    pub fn perks(&self) -> Vec<(super::perks::Perk, i32)> {
        let mut all = match self.what {
            What::Worn(slot) => slot.worth(i32::from(self.tier) + i32::from(self.plus) / 2),
            What::Charm(c) => CHARMS[usize::from(c) % CHARMS.len()].perks.to_vec(),
            What::Arm(_) => Vec::new(),
        };
        all.extend(self.traits.iter().flat_map(|t| t.facts().perks.iter().copied()));
        if let Some(named) = self.named {
            all.extend_from_slice(NAMED[usize::from(named) % NAMED.len()].perks);
        }
        all
    }

    pub fn price(&self) -> u32 {
        let tier = u32::from(self.tier) + 1;
        let base = 12 * tier * tier + 18 * tier;
        base * (1 + u32::from(self.rarity())) + u32::from(self.plus) * 20 * tier
    }
}

/// Things that are used up. Kept as a count each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Use {
    Tonic,
    Cordial,
    Oil,
    Bread,
    Bellcord,
    Firepot,
    Saltbag,
    Whistle,
}

impl Use {
    pub const ALL: [Use; 8] = [Use::Tonic, Use::Cordial, Use::Oil, Use::Bread, Use::Bellcord, Use::Firepot, Use::Saltbag, Use::Whistle];

    /// Name, what it does, its price on the first floor, how many can be carried.
    pub fn facts(self) -> (&'static str, &'static str, u32, u8) {
        match self {
            Use::Tonic => ("TONIC", "HEALS 45% OF ALL LIFE. TAKES A MOMENT TO DRINK.", 25, 8),
            Use::Cordial => ("BLUE CORDIAL", "BRINGS BACK 60% OF ALL SPIRIT.", 30, 6),
            Use::Oil => ("LAMP OIL", "FILLS THE LAMP HALF WAY.", 12, 6),
            Use::Bread => ("NESS'S BREAD", "BREATH RETURNS TWICE AS FAST FOR A MINUTE, AND SOME LIFE WITH IT.", 18, 6),
            Use::Bellcord => ("BELLCORD", "PULL IT, AND WAKE AT THE WELL. EVERYTHING COMES WITH YOU.", 60, 3),
            Use::Firepot => ("FIREPOT", "THROW IT. THE FLOOR BURNS WHERE IT BREAKS.", 22, 9),
            Use::Saltbag => ("BAG OF SALT", "A HANDFUL AT YOUR FEET. NOTHING DEAD CAN STAND IT.", 28, 5),
            Use::Whistle => ("TIN WHISTLE", "EVERYTHING NEAR COMES TO LOOK. OR EVERYTHING FAR AWAY LEAVES YOU ALONE.", 15, 5),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_things_the_story_gives_are_where_it_looks_for_them() {
        let name = |i: u8| NAMED[usize::from(i)].name;
        assert_eq!(name(given::ORINS_PEN), "ORIN'S PEN");
        assert_eq!(name(given::VALES_BLADE), "THE OTHER VALE");
        assert_eq!(name(given::DROWNED_STAFF), "DEBTS OF THE DROWNED");
        assert_eq!(name(given::STRAW_CROWN), "STRAW CROWN");
        assert_eq!(name(given::WHAT_YOU_WERE), "WHAT YOU WERE");
        assert_eq!(name(given::MAES_KNIFE), "MAE'S KNIFE");
        assert!(NAMED.iter().enumerate().all(|(i, n)| n.from.is_none() == (i >= 24)));
    }
}
