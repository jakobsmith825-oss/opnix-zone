//! What one can know of the inside of a building: only what can be seen from where one stands, through a door, a
//! window, or from within. The rest lies under darkness, and nothing that stands in it is shown.

use crate::place::{Building, Place, TILE};
use bevy::prelude::*;
use oz_arcade::prelude::*;
use std::collections::HashMap;

/// It is looked at anew once the eye has moved so far, and every so many seconds all the same: doors open.
const MOVED_METRES: f32 = 0.07;
const AGAIN_SECONDS: f32 = 0.2;
/// How fast darkness goes and comes, in parts of a second.
const OPENS: f32 = 7.0;
const SHUTS: f32 = 4.5;
/// Less darkness than this is none, and more than this is all.
const NONE: f32 = 0.03;
const ALL: f32 = 0.97;
/// How high over the floor it lies, and its color.
const OVER_METRES: f32 = 0.045;
const DARKNESS: Vec3 = Vec3::new(0.012, 0.0135, 0.017);

/// The floor of one building, tile by tile: how much is seen of each now, and how much is to be.
struct Floor {
    now: Vec<f32>,
    wanted: Vec<f32>,
    from: Option<Vec2>,
    age: f32,
}

/// What is seen of the buildings nearby.
#[derive(Default)]
pub struct Insides {
    floors: HashMap<usize, Floor>,
}

/// The shape the darkness is put together from: a tile of it, one metre each way.
pub fn shapes(easel: &mut Easel) {
    let mut s = Sculpt::new();
    let corners = [(-0.5, 0.5), (0.5, 0.5), (0.5, -0.5), (-0.5, -0.5)];
    s.net(corners.map(|(x, z)| [x, 0.0, z]).to_vec(), vec![[0.0, 1.0, 0.0]; 4], vec![[1.0; 4]; 4], vec![0, 1, 2, 0, 2, 3]);
    easel.shape("darkness", s);
}

impl Insides {
    pub fn clear(&mut self) {
        self.floors.clear();
    }

    /// Looks into the nth building from there, and lays darkness on what is not seen.
    pub fn look(&mut self, easel: &mut Easel, place: &Place, n: usize, eye: Vec2, high: f32, dt: f32) {
        let Some(b) = place.buildings.get(n) else { return };
        let (wide, deep) = ((b.lot.x1 - b.lot.x0).max(0) as usize, (b.lot.y1 - b.lot.y0).max(0) as usize);
        let fresh = !self.floors.contains_key(&n);
        let floor = self.floors.entry(n).or_insert_with(|| Floor { now: vec![0.0; wide * deep], wanted: vec![0.0; wide * deep], from: None, age: 0.0 });
        floor.age += dt;
        if floor.age > AGAIN_SECONDS || floor.from.is_none_or(|from| from.distance(eye) > MOVED_METRES) {
            (floor.age, floor.from) = (0.0, Some(eye));
            for (i, wanted) in floor.wanted.iter_mut().enumerate() {
                *wanted = seen(place, b, eye, (i % wide) as i32 + b.lot.x0, (i / wide) as i32 + b.lot.y0);
            }
            soften(&mut floor.wanted, wide, |i| place.tile((i % wide) as i32 + b.lot.x0, (i / wide) as i32 + b.lot.y0).stops_eyes());
            if fresh {
                floor.now.copy_from_slice(&floor.wanted);
            }
        }
        for (now, wanted) in floor.now.iter_mut().zip(&floor.wanted) {
            *now += (wanted - *now).clamp(-dt * SHUTS, dt * OPENS);
        }
        // All that is quite dark in as few pieces as can be, what is half seen tile by tile.
        let mut put = |x: usize, y: usize, w: usize, h: usize, dark: f32| {
            let size = Vec2::new(w as f32, h as f32) * TILE;
            let at = Vec2::new((b.lot.x0 + x as i32) as f32, (b.lot.y0 + y as i32) as f32) * TILE + size * 0.5;
            easel.sheer = 1.0 - dark;
            easel.put_light("darkness", Transform::from_xyz(at.x, high + OVER_METRES, at.y).with_scale(Vec3::new(size.x, 1.0, size.y)), Paint::Light(DARKNESS));
        };
        let dark = |x: usize, y: usize| 1.0 - floor.now[y * wide + x];
        let mut done = vec![false; wide * deep];
        for y in 0..deep {
            for x in 0..wide {
                if done[y * wide + x] || dark(x, y) < NONE {
                    continue;
                }
                if dark(x, y) < ALL {
                    put(x, y, 1, 1, dark(x, y));
                    continue;
                }
                let whole = |x: usize, y: usize, done: &[bool]| !done[y * wide + x] && dark(x, y) >= ALL;
                let mut w = 1;
                while x + w < wide && whole(x + w, y, &done) {
                    w += 1;
                }
                let mut h = 1;
                while y + h < deep && (x..x + w).all(|x| whole(x, y + h, &done)) {
                    h += 1;
                }
                (y..y + h).for_each(|y| done[y * wide + x..y * wide + x + w].fill(true));
                put(x, y, w, h, 1.0);
            }
        }
        easel.sheer = 0.0;
    }

    /// How much is seen of what stands there, 0..1. (Outside, all of it.)
    pub fn shows(&self, place: &Place, at: Vec2) -> f32 {
        let Some(n) = place.building(at) else { return 1.0 };
        let (Some(floor), b) = (self.floors.get(&n), &place.buildings[n]) else { return 0.0 };
        let (x, y) = ((at.x / TILE).floor() as i32 - b.lot.x0, (at.y / TILE).floor() as i32 - b.lot.y0);
        let wide = b.lot.x1 - b.lot.x0;
        // (What is large stands on tiles nobody sees into: then whoever sees the one beside it sees it.)
        let around = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (x + dx, y + dy)));
        around.filter(|(x, _)| (0..wide).contains(x)).filter_map(|(x, y)| floor.now.get(usize::try_from(y * wide + x).ok()?)).fold(0.0, |a: f32, b| a.max(*b))
    }
}

/// Takes the steps out of the edge between light and dark: each tile gets something of those beside it. Walls give nothing,
/// and get nothing.
fn soften(seen: &mut [f32], wide: usize, wall: impl Fn(usize) -> bool) {
    let old = seen.to_vec();
    for (i, now) in seen.iter_mut().enumerate().filter(|(i, _)| !wall(*i)) {
        let x = i % wide;
        let beside = [(x > 0).then(|| i - 1), (x + 1 < wide).then_some(i + 1), i.checked_sub(wide), Some(i + wide)];
        let (sum, many) = beside.into_iter().flatten().filter(|n| *n < old.len() && !wall(*n)).fold((old[i] * 2.0, 2.0), |(sum, many), n| (sum + old[n], many + 1.0));
        *now = sum / many;
    }
}

/// How much of a tile is seen from there: some points of it.
fn seen(place: &Place, b: &Building, eye: Vec2, x: i32, y: i32) -> f32 {
    /// Farther than this nobody looks into a building that they are not in.
    const FAR_METRES: f32 = 26.0;
    let at = (Vec2::new(x as f32, y as f32) + 0.5) * TILE;
    if !b.lot.holds(eye) && at.distance(eye) > FAR_METRES {
        return 0.0;
    }
    const OFF: f32 = TILE * 0.32;
    let points = [Vec2::ZERO, Vec2::new(-OFF, -OFF), Vec2::new(OFF, -OFF), Vec2::new(OFF, OFF), Vec2::new(-OFF, OFF)];
    if place.at(at).stops_eyes() {
        return 0.0;
    }
    points.iter().filter(|p| place.sees(eye, at + **p)).count() as f32 / points.len() as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::place::Trade;

    /// From the street one sees some of a shop through its door or window, never all; from within, the room one is in.
    #[test]
    fn walls_hide_what_is_behind_them() {
        let place = Place::new(3);
        let b = place.buildings.iter().find(|b| !matches!(b.trade, Trade::Tower | Trade::Vault)).expect("a shop");
        let look = |eye: Vec2| {
            let all: Vec<f32> = (b.lot.y0..b.lot.y1).flat_map(|y| (b.lot.x0..b.lot.x1).map(move |x| (x, y))).filter(|(x, y)| !place.tile(*x, *y).stops_eyes()).map(|(x, y)| seen(&place, b, eye, x, y)).collect();
            all.iter().sum::<f32>() / all.len() as f32
        };
        let (out, within, behind) = (look(b.door + b.front * 1.5), look(b.door - b.front * 1.5), look(b.lot.middle() - b.front * (b.lot.size().max_element() + 30.0)));
        assert!(out < 0.9 && within > 0.15 && behind == 0.0, "{out} {within} {behind}");
    }
}
