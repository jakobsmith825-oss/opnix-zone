//! Weapons: what each blow of each string does, in seconds and metres.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Element {
    #[default]
    None,
    Fire,
    Frost,
    /// Sound: it fills a foe's head until it reels.
    Toll,
    Blood,
    /// What lamps and moths are made of.
    Light,
}

impl Element {
    pub fn name(self) -> &'static str {
        ["IRON", "FIRE", "FROST", "THE TOLL", "BLEEDING", "LIGHT"][self as usize]
    }
}

/// How a blow travels: what the hands show and what it can reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Path {
    Left,
    Right,
    Over,
    Up,
    Thrust,
    Spin,
    Slam,
    Shot,
}

/// What the last blow of a string, or a heavy one, does besides harm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Special {
    None,
    /// Hits all round.
    Round,
    /// Throws a small foe back.
    Shove,
    /// Goes through everything in a line.
    Pierce,
    /// Leaves an open wound.
    Wound,
    /// Shakes the ground: hits what stands near, wherever it stands.
    Ground,
    /// Sends the blow on as a wave.
    Wave,
    /// Drags the foe closer.
    Hook,
    /// Three at once.
    Fan,
    /// Sets the ground on fire.
    Embers,
    /// Rings: every foe near takes toll.
    Ring,
}

#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub path: Path,
    /// Of the weapon's own harm.
    pub harm: f32,
    /// Of the weapon's own wind-up and rest.
    pub wind: f32,
    pub rest: f32,
    /// Metres it carries the hands forward.
    pub step: f32,
    pub special: Special,
}

const fn blow(path: Path, harm: f32, wind: f32, rest: f32, step: f32) -> Blow {
    Blow { path, harm, wind, rest, step, special: Special::None }
}
const fn ends(path: Path, harm: f32, wind: f32, rest: f32, step: f32, special: Special) -> Blow {
    Blow { path, harm, wind, rest, step, special }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Weapon {
    Dagger,
    Sword,
    Axe,
    Spear,
    Mace,
    Bow,
    Staff,
    Handbell,
    Greatblade,
    Scythe,
    Hooks,
    Lantern,
    Shortsword,
    Rapier,
    Flail,
    Maul,
    Crossbow,
    Halberd,
}

pub struct Facts {
    pub name: &'static str,
    pub about: &'static str,
    pub harm: f32,
    /// How much of a stance one blow breaks.
    pub shake: f32,
    pub breath: f32,
    /// Seconds from the press to the blow, and from the blow to the next.
    pub wind: f32,
    pub rest: f32,
    pub reach: f32,
    /// Degrees to each side.
    pub arc: f32,
    pub element: Element,
    /// It shoots: metres a second.
    pub shot: f32,
    pub two_hands: bool,
    pub string: &'static [Blow],
    pub heavy: Blow,
}

use Path::*;

impl Weapon {
    pub const ALL: [Weapon; 18] = [
        Weapon::Dagger, Weapon::Sword, Weapon::Axe, Weapon::Spear, Weapon::Mace, Weapon::Bow,
        Weapon::Staff, Weapon::Handbell, Weapon::Greatblade, Weapon::Scythe, Weapon::Hooks, Weapon::Lantern,
        Weapon::Shortsword, Weapon::Rapier, Weapon::Flail, Weapon::Maul, Weapon::Crossbow, Weapon::Halberd,
    ];

    pub fn facts(self) -> &'static Facts {
        &FACTS[self as usize]
    }
}

const PLAIN: Facts = Facts {
    name: "", about: "", harm: 10.0, shake: 1.0, breath: 10.0, wind: 0.16, rest: 0.26, reach: 2.4, arc: 55.0,
    element: Element::None, shot: 0.0, two_hands: false, string: &[], heavy: blow(Over, 2.0, 2.0, 1.6, 0.6),
};

static FACTS: [Facts; 18] = [
    Facts {
        name: "DAGGER", about: "FOUR QUICK CUTS. ANSWERS A CLEAN DODGE BEST OF ALL, AND LOVES A TURNED BACK.",
        harm: 5.5, shake: 0.6, breath: 6.0, wind: 0.09, rest: 0.15, reach: 2.0, arc: 45.0,
        string: &[blow(Right, 0.9, 1.0, 1.0, 0.3), blow(Left, 0.9, 0.9, 1.0, 0.3), blow(Right, 1.0, 0.9, 1.0, 0.3), ends(Thrust, 1.7, 1.5, 1.7, 0.7, Special::Wound)],
        heavy: ends(Thrust, 2.6, 2.6, 2.0, 1.5, Special::Wound), ..PLAIN
    },
    Facts {
        name: "SWORD", about: "HONEST AND EVEN. THREE BLOWS, THE LAST ALL THE WAY ROUND.",
        harm: 9.5, shake: 1.2, breath: 10.0, wind: 0.15, rest: 0.24, reach: 2.5, arc: 58.0,
        string: &[blow(Right, 1.0, 1.0, 1.0, 0.4), blow(Left, 1.0, 0.9, 1.0, 0.4), ends(Spin, 1.5, 1.4, 1.5, 0.3, Special::Round)],
        heavy: blow(Over, 2.3, 2.2, 1.6, 0.9), ..PLAIN
    },
    Facts {
        name: "AXE", about: "SLOW, AND NOTHING STAYS STANDING. SPEND YOUR BREATH WELL.",
        harm: 16.0, shake: 3.0, breath: 17.0, wind: 0.28, rest: 0.36, reach: 2.4, arc: 60.0,
        string: &[blow(Right, 1.0, 1.0, 1.0, 0.5), ends(Over, 1.6, 1.2, 1.4, 0.5, Special::Ground)],
        heavy: ends(Slam, 2.3, 2.0, 1.6, 0.6, Special::Ground), ..PLAIN
    },
    Facts {
        name: "SPEAR", about: "KEEPS THE DARK AT ARM'S LENGTH. THE LAST THRUST GOES THROUGH.",
        harm: 9.5, shake: 1.1, breath: 10.0, wind: 0.17, rest: 0.26, reach: 3.7, arc: 18.0, two_hands: true,
        string: &[blow(Thrust, 1.0, 1.0, 1.0, 0.2), blow(Thrust, 1.0, 0.9, 1.0, 0.2), ends(Thrust, 1.6, 1.5, 1.5, 0.9, Special::Pierce)],
        heavy: ends(Spin, 1.9, 2.0, 1.5, 0.0, Special::Round), ..PLAIN
    },
    Facts {
        name: "MACE", about: "MADE FOR THINGS THAT WEAR SHELLS. THE LAST BLOW THROWS THEM BACK.",
        harm: 11.5, shake: 3.2, breath: 14.0, wind: 0.22, rest: 0.32, reach: 2.2, arc: 50.0,
        string: &[blow(Right, 1.0, 1.0, 1.0, 0.4), blow(Left, 1.0, 1.0, 1.0, 0.4), ends(Up, 1.5, 1.4, 1.5, 0.5, Special::Shove)],
        heavy: ends(Slam, 2.0, 2.1, 1.7, 0.5, Special::Ground), ..PLAIN
    },
    Facts {
        name: "BOW", about: "ONE ARROW, THEN ANOTHER, THEN THREE. HOLD FOR ONE THAT GOES THROUGH.",
        harm: 8.5, shake: 0.7, breath: 8.0, wind: 0.24, rest: 0.26, reach: 26.0, arc: 4.0, shot: 26.0, two_hands: true,
        string: &[blow(Shot, 1.0, 1.0, 1.0, 0.0), blow(Shot, 1.0, 0.9, 1.0, 0.0), ends(Shot, 0.8, 1.5, 1.6, 0.0, Special::Fan)],
        heavy: ends(Shot, 2.6, 2.8, 1.6, 0.0, Special::Pierce), ..PLAIN
    },
    Facts {
        name: "STAFF", about: "THROWS LITTLE LIGHTS, AND EVERY THIRD ONE BREAKS OPEN. SPELLS LIKE IT.",
        harm: 7.0, shake: 0.7, breath: 6.0, wind: 0.17, rest: 0.26, reach: 20.0, arc: 5.0, shot: 17.0, element: Element::Light, two_hands: true,
        string: &[blow(Shot, 1.0, 1.0, 1.0, 0.0), blow(Shot, 1.0, 1.0, 1.0, 0.0), ends(Shot, 1.7, 1.6, 1.6, 0.0, Special::Ring)],
        heavy: ends(Slam, 2.2, 2.4, 1.6, 0.0, Special::Wave), ..PLAIN
    },
    Facts {
        name: "HAND BELL", about: "LITTLE HARM AND A GREAT DEAL OF NOISE. WHAT HEARS IT CANNOT KEEP ITS FEET.",
        harm: 6.5, shake: 2.2, breath: 9.0, wind: 0.17, rest: 0.27, reach: 2.6, arc: 75.0, element: Element::Toll,
        string: &[blow(Right, 1.0, 1.0, 1.0, 0.3), blow(Left, 1.0, 1.0, 1.0, 0.3), ends(Up, 1.6, 1.5, 1.7, 0.0, Special::Ring)],
        heavy: ends(Slam, 2.0, 2.2, 1.7, 0.0, Special::Ring), ..PLAIN
    },
    Facts {
        name: "PARISH BLADE", about: "TALLER THAN A CHILD. EVERY SWING IS A DECISION.",
        harm: 19.0, shake: 3.4, breath: 20.0, wind: 0.36, rest: 0.40, reach: 3.2, arc: 72.0, two_hands: true,
        string: &[blow(Right, 1.0, 1.0, 1.0, 0.7), blow(Left, 1.05, 0.85, 1.0, 0.7), ends(Over, 1.7, 1.2, 1.4, 0.8, Special::Wave)],
        heavy: ends(Spin, 2.0, 1.7, 1.6, 0.5, Special::Round), ..PLAIN
    },
    Facts {
        name: "SCYTHE", about: "WIDE AND LOW. IT WAS FOR WHEAT. IT FINDS A WAY PAST ANY SHIELD.",
        harm: 12.0, shake: 1.6, breath: 13.0, wind: 0.25, rest: 0.29, reach: 3.0, arc: 85.0, element: Element::Blood, two_hands: true,
        string: &[blow(Right, 1.0, 1.0, 1.0, 0.4), blow(Left, 1.0, 0.9, 1.0, 0.4), ends(Spin, 1.4, 1.3, 1.4, 0.6, Special::Wound)],
        heavy: ends(Left, 2.0, 2.0, 1.5, 0.4, Special::Hook), ..PLAIN
    },
    Facts {
        name: "TWIN HOOKS", about: "FIVE BLOWS IN A BREATH AND A HALF. THE LAST ONE BRINGS THEM TO YOU.",
        harm: 6.8, shake: 0.9, breath: 7.5, wind: 0.11, rest: 0.16, reach: 2.2, arc: 60.0, two_hands: true,
        string: &[blow(Right, 0.9, 1.0, 1.0, 0.4), blow(Left, 0.9, 0.8, 0.9, 0.4), blow(Right, 0.9, 0.8, 0.9, 0.4), blow(Left, 0.9, 0.8, 1.0, 0.4), ends(Over, 1.8, 1.7, 1.8, 0.4, Special::Hook)],
        heavy: ends(Spin, 2.2, 2.4, 1.8, 1.0, Special::Round), ..PLAIN
    },
    Facts {
        name: "CHAIN LANTERN", about: "THE OLD LAMPLIGHTERS SWUNG THEIRS. WHAT IT TOUCHES STAYS LIT.",
        harm: 9.0, shake: 1.5, breath: 12.0, wind: 0.24, rest: 0.28, reach: 3.5, arc: 65.0, element: Element::Fire,
        string: &[blow(Right, 1.0, 1.0, 1.0, 0.2), blow(Left, 1.0, 1.0, 1.0, 0.2), ends(Over, 1.5, 1.3, 1.5, 0.2, Special::Embers)],
        heavy: ends(Spin, 1.8, 2.0, 1.6, 0.0, Special::Embers), ..PLAIN
    },
    Facts {
        name: "SHORT SWORD", about: "SHORT ENOUGH TO USE IN A STAIRWELL. AT HOME IN EITHER HAND, AND BEST IN BOTH.",
        harm: 7.4, shake: 0.9, breath: 7.5, wind: 0.11, rest: 0.18, reach: 2.2, arc: 52.0,
        string: &[blow(Left, 0.95, 1.0, 1.0, 0.4), blow(Right, 0.95, 0.9, 1.0, 0.4), blow(Left, 1.0, 0.9, 1.0, 0.4), ends(Thrust, 1.6, 1.4, 1.5, 0.8, Special::Pierce)],
        heavy: ends(Thrust, 2.2, 2.0, 1.6, 1.4, Special::Shove), ..PLAIN
    },
    Facts {
        name: "RAPIER", about: "THIN, LONG AND RUDE. IT GOES THROUGH THE SMALL HOLE IN THE BIG THING.",
        harm: 7.8, shake: 0.7, breath: 7.5, wind: 0.12, rest: 0.20, reach: 3.0, arc: 20.0,
        string: &[blow(Thrust, 1.0, 1.0, 1.0, 0.4), blow(Thrust, 1.0, 0.8, 0.9, 0.4), ends(Thrust, 1.8, 1.5, 1.6, 1.3, Special::Pierce)],
        heavy: ends(Thrust, 2.8, 2.6, 1.9, 2.2, Special::Wound), ..PLAIN
    },
    Facts {
        name: "FLAIL", about: "NOBODY KNOWS WHERE THE BALL WILL BE. IT GOES ROUND THE SIDES OF A GUARD.",
        harm: 12.0, shake: 2.6, breath: 13.0, wind: 0.26, rest: 0.28, reach: 2.8, arc: 80.0,
        string: &[blow(Left, 1.0, 1.0, 0.9, 0.4), blow(Right, 1.0, 0.7, 0.9, 0.4), ends(Over, 1.7, 1.1, 1.5, 0.5, Special::Ground)],
        heavy: ends(Spin, 1.9, 1.9, 1.6, 0.4, Special::Round), ..PLAIN
    },
    Facts {
        name: "GRAVE MAUL", about: "FOR DRIVING IN THE CORNER POSTS. LIFT WITH THE KNEES.",
        harm: 23.0, shake: 5.0, breath: 24.0, wind: 0.44, rest: 0.46, reach: 2.8, arc: 60.0, two_hands: true,
        string: &[blow(Right, 1.0, 1.0, 1.0, 0.6), ends(Slam, 1.7, 1.1, 1.4, 0.6, Special::Ground)],
        heavy: ends(Slam, 2.4, 1.8, 1.6, 0.8, Special::Wave), ..PLAIN
    },
    Facts {
        name: "HAND CROSSBOW", about: "A BOLT BETWEEN TWO BLOWS. PUT IT IN THE OTHER HAND AND SEE THEIR FACES.",
        harm: 7.6, shake: 1.0, breath: 7.0, wind: 0.13, rest: 0.42, reach: 18.0, arc: 5.0, shot: 30.0,
        string: &[blow(Shot, 1.0, 1.0, 1.0, 0.0), ends(Shot, 1.3, 1.3, 1.2, 0.0, Special::Pierce)],
        heavy: ends(Shot, 0.9, 2.4, 1.4, 0.0, Special::Fan), ..PLAIN
    },
    Facts {
        name: "HALBERD", about: "AN AXE FOR THOSE WHO HAVE MET WHAT IS DOWN HERE AND WOULD RATHER NOT AGAIN.",
        harm: 14.0, shake: 2.2, breath: 15.0, wind: 0.29, rest: 0.32, reach: 3.9, arc: 48.0, two_hands: true,
        string: &[blow(Thrust, 0.9, 0.9, 0.9, 0.3), blow(Right, 1.1, 1.0, 1.0, 0.4), ends(Over, 1.7, 1.2, 1.4, 0.6, Special::Hook)],
        heavy: ends(Spin, 1.9, 2.0, 1.6, 0.2, Special::Round), ..PLAIN
    },
];
