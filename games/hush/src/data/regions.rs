//! The nine regions of the stair: how each is built, what walks it, what it looks like.

use super::foes::Kind;
use oz_core::model::Paint;

/// How a floor is laid out (see `sim::build`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// Small rooms, tight ways between.
    Rooms,
    /// Wide halls, half of them under water.
    Halls,
    /// One half the mirror of the other.
    Mirror,
    /// Winding clearings among trees.
    Wood,
    /// Caves joined to great square shops.
    Foundry,
    /// Streets, and houses to go into.
    Streets,
    /// Long white naves between pillars.
    Naves,
    /// Rings round a shaft, and bridges over it.
    Rings,
    /// Rooms far apart in nothing.
    Islands,
}

pub struct Region {
    pub name: &'static str,
    pub about: &'static str,
    pub layout: Layout,
    pub foes: [Kind; 5],
    pub lord: Kind,
    /// Walls, floor, ceiling, and what stands about.
    pub walls: Paint,
    pub floor: Paint,
    pub roof: Paint,
    pub trim: Paint,
    /// The dark between lamps, and the light of the lamps, sRGB.
    pub fog: [f32; 3],
    pub lamp: [f32; 3],
    /// How far one can see (metres), and how much light there is without a lamp.
    pub sight: f32,
    pub glow: f32,
    /// Metres from floor to ceiling, or none under an open dark.
    pub height: Option<f32>,
    /// What the floor's three tablets say.
    pub tablets: [&'static str; 3],
}

pub static REGIONS: [Region; 9] = [
    Region {
        name: "BONE CRYPT", about: "WHERE THE RINGERS ARE KEPT.", layout: Layout::Rooms,
        foes: [Kind::Rattlebone, Kind::BoneArcher, Kind::GraveMoth, Kind::Ghoul, Kind::Handful], lord: Kind::Choirless,
        walls: Paint::Rock, floor: Paint::Slate, roof: Paint::Dark, trim: Paint::Bone,
        fog: [0.030, 0.034, 0.045], lamp: [1.0, 0.72, 0.42], sight: 30.0, glow: 1.0, height: Some(3.4),
        tablets: [
            "HERE LIE THE RINGERS OF LOWMARCH, WHO KEPT THE HOURS. THEY KEEP THEM STILL.",
            "WE CARRIED HER PAST THIS STONE. SHE ASKED US WHAT IT SAID. WE TOLD HER IT SAID NOTHING.",
            "NINE BELLS WERE HUNG BELOW. THE TENTH WAS BROKEN. ASK WHY A TOWN THIS SMALL NEEDS NINE BELLS IT CANNOT HEAR.",
        ],
    },
    Region {
        name: "DROWNED HALLS", about: "THE WATER CAME IN ONE NIGHT. IT WAS LET IN.", layout: Layout::Halls,
        foes: [Kind::Drownling, Kind::EelWisp, Kind::Shellguard, Kind::LampEater, Kind::Veil], lord: Kind::Ferrywife,
        walls: Paint::Slate, floor: Paint::Tile, roof: Paint::Dark, trim: Paint::Shell,
        fog: [0.016, 0.045, 0.052], lamp: [0.62, 0.95, 0.88], sight: 36.0, glow: 1.2, height: Some(5.2),
        tablets: [
            "THE FLOOD WAS NO ACCIDENT. WATER CARRIES SOUND. WE NEEDED IT CARRIED UP.",
            "THE FERRYWIFE ROWED HER ACROSS AND WOULD NOT TAKE THE COIN. THEN SHE WOULD NOT ROW BACK.",
            "A CHILD'S HAND, PRESSED IN THE CLAY. UNDER IT, A NAME. SOMEONE HAS SCRATCHED THE NAME OUT, AND THEN, LATER, TRIED TO SCRATCH IT BACK.",
        ],
    },
    Region {
        name: "VAULT OF STOPPED CLOCKS", about: "EVERY ONE OF THEM STOPPED AT THE SAME MINUTE, BUT ONE.", layout: Layout::Mirror,
        foes: [Kind::CogHound, Kind::BrassSentry, Kind::SparkMite, Kind::Chimer, Kind::LateGuest], lord: Kind::Hourwarden,
        walls: Paint::Copper, floor: Paint::Metal, roof: Paint::Dark, trim: Paint::Gold,
        fog: [0.060, 0.042, 0.022], lamp: [1.0, 0.80, 0.45], sight: 36.0, glow: 1.2, height: Some(5.0),
        tablets: [
            "THE CLOCKWRIGHTS BUILT A WARDEN THAT NEVER SLEEPS, SO THAT SOMEONE ELSE COULD NEVER WAKE.",
            "THE BELL MUST BE STRUCK EACH NIGHT AT NINE. IF IT IS LATE SHE STIRS. IF SHE STIRS SHE CRIES. DO NOT LET IT BE LATE.",
            "MAINTENANCE: OILED THE WARDEN. WOUND THE BELL. HEARD THE CRYING AGAIN. REPORTED IT AS PIPES.",
        ],
    },
    Region {
        name: "MOTHWOOD", about: "A WOOD, UNDER THE GROUND, UNDER A SKY THAT IS NOT ONE.", layout: Layout::Wood,
        foes: [Kind::Bramblewolf, Kind::DustNurse, Kind::OwlKnight, Kind::Rootsnare, Kind::NotADeer], lord: Kind::LanternStag,
        walls: Paint::Leaf, floor: Paint::Shell, roof: Paint::Dark, trim: Paint::Wood,
        fog: [0.022, 0.040, 0.050], lamp: [0.70, 1.0, 0.72], sight: 38.0, glow: 1.5, height: None,
        tablets: [
            "NOBODY PLANTED THIS. SHE DREAMED OF OUTSIDE.",
            "CARVED IN A TREE, AT THE HEIGHT OF A CHILD'S ARM: I CAN SEE THE BIG HOUSE FROM HERE. THEY LEFT THE LAMP ON FOR ME.",
            "THE MOTHS ARE ALL THE LETTERS SHE WOULD HAVE WRITTEN.",
        ],
    },
    Region {
        name: "THE KILNS", about: "WHERE THE BELLS WERE POURED. STILL WARM.", layout: Layout::Foundry,
        foes: [Kind::SlagHulk, Kind::CinderImp, Kind::BellowsMan, Kind::Mouldling, Kind::PouringTick], lord: Kind::Bellfounder,
        walls: Paint::Brick, floor: Paint::Iron, roof: Paint::Dark, trim: Paint::Rust,
        fog: [0.075, 0.026, 0.014], lamp: [1.0, 0.45, 0.20], sight: 34.0, glow: 1.2, height: Some(5.6),
        tablets: [
            "BELL METAL: FOUR PARTS COPPER. ONE PART TIN. ONE THING SHE LOVED.",
            "THE FIRST BELL WE GAVE A DOLL. THE NINTH WE GAVE HER MOTHER'S VOICE. THAT IS WHY THE NINTH IS SO LOW.",
            "THE TENTH CRACKED WHEN WE POURED IT. HE HAD PUT HIS OWN HAND IN. HE SAID, LET IT TAKE FROM ME INSTEAD.",
        ],
    },
    Region {
        name: "LOWMARCH BELOW", about: "YOU KNOW THIS STREET.", layout: Layout::Streets,
        foes: [Kind::Sleepwalker, Kind::Neighbour, Kind::Taxman, Kind::Lamplighter, Kind::LongAunt], lord: Kind::OtherHesk,
        walls: Paint::Cream, floor: Paint::Rock, roof: Paint::Wood, trim: Paint::Wood,
        fog: [0.036, 0.034, 0.060], lamp: [1.0, 0.82, 0.52], sight: 40.0, glow: 1.5, height: None,
        tablets: [
            "THE TOWN AS SHE REMEMBERS IT. THE DOORS ARE TOO TALL. SHE WAS SIX.",
            "NOTICE: THE CHILD WHO LIVED AT THE WARDEN'S HOUSE NEVER LIVED AT THE WARDEN'S HOUSE. BY ORDER.",
            "ON THE BED, A LIST IN HESK'S HAND. THINGS I HAVE FORGOTTEN. IT IS BLANK. IT IS NINE PAGES LONG.",
        ],
    },
    Region {
        name: "SALT CHOIR", about: "THEY SANG SO LONG THEY SET.", layout: Layout::Naves,
        foes: [Kind::SaltNun, Kind::Hymnal, Kind::Choirling, Kind::PillarSaint, Kind::Organist], lord: Kind::Choirmother,
        walls: Paint::Cream, floor: Paint::Tile, roof: Paint::Cream, trim: Paint::Tile,
        fog: [0.150, 0.155, 0.170], lamp: [0.90, 0.95, 1.0], sight: 42.0, glow: 2.4, height: Some(7.5),
        tablets: [
            "THE CHOIR WAS HIRED TO SING SO THAT NO ONE UPSTAIRS WOULD HEAR HER.",
            "VERSE NINE IS NOT TO BE SUNG. VERSE NINE IS HER NAME.",
            "THE CHOIRMOTHER LOST HER VOICE THE DAY SHE LEARNED WHAT IT WAS FOR. SHE SINGS WITH THEIRS.",
        ],
    },
    Region {
        name: "UNRUNG TOWER", about: "A TOWER, UPSIDE DOWN. YOU ARE CLIMBING.", layout: Layout::Rings,
        foes: [Kind::Ropejack, Kind::Gargoyle, Kind::Clapper, Kind::Tongueless, Kind::Spinster], lord: Kind::Mae,
        walls: Paint::Steel, floor: Paint::Planks, roof: Paint::Dark, trim: Paint::Iron,
        fog: [0.020, 0.020, 0.032], lamp: [0.80, 0.74, 1.0], sight: 40.0, glow: 1.1, height: Some(6.5),
        tablets: [
            "IN A HAND YOU KNOW: I CUT THE FIRST TONGUE OUT AND SHE STOPPED CRYING. FOR THE FIRST TIME IN FORTY YEARS SHE STOPPED CRYING. I SAT DOWN ON THE STAIR AND I DID IT FOR HER.",
            "IN A HAND YOU KNOW: HESK SENT ANOTHER ONE. THEY FELL ON THE SECOND FLOOR. I CARRIED THEM UP. THEY WEIGH NOTHING. THEY ALL WEIGH NOTHING.",
            "IN A HAND YOU KNOW: IF YOU ARE READING THIS I DID NOT MANAGE TO KEEP YOU OUT. PLEASE. LET HER SLEEP WITHOUT IT.",
        ],
    },
    Region {
        name: "THE HUSH", about: "", layout: Layout::Islands,
        foes: [Kind::Hushling, Kind::Nothing, Kind::LateShadow, Kind::Hushling, Kind::Everyone], lord: Kind::FirstSleeper,
        walls: Paint::Dark, floor: Paint::Slate, roof: Paint::Dark, trim: Paint::Steel,
        fog: [0.006, 0.006, 0.010], lamp: [0.75, 0.80, 1.0], sight: 46.0, glow: 1.0, height: None,
        tablets: [
            "A BED. A SMALL ONE. THE BLANKET IS TUCKED IN ON ONE SIDE.",
            "WREN.",
            "THE LAMP IN THE BIG HOUSE IS STILL ON.",
        ],
    },
];

/// Regions, floors in each, and floors in all before the deep stair.
pub const COUNT: usize = 9;
pub const FLOORS: u16 = 3;
pub const BOTTOM: u16 = COUNT as u16 * FLOORS;

/// Which region a floor (from 1) is in. The deep stair goes round them again.
pub fn of(floor: u16) -> usize {
    let floor = floor.max(1) - 1;
    if floor < BOTTOM { usize::from(floor / FLOORS) } else { usize::from((floor - BOTTOM) / 5 * 4 + floor % 5) % COUNT }
}

/// Whether a guardian stands on it.
pub fn is_lords(floor: u16) -> bool {
    if floor <= BOTTOM { floor % FLOORS == 0 } else { (floor - BOTTOM) % 5 == 0 }
}

/// How strong things are on it: the level a delver should be.
pub fn level(floor: u16) -> f32 {
    1.0 + f32::from(floor.max(1) - 1) * 1.3
}

/// Things that go through any wall.
pub const WANDERERS: [Kind; 7] = [Kind::Pallbearer, Kind::Candlewight, Kind::HollowSquire, Kind::Stillstone, Kind::HungryChest, Kind::UnmadeBed, Kind::Piggyback];
