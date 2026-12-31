//! Finding the way on foot: a search over half-metre squares, each as high as the ground there.
//! It looks at the world while it searches, so doors that opened and walls that were built are
//! simply so.

use crate::stage::Stage;
use glam::{IVec2, Vec3};
use std::{cmp::Reverse, collections::{BinaryHeap, HashMap}};

/// How many squares are looked at before giving up: this is asked for while the game runs.
const PATIENCE: usize = 2_500;
/// The side of a square, in metres.
const SQUARE: f32 = 0.6;

/// The way from one place to another, or as near as one gets.
pub fn find(stage: &Stage, from: Vec3, to: Vec3, wide: f32, step: f32) -> Vec<Vec3> {
    // Nothing between them: straight there.
    if clear(stage, from, to, wide, step) {
        return vec![to];
    }
    let square = |p: Vec3| IVec2::new((p.x / SQUARE).round() as i32, (p.z / SQUARE).round() as i32);
    let place = |s: IVec2, y: f32| Vec3::new(s.x as f32 * SQUARE, y, s.y as f32 * SQUARE);
    let (start, goal) = (square(from), square(to));
    let far = |s: IVec2| {
        let d = (s - goal).abs();
        d.max_element() as f32 + d.min_element() as f32 * 0.414
    };
    // A square's height, where it was come from, and what it cost.
    let mut seen: HashMap<IVec2, (f32, IVec2, f32)> = HashMap::from([(start, (from.y, start, 0.0))]);
    let mut open = BinaryHeap::from([(Reverse((far(start) * 100.0) as i64), start.x, start.y)]);
    let mut best = start;
    let mut looked = 0;
    while let Some((_, x, z)) = open.pop() {
        let at = IVec2::new(x, z);
        let (y, _, cost) = seen[&at];
        if far(at) < far(best) {
            best = at;
        }
        looked += 1;
        if at == goal || looked > PATIENCE {
            break;
        }
        for dx in -1..=1 {
            for dz in -1..=1 {
                let next = at + IVec2::new(dx, dz);
                let more = cost + if dx != 0 && dz != 0 { 1.414 } else { 1.0 };
                if next == at || seen.get(&next).is_some_and(|s| s.2 <= more) {
                    continue;
                }
                let Some(ground) = onward(stage, place(at, y), place(next, y), step) else { continue };
                if !room(stage, place(next, ground), wide, step) {
                    continue;
                }
                seen.insert(next, (ground, at, more));
                open.push((Reverse(((more + far(next)) * 100.0) as i64), next.x, next.y));
            }
        }
    }
    let mut way = vec![if best == goal { to } else { place(best, seen[&best].0) }];
    let mut at = best;
    while at != start {
        at = seen[&at].1;
        way.push(place(at, seen[&at].0));
    }
    way.reverse();
    // Corners that need not be walked to are left out.
    let mut out: Vec<Vec3> = Vec::new();
    let (mut here, mut i) = (from, 0);
    while i + 1 < way.len() {
        let next = (i + 1..way.len().min(i + 14)).rev().find(|k| clear(stage, here, way[*k], wide, step)).unwrap_or(i + 1);
        here = way[next];
        out.push(here);
        i = next;
    }
    out
}

/// How high the ground is one stride on, if one gets up or down there. A slope may rise more than
/// a step, for it does so bit by bit; a ledge may not.
fn onward(stage: &Stage, from: Vec3, to: Vec3, step: f32) -> Option<f32> {
    /// How much more than a step is looked at for a slope, and how far down one may jump, in metres.
    const SLOPE: f32 = 0.35;
    const DOWN: f32 = 1.2;
    let high = from.y + step + SLOPE;
    let look = |at: Vec3| stage.ground(at.with_y(high), step + SLOPE + DOWN).filter(|y| high - y > 1e-3);
    // (What starts inside something is a wall, not ground.)
    let ground = look(to)?;
    if ground - from.y > step {
        let half = look((from + to) * 0.5)?;
        if half - from.y > step || ground - half > step {
            return None;
        }
    }
    Some(ground)
}

/// Whether one fits in here. What is no higher than a step does not count: one walks up it, and
/// on stairs the next step is always in front of the shins.
fn room(stage: &Stage, feet: Vec3, wide: f32, step: f32) -> bool {
    /// As tall as whoever walks is taken to be, in metres.
    const TALL: f32 = 1.2;
    stage.room(feet + Vec3::Y * step, wide, (TALL - step).max(wide * 2.0))
}

/// Whether one can walk straight from here to there.
fn clear(stage: &Stage, from: Vec3, to: Vec3, wide: f32, step: f32) -> bool {
    let along = (to - from).with_y(0.0);
    let many = (along.length() / (SQUARE * 0.7)).ceil() as usize;
    if many > 60 {
        return false;
    }
    let (mut y, mut before) = (from.y, from);
    for i in 1..=many {
        let at = from + along * (i as f32 / many as f32);
        let Some(ground) = onward(stage, before.with_y(y), at, step) else { return false };
        if !room(stage, at.with_y(ground), wide, step) {
            return false;
        }
        (y, before) = (ground, at);
    }
    (y - to.y).abs() < 1.5
}
