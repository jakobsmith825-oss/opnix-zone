//! What kind of quarter a district is: each is built, lit and furnished in its own way.
//!
//! It only changes how a city is rolled, never what has to be in every one of them.

use crate::place::Trade;
use oz_arcade::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Quarter {
    /// Glass and steel, and few open places.
    #[default]
    Downtown,
    /// Narrow blocks, cobbled streets, small squares.
    OldTown,
    /// Containers, sheds, and fog from the water.
    Docks,
    /// Houses between large parks.
    Gardens,
    /// Stalls everywhere.
    Market,
}

/// How many of a city's blocks are what; all others have houses on them.
pub struct Blocks {
    pub parks: usize,
    pub squares: usize,
    pub car_parks: usize,
    pub yards: usize,
}

/// What its air is like: the sky times this, the sun's color and strength, and the fog's color and depth.
pub struct Mood {
    pub name: &'static str,
    pub sky: Vec3,
    pub sun: Vec3,
    pub lux: f32,
    pub fill: f32,
    pub fog: Vec3,
    pub fog_far: f32,
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

impl Quarter {
    pub const ALL: [Self; 5] = [Self::Downtown, Self::OldTown, Self::Docks, Self::Gardens, Self::Market];

    /// Everybody works it out alike.
    pub fn of(seed: u64) -> Self {
        Self::ALL[((seed.wrapping_mul(0xa076_1d64_78bd_642f) >> 40) % Self::ALL.len() as u64) as usize]
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Downtown => "DOWNTOWN",
            Self::OldTown => "THE OLD TOWN",
            Self::Docks => "THE DOCKS",
            Self::Gardens => "THE GARDENS",
            Self::Market => "THE MARKET",
        }
    }
    pub fn blocks(self) -> Blocks {
        let all = |parks, squares, car_parks, yards| Blocks { parks, squares, car_parks, yards };
        match self {
            Self::Downtown => all(1, 3, 5, 1),
            Self::OldTown => all(2, 5, 0, 1),
            Self::Docks => all(0, 1, 2, 10),
            Self::Gardens => all(9, 1, 1, 1),
            Self::Market => all(1, 7, 2, 2),
        }
    }
    /// The least and the most tiles a block measures.
    pub fn block(self) -> (i32, i32) {
        match self {
            Self::OldTown => (66, 76),
            Self::Docks => (78, 96),
            _ => (68, 92),
        }
    }
    /// What there is more of than elsewhere: so many more of each, beside one of every trade.
    pub fn more(self) -> &'static [(Trade, usize)] {
        match self {
            Self::Downtown => &[(Trade::Tower, 11), (Trade::Office, 4), (Trade::Bank, 1), (Trade::Coffee, 1)],
            Self::OldTown => &[(Trade::Tower, 1), (Trade::Bar, 2), (Trade::Books, 2), (Trade::Diner, 1), (Trade::Flat, 2)],
            Self::Docks => &[(Trade::Tower, 1), (Trade::Storage, 5), (Trade::Garage, 3)],
            Self::Gardens => &[(Trade::Tower, 1), (Trade::Flat, 6), (Trade::Pharmacy, 1)],
            Self::Market => &[(Trade::Tower, 2), (Trade::Grocery, 3), (Trade::Clothes, 2), (Trade::Electronics, 1)],
        }
    }
    /// How high a tower is: at least, and so much more.
    pub fn towers(self) -> (f32, f32) {
        if self == Self::Downtown { (6.6, 2.2) } else { (5.0, 2.5) }
    }
    /// How often a place at the kerb has a car on it, and a place on the pavement a tree.
    pub fn cars(self) -> f32 {
        match self {
            Self::Downtown => 0.38,
            Self::OldTown => 0.16,
            Self::Docks => 0.14,
            Self::Gardens => 0.22,
            Self::Market => 0.26,
        }
    }
    pub fn trees(self) -> f32 {
        match self {
            Self::Downtown => 0.45,
            Self::OldTown => 0.6,
            Self::Docks => 0.0,
            Self::Gardens => 1.0,
            Self::Market => 0.5,
        }
    }
    /// The colors of its houses.
    pub fn walls(self) -> [Vec3; 6] {
        match self {
            Self::Downtown => [v(0.18, 0.22, 0.30), v(0.24, 0.26, 0.31), v(0.15, 0.17, 0.24), v(0.30, 0.24, 0.32), v(0.26, 0.28, 0.30), v(0.32, 0.13, 0.12)],
            Self::OldTown => [v(0.34, 0.13, 0.08), v(0.42, 0.33, 0.22), v(0.38, 0.22, 0.12), v(0.30, 0.16, 0.11), v(0.44, 0.38, 0.28), v(0.26, 0.12, 0.10)],
            Self::Docks => [v(0.14, 0.24, 0.28), v(0.34, 0.15, 0.08), v(0.22, 0.24, 0.25), v(0.16, 0.19, 0.22), v(0.36, 0.28, 0.12), v(0.25, 0.25, 0.24)],
            Self::Gardens => [v(0.44, 0.38, 0.28), v(0.27, 0.33, 0.25), v(0.42, 0.28, 0.22), v(0.34, 0.37, 0.38), v(0.46, 0.42, 0.34), v(0.30, 0.20, 0.15)],
            Self::Market => [v(0.44, 0.24, 0.08), v(0.12, 0.30, 0.28), v(0.42, 0.14, 0.16), v(0.44, 0.34, 0.14), v(0.22, 0.16, 0.34), v(0.38, 0.30, 0.22)],
        }
    }
    /// The color of its street lamps.
    pub fn lamp(self) -> Vec3 {
        match self {
            Self::Downtown => v(0.92, 0.74, 0.60),
            Self::OldTown => v(1.0, 0.62, 0.26),
            Self::Docks => v(0.62, 0.86, 1.0),
            Self::Gardens => v(1.0, 0.72, 0.42),
            Self::Market => v(1.0, 0.56, 0.36),
        }
    }
    pub fn mood(self) -> Mood {
        match self {
            Self::Downtown => Mood { name: "dusk", sky: v(0.95, 1.0, 1.10), sun: v(1.0, 0.74, 0.50), lux: 21_000.0, fill: 8.6, fog: v(0.060, 0.135, 0.190), fog_far: 120.0 },
            Self::OldTown => Mood { name: "embers", sky: v(1.10, 0.96, 0.88), sun: v(1.0, 0.64, 0.36), lux: 21_700.0, fill: 8.6, fog: v(0.125, 0.105, 0.110), fog_far: 120.0 },
            Self::Docks => Mood { name: "harbour", sky: v(0.86, 0.96, 1.04), sun: v(0.86, 0.92, 1.0), lux: 15_900.0, fill: 9.8, fog: v(0.085, 0.120, 0.140), fog_far: 75.0 },
            Self::Gardens => Mood { name: "late sun", sky: v(0.95, 1.05, 1.05), sun: v(1.0, 0.80, 0.52), lux: 26_100.0, fill: 10.9, fog: v(0.050, 0.120, 0.160), fog_far: 110.0 },
            Self::Market => Mood { name: "festival", sky: v(1.02, 0.97, 1.0), sun: v(1.0, 0.72, 0.48), lux: 21_000.0, fill: 8.6, fog: v(0.115, 0.105, 0.145), fog_far: 115.0 },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn two_districts_in_a_row_are_never_alike() {
        let mut met = HashSet::new();
        for first in 0..40u64 {
            let mut seed = first;
            for depth in 1..8 {
                let next = crate::round::next_seed(seed, depth);
                assert_ne!(Quarter::of(seed), Quarter::of(next), "seed {seed}, district {depth}");
                met.insert(format!("{:?}", Quarter::of(next)));
                seed = next;
            }
        }
        assert_eq!(met.len(), Quarter::ALL.len(), "some are never met: {met:?}");
    }
}
