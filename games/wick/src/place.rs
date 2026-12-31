//! The undercroft: a plan drawn in letters, and what one bumps into there.

use bevy::math::Vec2;
use std::collections::VecDeque;

/// Metres from the middle of one tile to the next.
pub const TILE: f32 = 2.4;
/// How thick the walker is, from the middle out.
pub const BODY: f32 = 0.35;
pub const PILLAR: f32 = 0.45;
pub const BOWL: f32 = 0.55;

/// Change this and the place changes: `#` stone, `.` floor, `P` pillar, `S` where one wakes,
/// `B` a cold brazier, `o` a flask of oil, `G` the gate, `X` the way out behind it.
/// North is up. The tests say so if something cannot be reached.
pub const PLAN: &[&str] = &[
    "#########################",
    "#.....########...########",
    "#.P.P.#####o..##.####...#",
    "#..B.......##.##.####.B.#",
    "#.P.P.####.##.##........#",
    "#.....####.##....####...#",
    "###.######.#####.####.###",
    "###.######.#####.####.###",
    "###.....#.......####....#",
    "#######.#.P...P.####.##.#",
    "#o..........S...........#",
    "####.####.P...P.####.##.#",
    "####.####.......####.##o#",
    "####.#######G########.###",
    "#.....######X####.......#",
    "#.P.P.###########.P...P.#",
    "#..B................B...#",
    "#.P.P.###########.P...P.#",
    "#.....###########.......#",
    "#########################",
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tile {
    Stone,
    Floor,
    Pillar,
    Brazier,
    Gate,
    Exit,
}

/// The plan, read. Points are metres on the ground: x to the east, y to the south.
pub struct Place {
    pub wide: i32,
    pub deep: i32,
    tiles: Vec<Tile>,
    pub start: Vec2,
    pub braziers: Vec<Vec2>,
    pub flasks: Vec<Vec2>,
    pub gate: Vec2,
    pub exit: Vec2,
}

/// The middle of a tile.
pub fn middle(x: i32, y: i32) -> Vec2 {
    Vec2::new(x as f32, y as f32) * TILE
}

impl Default for Place {
    fn default() -> Self {
        Self::read(PLAN)
    }
}

impl Place {
    pub fn read(plan: &[&str]) -> Self {
        let wide = plan.iter().map(|row| row.len()).max().unwrap_or(0);
        let mut place = Self { wide: wide as i32, deep: plan.len() as i32, tiles: Vec::new(), start: Vec2::ZERO, braziers: Vec::new(), flasks: Vec::new(), gate: Vec2::ZERO, exit: Vec2::ZERO };
        for (y, row) in plan.iter().enumerate() {
            for x in 0..wide {
                let at = middle(x as i32, y as i32);
                place.tiles.push(match row.as_bytes().get(x) {
                    Some(b'.') => Tile::Floor,
                    Some(b'P') => Tile::Pillar,
                    Some(b'S') => {
                        place.start = at;
                        Tile::Floor
                    }
                    Some(b'B') => {
                        place.braziers.push(at);
                        Tile::Brazier
                    }
                    Some(b'o') => {
                        place.flasks.push(at);
                        Tile::Floor
                    }
                    Some(b'G') => {
                        place.gate = at;
                        Tile::Gate
                    }
                    Some(b'X') => {
                        place.exit = at;
                        Tile::Exit
                    }
                    _ => Tile::Stone,
                });
            }
        }
        place
    }

    /// Outside of the plan it is all stone.
    pub fn tile(&self, x: i32, y: i32) -> Tile {
        if x < 0 || y < 0 || x >= self.wide || y >= self.deep { Tile::Stone } else { self.tiles[(y * self.wide + x) as usize] }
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
                Tile::Stone => square >= BODY,
                Tile::Gate => gate_open || square >= BODY,
                Tile::Pillar => off.length() >= BODY + PILLAR,
                Tile::Brazier => off.length() >= BODY + BOWL,
                Tile::Floor | Tile::Exit => true,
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

    /// The shortest way, tile by tile. Ends beside a brazier, not in it.
    pub fn way(&self, from: Vec2, to: Vec2, gate_open: bool) -> Option<Vec<Vec2>> {
        let (start, goal) = (Self::under(from), Self::under(to));
        let mut came = vec![None; self.tiles.len()];
        let index = |(x, y): (i32, i32)| (y * self.wide + x) as usize;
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
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let to = (at.0 + dx, at.1 + dy);
                let open = match self.tile(to.0, to.1) {
                    Tile::Floor | Tile::Exit => true,
                    Tile::Gate => gate_open,
                    Tile::Brazier => to == goal,
                    Tile::Stone | Tile::Pillar => false,
                };
                if open && came[index(to)].is_none() {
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
        assert!(!place.braziers.is_empty());
        for thing in place.braziers.iter().chain(&place.flasks) {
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
            assert!(place.free(at, false) && !matches!(place.tile(x, y), Tile::Stone | Tile::Gate | Tile::Exit), "in a wall, or out, at {at}");
        }
    }
}
