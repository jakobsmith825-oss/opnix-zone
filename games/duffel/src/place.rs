//! The city: another one for every seed, the same on every machine that knows it.
//!
//! It is a grid of small tiles. Roads cut it into blocks; a block is a park, a square, a car park, a
//! yard, or lots with buildings. A building is laid out in a [`Frame`] of its own, as if its front
//! were always at the bottom, and furnished by its [`Trade`].

use oz_arcade::prelude::*;
use crate::{house::{House, STRIP}, quarter::Quarter};
use oz_core::rng::Rng;
use std::{cmp::Reverse, collections::BinaryHeap};

/// Metres.
pub const TILE: f32 = 0.5;
/// How many blocks there are each way.
const BLOCKS: usize = 6;
/// Tiles: a pavement, and the road between two of them. (How large blocks are is up to the [`Quarter`].)
const WALK: i32 = 6;
const ROAD: i32 = 16;
const ALLEY: i32 = 7;
/// The barricade around it all.
const RIM: i32 = 3;
/// The road from where the van gave up to the city's gate: how long, and how far to each side.
const APPROACH: i32 = 156;
const VERGE: i32 = 23;
/// Tiles from its start to each line of barricades held by whoever has the city.
const LINES: [i32; 3] = [56, 92, 126];
pub const WALL_HIGH: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Road,
    Walk,
    Alley,
    Grass,
    Square,
    Floor,
    Wall,
    /// Stops people until somebody shoots it.
    Glass,
    /// The steel door of the vault: stops everything until it is cut or blown open.
    Door,
    /// A door in the house: the same, until somebody kicks it in.
    Shut,
    /// Furniture one can shoot over.
    Low,
    /// What stops bullets too: cars, shelves, crates.
    Cover,
}

impl Tile {
    pub fn stops_feet(self) -> bool {
        matches!(self, Tile::Wall | Tile::Glass | Tile::Low | Tile::Cover | Tile::Door | Tile::Shut)
    }
    pub fn stops_shots(self) -> bool {
        matches!(self, Tile::Wall | Tile::Cover | Tile::Door | Tile::Shut)
    }
    pub fn stops_eyes(self) -> bool {
        matches!(self, Tile::Wall | Tile::Door | Tile::Shut)
    }
}

/// What a building is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trade {
    Coffee,
    Diner,
    Grocery,
    Pharmacy,
    Guns,
    Clothes,
    Electronics,
    Bank,
    Garage,
    Bar,
    Laundry,
    Books,
    Arcade,
    Office,
    Flat,
    Storage,
    /// Nobody gets in here: only something tall to walk around.
    Tower,
    /// The one building that is guarded, and worth it.
    Vault,
}

impl Trade {
    const OPEN: [Trade; 16] = [
        Trade::Coffee, Trade::Diner, Trade::Grocery, Trade::Pharmacy, Trade::Guns, Trade::Clothes, Trade::Electronics, Trade::Bank, Trade::Garage, Trade::Bar, Trade::Laundry, Trade::Books, Trade::Arcade,
        Trade::Office, Trade::Flat, Trade::Storage,
    ];
    /// Over the door.
    pub fn signs(self) -> &'static [&'static str] {
        match self {
            Trade::Coffee => &["SLOW DRIP COFFEE", "THE THIRD CUP", "BEAN THERE"],
            Trade::Diner => &["ROSIE'S DINER", "ALL NIGHT EGGS", "BLUE PLATE"],
            Trade::Grocery => &["CORNER GROCERY", "FRESHWAY", "DAILY MARKET"],
            Trade::Pharmacy => &["CROSS PHARMACY", "WELL AGAIN"],
            Trade::Guns => &["IRON & SONS GUNS", "THE ARMORY"],
            Trade::Clothes => &["THREADBARE", "SECOND SKIN CLOTHES"],
            Trade::Electronics => &["VOLT ELECTRONICS", "PIXEL REPAIR"],
            Trade::Bank => &["FIRST CITY BANK", "MUTUAL TRUST"],
            Trade::Garage => &["GREASE MONKEY GARAGE", "TORQUE AUTO"],
            Trade::Bar => &["THE LAST CALL", "RUSTY NAIL BAR"],
            Trade::Laundry => &["SPIN CYCLE LAUNDRY", "SUDS"],
            Trade::Books => &["DOG EAR BOOKS", "CHAPTER TWO"],
            Trade::Arcade => &["HIGH SCORE ARCADE", "COIN DROP"],
            Trade::Office => &["CITY OFFICES", "LEDGERWORKS"],
            Trade::Flat => &["APARTMENTS", "MAPLE HOUSE"],
            Trade::Storage => &["U-STACK STORAGE", "DEPOT 9"],
            Trade::Tower => &[""],
            Trade::Vault => &["THE RESERVE", "BLACKWELL DEPOSIT", "FORT NICKEL"],
        }
    }
    /// Its light: every shop has another.
    pub fn light(self) -> Vec3 {
        match self {
            Trade::Coffee | Trade::Books | Trade::Flat => Vec3::new(1.0, 0.70, 0.38),
            Trade::Diner => Vec3::new(1.0, 0.45, 0.35),
            Trade::Grocery | Trade::Office => Vec3::new(0.90, 1.0, 0.92),
            Trade::Pharmacy => Vec3::new(0.45, 1.0, 0.62),
            Trade::Guns | Trade::Garage | Trade::Storage => Vec3::new(1.0, 0.82, 0.55),
            Trade::Clothes => Vec3::new(1.0, 0.60, 0.80),
            Trade::Electronics => Vec3::new(0.45, 0.72, 1.0),
            Trade::Bank => Vec3::new(1.0, 0.90, 0.68),
            Trade::Bar => Vec3::new(1.0, 0.40, 0.16),
            Trade::Laundry => Vec3::new(0.62, 0.92, 1.0),
            Trade::Arcade => Vec3::new(0.78, 0.36, 1.0),
            Trade::Tower => Vec3::new(0.5, 0.6, 0.8),
            Trade::Vault => Vec3::new(0.72, 0.86, 1.0),
        }
    }
}

/// Things that stand somewhere. Sizes are in tiles, across and deep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Counter,
    Register,
    Table,
    Booth,
    Shelf,
    Books,
    Fridge,
    Rack,
    Display,
    GunCase,
    Desk,
    Washer,
    Cabinet,
    PoolTable,
    Sofa,
    Bed,
    Crate,
    Safe,
    Workbench,
    Plant,
    Car,
    Van,
    Dumpster,
    Container,
    Tree,
    StreetLamp,
    Bench,
    Bin,
    Hydrant,
    Kiosk,
    BusStop,
    Fountain,
    /// What all the guards are there for.
    Strongbox,
    CashMachine,
}

impl Kind {
    pub(crate) fn size(self) -> (i32, i32) {
        match self {
            Kind::Register | Kind::Tree | Kind::StreetLamp | Kind::Bin | Kind::Hydrant | Kind::Plant => (1, 1),
            Kind::Counter | Kind::Rack | Kind::Workbench | Kind::GunCase => (4, 2),
            Kind::Table | Kind::Washer | Kind::Cabinet | Kind::Safe | Kind::CashMachine => (2, 2),
            Kind::Booth => (4, 3),
            Kind::Shelf | Kind::Books => (6, 2),
            Kind::Fridge => (4, 2),
            Kind::Display | Kind::Desk => (4, 2),
            Kind::PoolTable | Kind::Bed => (5, 3),
            Kind::Sofa => (4, 2),
            Kind::Crate => (3, 3),
            Kind::Car => (4, 9),
            Kind::Van => (5, 11),
            Kind::Dumpster => (4, 2),
            Kind::Container => (12, 5),
            Kind::Bench => (4, 1),
            Kind::Kiosk => (5, 4),
            Kind::BusStop => (7, 2),
            Kind::Fountain => (9, 9),
            Kind::Strongbox => (3, 2),
        }
    }
    fn tile(self) -> Tile {
        match self {
            Kind::Shelf | Kind::Books | Kind::Fridge | Kind::Cabinet | Kind::Crate | Kind::Safe | Kind::Car | Kind::Van | Kind::Dumpster | Kind::Container | Kind::Tree | Kind::Kiosk | Kind::Washer | Kind::Strongbox | Kind::CashMachine => Tile::Cover,
            _ => Tile::Low,
        }
    }
    /// How long one looks through it, and how good what is in it can be. None: nothing to find.
    fn search(self) -> Option<Find> {
        match self {
            Kind::Register => Some(Find::Register),
            Kind::Fridge | Kind::Shelf => Some(Find::Shelf),
            Kind::GunCase => Some(Find::GunCase),
            Kind::Workbench => Some(Find::Workbench),
            Kind::CashMachine => Some(Find::CashMachine),
            Kind::Safe => Some(Find::Safe),
            Kind::Strongbox => Some(Find::Strongbox),
            Kind::Crate => Some(Find::Crate),
            Kind::Dumpster => Some(Find::Dumpster),
            Kind::Desk | Kind::Bed => Some(Find::Drawer),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Find {
    Register,
    Shelf,
    Drawer,
    Dumpster,
    Crate,
    GunCase,
    Safe,
    /// A stash bag somebody left behind.
    Bag,
    /// Behind the steel door: always a good one.
    Strongbox,
    Workbench,
    CashMachine,
}

/// What only somebody who learnt it can open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    Case,
    Safe,
    Machine,
}
impl Lock {
    pub const ALL: [Lock; 3] = [Lock::Case, Lock::Safe, Lock::Machine];
}

impl Find {
    pub fn name(self) -> &'static str {
        ["REGISTER", "SHELVES", "DRAWERS", "DUMPSTER", "CRATE", "GUN CASE", "SAFE", "STASH BAG", "STRONGBOX", "WORKBENCH", "CASH MACHINE"][self as usize]
    }
    pub fn seconds(self) -> f32 {
        [1.4, 1.6, 1.4, 2.0, 2.2, 2.6, 5.0, 0.6, 3.0, 2.6, 4.5][self as usize]
    }
    pub fn lock(self) -> Option<Lock> {
        match self {
            Find::GunCase => Some(Lock::Case),
            Find::Safe => Some(Lock::Safe),
            Find::CashMachine => Some(Lock::Machine),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Prop {
    pub kind: Kind,
    pub at: Vec2,
    /// Its front looks this way: 0 is +Z, growing towards +X.
    pub yaw: f32,
    /// For whoever paints it.
    pub dice: u32,
}

/// Something to look through, which may be locked.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub find: Find,
    pub at: Vec2,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lot {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

impl Lot {
    fn wide(&self) -> i32 {
        self.x1 - self.x0
    }
    fn deep(&self) -> i32 {
        self.y1 - self.y0
    }
    pub fn holds(&self, at: Vec2) -> bool {
        let (x, y) = ((at.x / TILE).floor() as i32, (at.y / TILE).floor() as i32);
        x >= self.x0 && x < self.x1 && y >= self.y0 && y < self.y1
    }
    pub fn middle(&self) -> Vec2 {
        Vec2::new((self.x0 + self.x1) as f32, (self.y0 + self.y1) as f32) * TILE * 0.5
    }
    /// In metres.
    pub fn size(&self) -> Vec2 {
        Vec2::new(self.wide() as f32, self.deep() as f32) * TILE
    }
}

#[derive(Clone, Debug)]
pub struct Building {
    pub lot: Lot,
    pub trade: Trade,
    pub sign: &'static str,
    /// Where its front looks to.
    pub front: Vec2,
    /// The middle of its front door.
    pub door: Vec2,
    pub high: f32,
    pub dice: u32,
    /// Where its lamps hang.
    pub lamps: Vec<Vec2>,
}

/// How much of whoever stands there is behind a block for an eye up there, 0..1: from `low` to `top` on the ground, and so tall.
pub fn hides(low: Vec2, top: Vec2, tall: f32, who: Vec2, eye: Vec3) -> f32 {
    /// Feet, belly and head, in metres.
    const BODY: [f32; 3] = [0.1, 1.0, 1.9];
    let behind = |high: f32| {
        // (The part of the line to the eye that is over the lot, and under the top of the house.)
        let way = Vec2::new(eye.x, eye.z) - who;
        let (mut from, mut to) = (0.0f32, ((tall - high) / (eye.y - high).max(0.1)).clamp(0.0, 1.0));
        for (at, way, low, top) in [(who.x, way.x, low.x, top.x), (who.y, way.y, low.y, top.y)] {
            if way.abs() < 1e-4 {
                if !(low..top).contains(&at) {
                    return false;
                }
                continue;
            }
            let (a, b) = ((low - at) / way, (top - at) / way);
            (from, to) = (from.max(a.min(b)), to.min(a.max(b)));
        }
        from < to
    };
    BODY.iter().filter(|high| behind(**high)).count() as f32 / BODY.len() as f32
}

impl Building {
    /// How much of whoever stands outside there is behind it for an eye up there: 0 is nothing, 1 is all of them.
    pub fn hides(&self, who: Vec2, eye: Vec3) -> f32 {
        /// What stands along the edge of a roof, in metres.
        const EDGE_METRES: f32 = 0.65;
        /// How far the awning over a door reaches, to each side and out.
        const AWNING_METRES: Vec2 = Vec2::new(2.2, 1.4);
        if self.lot.holds(who) {
            return 0.0;
        }
        let off = who - self.door;
        if self.trade != Trade::Tower && off.perp_dot(self.front).abs() < AWNING_METRES.x && (0.0..AWNING_METRES.y).contains(&off.dot(self.front)) {
            return 1.0;
        }
        let half = self.lot.size() * 0.5;
        hides(self.lot.middle() - half, self.lot.middle() + half, self.high + EDGE_METRES, who, eye)
    }
}

/// A lot seen from its front: `u` goes along the front, `v` goes in.
#[derive(Clone, Copy)]
struct Frame {
    lot: Lot,
    /// 0: the front is at the top (-Z), 1: right, 2: bottom, 3: left.
    side: usize,
}

impl Frame {
    fn wide(&self) -> i32 {
        if self.side.is_multiple_of(2) { self.lot.wide() } else { self.lot.deep() }
    }
    fn deep(&self) -> i32 {
        if self.side.is_multiple_of(2) { self.lot.deep() } else { self.lot.wide() }
    }
    fn tile(&self, u: i32, v: i32) -> (i32, i32) {
        let l = &self.lot;
        match self.side {
            0 => (l.x0 + u, l.y0 + v),
            1 => (l.x1 - 1 - v, l.y0 + u),
            2 => (l.x1 - 1 - u, l.y1 - 1 - v),
            _ => (l.x0 + v, l.y1 - 1 - u),
        }
    }
    /// The middle of something `w` by `d` tiles whose first tile is there.
    fn middle(&self, u: i32, v: i32, w: i32, d: i32) -> Vec2 {
        let (a, b) = (self.tile(u, v), self.tile(u + w - 1, v + d - 1));
        Vec2::new((a.0 + b.0 + 1) as f32, (a.1 + b.1 + 1) as f32) * TILE * 0.5
    }
    /// Which way out of the front is.
    fn out(&self) -> Vec2 {
        [Vec2::NEG_Y, Vec2::X, Vec2::Y, Vec2::NEG_X][self.side]
    }
    fn yaw(&self) -> f32 {
        let out = self.out();
        out.x.atan2(out.y)
    }
}

/// Where a way out leads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Way {
    /// To the next district, for whoever has a key.
    Van,
    /// Home.
    Sewer,
}

/// A way out of the city.
#[derive(Clone, Copy, Debug)]
pub struct Exit {
    pub at: Vec2,
    pub name: &'static str,
    pub way: Way,
}

/// The road into the city, from the van that broke down.
#[derive(Clone, Debug)]
pub struct Approach {
    pub lot: Lot,
    /// The middle of the city's gate.
    pub gate: Vec2,
    pub start: Vec2,
    /// Behind each line of barricades.
    pub lines: Vec<Vec2>,
}

/// The building with the steel door.
#[derive(Clone, Debug, Default)]
pub struct Vault {
    pub lot: Lot,
    /// The tiles of the door, its middle, and whether it is as wide as X or as Z.
    pub door: Vec<usize>,
    pub door_at: Vec2,
    pub along_x: bool,
    /// Where guards stand.
    pub posts: Vec<Vec2>,
}

/// How close to the middle of a way out one has to stand.
pub const EXIT_METRES: f32 = 4.0;
const EXITS: [(&str, Way); 5] = [("NORTH SEWER", Way::Sewer), ("BAKERY VAN", Way::Van), ("OLD SEWER", Way::Sewer), ("NIGHT VAN", Way::Van), ("RIVER SEWER", Way::Sewer)];

pub struct Place {
    pub seed: u64,
    pub quarter: Quarter,
    /// Tiles each way, with the house beside the city; and without it, which is what a map shows.
    pub side: i32,
    pub land: i32,
    tiles: Vec<Tile>,
    /// Where somebody fits.
    free: Vec<bool>,
    pub buildings: Vec<Building>,
    pub props: Vec<Prop>,
    pub spots: Vec<Spot>,
    pub exits: Vec<Exit>,
    /// Where each player begins.
    pub starts: Vec<Vec2>,
    /// The middles of all crossings.
    pub crossings: Vec<Vec2>,
    /// Panes of glass by their tile.
    pub panes: Vec<usize>,
    /// Blocks as they were cut, for the map.
    pub blocks: Vec<Lot>,
    pub greens: Vec<Lot>,
    pub vault: Vault,
    /// Tiles along one side of the city itself: `side` has the road before it too.
    pub town: i32,
    pub approach: Option<Approach>,
    pub house: House,
    /// So many of the spots, the first ones, are in the city; the rest is in the house.
    pub street_spots: usize,
}

/// How wide somebody is, from the middle.
pub const BODY: f32 = 0.38;

/// What is on a block that has no houses.
#[derive(Clone, Copy)]
enum What {
    Park,
    Square,
    CarPark,
    Yard,
    Fortress,
}

impl Place {
    /// A city one is in from the start.
    pub fn new(seed: u64) -> Self {
        Self::of(seed, false)
    }
    /// With `road`, one has to fight one's way into it first.
    pub fn of(seed: u64, road: bool) -> Self {
        let mut rng = Rng::new(seed ^ 0xd0ff);
        let quarter = Quarter::of(seed);
        let (least, most) = quarter.block();
        let mut cut = || -> Vec<(i32, i32)> {
            let mut at = RIM + ROAD + WALK;
            (0..BLOCKS)
                .map(|_| {
                    let long = least + 2 * rng.below(((most - least) / 2 + 1) as usize) as i32;
                    let from = at;
                    at += long + ROAD + 2 * WALK;
                    (from, from + long)
                })
                .collect()
        };
        let (xs, ys) = (cut(), cut());
        let town = xs[BLOCKS - 1].1.max(ys[BLOCKS - 1].1) + WALK + ROAD + RIM;
        let land = town + if road { APPROACH } else { 0 };
        let side = land + STRIP;
        let mut p = Self {
            seed, quarter, side, land, town, approach: None, house: default(), street_spots: 0, tiles: vec![Tile::Road; (side * side) as usize], free: Vec::new(), buildings: Vec::new(), props: Vec::new(), spots: Vec::new(), exits: Vec::new(), starts: Vec::new(), crossings: Vec::new(),
            panes: Vec::new(), blocks: Vec::new(), greens: Vec::new(), vault: default(),
        };
        p.fill(Lot { x0: land, y0: 0, x1: side, y1: side }, Tile::Wall);
        p.fill(Lot { x0: 0, y0: land, x1: side, y1: side }, Tile::Wall);
        for i in 0..town {
            for k in 0..RIM {
                for (x, y) in [(i, k), (i, town - 1 - k), (k, i), (town - 1 - k, i)] {
                    p.set(x, y, Tile::Wall);
                }
            }
        }
        // The middles of the roads.
        let lanes = |cuts: &[(i32, i32)]| -> Vec<i32> { std::iter::once(RIM + ROAD / 2).chain(cuts.iter().map(|c| c.1 + WALK + ROAD / 2)).collect() };
        let (lx, ly) = (lanes(&xs), lanes(&ys));
        p.crossings = lx.iter().flat_map(|x| ly.iter().map(|y| Vec2::new(*x as f32, *y as f32) * TILE)).collect();

        // What is on each block: mostly buildings, and never two parks side by side by accident.
        let mut trades: Vec<Trade> = Vec::new();
        let mut blocks: Vec<usize> = (0..BLOCKS * BLOCKS).collect();
        shuffle(&mut blocks, &mut rng);
        let many = quarter.blocks();
        let mix: Vec<(What, usize)> = [(What::Fortress, 1), (What::Park, many.parks), (What::Square, many.squares), (What::CarPark, many.car_parks), (What::Yard, many.yards)].into_iter().flat_map(|(what, many)| (0..many).map(move |i| (what, i % 2))).collect();
        for (n, block) in blocks.into_iter().enumerate() {
            let ((x0, x1), (y0, y1)) = (xs[block % BLOCKS], ys[block / BLOCKS]);
            let lot = Lot { x0, y0, x1, y1 };
            p.fill(Lot { x0: x0 - WALK, y0: y0 - WALK, x1: x1 + WALK, y1: y1 + WALK }, Tile::Walk);
            p.blocks.push(lot);
            // (Every other park is a wood, every other square a bazaar, every other yard full to the brim.)
            match mix.get(n) {
                Some((What::Park, 0)) => p.park(lot, &mut rng),
                Some((What::Park, _)) => p.grove(lot, &mut rng),
                Some((What::Square, 0)) => p.square(lot, &mut rng),
                Some((What::Square, _)) => p.bazaar(lot, &mut rng),
                Some((What::CarPark, _)) => p.car_park(lot, &mut rng),
                Some((What::Yard, 0)) => p.yard(lot, &mut rng),
                Some((What::Yard, _)) => p.stacks(lot, &mut rng),
                Some((What::Fortress, _)) => p.fortress(lot, &mut rng),
                None => p.houses(lot, &mut trades, &mut rng),
            }
            p.pavement(lot, &mut rng);
        }
        if road {
            p.road_in(lx[1 + rng.below(BLOCKS - 1)], &mut rng);
        }
        p.ways_out(&mut rng);
        p.parked(&lx, &ly, &mut rng);
        p.build_house(land);
        p.free = (0..side * side).map(|i| p.fits(i % side, i / side)).collect();
        p.lost_bags(&mut rng);
        p.keep_what_can_be_reached();
        let inside = p.house.lot;
        p.spots.sort_by_key(|s| inside.holds(s.at));
        p.street_spots = p.spots.iter().filter(|s| !inside.holds(s.at)).count();
        p.close_the_vault();
        p.close_the_house();
        p.panes = (0..p.tiles.len()).filter(|i| p.tiles[*i] == Tile::Glass).collect();
        p
    }

    // ---- Reading it ---------------------------------------------------------------------------

    /// How much a map shows.
    pub fn metres(&self) -> f32 {
        self.land as f32 * TILE
    }
    pub fn tile(&self, x: i32, y: i32) -> Tile {
        if x < 0 || y < 0 || x >= self.side || y >= self.side { Tile::Wall } else { self.tiles[(y * self.side + x) as usize] }
    }
    pub fn at(&self, at: Vec2) -> Tile {
        self.tile((at.x / TILE).floor() as i32, (at.y / TILE).floor() as i32)
    }
    pub fn index(&self, at: Vec2) -> usize {
        let on = |v: f32| ((v / TILE).floor() as i32).clamp(0, self.side - 1);
        (on(at.y) * self.side + on(at.x)) as usize
    }
    pub fn middle_of(&self, index: usize) -> Vec2 {
        let i = index as i32;
        Vec2::new((i % self.side) as f32 + 0.5, (i / self.side) as f32 + 0.5) * TILE
    }
    pub fn building(&self, at: Vec2) -> Option<usize> {
        self.buildings.iter().position(|b| b.lot.holds(at))
    }
    pub fn fits_at(&self, at: Vec2) -> bool {
        self.free[self.index(at)]
    }
    fn fits(&self, x: i32, y: i32) -> bool {
        (-1..=1).all(|dy| (-1..=1).all(|dx| !self.tile(x + dx, y + dy).stops_feet()))
    }

    /// Along the line from there: how far until something stops it, and which tile that is.
    pub fn ray(&self, from: Vec2, to: Vec2, stops: impl Fn(Tile) -> bool) -> Option<(f32, usize)> {
        let way = to - from;
        let long = way.length();
        if long < 1e-5 {
            return None;
        }
        let dir = way / long;
        let (mut x, mut y) = ((from.x / TILE).floor() as i32, (from.y / TILE).floor() as i32);
        let step = |d: f32| if d > 0.0 { 1 } else { -1 };
        let per = |d: f32| if d.abs() < 1e-6 { f32::INFINITY } else { TILE / d.abs() };
        let first = |at: f32, i: i32, d: f32| if d.abs() < 1e-6 { f32::INFINITY } else if d > 0.0 { ((i + 1) as f32 * TILE - at) / d } else { (i as f32 * TILE - at) / d };
        let (mut tx, mut ty) = (first(from.x, x, dir.x), first(from.y, y, dir.y));
        let mut gone = 0.0;
        loop {
            if stops(self.tile(x, y)) {
                return Some((gone, (y.clamp(0, self.side - 1) * self.side + x.clamp(0, self.side - 1)) as usize));
            }
            if tx < ty {
                (gone, tx, x) = (tx, tx + per(dir.x), x + step(dir.x));
            } else {
                (gone, ty, y) = (ty, ty + per(dir.y), y + step(dir.y));
            }
            if gone > long {
                return None;
            }
        }
    }
    pub fn sees(&self, from: Vec2, to: Vec2) -> bool {
        self.ray(from, to, Tile::stops_eyes).is_none()
    }
    pub fn clear_shot(&self, from: Vec2, to: Vec2) -> bool {
        self.ray(from, to, Tile::stops_shots).is_none()
    }

    /// Whether hands get from there to there: no farther than that, and not through walls or panes. (Over a
    /// counter they do, and through a window that is broken.)
    pub fn reaches(&self, from: Vec2, to: Vec2, metres: f32) -> bool {
        from.distance(to) < metres && self.ray(from, to, |t| t.stops_eyes() || t == Tile::Glass).is_none()
    }

    /// Where somebody ends up who wants to stand there: out of everything that stops them.
    pub fn slide(&self, mut at: Vec2) -> Vec2 {
        for _ in 0..3 {
            let (cx, cy) = ((at.x / TILE).floor() as i32, (at.y / TILE).floor() as i32);
            let mut worst: Option<(f32, Vec2)> = None;
            for y in cy - 1..=cy + 1 {
                for x in cx - 1..=cx + 1 {
                    if !self.tile(x, y).stops_feet() {
                        continue;
                    }
                    let low = Vec2::new(x as f32, y as f32) * TILE;
                    let near = at.clamp(low, low + TILE);
                    let away = at - near;
                    let gap = away.length();
                    let deep = BODY - gap;
                    if deep > 0.0 && worst.is_none_or(|w| deep > w.0) {
                        // (Inside of it: straight out from its middle.)
                        worst = Some((deep, if gap > 1e-4 { away / gap } else { (at - low - TILE * 0.5).normalize_or(Vec2::Y) }));
                    }
                }
            }
            let Some((deep, out)) = worst else { break };
            at += out * deep;
        }
        at
    }
    /// One pane falls out of its frame.
    pub fn shatter(&mut self, index: usize) -> bool {
        if self.tiles.get(index) == Some(&Tile::Door) {
            // (The door goes as a whole.)
            for i in self.vault.door.clone() {
                self.tiles[i] = Tile::Floor;
            }
            self.vault.door.clone().into_iter().for_each(|i| self.fit_around(i));
            return true;
        }
        if self.tiles.get(index) == Some(&Tile::Shut) {
            let all = self.house.doors.iter().find(|d| d.tiles.contains(&index)).map_or([index; 3], |d| d.tiles);
            all.iter().for_each(|i| self.tiles[*i] = Tile::Floor);
            all.iter().for_each(|i| self.fit_around(*i));
            return true;
        }
        if self.tiles.get(index) != Some(&Tile::Glass) {
            return false;
        }
        self.tiles[index] = Tile::Floor;
        self.fit_around(index);
        true
    }
    pub fn vault_is_shut(&self) -> bool {
        self.vault.door.first().is_some_and(|i| self.tiles[*i] == Tile::Door)
    }
    /// Who fits there and next to it now.
    pub(crate) fn fit_around(&mut self, index: usize) {
        let (x, y) = (index as i32 % self.side, index as i32 / self.side);
        for (x, y) in (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (x + dx, y + dy))) {
            let free = self.fits(x, y);
            self.free[(y * self.side + x) as usize] = free;
        }
    }

    // ---- Making it ----------------------------------------------------------------------------

    pub(crate) fn set_index(&mut self, index: usize, tile: Tile) {
        self.tiles[index] = tile;
    }
    pub(crate) fn set(&mut self, x: i32, y: i32, tile: Tile) {
        if x >= 0 && y >= 0 && x < self.side && y < self.side {
            self.tiles[(y * self.side + x) as usize] = tile;
        }
    }
    pub(crate) fn fill(&mut self, lot: Lot, tile: Tile) {
        for y in lot.y0..lot.y1 {
            for x in lot.x0..lot.x1 {
                self.set(x, y, tile);
            }
        }
    }
    /// Puts something down in a frame, front towards the front of the frame, if nothing is there yet.
    /// `turned`: a quarter turn, so that it is as deep as it would be wide.
    fn stand(&mut self, f: Frame, kind: Kind, u: i32, v: i32, turn: usize, rng: &mut Rng) -> bool {
        let (w, d) = if turn.is_multiple_of(2) { kind.size() } else { (kind.size().1, kind.size().0) };
        let inside = u >= 0 && v >= 0 && u + w <= f.wide() && v + d <= f.deep();
        let tiles: Vec<_> = (0..d).flat_map(|j| (0..w).map(move |i| (u + i, v + j))).map(|(u, v)| f.tile(u, v)).collect();
        if !inside || tiles.iter().any(|(x, y)| self.tile(*x, *y).stops_feet()) {
            return false;
        }
        tiles.iter().for_each(|(x, y)| self.set(*x, *y, kind.tile()));
        let at = f.middle(u, v, w, d);
        self.props.push(Prop { kind, at, yaw: f.yaw() + turn as f32 * std::f32::consts::FRAC_PI_2, dice: rng.below(1 << 20) as u32 });
        if let Some(find) = kind.search() {
            // Not every shelf is worth a look.
            let worth = match find {
                Find::Shelf | Find::Drawer => 0.35,
                Find::Crate => 0.55,
                _ => 1.0,
            };
            if rng.chance(worth) {
                self.spots.push(Spot { find, at });
            }
        }
        true
    }
    /// The same, by its first tile on the whole grid.
    pub(crate) fn stand_in(&mut self, lot: Lot, kind: Kind, x: i32, y: i32, turn: usize, rng: &mut Rng) -> bool {
        self.stand(Self::whole(lot), kind, x - lot.x0, y - lot.y0, turn, rng)
    }
    /// Whether somebody fits there, as it is now.
    pub(crate) fn fits_there(&self, at: Vec2) -> bool {
        // (Once all is built, only where one can get to.)
        self.fits((at.x / TILE).floor() as i32, (at.y / TILE).floor() as i32) && (self.free.is_empty() || self.fits_at(at))
    }
    fn whole(lot: Lot) -> Frame {
        Frame { lot, side: 0 }
    }

    fn park(&mut self, lot: Lot, rng: &mut Rng) {
        self.fill(lot, Tile::Grass);
        self.greens.push(lot);
        let f = Self::whole(lot);
        let (w, d) = (f.wide(), f.deep());
        // Two paths that cross, and a fountain where they do.
        self.fill(Lot { x0: lot.x0 + w / 2 - 4, x1: lot.x0 + w / 2 + 4, ..lot }, Tile::Square);
        self.fill(Lot { y0: lot.y0 + d / 2 - 4, y1: lot.y0 + d / 2 + 4, ..lot }, Tile::Square);
        self.fill(Lot { x0: lot.x0 + w / 2 - 11, x1: lot.x0 + w / 2 + 11, y0: lot.y0 + d / 2 - 11, y1: lot.y0 + d / 2 + 11 }, Tile::Square);
        self.stand(f, Kind::Fountain, w / 2 - 4, d / 2 - 4, 0, rng);
        for (u, v, turn) in [(-10, -2, 1), (9, -2, 1), (-2, -10, 0), (-2, 9, 0)] {
            self.stand(f, Kind::Bench, w / 2 + u, d / 2 + v, turn, rng);
        }
        self.stand(f, Kind::Kiosk, w / 2 + 6, d / 2 - 18, 0, rng);
        for (u, v) in [(w / 2 - 6, 8), (w / 2 + 5, d - 9), (8, d / 2 + 5), (w - 9, d / 2 - 6)] {
            self.stand(f, Kind::StreetLamp, u, v, 0, rng);
        }
        for _ in 0..70 {
            let (u, v) = (3 + rng.below((w - 6) as usize) as i32, 3 + rng.below((d - 6) as usize) as i32);
            let grass = (-4..=4).all(|j| (-4..=4).all(|i| { let (x, y) = f.tile(u + i, v + j); !self.tile(x, y).stops_feet() }));
            let (x, y) = f.tile(u, v);
            if grass && self.tile(x, y) == Tile::Grass {
                self.stand(f, Kind::Tree, u, v, 0, rng);
            }
        }
    }

    fn square(&mut self, lot: Lot, rng: &mut Rng) {
        self.fill(lot, Tile::Square);
        let f = Self::whole(lot);
        let (w, d) = (f.wide(), f.deep());
        self.stand(f, Kind::Fountain, w / 2 - 4, d / 2 - 4, 0, rng);
        // A market: stalls in a ring, with tables between them.
        for (u, v, turn) in [(12, 10, 0), (w / 2 - 2, 10, 0), (w - 17, 10, 0), (12, d - 14, 2), (w / 2 - 2, d - 14, 2), (w - 17, d - 14, 2)] {
            self.stand(f, Kind::Kiosk, u, v, turn, rng);
        }
        for v in (18..d - 20).step_by(7) {
            for u in (8..w - 9).step_by(8) {
                if (u - w / 2).abs() > 11 && rng.chance(0.65) {
                    self.stand(f, Kind::Table, u, v, 0, rng);
                }
            }
        }
        for (u, v) in [(5, 5), (w - 6, 5), (5, d - 6), (w - 6, d - 6)] {
            self.stand(f, Kind::StreetLamp, u, v, 0, rng);
            self.stand(f, Kind::Tree, u + if u < w / 2 { 5 } else { -5 }, v, 0, rng);
        }
    }

    /// A wood in the middle of the city: one path that bends, and trees wherever there is room.
    fn grove(&mut self, lot: Lot, rng: &mut Rng) {
        self.fill(lot, Tile::Grass);
        self.greens.push(lot);
        let f = Self::whole(lot);
        let (w, d) = (f.wide(), f.deep());
        let (bend, swing) = (rng.range(0.0, 6.0), rng.range(6.0, 12.0));
        for v in 0..d {
            let middle = w / 2 + ((v as f32 / d as f32 * 5.0 + bend).sin() * swing) as i32;
            for u in middle - 3..=middle + 3 {
                self.lay(f, u, v, Tile::Square);
            }
            if v % 22 == 11 {
                self.stand(f, Kind::StreetLamp, middle + 5, v, 0, rng);
                self.stand(f, Kind::Bench, middle - 6, v, 1, rng);
            }
        }
        for _ in 0..260 {
            let (u, v) = (3 + rng.below((w - 6) as usize) as i32, 3 + rng.below((d - 6) as usize) as i32);
            let grass = (-3..=3).all(|j| (-3..=3).all(|i| { let (x, y) = f.tile(u + i, v + j); self.tile(x, y) == Tile::Grass }));
            if grass {
                self.stand(f, Kind::Tree, u, v, 0, rng);
            }
        }
    }

    /// Row after row of stalls, back to back, with crates and tables between them.
    fn bazaar(&mut self, lot: Lot, rng: &mut Rng) {
        self.fill(lot, Tile::Square);
        let f = Self::whole(lot);
        let (w, d) = (f.wide(), f.deep());
        for v in (7..d - 12).step_by(15) {
            for u in (6..w - 9).step_by(10) {
                if (u + 2 - w / 2).abs() < 6 {
                    continue;
                }
                if rng.chance(0.72) {
                    self.stand(f, Kind::Kiosk, u, v, 2, rng);
                    self.stand(f, Kind::Kiosk, u, v + 4, 0, rng);
                } else if rng.chance(0.5) {
                    self.stand(f, Kind::Crate, u, v + 1, 0, rng);
                    self.stand(f, Kind::Table, u + 4, v + 4, 0, rng);
                }
            }
            self.stand(f, Kind::StreetLamp, w / 2 + if v % 2 == 0 { 5 } else { -5 }, v + 11, 0, rng);
        }
    }

    /// Containers side by side with narrow ways between them: nowhere does one see far.
    fn stacks(&mut self, lot: Lot, rng: &mut Rng) {
        self.fill(lot, Tile::Alley);
        let f = Self::whole(lot);
        let (w, d) = (f.wide(), f.deep());
        for (row, v) in (5..d - 10).step_by(9).enumerate() {
            for u in (4 + 7 * (row as i32 % 2)..w - 14).step_by(16) {
                match rng.below(8) {
                    0 => { self.stand(f, Kind::Crate, u + 2, v, 0, rng); self.stand(f, Kind::Crate, u + 7, v + 1, 0, rng); }
                    1 => { self.stand(f, Kind::StreetLamp, u + 5, v + 2, 0, rng); }
                    _ => { self.stand(f, Kind::Container, u, v, 0, rng); }
                }
            }
        }
        for (u, v) in [(2, 2), (w - 3, 2), (2, d - 3), (w - 3, d - 3)] {
            self.stand(f, Kind::StreetLamp, u, v, 0, rng);
        }
    }

    fn car_park(&mut self, lot: Lot, rng: &mut Rng) {
        self.fill(lot, Tile::Road);
        let f = Self::whole(lot);
        let (w, d) = (f.wide(), f.deep());
        for v in (6..d - 14).step_by(22) {
            for u in (5..w - 8).step_by(7) {
                if rng.chance(0.55) {
                    self.stand(f, Kind::Car, u, v, if rng.chance(0.5) { 0 } else { 2 }, rng);
                }
            }
            for u in [w / 4, 3 * w / 4] {
                self.stand(f, Kind::StreetLamp, u, v + 12, 0, rng);
            }
        }
    }

    fn yard(&mut self, lot: Lot, rng: &mut Rng) {
        self.fill(lot, Tile::Alley);
        let f = Self::whole(lot);
        let (w, d) = (f.wide(), f.deep());
        for v in (5..d - 14).step_by(12) {
            for u in (5..w - 13).step_by(17) {
                match rng.below(5) {
                    0 | 1 => { self.stand(f, Kind::Container, u, v, 0, rng); }
                    2 => (0..3).for_each(|i| { self.stand(f, Kind::Crate, u + i * 4, v + (i % 2) * 3, 0, rng); }),
                    3 => { self.stand(f, Kind::Car, u, v, 1, rng); }
                    _ => { self.stand(f, Kind::Dumpster, u, v, 0, rng); }
                }
            }
        }
        for (u, v) in [(3, 3), (w - 4, 3), (3, d - 4), (w - 4, d - 4), (w / 2 + 6, d / 2 + 2)] {
            self.stand(f, Kind::StreetLamp, u, v, 0, rng);
        }
    }

    /// A yard behind a wall with two gates, and in the middle of it the one building that is guarded:
    /// a hall full of cover, a steel door, and behind that what it is all for.
    fn fortress(&mut self, lot: Lot, rng: &mut Rng) {
        const YARD: i32 = 13;
        const GATE: i32 = 8;
        /// From the back wall to the inner one.
        const STRONGROOM: i32 = 13;
        self.fill(lot, Tile::Alley);
        let side = rng.below(4);
        let f = Frame { lot, side };
        let (w, d) = (f.wide(), f.deep());
        for u in 0..w {
            let gate = (u - w / 2).abs() < GATE / 2;
            for v in [1, d - 2] {
                if !gate {
                    self.lay(f, u, v, Tile::Wall);
                }
            }
        }
        for v in 1..d - 1 {
            self.lay(f, 0, v, Tile::Wall);
            self.lay(f, w - 1, v, Tile::Wall);
        }
        for (u, v) in [(4, 5), (w - 5, 5), (4, d - 6), (w - 5, d - 6), (w / 2 - 7, 5), (w / 2 + 7, d - 6)] {
            self.stand(f, Kind::StreetLamp, u, v, 0, rng);
        }
        for (u, v, kind) in [(w / 2 - 14, 5, Kind::Crate), (w / 2 + 11, 6, Kind::Crate), (4, d / 2 - 6, Kind::Crate), (w - 8, d / 2 + 4, Kind::Crate), (5, d / 2 + 8, Kind::Car), (w - 10, d / 2 - 14, Kind::Car)] {
            self.stand(f, kind, u, v, 0, rng);
        }
        let posts = [(w / 2 - 6, 8), (w / 2 + 6, 8), (6, d / 2), (w - 7, d / 2), (w / 2, d - 8)].map(|(u, v)| f.middle(u, v, 1, 1));

        let inner = Lot { x0: lot.x0 + YARD, y0: lot.y0 + YARD, x1: lot.x1 - YARD, y1: lot.y1 - YARD };
        let f = Frame { lot: inner, side };
        let (w, d) = (f.wide(), f.deep());
        self.fill(inner, Tile::Floor);
        for k in 0..2 {
            for u in 0..w {
                self.lay(f, u, k, Tile::Wall);
                self.lay(f, u, d - 1 - k, Tile::Wall);
            }
            for v in 0..d {
                self.lay(f, k, v, Tile::Wall);
                self.lay(f, w - 1 - k, v, Tile::Wall);
            }
        }
        let part = d - STRONGROOM;
        let door = w / 2 - 2;
        for k in 0..2 {
            for u in 0..w {
                self.lay(f, u, part + k, Tile::Wall);
            }
            for u in door..door + 4 {
                self.lay(f, u, k, Tile::Floor);
                self.lay(f, u, part + k, Tile::Floor);
            }
        }
        // The hall: desks to crouch behind, and crates.
        for v in (6..part - 5).step_by(6) {
            for u in (5..w - 8).step_by(8) {
                let way_in = (u + 2 - w / 2).abs() < 5;
                if !way_in || (v / 6) % 2 == 0 {
                    self.stand(f, if rng.chance(0.4) { Kind::Crate } else { Kind::Desk }, u, v, 0, rng);
                }
            }
        }
        for u in [w / 2 - 6, w / 2 - 1, w / 2 + 4] {
            self.stand(f, Kind::Strongbox, u, d - 4, 0, rng);
        }
        for (u, turn) in [(2, 3), (w - 4, 1)] {
            self.stand(f, Kind::GunCase, u, part + 5, turn, rng);
        }
        let mut door_tiles = Vec::new();
        for (u, k) in (door..door + 4).flat_map(|u| [(u, 0), (u, 1)]) {
            let (x, y) = f.tile(u, part + k);
            door_tiles.push((y * self.side + x) as usize);
        }
        let mut posts = posts.to_vec();
        posts.extend([(w / 2, 5), (5, part / 2 + 3), (w - 6, part / 2 + 3), (w / 2 - 5, part - 4), (w / 2 + 5, part - 4)].map(|(u, v)| f.middle(u, v, 1, 1)));
        self.vault = Vault { lot: inner, door: door_tiles, door_at: f.middle(door, part, 4, 2), along_x: side.is_multiple_of(2), posts };
        let sign = Trade::Vault.signs()[rng.below(Trade::Vault.signs().len())];
        let lamps = vec![f.middle(w / 2, part + 6, 1, 1), f.middle(w / 4, part / 2, 1, 1), f.middle(3 * w / 4, part / 2, 1, 1)];
        self.buildings.push(Building { lot: inner, trade: Trade::Vault, sign, front: f.out(), door: f.middle(door, 0, 4, 1), high: WALL_HIGH, dice: rng.below(1 << 20) as u32, lamps });
    }
    /// (Only now: until here it stood open, to see what can be reached behind it.)
    fn close_the_vault(&mut self) {
        for i in self.vault.door.clone() {
            self.tiles[i] = Tile::Door;
        }
        self.vault.door.clone().into_iter().for_each(|i| self.fit_around(i));
    }

    /// Two rows of lots back to back, with an alley between them.
    fn houses(&mut self, lot: Lot, trades: &mut Vec<Trade>, rng: &mut Rng) {
        self.fill(lot, Tile::Alley);
        let along = rng.chance(0.5);
        // (Rows run from left to right, or from top to bottom.)
        let (long, deep) = if along { (lot.wide(), lot.deep()) } else { (lot.deep(), lot.wide()) };
        let half = deep / 2 - ALLEY / 2 - 1;
        for row in 0..2 {
            let many = if long > 80 { 3 } else { 2 + rng.below(2) as i32 };
            let each = (long - ALLEY * (many - 1)) / many;
            for i in 0..many {
                let from = i * (each + ALLEY);
                let to = if i + 1 == many { long } else { from + each };
                let (near, far) = if row == 0 { (0, half) } else { (deep - half, deep) };
                let (l, side) = if along {
                    (Lot { x0: lot.x0 + from, x1: lot.x0 + to, y0: lot.y0 + near, y1: lot.y0 + far }, if row == 0 { 0 } else { 2 })
                } else {
                    (Lot { y0: lot.y0 + from, y1: lot.y0 + to, x0: lot.x0 + near, x1: lot.x0 + far }, if row == 0 { 3 } else { 1 })
                };
                if trades.is_empty() {
                    // Every trade once before any comes again, and more of what this quarter is known for.
                    *trades = Trade::OPEN.iter().copied().chain(self.quarter.more().iter().flat_map(|(trade, many)| std::iter::repeat_n(*trade, *many))).collect();
                    shuffle(trades, rng);
                }
                let trade = trades.pop().unwrap_or(Trade::Tower);
                self.house(Frame { lot: l, side }, trade, rng);
            }
        }
        // The alley behind.
        let f = if along { Self::whole(lot) } else { Frame { lot, side: 3 } };
        let mid = f.deep() / 2;
        for u in (4..f.wide() - 6).step_by(14) {
            if rng.chance(0.6) {
                self.stand(f, Kind::Dumpster, u + rng.below(5) as i32, mid - 1, 0, rng);
            }
        }
    }

    fn house(&mut self, f: Frame, trade: Trade, rng: &mut Rng) {
        let (w, d) = (f.wide(), f.deep());
        let dice = rng.below(1 << 20) as u32;
        let sign = trade.signs()[rng.below(trade.signs().len())];
        if trade == Trade::Tower {
            self.fill(f.lot, Tile::Wall);
            self.buildings.push(Building { lot: f.lot, trade, sign, front: f.out(), door: f.middle(w / 2, 0, 1, 1), high: self.quarter.towers().0 + rng.range(0.0, self.quarter.towers().1), dice, lamps: Vec::new() });
            return;
        }
        self.fill(f.lot, Tile::Floor);
        for u in 0..w {
            self.lay(f, u, 0, Tile::Wall);
            self.lay(f, u, d - 1, Tile::Wall);
        }
        for v in 0..d {
            self.lay(f, 0, v, Tile::Wall);
            self.lay(f, w - 1, v, Tile::Wall);
        }
        // The front: a door as wide as two people, and glass.
        let door = w / 2 - 2 + rng.below(9) as i32 - 4;
        let closed = matches!(trade, Trade::Storage | Trade::Bank | Trade::Flat);
        for u in 3..w - 3 {
            let post = (u - 3) % 8 == 7 || (door - 1..door + 5).contains(&u);
            if !post && (!closed || (u / 4) % 2 == 0) {
                self.lay(f, u, 0, Tile::Glass);
            }
        }
        for u in door..door + 4 {
            self.lay(f, u, 0, Tile::Floor);
        }
        // Windows at the sides too, a few.
        for v in 6..d / 2 {
            if v % 8 < 4 {
                self.lay(f, 0, v, Tile::Glass);
                self.lay(f, w - 1, v, Tile::Glass);
            }
        }
        // The back room, its door, and the one to the alley.
        let part = d - 11;
        for u in 1..w - 1 {
            self.lay(f, u, part, Tile::Wall);
        }
        let inner = 4 + rng.below((w - 11) as usize) as i32;
        let back = 4 + rng.below((w - 11) as usize) as i32;
        for i in 0..3 {
            self.lay(f, inner + i, part, Tile::Floor);
            self.lay(f, back + i, d - 1, Tile::Floor);
        }
        self.furnish(f, trade, part, rng);
        // Behind: crates and a safe along the walls, away from both doors.
        let mut put = |kind: Kind, u: i32, v: i32, near: i32| {
            if (u - near - 1).abs() > 4 || (v - part).abs() > 5 {
                self.stand(f, kind, u, v, 0, rng);
            }
        };
        put(if matches!(trade, Trade::Bank | Trade::Guns | Trade::Bar | Trade::Office | Trade::Diner) { Kind::Safe } else { Kind::Crate }, 1, part + 1, inner);
        put(Kind::Crate, w - 4, part + 1, inner);
        if (back - (w - 5)).abs() > 7 {
            self.stand(f, Kind::Workbench, w - 6, d - 3, 0, rng);
        }
        if back > 8 {
            self.stand(f, if trade == Trade::Bank { Kind::Safe } else { Kind::Shelf }, 1, d - 3, 0, rng);
        }
        let mut lamps = vec![f.middle(w / 2, part + 5, 1, 1)];
        let many = (w / 14).max(1);
        lamps.extend((0..many).map(|i| f.middle((2 * i + 1) * w / (2 * many), part / 2, 1, 1)));
        self.buildings.push(Building { lot: f.lot, trade, sign, front: f.out(), door: f.middle(door, 0, 4, 1), high: WALL_HIGH, dice, lamps });
    }
    fn lay(&mut self, f: Frame, u: i32, v: i32, tile: Tile) {
        let (x, y) = f.tile(u, v);
        self.set(x, y, tile);
    }

    /// The room behind the shop window, up to the wall at `part`. Lanes of three tiles stay open.
    fn furnish(&mut self, f: Frame, trade: Trade, part: i32, rng: &mut Rng) {
        let w = f.wide();
        // What stands in the middle, how far apart; what stands along the walls; and whether there is a
        // counter before the back wall.
        let (middle, sides, counter): (&[Kind], &[Kind], bool) = match trade {
            Trade::Coffee => (&[Kind::Table], &[Kind::Sofa, Kind::Plant], true),
            Trade::Diner => (&[Kind::Booth], &[Kind::Plant], true),
            Trade::Grocery => (&[Kind::Shelf], &[Kind::Fridge], true),
            Trade::Pharmacy => (&[Kind::Shelf], &[Kind::Shelf], true),
            Trade::Guns => (&[Kind::Display], &[Kind::GunCase], true),
            Trade::Clothes => (&[Kind::Rack, Kind::Rack, Kind::Table], &[Kind::Shelf, Kind::Plant], true),
            Trade::Electronics => (&[Kind::Display], &[Kind::Shelf], true),
            Trade::Bank => (&[Kind::Desk, Kind::Sofa], &[Kind::Plant, Kind::CashMachine], true),
            Trade::Garage => (&[Kind::Car], &[Kind::Workbench, Kind::Crate], false),
            Trade::Bar => (&[Kind::PoolTable, Kind::Table], &[Kind::Booth], true),
            Trade::Laundry => (&[Kind::Washer, Kind::Bench], &[Kind::Washer], false),
            Trade::Books => (&[Kind::Books], &[Kind::Books], true),
            Trade::Arcade => (&[Kind::Cabinet], &[Kind::Cabinet], true),
            Trade::Office => (&[Kind::Desk], &[Kind::Plant, Kind::Shelf], false),
            Trade::Flat => (&[Kind::Bed, Kind::Sofa, Kind::Table], &[Kind::Fridge, Kind::Shelf], false),
            Trade::Storage | Trade::Tower | Trade::Vault => (&[Kind::Crate], &[Kind::Shelf], false),
        };
        let mut last = part;
        if counter {
            last = part - 6;
            for u in (5..w - 8).step_by(4) {
                self.stand(f, Kind::Counter, u, last, 2, rng);
            }
            let (x, y) = f.tile(6 + rng.below((w - 14) as usize) as i32, last);
            let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * TILE;
            self.props.push(Prop { kind: Kind::Register, at, yaw: f.yaw(), dice: 0 });
            self.spots.push(Spot { find: Find::Register, at });
        }
        let deepest = sides.iter().map(|k| k.size().1).max().unwrap_or(0);
        for (right, turn) in [(false, 3), (true, 1)] {
            let mut v = 6;
            let mut i = rng.below(sides.len());
            while v < last - 4 {
                let kind = sides[i % sides.len()];
                let (long, deep) = kind.size();
                if v + long < last - 3 {
                    self.stand(f, kind, if right { w - 1 - deep } else { 1 }, v, turn, rng);
                }
                (v, i) = (v + long + if kind == Kind::Plant { 5 } else { 0 }, i + 1);
            }
        }
        // (A car is let in lengthwise.)
        let turn = if middle[0] == Kind::Car { 0 } else { rng.below(2) * (middle.len() == 1) as usize };
        let size = |k: Kind| if turn == 0 { k.size() } else { (k.size().1, k.size().0) };
        let (cw, cd) = middle.iter().map(|k| size(*k)).fold((0, 0), |a, b| (a.0.max(b.0), a.1.max(b.1)));
        let (from, to) = (1 + deepest + 3, w - 1 - deepest - 3);
        // (Chairs and people need a little more than a lane.)
        let gap = 4;
        let mut v = 7;
        while v + cd <= last - 3 {
            let mut u = from;
            while u + cw <= to {
                if rng.chance(0.88) {
                    let kind = middle[rng.below(middle.len())];
                    let turn = turn + if kind == Kind::Desk || rng.chance(0.5) { 0 } else { 2 };
                    self.stand(f, kind, u, v, turn, rng);
                }
                u += cw + gap;
            }
            v += cd + gap;
        }
    }

    /// Trees, lamps, bins and benches at the kerb around a block.
    fn pavement(&mut self, lot: Lot, rng: &mut Rng) {
        let around = Lot { x0: lot.x0 - WALK, y0: lot.y0 - WALK, x1: lot.x1 + WALK, y1: lot.y1 + WALK };
        for side in 0..4 {
            let f = Frame { lot: around, side };
            let bus = rng.below(4) == 0;
            for (i, u) in (10..f.wide() - 12).step_by(11).enumerate() {
                let kind = match (i % 3, rng.below(6)) {
                    (0, _) => Kind::StreetLamp,
                    (1, 0) => Kind::Bench,
                    (1, 1) => Kind::Bin,
                    (_, 2) => Kind::Hydrant,
                    (_, 3) => Kind::Bin,
                    _ => Kind::Tree,
                };
                if kind == Kind::Tree && !rng.chance(self.quarter.trees()) {
                    continue;
                }
                let kind = if bus && i == 4 { Kind::BusStop } else { kind };
                // (Money at every other corner, for those who can talk to machines.)
                let kind = if i == 2 && rng.chance(0.4) { Kind::CashMachine } else { kind };
                self.stand(f, kind, u, 1, 0, rng);
            }
        }
    }

    fn parked(&mut self, lx: &[i32], ly: &[i32], rng: &mut Rng) {
        let turf = |s: &Self, u: f32, v: f32| s.exits.iter().any(|e| e.at.distance(Vec2::new(u, v) * TILE) < EXIT_METRES + 5.0);
        for upright in [true, false] {
            let (lanes, crosses) = if upright { (lx, ly) } else { (ly, lx) };
            for lane in lanes {
                for two in crosses.windows(2) {
                    for at in (two[0] + ROAD / 2 + 6..two[1] - ROAD / 2 - 14).step_by(12) {
                        for kerb in [-ROAD / 2, ROAD / 2 - 4] {
                            let (x, y) = if upright { (lane + kerb, at) } else { (at, lane + kerb) };
                            if rng.chance(self.quarter.cars()) && !turf(self, x as f32, y as f32) {
                                self.stand(Self::whole(Lot { x0: 0, y0: 0, x1: self.side, y1: self.side }), Kind::Car, x, y, if upright { 2 * rng.below(2) } else { 1 + 2 * rng.below(2) }, rng);
                            }
                        }
                    }
                }
            }
        }
    }

    /// To the south of the city, so that one goes up the screen: a road between two walls, with three
    /// lines of barricades across it.
    fn road_in(&mut self, lane: i32, rng: &mut Rng) {
        let (town, side) = (self.town, self.land);
        self.fill(Lot { x0: 0, y0: town, x1: side, y1: side }, Tile::Wall);
        self.fill(Lot { x0: town, y0: 0, x1: side, y1: town }, Tile::Wall);
        let lot = Lot { x0: lane - VERGE, y0: town, x1: lane + VERGE, y1: side - RIM };
        self.fill(lot, Tile::Grass);
        self.fill(Lot { x0: lane - ROAD / 2, y0: town - RIM, x1: lane + ROAD / 2, y1: side - RIM }, Tile::Road);
        let whole = Self::whole(Lot { x0: 0, y0: 0, x1: side, y1: side });
        let first = side - RIM - 14;
        self.stand(whole, Kind::Van, lane + 1, first - 5, 0, rng);
        let mut lines = Vec::new();
        for (n, line) in LINES.into_iter().enumerate() {
            let y = first - line;
            // One gap, never twice in the same place: whoever wants through has to cross the road.
            let gap = [-10, 9, -3][n] + rng.below(3) as i32;
            let mut x = -VERGE + 1;
            while x < VERGE - 4 {
                if (x + 2 - gap).abs() > 5 {
                    self.stand(whole, if rng.chance(0.25) { Kind::Desk } else { Kind::Crate }, lane + x, y, 0, rng);
                }
                x += 5;
            }
            for (x, y) in [(-VERGE + 3, y - 6), (VERGE - 4, y - 6)] {
                self.stand(whole, Kind::StreetLamp, lane + x, y, 0, rng);
            }
            // Something to get behind on the way there.
            let wreck = if gap > 0 { -8 } else { 4 };
            self.stand(whole, Kind::Car, lane + wreck, y + 15, 0, rng);
            self.stand(whole, Kind::Crate, lane - wreck * 2, y + 18, 0, rng);
            lines.push(Vec2::new(lane as f32, (y - 8) as f32) * TILE);
        }
        self.approach = Some(Approach { lot, gate: Vec2::new(lane as f32, town as f32) * TILE, start: Vec2::new(lane as f32 - 2.0, first as f32) * TILE, lines });
    }
    /// Whether that is part of the map at all, and not the dark beside the road.
    pub fn is_drawn(&self, x: i32, y: i32) -> bool {
        x < self.town && y < self.town || self.approach.as_ref().is_some_and(|a| x >= a.lot.x0 - RIM && x < a.lot.x1 + RIM && y >= self.town)
    }
    pub fn on_road(&self, at: Vec2) -> bool {
        self.approach.as_ref().is_some_and(|a| at.y > a.gate.y - 1.0)
    }
    pub fn town_metres(&self) -> f32 {
        self.town as f32 * TILE
    }

    /// One begins at the edge, and the ways out are far from there and from each other.
    fn ways_out(&mut self, rng: &mut Rng) {
        let n = BLOCKS + 1;
        let mut rim: Vec<Vec2> = (0..n * n).filter(|i| i / n == 0 || i / n == n - 1 || i % n == 0 || i % n == n - 1).map(|i| self.crossings[i]).collect();
        shuffle(&mut rim, rng);
        self.starts = vec![self.approach.as_ref().map_or(rim[0], |a| a.start)];
        let far = |to: &[Vec2], p: Vec2| to.iter().map(|t| t.distance(p)).fold(f32::INFINITY, f32::min);
        // The others begin as far from all before them as can be.
        while self.starts.len() < 4 {
            let next = rim.iter().copied().max_by(|a, b| far(&self.starts, *a).total_cmp(&far(&self.starts, *b))).unwrap_or(rim[0]);
            self.starts.push(next);
        }
        let mut taken = self.starts.clone();
        taken.extend(self.approach.as_ref().map(|a| a.gate));
        let mut open = self.crossings.clone();
        shuffle(&mut open, rng);
        for (name, way) in EXITS {
            // (Not all the way in the last corner: any that is far enough.)
            const FAR_METRES: f32 = 70.0;
            let at = open.iter().copied().find(|p| far(&taken, *p) > FAR_METRES).or_else(|| open.iter().copied().max_by(|a, b| far(&taken, *a).total_cmp(&far(&taken, *b)))).unwrap_or_default();
            taken.push(at);
            self.exits.push(Exit { at, name, way });
            if way == Way::Sewer {
                continue;
            }
            let (x, y) = ((at.x / TILE) as i32, (at.y / TILE) as i32);
            self.stand(Self::whole(Lot { x0: 0, y0: 0, x1: self.side, y1: self.side }), Kind::Van, x - 8, y - 5, 0, rng);
        }
    }

    /// Bags that others had to leave behind, in rooms and alleys.
    fn lost_bags(&mut self, rng: &mut Rng) {
        const MANY: usize = 22;
        let mut left = MANY;
        for _ in 0..4000 {
            let i = rng.below((self.land * self.land) as usize) as i32;
            let i = (i / self.land * self.side + i % self.land) as usize;
            let at = self.middle_of(i);
            let hidden = matches!(self.tiles[i], Tile::Floor | Tile::Alley) && !self.vault.lot.holds(at);
            if left > 0 && hidden && self.free[i] && self.spots.iter().all(|s| s.find != Find::Bag || s.at.distance(at) > 25.0) && self.starts.iter().all(|s| s.distance(at) > 40.0) {
                self.spots.push(Spot { find: Find::Bag, at });
                left -= 1;
            }
        }
    }

    /// Every tile one can walk to from there.
    pub(crate) fn flood(&self, from: &[Vec2]) -> Vec<bool> {
        let mut seen = vec![false; self.tiles.len()];
        let mut todo: Vec<usize> = from.iter().map(|at| self.index(*at)).collect();
        todo.iter().for_each(|i| seen[*i] = true);
        while let Some(i) = todo.pop() {
            for next in [i + 1, i - 1, i + self.side as usize, i - self.side as usize] {
                if !seen[next] && self.fits(next as i32 % self.side, next as i32 / self.side) {
                    seen[next] = true;
                    todo.push(next);
                }
            }
        }
        seen
    }
    fn keep_what_can_be_reached(&mut self) {
        let seen = self.flood(&[self.starts[0], self.house.entry]);
        let near = |at: Vec2| (-4..=4).any(|y| (-4..=4).any(|x| { let p = at + Vec2::new(x as f32, y as f32) * TILE; seen[self.index(p)] && self.reaches(self.middle_of(self.index(p)), at, REACH_METRES) }));
        self.spots = self.spots.iter().copied().filter(|s| near(s.at)).collect();
        // Nobody walks into a room without a way in either.
        self.free.iter_mut().zip(seen).for_each(|(free, seen)| *free &= seen);
    }

    /// Somewhere to stand near there.
    pub fn stand_near(&self, at: Vec2, metres: f32, rng: &mut Rng) -> Option<Vec2> {
        (0..40).map(|i| at + Vec2::from_angle(rng.range(0.0, std::f32::consts::TAU)) * metres * rng.range(0.0, 1.0).max(i as f32 / 40.0)).find(|p| self.fits_at(*p))
    }
}

/// How far one can reach.
pub const REACH_METRES: f32 = 1.7;

pub fn shuffle<T>(all: &mut [T], rng: &mut Rng) {
    for i in (1..all.len()).rev() {
        all.swap(i, rng.below(i + 1));
    }
}

// ---- Finding the way ----------------------------------------------------------------------------

/// Keeps its paper between searches, for the city is large.
#[derive(Default, Clone)]
pub struct Finder {
    stamp: u32,
    seen: Vec<u32>,
    cost: Vec<f32>,
    from: Vec<u32>,
}

/// It gives up after so many tiles, and goes to the nearest it found.
const LOOKED_AT: usize = 9_000;

impl Finder {
    /// Where to walk, one corner after the other. Empty: there already, or no way at all.
    pub fn way(&mut self, place: &Place, from: Vec2, to: Vec2) -> Vec<Vec2> {
        let many = (place.side * place.side) as usize;
        if self.seen.len() != many {
            *self = Self { stamp: 0, seen: vec![0; many], cost: vec![0.0; many], from: vec![0; many] };
        }
        self.stamp += 1;
        let side = place.side as usize;
        let (start, goal) = (place.index(from), place.index(to));
        let far = |i: usize| {
            let (dx, dy) = ((i % side).abs_diff(goal % side) as f32, (i / side).abs_diff(goal / side) as f32);
            dx.max(dy) + 0.41 * dx.min(dy)
        };
        let mut open = BinaryHeap::new();
        (self.seen[start], self.cost[start], self.from[start]) = (self.stamp, 0.0, start as u32);
        open.push((Reverse((far(start) * 16.0) as u32), start));
        let (mut best, mut looked) = (start, 0);
        while let Some((_, i)) = open.pop() {
            // (One tile beside it is close enough: what one wants may be in the way itself. But not on the
            // other side of a wall.)
            let there = i == goal || far(i) < 1.6 && place.reaches(place.middle_of(i), to, REACH_METRES);
            if there || far(i) < far(best) {
                best = i;
            }
            looked += 1;
            if there || looked > LOOKED_AT {
                break;
            }
            let can = |x: isize, y: isize| {
                let n = i as isize + x + y * side as isize;
                (n >= 0 && (n as usize) < many && place.free[n as usize]).then_some(n as usize)
            };
            for (x, y) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let Some(next) = can(x, y) else { continue };
                let slant = x != 0 && y != 0;
                if slant && (can(x, 0).is_none() || can(0, y).is_none()) {
                    continue;
                }
                let cost = self.cost[i] + if slant { 1.41 } else { 1.0 };
                if self.seen[next] != self.stamp || cost + 0.01 < self.cost[next] {
                    (self.seen[next], self.cost[next], self.from[next]) = (self.stamp, cost, i as u32);
                    // (A little in a hurry: not always the shortest way, but found much sooner.)
                    open.push((Reverse(((cost + far(next) * 1.4) * 16.0) as u32), next));
                }
            }
        }
        let mut way = Vec::new();
        let mut i = best;
        while i != start {
            way.push(place.middle_of(i));
            i = self.from[i] as usize;
        }
        way.reverse();
        // Only its corners.
        let mut out: Vec<Vec2> = Vec::new();
        for (k, p) in way.iter().enumerate() {
            let straight = k > 0 && k + 1 < way.len() && (*p - way[k - 1]).distance(way[k + 1] - *p) < 0.01;
            if !straight {
                out.push(*p);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A house hides who is right behind it, and nobody who is before it, beside it, far behind it or in it.
    #[test]
    fn a_house_hides_who_is_behind_it() {
        let place = Place::new(3);
        for b in &place.buildings {
            let (middle, half) = (b.lot.middle(), b.lot.size() * 0.5);
            let hides = |who: Vec2| b.hides(who, Vec3::new(who.x, 26.0, who.y + 13.5));
            assert_eq!(hides(middle - Vec2::Y * (half.y + 0.3)), 1.0);
            for free in [Vec2::Y * (half.y + 1.5), Vec2::X * (half.x + 1.5), -Vec2::Y * (half.y + b.high), Vec2::ZERO] {
                assert_eq!(hides(middle + free), 0.0, "{free}");
            }
        }
    }

    #[test]
    fn every_city_is_whole() {
        for seed in 0..12 {
            let p = Place::new(seed);
            let kinds: std::collections::HashSet<_> = p.buildings.iter().map(|b| format!("{:?}", b.trade)).collect();
            assert!(kinds.len() >= 16, "seed {seed}: only {kinds:?}");
            let count = |f: Find| p.spots.iter().filter(|s| s.find == f).count();
            assert!(p.spots.len() > 200 && count(Find::Bag) >= 15 && count(Find::Safe) >= 8 && count(Find::Register) > 25 && count(Find::GunCase) >= 3 && count(Find::CashMachine) >= 6, "seed {seed}: {} spots, {} bags, {} safes, {} registers", p.spots.len(), count(Find::Bag), count(Find::Safe), count(Find::Register));
            // One can get to every way out, and into nearly every house.
            assert!(p.exits.len() == 5 && p.starts.iter().all(|s| p.fits_at(*s)) && p.exits.iter().all(|e| p.fits_at(e.at)));
            assert!(p.vault_is_shut() && count(Find::Strongbox) == 3 && !p.fits_at(p.vault.door_at) && p.vault.posts.len() == 10, "seed {seed}: {} strongboxes", count(Find::Strongbox));
            for b in p.buildings.iter().filter(|b| b.trade != Trade::Tower) {
                assert!(p.fits_at(b.door), "seed {seed}: the door of {} is blocked", b.sign);
            }
        }
    }

    #[test]
    fn the_same_seed_is_the_same_city() {
        let (a, b, c) = (Place::new(5), Place::new(5), Place::new(6));
        assert!(a.tiles == b.tiles && a.props.len() == b.props.len() && a.tiles != c.tiles);
    }

    #[test]
    fn ways_are_found_and_walls_are_not_walked_through() {
        let p = Place::new(3);
        let mut finder = Finder::default();
        let mut rng = Rng::new(2);
        let mut arrived = 0;
        for _ in 0..60 {
            let spot = p.spots[rng.below(p.spots.len())].at;
            let Some(from) = p.stand_near(spot, 30.0, &mut rng) else { continue };
            let way = finder.way(&p, from, spot);
            let mut at = from;
            for corner in &way {
                assert!(p.ray(at, *corner, Tile::stops_feet).is_none(), "through a wall from {at} to {corner}");
                at = *corner;
            }
            arrived += (at.distance(spot) < REACH_METRES + 0.5) as u32;
        }
        assert!(arrived > 50, "only {arrived} arrived");
    }

    /// Everything to look through can be reached by somebody who stands in the same room, and nothing from
    /// the other side of a wall.
    #[test]
    fn hands_do_not_go_through_walls() {
        let mut through = 0;
        for seed in 0..12 {
            let p = Place::new(seed);
            assert_eq!(p.spots.iter().filter(|s| s.find == Find::Strongbox).count(), 3, "seed {seed}");
            for s in &p.spots {
                let around = (-4..=4).flat_map(|y| (-4..=4).map(move |x| Vec2::new(x as f32, y as f32) * TILE)).map(|d| p.middle_of(p.index(s.at + d))).filter(|at| p.fits_at(*at));
                let (by_hand, all): (Vec<Vec2>, Vec<Vec2>) = around.filter(|at| at.distance(s.at) < REACH_METRES + 0.5).partition(|at| p.reaches(*at, s.at, REACH_METRES + 0.5));
                assert!(!by_hand.is_empty() || s.find == Find::Strongbox, "seed {seed}: nobody gets at {:?} at {}", s.find, s.at);
                assert!(by_hand.iter().all(|at| p.sees(*at, s.at)));
                through += all.len();
            }
        }
        // (So often one could have.)
        assert!(through > 100, "{through}");
    }

    /// Shut, nobody comes near what is in it; open, everybody does.
    #[test]
    fn the_vault_opens_as_a_whole() {
        for seed in 0..6 {
            let mut p = Place::new(seed);
            let mut finder = Finder::default();
            let boxes: Vec<Vec2> = p.spots.iter().filter(|s| s.find == Find::Strongbox).map(|s| s.at).collect();
            let from = p.buildings.iter().find(|b| b.trade == Trade::Vault).unwrap().door;
            let gets = |p: &Place, finder: &mut Finder, to: Vec2| finder.way(p, from, to).last().is_some_and(|at| at.distance(to) < REACH_METRES && p.sees(*at, p.vault.lot.middle().lerp(to, 0.99)) || at.distance(to) < 1.2);
            assert!(boxes.iter().all(|b| !gets(&p, &mut finder, *b)), "seed {seed}: in through the wall");
            let door = p.vault.door[3];
            assert!(p.shatter(door) && !p.vault_is_shut() && !p.shatter(door));
            assert!(boxes.iter().all(|b| gets(&p, &mut finder, *b)), "seed {seed}: still shut");
        }
    }

    /// From the van one can walk to the gate, past every line, and into the city.
    #[test]
    fn the_road_leads_into_the_city() {
        for seed in 0..8 {
            let p = Place::of(seed, true);
            let a = p.approach.clone().unwrap();
            assert!(p.starts[0] == a.start && p.fits_at(a.start) && p.on_road(a.start) && a.lines.len() == 3, "seed {seed}");
            let inside = a.gate - Vec2::Y * 3.0;
            let way = Finder::default().way(&p, a.start, inside);
            assert!(!p.on_road(inside) && way.last().is_some_and(|at| at.distance(inside) < 2.0), "seed {seed}");
            // (What cannot be walked to from the start does not count as free.)
            assert!(p.exits.iter().all(|e| !p.on_road(e.at) && p.fits_at(e.at)) && p.spots.len() > 100);
            // (The same city as without it, but for where one begins: nothing of it is cut off.)
            assert!(p.town == Place::new(seed).land);
        }
    }

    #[test]
    fn nobody_is_pushed_into_a_wall_and_glass_breaks() {
        let mut p = Place::new(4);
        let pane = p.panes[p.panes.len() / 2];
        let at = p.middle_of(pane);
        assert!(p.slide(at).distance(at) > 0.2);
        assert!(p.shatter(pane) && !p.shatter(pane) && !p.at(at).stops_feet());
        let mut rng = Rng::new(3);
        let mut who = p.starts[0];
        for _ in 0..20_000 {
            who = p.slide(who + Vec2::from_angle(rng.range(0.0, std::f32::consts::TAU)) * 0.2);
            assert!(!p.at(who).stops_feet(), "in a wall at {who}");
        }
    }
}
