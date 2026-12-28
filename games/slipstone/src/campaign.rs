//! The campaign: five worlds of six levels, laid out with a [`Track`] - a cursor that moves
//! along and leaves pieces behind it, and the route a good player takes with them.

use crate::{
    geometry,
    level::{Kind, Level, Piece, Skin},
    pilot::{Act, Way},
};
use bevy::prelude::*;
use std::sync::OnceLock;

pub struct WorldInfo {
    pub name: &'static str,
    pub blurb: &'static str,
    /// Medals (one point each: bronze, silver, gold, platinum) needed to enter.
    pub medals: u32,
}

pub const WORLDS: [WorldInfo; 5] = [
    WorldInfo { name: "SKY GARDENS", blurb: "GRASS, STONE AND A LONG WAY DOWN", medals: 0 },
    WorldInfo { name: "NEON HARBOR", blurb: "NIGHT LANES OVER A SLEEPING CITY", medals: 6 },
    WorldInfo { name: "GLASSWIND", blurb: "ICE, WIND AND THIN BRIDGES", medals: 16 },
    WorldInfo { name: "CINDERWORKS", blurb: "MACHINES ABOVE A SEA OF FIRE", medals: 30 },
    WorldInfo { name: "FAR ORBIT", blurb: "WHERE DOWN IS A SUGGESTION", medals: 46 },
];

pub const LEVELS_PER_WORLD: usize = 6;

pub struct Entry {
    pub level: Level,
    pub route: Vec<Way>,
}

/// Lays a course. Lengths are in half metres, like the pieces.
struct Track {
    pieces: Vec<Piece>,
    route: Vec<Way>,
    at: IVec3,
    rot: u8,
    width: i32,
    skin: Skin,
    speed: f32,
    name: &'static str,
    hint: &'static str,
}

impl Track {
    fn new(name: &'static str, hint: &'static str) -> Self {
        let mut t = Self { pieces: Vec::new(), route: Vec::new(), at: IVec3::ZERO, rot: 0, width: 10, skin: Skin::Track, speed: 16.0, name, hint };
        t.put(Kind::Start, [0, 0, 0], &[]);
        let mut pad = t.put(Kind::Box, [0, 0, 0], &[12, 1, 12]);
        pad.skin = Skin::Accent;
        *t.pieces.last_mut().unwrap() = pad;
        t.at = t.spot([0, 0, 6]);
        t.way(Act::Roll);
        t
    }

    /// A grid point from the cursor: right, up, ahead.
    fn spot(&self, [side, up, ahead]: [i32; 3]) -> IVec3 {
        self.at + geometry::spin(IVec3::new(side, up, -ahead), self.rot)
    }

    fn put(&mut self, kind: Kind, off: [i32; 3], p: &[i32]) -> Piece {
        let mut piece = Piece { rot: self.rot, skin: self.skin, ..Piece::new(kind, self.spot(off)) };
        for (slot, n) in piece.p.iter_mut().zip(p) {
            *slot = *n as i16;
        }
        self.pieces.push(piece);
        piece
    }

    fn last(&self) -> usize {
        self.pieces.len() - 1
    }

    fn skinned(&mut self, skin: Skin, lay: impl FnOnce(&mut Self)) -> &mut Self {
        let before = std::mem::replace(&mut self.skin, skin);
        lay(self);
        self.skin = before;
        self
    }

    fn way(&mut self, act: Act) {
        self.way_at([0, 0, 0], act);
    }

    fn way_at(&mut self, off: [i32; 3], act: Act) -> &mut Self {
        let at = self.spot(off).as_vec3() * 0.5;
        self.route.push(Way { at, speed: self.speed, act });
        self
    }

    fn act(&mut self, act: Act) -> &mut Self {
        if let Some(last) = self.route.last_mut() {
            last.act = act;
        }
        self
    }

    /// From here on, how fast the route is taken.
    fn pace(&mut self, speed: f32) -> &mut Self {
        self.speed = speed;
        if let Some(last) = self.route.last_mut() {
            last.speed = speed;
        }
        self
    }

    fn wide(&mut self, width: i32) -> &mut Self {
        self.width = width;
        self
    }

    fn flat(&mut self, length: i32) -> &mut Self {
        let width = self.width;
        // Pieces sit on half metres, so an odd length would leave a gap.
        let length = length / 2 * 2;
        self.put(Kind::Box, [0, 0, length / 2], &[width, 1, length]);
        self.at = self.spot([0, 0, length]);
        self.way(Act::Roll);
        self
    }

    /// Kerbs along the last `flat`.
    fn walls(&mut self, length: i32) -> &mut Self {
        let side = self.width / 2;
        self.skinned(Skin::Wall, |t| {
            for s in [-1, 1] {
                t.put(Kind::Box, [s * side, 2, -length / 2], &[1, 3, length]);
            }
        })
    }

    fn slope(&mut self, kind: Kind, rise: i32, length: i32) -> &mut Self {
        let width = self.width;
        self.put(kind, [0, 0, 0], &[width, rise, length]);
        self.at = self.spot([0, rise, length]);
        self.way(Act::Roll);
        self
    }

    fn hill(&mut self, rise: i32, length: i32) -> &mut Self {
        self.slope(Kind::Hill, rise, length)
    }

    fn ramp(&mut self, rise: i32, length: i32) -> &mut Self {
        self.slope(Kind::Ramp, rise, length)
    }

    /// A quarter turn: `side` 1 is right, -1 left.
    fn bend(&mut self, side: i32, radius: i32, bank: i32, rise: i32) -> &mut Self {
        let width = self.width;
        self.put(Kind::Bend, [0, 0, 0], &[radius, width, bank, rise, (side > 0) as i32]);
        let from = self.at;
        for i in 1..=6 {
            let a = i as f32 / 6.0 * std::f32::consts::FRAC_PI_2;
            let (r, k) = (radius as f32 * 0.5, i as f32 / 6.0);
            let local = Vec3::new(side as f32 * r * (1.0 - a.cos()), rise as f32 * 0.5 * k * k * (3.0 - 2.0 * k), -r * a.sin());
            let at = from.as_vec3() * 0.5 + crate::level::turn(self.rot) * local;
            self.route.push(Way { at, speed: self.speed, act: Act::Roll });
        }
        self.at = self.spot([side * radius, rise, radius]);
        self.rot = (self.rot + if side > 0 { 3 } else { 1 }) % 4;
        self
    }

    fn right(&mut self, radius: i32, bank: i32) -> &mut Self {
        self.bend(1, radius, bank, 0)
    }

    fn left(&mut self, radius: i32, bank: i32) -> &mut Self {
        self.bend(-1, radius, bank, 0)
    }

    /// Empty space to jump across (or to drop over: `up` below zero).
    fn gap(&mut self, length: i32, up: i32) -> &mut Self {
        self.way_at([0, 0, -2], Act::Jump);
        let n = self.route.len();
        self.route.swap(n - 1, n - 2);
        self.route.pop();
        self.at = self.spot([0, up, length]);
        self.way_at([0, 0, 2], Act::Fly);
        self
    }

    /// A gap the speed carries you over.
    fn fly(&mut self, length: i32, up: i32) -> &mut Self {
        self.runway();
        self.at = self.spot([0, up, length]);
        self.way_at([0, 0, 3], Act::Fly);
        self
    }

    /// No slowing down for the last point.
    fn fast(&mut self, speed: f32) {
        if let Some(last) = self.route.last_mut() {
            last.speed = speed;
        }
    }

    /// Flat out for the last two points.
    fn runway(&mut self) {
        self.fast(40.0);
        if let Some(way) = self.route.iter_mut().nth_back(1) {
            way.speed = 40.0;
        }
    }

    /// Stop a little short of the edge we are at, until `act` says go.
    fn halt(&mut self, act: Act) {
        let at = self.spot([0, 0, -4]).as_vec3() * 0.5;
        if let Some(last) = self.route.last_mut() {
            *last = Way { at, speed: 6.0, act };
        }
    }

    fn boost(&mut self, back: i32, speed: i32) -> &mut Self {
        self.put(Kind::Boost, [0, 0, -back], &[self.width - 4, 6, speed]);
        self.fast(speed as f32);
        self
    }

    fn looped(&mut self, radius: i32, side: i32) -> &mut Self {
        let shift = side * (self.width + 2);
        self.runway();
        self.put(Kind::Loop, [0, 0, 0], &[radius, self.width, shift]);
        self.at = self.spot([shift, 0, 0]);
        // A runway under the way out.
        self.flat(8);
        self.act(Act::Fly);
        self
    }

    /// A long turn, `quarters` quarter turns of it, climbing or dropping all the way.
    fn spiral(&mut self, side: i32, radius: i32, bank: i32, rise: i32, quarters: i32) -> &mut Self {
        let width = self.width;
        self.put(Kind::Spiral, [0, 0, 0], &[radius, width, bank, rise, (side > 0) as i32, quarters]);
        let piece = *self.pieces.last().unwrap();
        let turn = crate::level::turn(self.rot);
        let from = self.at.as_vec3() * 0.5;
        let steps = quarters * 6;
        for i in 1..=steps {
            let k = i as f32 / steps as f32;
            let a = k * quarters as f32 * std::f32::consts::FRAC_PI_2;
            let r = radius as f32 * 0.5;
            let local = Vec3::new(side as f32 * r * (1.0 - a.cos()), rise as f32 * 0.5 * k * k * (3.0 - 2.0 * k), -r * a.sin());
            self.route.push(Way { at: from + turn * local, speed: self.speed, act: Act::Roll });
        }
        (self.at, self.rot) = geometry::exit(&piece);
        self
    }

    fn wave(&mut self, length: i32, rise: i32, high: i32, bumps: i32) -> &mut Self {
        let width = self.width;
        self.put(Kind::Wave, [0, 0, 0], &[width, rise, length, high, bumps]);
        self.at = self.spot([0, rise, length]);
        self.way(Act::Roll);
        self
    }

    fn tube(&mut self, radius: i32, length: i32, rise: i32) -> &mut Self {
        self.put(Kind::Tube, [0, 0, 0], &[radius, length, rise]);
        self.at = self.spot([0, rise, length]);
        self.way(Act::Roll);
        self
    }

    /// Wait at the last point for `kind`, `ahead` of it, then go through to `beyond`.
    fn dodge(&mut self, kind: Kind, ahead: i32, p: &[i32], beyond: i32) -> &mut Self {
        self.put(kind, [0, 0, ahead], p);
        let piece = self.last();
        self.halt(if kind == Kind::Laser { Act::Dark(piece) } else { Act::Pass(piece) });
        let speed = std::mem::replace(&mut self.speed, 14.0);
        self.way_at([0, 0, beyond], Act::Roll);
        self.speed = speed;
        self
    }

    /// A cannon at the end of the last floor that lands you `ahead` and `up`.
    fn cannon(&mut self, power: i32, angle: i32, ahead: i32, up: i32) -> &mut Self {
        self.put(Kind::Cannon, [0, 0, -3], &[power, angle]);
        self.at = self.spot([0, up, ahead]);
        self.way_at([0, 0, 4], Act::Fly);
        self
    }

    fn check(&mut self) -> &mut Self {
        self.put(Kind::Check, [0, 0, -4], &[self.width]);
        self
    }

    fn gem(&mut self, off: [i32; 3]) -> &mut Self {
        self.put(Kind::Gem, off, &[]);
        self
    }

    fn relic(&mut self, off: [i32; 3]) -> &mut Self {
        self.put(Kind::Relic, off, &[]);
        self
    }

    fn clock(&mut self, off: [i32; 3], tenths: i32) -> &mut Self {
        self.put(Kind::Clock, off, &[tenths]);
        self
    }

    /// A platform that slides from here to a place `ahead` (its near edge to its far edge),
    /// boarded and ridden.
    fn ferry(&mut self, travel: i32, up: i32, tenths: i32) -> &mut Self {
        let size = 10;
        self.put(Kind::Mover, [0, 0, size / 2 + 1], &[size, size, 0, up, travel, tenths, 0]);
        let piece = self.last();
        self.halt(Act::Board(piece, 1.2));
        self.speed = 9.0;
        self.way_at([0, 0, size / 2 + 1], Act::Ride(piece, 6.5));
        self.at = self.spot([0, up, travel + size + 2]);
        self.way_at([0, 0, 3], Act::Roll);
        self.speed = 16.0;
        self
    }

    /// A round floor with turning arms, crossed straight over the edge of the hub.
    fn pinwheel(&mut self, radius: i32, tenths: i32, arms: i32) -> &mut Self {
        self.put(Kind::Disc, [0, 0, radius - 1], &[radius, 1]);
        self.put(Kind::Spinner, [0, 0, radius - 1], &[radius - 2, tenths, arms, 0]);
        let piece = self.last();
        self.halt(Act::Pass(piece));
        self.speed = 14.0;
        let (side, half) = (radius / 3, radius - 1);
        self.way_at([side, 0, half], Act::Roll);
        self.at = self.spot([0, 0, 2 * (radius - 1)]);
        self.way(Act::Roll);
        self.speed = 16.0;
        self
    }

    fn goal(&mut self) -> &mut Self {
        self.wide(14);
        self.skinned(Skin::Accent, |t| {
            t.flat(16);
        });
        self.put(Kind::Goal, [0, 0, -8], &[10]);
        self
    }

    fn build(&mut self, world: u8) -> Entry {
        // Past the line, so the pilot does not slow for it.
        self.way_at([0, 0, 10], Act::Fly);
        let level = Level { name: self.name.into(), author: "OPNIX".into(), world, hint: self.hint.into(), par: 0, laws: Default::default(), pieces: std::mem::take(&mut self.pieces) };
        Entry { level, route: std::mem::take(&mut self.route) }
    }
}

// ---- Sky Gardens -------------------------------------------------------------------------

fn first_roll() -> Entry {
    let mut t = Track::new("FIRST ROLL", "Roll to the light. The faster, the better.");
    t.flat(24).hill(-8, 24).flat(16).right(20, 10).flat(20).check().hill(-10, 28).left(20, 15).flat(16).relic([-16, -4, -8]);
    // A ledge off the side of the last straight, for the curious.
    t.put(Kind::Box, [-15, -5, -8], &[8, 1, 8]);
    t.hill(6, 20).flat(8).goal().build(0)
}

fn high_banks() -> Entry {
    let mut t = Track::new("HIGH BANKS", "Lean on the banked turns and never let go of the stick.");
    t.flat(12).hill(-14, 30).right(24, 32).right(24, 32).hill(-10, 24).left(28, 36).check().flat(12).left(20, 30).hill(-8, 20).right(20, 34);
    t.flat(24).relic([0, 9, -12]).hill(8, 24).flat(10).goal().build(0)
}

fn stepping_stones() -> Entry {
    let mut t = Track::new("STEPPING STONES", "Jump late: the last step counts. Speed makes gaps shorter.");
    t.flat(24).gap(12, 0).flat(28).gap(14, 0).flat(28).gap(14, 2).flat(28).check().right(16, 0).flat(20).gap(16, -4).flat(28);
    t.put(Kind::Box, [20, 0, -10], &[8, 1, 8]);
    t.relic([20, 0, -10]);
    t.gap(14, 0).wide(8).flat(28).gap(14, 2).wide(10).flat(26).goal().build(0)
}

fn pocket_change() -> Entry {
    let mut t = Track::new("POCKET CHANGE", "The goal opens when every gem is yours. Plan the route.");
    t.wide(44).flat(44);
    // A garden of steps: gems on and around them.
    for (x, z, h) in [(-14, -34, 2), (12, -34, 2), (14, -12, 3), (-14, -10, 3)] {
        t.put(Kind::Box, [x, h, z], &[10, h, 10]);
    }
    t.put(Kind::Dome, [0, 0, -22], &[10, 3]);
    let gems = [[-14, 2, -34], [0, 3, -22], [12, 2, -34], [14, 3, -12], [-14, 3, -10]];
    gems.into_iter().for_each(|g| {
        t.gem(g);
    });
    t.route.pop();
    t.speed = 7.0;
    // Round the stones with a hop onto each.
    t.way_at([-14, 0, -42], Act::Jump).way_at([-14, 2, -34], Act::Fly).way_at([-4, 0, -26], Act::Roll).way_at([0, 3, -22], Act::Roll);
    t.way_at([4, 0, -30], Act::Jump).way_at([12, 2, -34], Act::Fly).way_at([13, 0, -24], Act::Roll).way_at([14, 0, -21], Act::Jump).way_at([14, 3, -12], Act::Fly);
    t.way_at([4, 0, -11], Act::Roll).way_at([-5, 0, -10], Act::Jump).way_at([-14, 3, -10], Act::Fly).way_at([-6, 0, -4], Act::Roll);
    t.relic([0, 7, -22]);
    t.speed = 14.0;
    t.way(Act::Roll);
    t.wide(10).flat(12);
    t.put(Kind::Gate, [0, 0, -4], &[10, 6, 0]);
    t.goal().build(0)
}

fn garden_loop() -> Entry {
    let mut t = Track::new("GARDEN LOOP", "Boost pads feed loops. Aim before you hit one.");
    t.flat(30).hill(-8, 24).flat(24).boost(10, 30).looped(9, 1).flat(24).check().right(24, 34).flat(20).gap(12, 0).flat(24).clock([0, 0, -8], 10);
    t.left(22, 30).flat(30).boost(14, 32).looped(10, -1).flat(20);
    t.relic([0, 12, 8]);
    t.hill(12, 32).goal().build(0)
}

fn rolling_hills() -> Entry {
    let mut t = Track::new("ROLLING HILLS", "Every crest can be a jump. Not every crest should be.");
    t.flat(16).wave(60, -10, 3, 3).flat(20).check().right(24, 30).flat(12);
    t.put(Kind::Ring, [0, 0, -4], &[8, 1]);
    t.put(Kind::Stairs, [0, 0, 0], &[10, -10, 40, 5]);
    t.at = t.spot([0, -10, 40]);
    t.way(Act::Roll);
    t.flat(24).left(24, 30).check().flat(16);
    t.put(Kind::Bowl, [0, 0, 18], &[18, 7]);
    t.gem([0, -7, 18]);
    t.pace(11.0);
    t.way_at([0, -7, 18], Act::Roll);
    t.at = t.spot([0, 0, 36]);
    t.way(Act::Roll);
    t.pace(16.0).flat(20).relic([0, 9, -4]).wave(70, -6, 2, 5).flat(12).goal().build(0)
}

// ---- Neon Harbor -------------------------------------------------------------------------

fn green_light() -> Entry {
    let mut t = Track::new("GREEN LIGHT", "Ramps throw you further the faster you leave them.");
    t.flat(20).boost(8, 26).flat(20).ramp(6, 16).fly(30, -6).flat(40).check().boost(26, 22).right(28, 38).flat(24).boost(10, 30).ramp(6, 14).fly(36, -8).wide(12).flat(40);
    t.relic([0, 8, 0]);
    t.wide(10).left(26, 36).goal().build(1)
}

fn crosstown() -> Entry {
    let mut t = Track::new("CROSSTOWN", "Platforms keep time. Learn the beat and arrive on it.");
    t.flat(24).ferry(20, 0, 50).flat(16).check().right(16, 0).flat(12).ferry(16, 8, 50).flat(16).check().left(16, 0).flat(10).ferry(26, 0, 56).flat(14);
    t.relic([-14, 0, -6]);
    t.put(Kind::Box, [-14, 0, -6], &[6, 1, 6]);
    t.hill(-10, 24).goal().build(1)
}

fn last_call() -> Entry {
    let mut t = Track::new("LAST CALL", "Switches open gates. Some gates do not wait.");
    t.flat(24);
    // First: a switch off to the side that opens for good.
    t.put(Kind::Box, [16, 0, -8], &[22, 1, 10]);
    t.put(Kind::Switch, [22, 0, -8], &[1, 0]);
    t.route.pop();
    t.speed = 9.0;
    t.way_at([2, 0, -10], Act::Roll).way_at([22, 0, -8], Act::Roll).way_at([2, 0, -7], Act::Roll);
    t.speed = 14.0;
    t.way(Act::Gate(1));
    t.flat(14);
    t.put(Kind::Gate, [0, 0, -8], &[10, 8, 1]);
    t.check().left(18, 10).flat(20);
    // Second: against the clock.
    t.put(Kind::Switch, [0, 0, -4], &[2, 55]);
    t.speed = 16.0;
    t.right(20, 28).flat(16).gap(10, 0).flat(20).right(20, 28).flat(24);
    t.put(Kind::Gate, [0, 0, -4], &[10, 8, 2]);
    t.check();
    t.relic([0, 9, -14]);
    t.hill(-8, 20).goal().build(1)
}

fn rooftops() -> Entry {
    let mut t = Track::new("ROOFTOPS", "Springs only throw you up. Bring your own speed.");
    let hop = |t: &mut Track, length: i32, up: i32, power: i32| {
        t.put(Kind::Spring, [0, 0, -3], &[power]);
        t.at = t.spot([0, up, length]);
        t.speed = 11.0;
        t.way_at([0, 0, 6], Act::Fly);
        t.speed = 14.0;
    };
    t.flat(24);
    t.pace(13.0);
    hop(&mut t, 14, 8, 17);
    t.wide(16).flat(24).check();
    t.pace(13.0);
    hop(&mut t, 16, 10, 18);
    t.flat(24).right(16, 0).flat(14).check();
    t.pace(13.0);
    hop(&mut t, 14, 14, 21);
    t.flat(26);
    t.relic([-22, 6, -10]);
    t.put(Kind::Box, [-22, 6, -10], &[6, 1, 6]);
    t.gap(14, -10).flat(26).left(16, 0).wide(10).flat(16).gap(14, -8).flat(26).goal().build(1)
}

fn overpass() -> Entry {
    let mut t = Track::new("OVERPASS", "Everything the harbor taught you, with no red lights.");
    t.flat(24).boost(8, 30).flat(16).looped(9, 1).flat(20).right(26, 38).flat(16).boost(6, 28).ramp(6, 14).fly(32, -4).flat(36).check();
    t.left(24, 36).flat(12).ferry(20, 0, 44).flat(28).check().boost(12, 32).looped(10, -1).flat(16).relic([0, 10, -2]);
    t.bend(-1, 24, 34, -8).bend(-1, 24, 34, -8).flat(24).gap(14, 0).flat(20).goal().build(1)
}

fn the_drop() -> Entry {
    let mut t = Track::new("THE DROP", "Nine floors down the drain, then out through the tube.");
    t.flat(24).spiral(1, 24, 32, -40, 6).flat(20).check().boost(8, 26).tube(7, 60, -14).flat(24);
    t.relic([0, 9, -12]);
    t.boost(6, 26).ramp(6, 14);
    for i in 0..2 {
        t.put(Kind::Hoop, [0, 3 - i, 12 + 18 * i], &[8, 28]);
    }
    t.fly(48, -10).wide(14).flat(50).check().wide(10).spiral(-1, 20, 30, -20, 4).flat(24).tube(6, 40, 0).flat(16).goal().build(1)
}

// ---- Glasswind ---------------------------------------------------------------------------

fn thin_ice() -> Entry {
    let mut t = Track::new("THIN ICE", "Ice keeps the speed you have. Turn before the turn.");
    t.flat(24).wide(14).skinned(Skin::Ice, |t| {
        t.flat(40);
    });
    t.walls(40).flat(12).pace(12.0).wide(12).right(24, 24).check();
    t.skinned(Skin::Ice, |t| {
        t.hill(-10, 30).flat(30);
    });
    t.walls(30).flat(16).pace(12.0).left(24, 30).flat(8);
    t.skinned(Skin::Ice, |t| {
        t.flat(20);
    });
    t.gap(10, 0).flat(20).relic([12, -6, -10]);
    t.put(Kind::Box, [12, -6, -10], &[6, 1, 6]);
    t.goal().build(2)
}

fn updraft() -> Entry {
    let mut t = Track::new("UPDRAFT", "Wind lifts. Lean forward and let it.");
    let lift = |t: &mut Track, reach: i32, up: i32| {
        t.put(Kind::Fan, [0, -4, 7], &[14, 14, reach, 46, 0]);
        t.at = t.spot([0, up, 14]);
        t.speed = 6.0;
        t.route.last_mut().unwrap().speed = 9.0;
        t.route.push(Way { at: t.spot([0, 0, -7]).as_vec3() * 0.5, speed: 2.0, act: Act::Fly });
        t.speed = 11.0;
        t.way_at([0, 0, 5], Act::Fly);
        t.speed = 14.0;
    };
    t.wide(14).flat(26);
    lift(&mut t, 26, 14);
    t.flat(20).check().right(18, 0).flat(14);
    lift(&mut t, 34, 20);
    t.flat(20).check();
    t.relic([0, 14, -34]);
    t.wide(10).hill(-12, 30).left(22, 30).flat(20).gap(14, -2).flat(24).goal().build(2)
}

fn frozen_pipes() -> Entry {
    let mut t = Track::new("FROZEN PIPES", "Swing up the sides, come down faster. Gems line the way.");
    let pipe = |t: &mut Track, length: i32, rise: i32| {
        t.put(Kind::Pipe, [0, 0, 0], &[10, length, rise]);
        t.at = t.spot([0, rise, length]);
    };
    t.flat(22).hill(-10, 24);
    t.skin = Skin::Ice;
    pipe(&mut t, 50, -12);
    t.put(Kind::Gem, [-2, 9, -36], &[]);
    t.put(Kind::Gem, [1, 3, -18], &[]);
    let n = t.route.len();
    t.speed = 11.0;
    t.route[n - 1].speed = 9.0;
    t.way_at([-3, 0, -37], Act::Roll).way_at([3, 0, -19], Act::Roll);
    t.way(Act::Roll);
    t.skin = Skin::Track;
    t.speed = 14.0;
    t.flat(20).check().right(20, 26).flat(10);
    t.skin = Skin::Ice;
    pipe(&mut t, 60, -16);
    t.gem([0, 10, -34]);
    t.relic([-9, 10, -20]);
    t.way(Act::Roll);
    t.skin = Skin::Track;
    t.flat(20).goal().build(2)
}

fn crystal_bridge() -> Entry {
    let mut t = Track::new("CRYSTAL BRIDGE", "The bridge remembers every touch. Keep moving.");
    let crumble = |t: &mut Track, count: i32, delay: i32| {
        for _ in 0..count {
            t.put(Kind::Crumble, [0, 0, 4], &[8, 8, delay]);
            t.at = t.spot([0, 0, 8]);
        }
        t.way(Act::Roll);
    };
    t.flat(24);
    crumble(&mut t, 6, 5);
    t.flat(16).check().left(18, 10).flat(8);
    crumble(&mut t, 4, 4);
    // A hop between two halves of a broken span.
    t.gap(8, 0);
    crumble(&mut t, 4, 4);
    t.flat(16).check().right(18, 10).flat(10);
    t.relic([16, 0, 14]);
    t.put(Kind::Crumble, [16, 0, 14], &[6, 6, 8]);
    crumble(&mut t, 9, 3);
    t.flat(16).goal().build(2)
}

fn avalanche() -> Entry {
    let mut t = Track::new("AVALANCHE", "Straight down. Brake for nobody.");
    t.flat(16).wide(14).skinned(Skin::Ice, |t| {
        t.hill(-24, 60);
    });
    t.wide(12).flat(14).right(32, 40).check().skinned(Skin::Ice, |t| {
        t.hill(-20, 50);
    });
    t.flat(20).left(32, 42).ramp(5, 14).fly(28, -14).wide(16).flat(50).check().wide(12).pace(18.0).hill(-16, 40).right(34, 44).flat(30).boost(10, 34).looped(11, 1).flat(20);
    t.relic([0, 13, 4]);
    t.hill(10, 30).goal().build(2)
}

fn pendulum() -> Entry {
    let mut t = Track::new("PENDULUM", "Ice under you, iron over you. Count, then go.");
    t.flat(24).dodge(Kind::Hammer, 8, &[16, 4, 70, 30, 0], 16);
    t.skinned(Skin::Ice, |t| {
        t.flat(34);
    });
    t.flat(16).check().spiral(-1, 22, 28, 16, 3).flat(16);
    t.dodge(Kind::Hammer, 8, &[16, 5, 75, 26, 0], 16).flat(28).check();
    t.put(Kind::Hammer, [0, 0, 12], &[14, 3, 60, 24, 6]);
    t.relic([12, 0, -8]);
    t.put(Kind::Box, [12, 0, -8], &[6, 1, 6]);
    let (piece, mut lanes) = (t.last() - 2, 0);
    t.halt(Act::Pass(piece));
    t.speed = 14.0;
    while lanes < 2 {
        t.put(Kind::Blinker, [0, 0, 5 + lanes * 10], &[10, 10, 60, 14, 0]);
        lanes += 1;
    }
    t.at = t.spot([0, 0, 20]);
    t.way(Act::Roll);
    t.flat(24).hill(-14, 34).goal().build(2)
}

// ---- Cinderworks -------------------------------------------------------------------------

fn pinwheel() -> Entry {
    let mut t = Track::new("PINWHEEL", "Arms sweep both wheels. Go behind one, not in front.");
    t.flat(24).pinwheel(18, 44, 2).flat(16).check().right(18, 15).flat(16).pinwheel(20, 40, 2).flat(18).check().relic([-16, 2, -8]);
    t.put(Kind::Box, [-16, 2, -8], &[6, 1, 6]);
    t.left(18, 15).flat(14).pinwheel(18, 48, 3).flat(16).goal().build(3)
}

fn pinball() -> Entry {
    let mut t = Track::new("PINBALL", "Bumpers give back more than they take. Use them.");
    t.flat(20).wide(28).flat(60).walls(60);
    for (x, z) in [(-7, -50), (7, -50), (0, -40), (-9, -30), (9, -30), (0, -20), (-6, -10), (6, -10)] {
        t.put(Kind::Bumper, [x, 0, z], &[2, 14]);
    }
    let n = t.route.len();
    t.route.truncate(n - 1);
    t.speed = 11.0;
    t.way_at([0, 0, -50], Act::Roll).way_at([4, 0, -40], Act::Roll).way_at([4, 0, -30], Act::Roll).way_at([4, 0, -21], Act::Roll).way_at([0, 0, -10], Act::Roll).way_at([0, 0, 0], Act::Roll);
    t.speed = 15.0;
    t.wide(10).flat(16).check().bend(1, 20, 26, -8).wide(24).flat(44).walls(44);
    for (x, z) in [(0, -36), (-7, -24), (7, -24), (0, -12)] {
        t.put(Kind::Bumper, [x, 0, z], &[3, 18]);
    }
    let n = t.route.len();
    t.route.truncate(n - 1);
    t.speed = 11.0;
    t.way_at([0, 0, -43], Act::Roll).way_at([5, 0, -36], Act::Roll).way_at([0, 0, -24], Act::Roll).way_at([-6, 0, -12], Act::Roll).way_at([0, 0, 0], Act::Roll);
    t.speed = 15.0;
    t.relic([10, 0, -40]);
    t.wide(10).flat(14).goal().build(3)
}

fn burning_bridges() -> Entry {
    let mut t = Track::new("BURNING BRIDGES", "Take the gems on the way out. There is no way back.");
    let tile = |t: &mut Track, off: [i32; 3]| {
        t.put(Kind::Crumble, off, &[6, 6, 6]);
    };
    t.flat(20);
    // A zig-zag of tiles, a gem on each corner.
    t.pace(8.0);
    for (x, z) in [(0, 3), (0, 9), (6, 9), (12, 9), (12, 15), (12, 21), (6, 21), (0, 21), (0, 27)] {
        tile(&mut t, [x, 0, z]);
    }
    t.gem([12, 0, 10]).gem([0, 0, 21]);
    t.speed = 7.0;
    t.way_at([0, 0, 8], Act::Roll).way_at([3, 0, 9], Act::Roll).way_at([12, 0, 10], Act::Roll).way_at([12, 0, 18], Act::Roll).way_at([9, 0, 21], Act::Roll).way_at([0, 0, 21], Act::Roll);
    t.at = t.spot([0, 0, 30]);
    t.speed = 14.0;
    t.way(Act::Roll);
    t.flat(20).check().left(18, 10).flat(16).gap(10, 0);
    for i in 0..5 {
        tile(&mut t, [0, 0, 3 + 6 * i]);
    }
    t.gem([0, 0, 15]);
    t.relic([-14, 0, 15]);
    tile(&mut t, [-14, 0, 15]);
    t.at = t.spot([0, 0, 30]);
    t.way(Act::Roll);
    t.gap(10, 0).flat(24);
    t.put(Kind::Gate, [0, 0, -4], &[10, 8, 0]);
    t.goal().build(3)
}

fn assembly_line() -> Entry {
    let mut t = Track::new("ASSEMBLY LINE", "Belts, hammers and arms. Each has a rhythm.");
    t.flat(20);
    let belt = |t: &mut Track, length: i32, speed: i32| {
        t.put(Kind::Belt, [0, 0, length / 2], &[10, length, speed]);
        t.at = t.spot([0, 0, length]);
        t.way(Act::Roll);
    };
    belt(&mut t, 30, -7);
    t.flat(12).ferry(18, 6, 46).flat(20).check().right(18, 12).flat(16);
    t.dodge(Kind::Hammer, 8, &[14, 4, 65, 26, 0], 16).flat(26).pinwheel(18, 40, 2).flat(12).check();
    belt(&mut t, 40, 12);
    t.fast(30.0);
    t.ramp(5, 12).fly(24, -5).flat(44).relic([0, 9, -30]);
    t.left(20, 26).flat(14).ferry(22, 0, 44).flat(16).goal().build(3)
}

fn press_room() -> Entry {
    let mut t = Track::new("PRESS ROOM", "It comes down hard and goes up slowly. Go under as it leaves.");
    t.flat(26).dodge(Kind::Crusher, 9, &[10, 6, 6, 9, 30, 0], 18).flat(34).check();
    t.right(20, 24).flat(18).dodge(Kind::Laser, 6, &[10, 1, 14, 16, 0], 16).flat(26).dodge(Kind::Laser, 6, &[10, 1, 12, 12, 5], 16).flat(24).check();
    t.left(20, 26).flat(20).dodge(Kind::Crusher, 9, &[10, 6, 8, 10, 26, 8], 18).flat(30);
    t.dodge(Kind::Hammer, 8, &[16, 5, 70, 28, 0], 16).flat(26).relic([0, 11, -14]);
    t.put(Kind::Belt, [0, 0, 20], &[10, 40, 16]);
    t.at = t.spot([0, 0, 40]);
    t.way(Act::Roll);
    t.boost(6, 30).fly(20, -3).flat(40).goal().build(3)
}

fn meltdown() -> Entry {
    let mut t = Track::new("MELTDOWN", "Leave by the front door. It is a long front door.");
    t.flat(20).bend(1, 26, 36, -8).flat(16).gap(14, 0).flat(16).pinwheel(18, 42, 2).flat(16).check();
    t.left(20, 28);
    for _ in 0..5 {
        t.put(Kind::Crumble, [0, 0, 4], &[8, 8, 4]);
        t.at = t.spot([0, 0, 8]);
    }
    t.way(Act::Roll);
    t.flat(16).ferry(20, 8, 44).flat(20).check().hill(-14, 30).left(26, 38).flat(26).boost(10, 33).looped(10, 1).flat(16).relic([-14, 2, -6]);
    t.put(Kind::Box, [-14, 2, -6], &[6, 1, 6]);
    t.ramp(6, 14).fly(26, -8).wide(14).flat(54).goal().build(3)
}

// ---- Far Orbit ---------------------------------------------------------------------------

fn folded_space() -> Entry {
    let mut t = Track::new("FOLDED SPACE", "Warps keep your speed. Which one leads home?");
    t.wide(30).flat(30);
    // Three doors: the left one holds a gem, the right one a gem, the middle one the way out,
    // and it is no use until both are in hand.
    let hub = t.at;
    let room = |t: &mut Track, side: i32| {
        t.put(Kind::Warp, [side * 10, 0, -6], &[side * 60, 10, 0, 0]);
        t.put(Kind::Box, [side * 70, 10, -2], &[14, 1, 26]);
        t.gem([side * 70, 10, 4]);
        t.put(Kind::Warp, [side * 70, 10, 9], &[side * -70, -10, -30, 0]);
    };
    room(&mut t, -1);
    room(&mut t, 1);
    t.route.pop();
    t.speed = 10.0;
    for side in [-1, 1] {
        t.way_at([side * 10, 0, -14], Act::Roll).way_at([side * 10, 0, -6], Act::Roll);
        t.route.push(Way { at: t.spot([side * 70, 10, 4]).as_vec3() * 0.5, speed: 10.0, act: Act::Fly });
        t.route.push(Way { at: t.spot([side * 70, 10, 9]).as_vec3() * 0.5, speed: 10.0, act: Act::Fly });
        t.route.push(Way { at: t.spot([0, 0, -18]).as_vec3() * 0.5, speed: 8.0, act: Act::Fly });
    }
    t.at = hub;
    t.speed = 14.0;
    t.way(Act::Roll);
    t.wide(10).flat(10);
    t.put(Kind::Gate, [0, 0, -4], &[10, 8, 0]);
    t.flat(16).check().right(18, 20).flat(16);
    t.put(Kind::Warp, [0, 0, -2], &[0, 40, 30, 1]);
    t.at = t.spot([0, 40, 28]);
    t.rot = (t.rot + 1) % 4;
    t.at = t.spot([0, 0, -4]);
    t.speed = 12.0;
    t.wide(14).flat(30).act(Act::Fly);
    t.relic([16, 4, -10]);
    t.put(Kind::Box, [16, 4, -10], &[6, 1, 6]);
    t.wide(10).hill(-12, 28).goal().build(4)
}

fn long_fall() -> Entry {
    let mut t = Track::new("LONG FALL", "Leap with the power button. Feather turns a fall into a flight.");
    t.flat(24);
    t.put(Kind::Power, [0, 0, -12], &[1]);
    t.pace(10.0).act(Act::Power);
    t.at = t.spot([0, 10, 18]);
    t.speed = 12.0;
    t.way_at([0, 0, 4], Act::Fly);
    t.speed = 14.0;
    t.wide(16).flat(26).check().right(18, 0).flat(20);
    t.put(Kind::Power, [0, 0, -12], &[2]);
    t.act(Act::Power);
    t.at = t.spot([0, -14, 36]);
    t.speed = 16.0;
    t.way_at([0, 0, 6], Act::Fly);
    t.wide(20).flat(40).check().relic([0, 14, -34]);
    t.wide(10).left(20, 26).flat(20);
    t.put(Kind::Power, [0, 0, -14], &[0]);
    t.act(Act::Power);
    t.fly(24, -6).wide(16).flat(60).goal().build(4)
}

fn switchyard() -> Entry {
    let mut t = Track::new("SWITCHYARD", "Two switches, one short clock. Touch them in the right order.");
    t.wide(40).flat(40);
    let end = t.at;
    // The far gate needs channel 1 and, right behind it, channel 2, both on timers.
    t.put(Kind::Switch, [-15, 0, -8], &[1, 75]);
    t.put(Kind::Switch, [15, 0, -30], &[2, 48]);
    for (x, z, w, l) in [(-6, -20, 1, 26), (8, -16, 14, 1)] {
        t.skinned(Skin::Wall, |t| {
            t.put(Kind::Box, [x, 4, z], &[w, 4, l]);
        });
    }
    t.gem([-14, 0, -34]);
    t.route.pop();
    t.speed = 9.0;
    t.way_at([-14, 0, -36], Act::Roll).way_at([-15, 0, -26], Act::Roll).way_at([-15, 0, -8], Act::Roll).way_at([-3, 0, -4], Act::Roll).way_at([-3, 0, -14], Act::Roll).way_at([-1, 0, -21], Act::Roll);
    t.way_at([15, 0, -30], Act::Roll).way_at([1, 0, -22], Act::Roll).way_at([-3, 0, -14], Act::Roll).way_at([-1, 0, -6], Act::Roll);
    t.at = end;
    t.speed = 14.0;
    t.way(Act::Gate(2));
    t.wide(10).flat(20);
    t.put(Kind::Gate, [0, 0, -16], &[10, 8, 1]);
    t.put(Kind::Gate, [0, 0, -10], &[10, 8, 2]);
    t.check().right(20, 26).flat(24).gap(12, 2).flat(20).relic([-13, 5, -6]);
    t.put(Kind::Box, [-13, 5, -6], &[6, 1, 6]);
    t.goal().build(4)
}

fn slingshot() -> Entry {
    let mut t = Track::new("SLINGSHOT", "Three loops. The only brake is your nerve.");
    t.flat(24).boost(6, 32).flat(14).looped(10, 1).flat(20).boost(6, 34).looped(11, -1).flat(20).check().bend(1, 30, 42, 10).bend(1, 30, 42, 10).flat(20).boost(8, 32).ramp(7, 16).fly(44, -10);
    t.wide(14).flat(50).check().wide(10).left(28, 42).flat(28).boost(10, 38).looped(13, 1).flat(20).relic([0, 14, 2]);
    t.bend(-1, 26, 38, -10).flat(20).gap(16, 0).flat(24).goal().build(4)
}

fn cannonade() -> Entry {
    let mut t = Track::new("CANNONADE", "Roll in, fly out. Steer a little; the barrel does the rest.");
    t.flat(24);
    t.pace(10.0).cannon(24, 45, 48, 0);
    t.wide(16).flat(50).check();
    // Light air: a jump that would never reach, does.
    t.wide(10).right(20, 20).flat(20);
    t.put(Kind::Gravity, [0, -10, 16], &[14, 44, 40, 25]);
    t.pace(16.0).gap(38, 6).wide(16).flat(50).check().relic([0, 12, -30]);
    t.pace(10.0).cannon(30, 68, 50, 24);
    t.wide(20).flat(40).check().wide(10).left(20, 24).flat(16);
    t.put(Kind::Turntable, [0, 0, 15], &[16, 1, 50, 0]);
    t.at = t.spot([0, 0, 30]);
    t.way(Act::Roll);
    t.flat(20).pace(10.0).cannon(34, 30, 72, -10);
    t.wide(20).flat(56).goal().build(4)
}

fn event_horizon() -> Entry {
    let mut t = Track::new("EVENT HORIZON", "All of it. Once more, without falling.");
    t.flat(20).bend(-1, 26, 36, -6).flat(16).gap(14, 2).flat(18).ferry(20, 0, 44).flat(16).check();
    t.pinwheel(18, 40, 2).flat(14).right(20, 30);
    for _ in 0..6 {
        t.put(Kind::Crumble, [0, 0, 4], &[8, 8, 3]);
        t.at = t.spot([0, 0, 8]);
    }
    t.way(Act::Roll);
    t.flat(16).check();
    t.put(Kind::Warp, [0, 0, 2], &[0, 60, 20, 3]);
    t.flat(6);
    t.way(Act::Roll);
    t.at = t.spot([0, 60, 16]);
    t.rot = (t.rot + 3) % 4;
    t.at = t.spot([0, 0, -4]);
    t.speed = 12.0;
    t.wide(14).flat(26).act(Act::Fly).check();
    t.speed = 16.0;
    t.wide(12).skinned(Skin::Ice, |t| {
        t.hill(-24, 56);
    });
    t.flat(16).right(32, 42).flat(28).boost(10, 36).looped(12, 1).flat(20).check().relic([0, 14, 8]);
    t.wide(10).ramp(6, 14).fly(30, -12).wide(16).flat(50).goal().build(4)
}

/// Best time of the pilot in every level, in milliseconds: the platinum time. Printed by
/// `cargo test -p slipstone --test campaign -- --nocapture`; a test keeps them honest.
const TIMES: [u32; 30] = [8567, 13873, 11430, 16347, 15366, 13450, 10011, 21068, 13684, 13025, 23898, 25419, 10397, 16723, 8036, 12544, 15236, 18959, 15420, 11157, 10873, 25114, 18343, 25072, 11148, 14590, 13521, 23656, 17958, 32347];

/// Every campaign level, in order.
pub fn all() -> &'static [Entry] {
    static ALL: OnceLock<Vec<Entry>> = OnceLock::new();
    ALL.get_or_init(|| {
        let build: [fn() -> Entry; 30] = [
            first_roll, high_banks, stepping_stones, pocket_change, rolling_hills, garden_loop,
            green_light, crosstown, last_call, rooftops, the_drop, overpass,
            thin_ice, updraft, frozen_pipes, crystal_bridge, pendulum, avalanche,
            pinwheel, pinball, burning_bridges, assembly_line, press_room, meltdown,
            folded_space, long_fall, switchyard, slingshot, cannonade, event_horizon,
        ];
        build
            .iter()
            .zip(TIMES)
            .map(|(build, par)| {
                let mut entry = build();
                entry.level.par = par;
                entry
            })
            .collect()
    })
}

/// Neither runs into itself nor comes back too close under or over an earlier stretch.
fn clear_of_itself(route: &[Way]) -> bool {
    route.iter().enumerate().all(|(i, a)| {
        route.iter().skip(i + 1).enumerate().all(|(n, b)| {
            // (Points close along the way may be close together.)
            let along: f32 = route[i..=i + n + 1].windows(2).map(|w| w[0].at.distance(w[1].at)).sum();
            let gap = a.at - b.at;
            along < 26.0 || gap.xz().length() > 9.0 || gap.y.abs() > 7.0
        })
    })
}

/// A level nobody has seen before, that the pilot has finished without a fall.
pub fn surprise(seed: u64) -> Level {
    let mut rng = oz_core::rng::Rng::new(seed);
    const FIRST: [&str; 8] = ["LUCKY", "WILD", "SUDDEN", "CROOKED", "MIDNIGHT", "LITTLE", "ELECTRIC", "LOST"];
    const LAST: [&str; 8] = ["TANGLE", "DESCENT", "ERRAND", "RIBBON", "DETOUR", "CIRCUIT", "GAMBLE", "SPRINT"];
    for _ in 0..60 {
        let world = rng.below(5) as u8;
        let name = format!("{} {}", FIRST[rng.below(8)], LAST[rng.below(8)]);
        let mut t = Track::new("", "Made up a moment ago. Nobody has rolled it before you.");
        t.flat(24);
        for part in 0..5 + rng.below(5) {
            let side = if rng.below(2) == 0 { -1 } else { 1 };
            let even = |rng: &mut oz_core::rng::Rng, lo: i32, hi: i32| lo + rng.below(((hi - lo) / 2 + 1) as usize) as i32 * 2;
            match rng.below(10) {
                0 | 1 => { let r = even(&mut rng, 18, 28); let rise = -even(&mut rng, 0, 8); t.bend(side, r, 30, rise).flat(12); }
                2 => { let r = even(&mut rng, 20, 26); t.bend(side, r, 32, 0).bend(-side, r, 32, 0).flat(12); }
                3 => { let d = even(&mut rng, 8, 16); t.hill(-d, d * 2 + 8).flat(14); }
                4 => { let l = even(&mut rng, 10, 14); t.flat(20).gap(l, 0).flat(26); }
                5 => { t.flat(16).boost(8, 30).flat(16).looped(9, side).flat(20); }
                6 => { let l = even(&mut rng, 26, 34); t.flat(16).boost(8, 28).ramp(6, 14).fly(l, -8).wide(14).flat(44).wide(10); }
                7 => { let d = even(&mut rng, 16, 28); t.spiral(side, 22, 30, -d, 4).flat(18); }
                8 => { t.wave(48, -6, 2, 3).flat(14); }
                _ => { t.flat(12).ferry(18, 0, 46).flat(18); }
            }
            if part % 2 == 1 {
                t.check();
            }
        }
        t.flat(12).goal();
        let mut entry = t.build(world);
        if !clear_of_itself(&entry.route) {
            continue;
        }
        entry.level.name = name;
        let course = crate::physics::Course::new(&entry.level);
        if let Some((drove, _)) = crate::pilot::best(&course, &entry.route)
            && drove.falls == 0
            && let Some(ms) = drove.ms
        {
            entry.level.par = ms;
            return entry.level;
        }
    }
    all()[0].level.clone()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Medal {
    Bronze,
    Silver,
    Gold,
    Platinum,
}

impl Medal {
    pub const ALL: [Medal; 4] = [Medal::Bronze, Medal::Silver, Medal::Gold, Medal::Platinum];

    pub fn title(self) -> &'static str {
        ["BRONZE", "SILVER", "GOLD", "PLATINUM"][self as usize]
    }

    /// The time to beat for this medal, given the author's.
    pub fn time(self, par: u32) -> u32 {
        // Rounded to a tenth: easier to remember, easier to chase.
        let ms = par as u64 * [220, 150, 115, 100][self as usize] / 100;
        if self == Medal::Platinum { ms as u32 } else { (ms / 100 * 100) as u32 }
    }

    pub fn earned(ms: u32, par: u32) -> Option<Medal> {
        if par == 0 {
            return None;
        }
        Self::ALL.into_iter().rev().find(|m| ms <= m.time(par))
    }
}
