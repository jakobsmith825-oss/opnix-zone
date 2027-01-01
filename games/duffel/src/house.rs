//! The house a hostage is held in: rooms behind shut doors, another one for every seed.
//!
//! It stands on the same grid as the city, beside it and walled off from it, so that everything that
//! holds in the city holds in here too. Nobody gets from one to the other on foot: who goes in at the
//! door in the street is in the hall, and who comes out is in the street again.

use crate::place::{Kind, Lot, Place, TILE, Tile, shuffle};
use oz_arcade::prelude::*;
use oz_core::rng::Rng;

/// Tiles beside the city that are kept for it.
pub const STRIP: i32 = 66;
/// Tiles: the least and the most it measures, across and deep.
const WIDE: (i32, i32) = (46, 58);
const DEEP: (i32, i32) = (36, 46);
/// No room is narrower; a small enough one is left whole, sometimes.
const ROOM: i32 = 10;
const SNUG: i32 = 17;
/// How many tiles a door takes up.
pub const DOOR: i32 = 3;
/// Doors beside those without which one would not get everywhere.
const MORE_DOORS: usize = 2;
/// Tiles in front of a door that stay clear.
const CLEAR: i32 = 4;
const TRIES: u64 = 40;

/// What a room is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    Hall,
    Living,
    Kitchen,
    Bedroom,
    Study,
    Laundry,
    Store,
}

#[derive(Clone, Copy, Debug)]
pub struct Room {
    /// All of it between its walls.
    pub lot: Lot,
    pub what: Use,
}

/// A door inside. Shut, it is in the way of feet, eyes and shots.
#[derive(Clone, Copy, Debug)]
pub struct Hinged {
    pub tiles: [usize; DOOR as usize],
    pub at: Vec2,
    /// It is in a wall that runs along X.
    pub along_x: bool,
}
impl Hinged {
    /// Through it.
    pub fn through(&self) -> Vec2 {
        if self.along_x { Vec2::Y } else { Vec2::X }
    }
}

#[derive(Clone, Debug, Default)]
pub struct House {
    pub lot: Lot,
    /// The first one is the hall.
    pub rooms: Vec<Room>,
    pub doors: Vec<Hinged>,
    /// The middle of the front door, in the wall, and where one stands who came in by it.
    pub front: Vec2,
    pub entry: Vec2,
    pub hostage: Vec2,
    /// Which room that is.
    pub cell: usize,
}

impl House {
    /// Which room that is in.
    pub fn room(&self, at: Vec2) -> Option<usize> {
        self.rooms.iter().position(|r| r.lot.holds(at))
    }
}

/// A door while it is planned: its first tile, and whether its wall runs along X.
type Plan = (i32, i32, bool);

/// Cuts a room in two until all are small enough. Each wall has a door, so one gets everywhere.
fn cut(lot: Lot, rng: &mut Rng, rooms: &mut Vec<Lot>, doors: &mut Vec<Plan>) {
    let (w, d) = (lot.x1 - lot.x0, lot.y1 - lot.y0);
    let across = w > 2 * ROOM;
    let along = d > 2 * ROOM;
    if !across && !along || w.max(d) <= SNUG + ROOM && w.min(d) <= SNUG && rng.chance(0.3) {
        rooms.push(lot);
        return;
    }
    let upright = across && (!along || w > d || w == d && rng.chance(0.5));
    let (from, long, other) = if upright { (lot.x0, w, (lot.y0, lot.y1)) } else { (lot.y0, d, (lot.x0, lot.x1)) };
    for _ in 0..12 {
        let c = from + ROOM + rng.below((long - 2 * ROOM) as usize) as i32;
        // (Not where it would end in a door.)
        let in_door = |x: i32, y: i32| doors.iter().any(|(a, b, along_x)| if *along_x { y == *b && (*a - 1..=*a + DOOR).contains(&x) } else { x == *a && (*b - 1..=*b + DOOR).contains(&y) });
        let ends = [other.0 - 1, other.1].map(|e| if upright { (c, e) } else { (e, c) });
        if ends.iter().any(|(x, y)| in_door(*x, *y)) {
            continue;
        }
        let gap = other.0 + 2 + rng.below((other.1 - other.0 - DOOR - 3) as usize) as i32;
        doors.push(if upright { (c, gap, false) } else { (gap, c, true) });
        let halves = if upright { [Lot { x1: c, ..lot }, Lot { x0: c + 1, ..lot }] } else { [Lot { y1: c, ..lot }, Lot { y0: c + 1, ..lot }] };
        halves.into_iter().for_each(|half| cut(half, rng, rooms, doors));
        return;
    }
    rooms.push(lot);
}

fn middle(lot: Lot) -> Vec2 {
    lot.middle()
}

impl Place {
    /// Builds one into the strip from `x0` on. The last try has no furniture that could be in the way.
    pub(crate) fn build_house(&mut self, x0: i32) {
        for n in 0..=TRIES {
            let (props, spots) = (self.props.len(), self.spots.len());
            if self.try_house(x0, Rng::new(self.seed ^ 0x40e5e ^ n << 40), n < TRIES) {
                return;
            }
            if n < TRIES {
                self.props.truncate(props);
                self.spots.truncate(spots);
            }
        }
    }

    fn try_house(&mut self, x0: i32, mut rng: Rng, furnished: bool) -> bool {
        let rng = &mut rng;
        self.fill(Lot { x0, y0: 0, x1: x0 + STRIP, y1: STRIP }, Tile::Wall);
        let size = [WIDE, DEEP].map(|(least, most)| least + rng.below((most - least + 1) as usize) as i32);
        let lot = Lot { x0: x0 + 3, y0: 3, x1: x0 + 3 + size[0], y1: 3 + size[1] };
        let (mut lots, mut plans) = (Vec::new(), Vec::new());
        cut(Lot { x0: lot.x0 + 1, y0: lot.y0 + 1, x1: lot.x1 - 1, y1: lot.y1 - 1 }, rng, &mut lots, &mut plans);
        lots.iter().for_each(|l| self.fill(*l, Tile::Floor));
        let inside = |lots: &[Lot], x: i32, y: i32| lots.iter().position(|l| x >= l.x0 && x < l.x1 && y >= l.y0 && y < l.y1);
        // A few more doors, so that there is a way around.
        let mut more = 0;
        for _ in 0..60 {
            let l = lots[rng.below(lots.len())];
            let along_x = rng.chance(0.5);
            let (x, y) = if along_x { (l.x0 + 2 + rng.below((l.x1 - l.x0 - DOOR - 3) as usize) as i32, l.y1) } else { (l.x1, l.y0 + 2 + rng.below((l.y1 - l.y0 - DOOR - 3) as usize) as i32) };
            // (The same room behind all of it, and a little to each side.)
            let beyond: Vec<_> = (-1..=DOOR).map(|i| if along_x { inside(&lots, x + i, y + 1) } else { inside(&lots, x + 1, y + i) }).collect();
            let apart = plans.iter().all(|(a, b, _)| (a - x).abs().max((b - y).abs()) > 8);
            if more < MORE_DOORS && beyond[0].is_some() && beyond.iter().all(|b| *b == beyond[0]) && apart {
                plans.push((x, y, along_x));
                more += 1;
            }
        }
        let tiles = |(x, y, along_x): Plan| (0..DOOR).map(move |i| if along_x { (x + i, y) } else { (x, y + i) });
        plans.iter().flat_map(|p| tiles(*p)).for_each(|(x, y)| self.set(x, y, Tile::Floor));
        let side = self.side;
        let doors: Vec<Hinged> = plans.iter().map(|p| {
            let all: Vec<_> = tiles(*p).collect();
            Hinged { tiles: std::array::from_fn(|i| (all[i].1 * side + all[i].0) as usize), at: Vec2::new(all[1].0 as f32 + 0.5, all[1].1 as f32 + 0.5) * TILE, along_x: p.2 }
        }).collect();
        // The front door: in the wall at the bottom, into whichever room is there.
        let low: Vec<usize> = (0..lots.len()).filter(|i| lots[*i].y1 == lot.y1 - 1).collect();
        let hall = low[rng.below(low.len())];
        lots.swap(0, hall);
        let front = Vec2::new(((lots[0].x0 + lots[0].x1) / 2) as f32 + 0.5, lot.y1 as f32 - 0.5) * TILE;
        let entry = front - Vec2::Y * 1.25;
        // The hostage is behind as many doors as can be.
        let behind = |d: &Hinged, far: f32| inside(&lots, ((d.at.x + d.through().x * far) / TILE).floor() as i32, ((d.at.y + d.through().y * far) / TILE).floor() as i32);
        let mut hops = vec![usize::MAX; lots.len()];
        hops[0] = 0;
        for _ in 0..lots.len() {
            for d in &doors {
                if let (Some(a), Some(b)) = (behind(d, -TILE), behind(d, TILE)) {
                    hops[a] = hops[a].min(hops[b].saturating_add(1));
                    hops[b] = hops[b].min(hops[a].saturating_add(1));
                }
            }
        }
        let cell = (1..lots.len()).max_by_key(|i| (hops[*i], middle(lots[*i]).distance(front) as u32)).unwrap_or(0);
        if cell == 0 || lots.len() < 5 {
            return false;
        }
        // (One kitchen is enough; what is missing is a bedroom.)
        let mut uses = vec![Use::Living, Use::Kitchen, Use::Bedroom, Use::Study, Use::Laundry, Use::Store, Use::Bedroom, Use::Living, Use::Bedroom, Use::Study];
        shuffle(&mut uses[3..], rng);
        let mut uses = uses.into_iter();
        let rooms: Vec<Room> = lots.iter().enumerate().map(|(i, l)| Room { lot: *l, what: if i == 0 { Use::Hall } else if i == cell { Use::Store } else { uses.next().unwrap_or(Use::Bedroom) } }).collect();
        // The hostage sits with their back to the wall that is farthest from any door.
        let l = lots[cell];
        let seats = [Vec2::new(l.middle().x, l.y0 as f32 * TILE + 0.8), Vec2::new(l.middle().x, l.y1 as f32 * TILE - 0.8), Vec2::new(l.x0 as f32 * TILE + 0.8, l.middle().y), Vec2::new(l.x1 as f32 * TILE - 0.8, l.middle().y)];
        let far = |p: &Vec2| doors.iter().map(|d| d.at.distance(*p)).fold(f32::INFINITY, f32::min);
        let hostage = seats.into_iter().max_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or_default();
        self.house = House { lot, rooms: rooms.clone(), doors, front, entry, hostage, cell };
        if furnished {
            rooms.iter().for_each(|r| self.furnish_room(*r, rng));
        }
        self.is_whole()
    }

    /// Along the walls, and something in the middle where there is room for it.
    fn furnish_room(&mut self, room: Room, rng: &mut Rng) {
        let (walls, mid, many): (&[Kind], Option<Kind>, usize) = match room.what {
            Use::Hall => (&[Kind::Plant, Kind::Bench, Kind::Books], None, 3),
            Use::Living => (&[Kind::Sofa, Kind::Books, Kind::Plant, Kind::Sofa], Some(Kind::Table), 5),
            Use::Kitchen => (&[Kind::Counter, Kind::Fridge, Kind::Counter, Kind::Shelf], Some(Kind::Table), 5),
            Use::Bedroom => (&[Kind::Bed, Kind::Desk, Kind::Books, Kind::Plant, Kind::Rack], None, 4),
            Use::Study => (&[Kind::Desk, Kind::Books, Kind::Safe, Kind::Books, Kind::GunCase], Some(Kind::PoolTable), 5),
            Use::Laundry => (&[Kind::Washer, Kind::Washer, Kind::Shelf, Kind::Rack], None, 5),
            Use::Store => (&[Kind::Crate, Kind::Workbench, Kind::Shelf, Kind::Crate], None, 4),
        };
        let l = room.lot;
        let (w, d) = (l.x1 - l.x0, l.y1 - l.y0);
        let house = self.house.clone();
        // (Doors open into clear space, and nobody sits in a shelf.)
        let free = |x: i32, y: i32, w: i32, d: i32| {
            let (low, high) = (Vec2::new(x as f32, y as f32) * TILE, Vec2::new((x + w) as f32, (y + d) as f32) * TILE);
            let gap = |p: Vec2| p.distance(p.clamp(low, high));
            let ways = house.doors.iter().flat_map(|d| [d.at, d.at + d.through() * TILE * CLEAR as f32 * 0.5, d.at - d.through() * TILE * CLEAR as f32 * 0.5]);
            ways.chain([house.entry, house.front]).all(|p| gap(p) > 0.95) && gap(house.hostage) > 1.1
        };
        if let Some(kind) = mid.filter(|_| w >= 13 && d >= 13) {
            let (a, b) = kind.size();
            let (x, y) = (l.x0 + (w - a) / 2, l.y0 + (d - b) / 2);
            if free(x, y, a, b) {
                self.stand_in(l, kind, x, y, 0, rng);
            }
        }
        let mut kinds = walls.iter().cycle();
        let mut done = 0;
        for _ in 0..50 {
            if done == many {
                break;
            }
            let Some(kind) = kinds.next().copied() else { break };
            // Its back to one of the four walls.
            let side = rng.below(4);
            let (a, b) = kind.size();
            let (long, deep) = if side.is_multiple_of(2) { (a, b) } else { (b, a) };
            if long > w - 2 || deep > d - 2 {
                continue;
            }
            let (x, y) = match side {
                0 => (l.x0 + rng.below((w - long) as usize) as i32, l.y1 - deep),
                1 => (l.x1 - long, l.y0 + rng.below((d - deep) as usize) as i32),
                2 => (l.x0 + rng.below((w - long) as usize) as i32, l.y0),
                _ => (l.x0, l.y0 + rng.below((d - deep) as usize) as i32),
            };
            if free(x, y, long, deep) && self.stand_in(l, kind, x, y, side, rng) {
                done += 1;
            }
        }
    }

    /// Whether one gets from the front door through every other one, and to the hostage.
    fn is_whole(&self) -> bool {
        let seen = self.flood(&[self.house.entry]);
        let there = |at: Vec2| seen[self.index(at)];
        let h = &self.house;
        there(h.entry) && h.doors.iter().all(|d| there(d.at)) && h.rooms.iter().all(|r| self.stand_in_room(r, &mut Rng::new(5)).is_some_and(there)) && [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].iter().any(|d| there(h.hostage + *d * 1.1))
    }
    /// Somewhere in that room where somebody fits.
    pub fn stand_in_room(&self, room: &Room, rng: &mut Rng) -> Option<Vec2> {
        let l = room.lot;
        (0..60).map(|_| Vec2::new(rng.range(l.x0 as f32 + 1.0, l.x1 as f32 - 1.0), rng.range(l.y0 as f32 + 1.0, l.y1 as f32 - 1.0)) * TILE).find(|p| self.fits_there(*p) && p.distance(self.house.hostage) > 1.0)
    }

    /// Whether that is in the house, and not in the city.
    pub fn in_house(&self, at: Vec2) -> bool {
        self.house.lot.holds(at)
    }
    pub(crate) fn close_the_house(&mut self) {
        let doors = self.house.doors.clone();
        for i in doors.iter().flat_map(|d| d.tiles) {
            self.set_index(i, Tile::Shut);
        }
        doors.iter().flat_map(|d| d.tiles).for_each(|i| self.fit_around(i));
    }
    pub fn is_shut(&self, door: usize) -> bool {
        self.house.doors.get(door).is_some_and(|d| self.at(d.at) == Tile::Shut)
    }
    /// The shut door within reach, with nothing between.
    pub fn door_at_hand(&self, at: Vec2, metres: f32) -> Option<usize> {
        let doors = &self.house.doors;
        let free = |i: &usize| doors[*i].at.distance(at) < metres && self.is_shut(*i) && self.ray(at, doors[*i].at, Tile::stops_eyes).is_some_and(|(_, tile)| doors[*i].tiles.contains(&tile));
        (0..doors.len()).filter(free).min_by(|a, b| doors[*a].at.distance(at).total_cmp(&doors[*b].at.distance(at)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_house_can_be_cleared() {
        let (mut least, mut most, mut bare) = (99, 0, 0);
        for seed in 0..60 {
            let p = Place::new(seed);
            let h = &p.house;
            (least, most) = (least.min(h.rooms.len()), most.max(h.rooms.len()));
            bare += !p.props.iter().any(|q| p.in_house(q.at)) as u32;
            assert!(p.is_shut(0) && h.doors.len() + 1 >= h.rooms.len() && p.in_house(h.entry) && p.in_house(h.hostage), "seed {seed}");
            // All doors shut: nobody gets out of the hall, nor sees the hostage. And never into the city.
            let seen = p.flood(&[h.entry]);
            assert!(!seen[p.index(h.rooms[h.cell].lot.middle())] && !p.sees(h.entry, h.hostage), "seed {seed}");
            let mut open = Place::new(seed);
            for d in h.doors.clone() {
                assert!(open.shatter(d.tiles[2]) && d.tiles.iter().all(|t| !open.at(open.middle_of(*t)).stops_feet()) && !open.shatter(d.tiles[0]));
            }
            assert!(open.is_whole() && !open.flood(&[h.entry])[p.index(p.starts[0])], "seed {seed}");
        }
        assert!(least >= 5 && (8..=16).contains(&most) && bare == 0, "{least} to {most} rooms, {bare} of them bare");
    }

    #[test]
    fn the_same_seed_is_the_same_house() {
        let (a, b, c) = (Place::new(5), Place::new(5), Place::of(5, true));
        assert!(a.house.hostage == b.house.hostage && a.house.doors.len() == b.house.doors.len() && a.house.rooms.len() == c.house.rooms.len());
    }
}
