//! The house: a plan drawn in letters, and what one bumps into there.

use bevy::math::Vec2;
use std::collections::VecDeque;

/// Metres from the middle of one tile to the next.
pub const TILE: f32 = 2.4;
/// How thick the walker is, from the middle out.
pub const BODY: f32 = 0.35;
/// The same for a candelabra.
pub const FOOT: f32 = 0.4;

/// Change this and the house changes. North is up; the tests say so if something cannot be reached.
/// `#` wall, `W` a window (only where it is outside behind it), `.` floor, `D` a doorway,
/// `S` where one begins, `B` a cold candelabra, `o` a flask of oil, `G` the front door,
/// `X` the way out behind it, a space is outside.
/// Furniture: `P` column, `T` table, `A` armchair under a sheet, `H` bookcase, `K` clock, `C` crib.
/// `N` is where a last candelabra stands when friends play together.
/// The small ones come from around the cribs.
pub const PLAN: &[&str] = &[
    "###W#W#####W#W#####W#W###",
    "#......##.......##......#",
    "W.A..H.##.C.N.C.##.H..T.W",
    "#......DD.......DD......#",
    "W..B...##...T...##...B..W",
    "#......##.......##......#",
    "#K...A.##.H...H.##.A...K#",
    "###D######D###D######D###",
    "W.......................W",
    "#..o.................o..#",
    "###D#######...#######D###",
    "#......##.......##......#",
    "W.T..T.##.P...P.##.H..H.W",
    "#......DD.......DD......#",
    "W..B...##.P.S.P.##...B..W",
    "#......##.......##......#",
    "W.A..o.##K.....K##.o..A.W",
    "###W#W####W#G#W####W#W###",
    "            X            ",
];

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
    Table,
    Armchair,
    Bookcase,
    Clock,
    Crib,
}

impl Stuff {
    /// How far from its middle one bumps into it, in metres.
    fn radius(self) -> f32 {
        match self {
            Stuff::Column | Stuff::Clock => 0.4,
            Stuff::Table => 0.75,
            Stuff::Armchair | Stuff::Crib => 0.6,
            Stuff::Bookcase => 0.7,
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
    pub wide: i32,
    pub deep: i32,
    tiles: Vec<Tile>,
    pub start: Vec2,
    /// The candelabras. The last is the one in the nursery, which only burns when friends play.
    pub stands: Vec<Vec2>,
    pub flasks: Vec<Vec2>,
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
        let mut place = Self { wide: wide as i32, deep: plan.len() as i32, tiles: Vec::new(), start: Vec2::ZERO, stands: Vec::new(), flasks: Vec::new(), cribs: Vec::new(), windows: Vec::new(), gate: Vec2::ZERO, exit: Vec2::ZERO };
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
                    b'G' => place.gate = at,
                    b'X' => place.exit = at,
                    _ => {}
                }
                place.tiles.push(match letter {
                    b'.' | b'S' | b'o' | b'N' => Tile::Floor,
                    b'D' => Tile::Doorway,
                    b'W' => Tile::Window,
                    b'B' => Tile::Stand,
                    b'G' => Tile::Gate,
                    b'X' => Tile::Exit,
                    b'P' => Tile::Stuff(Stuff::Column),
                    b'T' => Tile::Stuff(Stuff::Table),
                    b'A' => Tile::Stuff(Stuff::Armchair),
                    b'H' => Tile::Stuff(Stuff::Bookcase),
                    b'K' => Tile::Stuff(Stuff::Clock),
                    b'C' => Tile::Stuff(Stuff::Crib),
                    b' ' => Tile::Outside,
                    _ => Tile::Wall,
                });
            }
        }
        place.stands.extend(nursery);
        for y in 0..place.deep {
            for x in 0..place.wide {
                let out = BESIDE.into_iter().find(|(dx, dy)| place.tile(x + dx, y + dy) == Tile::Outside);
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
    pub fn free(&self, p: Vec2, gate_open: bool) -> bool {
        let (cx, cy) = Self::under(p);
        (cy - 1..=cy + 1).flat_map(|y| (cx - 1..=cx + 1).map(move |x| (x, y))).all(|(x, y)| {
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
    pub fn walk(&self, from: Vec2, by: Vec2, gate_open: bool) -> Vec2 {
        let mut at = from;
        for step in [Vec2::new(by.x, 0.0), Vec2::new(0.0, by.y)] {
            if self.free(at + step, gate_open) {
                at += step;
            }
        }
        at
    }

    /// Out of the front door.
    pub fn outside(&self, at: Vec2) -> bool {
        at.distance(self.exit) < TILE * 0.5
    }

    /// Whether nothing tall stands between two points.
    pub fn sees(&self, from: Vec2, to: Vec2) -> bool {
        const STEP: f32 = 0.2;
        let steps = (from.distance(to) / STEP).ceil() as i32;
        (1..steps).all(|i| {
            let (x, y) = Self::under(from.lerp(to, i as f32 / steps as f32));
            !matches!(self.tile(x, y), Tile::Wall | Tile::Window | Tile::Outside | Tile::Gate | Tile::Stuff(Stuff::Bookcase))
        })
    }

    /// The shortest way, tile by tile.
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
        for thing in place.stands.iter().chain(&place.flasks).chain(&place.cribs) {
            assert!(place.way(place.start, *thing, false).is_some(), "nobody gets to {:?}", Place::under(*thing));
        }
        assert!(place.way(place.start, place.exit, false).is_none(), "there is a way around the gate");
        assert!(place.way(place.start, place.exit, true).is_some());
    }

    #[test]
    fn nobody_walks_through_a_wall() {
        let place = Place::default();
        for i in 0..64 {
            let way = Vec2::from_angle(i as f32 * 0.1);
            let mut at = place.start;
            for _ in 0..2000 {
                at = place.walk(at, way * 0.05, false);
            }
            let (x, y) = Place::under(at);
            assert!(place.free(at, false) && !matches!(place.tile(x, y), Tile::Wall | Tile::Window | Tile::Outside | Tile::Gate | Tile::Exit), "in a wall, or out, at {at}");
        }
    }
}
