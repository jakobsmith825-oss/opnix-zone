//! The house: a plan drawn in letters, and what one bumps into there.

use bevy::math::Vec2;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Metres from the middle of one tile to the next.
pub const TILE: f32 = 2.4;
/// How thick the walker is, from the middle out.
pub const BODY: f32 = 0.35;
/// The same for a cage.
pub const FOOT: f32 = 0.6;
/// Half of how thick a shut door is.
const LEAF: f32 = 0.06;

/// Change this and the house changes. North is up; the tests say so if something cannot be reached.
/// `#` wall, `W` a window (only where it is outside behind it), `.` floor, `D` a door,
/// `S` where one begins, `B` a cage with a child in it, `o` a flask of oil, `k` a knife, `c` a poker,
/// `G` the front door, `X` the way out behind it, a space is outside.
/// `N` is where a last cage stands when friends play together.
/// Furniture is in [`STUFF`]. The small ones come from around the cribs.
/// Which room is where is in [`Place::room`]: change both together.
pub const PLAN: &[&str] = &[
    "###W##W###W##W###W###W##W###",
    "#H..F.H#C..N..C#U.V#E..F..E#",
    "W......#.......#...#.......W",
    "#H.A..H#R..C..M#..k#.T...A.#",
    "W..B...#.......#..o#...B...W",
    "#H....K#.......#...#V.....M#",
    "####D######D####D######D####",
    "W..........................W",
    "#.K......P........P......K.#",
    "####D######.....######D#####",
    "#O.O.T..#P.......P#...F....#",
    "W.......#.........#........W",
    "#..T..k.D...P.P...D.LLLL.c.#",
    "W.......#.........#........W",
    "#..B..o.#....S....#..B...A.#",
    "####D####A.......K####D#####",
    "#HH..M.H#.........#I...A..V#",
    "W......c#.........#.o......W",
    "#M..T..A#.A.....A.#..R...K.#",
    "###W##W####W#G#W####W##W####",
    "             X              ",
];

/// Furniture: its letter, and how far from its middle one bumps into it, in metres.
pub const STUFF: &[(u8, Stuff, f32)] = &[
    (b'P', Stuff::Column, 0.4),
    (b'K', Stuff::Clock, 0.4),
    (b'T', Stuff::Table, 0.75),
    (b'L', Stuff::LongTable, 0.85),
    (b'A', Stuff::Armchair, 0.6),
    (b'C', Stuff::Crib, 0.6),
    (b'H', Stuff::Bookcase, 0.7),
    (b'E', Stuff::Bed, 0.85),
    (b'F', Stuff::Fireplace, 0.85),
    (b'I', Stuff::Piano, 0.8),
    (b'U', Stuff::Bathtub, 0.8),
    (b'O', Stuff::Stove, 0.75),
    (b'V', Stuff::Mirror, 0.6),
    (b'R', Stuff::RockingHorse, 0.6),
    (b'M', Stuff::Mannequin, 0.35),
];

/// What a room was for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Hall,
    Passage,
    Library,
    Nursery,
    Bathroom,
    Bedroom,
    Kitchen,
    Dining,
    Storeroom,
    Music,
}

/// What one can defend oneself with, once.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Weapon {
    /// It runs, and stays away for long.
    Knife,
    /// It lies there, for a while.
    Poker,
}

pub struct Door {
    pub at: Vec2,
    /// Which way one goes through, 1 long.
    pub along: Vec2,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tile {
    Wall,
    Window,
    Outside,
    Floor,
    Doorway,
    Stand,
    Stuff(Stuff),
    Gate,
    Exit,
}

/// Furniture.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stuff {
    Column,
    Clock,
    Table,
    LongTable,
    Armchair,
    Crib,
    Bookcase,
    Bed,
    Fireplace,
    Piano,
    Bathtub,
    Stove,
    Mirror,
    RockingHorse,
    Mannequin,
}

impl Stuff {
    fn radius(self) -> f32 {
        STUFF.iter().find(|(_, stuff, _)| *stuff == self).map_or(0.0, |(.., radius)| *radius)
    }
}

pub struct Window {
    pub at: Vec2,
    /// Which way is outside, 1 long.
    pub out: Vec2,
}

/// The plan, read. Points are metres on the ground: x to the east, y to the south.
pub struct Place {
    pub wide: i32,
    pub deep: i32,
    tiles: Vec<Tile>,
    pub start: Vec2,
    /// The cages. The last is the one in the nursery, which is only there when friends play.
    pub stands: Vec<Vec2>,
    pub flasks: Vec<Vec2>,
    pub weapons: Vec<(Vec2, Weapon)>,
    pub doors: Vec<Door>,
    pub cribs: Vec<Vec2>,
    pub windows: Vec<Window>,
    pub gate: Vec2,
    pub exit: Vec2,
}

/// The middle of a tile.
pub fn middle(x: i32, y: i32) -> Vec2 {
    Vec2::new(x as f32, y as f32) * TILE
}

/// The four tiles beside one.
pub const BESIDE: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

impl Default for Place {
    fn default() -> Self {
        Self::read(PLAN)
    }
}

impl Place {
    pub fn read(plan: &[&str]) -> Self {
        let wide = plan.iter().map(|row| row.len()).max().unwrap_or(0);
        let mut place = Self { wide: wide as i32, deep: plan.len() as i32, tiles: Vec::new(), start: Vec2::ZERO, stands: Vec::new(), flasks: Vec::new(), weapons: Vec::new(), doors: Vec::new(), cribs: Vec::new(), windows: Vec::new(), gate: Vec2::ZERO, exit: Vec2::ZERO };
        let mut nursery = None;
        for (y, row) in plan.iter().enumerate() {
            for x in 0..wide {
                let at = middle(x as i32, y as i32);
                let letter = row.as_bytes().get(x).copied().unwrap_or(b' ');
                match letter {
                    b'S' => place.start = at,
                    b'B' => place.stands.push(at),
                    b'N' => nursery = Some(at),
                    b'o' => place.flasks.push(at),
                    b'C' => place.cribs.push(at),
                    b'k' => place.weapons.push((at, Weapon::Knife)),
                    b'c' => place.weapons.push((at, Weapon::Poker)),
                    b'G' => place.gate = at,
                    b'X' => place.exit = at,
                    _ => {}
                }
                place.tiles.push(match letter {
                    b'.' | b'S' | b'o' | b'N' | b'k' | b'c' => Tile::Floor,
                    b'D' => Tile::Doorway,
                    b'W' => Tile::Window,
                    b'B' => Tile::Stand,
                    b'G' => Tile::Gate,
                    b'X' => Tile::Exit,
                    b' ' => Tile::Outside,
                    _ => STUFF.iter().find(|(of, ..)| *of == letter).map_or(Tile::Wall, |(_, stuff, _)| Tile::Stuff(*stuff)),
                });
            }
        }
        place.stands.extend(nursery);
        for y in 0..place.deep {
            for x in 0..place.wide {
                let out = BESIDE.into_iter().find(|(dx, dy)| place.tile(x + dx, y + dy) == Tile::Outside);
                if place.tile(x, y) == Tile::Doorway {
                    let along = if place.tile(x + 1, y) == Tile::Wall { Vec2::Y } else { Vec2::X };
                    place.doors.push(Door { at: middle(x, y), along });
                }
                if let (Tile::Window, Some((dx, dy))) = (place.tile(x, y), out) {
                    place.windows.push(Window { at: middle(x, y), out: Vec2::new(dx as f32, dy as f32) });
                }
            }
        }
        place
    }

    /// Beyond the plan it is outside.
    pub fn tile(&self, x: i32, y: i32) -> Tile {
        if x < 0 || y < 0 || x >= self.wide || y >= self.deep { Tile::Outside } else { self.tiles[(y * self.wide + x) as usize] }
    }

    /// Which tile a point is on.
    pub fn under(p: Vec2) -> (i32, i32) {
        ((p.x / TILE).round() as i32, (p.y / TILE).round() as i32)
    }

    /// Whether somebody can stand there.
    pub fn free(&self, p: Vec2, gate_open: bool, doors: &[bool]) -> bool {
        let (cx, cy) = Self::under(p);
        !self.shut(p, BODY + LEAF, doors) && (cy - 1..=cy + 1).flat_map(|y| (cx - 1..=cx + 1).map(move |x| (x, y))).all(|(x, y)| {
            let off = (p - middle(x, y)).abs();
            // From the edge of a square tile, or of something round in the middle of it.
            let square = (off - TILE * 0.5).max(Vec2::ZERO).length();
            match self.tile(x, y) {
                Tile::Wall | Tile::Window | Tile::Outside => square >= BODY,
                Tile::Gate => gate_open || square >= BODY,
                Tile::Stand => off.length() >= BODY + FOOT,
                Tile::Stuff(stuff) => off.length() >= BODY + stuff.radius(),
                Tile::Floor | Tile::Doorway | Tile::Exit => true,
            }
        })
    }

    /// Goes there, or slides along what is in the way: each direction by itself.
    pub fn walk(&self, from: Vec2, by: Vec2, gate_open: bool, doors: &[bool]) -> Vec2 {
        let mut at = from;
        for step in [Vec2::new(by.x, 0.0), Vec2::new(0.0, by.y)] {
            if self.free(at + step, gate_open, doors) {
                at += step;
            }
        }
        at
    }

    /// Out of the front door.
    pub fn outside(&self, at: Vec2) -> bool {
        at.distance(self.exit) < TILE * 0.5
    }

    /// Which way the door of a cage looks: to where one can stand before it.
    pub fn front(&self, stand: Vec2) -> Vec2 {
        let (x, y) = Self::under(stand);
        // (South if possible: most come from there.)
        let way = BESIDE.into_iter().rev().filter(|(dx, dy)| self.tile(x + dx, y + dy) == Tile::Floor);
        let (dx, dy) = way.min_by_key(|(_, dy)| -dy).unwrap_or((0, 1));
        Vec2::new(dx as f32, dy as f32)
    }
    /// Whether somebody is on the side of a cage where its lock is.
    pub fn at_lock(&self, stand: Vec2, from: Vec2) -> bool {
        const ASIDE: f32 = 0.35;
        (from - stand).normalize_or_zero().dot(self.front(stand)) > ASIDE
    }

    /// Which door this tile is.
    pub fn door(&self, (x, y): (i32, i32)) -> Option<usize> {
        self.doors.iter().position(|door| Self::under(door.at) == (x, y))
    }
    /// A shut door is so close to a point. `doors`: which are open; none known: all.
    fn shut(&self, p: Vec2, margin: f32, doors: &[bool]) -> bool {
        let tile = Self::under(p);
        self.tile(tile.0, tile.1) == Tile::Doorway
            && self.door(tile).is_some_and(|i| !doors.get(i).copied().unwrap_or(true) && (p - self.doors[i].at).dot(self.doors[i].along).abs() < margin)
    }

    pub fn room(&self, x: i32, y: i32) -> Kind {
        match (x, y) {
            (_, 7..=8) => Kind::Passage,
            (..=7, ..=6) => Kind::Library,
            (..=14, ..=6) => Kind::Nursery,
            (..=18, ..=6) => Kind::Bathroom,
            (_, ..=6) => Kind::Bedroom,
            (9..=17, _) => Kind::Hall,
            (..=8, ..=14) => Kind::Kitchen,
            (..=8, _) => Kind::Storeroom,
            (_, ..=14) => Kind::Dining,
            _ => Kind::Music,
        }
    }

    /// Whether nothing tall and no shut door stands between two points.
    pub fn sees(&self, from: Vec2, to: Vec2, doors: &[bool]) -> bool {
        const STEP: f32 = 0.2;
        let steps = (from.distance(to) / STEP).ceil() as i32;
        (1..steps).all(|i| {
            let p = from.lerp(to, i as f32 / steps as f32);
            let (x, y) = Self::under(p);
            !self.shut(p, STEP * 0.6, doors) && !matches!(self.tile(x, y), Tile::Wall | Tile::Window | Tile::Outside | Tile::Gate | Tile::Stuff(Stuff::Bookcase))
        })
    }

    /// The shortest way, tile by tile. Doors are no hindrance: they can be opened.
    pub fn way(&self, from: Vec2, to: Vec2, gate_open: bool) -> Option<Vec<Vec2>> {
        self.way_around(from, to, gate_open, |_| false)
    }

    /// The same, but never over a tile whose middle is to be shunned.
    pub fn way_around(&self, from: Vec2, to: Vec2, gate_open: bool, shun: impl Fn(Vec2) -> bool) -> Option<Vec<Vec2>> {
        let (start, goal) = (Self::under(from), Self::under(to));
        let mut came = vec![None; self.tiles.len()];
        let index = |(x, y): (i32, i32)| (y * self.wide + x) as usize;
        if self.tile(start.0, start.1) == Tile::Outside || self.tile(goal.0, goal.1) == Tile::Outside {
            return None;
        }
        came[index(start)] = Some(start);
        let mut next = VecDeque::from([start]);
        while let Some(at) = next.pop_front() {
            if at == goal {
                let mut way = vec![at];
                while let Some(before) = came[index(way[way.len() - 1])].filter(|b| *b != way[way.len() - 1]) {
                    way.push(before);
                }
                way.reverse();
                return Some(way.into_iter().map(|(x, y)| middle(x, y)).collect());
            }
            for (dx, dy) in BESIDE {
                let to = (at.0 + dx, at.1 + dy);
                let open = match self.tile(to.0, to.1) {
                    Tile::Floor | Tile::Doorway | Tile::Exit => true,
                    Tile::Gate => gate_open,
                    // One can stand at its edge, but not go through.
                    Tile::Stand | Tile::Stuff(_) => to == goal,
                    Tile::Wall | Tile::Window | Tile::Outside => false,
                };
                if open && (to == goal || !shun(middle(to.0, to.1))) && came[index(to)].is_none() {
                    came[index(to)] = Some(at);
                    next.push_back(to);
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_can_be_reached_and_the_gate_keeps_the_way_out() {
        let place = Place::default();
        assert!(PLAN.iter().all(|row| row.len() == PLAN[0].len()), "rows are of different lengths");
        assert!(!place.stands.is_empty() && !place.cribs.is_empty());
        assert_eq!(place.windows.len(), PLAN.iter().flat_map(|row| row.bytes()).filter(|b| *b == b'W').count(), "a window looks into the house");
        for thing in place.stands.iter().chain(&place.flasks).chain(&place.cribs).chain(place.weapons.iter().map(|(at, _)| at)).chain(place.doors.iter().map(|door| &door.at)) {
            assert!(place.way(place.start, *thing, false).is_some(), "nobody gets to {:?}", Place::under(*thing));
        }
        assert!(place.way(place.start, place.exit, false).is_none(), "there is a way around the gate");
        assert!(place.way(place.start, place.exit, true).is_some());
    }

    #[test]
    fn nobody_walks_through_a_wall() {
        let place = Place::default();
        let shut = vec![false; place.doors.len()];
        for i in 0..64 {
            let way = Vec2::from_angle(i as f32 * 0.1);
            let mut at = place.start;
            for _ in 0..2000 {
                at = place.walk(at, way * 0.05, false, &shut);
            }
            let (x, y) = Place::under(at);
            assert!(place.free(at, false, &shut) && !matches!(place.tile(x, y), Tile::Wall | Tile::Window | Tile::Outside | Tile::Gate | Tile::Exit), "in a wall, or out, at {at}");
        }
    }

    #[test]
    fn every_lock_can_be_stood_before() {
        let place = Place::default();
        for stand in &place.stands {
            let before = *stand + place.front(*stand) * (FOOT + BODY + 0.1);
            assert!(place.free(before, false, &[]) && place.at_lock(*stand, before), "{stand}");
        }
    }

    #[test]
    fn a_shut_door_stops_steps_and_looks() {
        let place = Place::default();
        let door = &place.doors[0];
        let (from, to) = (door.at - door.along * 2.0, door.at + door.along * 2.0);
        let through = |doors: &[bool]| {
            let at = (0..100).fold(from, |at, _| place.walk(at, door.along * 0.05, false, doors));
            (at.distance(to) < 1.5, place.sees(from, to, doors))
        };
        assert_eq!(through(&vec![false; place.doors.len()]), (false, false));
        assert_eq!(through(&vec![true; place.doors.len()]), (true, true));
    }
}
