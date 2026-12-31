//! Houses, flats, offices and hotels: walls with doors and windows in them, rooms one can always
//! get to, stairs that go all the way up, and what stands in the rooms.

use super::chunk::{Chunk, Gate, Hold, Holds, Home, Lamp, Layer, Station};
use crate::data::stuff::Rare;
use glam::{Vec2, Vec3};
use oz_core::{model::{BlockModel, Paint}, rng::Rng};
use serde::{Deserialize, Serialize};
use std::f32::consts::{FRAC_PI_2, PI};

/// What a house was for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[rustfmt::skip]
pub enum Sort { House, Cabin, Flats, Shop, Diner, Garage, Warehouse, Barn, Offices, Hotel, Clinic, Home }

impl Sort {
    fn storey(self) -> f32 {
        match self { Sort::Warehouse | Sort::Barn => 5.2, Sort::Garage => 3.8, _ => 3.2 }
    }
    /// Its wooden and has a pitched roof.
    fn pitched(self) -> bool {
        matches!(self, Sort::House | Sort::Cabin | Sort::Barn | Sort::Home)
    }
    pub fn tower(self) -> bool {
        matches!(self, Sort::Offices | Sort::Hotel)
    }
}

/// Where a house goes, and what it is.
pub struct Plan {
    /// Its corners on the ground, in the chunk's own metres.
    pub min: Vec2,
    pub max: Vec2,
    pub base: f32,
    pub floors: u8,
    pub sort: Sort,
    /// Which way its front looks, in quarter turns: 0 is toward -z.
    pub front: u8,
    pub name: String,
}

const WALL: f32 = 0.24;
const INNER: f32 = 0.14;
/// How wide the part of a floor with the stairs in it is, and one flight of them.
const HALL: f32 = 3.1;
const FLIGHT: f32 = 1.5;
/// How far along one flight goes.
pub const RUN: f32 = 5.4;
/// How far up a flight its hole begins: before a head would reach the ceiling.
const HEADROOM: f32 = 0.8;
const DOOR_HALF: f32 = 0.6;
const DOOR_TALL: f32 = 2.25;
const SILL: f32 = 0.95;
const PARAPET: f32 = 0.95;
/// How far a pitched roof reaches over its walls, and how high its steps are at most.
const EAVES: f32 = 0.45;
const ROOF_STEP: f32 = 0.38;
/// Where the first flight begins, from the front.
const FIRST_FLIGHT: f32 = 2.0;

/// A house's own directions: `u` along its front, `v` into it.
struct Frame {
    min: Vec2,
    max: Vec2,
    front: u8,
}

impl Frame {
    fn size(&self) -> Vec2 {
        let s = self.max - self.min;
        if self.front.is_multiple_of(2) { s } else { Vec2::new(s.y, s.x) }
    }
    fn at(&self, p: Vec2) -> Vec2 {
        match self.front {
            0 => self.min + p,
            1 => Vec2::new(self.max.x - p.y, self.min.y + p.x),
            2 => self.max - p,
            _ => Vec2::new(self.min.x + p.y, self.max.y - p.x),
        }
    }
    fn rect(&self, a: Vec2, b: Vec2) -> (Vec2, Vec2) {
        let (p, q) = (self.at(a), self.at(b));
        (p.min(q), p.max(q))
    }
    fn dir(&self, d: Vec2) -> Vec2 {
        self.at(d) - self.at(Vec2::ZERO)
    }
}

/// What a room is.
#[derive(Clone, Copy, PartialEq, Eq)]
#[rustfmt::skip]
enum Room { Kitchen, Bedroom, Living, Bath, Office, Shop, Diner, Store, Workshop, Ward, Lobby, Hay }

/// What stands in rooms.
#[derive(Clone, Copy, PartialEq, Eq)]
#[rustfmt::skip]
enum Thing { Fridge, Stove, Counter, Table, Bed, Wardrobe, Drawers, Sofa, Television, Shelf, Tub, Cabinet, Desk, Locker, Till, Crate, Bench, Toolbox, Safe, Piano, Plant, Hay, Rack, Bin, Guitar, Radio }

struct Facts {
    /// Wide, high and deep.
    size: Vec3,
    holds: Option<Holds>,
    station: Option<Station>,
}

impl Thing {
    fn facts(self) -> Facts {
        let f = |w: f32, h: f32, d: f32| Facts { size: Vec3::new(w, h, d), holds: None, station: None };
        let holds = |k: Holds, f: Facts| Facts { holds: Some(k), ..f };
        let does = |s: Station, f: Facts| Facts { station: Some(s), ..f };
        match self {
            Thing::Fridge => holds(Holds::Fridge, f(0.75, 1.8, 0.7)),
            Thing::Stove => does(Station::Stove, f(0.8, 0.95, 0.65)),
            Thing::Counter => holds(Holds::Cupboard, f(1.6, 0.95, 0.6)),
            Thing::Table => f(1.5, 0.78, 0.9),
            Thing::Bed => does(Station::Bed, f(1.4, 0.55, 2.0)),
            Thing::Wardrobe => holds(Holds::Wardrobe, f(1.2, 2.0, 0.6)),
            Thing::Drawers => holds(Holds::Drawers, f(1.0, 0.9, 0.5)),
            Thing::Sofa => f(1.9, 0.8, 0.85),
            Thing::Television => f(1.1, 1.0, 0.45),
            Thing::Shelf => holds(Holds::Shelf, f(1.5, 1.9, 0.4)),
            Thing::Tub => f(0.8, 0.6, 1.7),
            Thing::Cabinet => holds(Holds::Cabinet, f(0.7, 1.7, 0.35)),
            Thing::Desk => holds(Holds::Drawers, f(1.5, 0.76, 0.75)),
            Thing::Locker => holds(Holds::Locker, f(0.9, 1.9, 0.5)),
            Thing::Till => holds(Holds::Register, f(1.8, 1.0, 0.6)),
            Thing::Crate => holds(Holds::Crate, f(1.0, 0.9, 0.9)),
            Thing::Bench => does(Station::Bench, f(1.9, 0.92, 0.75)),
            Thing::Toolbox => holds(Holds::Toolbox, f(0.9, 1.0, 0.5)),
            Thing::Safe => holds(Holds::Safe, f(0.75, 0.9, 0.7)),
            Thing::Piano => does(Station::Piano, f(1.5, 1.25, 0.65)),
            Thing::Plant => f(0.5, 1.2, 0.5),
            Thing::Hay => f(1.6, 1.0, 1.0),
            Thing::Rack => holds(Holds::Rack, f(1.4, 1.7, 0.35)),
            Thing::Bin => holds(Holds::Bin, f(0.6, 0.9, 0.6)),
            Thing::Guitar => does(Station::Guitar, f(0.5, 1.1, 0.4)),
            Thing::Radio => does(Station::Radio, f(0.7, 1.1, 0.4)),
        }
    }

    /// What it looks like: its back to -z, standing on 0.
    fn model(self, rng: &mut Rng) -> BlockModel {
        let s = self.facts().size;
        let m = BlockModel::new();
        let cloth = *rng.pick(&[Paint::Petrol, Paint::Ochre, Paint::Rose, Paint::Navy, Paint::Carpet]).unwrap_or(&Paint::Petrol);
        let wood = *rng.pick(&[Paint::Oak, Paint::Walnut, Paint::Wood]).unwrap_or(&Paint::Oak);
        let (w, h, d) = (s.x, s.y, s.z);
        let boxes = |mut m: BlockModel, paint: Paint, many: usize, y: f32, rng: &mut Rng| {
            for _ in 0..many {
                let b = rng.range(0.1, 0.24);
                m = m.cube(*rng.pick(&[paint, Paint::Rust, Paint::Cream, Paint::Teal, Paint::Coral]).unwrap_or(&paint), [rng.range(-0.4, 0.4) * w, y + b / 2.0, rng.range(-0.1, 0.1) * d], [b, b, b * 0.8]);
            }
            m
        };
        match self {
            Thing::Fridge => m.cube(Paint::Porcelain, [0.0, h / 2.0, 0.0], [w, h, d]).cube(Paint::Metal, [w * 0.35, 1.25, d / 2.0 + 0.02], [0.04, 0.4, 0.05]).cube(Paint::Iron, [0.0, 0.8, d / 2.0], [w, 0.03, 0.02]).cube(Paint::Rust, [-0.1, 0.4, d / 2.0], [0.4, 0.3, 0.01]),
            Thing::Stove => m.cube(Paint::Porcelain, [0.0, h / 2.0, 0.0], [w, h, d]).cube(Paint::Burnt, [0.0, h, 0.0], [w * 0.9, 0.03, d * 0.85]).cube(Paint::Burnt, [0.0, 0.45, d / 2.0], [w * 0.7, 0.4, 0.03]).cylinder(Paint::Iron, [-0.2, h + 0.03, 0.05], [0.22, 0.03, 0.22]).cylinder(Paint::Copper, [0.2, h + 0.12, 0.0], [0.24, 0.2, 0.24]),
            Thing::Counter => boxes(m.cube(wood, [0.0, h / 2.0 - 0.03, 0.0], [w, h - 0.06, d * 0.94]).cube(Paint::Slate, [0.0, h - 0.02, 0.0], [w, 0.05, d]).cube(Paint::Dark, [0.0, h / 2.0, d / 2.0 - 0.01], [0.02, h * 0.8, 0.03]), Paint::Metal, 2, h, rng),
            Thing::Table => boxes([[-1.0, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0]].into_iter().fold(m.cube(wood, [0.0, h - 0.03, 0.0], [w, 0.06, d]), |m, [x, z]| m.cube(wood, [x * (w / 2.0 - 0.07), h / 2.0 - 0.03, z * (d / 2.0 - 0.07)], [0.07, h - 0.06, 0.07])), Paint::Bone, 3, h, rng),
            Thing::Bed => m.cube(wood, [0.0, 0.18, 0.0], [w, 0.3, d]).cube(Paint::Linen, [0.0, 0.42, 0.0], [w * 0.96, 0.2, d * 0.96]).cube(cloth, [0.03, 0.5, 0.25], [w, 0.1, d * 0.7]).cube(Paint::Cream, [0.0, 0.56, -d * 0.38], [w * 0.7, 0.12, 0.3]).cube(wood, [0.0, 0.5, -d / 2.0], [w, 1.0, 0.07]),
            Thing::Wardrobe => m.cube(wood, [0.0, h / 2.0, 0.0], [w, h, d]).cube(Paint::Dark, [0.0, h / 2.0, d / 2.0], [0.02, h * 0.9, 0.02]).cube(Paint::Gold, [0.08, h / 2.0, d / 2.0 + 0.02], [0.03, 0.12, 0.03]).cube(Paint::Gold, [-0.08, h / 2.0, d / 2.0 + 0.02], [0.03, 0.12, 0.03]),
            Thing::Drawers => boxes((0..3).fold(m.cube(wood, [0.0, h / 2.0, 0.0], [w, h, d]), |m, i| m.cube(Paint::Dark, [0.0, 0.3 + i as f32 * 0.28, d / 2.0], [w * 0.92, 0.015, 0.02]).cube(Paint::Copper, [0.0, 0.17 + i as f32 * 0.28, d / 2.0 + 0.01], [0.14, 0.03, 0.03])), Paint::Gold, 1, h, rng),
            Thing::Sofa => m.cube(cloth, [0.0, 0.25, 0.05], [w, 0.38, d]).cube(cloth, [0.0, 0.58, -d * 0.38], [w, 0.5, 0.22]).cube(cloth, [-w * 0.45, 0.45, 0.05], [0.2, 0.4, d]).cube(cloth, [w * 0.45, 0.45, 0.05], [0.2, 0.4, d]).cube(Paint::Mustard, [0.5, 0.55, 0.0], [0.38, 0.3, 0.14]),
            Thing::Television => m.cube(wood, [0.0, 0.22, 0.0], [w, 0.44, d]).cube(Paint::Walnut, [0.0, 0.72, 0.0], [0.8, 0.56, 0.42]).cube(if rng.chance(0.12) { Paint::Haze } else { Paint::Glass }, [-0.06, 0.72, 0.215], [0.58, 0.44, 0.02]).segment(Paint::Metal, [0.0, 1.0, 0.0], [0.24, 1.4, 0.0], 0.015).segment(Paint::Metal, [0.0, 1.0, 0.0], [-0.24, 1.4, 0.0], 0.015),
            Thing::Shelf | Thing::Rack => {
                let paint = if self == Thing::Rack { Paint::Gunmetal } else { wood };
                let mut m = m.cube(paint, [-w / 2.0, h / 2.0, 0.0], [0.05, h, d]).cube(paint, [w / 2.0, h / 2.0, 0.0], [0.05, h, d]).cube(Paint::Dark, [0.0, h / 2.0, -d / 2.0], [w, h, 0.03]);
                for i in 0..4 {
                    let y = 0.12 + i as f32 * h * 0.3;
                    m = m.cube(paint, [0.0, y, 0.0], [w, 0.04, d]);
                    if i < 3 {
                        m = boxes(m, Paint::Mustard, 2, y + 0.02, rng);
                    }
                }
                m
            }
            Thing::Tub => m.cube(Paint::Porcelain, [0.0, 0.3, 0.0], [w, 0.6, d]).cube(Paint::Slate, [0.0, 0.59, 0.0], [w * 0.78, 0.04, d * 0.86]).cube(Paint::Metal, [0.0, 0.72, -d * 0.44], [0.06, 0.2, 0.06]),
            Thing::Cabinet => m.cube(Paint::Porcelain, [0.0, h / 2.0, 0.0], [w, h, d]).cube(Paint::Red, [0.0, 1.3, d / 2.0 + 0.01], [0.22, 0.06, 0.02]).cube(Paint::Red, [0.0, 1.3, d / 2.0 + 0.01], [0.06, 0.22, 0.02]),
            Thing::Desk => m.cube(wood, [0.0, h - 0.03, 0.0], [w, 0.06, d]).cube(wood, [w * 0.33, h / 2.0, 0.0], [0.4, h - 0.05, d * 0.9]).cube(wood, [-w * 0.47, h / 2.0, 0.0], [0.06, h - 0.05, d * 0.9]).cube(Paint::Polymer, [-0.1, h + 0.2, -0.12], [0.5, 0.36, 0.05]).cube(Paint::Glass, [-0.1, h + 0.2, -0.09], [0.44, 0.3, 0.02]).cube(Paint::Bone, [0.4, h + 0.03, 0.1], [0.22, 0.05, 0.3]),
            Thing::Locker => m.cube(Paint::Teal, [-w / 4.0, h / 2.0, 0.0], [w / 2.0 - 0.01, h, d]).cube(Paint::Teal, [w / 4.0, h / 2.0, 0.0], [w / 2.0 - 0.01, h, d]).cube(Paint::Dark, [-w / 4.0, h * 0.85, d / 2.0], [0.24, 0.14, 0.02]).cube(Paint::Dark, [w / 4.0, h * 0.85, d / 2.0], [0.24, 0.14, 0.02]),
            Thing::Till => m.cube(wood, [0.0, 0.5, 0.0], [w, 1.0, d]).cube(Paint::Slate, [0.0, 1.0, 0.0], [w + 0.06, 0.05, d + 0.06]).cube(Paint::Coral, [0.3, 1.16, 0.0], [0.42, 0.28, 0.36]).cube(Paint::Metal, [0.3, 1.34, -0.1], [0.36, 0.14, 0.05]),
            Thing::Crate => m.cube(Paint::Wood, [0.0, h / 2.0, 0.0], [w, h, d]).cube(Paint::Oak, [0.0, h / 2.0, 0.0], [w + 0.03, 0.1, d + 0.03]).cube(Paint::Oak, [0.0, h - 0.05, 0.0], [w + 0.03, 0.1, d + 0.03]).cube(Paint::Oak, [0.0, 0.05, 0.0], [w + 0.03, 0.1, d + 0.03]),
            Thing::Bench => m.cube(Paint::Oak, [0.0, h - 0.05, 0.0], [w, 0.1, d]).cube(Paint::Iron, [-w * 0.42, h / 2.0, 0.0], [0.1, h - 0.1, d * 0.8]).cube(Paint::Iron, [w * 0.42, h / 2.0, 0.0], [0.1, h - 0.1, d * 0.8]).cube(Paint::Wood, [0.0, 0.25, 0.0], [w * 0.9, 0.05, d * 0.7]).cube(Paint::Red, [0.55, h + 0.09, 0.1], [0.3, 0.18, 0.2]).cube(Paint::Steel, [-0.5, h + 0.1, 0.15], [0.18, 0.2, 0.3]).cube(Paint::Wood, [0.0, h + 0.5, -d / 2.0], [w, 0.8, 0.04]).segment(Paint::Metal, [-0.3, h + 0.3, -0.33], [-0.3, h + 0.7, -0.33], 0.04).segment(Paint::Metal, [0.0, h + 0.35, -0.33], [0.1, h + 0.7, -0.33], 0.04),
            Thing::Toolbox => (0..4).fold(m.cube(Paint::Red, [0.0, h / 2.0, 0.0], [w, h, d]).cube(Paint::Rust, [0.0, h, 0.0], [w, 0.04, d]), |m, i| m.cube(Paint::Metal, [0.0, 0.2 + i as f32 * 0.2, d / 2.0 + 0.01], [w * 0.8, 0.03, 0.03])),
            Thing::Safe => m.cube(Paint::Gunmetal, [0.0, h / 2.0, 0.0], [w, h, d]).cube(Paint::Steel, [0.0, h / 2.0, d / 2.0], [w * 0.86, h * 0.86, 0.04]).cylinder(Paint::Gold, [0.05, h * 0.55, d / 2.0 + 0.05], [0.16, 0.05, 0.16]),
            Thing::Piano => m.cube(Paint::Walnut, [0.0, h / 2.0, -0.1], [w, h, 0.4]).cube(Paint::Walnut, [0.0, 0.68, 0.18], [w, 0.12, 0.3]).cube(Paint::Cream, [0.0, 0.75, 0.2], [w * 0.92, 0.03, 0.2]).cube(Paint::Dark, [0.0, 0.775, 0.15], [w * 0.88, 0.02, 0.1]).cube(Paint::Walnut, [-w * 0.45, 0.33, 0.25], [0.08, 0.66, 0.08]).cube(Paint::Walnut, [w * 0.45, 0.33, 0.25], [0.08, 0.66, 0.08]),
            Thing::Plant => (0..5).fold(m.cylinder(Paint::Rust, [0.0, 0.2, 0.0], [0.36, 0.4, 0.36]), |m, i| { let a = i as f32 * 1.3; m.segment(Paint::Spines, [0.0, 0.4, 0.0], [a.cos() * 0.3, 0.9 + 0.1 * i as f32 % 0.3, a.sin() * 0.3], 0.03) }),
            Thing::Hay => m.cube(Paint::Mustard, [0.0, 0.5, 0.0], [w, 1.0, d]).cube(Paint::Walnut, [-0.35, 0.5, 0.0], [0.04, 1.02, d + 0.02]).cube(Paint::Walnut, [0.35, 0.5, 0.0], [0.04, 1.02, d + 0.02]),
            Thing::Bin => m.cylinder(Paint::Iron, [0.0, 0.42, 0.0], [0.55, 0.84, 0.55]).cylinder(Paint::Metal, [0.05, 0.88, 0.0], [0.6, 0.06, 0.6]),
            Thing::Guitar => m.cube(Paint::Oak, [0.0, 0.34, 0.0], [0.36, 0.4, 0.1]).cube(Paint::Oak, [0.0, 0.6, 0.0], [0.27, 0.24, 0.1]).cylinder(Paint::Dark, [0.0, 0.44, 0.05], [0.12, 0.02, 0.12]).cube(Paint::Walnut, [0.0, 0.94, 0.0], [0.06, 0.6, 0.04]),
            Thing::Radio => m.cube(wood, [0.0, 0.36, 0.0], [0.5, 0.72, 0.36]).cube(Paint::Walnut, [0.0, 0.9, 0.0], [0.6, 0.36, 0.26]).cube(Paint::Glow, [0.12, 0.93, 0.135], [0.2, 0.08, 0.01]).cylinder(Paint::Linen, [-0.14, 0.9, 0.12], [0.2, 0.05, 0.2]),
        }
    }
}

/// A rectangle on a floor.
type Rect = (Vec2, Vec2);

/// Cuts a floor into rooms: the walls between them, each with one way through, and the rooms.
fn rooms(rng: &mut Rng, all: Rect, ways: &mut Vec<Vec2>) -> (Vec<(Vec2, Vec2, f32)>, Vec<Rect>) {
    let (mut walls, mut done, mut left) = (Vec::new(), Vec::new(), vec![all]);
    while let Some((a, b)) = left.pop() {
        let s = b - a;
        let along_u = s.x > s.y;
        let long = s.max_element();
        if long < 6.4 || s.x * s.y < 26.0 || (long < 9.0 && rng.chance(0.2)) {
            done.push((a, b));
            continue;
        }
        let mut cut = None;
        for _ in 0..8 {
            let at = rng.range(2.9, long - 2.9);
            let (p, q) = if along_u { (Vec2::new(a.x + at, a.y), Vec2::new(a.x + at, b.y)) } else { (Vec2::new(a.x, a.y + at), Vec2::new(b.x, a.y + at)) };
            // Its ends may not close a way through another wall, nor a window.
            if ways.iter().all(|w| w.distance(p) > 1.25 && w.distance(q) > 1.25) {
                cut = Some((p, q));
                break;
            }
        }
        let Some((p, q)) = cut else {
            done.push((a, b));
            continue;
        };
        let length = p.distance(q);
        let way = rng.range(1.1, length - 1.1);
        ways.push(p + (q - p) / length * way);
        walls.push((p, q, way));
        if along_u {
            left.push((a, Vec2::new(p.x, b.y)));
            left.push((Vec2::new(p.x, a.y), b));
        } else {
            left.push((a, Vec2::new(b.x, p.y)));
            left.push((Vec2::new(a.x, p.y), b));
        }
    }
    (walls, done)
}

fn use_of(sort: Sort, floor: u8, n: usize, area: f32, rng: &mut Rng) -> Room {
    match sort {
        Sort::House | Sort::Home | Sort::Flats | Sort::Cabin => {
            if area < 9.0 { return Room::Bath; }
            if floor == 0 || sort == Sort::Flats { [Room::Living, Room::Kitchen, Room::Bedroom, Room::Living][n % 4] } else { Room::Bedroom }
        }
        Sort::Shop => if n == 0 { Room::Shop } else { Room::Store },
        Sort::Diner => if n == 0 { Room::Diner } else { Room::Kitchen },
        Sort::Garage => Room::Workshop,
        Sort::Warehouse => Room::Store,
        Sort::Barn => Room::Hay,
        Sort::Clinic => if n.is_multiple_of(3) { Room::Office } else { Room::Ward },
        Sort::Offices => if floor == 0 { Room::Lobby } else if rng.chance(0.12) { Room::Store } else { Room::Office },
        Sort::Hotel => if floor == 0 { if n == 1 { Room::Diner } else { Room::Lobby } } else if area < 11.0 { Room::Bath } else { Room::Bedroom },
    }
}

fn things(room: Room) -> &'static [Thing] {
    use Thing::*;
    match room {
        Room::Kitchen => &[Stove, Fridge, Counter, Table, Counter, Bin],
        Room::Bedroom => &[Bed, Wardrobe, Drawers, Television, Plant],
        Room::Living => &[Sofa, Television, Shelf, Table, Plant, Drawers],
        Room::Bath => &[Tub, Cabinet],
        Room::Office => &[Desk, Desk, Shelf, Desk, Plant, Drawers, Desk],
        Room::Shop => &[Till, Shelf, Shelf, Shelf, Shelf, Crate, Shelf, Bin],
        Room::Diner => &[Till, Table, Table, Table, Fridge, Piano],
        Room::Store => &[Crate, Shelf, Crate, Locker, Crate, Shelf, Toolbox, Crate],
        Room::Workshop => &[Bench, Toolbox, Locker, Shelf, Crate, Crate, Bin],
        Room::Ward => &[Bed, Cabinet, Bed, Bed, Drawers],
        Room::Lobby => &[Till, Sofa, Plant, Sofa, Piano, Plant, Bin],
        Room::Hay => &[Hay, Hay, Crate, Hay, Toolbox, Hay, Bench],
    }
}

/// Puts up a house. Returns its number.
pub fn raise(c: &mut Chunk, plan: Plan, rng: &mut Rng) -> usize {
    let f = Frame { min: plan.min, max: plan.max, front: plan.front };
    let (size, tall, sort) = (f.size(), plan.sort.storey(), plan.sort);
    let floors = plan.floors.max(1);
    let base = plan.base + 0.14;
    let corner = c.corner();
    let stairs = floors > 1 || matches!(sort, Sort::Shop | Sort::Clinic);
    let roof_way = stairs && !sort.pitched();
    let lived_in = sort == Sort::Home;
    let outer = *rng.pick(match sort {
        Sort::House | Sort::Home => &[Paint::Cream, Paint::Sage, Paint::Haze, Paint::Blush, Paint::Ivory, Paint::Brick],
        Sort::Cabin | Sort::Barn => &[Paint::Wood, Paint::Walnut, Paint::Rust],
        Sort::Warehouse | Sort::Garage => &[Paint::Metal, Paint::Rust, Paint::Brick, Paint::Teal],
        Sort::Offices => &[Paint::Slate, Paint::Concrete, Paint::Steel, Paint::Bone],
        Sort::Hotel => &[Paint::Brick, Paint::Bone, Paint::Cream, Paint::Sandstone],
        _ => &[Paint::Brick, Paint::Concrete, Paint::Slate, Paint::Bone, Paint::Mustard, Paint::Teal],
    }).unwrap_or(&Paint::Brick);
    let trim = *rng.pick(&[Paint::Cream, Paint::Slate, Paint::Walnut, Paint::Dark]).unwrap_or(&Paint::Cream);
    let home = c.homes.len() as u16;

    // One layer for what is inside on each floor.
    let first_inside = c.layers.len();
    for n in 0..floors {
        let mid = f.at(size / 2.0);
        c.layers.push(Layer { model: BlockModel::new(), reach: if sort.tower() { 26.0 } else { 34.0 }, middle: Vec3::new(mid.x, base + f32::from(n) * tall + 1.5, mid.y) });
    }
    let block = |c: &mut Chunk, layer: usize, paint: Paint, a: Vec2, b: Vec2, y0: f32, y1: f32| {
        let (lo, hi) = f.rect(a, b);
        if hi.x - lo.x > 0.02 && hi.y - lo.y > 0.02 && y1 - y0 > 0.01 {
            c.block(layer, paint, Vec3::new(lo.x, y0, lo.y), Vec3::new(hi.x, y1, hi.y));
        }
    };

    // The flights: which stretch of the hall each one takes, and whether it can be used.
    let mut flights = vec![FIRST_FLIGHT];
    if sort.tower() && size.y > FIRST_FLIGHT + RUN * 2.0 + 4.2 {
        flights.push(size.y - 1.7 - RUN);
    }

    let wall_paints: &[Paint] = if sort.tower() || sort == Sort::Clinic { &[Paint::Ivory, Paint::Haze, Paint::Sage] } else { &[Paint::Ivory, Paint::Sage, Paint::Blush, Paint::Haze, Paint::Cream] };
    for n in 0..floors {
        let (y, inside) = (base + f32::from(n) * tall, first_inside + usize::from(n));
        let paper = *rng.pick(wall_paints).unwrap_or(&Paint::Ivory);
        let floor_paint = match sort { Sort::Warehouse | Sort::Garage => Paint::Slate, Sort::Barn => Paint::Mud, Sort::Offices => Paint::Carpet, Sort::Hotel if n > 0 => Paint::Carpet, Sort::Shop | Sort::Diner | Sort::Clinic => Paint::Lino, _ => Paint::Planks };
        // The floor itself, with holes over the flights that come up through it.
        let slab = |c: &mut Chunk, layer: usize, paint: Paint, top: f32, holes: bool| {
            let low = top - 0.2;
            if !holes {
                block(c, layer, paint, Vec2::ZERO, size, if top <= base { plan.base - 1.2 } else { low }, top);
                return;
            }
            block(c, layer, paint, Vec2::new(FLIGHT, 0.0), size, low, top);
            let mut v = 0.0;
            for a in &flights {
                block(c, layer, paint, Vec2::new(0.0, v), Vec2::new(FLIGHT, a + HEADROOM), low, top);
                v = a + RUN;
            }
            block(c, layer, paint, Vec2::new(0.0, v), Vec2::new(FLIGHT, size.y), low, top);
        };
        slab(c, if n == 0 { 0 } else { inside }, floor_paint, y, n > 0);
        if n > 0 {
            // From outside a floor is a line.
            for (a, b) in [(Vec2::new(-0.05, -0.05), Vec2::new(size.x + 0.05, 0.02)), (Vec2::new(-0.05, size.y - 0.02), Vec2::new(size.x + 0.05, size.y + 0.05)), (Vec2::new(-0.05, 0.0), Vec2::new(0.02, size.y)), (Vec2::new(size.x - 0.02, 0.0), Vec2::new(size.x + 0.05, size.y))] {
                let (lo, hi) = f.rect(a, b);
                c.seen(0, trim, Vec3::new(lo.x, y - 0.22, lo.y), Vec3::new(hi.x, y + 0.02, hi.y));
            }
        }

        // Outer walls. Each is a line with openings in it.
        let mut ways: Vec<Vec2> = Vec::new();
        let sides = [(Vec2::ZERO, Vec2::X, size.x, Vec2::NEG_Y), (Vec2::new(0.0, size.y), Vec2::X, size.x, Vec2::Y), (Vec2::ZERO, Vec2::Y, size.y, Vec2::NEG_X), (Vec2::new(size.x, 0.0), Vec2::Y, size.y, Vec2::X)];
        for (side, (from, along, length, out)) in sides.into_iter().enumerate() {
            let bays = ((length / 3.1).round() as usize).max(2);
            let bay = length / bays as f32;
            let door_bay = match side { 0 if n == 0 => Some(if stairs { 0 } else { bays / 2 }), 1 if n == 0 && (rng.chance(0.7) || size.y > 14.0) => Some(bays - 1), _ => None };
            let blind = match sort { Sort::Warehouse | Sort::Barn => 0.75, Sort::Offices => 0.06, Sort::Garage => 0.5, _ => 0.28 };
            let mut openings: Vec<(f32, f32, bool)> = Vec::new();
            for b in 0..bays {
                let mid = (b as f32 + 0.5) * bay;
                if door_bay == Some(b) {
                    openings.push((mid - DOOR_HALF, mid + DOOR_HALF, true));
                } else if !rng.chance(blind) {
                    let half = if sort == Sort::Offices { bay * 0.36 } else if matches!(sort, Sort::Shop | Sort::Diner) && side == 0 { bay * 0.38 } else { 0.68 };
                    openings.push((mid - half, mid + half, false));
                }
            }
            let line = |c: &mut Chunk, a: f32, b: f32, y0: f32, y1: f32| {
                let inward = -out * WALL;
                // Two of the four have the corners and the others stand between them: where two walls
                // are in one place, they fight over which is seen.
                let (a1, b1) = (a.max(WALL), b.min(length - WALL));
                let (a0, b0) = if side >= 2 { (a1, b1) } else { (a, b) };
                if b0 > a0 { block(c, 0, outer, from + along * a0, from + along * b0 + inward, y0, y1) }
                // The same wall as it is from inside.
                if b1 > a1 {
                    let (lo, hi) = f.rect(from + along * a1 + inward, from + along * b1 + inward * 1.12);
                    c.seen(inside, paper, Vec3::new(lo.x, y0, lo.y), Vec3::new(hi.x, y1, hi.y));
                }
            };
            line(c, 0.0, length, y + DOOR_TALL, y + tall - 0.2);
            let mut at = 0.0;
            for (a, b, door) in openings {
                line(c, at, a, y, y + DOOR_TALL);
                if !door {
                    line(c, a, b, y, y + SILL);
                }
                at = b;
                let mid = from + along * ((a + b) / 2.0) - out * (WALL / 2.0);
                ways.push(from + along * ((a + b) / 2.0));
                let across = along * ((b - a) / 2.0) + Vec2::new(along.y, along.x) * 0.05;
                let (lo, hi) = f.rect(mid - across, mid + across);
                let (y0, y1) = (y + if door { 0.0 } else { SILL }, y + DOOR_TALL);
                let (lo, hi) = (Vec3::new(lo.x, y0, lo.y), Vec3::new(hi.x, y1, hi.y));
                if n == 0 {
                    let o = f.dir(out);
                    c.gates.push(Gate { mid: (lo + hi) / 2.0 + corner, half: (hi - lo) / 2.0, door, out: Vec3::new(o.x, 0.0, o.y).normalize(), home });
                    let gate = c.gates.len() as u16;
                    c.solid(lo + corner, hi + corner, gate);
                } else if rng.chance(if sort.tower() { 0.8 } else { 0.7 }) {
                    let lit = rng.chance(if lived_in { 0.6 } else { 0.035 });
                    c.block(0, if lit { Paint::Glow } else { Paint::Glass }, lo, hi);
                }
                // Frames.
                let (a2, b2) = f.rect(from + along * (a - 0.07) + out * 0.04, from + along * (b + 0.07) - out * 0.02);
                c.seen(0, trim, Vec3::new(a2.x, y1, a2.y), Vec3::new(b2.x, y1 + 0.12, b2.y));
                if !door {
                    c.seen(0, trim, Vec3::new(a2.x, y0 - 0.1, a2.y), Vec3::new(b2.x, y0, b2.y));
                }
            }
            line(c, at, length, y, y + DOOR_TALL);
        }

        // Inner walls, and the rooms between them.
        let from_u = if stairs { HALL } else { 0.0 };
        let all = (Vec2::new(from_u, 0.0), size);
        let open_plan = matches!(sort, Sort::Warehouse | Sort::Barn | Sort::Garage | Sort::Cabin) || (sort == Sort::Shop && size.x < 9.0);
        let (mut walls, list) = if open_plan { (Vec::new(), vec![all]) } else { rooms(rng, all, &mut ways) };
        if stairs {
            // The hall's wall: a way into every room that touches it.
            let mut at = 0.0;
            let mut beside: Vec<(f32, f32)> = list.iter().filter(|r| (r.0.x - HALL).abs() < 0.01).map(|r| (r.0.y, r.1.y)).collect();
            beside.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (a, b) in beside {
                debug_assert!((a - at).abs() < 0.01);
                let way = (b - a) / 2.0;
                walls.push((Vec2::new(HALL, a), Vec2::new(HALL, b), way));
                ways.push(Vec2::new(HALL, a + way));
                at = b;
            }
        }
        for (p, q, way) in &walls {
            let dir = (*q - *p).normalize();
            let side = Vec2::new(dir.y, dir.x).abs() * INNER / 2.0;
            for (a, b, y0) in [(0.0, way - DOOR_HALF, 0.0), (way + DOOR_HALF, p.distance(*q), 0.0), (way - DOOR_HALF, way + DOOR_HALF, DOOR_TALL)] {
                if b - a > 0.02 {
                    // It ends where the outer wall begins, or its end shows on the outside.
                    let (lo, hi) = ((*p + dir * a - side).max(Vec2::splat(WALL)), (*p + dir * b + side).min(size - WALL));
                    if hi.x > lo.x && hi.y > lo.y { block(c, inside, paper, lo, hi, y + y0, y + tall - 0.2) }
                }
            }
        }

        // Stairs up from here.
        if stairs && (n + 1 < floors || roof_way) {
            let blocked = if flights.len() > 1 && rng.chance(0.55) { Some(rng.below(2)) } else { None };
            for (i, a) in flights.iter().enumerate() {
                let steps = (tall / 0.32).round() as usize;
                for s in 0..steps {
                    let (rise, run) = (tall / steps as f32, RUN / steps as f32);
                    let top = y + rise * (s + 1) as f32;
                    block(c, inside, Paint::Slate, Vec2::new(WALL, a + run * s as f32), Vec2::new(FLIGHT - 0.06, a + run * (s + 1) as f32 + if s + 1 < steps { 0.02 } else { 0.0 }), top - 0.22, top);
                }
                if blocked == Some(i) {
                    // Somebody did not want to be followed.
                    let (lo, hi) = f.rect(Vec2::new(WALL, a - 0.3), Vec2::new(FLIGHT, a + 0.7));
                    c.solid(Vec3::new(lo.x, y, lo.y) + corner, Vec3::new(hi.x, y + tall - 0.3, hi.y) + corner, 0);
                    let mid = (lo + hi) / 2.0;
                    for k in 0..5 {
                        let m = if k % 2 == 0 { Thing::Desk } else { Thing::Crate }.model(rng);
                        c.put(inside, &m, Vec3::new(mid.x + rng.range(-0.15, 0.15), y + 0.55 * k as f32, mid.y + rng.range(-0.3, 0.3)), rng.range(0.0, PI));
                    }
                }
            }
        }

        // What is in the rooms.
        let safe = rng.below(list.len().max(1) * 3);
        for (i, (a, b)) in list.iter().enumerate() {
            let area = (b.x - a.x) * (b.y - a.y);
            let room = use_of(sort, n, i, area, rng);
            let extra = if safe == i && !lived_in { Some(if rng.chance(0.5) { Thing::Safe } else { Thing::Rack }) } else if lived_in && i == 0 { Some(Thing::Bench) } else if rng.chance(0.06) { Some(if rng.chance(0.5) { Thing::Guitar } else { Thing::Radio }) } else { None };
            let many = ((area / 4.2) as usize).clamp(2, 9);
            let mut taken: Vec<Stood> = Vec::new();
            for (k, thing) in extra.into_iter().chain(things(room).iter().copied().cycle().take(many)).enumerate() {
                if k > 1 && rng.chance(if lived_in { 0.0 } else { 0.22 }) {
                    continue;
                }
                stand(c, rng, &f, inside, thing, (*a, *b), y, &ways, &mut taken, plan.sort);
            }
            let mid = (*a + *b) / 2.0;
            let world = |p: Vec2, up: f32| { let q = f.at(p); Vec3::new(q.x + corner.x, y + up, q.y + corner.z) };
            if !lived_in {
                if rng.chance(0.4) {
                    let p = Vec2::new(rng.range(a.x + 0.9, b.x - 0.9), rng.range(a.y + 0.9, b.y - 0.9));
                    c.mess.push(world(p, 0.0));
                }
                c.lairs.push(world(mid, 0.0));
                if rng.chance(0.13) {
                    c.pages.push((world(mid + Vec2::new(rng.range(-0.8, 0.8), 0.6), 0.02), rng.below(1 << 15) as u16));
                }
            }
            let on = if lived_in { 0.9 } else if sort.tower() { 0.16 } else { 0.1 };
            if rng.chance(on) {
                c.lamps.push(Lamp { at: world(mid, tall - 0.65), rgb: if lived_in || rng.chance(0.7) { [1.0, 0.68, 0.36] } else { [0.6, 0.85, 1.0] }, power: if lived_in { 0.075 } else { 0.055 }, reach: 9.0, flickers: !lived_in });
                let q = f.at(mid);
                c.put(inside, &BlockModel::new().cylinder(Paint::Dark, [0.0, tall - 0.32, 0.0], [0.03, 0.3, 0.03]).cone(Paint::Mustard, [0.0, tall - 0.5, 0.0], [0.4, 0.18, 0.4]).cylinder(Paint::Glow, [0.0, tall - 0.6, 0.0], [0.14, 0.06, 0.14]), Vec3::new(q.x, y, q.y), 0.0);
            }
        }
    }

    // The roof.
    let top = base + f32::from(floors) * tall;
    if sort.pitched() {
        block(c, first_inside + usize::from(floors) - 1, Paint::Wood, Vec2::splat(0.02), size - 0.02, top - 0.2, top - 0.06);
        let across = size.x / 2.0 + EAVES;
        let slope: f32 = if sort == Sort::Barn { 0.75 } else { 0.62 };
        let (length, mid) = (across / slope.cos(), f.at(size / 2.0));
        let roof = *rng.pick(&[Paint::Slate, Paint::Rust, Paint::Walnut, Paint::Dark]).unwrap_or(&Paint::Slate);
        let peak = across * slope.tan();
        let mut m = BlockModel::new();
        for s in [-1.0_f32, 1.0] {
            m = m.cube(roof, [s * across / 2.0, top + peak / 2.0 - 0.1, 0.0], [length, 0.14, size.y + 0.8]).rotated([0.0, 0.0, -s * slope.to_degrees()]);
        }
        // Gables, in steps.
        for i in 0..4 {
            let share = 1.0 - (i as f32 + 0.5) / 4.0;
            let (w, h) = (size.x * share, (peak - 0.35) / 4.0);
            for v in [-1.0, 1.0] {
                m = m.cube(outer, [0.0, top - 0.1 + h * (i as f32 + 0.5), v * (size.y / 2.0 - WALL / 2.0)], [w, h, WALL]);
            }
        }
        if rng.chance(0.6) {
            m = m.cube(Paint::Brick, [size.x * 0.28, top + peak * 0.8, size.y * 0.2], [0.6, 1.6, 0.6]);
        }
        c.put(0, &m, Vec3::new(mid.x, 0.0, mid.y), -FRAC_PI_2 * f32::from(plan.front));
        // Hard in steps, low enough to be walked up.
        let rows = (peak / ROOF_STEP).ceil();
        let half = across / rows / 2.0;
        for i in 0..rows as usize {
            let (u, high) = ((i as f32 * 2.0 + 1.0) * half - EAVES, top + peak * (i as f32 + 0.5) / rows);
            for u in [u, size.x - u] {
                let (lo, hi) = f.rect(Vec2::new(u - half, -0.4), Vec2::new(u + half, size.y + 0.4));
                c.solid(Vec3::new(lo.x, top - 0.1, lo.y) + corner, Vec3::new(hi.x, high, hi.y) + corner, 0);
            }
        }
    } else {
        let low = top - 0.2;
        if roof_way {
            block(c, 0, Paint::Slate, Vec2::new(FLIGHT, 0.0), size, low, top);
            let mut v = 0.0;
            for a in &flights {
                block(c, 0, Paint::Slate, Vec2::new(0.0, v), Vec2::new(FLIGHT, a + HEADROOM), low, top);
                v = a + RUN;
            }
            block(c, 0, Paint::Slate, Vec2::new(0.0, v), Vec2::new(FLIGHT, size.y), low, top);
        } else {
            block(c, 0, Paint::Slate, Vec2::ZERO, size, low, top);
        }
        for (a, b) in [(Vec2::ZERO, Vec2::new(size.x, WALL)), (Vec2::new(0.0, size.y - WALL), size), (Vec2::new(0.0, WALL), Vec2::new(WALL, size.y - WALL)), (Vec2::new(size.x - WALL, WALL), Vec2::new(size.x, size.y - WALL))] {
            block(c, 0, outer, a, b, top, top + PARAPET);
        }
        let world = |p: Vec2, up: f32| { let q = f.at(p); Vec3::new(q.x + corner.x, top + up, q.y + corner.z) };
        if roof_way {
            // What everybody climbs for.
            let at = Vec2::new(size.x - 2.0, size.y / 2.0);
            let q = f.at(at);
            let great = sort.tower();
            let m = BlockModel::new().cube(if great { Paint::Purple } else { Paint::Teal }, [0.0, 0.36, 0.0], [1.3, 0.62, 0.8]).cube(Paint::Gold, [0.0, 0.7, 0.0], [1.34, 0.12, 0.84]).cube(Paint::Gold, [0.0, 0.4, 0.41], [0.2, 0.24, 0.04]).cube(Paint::Glow, [0.0, 0.4, 0.44], [0.07, 0.1, 0.03]);
            c.put(0, &m, Vec3::new(q.x, top, q.y), 0.0);
            c.solid(Vec3::new(q.x - 0.65, top, q.y - 0.42) + corner, Vec3::new(q.x + 0.65, top + 0.76, q.y + 0.42) + corner, 0);
            c.holds.push(Hold { at: world(at, 0.7), kind: if great { Holds::Prize } else { Holds::Crate }, locked: false, least: if great { Rare::Fine } else { Rare::Good } });
            if great {
                c.throne = Some(world(size / 2.0, 0.0));
                c.lamps.push(Lamp { at: world(at, 1.4), rgb: [1.0, 0.7, 0.3], power: 0.8, reach: 14.0, flickers: false });
            }
            // Water tank, vents, and an aerial with a red light on it.
            for _ in 0..3 {
                let p = Vec2::new(rng.range(HALL + 1.0, size.x - 3.4), rng.range(1.2, size.y - 1.2));
                if (p - size / 2.0).length() > 2.6 {
                    let s = rng.range(0.4, 0.8);
                    block(c, 0, Paint::Metal, p - s, p + s, top, top + s * 1.6);
                }
            }
            if floors > 3 {
                let q = f.at(Vec2::new(HALL + 0.8, 0.9));
                c.put(0, &BlockModel::new().cube(Paint::Iron, [0.0, 3.0, 0.0], [0.1, 6.0, 0.1]).cube(Paint::Iron, [0.0, 4.2, 0.0], [1.2, 0.05, 0.05]).cube(Paint::Red, [0.0, 6.1, 0.0], [0.2, 0.2, 0.2]), Vec3::new(q.x, top, q.y), 0.0);
                c.lamps.push(Lamp { at: Vec3::new(q.x, top + 6.1, q.y) + corner, rgb: [1.0, 0.12, 0.08], power: 0.5, reach: 16.0, flickers: true });
            }
        }
    }

    // A sign over the door of what sold something.
    if matches!(sort, Sort::Shop | Sort::Diner | Sort::Hotel | Sort::Garage | Sort::Clinic) {
        let paint = *rng.pick(&[Paint::Red, Paint::Blue, Paint::Green, Paint::Violet, Paint::Glow, Paint::Aether]).unwrap_or(&Paint::Red);
        let on = rng.chance(0.45);
        let wide = (size.x * 0.32).min(3.6);
        let (y, u) = (base + DOOR_TALL + 0.35, size.x / 2.0);
        let (lo, hi) = f.rect(Vec2::new(u - wide, -0.2), Vec2::new(u + wide, -0.02));
        c.seen(0, Paint::Dark, Vec3::new(lo.x, y, lo.y), Vec3::new(hi.x, y + 0.75, hi.y));
        let words: String = plan.name.chars().take(20).collect();
        let out = f.dir(Vec2::NEG_Y);
        let q = f.at(Vec2::new(u, -0.23));
        let high = (wide * 2.0 / (words.len().max(4) as f32 * 0.98)).min(0.42);
        c.put(0, &super::tableaux::letters(&words, if on { paint } else { Paint::Cream }, high, high * 0.17), Vec3::new(q.x, y + 0.37, q.y), out.x.atan2(out.y));
        if on {
            let q = f.at(Vec2::new(u, -1.1));
            c.lamps.push(Lamp { at: Vec3::new(q.x, y + 0.3, q.y) + corner, rgb: paint.rgb(), power: 0.55, reach: 12.0, flickers: rng.chance(0.5) });
        }
    }
    let (lo, hi) = f.rect(Vec2::ZERO, size);
    c.homes.push(Home { min: Vec3::new(lo.x, plan.base - 0.3, lo.y) + corner, max: Vec3::new(hi.x, top + if sort.pitched() { 0.0 } else { 2.5 }, hi.y) + corner, name: plan.name, floors, tower: sort.tower(), sort });
    usize::from(home)
}

/// Where a thing stands on a floor, and half of how large it is.
struct Stood { at: Vec2, half: Vec2 }

/// Metres from one spot to the next when a room is looked over, and how far from everything the middle of
/// whoever walks there is: half of somebody, and a hand's width.
const LOOKS_OVER: f32 = 0.2;
const KEEPS_OFF: f32 = 0.36;

/// Whether one gets from every way into a room to every other and to its middle, past all that stands in it.
fn hangs_together((a, b): Rect, ways: &[Vec2], all: &[Stood]) -> bool {
    let (wide, deep) = (((b.x - a.x) / LOOKS_OVER) as usize + 1, ((b.y - a.y) / LOOKS_OVER) as usize + 1);
    let place = |n: usize| a + Vec2::new((n % wide) as f32, (n / wide) as f32) * LOOKS_OVER;
    let free: Vec<bool> = (0..wide * deep).map(|n| {
        let p = place(n);
        p.cmpge(a + KEEPS_OFF).all() && p.cmple(b - KEEPS_OFF).all() && all.iter().all(|t| ((p - t.at).abs() - t.half).max_element() > KEEPS_OFF)
    }).collect();
    let nearest = |to: Vec2| (0..free.len()).filter(|n| free[*n]).map(|n| (place(n).distance(to), n)).min_by(|x, y| x.0.total_cmp(&y.0)).filter(|n| n.0 < 0.75);
    let inside = |w: &&Vec2| w.cmpge(a - 0.3).all() && w.cmple(b + 0.3).all();
    let mut wanted = Vec::new();
    for w in ways.iter().filter(inside).copied().chain([(a + b) / 2.0]) { match nearest(w) { Some((_, n)) => wanted.push(n), None => return false } }
    let (mut seen, mut left) = (vec![false; free.len()], vec![wanted[0]]);
    seen[wanted[0]] = true;
    while let Some(n) = left.pop() {
        let (x, y) = (n % wide, n / wide);
        for m in [(x > 0).then(|| n - 1), (x + 1 < wide).then(|| n + 1), (y > 0).then(|| n - wide), (y + 1 < deep).then(|| n + wide)].into_iter().flatten() {
            if free[m] && !seen[m] { seen[m] = true; left.push(m) }
        }
    }
    wanted.iter().all(|n| seen[*n])
}

/// Stands a thing against a wall of a room, where it is in nobody's way.
#[allow(clippy::too_many_arguments)]
fn stand(c: &mut Chunk, rng: &mut Rng, f: &Frame, layer: usize, thing: Thing, (a, b): Rect, y: f32, ways: &[Vec2], taken: &mut Vec<Stood>, sort: Sort) {
    let facts = thing.facts();
    let (w, d) = (facts.size.x, facts.size.z);
    for _ in 0..9 {
        let side = rng.below(4);
        // Free-standing ones stand anywhere; tables in the middle.
        let gap = 0.16;
        let (at, face) = match side {
            0 if b.x - a.x > w + 0.8 => (Vec2::new(rng.range(a.x + w / 2.0 + 0.3, b.x - w / 2.0 - 0.3), a.y + d / 2.0 + gap + 0.12), Vec2::Y),
            1 if b.x - a.x > w + 0.8 => (Vec2::new(rng.range(a.x + w / 2.0 + 0.3, b.x - w / 2.0 - 0.3), b.y - d / 2.0 - gap - 0.12), Vec2::NEG_Y),
            2 if b.y - a.y > w + 0.8 => (Vec2::new(a.x + d / 2.0 + gap + 0.12, rng.range(a.y + w / 2.0 + 0.3, b.y - w / 2.0 - 0.3)), Vec2::X),
            3 if b.y - a.y > w + 0.8 => (Vec2::new(b.x - d / 2.0 - gap - 0.12, rng.range(a.y + w / 2.0 + 0.3, b.y - w / 2.0 - 0.3)), Vec2::NEG_X),
            _ => continue,
        };
        let half = if face.x == 0.0 { Vec2::new(w, d) / 2.0 } else { Vec2::new(d, w) / 2.0 };
        // Nothing in front of a way through: somebody has to fit past.
        let clear = |p: &Vec2| ((*p - at).abs() - half).max(Vec2::ZERO).length() > 0.95;
        let reach = half.length();
        if !ways.iter().all(clear) || taken.iter().any(|t| t.at.distance(at) < t.half.length() + reach * 0.95 + 0.25) {
            continue;
        }
        // Nor may two of them together shut a room, or a part of it, off from the rest.
        taken.push(Stood { at, half });
        if !hangs_together((a, b), ways, taken) { taken.pop(); continue }
        let (q, toward) = (f.at(at), f.dir(face));
        let yaw = toward.x.atan2(toward.y);
        let model = thing.model(rng);
        c.put(layer, &model, Vec3::new(q.x, y, q.y), yaw);
        let corner = c.corner();
        let turned = f.dir(half).abs();
        if facts.size.y > 0.1 {
            c.solid(Vec3::new(q.x - turned.x, y, q.y - turned.y) + corner, Vec3::new(q.x + turned.x, y + facts.size.y, q.y + turned.y) + corner, 0);
        }
        let front = Vec3::new(q.x, y + facts.size.y.min(1.1), q.y) + corner + Vec3::new(toward.x, 0.0, toward.y) * (d * 0.4);
        if let Some(kind) = facts.holds
            && sort != Sort::Home {
                c.holds.push(Hold { at: front, kind, locked: kind == Holds::Safe || (kind == Holds::Rack && rng.chance(0.6)) || (kind == Holds::Locker && rng.chance(0.25)), least: if kind == Holds::Safe { Rare::Good } else { Rare::Plain } });
            }
        if let Some(does) = facts.station {
            c.stations.push((does, front));
        }
        return;
    }
}

#[cfg(test)]
mod tests {
    use crate::sim::{make::make, world::World};
    use glam::{IVec2, Vec3};
    use oz_core::model::{Paint, Shape};
    use std::collections::HashMap;

    /// Faces of houses that lie in one plane and look the same way: which is seen changes with every
    /// step. Those one after the other in a list are drawn a hair apart and do not count.
    #[test]
    fn no_wall_fights_with_another_over_which_is_seen() {
        // Metres: what is thinner than this is a line nobody sees.
        const LEAST: f32 = 0.03;
        let (mut worst, mut all) = (HashMap::<String, (usize, String)>::new(), 0);
        for (seed, x, z) in [(44, 0, 0), (44, 1, 0), (44, 0, 1), (44, 4, -2), (44, 3, -2), (44, 4, -1), (1, 1, 1), (1, -1, 0), (7, 5, 3), (7, 2, 2)] {
            let c = make(&World::new(seed), IVec2::new(x, z));
            let boxes: Vec<(usize, usize, Paint, Vec3, Vec3)> = c.layers.iter().enumerate().flat_map(|(l, layer)| layer.model.parts.iter().enumerate().filter(|(_, p)| p.shape == Shape::Cube && p.rot.is_near_identity()).map(move |(i, p)| (l, i, p.paint, p.pos - p.size / 2.0, p.pos + p.size / 2.0))).filter(|b| (b.4 - b.3).max_element() > 1.0).collect();
            let mut planes: HashMap<(usize, bool, i32), Vec<usize>> = HashMap::new();
            for (n, b) in boxes.iter().enumerate() {
                for k in 0..3 { for up in [false, true] { planes.entry((k, up, ((if up { b.4[k] } else { b.3[k] }) * 2000.0).round() as i32)).or_default().push(n) } }
            }
            for ((k, up, _), list) in planes {
                for (n, a) in list.iter().enumerate() {
                    for b in &list[n + 1..] {
                        let (a, b) = (&boxes[*a], &boxes[*b]);
                        if a.0 == b.0 && a.1 % 12 != b.1 % 12 { continue }
                        let (mut lo, mut hi) = (a.3.max(b.3), a.4.min(b.4));
                        if (0..3).any(|i| i != k && hi[i] - lo[i] < LEAST) { continue }
                        let at = if up { a.4[k] } else { a.3[k] };
                        (lo[k], hi[k]) = (at, at);
                        // Under something else nobody sees it, nor from below the ground.
                        let mut out = (lo + hi) / 2.0;
                        out[k] += if up { 0.01 } else { -0.01 };
                        if boxes.iter().any(|b| out.cmpgt(b.3).all() && out.cmplt(b.4).all()) || (k == 1 && !up && at < 0.3) { continue }
                        all += 1;
                        let what = format!("{:?} {:?} {}{}", a.2, b.2, if up { '+' } else { '-' }, ['x', 'y', 'z'][k]);
                        let e = worst.entry(what).or_insert((0, format!("{seed} {x},{z}: {lo} to {hi}, layers {} {}", a.0, b.0)));
                        e.0 += 1;
                    }
                }
            }
        }
        let mut worst: Vec<_> = worst.into_iter().collect();
        worst.sort_by_key(|w| std::cmp::Reverse(w.1.0));
        assert!(all == 0, "{all} of them: {worst:#?}");
    }
}
