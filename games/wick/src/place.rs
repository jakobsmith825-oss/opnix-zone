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

/// One part of the mansion. When all its children are free the door at its end leads into the next,
/// and the last one leads out.
pub struct Level {
    pub name: &'static str,
    pub plan: &'static [&'static str],
    /// Where the last cage stands when friends play.
    pub last: &'static str,
    /// What each part of it is, in tiles: from, to (with both), and all else.
    rooms: &'static [((i32, i32), (i32, i32), Kind)],
    other: Kind,
    /// How many more of the small ones there are than in the first.
    pub more: usize,
    /// How much faster they are.
    pub haste: f32,
    /// Seconds until the tall one comes, at least and at most, and how long she stays.
    pub tall: (f32, f32),
    pub stays: f32,
}

/// Change a plan and the house changes. North is up; the tests say so if something cannot be reached,
/// or stands before a door.
/// `#` wall, `W` a window (only where it is outside behind it), `.` floor, `D` a door,
/// `S` where one begins, `B` a cage with a child in it, `o` a battery, `k` a knife, `c` a poker,
/// `G` the door at the end, `X` the way on behind it, a space is outside.
/// `N` is where a last cage stands when friends play together.
/// Furniture is in [`STUFF`]. The small ones come from around the cribs.
pub const LEVELS: &[Level] = &[
    Level {
        name: "THE GREAT HALL",
        plan: &[
            "###W##W###W##W###W###W##W###",
            "#H...F.#C..N..C#U.V#E.F...E#",
            "W......#.......#...#.......W",
            "#H.A..H#R..C..M#..k#.T...A.#",
            "W..B...#.......#..o#...B...W",
            "#H....K#.c.....#...#V.....M#",
            "####D######D####D######D####",
            "W..........................W",
            "#.K......P........P......K.#",
            "####D######.....######D#####",
            "#OO...T.#P.......P#......F.#",
            "W.......#.........#........W",
            "#..T..k.D...P.P...D..LLL.c.#",
            "W.......#.........#........W",
            "#.B...o.#k...S....#.B....A.#",
            "####D####A.......K####D#####",
            "#HH...MH#.........#I....A.V#",
            "W......c#.........#.o...k..W",
            "#M..T..A#.A.....A.#..R...K.#",
            "###W##W####W#G#W####W##W####",
            "             X              ",
        ],
        last: "THE NURSERY",
        rooms: &[
            ((0, 7), (27, 8), Kind::Passage),
            ((0, 0), (7, 6), Kind::Library),
            ((8, 0), (14, 6), Kind::Nursery),
            ((15, 0), (18, 6), Kind::Bathroom),
            ((19, 0), (27, 6), Kind::Bedroom),
            ((9, 9), (17, 20), Kind::Hall),
            ((0, 9), (8, 14), Kind::Kitchen),
            ((0, 15), (8, 20), Kind::Storeroom),
            ((18, 9), (27, 14), Kind::Dining),
        ],
        other: Kind::Music,
        more: 0,
        haste: 1.0,
        tall: (25.0, 60.0),
        stays: 20.0,
    },
    Level {
        name: "THE EAST WING",
        plan: &[
            "####W##W####W##W####W##W####",
            "#H...H#.F..C.#..E..#U....V.#",
            "#.....#......#.....#.......W",
            "W.B...#..N...#.....#..B....#",
            "#.....#......#.....#.......W",
            "#A...T#A....A#M...k#..c..K.#",
            "###D######D#####D######D####",
            "W..........................W",
            "#t......t......t...t.....K.#",
            "#####D#######D########D#####",
            "W........#........#........W",
            "#.T....T.#pp....pp#.LL....F#",
            "W...B...o#pp....pp#..T...c.W",
            "#........#........#........#",
            "W........D........D........W",
            "#.A......#...S....#...B..A.#",
            "W..M....k#.t....t.#.I......W",
            "#........#........#......o.#",
            "#H.H..R..#........#V..T..C.#",
            "###W##W######G######W##W####",
            "             X              ",
        ],
        last: "THE NURSERY",
        rooms: &[
            ((0, 7), (27, 8), Kind::Gallery),
            ((0, 0), (6, 6), Kind::Library),
            ((7, 0), (13, 6), Kind::Nursery),
            ((14, 0), (19, 6), Kind::Bedroom),
            ((20, 0), (27, 6), Kind::Bathroom),
            ((0, 9), (8, 20), Kind::Conservatory),
            ((9, 9), (17, 20), Kind::Chapel),
        ],
        other: Kind::Music,
        more: 0,
        haste: 1.04,
        tall: (22.0, 50.0),
        stays: 25.0,
    },
    Level {
        name: "THE CELLARS",
        plan: &[
            "############################",
            "#aa...#........#..aa..#.ee.#",
            "#.....#..e..e..#....B.#....#",
            "#..B..D........D..k...#.B..#",
            "#.....#........#......#....#",
            "#....a#..N.....#a....a#o...#",
            "##D########D######D#####D###",
            "#..........................#",
            "#..a....P......P.a.........#",
            "#####D######D########D######",
            "#.........#.......#........#",
            "#.t.....t.#.......#ee....a.#",
            "#.........#..P.P..#........#",
            "#..t...B..D.......D........#",
            "#.........#...S...#........#",
            "#.t.....t.#.......#..B..c..#",
            "#.........#.P...P.#........#",
            "#..k...a..#.......#.a...e..#",
            "#.C.....o.#.......#C......C#",
            "##############G#############",
            "              X             ",
        ],
        last: "THE WINE CELLAR",
        rooms: &[((0, 9), (10, 20), Kind::Crypt)],
        other: Kind::Cellar,
        more: 5,
        haste: 1.3,
        tall: (18.0, 42.0),
        stays: 28.0,
    },
    Level {
        name: "THE CHILDREN'S WARD",
        plan: &[
            "###W####W####W####W####W####",
            "#E...#E...#....#E...#U...UC#",
            "#....#....#....#....#......#",
            "W..B.#..k.#.B..#..N.#..B...W",
            "#....#....#....#....#......#",
            "##D####D####D####D#####D####",
            "W..........................W",
            "#E....t...K....E...t....E..#",
            "####D########D########D#####",
            "#........#........#........#",
            "W.U..U...#.M....M.#..T...H.W",
            "#........D........D........#",
            "W........#........#........W",
            "#..B..o..#...S....#...B.c..#",
            "W........#........#........W",
            "####D#####........#####D####",
            "#........#.P....P.#........#",
            "W.C....C.#........#.k....A.W",
            "#...o....#........#V..R...C#",
            "###W##W######G######W##W####",
            "             X              ",
        ],
        last: "THE FOURTH ROOM",
        rooms: &[
            ((0, 6), (27, 7), Kind::Passage),
            ((0, 8), (8, 14), Kind::Bathroom),
            ((20, 0), (27, 5), Kind::Bathroom),
            ((0, 15), (8, 20), Kind::Storeroom),
        ],
        other: Kind::Ward,
        more: 3,
        haste: 1.18,
        tall: (14.0, 35.0),
        stays: 32.0,
    },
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
    (b't', Stuff::Statue, 0.4),
    (b'p', Stuff::Pew, 0.7),
    (b'a', Stuff::Barrel, 0.5),
    (b'e', Stuff::Crates, 0.7),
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
    Gallery,
    Conservatory,
    Chapel,
    Cellar,
    Crypt,
    Ward,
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
    Statue,
    Pew,
    Barrel,
    Crates,
}

impl Stuff {
    fn radius(self) -> f32 {
        STUFF.iter().find(|(_, stuff, _)| *stuff == self).map_or(0.0, |(.., radius)| *radius)
    }
    /// How high something can lie on it, in metres.
    pub fn high(self) -> f32 {
        match self {
            Stuff::Table => 0.78,
            Stuff::LongTable => 0.765,
            Stuff::Armchair | Stuff::Crib | Stuff::Bed | Stuff::Bathtub => 0.6,
            Stuff::RockingHorse => 0.9,
            Stuff::Stove | Stuff::Barrel => 0.95,
            Stuff::Pew => 0.5,
            _ => 2.0,
        }
    }
}

pub struct Window {
    pub at: Vec2,
    /// Which way is outside, 1 long.
    pub out: Vec2,
}

/// The plan, read. Points are metres on the ground: x to the east, y to the south.
pub struct Place {
    /// Which of [`LEVELS`] it is.
    pub level: usize,
    pub wide: i32,
    pub deep: i32,
    tiles: Vec<Tile>,
    pub start: Vec2,
    /// The cages. The last is the one in the nursery, which is only there when friends play.
    pub stands: Vec<Vec2>,
    pub batteries: Vec<Vec2>,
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
        Self::level(0)
    }
}

impl Place {
    pub fn level(level: usize) -> Self {
        let level = level.min(LEVELS.len() - 1);
        Self { level, ..Self::read(LEVELS[level].plan) }
    }
    pub fn about(&self) -> &'static Level {
        &LEVELS[self.level]
    }
    /// Behind its door it is outside.
    pub fn is_last(&self) -> bool {
        self.level + 1 == LEVELS.len()
    }

    pub fn read(plan: &[&str]) -> Self {
        let wide = plan.iter().map(|row| row.len()).max().unwrap_or(0);
        let mut place = Self { level: 0, wide: wide as i32, deep: plan.len() as i32, tiles: Vec::new(), start: Vec2::ZERO, stands: Vec::new(), batteries: Vec::new(), weapons: Vec::new(), doors: Vec::new(), cribs: Vec::new(), windows: Vec::new(), gate: Vec2::ZERO, exit: Vec2::ZERO };
        let mut nursery = None;
        for (y, row) in plan.iter().enumerate() {
            for x in 0..wide {
                let at = middle(x as i32, y as i32);
                let letter = row.as_bytes().get(x).copied().unwrap_or(b' ');
                match letter {
                    b'S' => place.start = at,
                    b'B' => place.stands.push(at),
                    b'N' => nursery = Some(at),
                    b'o' => place.batteries.push(at),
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

    /// The wall something stands against, if there is one beside it.
    pub fn back(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        BESIDE.into_iter().rev().find(|(dx, dy)| matches!(self.tile(x + dx, y + dy), Tile::Wall | Tile::Window))
    }
    /// Where the middle of a piece of furniture is: a clock stands close to its wall, not about the room.
    pub fn foot(&self, x: i32, y: i32) -> Vec2 {
        const TO_WALL: f32 = TILE * 0.5 - 0.26;
        let (dx, dy) = self.back(x, y).filter(|_| self.tile(x, y) == Tile::Stuff(Stuff::Clock)).unwrap_or((0, 0));
        middle(x, y) + Vec2::new(dx as f32, dy as f32) * TO_WALL
    }

    /// For what lies about loose: how deep a point is in something solid, and which way out is the
    /// shortest. `high` is how far above the floor it is.
    pub fn inside(&self, p: Vec2, high: f32, doors: &[bool]) -> Option<(Vec2, f32, f32)> {
        let (x, y) = Self::under(p);
        let off = p - middle(x, y);
        let round = |foot: Vec2, radius: f32, top: f32| {
            let off = p - foot;
            (off.length() < radius && high < top).then(|| (off.normalize_or(Vec2::X), radius - off.length(), top - high))
        };
        match self.tile(x, y) {
            Tile::Wall | Tile::Window | Tile::Outside | Tile::Gate | Tile::Exit => {
                // Out to the nearest side where there is room.
                let ways = BESIDE.into_iter().filter(|(dx, dy)| !matches!(self.tile(x + dx, y + dy), Tile::Wall | Tile::Window | Tile::Outside | Tile::Gate | Tile::Exit));
                let way = |(dx, dy): (i32, i32)| { let way = Vec2::new(dx as f32, dy as f32); (way, TILE * 0.5 - off.dot(way), f32::MAX) };
                ways.map(way).min_by(|a, b| a.1.total_cmp(&b.1)).or_else(|| Some(((self.start - p).normalize_or(Vec2::X), 0.05, f32::MAX)))
            }
            Tile::Stand => round(middle(x, y), FOOT * 0.85, 1.2),
            Tile::Stuff(stuff) => round(self.foot(x, y), stuff.radius(), stuff.high()),
            Tile::Doorway if self.shut(p, LEAF, doors) => {
                let along = self.doors[self.door((x, y))?].along;
                let side = off.dot(along);
                Some((along * side.signum(), LEAF - side.abs(), f32::MAX))
            }
            Tile::Floor | Tile::Doorway => None,
        }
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
                Tile::Stuff(stuff) => p.distance(self.foot(x, y)) >= BODY + stuff.radius(),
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
        let level = self.about();
        level.rooms.iter().find(|((west, north), (east, south), _)| (*west..=*east).contains(&x) && (*north..=*south).contains(&y)).map_or(level.other, |(.., kind)| *kind)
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

    fn every() -> Vec<Place> {
        (0..LEVELS.len()).map(Place::level).collect()
    }

    #[test]
    fn everything_can_be_reached_and_the_gate_keeps_the_way_out() {
        for place in every() {
        let plan = place.about().plan;
        assert!(plan.iter().all(|row| row.len() == plan[0].len()), "rows are of different lengths in level {}", place.level);
        assert!(!place.stands.is_empty() && !place.cribs.is_empty());
        assert_eq!(place.windows.len(), plan.iter().flat_map(|row| row.bytes()).filter(|b| *b == b'W').count(), "a window looks into the house");
        for thing in place.stands.iter().chain(&place.batteries).chain(&place.cribs).chain(place.weapons.iter().map(|(at, _)| at)).chain(place.doors.iter().map(|door| &door.at)) {
            assert!(place.way(place.start, *thing, false).is_some(), "nobody gets to {:?}", Place::under(*thing));
        }
        assert!(place.way(place.start, place.exit, false).is_none(), "there is a way around the gate");
        assert!(place.way(place.start, place.exit, true).is_some());
        }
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
    fn nothing_stands_in_front_of_a_door() {
        for place in every() {
        for door in &place.doors {
            let ((x, y), (ax, ay)) = (Place::under(door.at), (door.along.x as i32, door.along.y as i32));
            for side in [-1, 1] {
                let tile = |far: i32, aside: i32| place.tile(x + ax * side * far + ay * aside, y + ay * side * far + ax * aside);
                let clear = |tile: Tile| !matches!(tile, Tile::Stuff(_) | Tile::Stand);
                assert!((-1..=1).all(|aside| clear(tile(1, aside))), "beside the door at {x} {y} of level {}", place.level);
                assert!(!matches!(tile(2, 0), Tile::Stuff(_)), "before the door at {x} {y} of level {}", place.level);
                let line = (1..).map(|far| tile(far, 0)).take_while(|tile| !matches!(tile, Tile::Wall | Tile::Window | Tile::Outside));
                assert!(line.into_iter().all(|tile| !matches!(tile, Tile::Stuff(Stuff::Fireplace | Stuff::Clock))), "in line with the door at {x} {y}");
            }
        }
        assert!((0..place.deep).all(|y| (0..place.wide).all(|x| !matches!(place.tile(x, y), Tile::Stuff(Stuff::Fireplace | Stuff::Clock | Stuff::Stove)) || place.back(x, y).is_some())), "a fireplace needs a wall");
        }
    }

    #[test]
    fn every_lock_can_be_stood_before() {
        for (place, stand) in every().iter().flat_map(|place| place.stands.iter().map(move |stand| (place, stand))) {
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
