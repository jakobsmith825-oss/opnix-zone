//! What a level is: a list of pieces on a half-metre grid, plus a name and a world.
//!
//! The campaign, the editor, saved files, share codes and levels sent to a friend are all this
//! same struct. Each kind of piece describes its own numbers in [`Kind::params`], and the
//! editor builds its panel from that, so a new piece needs no editor code.

use bevy::prelude::*;

/// What a surface is made of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Skin {
    #[default]
    Track,
    Accent,
    Ice,
    Grip,
    Wall,
    Bouncy,
    /// Glowing edge strips; drawn, never solid.
    Trim,
}

impl Skin {
    /// The ones a player can pick.
    pub const ALL: [Skin; 6] = [Skin::Track, Skin::Accent, Skin::Ice, Skin::Grip, Skin::Wall, Skin::Bouncy];

    pub fn title(self) -> &'static str {
        ["TRACK", "ACCENT", "ICE", "GRIP", "WALL", "BOUNCY", "TRIM"][self as usize]
    }

    /// (friction, bounce)
    pub fn feel(self) -> (f32, f32) {
        match self {
            Skin::Ice => (0.09, 0.25),
            Skin::Grip => (2.4, 0.1),
            Skin::Wall => (0.35, 0.45),
            Skin::Bouncy => (1.0, 0.98),
            _ => (1.25, 0.38),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Kind {
    Box,
    Ramp,
    Hill,
    Stairs,
    Wave,
    Bend,
    Spiral,
    Loop,
    Pipe,
    PipeBend,
    Tube,
    Disc,
    Dome,
    Bowl,
    Ring,
    Belt,
    Turntable,
    Mover,
    Spinner,
    Crumble,
    Blinker,
    Crusher,
    Hammer,
    Wheel,
    Bumper,
    Gate,
    Boost,
    Hoop,
    Spring,
    Cannon,
    Fan,
    Gravity,
    Slow,
    Magnet,
    Laser,
    Switch,
    Warp,
    Check,
    Goal,
    Gem,
    Clock,
    Power,
    Relic,
    Decor,
    Light,
    Start,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    /// Half metres.
    Half,
    /// Tenths of a second.
    Tenth,
    Raw,
}

/// One number of a piece.
pub struct Param {
    pub name: &'static str,
    pub unit: Unit,
    pub min: i16,
    pub max: i16,
    pub default: i16,
}

const fn half(name: &'static str, min: i16, max: i16, default: i16) -> Param {
    Param { name, unit: Unit::Half, min, max, default }
}
const fn tenth(name: &'static str, min: i16, max: i16, default: i16) -> Param {
    Param { name, unit: Unit::Tenth, min, max, default }
}
const fn raw(name: &'static str, min: i16, max: i16, default: i16) -> Param {
    Param { name, unit: Unit::Raw, min, max, default }
}

pub const MAX_PARAMS: usize = 7;

impl Kind {
    pub const ALL: [Kind; 46] = [
        Kind::Box, Kind::Ramp, Kind::Hill, Kind::Stairs, Kind::Wave, Kind::Bend, Kind::Spiral, Kind::Loop, Kind::Pipe, Kind::PipeBend, Kind::Tube, Kind::Disc, Kind::Dome, Kind::Bowl, Kind::Ring, Kind::Belt, Kind::Turntable, Kind::Mover, Kind::Spinner, Kind::Crumble, Kind::Blinker, Kind::Crusher, Kind::Hammer, Kind::Wheel, Kind::Bumper, Kind::Gate, Kind::Boost, Kind::Hoop, Kind::Spring, Kind::Cannon, Kind::Fan, Kind::Gravity, Kind::Slow, Kind::Magnet, Kind::Laser, Kind::Switch, Kind::Warp, Kind::Check, Kind::Goal, Kind::Gem, Kind::Clock, Kind::Power, Kind::Relic, Kind::Decor, Kind::Light, Kind::Start,
    ];

    pub fn title(self) -> &'static str {
        [
            "BLOCK", "RAMP", "HILL", "STAIRS", "WAVE", "BEND", "SPIRAL", "LOOP", "HALF-PIPE", "PIPE BEND", "TUNNEL", "DISC", "DOME", "BOWL", "ARCH", "CONVEYOR", "TURNTABLE", "MOVING PLATFORM", "SPINNER", "CRUMBLING TILE", "BLINKING TILE", "CRUSHER", "HAMMER", "FERRIS WHEEL", "BUMPER", "GATE", "BOOST PAD", "BOOST RING", "SPRING", "CANNON", "FAN", "GRAVITY FIELD", "THICK AIR", "MAGNET", "LASER", "SWITCH", "WARP", "CHECKPOINT", "GOAL", "GEM", "CLOCK", "POWER-UP", "RELIC", "DECORATION", "LIGHT", "START",
        ][self as usize]
    }

    pub fn blurb(self) -> &'static str {
        match self {
            Kind::Box => "FLOOR, WALL OR STEP",
            Kind::Ramp => "A STRAIGHT SLOPE",
            Kind::Hill => "A SLOPE THAT EASES IN AND OUT",
            Kind::Bend => "A QUARTER TURN. BANK IT TO HOLD SPEED",
            Kind::Loop => "NEEDS SPEED: PUT A BOOST BEFORE IT",
            Kind::Pipe => "ROLL UP THE SIDES",
            Kind::Disc => "A ROUND PLATFORM",
            Kind::Dome => "A MOUND TO ROLL OVER OR AROUND",
            Kind::Boost => "PUSHES THE WAY ITS ARROWS POINT",
            Kind::Spring => "THROWS YOU UP",
            Kind::Bumper => "KNOCKS YOU AWAY",
            Kind::Fan => "WIND: UP OR ALONG",
            Kind::Mover => "SLIDES THERE AND BACK",
            Kind::Spinner => "SWEEPING ARMS",
            Kind::Crumble => "DROPS AFTER YOU TOUCH IT",
            Kind::Gate => "OPENED BY A SWITCH. CHANNEL 0: BY EVERY GEM",
            Kind::Switch => "OPENS GATES ON ITS CHANNEL. 0 SECONDS: FOR GOOD",
            Kind::Warp => "SENDS YOU ELSEWHERE AT THE SAME SPEED",
            Kind::Check => "FALL AND YOU COME BACK HERE",
            Kind::Goal => "OPENS ONCE EVERY GEM IS TAKEN",
            Kind::Gem => "THE GOAL NEEDS THEM ALL",
            Kind::Clock => "TAKES SECONDS OFF YOUR TIME",
            Kind::Power => "0 SURGE   1 LEAP   2 FEATHER",
            Kind::Relic => "ONE PER LEVEL. HIDE IT WELL",
            Kind::Stairs => "BOUNCY GOING DOWN, JUMPY GOING UP",
            Kind::Wave => "ROLLING BUMPS. SPEED MAKES THEM JUMPS",
            Kind::Spiral => "A BEND THAT KEEPS GOING, UP OR DOWN",
            Kind::PipeBend => "A HALF-PIPE ROUND A CORNER",
            Kind::Tube => "ROLL ANYWHERE, EVEN THE CEILING",
            Kind::Bowl => "FALL IN, SWIRL, CLIMB OUT",
            Kind::Ring => "A HOOP TO JUMP THROUGH",
            Kind::Belt => "CARRIES YOU THE WAY IT RUNS",
            Kind::Turntable => "A FLOOR THAT TURNS UNDER YOU",
            Kind::Blinker => "THERE, THEN NOT THERE, ON A BEAT",
            Kind::Crusher => "SLAMS DOWN ON A BEAT",
            Kind::Hammer => "SWINGS ACROSS THE WAY",
            Kind::Wheel => "PLATFORMS RIDING ROUND A WHEEL",
            Kind::Hoop => "FLY THROUGH FOR A PUSH",
            Kind::Cannon => "ROLL IN, FLY OUT. AIM IT WITH THE KNOBS",
            Kind::Gravity => "CHANGES HOW HEAVY YOU ARE. BELOW ZERO: UP",
            Kind::Slow => "DRAGS ON ANYTHING FAST",
            Kind::Magnet => "PULLS YOU IN. BELOW ZERO: PUSHES AWAY",
            Kind::Laser => "TOUCH IT AND YOU GO BACK. BLINKS ON A BEAT",
            Kind::Decor => "SCENERY. NOT SOLID",
            Kind::Light => "A LAMP OF ANY COLOR",
            Kind::Start => "WHERE THE RUN BEGINS",
        }
    }

    pub fn params(self) -> &'static [Param] {
        const BOX: &[Param] = &[half("WIDTH", 1, 80, 8), half("HEIGHT", 1, 80, 1), half("LENGTH", 1, 80, 8)];
        const RAMP: &[Param] = &[half("WIDTH", 1, 80, 8), half("RISE", -60, 60, 4), half("LENGTH", 2, 80, 12)];
        const BEND: &[Param] = &[half("RADIUS", 6, 80, 16), half("WIDTH", 2, 40, 8), raw("BANK", 0, 60, 0), half("RISE", -60, 60, 0), raw("LEFT / RIGHT", 0, 1, 1)];
        const LOOP: &[Param] = &[half("RADIUS", 6, 24, 9), half("WIDTH", 4, 20, 8), half("SHIFT", -24, 24, 10)];
        const PIPE: &[Param] = &[half("RADIUS", 4, 24, 8), half("LENGTH", 2, 80, 24), half("RISE", -60, 60, 0)];
        const DISC: &[Param] = &[half("RADIUS", 1, 40, 8), half("HEIGHT", 1, 80, 1)];
        const DOME: &[Param] = &[half("RADIUS", 2, 30, 6), half("HEIGHT", 1, 20, 2)];
        const BOOST: &[Param] = &[half("WIDTH", 2, 40, 4), half("LENGTH", 2, 40, 6), raw("SPEED", 10, 50, 26)];
        const SPRING: &[Param] = &[raw("POWER", 6, 40, 16)];
        const BUMPER: &[Param] = &[half("RADIUS", 1, 8, 2), raw("POWER", 4, 30, 14)];
        const FAN: &[Param] = &[half("WIDTH", 2, 40, 8), half("LENGTH", 2, 40, 8), half("REACH", 2, 60, 16), raw("POWER", 5, 80, 34), raw("UP / ALONG", 0, 1, 0)];
        const MOVER: &[Param] = &[half("WIDTH", 2, 40, 8), half("LENGTH", 2, 40, 8), half("MOVE SIDE", -80, 80, 0), half("MOVE UP", -60, 60, 0), half("MOVE AHEAD", -80, 80, 16), tenth("TIME", 10, 200, 50), tenth("DELAY", 0, 200, 0)];
        const SPINNER: &[Param] = &[half("ARM", 2, 30, 8), tenth("TURN TIME", 8, 200, 40), raw("ARMS", 1, 4, 2), raw("BACKWARDS", 0, 1, 0)];
        const CRUMBLE: &[Param] = &[half("WIDTH", 2, 40, 6), half("LENGTH", 2, 40, 6), tenth("DELAY", 1, 50, 6)];
        const GATE: &[Param] = &[half("WIDTH", 2, 40, 8), half("HEIGHT", 2, 40, 6), raw("CHANNEL", 0, 9, 1)];
        const SWITCH: &[Param] = &[raw("CHANNEL", 1, 9, 1), tenth("OPEN FOR", 0, 600, 0)];
        const WARP: &[Param] = &[half("TO SIDE", -200, 200, 0), half("TO UP", -200, 200, 0), half("TO AHEAD", -200, 200, 20), raw("TURN", 0, 3, 0)];
        const CHECK: &[Param] = &[half("WIDTH", 2, 40, 8)];
        const CLOCK: &[Param] = &[tenth("SECONDS", 5, 100, 20)];
        const POWER: &[Param] = &[raw("POWER", 0, 2, 0)];
        const STAIRS: &[Param] = &[half("WIDTH", 1, 80, 8), half("RISE", -60, 60, -6), half("LENGTH", 4, 80, 24), raw("STEPS", 2, 30, 6)];
        const WAVE: &[Param] = &[half("WIDTH", 1, 80, 8), half("RISE", -60, 60, 0), half("LENGTH", 6, 80, 36), half("BUMPS HIGH", 1, 12, 2), raw("BUMPS", 1, 10, 3)];
        const SPIRAL: &[Param] = &[half("RADIUS", 6, 80, 16), half("WIDTH", 2, 40, 8), raw("BANK", 0, 60, 20), half("RISE", -120, 120, -20), raw("LEFT / RIGHT", 0, 1, 1), raw("QUARTERS", 2, 16, 4)];
        const PIPE_BEND: &[Param] = &[half("BEND", 12, 80, 24), half("RADIUS", 4, 24, 8), half("RISE", -60, 60, 0), raw("LEFT / RIGHT", 0, 1, 1)];
        const BOWL: &[Param] = &[half("RADIUS", 4, 40, 12), half("DEPTH", 2, 24, 6)];
        const RING: &[Param] = &[half("RADIUS", 3, 30, 6), half("THICKNESS", 1, 6, 1)];
        const BELT: &[Param] = &[half("WIDTH", 2, 80, 8), half("LENGTH", 2, 80, 16), raw("SPEED", -30, 30, 8)];
        const TURNTABLE: &[Param] = &[half("RADIUS", 3, 40, 10), half("HEIGHT", 1, 80, 1), tenth("TURN TIME", 10, 300, 60), raw("BACKWARDS", 0, 1, 0)];
        const BLINKER: &[Param] = &[half("WIDTH", 2, 40, 6), half("LENGTH", 2, 40, 6), tenth("THERE", 5, 100, 20), tenth("GONE", 5, 100, 15), tenth("DELAY", 0, 200, 0)];
        const CRUSHER: &[Param] = &[half("WIDTH", 2, 40, 8), half("HEIGHT", 1, 20, 4), half("LENGTH", 2, 40, 4), half("LIFT", 2, 40, 8), tenth("TIME", 10, 100, 30), tenth("DELAY", 0, 200, 0)];
        const HAMMER: &[Param] = &[half("ARM", 4, 40, 12), half("HEAD", 1, 12, 3), raw("SWING", 10, 170, 60), tenth("TIME", 8, 100, 30), tenth("DELAY", 0, 200, 0)];
        const WHEEL: &[Param] = &[half("RADIUS", 4, 60, 14), half("WIDTH", 2, 20, 6), half("LENGTH", 2, 20, 6), raw("PLATFORMS", 1, 8, 4), tenth("TURN TIME", 20, 400, 120), raw("BACKWARDS", 0, 1, 0)];
        const HOOP: &[Param] = &[half("RADIUS", 2, 16, 4), raw("SPEED", 10, 50, 26)];
        const CANNON: &[Param] = &[raw("POWER", 8, 58, 26), raw("ANGLE", 0, 90, 45)];
        const GRAVITY: &[Param] = &[half("WIDTH", 2, 80, 12), half("LENGTH", 2, 80, 12), half("HEIGHT", 2, 80, 12), raw("GRAVITY %", -150, 300, 30)];
        const SLOW: &[Param] = &[half("WIDTH", 2, 80, 8), half("LENGTH", 2, 80, 8), half("HEIGHT", 1, 80, 4), raw("DRAG", 1, 10, 3)];
        const MAGNET: &[Param] = &[half("REACH", 2, 40, 12), raw("PULL", -80, 80, 30)];
        const LASER: &[Param] = &[half("WIDTH", 2, 80, 8), half("HEIGHT", 0, 20, 1), tenth("ON", 1, 100, 15), tenth("OFF", 0, 100, 15), tenth("DELAY", 0, 200, 0)];
        const DECOR: &[Param] = &[raw("STYLE", 0, 9, 0), half("SIZE", 1, 60, 6), raw("TURN", 0, 7, 0)];
        const LIGHT: &[Param] = &[raw("COLOR", 0, 11, 0), raw("BRIGHTNESS", 1, 20, 6), half("REACH", 4, 80, 24), half("HEIGHT", 0, 40, 6)];
        match self {
            Kind::Stairs => STAIRS,
            Kind::Wave => WAVE,
            Kind::Spiral => SPIRAL,
            Kind::PipeBend => PIPE_BEND,
            Kind::Tube => PIPE,
            Kind::Bowl => BOWL,
            Kind::Ring => RING,
            Kind::Belt => BELT,
            Kind::Turntable => TURNTABLE,
            Kind::Blinker => BLINKER,
            Kind::Crusher => CRUSHER,
            Kind::Hammer => HAMMER,
            Kind::Wheel => WHEEL,
            Kind::Hoop => HOOP,
            Kind::Cannon => CANNON,
            Kind::Gravity => GRAVITY,
            Kind::Slow => SLOW,
            Kind::Magnet => MAGNET,
            Kind::Laser => LASER,
            Kind::Decor => DECOR,
            Kind::Light => LIGHT,
            Kind::Box => BOX,
            Kind::Ramp | Kind::Hill => RAMP,
            Kind::Bend => BEND,
            Kind::Loop => LOOP,
            Kind::Pipe => PIPE,
            Kind::Disc => DISC,
            Kind::Dome => DOME,
            Kind::Boost => BOOST,
            Kind::Spring => SPRING,
            Kind::Bumper => BUMPER,
            Kind::Fan => FAN,
            Kind::Mover => MOVER,
            Kind::Spinner => SPINNER,
            Kind::Crumble => CRUMBLE,
            Kind::Gate => GATE,
            Kind::Switch => SWITCH,
            Kind::Warp => WARP,
            Kind::Check | Kind::Goal => CHECK,
            Kind::Clock => CLOCK,
            Kind::Power => POWER,
            Kind::Gem | Kind::Relic | Kind::Start => &[],
        }
    }

    /// Fixed and solid: part of the course itself.
    pub fn solid(self) -> bool {
        self as u8 <= Kind::Turntable as u8
    }

    /// Solid, but it moves or goes away.
    pub fn moving(self) -> bool {
        (Kind::Mover as u8..=Kind::Gate as u8).contains(&(self as u8))
    }

    /// Whether the skin and the tint change anything.
    pub fn skinned(self) -> bool {
        self.solid() || matches!(self, Kind::Mover | Kind::Wheel | Kind::Blinker)
    }

    /// Shelves of the editor's toolbox.
    pub const SHELVES: [(&'static str, &'static [Kind]); 6] = [
        ("TRACK", &[Kind::Box, Kind::Ramp, Kind::Hill, Kind::Stairs, Kind::Wave, Kind::Disc, Kind::Dome, Kind::Bowl]),
        ("CURVES", &[Kind::Bend, Kind::Spiral, Kind::Loop, Kind::Pipe, Kind::PipeBend, Kind::Tube, Kind::Ring]),
        ("MACHINES", &[Kind::Mover, Kind::Wheel, Kind::Belt, Kind::Turntable, Kind::Crumble, Kind::Blinker, Kind::Spinner, Kind::Hammer, Kind::Crusher, Kind::Laser]),
        ("FORCES", &[Kind::Boost, Kind::Hoop, Kind::Spring, Kind::Cannon, Kind::Fan, Kind::Bumper, Kind::Gravity, Kind::Slow, Kind::Magnet]),
        ("RULES", &[Kind::Start, Kind::Check, Kind::Goal, Kind::Gem, Kind::Switch, Kind::Gate, Kind::Warp, Kind::Clock, Kind::Power, Kind::Relic]),
        ("SCENERY", &[Kind::Decor, Kind::Light]),
    ];
}

/// Paint: name and color.
pub const TINTS: [(&str, [f32; 3]); 13] = [
    ("WORLD", [1.0, 1.0, 1.0]),
    ("RED", [1.0, 0.18, 0.16]),
    ("ORANGE", [1.0, 0.45, 0.1]),
    ("YELLOW", [1.0, 0.85, 0.15]),
    ("LIME", [0.55, 1.0, 0.2]),
    ("GREEN", [0.12, 0.85, 0.35]),
    ("TEAL", [0.1, 0.85, 0.8]),
    ("SKY", [0.25, 0.65, 1.0]),
    ("BLUE", [0.2, 0.3, 1.0]),
    ("PURPLE", [0.6, 0.25, 1.0]),
    ("PINK", [1.0, 0.35, 0.75]),
    ("WHITE", [1.25, 1.25, 1.25]),
    ("BLACK", [0.12, 0.12, 0.14]),
];

/// One thing in a level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub kind: Kind,
    pub skin: Skin,
    /// 0 = the world's own color, else one of [`TINTS`].
    pub tint: u8,
    /// Half metres. The point is on the surface you roll on: the near edge of ramps, bends,
    /// loops and pipes, the middle of everything else.
    pub at: IVec3,
    /// Quarter turns to the left. 0 faces -Z.
    pub rot: u8,
    pub p: [i16; MAX_PARAMS],
}

impl Piece {
    pub fn new(kind: Kind, at: IVec3) -> Self {
        let mut p = [0; MAX_PARAMS];
        for (slot, param) in p.iter_mut().zip(kind.params()) {
            *slot = param.default;
        }
        Self { kind, skin: Skin::Track, tint: 0, at, rot: 0, p }
    }

    pub fn pos(&self) -> Vec3 {
        self.at.as_vec3() * 0.5
    }

    pub fn turn(&self) -> Quat {
        turn(self.rot)
    }

    pub fn forward(&self) -> Vec3 {
        self.turn() * Vec3::NEG_Z
    }

    /// A length parameter in metres.
    pub fn m(&self, index: usize) -> f32 {
        self.p[index] as f32 * 0.5
    }

    /// A time parameter in seconds.
    pub fn s(&self, index: usize) -> f32 {
        self.p[index] as f32 * 0.1
    }

    pub fn transform(&self) -> Transform {
        Transform::from_translation(self.pos()).with_rotation(self.turn())
    }

    /// Everything within the limits [`Kind::params`] gives.
    fn sane(mut self) -> Self {
        let params = self.kind.params();
        for (i, slot) in self.p.iter_mut().enumerate() {
            *slot = params.get(i).map_or(0, |d| (*slot).clamp(d.min, d.max));
        }
        self.rot %= 4;
        self.tint %= TINTS.len() as u8;
        self.at = self.at.clamp(IVec3::splat(-FAR), IVec3::splat(FAR));
        self
    }
}

pub fn turn(rot: u8) -> Quat {
    // Exact, so pieces meet without hairline gaps.
    match rot % 4 {
        0 => Quat::IDENTITY,
        1 => Quat::from_xyzw(0.0, std::f32::consts::FRAC_1_SQRT_2, 0.0, std::f32::consts::FRAC_1_SQRT_2),
        2 => Quat::from_xyzw(0.0, 1.0, 0.0, 0.0),
        _ => Quat::from_xyzw(0.0, -std::f32::consts::FRAC_1_SQRT_2, 0.0, std::f32::consts::FRAC_1_SQRT_2),
    }
}

/// How far from the middle a piece can be (half metres).
const FAR: i32 = 4_000;
pub const MAX_PIECES: usize = 1_200;

/// Knobs that change how a whole level plays, in percent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Laws {
    pub gravity: i16,
    pub speed: i16,
    pub jump: i16,
    pub bounce: i16,
}

impl Default for Laws {
    fn default() -> Self {
        Self { gravity: 100, speed: 100, jump: 100, bounce: 100 }
    }
}

impl Laws {
    pub const NAMES: [(&'static str, i16, i16); 4] = [("GRAVITY", 10, 300), ("TOP SPEED", 40, 300), ("JUMP", 0, 300), ("BOUNCE", 0, 240)];

    pub fn get(&self, index: usize) -> i16 {
        [self.gravity, self.speed, self.jump, self.bounce][index]
    }

    pub fn set(&mut self, index: usize, value: i16) {
        let (_, min, max) = Self::NAMES[index];
        *[&mut self.gravity, &mut self.speed, &mut self.jump, &mut self.bounce][index] = value.clamp(min, max);
    }
}

#[derive(Clone, Debug, PartialEq, Resource)]
pub struct Level {
    pub name: String,
    pub author: String,
    /// Which world it looks like (see [`crate::campaign::WORLDS`]).
    pub world: u8,
    pub hint: String,
    /// The author's time in milliseconds, 0 if nobody has finished it yet.
    pub par: u32,
    pub laws: Laws,
    pub pieces: Vec<Piece>,
}

impl Default for Level {
    fn default() -> Self {
        let mut floor = Piece::new(Kind::Box, IVec3::ZERO);
        floor.p[..3].copy_from_slice(&[12, 1, 12]);
        let mut start = Piece::new(Kind::Start, IVec3::new(0, 0, 3));
        start.rot = 0;
        Self { name: "UNTITLED".into(), author: String::new(), world: 0, hint: String::new(), par: 0, laws: Laws::default(), pieces: vec![floor, start] }
    }
}

fn clean(text: &str, max: usize) -> String {
    text.chars().filter(|c| c.is_ascii_graphic() || *c == ' ').take(max).collect::<String>().trim().to_string()
}

const HEAD: &str = "slipstone 1";
const SHARE: &str = "SLIP1:";
const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

impl Level {
    pub fn start(&self) -> (Vec3, u8) {
        self.pieces.iter().find(|p| p.kind == Kind::Start).map_or((Vec3::ZERO, 0), |p| (p.pos(), p.rot))
    }

    pub fn has(&self, kind: Kind) -> bool {
        self.pieces.iter().any(|p| p.kind == kind)
    }

    /// The level as a readable file.
    pub fn to_text(&self) -> String {
        let mut out = format!("{HEAD}\nname={}\nauthor={}\nworld={}\nhint={}\npar={}\n", self.name, self.author, self.world, self.hint, self.par);
        for (i, (name, ..)) in Laws::NAMES.iter().enumerate().filter(|(i, _)| self.laws.get(*i) != 100) {
            out += &format!("{}={}\n", name.to_ascii_lowercase(), self.laws.get(i));
        }
        for p in &self.pieces {
            let numbers: Vec<String> = p.p[..p.kind.params().len()].iter().map(ToString::to_string).collect();
            out += &format!("{} {}:{} {} {} {} {} {}\n", p.kind.title().replace(' ', "_"), p.skin.title(), p.tint, p.at.x, p.at.y, p.at.z, p.rot, numbers.join(" "));
        }
        out
    }

    pub fn from_text(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        if lines.next()?.trim() != HEAD {
            return None;
        }
        let mut level = Self { pieces: Vec::new(), ..Default::default() };
        for line in lines {
            if let Some((key, value)) = line.split_once('=') {
                match key {
                    "name" => level.name = clean(value, 28),
                    "author" => level.author = clean(value, 16),
                    "world" => level.world = value.parse().unwrap_or(0),
                    "hint" => level.hint = clean(value, 90),
                    "par" => level.par = value.parse().unwrap_or(0),
                    _ => {
                        if let (Some(i), Ok(n)) = (Laws::NAMES.iter().position(|(n, ..)| n.eq_ignore_ascii_case(key)), value.parse()) {
                            level.laws.set(i, n);
                        }
                    }
                }
                continue;
            }
            let words: Vec<&str> = line.split_whitespace().collect();
            if words.len() < 6 {
                continue;
            }
            // Pieces from a newer version are left out, not fatal.
            let Some(kind) = Kind::ALL.into_iter().find(|k| k.title().replace(' ', "_") == words[0]) else { continue };
            let (skin, tint) = words[1].split_once(':').unwrap_or((words[1], "0"));
            let skin = Skin::ALL.into_iter().find(|s| s.title() == skin).unwrap_or_default();
            let numbers: Vec<i32> = words[2..].iter().map(|w| w.parse().ok()).collect::<Option<_>>()?;
            let mut piece = Piece { skin, tint: tint.parse().unwrap_or(0), rot: numbers[3].rem_euclid(4) as u8, ..Piece::new(kind, IVec3::new(numbers[0], numbers[1], numbers[2])) };
            for (slot, n) in piece.p.iter_mut().zip(&numbers[4..]) {
                *slot = (*n).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
            }
            level.pieces.push(piece.sane());
        }
        level.checked()
    }

    fn checked(mut self) -> Option<Self> {
        self.world = self.world.min(crate::campaign::WORLDS.len() as u8 - 1);
        (!self.pieces.is_empty() && self.pieces.len() <= MAX_PIECES).then_some(self)
    }

    /// The level packed into bytes, for share codes and for sending to a friend.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = vec![1, self.world];
        out.extend(self.par.to_le_bytes());
        out.extend((0..4).flat_map(|i| self.laws.get(i).to_le_bytes()));
        for text in [&self.name, &self.author, &self.hint] {
            out.push(text.len().min(255) as u8);
            out.extend(&text.as_bytes()[..text.len().min(255)]);
        }
        let mut last = IVec3::ZERO;
        for p in &self.pieces {
            out.push(p.kind as u8 | (p.rot & 3) << 6);
            out.push(p.skin as u8 | p.tint << 4);
            // Neighbours are close together: steps from the last piece are mostly one byte each.
            let step = p.at - last;
            last = p.at;
            for n in [step.x, step.y, step.z].into_iter().chain(p.p[..p.kind.params().len()].iter().map(|n| *n as i32)) {
                let mut z = ((n << 1) ^ (n >> 31)) as u32;
                while z >= 0x80 {
                    out.push(z as u8 | 0x80);
                    z >>= 7;
                }
                out.push(z as u8);
            }
        }
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let mut at = 0;
        let mut byte = || {
            at += 1;
            bytes.get(at - 1).copied()
        };
        if byte()? != 1 {
            return None;
        }
        let world = byte()?;
        let par = u32::from_le_bytes([byte()?, byte()?, byte()?, byte()?]);
        let mut laws = Laws::default();
        for i in 0..4 {
            laws.set(i, i16::from_le_bytes([byte()?, byte()?]));
        }
        let mut texts = [(); 3].map(|_| String::new());
        for text in &mut texts {
            let raw: Vec<u8> = (0..byte()?).map(|_| byte()).collect::<Option<_>>()?;
            *text = clean(&String::from_utf8_lossy(&raw), 90);
        }
        let [name, author, hint] = texts;
        let mut level = Self { name, author, hint, world, par, laws, pieces: Vec::new() };
        let mut last = IVec3::ZERO;
        while let Some(first) = byte() {
            let kind = *Kind::ALL.get((first & 63) as usize)?;
            let paint = byte()?;
            let skin = Skin::ALL.get((paint & 15) as usize).copied().unwrap_or_default();
            let mut number = || {
                let (mut z, mut shift) = (0u32, 0);
                loop {
                    let b = byte()?;
                    z |= ((b & 0x7f) as u32).checked_shl(shift)?;
                    if b & 0x80 == 0 {
                        return Some((z >> 1) as i32 ^ -((z & 1) as i32));
                    }
                    shift += 7;
                }
            };
            last = last.wrapping_add(IVec3::new(number()?, number()?, number()?)).clamp(IVec3::splat(-FAR), IVec3::splat(FAR));
            let mut piece = Piece { skin, tint: paint >> 4, rot: first >> 6, ..Piece::new(kind, last) };
            for slot in 0..kind.params().len() {
                piece.p[slot] = number()?.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
            }
            level.pieces.push(piece.sane());
            if level.pieces.len() > MAX_PIECES {
                return None;
            }
        }
        level.checked()
    }

    /// The level as text to paste to a friend.
    pub fn to_share(&self) -> String {
        let bytes = self.to_bytes();
        let mut out = SHARE.to_string();
        for chunk in bytes.chunks(3) {
            let n = chunk.iter().enumerate().fold(0u32, |n, (i, b)| n | (*b as u32) << (16 - 8 * i));
            for i in 0..=chunk.len() {
                out.push(DIGITS[(n >> (18 - 6 * i) & 63) as usize] as char);
            }
        }
        out
    }

    pub fn from_share(text: &str) -> Option<Self> {
        let text: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        let digits: Vec<u32> = text.strip_prefix(SHARE)?.bytes().map(|b| DIGITS.iter().position(|d| *d == b).map(|i| i as u32)).collect::<Option<_>>()?;
        let mut bytes = Vec::new();
        for chunk in digits.chunks(4) {
            let n = chunk.iter().enumerate().fold(0u32, |n, (i, d)| n | d << (18 - 6 * i));
            bytes.extend((0..chunk.len() - 1).map(|i| (n >> (16 - 8 * i)) as u8));
        }
        Self::from_bytes(&bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_match_their_numbers() {
        for (i, kind) in Kind::ALL.into_iter().enumerate() {
            assert_eq!(kind as usize, i);
            assert!(kind.params().len() <= MAX_PARAMS);
            assert!(kind.params().iter().all(|p| p.min <= p.default && p.default <= p.max));
        }
    }

    #[test]
    fn levels_survive_files_and_share_codes() {
        for level in crate::campaign::all().iter().map(|c| &c.level) {
            assert_eq!(Level::from_text(&level.to_text()).as_ref(), Some(level));
            let code = level.to_share();
            assert_eq!(Level::from_share(&format!("  {}\n", code)).as_ref(), Some(level), "{}", level.name);
            assert!(code.len() < 4_000, "{} is {} letters: too long for a chat message", level.name, code.len());
        }
    }

    #[test]
    fn damaged_codes_are_refused_without_a_crash() {
        let code = crate::campaign::all()[3].level.to_share();
        for n in 0..200 {
            let mut bytes = code.clone().into_bytes();
            let at = SHARE.len() + (n * 7919) % (bytes.len() - SHARE.len());
            bytes[at] = DIGITS[(n * 31) % 64];
            let _ = Level::from_share(std::str::from_utf8(&bytes).unwrap());
            let _ = Level::from_share(&code[..at]);
        }
        assert_eq!(Level::from_share("hello"), None);
        assert_eq!(Level::from_text("hello"), None);
    }
}
