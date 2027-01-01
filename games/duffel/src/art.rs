//! How everything looks: furniture, cars, houses, people and guns, each put together from simple
//! shapes. Nearly everything is seen from above, so what matters is its top. Only the house with the
//! hostage is seen from within.

use crate::{
    cars::{self, Make},
    house::Use,
    items::{GUNS, gun},
    land::{self, Survey},
    place::{Building, Find, Kind, Place, Prop, TILE, Tile, Trade, WALL_HIGH},
    quarter::Quarter,
};
use oz_arcade::{
    easel::{Surface, around},
    prelude::*,
};
use oz_core::rng::Rng;
use std::f32::consts::PI;

const WOOD: Vec3 = Vec3::new(0.30, 0.17, 0.09);
/// The walls of the vault.
const FORT: Vec3 = Vec3::new(0.17, 0.20, 0.25);
const DARK: Vec3 = Vec3::new(0.045, 0.045, 0.055);
const STEEL: Vec3 = Vec3::new(0.32, 0.34, 0.37);
const PAPER: Vec3 = Vec3::new(0.62, 0.60, 0.55);
/// What a pavement is higher than the road.
pub const KERB: f32 = 0.10;
/// What is on shelves.
const GOODS: [Vec3; 8] = [Vec3::new(0.36, 0.075, 0.055), Vec3::new(0.50, 0.31, 0.085), Vec3::new(0.10, 0.18, 0.30), Vec3::new(0.11, 0.24, 0.12), Vec3::new(0.50, 0.46, 0.38), Vec3::new(0.21, 0.10, 0.17), Vec3::new(0.10, 0.23, 0.24), Vec3::new(0.38, 0.19, 0.16)];
/// What cars are painted: mostly silver, white, black and dull, as cars are.
const CARS: [Vec3; 8] = [Vec3::new(0.095, 0.008, 0.007), Vec3::new(0.006, 0.014, 0.034), Vec3::new(0.120, 0.123, 0.127), Vec3::new(0.005, 0.005, 0.006), Vec3::new(0.008, 0.024, 0.016), Vec3::new(0.038, 0.041, 0.046), Vec3::new(0.235, 0.230, 0.215), Vec3::new(0.060, 0.047, 0.032)];

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
pub fn up(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

// ---- The ground and the walls -------------------------------------------------------------------

/// Tiles wide: a piece of the city, so that what is not in view is not drawn.
const PIECE: i32 = 40;

/// Tiles of one kind next to each other as few rectangles.
fn merged(place: &Place, x0: i32, y0: i32, is: impl Fn(i32, i32) -> bool) -> Vec<(i32, i32, i32, i32)> {
    let (x1, y1) = ((x0 + PIECE).min(place.side), (y0 + PIECE).min(place.side));
    let mut done = vec![false; (PIECE * PIECE) as usize];
    let at = |x: i32, y: i32| ((y - y0) * PIECE + x - x0) as usize;
    let mut out = Vec::new();
    for y in y0..y1 {
        for x in x0..x1 {
            if done[at(x, y)] || !is(x, y) {
                continue;
            }
            let mut w = 1;
            while x + w < x1 && !done[at(x + w, y)] && is(x + w, y) {
                w += 1;
            }
            let mut h = 1;
            while y + h < y1 && (x..x + w).all(|x| !done[at(x, y + h)] && is(x, y + h)) {
                h += 1;
            }
            for (x, y) in (y..y + h).flat_map(|y| (x..x + w).map(move |x| (x, y))) {
                done[at(x, y)] = true;
            }
            out.push((x, y, w, h));
        }
    }
    out
}

/// What the ground under a tile is: what stands on it hides that, so its neighbours say.
fn ground(place: &Place, x: i32, y: i32) -> Tile {
    let t = place.tile(x, y);
    if !matches!(t, Tile::Low | Tile::Cover | Tile::Glass) {
        return t;
    }
    for r in 1..12 {
        for (dx, dy) in [(r, 0), (-r, 0), (0, r), (0, -r)] {
            let near = place.tile(x + dx, y + dy);
            if !near.stops_feet() {
                return near;
            }
        }
    }
    Tile::Walk
}

fn floor_of(trade: Trade) -> (Surface, Vec3) {
    match trade {
        Trade::Coffee | Trade::Books => (Surface::Planks, v(0.34, 0.20, 0.11)),
        Trade::Bar => (Surface::Planks, v(0.17, 0.09, 0.06)),
        Trade::Diner => (Surface::Tiles, v(0.55, 0.42, 0.36)),
        Trade::Grocery | Trade::Laundry => (Surface::Lino, v(0.46, 0.48, 0.46)),
        Trade::Pharmacy => (Surface::Tiles, v(0.44, 0.55, 0.50)),
        Trade::Clothes => (Surface::Planks, v(0.45, 0.34, 0.27)),
        Trade::Electronics => (Surface::Lino, v(0.15, 0.17, 0.22)),
        Trade::Bank => (Surface::Marble, v(0.48, 0.44, 0.38)),
        Trade::Arcade => (Surface::Fabric, v(0.13, 0.06, 0.20)),
        Trade::Flat => (Surface::Planks, v(0.38, 0.26, 0.17)),
        Trade::Office => (Surface::Fabric, v(0.20, 0.24, 0.28)),
        Trade::Guns => (Surface::Planks, v(0.24, 0.19, 0.14)),
        Trade::Vault => (Surface::Marble, v(0.26, 0.29, 0.34)),
        Trade::Garage | Trade::Storage | Trade::Tower => (Surface::Concrete, v(0.27, 0.27, 0.27)),
    }
}

/// All that never moves; and the trees, which are put there by who draws the rest.
pub fn city(easel: &mut Easel, place: &Place) -> Vec<land::Tree> {
    easel.clear();
    let mut rng = Rng::new(place.seed);
    let bricks = place.quarter.walls();
    // (Cobbles in the old town, slabs at the docks; and greener where it is greener.)
    let (road, road_tint) = match place.quarter {
        Quarter::OldTown => (Surface::Cobble, v(0.215, 0.185, 0.160)),
        Quarter::Docks => (Surface::Asphalt, v(0.165, 0.168, 0.168)),
        _ => (Surface::Asphalt, v(0.125, 0.124, 0.126)),
    };
    let walk = match place.quarter {
        Quarter::OldTown => v(0.31, 0.265, 0.215),
        Quarter::Docks => v(0.225, 0.23, 0.23),
        Quarter::Market => v(0.33, 0.285, 0.255),
        _ => v(0.285, 0.278, 0.268),
    };
    let turf = v(0.17, 0.20, 0.07);
    // Which building a tile belongs to, once for all.
    let mut whose = vec![u16::MAX; (place.side * place.side) as usize];
    for (i, b) in place.buildings.iter().enumerate() {
        for y in b.lot.y0..b.lot.y1 {
            for x in b.lot.x0..b.lot.x1 {
                whose[(y * place.side + x) as usize] = i as u16;
            }
        }
    }
    let whose = |x: i32, y: i32| whose[(y * place.side + x) as usize];
    land::shapes(easel, place.quarter);
    let survey = Survey::new(place, |x, y| (whose(x, y) == u16::MAX).then(|| ground(place, x, y)));
    easel.land = Some(land::land(place, &survey));
    let trees = land::scatter(easel, place, &survey, KERB);
    kerbs(easel, place, &survey, walk);
    let metre = |x: i32, y: i32, w: i32, h: i32| (Vec2::new(x as f32 + w as f32 * 0.5, y as f32 + h as f32 * 0.5) * TILE, Vec2::new(w as f32, h as f32) * TILE);
    for y0 in (0..place.side).step_by(PIECE as usize) {
        for x0 in (0..place.side).step_by(PIECE as usize) {
            let mut s = Sculpt::still();
            for (kind, surface, tint, high) in [
                (Tile::Road, road, road_tint, 0.0),
                (Tile::Walk, Surface::Tiles, walk, KERB),
                (Tile::Alley, Surface::Asphalt, v(0.160, 0.153, 0.144), 0.04),
                (Tile::Grass, Surface::Turf, turf, KERB),
                (Tile::Square, Surface::Cobble, v(0.33, 0.29, 0.26), KERB),
            ] {
                s.of(surface);
                for (x, y, w, h) in merged(place, x0, y0, |x, y| whose(x, y) == u16::MAX && ground(place, x, y) == kind) {
                    let (c, size) = metre(x, y, w, h);
                    s.block(up(c, high - 0.2), up(size, 0.4), tint);
                }
            }
            for (i, b) in place.buildings.iter().enumerate().filter(|(_, b)| b.lot.x1 > x0 && b.lot.y1 > y0 && b.lot.x0 < x0 + PIECE && b.lot.y0 < y0 + PIECE) {
                let (surface, tint) = floor_of(b.trade);
                s.of(surface);
                for (x, y, w, h) in merged(place, x0, y0, |x, y| whose(x, y) == i as u16) {
                    let (c, size) = metre(x, y, w, h);
                    s.block(up(c, KERB - 0.2), up(size, 0.4), tint);
                }
                if b.trade == Trade::Tower {
                    continue;
                }
                let vault = b.trade == Trade::Vault;
                let tint = if vault { FORT } else { bricks[b.dice as usize % bricks.len()] };
                let kinds = if vault { [Surface::Panel; 4] } else { [Surface::Brick, Surface::Plaster, Surface::Concrete, Surface::Brick] };
                for (x, y, w, h) in merged(place, x0, y0, |x, y| whose(x, y) == i as u16 && place.tile(x, y) == Tile::Wall) {
                    let (c, size) = metre(x, y, w, h);
                    s.of(kinds[b.dice as usize / 8 % 4]).block(up(c, WALL_HIGH * 0.5), up(size, WALL_HIGH), tint);
                    // What one sees of a wall from above.
                    s.of(Surface::Concrete).block(up(c, WALL_HIGH + 0.03), up(size, 0.06), v(0.056, 0.053, 0.048));
                }
                for (x, y, w, h) in merged(place, x0, y0, |x, y| whose(x, y) == i as u16 && place.tile(x, y) == Tile::Glass) {
                    let (c, size) = metre(x, y, w, h);
                    let thin = Vec2::new(if w > h { size.x } else { 0.22 }, if w > h { 0.22 } else { size.y });
                    s.of(Surface::Chipped).block(up(c, 0.25), up(thin, 0.5), tint * 0.7).block(up(c, WALL_HIGH - 0.12), up(thin, 0.24), v(0.05, 0.05, 0.055));
                }
            }
            // The barricade around it all.
            for (x, y, w, h) in merged(place, x0, y0, |x, y| whose(x, y) == u16::MAX && place.tile(x, y) == Tile::Wall && place.is_drawn(x, y)) {
                let (c, size) = metre(x, y, w, h);
                s.of(Surface::Concrete).block(up(c, 1.1), up(size, 2.2), v(0.25, 0.25, 0.26));
                s.of(Surface::Corroded).block(up(c, 2.25), up(size * 0.96, 0.1), v(0.150, 0.095, 0.016));
            }
            s.plain();
            easel.build(s);
        }
    }
    beyond(easel, place, &mut rng);
    // Lines on the roads, worn by wheels.
    let mut s = Sculpt::still();
    s.of(Surface::Chipped);
    let paint = v(0.44, 0.43, 0.38);
    let is_road = |p: Vec2| place.at(p) == Tile::Road;
    let zebra = v(0.46, 0.455, 0.43);
    for (n, c) in place.crossings.iter().enumerate() {
        for dir in [Vec2::X, Vec2::Y] {
            let side = Vec2::new(-dir.y, dir.x).abs();
            // Dashes to the next crossing.
            for i in 0..22 {
                let p = *c + dir * (8.0 + i as f32 * 2.6);
                let next = place.crossings.iter().any(|o| o != c && (*o - *c).normalize_or_zero().dot(dir) > 0.99 && o.distance(p) < 8.0);
                if next {
                    break;
                }
                if is_road(p) && place.exits.iter().all(|e| e.at.distance(p) > 6.0) {
                    s.block(up(p, 0.006), up(dir * 1.3 + side * 0.13, 0.012), paint);
                }
            }
            for way in [-1.0, 1.0] {
                let from = *c + dir * way * 5.4;
                if !is_road(from) || n.is_multiple_of(5) {
                    continue;
                }
                for k in -3..=3 {
                    s.block(up(from + side * k as f32 * 1.05, 0.006), up(dir * 1.7 + side * 0.52, 0.012), zebra);
                }
            }
        }
        // Manholes.
        s.metal(Surface::Tread).rod(up(*c + Vec2::new(1.9, -1.2), -0.02), up(*c + Vec2::new(1.9, -1.2), 0.012), 0.42, 0.42, v(0.16, 0.15, 0.14)).of(Surface::Chipped);
    }
    easel.build(s);
    // What stands around, by where it is.
    let (mut pieces, mut cars): (std::collections::BTreeMap<(i32, i32), Sculpt>, std::collections::BTreeMap<(i32, i32), Sculpt>) = Default::default();
    for p in place.props.iter().filter(|p| !place.in_house(p.at)) {
        let key = ((p.at.x / 24.0) as i32, (p.at.y / 24.0) as i32);
        // (Cars are washed now and then, and lamps are painted: no moss on them.)
        let s = if matches!(p.kind, Kind::Car | Kind::StreetLamp) { cars.entry(key).or_default() } else { pieces.entry(key).or_insert_with(Sculpt::still) };
        prop(s, place, p);
    }
    for b in &place.buildings {
        let key = ((b.door.x / 24.0) as i32, (b.door.y / 24.0) as i32);
        front(pieces.entry(key).or_insert_with(Sculpt::still), b, &mut rng);
    }
    pieces.into_values().chain(cars.into_values()).for_each(|s| easel.build(s));
    trees
}

/// The stones along every pavement.
fn kerbs(easel: &mut Easel, place: &Place, survey: &Survey, walk: Vec3) {
    const WIDE_METRES: f32 = 0.16;
    const JOINT_METRES: f32 = 0.014;
    let mut pieces: std::collections::BTreeMap<(i32, i32), Sculpt> = Default::default();
    let mut rng = Rng::new(place.seed ^ 0x6b65);
    let meets = |x: i32, y: i32, out: IVec2| matches!(survey.ground(x, y), Some(Tile::Walk | Tile::Grass | Tile::Square)) && survey.ground(x + out.x, y + out.y) == Some(Tile::Road);
    for out in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
        let side = IVec2::new(out.y.abs(), out.x.abs());
        for y in 1..place.side - 1 {
            for x in 1..place.side - 1 {
                // (Two tiles make one stone, where there are two.)
                let (along, next) = (x * side.x + y * side.y, IVec2::new(x, y) + side);
                let before = IVec2::new(x, y) - side;
                let pair = if along % 2 == 0 { meets(next.x, next.y, out) } else { meets(before.x, before.y, out) };
                if !meets(x, y, out) || pair && along % 2 != 0 {
                    continue;
                }
                let long = if pair { TILE * 2.0 } else { TILE };
                let (o, s) = (out.as_vec2(), side.as_vec2());
                let at = Vec2::new(x as f32, y as f32) * TILE + s * long * 0.5 + (o + o.abs()) * 0.5 * TILE - o * WIDE_METRES * 0.5;
                let size = s * (long - JOINT_METRES) + o.abs() * WIDE_METRES;
                let high = KERB + 0.018 + rng.range(-0.006, 0.006);
                pieces.entry((x / PIECE, y / PIECE)).or_insert_with(Sculpt::still).of(Surface::Stone).block(up(at, high * 0.5 - 0.05), up(size, high + 0.1), walk * rng.range(1.15, 1.45));
            }
        }
    }
    pieces.into_values().for_each(|s| easel.build(s));
}

/// How thick the frame around a door of the house is, and how high it is open.
const FRAME_METRES: f32 = 0.07;
pub const DOORWAY_HIGH: f32 = 2.25;
/// What the floor and the walls of each kind of room are made of.
fn walls_of(what: Use) -> (Surface, Vec3, Surface, Vec3) {
    match what {
        Use::Hall => (Surface::Planks, v(0.20, 0.115, 0.06), Surface::Paper, v(0.30, 0.20, 0.13)),
        Use::Living => (Surface::Planks, v(0.24, 0.14, 0.075), Surface::Paper, v(0.16, 0.24, 0.20)),
        Use::Kitchen => (Surface::Tiles, v(0.34, 0.33, 0.30), Surface::Enamel, v(0.42, 0.40, 0.33)),
        Use::Bedroom => (Surface::Fabric, v(0.16, 0.10, 0.11), Surface::Paper, v(0.28, 0.20, 0.25)),
        Use::Study => (Surface::Grain, v(0.17, 0.09, 0.05), Surface::Paper, v(0.10, 0.17, 0.13)),
        Use::Laundry => (Surface::Lino, v(0.26, 0.30, 0.31), Surface::Plaster, v(0.33, 0.36, 0.36)),
        Use::Store => (Surface::Concrete, v(0.19, 0.18, 0.17), Surface::Plaster, v(0.25, 0.23, 0.20)),
    }
}
/// The light in there.
pub fn light_of(what: Use) -> Vec3 {
    match what {
        Use::Kitchen | Use::Laundry => v(0.80, 0.93, 1.0),
        Use::Store => v(1.0, 0.52, 0.30),
        _ => v(1.0, 0.74, 0.45),
    }
}
/// Whether the lamp of that room of the house is as good as gone. (Never in the hall.)
pub fn is_dim(room: usize) -> bool {
    room % 3 == 2
}
/// Where the lamps of a room hang: one, or two where it is long.
pub fn lamps_of(lot: crate::place::Lot) -> Vec<Vec2> {
    const LONG_METRES: f32 = 9.0;
    let (c, size) = (lot.middle(), lot.size());
    let along = if size.x > size.y { Vec2::X * size.x } else { Vec2::Y * size.y };
    if size.max_element() > LONG_METRES { vec![c - along * 0.25, c + along * 0.25] } else { vec![c] }
}

/// The house, as one sees it from within. It stands alone: nothing of the city is there meanwhile.
pub fn house(easel: &mut Easel, place: &Place) {
    easel.clear();
    let h = &place.house;
    let mut rng = Rng::new(place.seed ^ 0x40);
    for (i, room) in h.rooms.iter().enumerate() {
        let mut s = Sculpt::new();
        let (floor, floor_tint, wall, wall_tint) = walls_of(room.what);
        let (c, size) = (room.lot.middle(), room.lot.size());
        // (A little under the walls, so that no gap shows at the doors.)
        s.of(floor).block(up(c, KERB - 0.1), up(size + Vec2::splat(TILE), 0.2), floor_tint);
        s.of(Surface::Plaster).block(up(c, WALL_HIGH + 0.05), up(size + Vec2::splat(TILE), 0.1), v(0.24, 0.23, 0.21));
        // Each of the four walls, in pieces between the doors: paper, a skirting board, a rail under the ceiling.
        for (inward, long, off) in [(Vec2::Y, size.x, size.y), (Vec2::NEG_Y, size.x, size.y), (Vec2::X, size.y, size.x), (Vec2::NEG_X, size.y, size.x)] {
            let along = inward.perp().abs();
            let mid = c - inward * off * 0.5;
            let mut gaps: Vec<f32> = h.doors.iter().filter(|d| (d.at - mid).dot(inward).abs() < TILE && (d.at - mid).dot(along).abs() < long * 0.5).map(|d| (d.at - mid).dot(along)).collect();
            gaps.sort_by(f32::total_cmp);
            let half = crate::house::DOOR as f32 * TILE * 0.5;
            let mut from = -long * 0.5;
            let edges: Vec<(f32, f32)> = gaps.iter().map(|g| (g - half, g + half)).chain([(long * 0.5, 0.0)]).collect();
            for (to, next) in edges {
                // (Over a door the paper goes on.)
                if next > to {
                    let at = mid + along * (to + next) * 0.5;
                    s.of(wall).block(up(at, (DOORWAY_HIGH + WALL_HIGH) * 0.5), up(along * (next - to) + inward.abs() * 0.04, WALL_HIGH - DOORWAY_HIGH), wall_tint);
                    s.of(Surface::Grain).block(up(at + inward * 0.015, WALL_HIGH - 0.05), up(along * (next - to) + inward.abs() * 0.07, 0.10), WOOD * 0.55);
                }
                let (at, wide) = (mid + along * (from + to) * 0.5, to - from);
                if wide > 0.02 {
                    let mut slab = |low: f32, high: f32, thick: f32, surface: Surface, tint: Vec3| {
                        s.of(surface).block(up(at + inward * (thick * 0.5 - 0.01), (low + high) * 0.5), up(along * wide + inward.abs() * (thick + 0.02), high - low), tint);
                    };
                    slab(KERB, WALL_HIGH, 0.02, wall, wall_tint);
                    slab(KERB, KERB + 0.16, 0.05, Surface::Grain, WOOD * 0.55);
                    slab(WALL_HIGH - 0.10, WALL_HIGH, 0.05, Surface::Grain, WOOD * 0.55);
                    if matches!(room.what, Use::Hall | Use::Study | Use::Living) {
                        slab(KERB + 0.95, KERB + 1.02, 0.04, Surface::Grain, WOOD * 0.7);
                    }
                }
                from = next;
            }
            // Something to look at.
            let hung = mid + along * rng.range(-0.3, 0.3) * long;
            let free = gaps.iter().all(|g| ((hung - mid).dot(along) - g).abs() > 1.6);
            if free && !matches!(room.what, Use::Store | Use::Laundry) {
                let (w, t) = (rng.range(0.5, 1.0), rng.range(0.4, 0.7));
                let at = |out: f32| up(hung + inward * out, 1.75);
                s.of(Surface::Grain).block(at(0.03), up(along * (w + 0.1) + inward.abs() * 0.05, t + 0.1), WOOD * 0.4);
                s.of(Surface::Paper).block(at(0.05), up(along * w + inward.abs() * 0.03, t), GOODS[rng.below(GOODS.len())] * 0.35);
                s.block(at(0.06) - Vec3::Y * t * 0.2, up(along * w + inward.abs() * 0.02, t * 0.5), GOODS[rng.below(GOODS.len())] * 0.25);
            }
        }
        if matches!(room.what, Use::Living | Use::Study | Use::Bedroom) {
            let hue = GOODS[rng.below(GOODS.len())] * 0.28;
            s.of(Surface::Fabric).block(up(c, KERB + 0.006), up(size * 0.55, 0.014), hue).block(up(c, KERB + 0.010), up(size * 0.49, 0.014), hue * 1.7 + 0.01);
        }
        // Its lamps, each on a cord.
        for at in lamps_of(room.lot) {
            s.of(Surface::Grime).rod(up(at, WALL_HIGH), up(at, WALL_HIGH - 0.22), 0.012, 0.012, DARK).rod(up(at, WALL_HIGH - 0.30), up(at, WALL_HIGH - 0.20), 0.20, 0.06, DARK * 2.0);
            s.glow(if is_dim(i) { 1.2 } else { 6.0 }).ball(up(at, WALL_HIGH - 0.32), Vec3::splat(0.07), light_of(room.what)).plain();
        }
        s.plain();
        easel.build(s);
    }
    // Around every door a frame, and the wall above it.
    let mut s = Sculpt::new();
    let half = crate::house::DOOR as f32 * TILE * 0.5;
    for d in &h.doors {
        let (through, along) = (d.through(), d.through().perp().abs());
        s.of(Surface::Plaster).block(up(d.at, (DOORWAY_HIGH + WALL_HIGH) * 0.5 + 0.03), up(along * half * 2.0 + through * (TILE - 0.02), WALL_HIGH - DOORWAY_HIGH + 0.06), v(0.27, 0.24, 0.20));
        s.of(Surface::Grain);
        for side in [-1.0, 1.0] {
            s.block(up(d.at + along * side * (half - FRAME_METRES * 0.5), DOORWAY_HIGH * 0.5), up(along * FRAME_METRES + through * (TILE + 0.12), DOORWAY_HIGH), WOOD * 0.6);
        }
        s.block(up(d.at, DOORWAY_HIGH), up(along * half * 2.0 + through * (TILE + 0.12), 0.09), WOOD * 0.6);
    }
    // The front door, with the last of the evening behind its little window.
    s.of(Surface::Grain).block(up(h.front - Vec2::Y * 0.27, KERB + 1.08), v(1.15, 2.16, 0.08), v(0.05, 0.13, 0.10)).block(up(h.front - Vec2::Y * 0.26, KERB + 1.1), v(1.39, 2.32, 0.06), WOOD * 0.5);
    s.glow(1.6).block(up(h.front - Vec2::Y * 0.32, 1.85), v(0.5, 0.34, 0.02), v(0.9, 0.42, 0.30)).plain();
    s.metal(Surface::Panel).ball(up(h.front + Vec2::new(0.42, -0.35), 1.12), Vec3::splat(0.045), v(0.7, 0.5, 0.2)).plain();
    easel.build(s);
    let mut s = Sculpt::new();
    place.props.iter().filter(|p| place.in_house(p.at)).for_each(|p| prop(&mut s, place, p));
    easel.build(s);
}

/// The rest of the town, behind the barricade: dark, but for some windows. To the south it stays
/// low, since that is where one looks from.
fn beyond(easel: &mut Easel, place: &Place, rng: &mut Rng) {
    const STREET_METRES: f32 = 5.0;
    const DEEP_METRES: f32 = 16.0;
    let all = place.town_metres();
    if let Some(a) = &place.approach {
        let long = place.metres() - all;
        let mut s = Sculpt::still();
        s.of(Surface::Turf).block(v(a.gate.x, -0.28, a.gate.y + long * 0.5 + 12.0), v(90.0, 0.4, long + 24.0), v(0.055, 0.075, 0.045));
        for _ in 0..70 {
            let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
            let r = rng.range(0.8, 2.0);
            s.ball(v(a.gate.x + side * rng.range(16.0, 30.0), r * 0.4, a.gate.y + rng.range(26.0, long + 8.0)), v(r, r * 0.8, r), v(0.05, 0.10, 0.045));
        }
        // Over the gate: whose it is.
        s.metal(Surface::Chipped);
        for x in [-4.6, 4.6] {
            s.block(v(a.gate.x + x, 2.4, a.gate.y - 0.7), v(0.5, 4.8, 0.5), STEEL);
        }
        s.plain().glow(2.2).block(v(a.gate.x, 4.7, a.gate.y - 0.7), v(9.4, 0.35, 0.4), crate::scene::GANGS[crate::city::ruler(place.seed) as usize]).plain();
        easel.build(s);
    }
    for (out, side) in [(Vec2::NEG_Y, Vec2::X), (Vec2::Y, Vec2::X), (Vec2::NEG_X, Vec2::Y), (Vec2::X, Vec2::Y)] {
        let edge = Vec2::splat(all * 0.5) + out * all * 0.5;
        let mut s = Sculpt::still();
        s.of(Surface::Asphalt).block(up(edge + out * 30.0, -0.35), up(side.abs() * (all + 120.0) + out.abs() * 60.0, 0.4), v(0.06, 0.06, 0.075));
        easel.build(s);
        let mut u = -all * 0.5 - 14.0;
        while u < all * 0.5 + 14.0 {
            let wide = rng.range(10.0, 17.0);
            let high = if out == Vec2::Y { rng.range(1.6, 2.6) } else { rng.range(4.5, 9.0) };
            // (The road in goes through here.)
            if out == Vec2::Y && place.approach.as_ref().is_some_and(|a| (edge.x + u + wide * 0.5 - a.gate.x).abs() < wide * 0.5 + 14.0) {
                u += wide;
                continue;
            }
            let c = edge + out * (STREET_METRES + DEEP_METRES * 0.5) + side * (u + wide * 0.5);
            let bricks = place.quarter.walls();
            let tint = bricks[rng.below(bricks.len())] * 0.7;
            let mut s = Sculpt::still();
            let size = side.abs() * (wide - 1.6) + out.abs() * DEEP_METRES;
            s.of(Surface::Panel).block(up(c, high * 0.5), up(size, high), tint);
            s.of(Surface::Concrete).block(up(c, high + 0.1), up(size + Vec2::splat(0.4), 0.2), v(0.12, 0.115, 0.13));
            s.of(Surface::Panel).block(up(c + out * 3.0, high + 0.6), v(2.2, 1.0, 1.6), STEEL * 0.6);
            if high > 4.0 {
                for i in 0..(wide / 2.4) as i32 {
                    let p = c - out * (DEEP_METRES * 0.5 + 0.02) + side * (i as f32 * 2.2 - wide * 0.5 + 2.0);
                    if rng.chance(0.45) { s.glow(rng.range(0.6, 1.5)) } else { s.plain() };
                    s.block(up(p, high - 2.0), up((side * 1.1 + out * 0.06).abs(), 1.3), v(0.9, 0.62, 0.33) * 0.8);
                }
            }
            easel.build(s);
            u += wide;
        }
    }
}

/// Its sign, an awning, and the light that falls out of the door.
fn front(s: &mut Sculpt, b: &Building, rng: &mut Rng) {
    let light = b.trade.light();
    if b.trade == Trade::Tower {
        return;
    }
    let side = Vec2::new(-b.front.y, b.front.x);
    let yaw = b.front.x.atan2(b.front.y);
    s.at = Transform::from_translation(up(b.door, 0.0)).with_rotation(Quat::from_rotation_y(yaw));
    // (+Z is out into the street.)
    if b.trade == Trade::Vault {
        // No awning, no offers: a sign, and red lamps.
        s.of(Surface::Panel).block(v(0.0, 2.75, 0.30), v(6.0, 0.8, 0.35), DARK).glow(3.0).block(v(0.0, 3.20, 0.34), v(6.0, 0.05, 0.12), light);
        for x in [-2.6, 2.6] {
            s.glow(4.0).block(v(x, 2.1, 0.22), v(0.14, 0.5, 0.1), v(1.0, 0.10, 0.05)).plain().of(Surface::Concrete).block(v(x, 0.45, 1.6), v(0.5, 0.9, 0.5), v(0.5, 0.36, 0.05));
        }
        s.plain();
        s.at = Transform::IDENTITY;
        return;
    }
    s.of(Surface::Fabric);
    let stripes = !b.dice.is_multiple_of(3);
    for i in 0..8 {
        let tint = if stripes && i % 2 == 0 { PAPER } else { light * 0.32 };
        s.block_at(Transform::from_xyz(-1.75 + i as f32 * 0.5, 2.42, 0.62).with_rotation(Quat::from_rotation_x(0.28)), v(0.5, 0.05, 1.05), tint);
    }
    s.of(Surface::Chipped).block(v(0.0, 2.92, 0.32), v(4.4, 0.62, 0.16), DARK);
    s.glow(3.2).block(v(0.0, 3.25, 0.34), v(4.3, 0.05, 0.10), light).block(v(0.0, 2.60, 0.42), v(4.3, 0.04, 0.05), light);
    s.plain().of(Surface::Fabric).block(v(0.0, KERB + 0.01, 0.75), v(1.7, 0.03, 0.95), light * 0.16);
    s.plain();
    s.at = Transform::IDENTITY;
    s.pool(up(b.door + b.front * 1.6, KERB + 0.02), Vec3::Y, up(b.front * 3.4, 0.0), 3.4, light * 0.20);
    if rng.chance(0.5) {
        // A board with today's offer.
        let at = b.door + b.front * 1.6 + side * 1.9;
        s.block_at(Transform::from_translation(up(at, 0.45)).with_rotation(Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-0.2)), v(0.55, 0.8, 0.05), DARK);
    }
}

/// The roof of a building, in its middle, on the ground.
pub fn roof(b: &Building, quarter: Quarter) -> Sculpt {
    let mut s = Sculpt::still();
    let mut rng = Rng::new(b.dice as u64);
    let size = b.lot.size();
    let bricks = quarter.walls();
    let tint = if b.trade == Trade::Vault { FORT } else { bricks[b.dice as usize % bricks.len()] };
    let top = b.high + 0.08;
    if b.trade == Trade::Tower {
        s.of(Surface::Panel).block(v(0.0, b.high * 0.5, 0.0), up(size, b.high), tint * 0.8);
        // Windows, some of them lit.
        s.plain();
        for (out, long, deep) in [(Vec2::Y, size.x, size.y), (Vec2::NEG_Y, size.x, size.y), (Vec2::X, size.y, size.x), (Vec2::NEG_X, size.y, size.x)] {
            let side = Vec2::new(-out.y, out.x);
            let mut u = -long * 0.5 + 1.2;
            while u < long * 0.5 - 1.0 {
                for high in [1.6, 4.0, 6.4] {
                    if high + 0.8 < b.high {
                        let c = out * (deep * 0.5 + 0.01) + side * u;
                        // A frame, a sill, and glass set back in it; in some somebody is still at work.
                        s.of(Surface::Concrete).block(up(c, high), up((side * 1.26 + out * 0.10).abs(), 1.56), tint * 0.45);
                        s.block(up(c + out * 0.05, high - 0.80), up((side * 1.34 + out * 0.20).abs(), 0.07), tint * 0.9 + Vec3::splat(0.05));
                        let pane = up(c + out * 0.045, high);
                        if rng.chance(0.28) {
                            s.glow(rng.range(0.35, 0.8)).block(pane, up((side * 1.08 + out * 0.04).abs(), 1.38), v(0.95, 0.66, 0.36));
                        } else {
                            s.wet(Surface::Plain).block(pane, up((side * 1.08 + out * 0.04).abs(), 1.38), v(0.022, 0.030, 0.038));
                        }
                        s.plain().block(up(c + out * 0.075, high), up((side * 0.05 + out * 0.03).abs(), 1.38), DARK).block(up(c + out * 0.075, high + 0.25), up((side * 1.08 + out * 0.03).abs(), 0.05), DARK);
                    }
                }
                u += 2.1;
            }
        }
    }
    let gravel = v(0.13, 0.125, 0.135) * rng.range(0.85, 1.35);
    s.of([Surface::Concrete, Surface::Asphalt, Surface::Sheet][b.dice as usize / 64 % 3]).block(v(0.0, top, 0.0), v(size.x, 0.16, size.y), gravel);
    s.of(Surface::Concrete);
    let edge = tint * 0.55 + Vec3::splat(0.07);
    for way in [-1.0, 1.0] {
        s.block(v(0.0, top + 0.25, way * (size.y * 0.5 - 0.15)), v(size.x, 0.5, 0.3), edge);
        s.block(v(way * (size.x * 0.5 - 0.15), top + 0.25, 0.0), v(0.3, 0.5, size.y), edge);
    }
    // Coping stones on the edge, each a little different, and a ledge under it.
    let stone = edge * 0.6 + Vec3::splat(0.17);
    for (out, long, deep) in [(Vec2::Y, size.x, size.y), (Vec2::NEG_Y, size.x, size.y), (Vec2::X, size.y, size.x), (Vec2::NEG_X, size.y, size.x)] {
        let side = Vec2::new(-out.y, out.x);
        let many = (long / 1.1).round().max(1.0);
        let each = long / many;
        for i in 0..many as i32 {
            let c = side * ((i as f32 + 0.5) * each - long * 0.5) + out * (deep * 0.5 - 0.15);
            s.of(Surface::Stone).block(up(c, top + 0.53 + rng.range(-0.006, 0.006)), up((side * (each - 0.015) + out * 0.40).abs(), 0.09), stone * rng.range(0.85, 1.12));
        }
        s.block(up(out * (deep * 0.5 + 0.05), top - 0.10), up((side * (long + 0.2) + out * 0.10).abs(), 0.14), stone * 0.8);
        // Gravel and leaves gather behind it; water runs to one corner.
        s.of(Surface::Scree).block(up(out * (deep * 0.5 - 0.48), top + 0.087), up((side * (long - 0.7) + out * 0.42).abs(), 0.03), v(0.20, 0.19, 0.175));
    }
    for _ in 0..3 {
        let c = Vec2::new(rng.range(-0.38, 0.38) * size.x, rng.range(-0.38, 0.38) * size.y);
        // Patches of new felt, and a pipe to let the air out.
        s.of(Surface::Asphalt).block_at(Transform::from_translation(up(c, top + 0.088)).with_rotation(Quat::from_rotation_y(rng.range(-0.1, 0.1))), v(rng.range(1.0, 2.4), 0.022, rng.range(0.9, 1.6)), gravel * 0.7);
        let c = c + Vec2::new(1.5, -0.7);
        s.metal(Surface::Corroded).rod(up(c, top + 0.05), up(c, top + 0.55), 0.07, 0.07, STEEL * 0.7).rod(up(c, top + 0.55), up(c, top + 0.62), 0.13, 0.05, STEEL * 0.7);
    }
    let place = |rng: &mut Rng, room: f32| Vec2::new(rng.range(-0.5, 0.5) * (size.x - room), rng.range(-0.5, 0.5) * (size.y - room));
    // Machines that hum on every roof.
    for _ in 0..2 + rng.below(3) {
        let c = place(&mut rng, 4.0);
        let base = up(c, top + 0.08);
        match rng.below(4) {
            0 => {
                s.of(Surface::Panel).block(base + v(0.0, 0.45, 0.0), v(1.7, 0.9, 1.3), STEEL * 0.8);
                s.of(Surface::Grime).rod(base + v(0.0, 0.90, 0.0), base + v(0.0, 0.95, 0.0), 0.5, 0.5, DARK);
                for (_, d) in around(5) {
                    s.block_at(Transform::from_translation(base + v(0.0, 0.97, 0.0) + d * 0.22).with_rotation(Quat::from_rotation_y(d.x.atan2(d.z))), v(0.12, 0.02, 0.42), STEEL);
                }
            }
            1 => {
                s.of(Surface::Sheet).rod(base, base + v(0.0, 0.7, 0.0), 0.22, 0.22, STEEL).ball(base + v(0.0, 0.8, 0.0), v(0.32, 0.18, 0.32), STEEL * 0.8);
            }
            2 => {
                // A window to the sky.
                s.of(Surface::Chipped).block(base + v(0.0, 0.12, 0.0), v(2.4, 0.3, 1.5), DARK);
                s.glow(0.9).block(base + v(0.0, 0.29, 0.0), v(2.1, 0.03, 1.2), b.trade.light() * 0.5);
            }
            _ => {
                s.of(Surface::Planks).rod(base + v(0.0, 0.5, 0.0), base + v(0.0, 1.7, 0.0), 0.9, 0.9, WOOD * 0.7);
                s.of(Surface::Sheet).rod(base + v(0.0, 1.7, 0.0), base + v(0.0, 2.1, 0.0), 1.0, 0.05, STEEL * 0.6);
            }
        }
    }
    s.of(Surface::Sheet).block(v(size.x * 0.22, top + 0.16, 0.0), v(0.22, 0.2, size.y * 0.7), STEEL * 0.6);
    s
}

// ---- What stands around -------------------------------------------------------------------------

fn prop(s: &mut Sculpt, place: &Place, p: &Prop) {
    let mut rng = Rng::new(p.dice as u64 + 1);
    let inside = place.building(p.at);
    let base = if matches!(ground(place, (p.at.x / TILE) as i32, (p.at.y / TILE) as i32), Tile::Road) { 0.0 } else { KERB };
    let light = inside.map_or(place.quarter.lamp(), |b| place.buildings[b].trade.light());
    s.at = Transform::from_translation(up(p.at, base)).with_rotation(Quat::from_rotation_y(p.yaw));
    let any = |rng: &mut Rng| GOODS[rng.below(GOODS.len())];
    match p.kind {
        Kind::Counter => {
            s.of(Surface::Grain).block(v(0.0, 0.5, 0.0), v(2.0, 1.0, 0.75), WOOD * 0.8);
            s.of(Surface::Marble).block(v(0.0, 1.03, 0.0), v(2.02, 0.07, 0.95), PAPER * 0.75);
            for _ in 0..3 {
                let c = v(rng.range(-0.8, 0.8), 1.07, rng.range(-0.25, 0.25));
                s.of(Surface::Enamel).rod(c, c + v(0.0, 0.12, 0.0), 0.045, 0.055, if rng.chance(0.5) { PAPER } else { any(&mut rng) });
            }
        }
        Kind::Register => {
            s.of(Surface::Panel).block(v(0.0, 1.17, 0.0), v(0.42, 0.24, 0.42), DARK).glow(1.6).block(v(0.0, 1.36, 0.1), v(0.34, 0.16, 0.03), v(0.3, 0.9, 0.5));
        }
        Kind::Table => {
            s.of(Surface::Grain).rod(v(0.0, 0.72, 0.0), v(0.0, 0.77, 0.0), 0.52, 0.52, WOOD).rod(v(0.0, 0.0, 0.0), v(0.0, 0.72, 0.0), 0.06, 0.05, DARK);
            for (i, (a, d)) in around(3 + rng.below(2)).enumerate() {
                let c = Vec3::Y * 0.44 + Quat::from_rotation_y(0.5) * d * 0.82;
                s.of(Surface::Fabric).block_at(Transform::from_translation(c).with_rotation(Quat::from_rotation_y(a + 0.5)), v(0.38, 0.06, 0.38), any(&mut rng) * 0.55);
                if i < 2 {
                    s.of(Surface::Enamel).rod(v(0.0, 0.78, 0.0) + d * 0.3, v(0.0, 0.86, 0.0) + d * 0.3, 0.05, 0.06, PAPER);
                }
            }
        }
        Kind::Booth => {
            for z in [-0.58, 0.58] {
                s.of(Surface::Fabric).block(v(0.0, 0.42, z), v(1.8, 0.16, 0.42), light * 0.35).block(v(0.0, 0.75, z * 1.28), v(1.8, 0.8, 0.12), light * 0.28);
            }
            s.of(Surface::Enamel).block(v(0.0, 0.76, 0.0), v(1.5, 0.06, 0.6), PAPER);
            s.rod(v(0.3, 0.79, 0.1), v(0.3, 0.80, 0.1), 0.16, 0.16, Vec3::splat(0.8)).rod(v(-0.4, 0.79, 0.0), v(-0.4, 0.98, 0.0), 0.04, 0.03, any(&mut rng));
        }
        Kind::Shelf | Kind::Books => {
            let books = p.kind == Kind::Books;
            s.of(if books { Surface::Grain } else { Surface::Sheet });
            let frame = if books { WOOD * 0.6 } else { STEEL * 0.7 };
            s.block(v(0.0, 0.85, 0.0), v(3.0, 1.7, 0.06), frame);
            for y in [0.15, 0.62, 1.09, 1.55] {
                s.block(v(0.0, y, 0.0), v(3.0, 0.05, 0.9), frame);
                // From above only the upper ones are seen.
                if y > 0.6 || place.in_house(p.at) {
                    let mut x = -1.42;
                    let mut tint = any(&mut rng);
                    while x < 1.38 {
                        let w = if books { rng.range(0.05, 0.10) } else { rng.range(0.14, 0.26) };
                        if books || rng.chance(0.3) {
                            tint = any(&mut rng);
                        }
                        for z in [-0.24, 0.24] {
                            if rng.chance(0.86) {
                                let (high, tint) = (rng.range(0.2, 0.32), tint * rng.range(0.55, 1.0));
                                s.of(Surface::Paper).block(v(x + w * 0.5, y + 0.025 + high * 0.5, z), v(w * 0.9, high, 0.34), tint);
                                if !books {
                                    // (A box has a lid that closes in the middle, and a label.)
                                    let top = y + 0.025 + high;
                                    s.block(v(x + w * 0.5, top + 0.003, z), v(w * 0.9, 0.006, 0.05), tint * 0.45 + PAPER * 0.25).block(v(x + w * 0.5, top - high * 0.5, z + z.signum() * 0.172), v(w * 0.55, high * 0.4, 0.006), PAPER * 0.7);
                                }
                            }
                        }
                        x += w;
                    }
                    s.of(if books { Surface::Grain } else { Surface::Sheet });
                }
            }
        }
        Kind::Fridge => {
            let steel = Vec3::splat(0.30);
            s.of(Surface::Enamel).block(v(0.0, 1.0, -0.42), v(2.0, 2.0, 0.16), steel).block(v(0.0, 1.95, -0.08), v(2.0, 0.12, 0.84), steel).block(v(0.0, 0.10, -0.08), v(2.0, 0.20, 0.84), steel * 0.5);
            for x in [-0.97, 0.0, 0.97] {
                s.block(v(x, 1.0, -0.06), v(0.06, 1.78, 0.78), steel);
            }
            // Bottles and cans in cold light.
            for y in [0.24, 0.66, 1.08, 1.48] {
                s.metal(Surface::Grime).block(v(0.0, y, -0.06), v(1.9, 0.02, 0.66), STEEL).plain();
                let mut tint = any(&mut rng);
                for i in 0..18 {
                    if i % 3 == 0 {
                        tint = any(&mut rng);
                    }
                    let (at, high) = (v(-0.87 + i as f32 * 0.1024, y + 0.01, 0.16), if y > 1.0 { 0.24 } else { 0.30 });
                    if i != 8 && i != 9 && rng.chance(0.88) {
                        s.wet(Surface::Plain).block(at + Vec3::Y * high * 0.35, v(0.072, high * 0.7, 0.072), tint * 0.8).block(at + Vec3::Y * high * 0.84, v(0.03, high * 0.3, 0.03), tint * 0.5).plain();
                    }
                }
            }
            s.glow(2.4).block(v(-0.49, 1.875, 0.24), v(0.84, 0.03, 0.04), v(0.80, 0.92, 1.0)).block(v(0.49, 1.875, 0.24), v(0.84, 0.03, 0.04), v(0.80, 0.92, 1.0)).plain();
            s.pool(v(0.0, 0.03, 1.0), Vec3::Y, Vec3::Z * 1.2, 1.5, v(0.5, 0.75, 1.0) * 0.16);
            for x in [-0.08, 0.08] {
                s.metal(Surface::Grime).block(v(x, 1.0, 0.36), v(0.025, 0.7, 0.03), STEEL).plain();
            }
        }
        Kind::Rack => {
            s.metal(Surface::Grime).rod(v(-0.95, 1.45, 0.0), v(0.95, 1.45, 0.0), 0.025, 0.025, STEEL);
            for x in [-0.95, 0.95] {
                s.rod(v(x, 0.0, 0.0), v(x, 1.45, 0.0), 0.025, 0.025, STEEL);
            }
            let tint = any(&mut rng);
            for i in 0..11 {
                s.of(Surface::Fabric).block(v(-0.8 + i as f32 * 0.16, 1.02, 0.0), v(0.07, 0.8, 0.55), if i % 3 == 0 { any(&mut rng) } else { tint } * rng.range(0.6, 1.0));
            }
        }
        Kind::Display => {
            s.of(Surface::Grain).block(v(0.0, 0.42, 0.0), v(2.0, 0.84, 0.95), DARK * 1.6);
            let glass = v(0.35, 0.5, 0.6);
            for i in 0..3 {
                let x = -0.62 + i as f32 * 0.62;
                if place.buildings.get(inside.unwrap_or(0)).is_some_and(|b| b.trade == Trade::Guns) {
                    s.metal(Surface::Grime).block(v(x, 0.88, 0.0), v(0.09, 0.05, 0.6), DARK).block(v(x + 0.04, 0.88, 0.2), v(0.18, 0.05, 0.08), DARK);
                } else {
                    s.of(Surface::Panel).block(v(x, 1.05, -0.1), v(0.5, 0.36, 0.05), DARK).glow(1.3).block(v(x, 1.05, -0.07), v(0.45, 0.31, 0.01), any(&mut rng)).block_at(Transform::from_xyz(x, 0.87, 0.24), v(0.3, 0.02, 0.2), glass * 0.3);
                }
                s.plain();
            }
        }
        Kind::GunCase => {
            s.of(Surface::Panel).block(v(0.0, 0.95, -0.2), v(2.0, 1.9, 0.5), v(0.10, 0.12, 0.10)).glow(0.8).block(v(0.0, 1.88, 0.02), v(1.8, 0.04, 0.05), place.quarter.lamp());
            for i in 0..6 {
                s.metal(Surface::Grime).block(v(-0.75 + i as f32 * 0.3, 1.0, 0.1), v(0.07, 1.3, 0.09), DARK * 0.8);
            }
        }
        Kind::Desk => {
            s.of(Surface::Grain).block(v(0.0, 0.72, 0.0), v(2.0, 0.06, 0.95), WOOD);
            for x in [-0.9, 0.9] {
                s.block(v(x, 0.36, 0.0), v(0.08, 0.7, 0.85), WOOD * 0.7);
            }
            s.of(Surface::Panel).block(v(0.1, 1.02, -0.1), v(0.75, 0.44, 0.05), DARK).glow(1.2).block(v(0.1, 1.02, -0.13), v(0.68, 0.37, 0.01), v(0.3, 0.55, 0.9));
            s.of(Surface::Paper).block_at(Transform::from_xyz(-0.6, 0.76, 0.1).with_rotation(Quat::from_rotation_y(0.3)), v(0.3, 0.02, 0.4), PAPER);
            s.of(Surface::Fabric).block(v(0.1, 0.48, -0.75), v(0.5, 0.08, 0.45), DARK * 1.5);
        }
        Kind::Washer => {
            s.of(Surface::Enamel).block(v(0.0, 0.5, 0.0), v(0.95, 1.0, 0.95), Vec3::splat(0.62)).ring(v(0.0, 0.52, 0.48), Vec3::Z, 0.27, 0.05, STEEL).glow(0.6).ball(v(0.0, 0.52, 0.44), v(0.25, 0.25, 0.07), v(0.2, 0.5, 0.7));
            s.of(Surface::Enamel).block(v(0.0, 1.02, -0.25), v(0.9, 0.06, 0.3), v(0.18, 0.35, 0.45));
        }
        Kind::Cabinet => {
            let hue = GOODS[p.dice as usize % GOODS.len()];
            s.of(Surface::Panel).block(v(0.0, 0.5, 0.0), v(0.8, 1.0, 0.85), hue * 0.5).block(v(0.0, 1.35, -0.2), v(0.8, 0.8, 0.45), hue * 0.5);
            s.glow(2.0).block_at(Transform::from_xyz(0.0, 1.32, 0.05).with_rotation(Quat::from_rotation_x(-0.35)), v(0.62, 0.5, 0.02), hue + v(0.05, 0.1, 0.25)).block(v(0.0, 1.77, -0.15), v(0.7, 0.03, 0.4), hue * 1.6);
        }
        Kind::PoolTable => {
            s.of(Surface::Grain).block(v(0.0, 0.66, 0.0), v(2.4, 0.3, 1.4), WOOD * 0.6).of(Surface::Fabric).block(v(0.0, 0.82, 0.0), v(2.1, 0.02, 1.1), v(0.03, 0.28, 0.13));
            for _ in 0..9 {
                s.of(Surface::Enamel).gem(v(rng.range(-0.9, 0.9), 0.87, rng.range(-0.45, 0.45)), Vec3::splat(0.05), any(&mut rng));
            }
        }
        Kind::Sofa => {
            let hue = any(&mut rng) * 0.45;
            s.of(Surface::Fabric).block(v(0.0, 0.28, 0.05), v(1.95, 0.4, 0.8), hue).block(v(0.0, 0.6, -0.36), v(1.95, 0.6, 0.22), hue * 0.85);
            for x in [-0.9, 0.9] {
                s.block(v(x, 0.42, 0.05), v(0.18, 0.5, 0.8), hue * 0.85);
            }
        }
        Kind::Bed => {
            s.of(Surface::Grain).block(v(0.0, 0.2, 0.0), v(2.4, 0.3, 1.45), WOOD).of(Surface::Fabric).block(v(0.0, 0.42, 0.0), v(2.3, 0.2, 1.4), PAPER).block(v(0.35, 0.47, 0.0), v(1.6, 0.16, 1.44), any(&mut rng) * 0.5).block(v(-0.9, 0.56, 0.0), v(0.4, 0.12, 0.9), Vec3::splat(0.75));
        }
        Kind::Crate => {
            let tint = [WOOD * 1.2, v(0.16, 0.20, 0.13), v(0.10, 0.17, 0.26)][p.dice as usize % 3];
            s.of(Surface::Planks).block(v(0.0, 0.6, 0.0), v(1.35, 1.2, 1.35), tint);
            for (x, z) in [(-0.62, 0.0), (0.62, 0.0)] {
                s.block(v(x, 1.22, z), v(0.14, 0.06, 1.4), tint * 0.6);
            }
            if rng.chance(0.4) {
                s.block_at(Transform::from_xyz(0.1, 1.55, 0.0).with_rotation(Quat::from_rotation_y(0.4)), v(0.8, 0.6, 0.8), tint * 1.2);
            }
        }
        Kind::Strongbox => {
            s.metal(Surface::Panel).block(v(0.0, 0.7, 0.0), v(1.45, 1.4, 0.95), v(0.34, 0.27, 0.12)).ring(v(0.0, 0.8, 0.50), Vec3::Z, 0.24, 0.04, v(0.8, 0.62, 0.2)).plain();
            s.glow(3.0).block(v(0.0, 1.42, 0.3), v(1.2, 0.03, 0.06), v(1.0, 0.72, 0.2)).block(v(0.0, 1.42, -0.3), v(1.2, 0.03, 0.06), v(1.0, 0.72, 0.2)).plain();
        }
        Kind::Safe => {
            s.metal(Surface::Grime).block(v(0.0, 0.6, 0.0), v(0.95, 1.2, 0.9), v(0.10, 0.11, 0.13)).ring(v(0.0, 0.7, 0.48), Vec3::Z, 0.16, 0.03, v(0.6, 0.45, 0.15)).glow(2.0).block(v(0.3, 1.0, 0.46), v(0.08, 0.04, 0.02), v(1.0, 0.2, 0.1)).plain();
        }
        Kind::CashMachine => {
            s.of(Surface::Panel).block(v(0.0, 0.85, -0.1), v(0.92, 1.7, 0.7), v(0.10, 0.20, 0.34)).block(v(0.0, 0.95, 0.3), v(0.8, 0.10, 0.25), STEEL);
            s.glow(2.6).block(v(0.0, 1.30, 0.26), v(0.60, 0.42, 0.02), v(0.15, 0.85, 0.75)).block(v(0.0, 1.71, -0.1), v(0.80, 0.03, 0.5), v(0.15, 0.85, 0.75)).block(v(0.22, 1.01, 0.32), v(0.2, 0.02, 0.06), v(0.3, 1.0, 0.4)).plain();
        }
        Kind::Workbench => {
            s.of(Surface::Planks).block(v(0.0, 0.85, 0.0), v(2.0, 0.1, 0.9), WOOD).of(Surface::Panel).block(v(-0.6, 0.45, 0.0), v(0.7, 0.75, 0.8), v(0.35, 0.05, 0.04));
            for _ in 0..5 {
                let at = Transform::from_xyz(rng.range(-0.8, 0.8), 0.93, rng.range(-0.3, 0.3)).with_rotation(Quat::from_rotation_y(rng.range(0.0, PI)));
                s.metal(Surface::Grime).block_at(at, v(0.06, 0.05, 0.35), STEEL);
            }
        }
        Kind::Plant => {
            s.of(Surface::Adobe).rod(v(0.0, 0.0, 0.0), v(0.0, 0.4, 0.0), 0.18, 0.25, v(0.40, 0.18, 0.10)).of(Surface::Foliage);
            for (_, d) in around(6) {
                s.gem(v(0.0, 0.85, 0.0) + d * 0.24, v(0.26, 0.42, 0.26), v(0.06, 0.24, 0.07) * rng.range(0.7, 1.4));
            }
        }
        Kind::Car => cars::car(s, Make::of(p.dice / 8), CARS[p.dice as usize % CARS.len()]),
        Kind::Van => {}
        Kind::Dumpster => {
            s.of(Surface::Corroded).block(v(0.0, 0.62, 0.0), v(1.9, 1.05, 0.9), v(0.05, 0.20, 0.14));
            s.of(Surface::Sheet).block_at(Transform::from_xyz(-0.47, 1.2, 0.0).with_rotation(Quat::from_rotation_x(0.08)), v(0.9, 0.06, 0.95), DARK * 1.5).block_at(Transform::from_xyz(0.47, 1.3, -0.1).with_rotation(Quat::from_rotation_x(-0.25)), v(0.9, 0.06, 0.95), DARK * 1.5);
        }
        Kind::Container => {
            let tint = [v(0.42, 0.10, 0.05), v(0.05, 0.18, 0.32), v(0.10, 0.26, 0.14), v(0.50, 0.33, 0.06)][p.dice as usize % 4];
            s.of(Surface::Sheet).block(v(0.0, 1.3, 0.0), v(6.0, 2.6, 2.4), tint);
            for x in [-2.95, 2.95] {
                s.of(Surface::Corroded).block(v(x, 1.3, 0.0), v(0.14, 2.66, 2.48), tint * 0.6);
            }
        }
        // (All that grows is in `land.rs`.)
        Kind::Tree => {}
        Kind::StreetLamp => {
            // (Its arm reaches over the road.)
            s.metal(Surface::Grime).rod(Vec3::ZERO, v(0.0, 4.2, 0.0), 0.07, 0.05, DARK).rod(v(0.0, 4.2, 0.0), v(0.0, 4.35, -1.1), 0.04, 0.04, DARK);
            s.block(v(0.0, 4.36, -1.2), v(0.26, 0.10, 0.6), DARK).glow(9.0).block(v(0.0, 4.29, -1.2), v(0.2, 0.03, 0.5), place.quarter.lamp()).plain();
            s.shaft(v(0.0, 4.2, -1.2), v(0.0, 0.2, -1.2), 0.15, 2.3, place.quarter.lamp() * 0.022);
            s.pool(v(0.0, 0.03 - base, -1.6), Vec3::Y, Vec3::X * 4.2, 4.2, place.quarter.lamp() * 0.22);
        }
        Kind::Bench => {
            for i in 0..3 {
                s.of(Surface::Planks).block(v(0.0, 0.45, -0.16 + i as f32 * 0.16), v(1.9, 0.05, 0.13), WOOD);
            }
            for x in [-0.8, 0.8] {
                s.of(Surface::Grime).block(v(x, 0.22, 0.0), v(0.07, 0.44, 0.42), DARK);
            }
        }
        Kind::Bin => {
            s.of(Surface::Sheet).rod(Vec3::ZERO, v(0.0, 0.85, 0.0), 0.2, 0.24, v(0.08, 0.15, 0.11)).rod(v(0.0, 0.85, 0.0), v(0.0, 0.9, 0.0), 0.26, 0.24, DARK);
        }
        Kind::Hydrant => {
            s.of(Surface::Chipped).rod(Vec3::ZERO, v(0.0, 0.55, 0.0), 0.13, 0.12, v(0.6, 0.06, 0.03)).ball(v(0.0, 0.58, 0.0), v(0.15, 0.13, 0.15), v(0.6, 0.06, 0.03)).rod(v(-0.24, 0.38, 0.0), v(0.24, 0.38, 0.0), 0.06, 0.06, v(0.6, 0.45, 0.1));
        }
        Kind::Kiosk => {
            let hue = GOODS[p.dice as usize % GOODS.len()];
            s.of(Surface::Planks).block(v(0.0, 0.55, 0.0), v(2.4, 1.1, 1.6), WOOD).of(Surface::Fabric);
            for i in 0..7 {
                s.block_at(Transform::from_xyz(-1.26 + i as f32 * 0.42, 2.35, 0.1).with_rotation(Quat::from_rotation_x(0.14)), v(0.42, 0.05, 2.4), if i % 2 == 0 { PAPER } else { hue });
            }
            for (x, z) in [(-1.15, -0.9), (1.15, -0.9), (-1.15, 1.1), (1.15, 1.1)] {
                s.of(Surface::Grain).rod(v(x, 0.0, z), v(x, 2.3, z), 0.04, 0.04, WOOD * 0.6);
            }
            s.glow(3.0).ball(v(0.0, 2.1, 0.9), Vec3::splat(0.10), place.quarter.lamp()).plain();
            s.pool(v(0.0, 0.02, 1.4), Vec3::Y, Vec3::X * 2.6, 2.2, place.quarter.lamp() * 0.25);
        }
        Kind::BusStop => {
            s.of(Surface::Panel).block(v(0.0, 2.3, 0.0), v(3.5, 0.08, 1.4), STEEL * 0.6).block(v(0.0, 0.45, 0.2), v(2.4, 0.06, 0.4), STEEL);
            for x in [-1.6, 1.6] {
                s.of(Surface::Grime).rod(v(x, 0.0, 0.4), v(x, 2.3, 0.4), 0.04, 0.04, DARK);
            }
            s.glow(1.6).block(v(1.7, 1.2, 0.0), v(0.06, 1.6, 0.9), v(0.3, 0.6, 0.9)).plain();
            s.pool(v(0.0, 0.02, 0.0), Vec3::Y, Vec3::X * 2.6, 2.0, v(0.3, 0.6, 0.9) * 0.2);
        }
        Kind::Fountain => {
            s.of(Surface::Stone).ring(v(0.0, 0.25, 0.0), Vec3::Y, 2.1, 0.22, PAPER * 0.7).rod(v(0.0, 0.0, 0.0), v(0.0, 1.1, 0.0), 0.45, 0.25, PAPER * 0.7).rod(v(0.0, 1.05, 0.0), v(0.0, 1.2, 0.0), 0.5, 0.9, PAPER * 0.7);
            s.wet(Surface::Ice).rod(v(0.0, 0.18, 0.0), v(0.0, 0.22, 0.0), 2.05, 2.05, v(0.05, 0.16, 0.20)).plain();
        }
    }
    s.plain();
    s.at = Transform::IDENTITY;
}

// ---- What moves -------------------------------------------------------------------------------------

/// How high the gun is held.
pub const GUN_HIGH: f32 = 1.16;

/// Rings one above the other, for what stands: how high, half as wide, half as deep, and how far forward each is.
fn tower(cuts: &[(f32, f32, f32, f32)], square: f32) -> Vec<Vec<Vec3>> {
    const AROUND: usize = 20;
    cuts.iter().map(|(y, wide, deep, ahead)| (0..AROUND).map(|i| {
        let p = cars::rounded(-(i as f32) / AROUND as f32 * PI * 2.0, square);
        v(p.x * wide, *y, p.y * deep + ahead)
    }).collect()).collect()
}

/// Everything that is asked for by name, frame by frame. +Z is ahead.
pub fn shapes(easel: &mut Easel) {
    crate::hideout::shapes(easel);
    let mut add = |name: &str, make: &dyn Fn(&mut Sculpt)| {
        let mut s = Sculpt::new();
        make(&mut s);
        easel.shape(name, s);
    };
    let white = Vec3::ONE;
    add("ball", &|s| { s.ball(Vec3::ZERO, Vec3::ONE, white); });
    add("cube", &|s| { s.block(Vec3::ZERO, Vec3::ONE, white); });
    // (What one wears is white here and dyed where it is put.)
    add("torso", &|s| {
        // A jacket: its hem stands off, it is taken in at the waist, and the shoulders slope.
        const CUTS: [(f32, f32, f32, f32); 11] = [(0.70, 0.176, 0.128, 0.0), (0.72, 0.190, 0.140, 0.0), (0.84, 0.182, 0.134, 0.0), (0.97, 0.172, 0.124, 0.002), (1.10, 0.192, 0.134, 0.006), (1.21, 0.214, 0.140, 0.006), (1.30, 0.222, 0.130, 0.0), (1.36, 0.196, 0.112, -0.004), (1.41, 0.120, 0.090, -0.004), (1.45, 0.080, 0.078, 0.0), (1.48, 0.074, 0.072, 0.006)];
        s.of(Surface::Fabric).loft(&tower(&CUTS, 2.7), |p| {
            // (Darker in its folds and under the arms.)
            let fold = (p.y * 46.0 + p.x * 21.0).sin() * (p.y * 17.0 - p.z * 30.0).sin();
            white * (0.86 + 0.10 * fold) * (0.72 + 0.28 * ((p.y - 0.70) / 0.55).clamp(0.0, 1.0))
        });
        // A zip, a collar, two pockets.
        s.block(v(0.0, 1.06, 0.137), v(0.014, 0.66, 0.012), white * 0.25).ring(v(0.0, 1.455, 0.0), Vec3::Y, 0.080, 0.020, white * 0.75);
        for x in [-0.10, 0.10] {
            s.block(v(x, 0.84, 0.128), v(0.085, 0.010, 0.014), white * 0.35);
        }
    });
    add("vest", &|s| {
        let (cloth, pouch) = (v(0.055, 0.060, 0.055), v(0.080, 0.082, 0.070));
        const CUTS: [(f32, f32, f32, f32); 6] = [(0.90, 0.192, 0.150, 0.004), (0.93, 0.202, 0.160, 0.004), (1.10, 0.212, 0.164, 0.006), (1.25, 0.206, 0.160, 0.006), (1.32, 0.160, 0.142, 0.0), (1.335, 0.150, 0.130, 0.0)];
        s.of(Surface::Fabric).loft(&tower(&CUTS, 3.4), |p| cloth * (0.85 + 0.15 * (p.y * 60.0).sin().signum()));
        for x in [-0.115, 0.0, 0.115] {
            s.block(v(x, 1.00, 0.180), v(0.085, 0.14, 0.05), pouch).block(v(x, 1.06, 0.183), v(0.089, 0.045, 0.056), pouch * 0.7);
        }
        s.block(v(0.0, 1.14, -0.172), v(0.24, 0.20, 0.05), pouch).block(v(-0.10, 1.20, 0.172), v(0.05, 0.11, 0.035), DARK).rod(v(-0.10, 1.25, 0.172), v(-0.115, 1.42, 0.150), 0.005, 0.004, DARK);
        for x in [-0.115, 0.115] {
            s.block_at(Transform::from_xyz(x, 1.375, 0.0).with_rotation(Quat::from_rotation_z(-x * 3.4)), v(0.060, 0.022, 0.215), cloth * 0.8);
        }
    });
    add("head", &|s| {
        const CUTS: [(f32, f32, f32, f32); 10] = [(1.455, 0.045, 0.045, 0.045), (1.475, 0.062, 0.070, 0.042), (1.51, 0.078, 0.096, 0.030), (1.55, 0.090, 0.110, 0.020), (1.60, 0.098, 0.118, 0.010), (1.65, 0.102, 0.122, 0.002), (1.70, 0.096, 0.114, -0.004), (1.74, 0.074, 0.088, -0.008), (1.762, 0.044, 0.052, -0.010), (1.77, 0.012, 0.014, -0.010)];
        s.loft(&tower(&CUTS, 2.2), |p| white * if p.y < 1.53 && p.z > 0.05 { 0.88 } else { 1.0 });
        // Neck, nose, ears.
        s.rod(v(0.0, 1.40, -0.005), v(0.0, 1.52, 0.0), 0.058, 0.052, white * 0.82).gem(v(0.0, 1.578, 0.130), v(0.014, 0.030, 0.022), white * 0.95);
        for x in [-0.098, 0.098] {
            s.ball(v(x, 1.60, 0.0), v(0.012, 0.030, 0.019), white * 0.85);
        }
        // (Seen from near only in the house: eyes, brows and a mouth.)
        for x in [-0.040, 0.040] {
            s.gem(v(x, 1.612, 0.116), v(0.018, 0.010, 0.010), white * 1.7).gem(v(x, 1.612, 0.1235), v(0.008, 0.009, 0.006), v(0.03, 0.03, 0.04)).block(v(x, 1.634, 0.118), v(0.038, 0.008, 0.012), white * 0.15);
        }
        s.block(v(0.0, 1.530, 0.118), v(0.046, 0.007, 0.010), white * 0.40);
    });
    add("hair", &|s| {
        const CUTS: [(f32, f32, f32, f32); 7] = [(1.57, 0.092, 0.060, -0.060), (1.60, 0.106, 0.088, -0.044), (1.65, 0.112, 0.116, -0.018), (1.70, 0.108, 0.126, -0.004), (1.75, 0.088, 0.104, -0.006), (1.785, 0.050, 0.060, -0.012), (1.795, 0.014, 0.016, -0.012)];
        s.of(Surface::Fabric).loft(&tower(&CUTS, 2.2), |p| white * (0.75 + 0.35 * (p.x * 190.0 + p.z * 60.0).sin().abs()));
    });
    add("cap", &|s| {
        const CUTS: [(f32, f32, f32, f32); 6] = [(1.655, 0.110, 0.130, -0.002), (1.70, 0.112, 0.131, -0.004), (1.745, 0.098, 0.114, -0.008), (1.785, 0.062, 0.072, -0.010), (1.800, 0.030, 0.034, -0.010), (1.803, 0.010, 0.012, -0.010)];
        s.of(Surface::Fabric).loft(&tower(&CUTS, 2.1), |p| white * if (p.x.atan2(p.z) * 3.0).cos().abs() < 0.10 { 0.72 } else { 1.0 }).ball(v(0.0, 1.805, -0.010), v(0.012, 0.007, 0.012), white * 0.7);
        // Its peak, curved down at the sides.
        for (x, turn) in [(-0.058, 0.34), (0.0, 0.0), (0.058, -0.34)] {
            s.block_at(Transform::from_xyz(x, 1.668 - x.abs() * 0.20, 0.168 - x.abs() * 0.20).with_rotation(Quat::from_rotation_z(turn) * Quat::from_rotation_x(0.16)), v(0.064, 0.010, 0.105), white * 0.72);
        }
    });
    add("helmet", &|s| {
        const CUTS: [(f32, f32, f32, f32); 8] = [(1.575, 0.118, 0.110, -0.030), (1.60, 0.132, 0.132, -0.020), (1.66, 0.138, 0.156, -0.004), (1.72, 0.130, 0.150, -0.004), (1.78, 0.100, 0.118, -0.006), (1.815, 0.060, 0.070, -0.008), (1.830, 0.026, 0.030, -0.008), (1.832, 0.008, 0.010, -0.008)];
        s.of(Surface::Chipped).loft(&tower(&CUTS, 2.3), |_| white);
        s.of(Surface::Grime).block(v(0.0, 1.712, 0.150), v(0.05, 0.045, 0.035), DARK).glow(1.2).block(v(0.0, 1.655, 0.155), v(0.15, 0.035, 0.018), v(1.0, 0.25, 0.1));
    });
    add("scarf", &|s| { s.of(Surface::Fabric).ring(v(0.0, 1.475, 0.008), v(0.0, 1.0, 0.12), 0.082, 0.036, white).ring(v(0.0, 1.445, 0.012), v(0.05, 1.0, -0.1), 0.098, 0.034, white * 0.85).block_at(Transform::from_xyz(0.05, 1.36, 0.150).with_rotation(Quat::from_rotation_x(-0.1)), v(0.07, 0.17, 0.022), white * 0.9); });
    // Legs in two parts, each from its upper joint down.
    add("thigh", &|s| {
        const CUTS: [(f32, f32, f32, f32); 5] = [(-0.43, 0.056, 0.060, 0.0), (-0.38, 0.062, 0.066, 0.0), (-0.20, 0.074, 0.080, 0.0), (0.0, 0.088, 0.096, 0.0), (0.06, 0.070, 0.080, 0.0)];
        s.of(Surface::Fabric).loft(&tower(&CUTS, 2.3), |p| white * (0.88 + 0.12 * (p.y * 50.0 + p.x * 30.0).sin()));
    });
    add("shin", &|s| {
        const CUTS: [(f32, f32, f32, f32); 5] = [(-0.34, 0.055, 0.060, 0.0), (-0.30, 0.050, 0.054, 0.0), (-0.14, 0.058, 0.064, -0.006), (0.0, 0.058, 0.062, 0.0), (0.04, 0.045, 0.050, 0.0)];
        s.of(Surface::Fabric).loft(&tower(&CUTS, 2.3), |p| white * (0.84 + 0.14 * (p.y * 60.0 - p.x * 30.0).sin()));
        // A boot.
        let leather = v(0.040, 0.030, 0.024);
        s.of(Surface::Grain).ball(v(0.0, -0.355, 0.0), v(0.054, 0.070, 0.066), leather).ball(v(0.0, -0.385, 0.075), v(0.050, 0.038, 0.100), leather).of(Surface::Grime).block(v(0.0, -0.418, 0.045), v(0.098, 0.024, 0.235), leather * 0.5);
    });
    // (Half an arm of one metre, along +Z, to be made as long as it is.)
    add("arm", &|s| { s.of(Surface::Fabric).rod(Vec3::ZERO, Vec3::Z, 0.060, 0.050, white); });
    add("elbow", &|s| { s.of(Surface::Fabric).ball(Vec3::ZERO, Vec3::splat(0.056), white); });
    add("shoulder", &|s| { s.of(Surface::Fabric).ball(Vec3::ZERO, v(0.072, 0.068, 0.076), white); });
    add("hand", &|s| {
        s.ball(Vec3::ZERO, v(0.040, 0.032, 0.050), white).ball(v(0.0, -0.014, 0.040), v(0.036, 0.022, 0.030), white * 0.92);
    });
    // The bag it is all about: canvas, two straps, a zip.
    add("duffel", &|s| {
        s.of(Surface::Fabric).rod(v(-0.36, 0.2, 0.0), v(0.36, 0.2, 0.0), 0.2, 0.2, white).ball(v(-0.36, 0.2, 0.0), v(0.09, 0.195, 0.195), white * 0.8).ball(v(0.36, 0.2, 0.0), v(0.09, 0.195, 0.195), white * 0.8);
        for x in [-0.17, 0.17] {
            s.ring(v(x, 0.2, 0.0), Vec3::X, 0.203, 0.018, white * 0.35);
        }
        s.of(Surface::Grime).block(v(0.0, 0.402, 0.0), v(0.62, 0.012, 0.03), v(0.5, 0.45, 0.3));
        s.of(Surface::Fabric).ring(v(0.0, 0.37, 0.09), v(0.0, 0.3, 1.0), 0.13, 0.016, white * 0.35).ring(v(0.0, 0.37, -0.09), v(0.0, 0.3, -1.0), 0.13, 0.016, white * 0.35);
    });
    // What holds it on a back: around the chest, from one shoulder to the other hip once it is turned.
    add("strap", &|s| { s.of(Surface::Fabric).ring(Vec3::ZERO, Vec3::X, 0.33, 0.022, white); });
    add("ammo", &|s| { s.of(Surface::Chipped).block(v(0.0, 0.13, 0.0), v(0.42, 0.26, 0.26), v(0.12, 0.16, 0.08)).block(v(0.0, 0.27, 0.0), v(0.44, 0.03, 0.28), v(0.08, 0.10, 0.05)).glow(1.2).block(v(0.0, 0.287, 0.0), v(0.26, 0.01, 0.07), v(1.0, 0.72, 0.2)); });
    add("medkit", &|s| { s.of(Surface::Enamel).block(v(0.0, 0.11, 0.0), v(0.42, 0.22, 0.32), Vec3::splat(0.75)).glow(1.6).block(v(0.0, 0.225, 0.0), v(0.22, 0.015, 0.07), v(1.0, 0.08, 0.06)).block(v(0.0, 0.225, 0.0), v(0.07, 0.015, 0.22), v(1.0, 0.08, 0.06)); });
    add("pane", &|s| { s.block(v(0.0, 1.5, 0.0), v(0.03, 2.0, 0.5), white); });
    add("rod", &|s| { s.rod(v(0.0, -0.5, 0.0), v(0.0, 0.5, 0.0), 1.0, 1.0, white); });
    add("zone", &|s| { s.ring(Vec3::ZERO, Vec3::Y, 1.0, 0.012, white); });
    add("shield", &|s| { s.ring(Vec3::ZERO, Vec3::Y, 1.0, 0.07, white); });
    add("van", &|s| {
        cars::van(s);
    });
    // A door of the house: from its hinge along +X.
    add("leaf", &|s| {
        let wide = crate::house::DOOR as f32 * TILE - FRAME_METRES * 2.0;
        s.of(Surface::Grain).block(v(wide * 0.5, KERB + 1.06, 0.0), v(wide - 0.01, 2.10, 0.07), v(0.30, 0.26, 0.20));
        for (y, tall) in [(0.62, 0.72), (1.60, 0.88)] {
            for x in [0.27, 0.73] {
                for z in [-0.037, 0.037] {
                    s.block(v(wide * x, y, z), v(wide * 0.36, tall, 0.012), v(0.20, 0.17, 0.13));
                }
            }
        }
        s.metal(Surface::Panel);
        for z in [-0.07, 0.07] {
            s.ball(v(wide - 0.09, 1.10, z), Vec3::splat(0.035), v(0.75, 0.55, 0.22));
        }
        s.plain();
    });
    // A steel door two metres wide, along X.
    add("door", &|s| {
        s.metal(Surface::Panel).block(v(0.0, 1.45, 0.0), v(2.0, 2.9, 0.7), v(0.42, 0.44, 0.47)).ring(v(0.0, 1.5, 0.38), Vec3::Z, 0.42, 0.06, v(0.75, 0.6, 0.2)).ring(v(0.0, 1.5, -0.38), Vec3::Z, 0.42, 0.06, v(0.75, 0.6, 0.2));
        s.of(Surface::Chipped).block(v(0.0, 2.92, 0.0), v(2.0, 0.05, 0.72), v(0.55, 0.40, 0.04)).glow(4.0).block(v(0.0, 2.97, 0.0), v(0.5, 0.05, 0.16), v(1.0, 0.10, 0.05)).plain();
    });
    add("radio", &|s| {
        s.of(Surface::Planks).block(v(0.0, 0.35, 0.0), v(0.9, 0.7, 0.6), WOOD).metal(Surface::Panel).block(v(0.0, 0.95, 0.0), v(0.8, 0.5, 0.4), v(0.12, 0.15, 0.12)).rod(v(0.3, 1.2, 0.0), v(0.45, 2.3, 0.0), 0.015, 0.008, STEEL);
        s.glow(3.0).block(v(-0.18, 1.02, 0.21), v(0.3, 0.14, 0.02), v(1.0, 0.6, 0.2)).block(v(0.0, 1.21, 0.0), v(0.5, 0.02, 0.08), v(1.0, 0.25, 0.1)).plain();
    });
    add("case", &|s| {
        s.of(Surface::Planks).block(v(0.0, 0.3, 0.0), v(1.0, 0.6, 0.8), WOOD * 0.8);
        s.metal(Surface::Panel).block(v(0.0, 0.76, 0.0), v(0.8, 0.28, 0.5), STEEL).plain().block(v(0.0, 0.95, 0.0), v(0.26, 0.06, 0.05), DARK).glow(2.5).block(v(0.0, 0.91, 0.17), v(0.5, 0.015, 0.05), v(1.0, 0.55, 0.15)).plain();
    });
    add("locker", &|s| {
        s.of(Surface::Chipped).block(v(0.0, 0.65, 0.0), v(1.1, 1.3, 0.7), v(0.10, 0.17, 0.22)).glow(2.5).block(v(0.0, 1.31, 0.0), v(0.7, 0.02, 0.08), v(1.0, 0.55, 0.15)).block(v(0.0, 1.31, 0.0), v(0.08, 0.02, 0.4), v(1.0, 0.55, 0.15)).plain();
    });
    add("key", &|s| {
        s.metal(Surface::Plain).ring(v(-0.16, 0.0, 0.0), Vec3::Y, 0.13, 0.035, v(0.9, 0.72, 0.25)).rod(v(-0.03, 0.0, 0.0), v(0.36, 0.0, 0.0), 0.028, 0.028, v(0.9, 0.72, 0.25)).block(v(0.30, 0.0, 0.07), v(0.05, 0.04, 0.12), v(0.9, 0.72, 0.25)).block(v(0.20, 0.0, 0.06), v(0.05, 0.04, 0.09), v(0.9, 0.72, 0.25)).plain();
    });
    // Three glasses of something, to be had by whoever turns.
    add("cure", &|s| {
        s.of(Surface::Panel).block(v(0.0, 0.07, 0.0), v(0.46, 0.14, 0.28), v(0.75, 0.78, 0.76)).plain();
        for x in [-0.14, 0.0, 0.14] {
            s.glow(2.6).rod(v(x, 0.12, 0.0), v(x, 0.40, 0.0), 0.05, 0.05, v(0.25, 1.0, 0.85)).plain().rod(v(x, 0.40, 0.0), v(x, 0.46, 0.0), 0.035, 0.035, STEEL);
        }
    });
    // An open manhole, its lid beside it.
    add("manhole", &|s| {
        s.of(Surface::Concrete).rod(v(0.0, 0.0, 0.0), v(0.0, 0.05, 0.0), 0.95, 0.95, v(0.20, 0.20, 0.21)).plain().rod(v(0.0, 0.04, 0.0), v(0.0, 0.065, 0.0), 0.68, 0.68, Vec3::splat(0.004));
        s.metal(Surface::Grime).rod(v(1.45, 0.03, 0.4), v(1.45, 0.10, 0.4), 0.70, 0.70, v(0.13, 0.13, 0.14));
        for x in [-0.22, 0.22] {
            s.rod(v(x, 0.0, -0.55), v(x, 0.75, -0.62), 0.035, 0.035, v(0.6, 0.45, 0.06));
        }
        s.rod(v(-0.22, 0.74, -0.62), v(0.22, 0.74, -0.62), 0.035, 0.035, v(0.6, 0.45, 0.06)).plain();
    });
    // Forty metres of the road between two districts, along Z.
    add("road", &|s| {
        s.of(Surface::Turf).block(v(0.0, -0.30, 0.0), v(240.0, 0.4, 40.0), v(0.07, 0.085, 0.05));
        s.wet(Surface::Asphalt).block(v(0.0, -0.2, 0.0), v(9.0, 0.4, 40.0), v(0.09, 0.09, 0.10)).plain();
        for i in 0..8 {
            s.block(v(0.0, 0.006, i as f32 * 5.0 - 18.0), v(0.14, 0.012, 2.4), v(0.42, 0.41, 0.36));
        }
        for z in [-20.0, 0.0] {
            s.of(Surface::Planks).rod(v(7.5, 0.0, z), v(7.5, 7.0, z), 0.13, 0.10, WOOD * 0.6).block(v(7.5, 6.4, z), v(2.2, 0.12, 0.12), WOOD * 0.6).plain();
            for x in [6.6, 8.4] {
                s.rod(v(x, 6.5, z), v(x, 6.1, z + 10.0), 0.015, 0.015, DARK).rod(v(x, 6.1, z + 10.0), v(x, 6.5, z + 20.0), 0.015, 0.015, DARK);
            }
        }
        for (x, z, r) in [(-9.0, 5.0, 1.1), (12.0, -9.0, 1.5), (-14.0, -13.0, 1.7), (16.0, 12.0, 1.2), (-19.0, 14.0, 2.0)] {
            s.of(Surface::Turf).ball(v(x, r * 0.5, z), v(r, r * 0.8, r), v(0.05, 0.09, 0.045));
        }
    });
    // A piece of the sewer, along Z: water on the left, a path on the right.
    add("sewer", &|s| {
        let long = crate::home::PIECE_METRES;
        let stone = v(0.15, 0.14, 0.12);
        s.of(Surface::Stone).block(v(1.35, -0.3, 0.0), v(2.1, 0.6, long), stone * 1.2).block(v(-1.0, -0.8, 0.0), v(2.8, 0.2, long), stone * 0.5);
        s.wet(Surface::Plain).block(v(-1.0, -0.33, 0.0), v(2.7, 0.06, long), v(0.012, 0.030, 0.018));
        s.of(Surface::Brick);
        for x in [-1.0, 1.0] {
            s.block(v(x * 2.45, 0.6, 0.0), v(0.3, 2.9, long), stone).block_at(Transform::from_xyz(x * 1.92, 2.42, 0.0).with_rotation(Quat::from_rotation_z(x * PI * 0.25)), v(0.3, 1.5, long), stone);
        }
        s.block(v(0.0, 2.98, 0.0), v(3.2, 0.3, long), stone);
        // Ribs, pipes, and a lamp in a cage.
        for z in [-long * 0.5, 0.0] {
            s.of(Surface::Stone).block(v(-2.22, 0.9, z + 3.0), v(0.3, 2.4, 0.45), stone * 1.5).block(v(2.22, 0.95, z + 3.0), v(0.3, 1.9, 0.45), stone * 1.5).block(v(0.0, 2.80, z + 3.0), v(3.0, 0.22, 0.45), stone * 1.5);
        }
        s.of(Surface::Corroded).rod(v(-2.12, 1.55, -long * 0.5), v(-2.12, 1.55, long * 0.5), 0.13, 0.13, v(0.20, 0.10, 0.06)).rod(v(-2.18, 1.20, -long * 0.5), v(-2.18, 1.20, long * 0.5), 0.07, 0.07, v(0.10, 0.16, 0.13));
        s.metal(Surface::Grime).ring(v(-2.12, 1.55, 0.6), Vec3::Z, 0.15, 0.04, STEEL * 0.5);
        s.glow(5.0).ball(v(2.12, 2.0, 0.0), v(0.07, 0.11, 0.07), v(1.0, 0.62, 0.28)).metal(Surface::Grime);
        for y in [1.90, 2.0, 2.10] {
            s.ring(v(2.12, y, 0.0), Vec3::Y, 0.11, 0.008, DARK);
        }
    });
    // Where one comes down into it: a ladder under a round hole that the evening shines through.
    add("sewer_way", &|s| {
        for z in [-0.24, 0.24] {
            s.metal(Surface::Grime).rod(v(2.0, 0.0, z), v(2.0, 2.95, z), 0.03, 0.03, v(0.45, 0.33, 0.06));
        }
        for i in 0..9 {
            s.rod(v(2.0, 0.25 + i as f32 * 0.31, -0.24), v(2.0, 0.25 + i as f32 * 0.31, 0.24), 0.018, 0.018, v(0.45, 0.33, 0.06));
        }
        s.ring(v(1.25, 2.82, 0.0), Vec3::Y, 0.56, 0.06, STEEL * 0.5).glow(2.2).rod(v(1.25, 2.805, 0.0), v(1.25, 2.825, 0.0), 0.52, 0.52, v(0.45, 0.55, 0.85)).plain();
        s.shaft(v(1.25, 2.8, 0.0), v(1.25, 0.0, 0.0), 0.5, 0.85, v(0.10, 0.13, 0.20)).pool(v(1.25, 0.01, 0.0), Vec3::Y, Vec3::X * 0.9, 0.9, v(0.10, 0.13, 0.20));
    });
    // The next district, from outside.
    add("skyline", &|s| {
        let mut rng = Rng::new(5);
        for i in 0..34 {
            let x = (i as f32 - 16.5) * 7.5 + rng.range(-2.0, 2.0);
            let (wide, high, z) = (rng.range(6.0, 10.0), rng.range(9.0, 26.0) * (1.25 - (x / 150.0).abs()), rng.range(0.0, 26.0));
            if x.abs() < 6.0 {
                continue;
            }
            s.plain().block(v(x, high * 0.5, z), v(wide, high, 9.0), v(0.035, 0.04, 0.06));
            for _ in 0..(high * wide * 0.10) as usize {
                let (a, b) = (rng.range(-0.42, 0.42) * wide, rng.range(0.08, 0.94) * high);
                s.glow(rng.range(1.0, 2.4)).block(v(x + a, b, z - 4.52), v(0.7, 0.8, 0.04), if rng.chance(0.7) { v(1.0, 0.66, 0.30) } else { v(0.45, 0.70, 1.0) });
            }
        }
        s.plain();
    });
    add("bench", &|s| {
        s.of(Surface::Planks).block(v(0.0, -0.12, 0.0), v(3.4, 0.24, 1.9), WOOD * 0.8);
        s.of(Surface::Concrete).block(v(0.0, -1.0, 0.0), v(24.0, 0.2, 24.0), v(0.10, 0.10, 0.11));
        s.of(Surface::Brick).block(v(0.0, 1.0, -3.4), v(24.0, 6.0, 0.4), v(0.20, 0.09, 0.07));
        for x in [-1.5, 1.5] {
            s.of(Surface::Grime).block(v(x, -0.6, 0.0), v(0.15, 0.8, 1.6), DARK);
        }
    });
    for n in 0..GUNS.len() {
        let mut s = Sculpt::new();
        weapon(&mut s, n as u8);
        easel.shape(format!("gun{n}"), s);
    }
    // What is found in a bag beside guns.
    let mut add = |name: &str, make: &dyn Fn(&mut Sculpt)| {
        let mut s = Sculpt::new();
        make(&mut s);
        easel.shape(name, s);
    };
    add("part0", &|s| { s.metal(Surface::Grime).block(v(0.0, 0.0, 0.0), v(0.09, 0.05, 0.26), DARK).rod(v(0.0, 0.09, -0.11), v(0.0, 0.09, 0.11), 0.055, 0.065, DARK * 1.4).glow(2.0).ball(v(0.0, 0.09, 0.11), v(0.045, 0.045, 0.01), v(1.0, 0.2, 0.1)); });
    add("part1", &|s| { s.of(Surface::Tread).block_at(Transform::from_rotation(Quat::from_rotation_x(0.3)), v(0.06, 0.26, 0.09), DARK).metal(Surface::Grime).block(v(0.0, 0.14, 0.0), v(0.08, 0.04, 0.2), STEEL * 0.6); });
    add("part2", &|s| { s.metal(Surface::Grime).block_at(Transform::from_rotation(Quat::from_rotation_x(0.15)), v(0.07, 0.36, 0.13), DARK * 1.3).block(v(0.0, 0.19, 0.03), v(0.05, 0.04, 0.10), v(0.6, 0.42, 0.12)); });
    add("part3", &|s| { s.metal(Surface::Grime).rod(v(0.0, 0.0, -0.2), v(0.0, 0.0, 0.2), 0.05, 0.05, DARK * 1.2).ring(v(0.0, 0.0, 0.12), Vec3::Z, 0.05, 0.008, STEEL); });
}

/// Its hand is in the middle, and it points along +Z. What takes the light is painted by rarity.
fn weapon(s: &mut Sculpt, n: u8) {
    let black = v(0.05, 0.052, 0.06);
    s.metal(Surface::Grime);
    let name = gun(n).name;
    let (long, wide): (f32, f32) = match name {
        "PISTOL" => (0.26, 0.045),
        "REVOLVER" => (0.32, 0.045),
        "MACHINE PISTOL" => (0.30, 0.05),
        "SMG" => (0.46, 0.055),
        "MARKSMAN RIFLE" => (1.05, 0.055),
        "LMG" => (0.95, 0.08),
        "SHOTGUN" => (0.80, 0.065),
        "RPG" => (1.15, 0.10),
        "MINIGUN" => (0.85, 0.16),
        "FLAMETHROWER" => (0.85, 0.09),
        "GRENADE LAUNCHER" => (0.62, 0.10),
        _ => (0.78, 0.06),
    };
    let accent = Vec3::ONE;
    s.block(v(0.0, 0.0, long * 0.25), v(wide, 0.10, long * 0.62), black);
    // The stripe of its rarity, on top where it is seen.
    s.of(Surface::Plain).block(v(0.0, 0.055, long * 0.22), v(wide * 0.85, 0.02, long * 0.5), accent).metal(Surface::Grime);
    s.block_at(Transform::from_xyz(0.0, -0.10, -0.02).with_rotation(Quat::from_rotation_x(0.25)), v(0.045, 0.16, 0.06), black);
    match name {
        "MINIGUN" => {
            for (_, d) in around(6) {
                let c = v(d.x * 0.07, d.z * 0.07, 0.0);
                s.rod(c + v(0.0, 0.0, 0.3), c + v(0.0, 0.0, long), 0.022, 0.022, STEEL * 0.6);
            }
            s.ring(v(0.0, 0.0, long * 0.9), Vec3::Z, 0.09, 0.015, STEEL);
        }
        "RPG" => {
            s.of(Surface::Chipped).rod(v(0.0, 0.05, -0.55), v(0.0, 0.05, 0.6), 0.075, 0.07, v(0.16, 0.19, 0.10)).rod(v(0.0, 0.05, 0.6), v(0.0, 0.05, 0.72), 0.05, 0.12, v(0.30, 0.10, 0.05)).rod(v(0.0, 0.05, 0.72), v(0.0, 0.05, 0.95), 0.12, 0.01, v(0.30, 0.10, 0.05));
        }
        "FLAMETHROWER" => {
            s.rod(v(0.0, 0.02, 0.3), v(0.0, 0.02, long), 0.04, 0.055, STEEL * 0.5).of(Surface::Chipped).rod(v(-0.12, -0.02, -0.25), v(-0.12, -0.02, 0.2), 0.08, 0.08, v(0.5, 0.12, 0.03)).glow(4.0).ball(v(0.0, 0.0, long + 0.02), Vec3::splat(0.03), v(0.3, 0.5, 1.0));
        }
        "GRENADE LAUNCHER" => {
            s.rod(v(0.0, 0.0, 0.05), v(0.0, 0.0, 0.27), 0.12, 0.12, black * 1.4).rod(v(0.0, 0.02, 0.25), v(0.0, 0.02, long), 0.05, 0.055, STEEL * 0.5);
        }
        _ => {
            s.rod(v(0.0, 0.01, long * 0.5), v(0.0, 0.01, long), 0.018, 0.018, STEEL * 0.5);
            if long > 0.4 {
                s.block(v(0.0, -0.02, -long * 0.18), v(wide * 0.8, 0.09, long * 0.3), black * 1.3);
                s.block_at(Transform::from_xyz(0.0, -0.13, long * 0.22).with_rotation(Quat::from_rotation_x(-0.15)), v(0.04, 0.2, 0.09), black * 1.5);
            }
            if name == "LMG" {
                s.of(Surface::Chipped).block(v(-0.10, -0.08, 0.2), v(0.14, 0.16, 0.2), v(0.12, 0.15, 0.08));
            }
            if name == "MARKSMAN RIFLE" {
                s.rod(v(0.0, 0.11, 0.02), v(0.0, 0.11, 0.3), 0.03, 0.036, black * 1.5);
            }
            if name == "SHOTGUN" {
                s.of(Surface::Grain).block(v(0.0, -0.01, long * 0.62), v(0.07, 0.07, 0.2), WOOD);
            }
        }
    }
}

/// Where the hands of somebody are who holds this gun, beside its handle.
pub fn two_hands(n: u8) -> bool {
    gun(n).class == crate::items::Class::Primary
}

/// The color of the hint over something to look through.
pub fn hint(find: Find) -> Vec3 {
    match find {
        Find::Safe | Find::Bag | Find::Strongbox => v(1.0, 0.75, 0.25),
        Find::CashMachine => v(0.30, 1.0, 0.90),
        Find::GunCase | Find::Workbench | Find::Crate => v(0.55, 0.85, 1.0),
        _ => v(0.85, 0.88, 0.92),
    }
}
