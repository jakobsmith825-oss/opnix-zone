//! Finding the way: through doors that can be broken, up stairs, round fences. In steps of one metre.

use super::places::{Places, STEP, What};
use glam::{IVec2, IVec3, Vec2, Vec3};
use std::{cmp::Reverse, collections::{BinaryHeap, HashMap}};

/// How many places are looked at before giving up, and how many when it is on another floor (m above or below).
const MOST: usize = 420;
const MOST_STAIRS: usize = 1500;
const FLOOR: f32 = 2.0;
/// Further off than this (m) it is a hill rather than a house.
const INDOORS: f32 = 18.0;
/// What going through a shut door is worth in metres, and each board on it.
const DOOR: f32 = 5.0;
const BOARD: f32 = 5.0;
/// And climbing in at a window rather than walking in at a door.
const WINDOW: f32 = 3.5;

/// How far to the side of a step (m) room is looked for where there is none ahead, and how near to it is there.
const ASIDE: [f32; 2] = [0.3, -0.3];
const THERE: f32 = 0.12;

/// A way there: places to go to one after another. A gate that is in the way is named with the
/// place in front of it.
#[derive(Clone, Debug, Default)]
pub struct Way {
    pub points: Vec<Vec3>,
    /// The gate, or what somebody built, that has to be broken to go on from the last point.
    pub through: Option<What>,
}

/// Looks for a way. One that does not get all the way ends where it came nearest.
pub fn find(places: &Places, from: Vec3, to: Vec3, wide: f32, tall: f32, breaks: bool) -> Way {
    find_far(places, from, to, wide, tall, breaks, Looks { most: if (from.y - to.y).abs() > FLOOR && Vec2::new(from.x - to.x, from.z - to.z).length() < INDOORS { MOST_STAIRS } else { MOST }, windows: true })
}

/// How hard somebody looks for a way.
#[derive(Clone, Copy, Debug)]
pub struct Looks {
    /// At how many places at the most.
    pub most: usize,
    /// Whether windows are ways: they are for whoever comes in at them, and not for whoever only walks.
    pub windows: bool,
}

/// The same, for whoever wants to know better and has the time, or does not climb.
pub fn find_far(places: &Places, from: Vec3, to: Vec3, wide: f32, tall: f32, breaks: bool, looks: Looks) -> Way {
    let wide = wide.min(0.42);
    let tall = tall.min(1.9);
    let key = |p: Vec3| IVec3::new(p.x.round() as i32, (p.y * 1.25).round() as i32, p.z.round() as i32);
    let guess = |p: Vec3| (p - to).length() * 1.05 + (p.y - to.y).abs() * 1.5;
    struct Seen {
        at: Vec3,
        cost: f32,
        from: Option<IVec3>,
        through: Option<What>,
    }
    let start = key(from);
    let mut seen: HashMap<IVec3, Seen> = HashMap::from([(start, Seen { at: from, cost: 0.0, from: None, through: None })]);
    let mut open: BinaryHeap<Reverse<(u32, [i32; 3])>> = BinaryHeap::from([Reverse((0, start.to_array()))]);
    let mut best = (guess(from), start);
    let mut looked = 0;
    while let Some(Reverse((_, k))) = open.pop() {
        let k = IVec3::from_array(k);
        let (at, cost) = { let s = &seen[&k]; (s.at, s.cost) };
        let left = guess(at);
        if left < best.0 {
            best = (left, k);
        }
        if (at - to).length() < 1.3 {
            best = (0.0, k);
            break;
        }
        looked += 1;
        if looked > looks.most {
            break;
        }
        // Doors are seldom where the steps fall: from near one, straight to its middle and out behind it.
        let here = super::world::chunk_of(at);
        for (n, g) in places.made.get(&here).iter().flat_map(|k| k.gates.iter().enumerate()) {
            if !g.door && !looks.windows { continue }
            let foot = g.mid.y - g.half.y;
            let off = Vec2::new(at.x - g.mid.x, at.z - g.mid.z);
            if off.length() > 1.9 || at.y > foot + 0.5 || at.y < foot - if g.door { 0.5 } else { 1.4 } { continue }
            let n = n as u16;
            let s = places.shut(here, n);
            if s.shut() && !breaks { continue }
            let across = if g.half.x < g.half.z { Vec2::X } else { Vec2::Y };
            let side = if off.dot(across) < 0.0 { -1.0 } else { 1.0 };
            let place = |k: f32| { let q = Vec2::new(g.mid.x, g.mid.z) + across * k; Vec3::new(q.x, at.y, q.y) };
            let (before, mut past) = (place(side * 0.8), place(-side * 0.8));
            if places.blocked(before + Vec3::Y * STEP, wide * 0.6, tall - STEP).is_some() { continue }
            past.y = places.support(past + Vec3::Y * 0.5, wide * 0.6, STEP);
            if places.blocked(past + Vec3::Y * 0.05, wide * 0.6, tall - 0.3).is_some() { continue }
            let what = What::Gate(here, n);
            let cost = cost + off.length() + 1.6 + if g.door { 0.0 } else { WINDOW } + if s.shut() { DOOR + BOARD * f32::from(s.boards) } else { 0.0 };
            let next = key(past);
            if next != k && seen.get(&next).is_none_or(|o| cost < o.cost - 0.01) {
                // The place in front of it is on the way.
                let front = key(before);
                let via = if front == k || front == next { k } else {
                    let c = cost - 1.0;
                    if seen.get(&front).is_none_or(|o| c < o.cost) { seen.insert(front, Seen { at: before, cost: c, from: Some(k), through: None }); front } else if seen[&front].from == Some(next) { k } else { front }
                };
                seen.insert(next, Seen { at: past, cost, from: Some(via), through: s.shut().then_some(what) });
                open.push(Reverse((((cost + guess(past)) * 100.0) as u32, next.to_array())));
            }
        }
        for d in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            let want = Vec2::new((at.x + d.x).round(), (at.z + d.y).round());
            let by = want - Vec2::new(at.x, at.z);
            let (mut p, hit) = places.walk(at, by, wide, tall, STEP);
            let mut more = 1.0;
            let mut through = None;
            let short = Vec2::new(p.x, p.z).distance(want) > 0.3;
            if short {
                match hit {
                    Some(What::Gate(c, n)) if breaks && (looks.windows || places.made.get(&c).is_none_or(|k| k.gates[usize::from(n)].door)) => {
                        let s = places.shut(c, n);
                        more += DOOR + BOARD * f32::from(s.boards);
                        through = hit;
                        // On the other side of it.
                        p = Vec3::new(want.x + d.x * 0.5, at.y, want.y + d.y * 0.5);
                        if let Some(g) = places.made.get(&c).map(|k| k.gates[usize::from(n)]) {
                            // Windows are climbed through.
                            let side = d;
                            let past = g.mid + Vec3::new(side.x, 0.0, side.y) * 0.75;
                            p = Vec3::new(past.x, at.y, past.z);
                        }
                    }
                    Some(What::Placed(..)) if breaks => {
                        more += DOOR * 2.0;
                        through = hit;
                        p = Vec3::new(want.x + d.x, at.y, want.y + d.y);
                    }
                    // An open doorway seldom lies where the steps fall: a little to the side there may be room.
                    _ => {
                        let across = Vec2::new(d.y, d.x);
                        let beside = ASIDE.iter().find_map(|k| {
                            let (a, _) = places.walk(at, across * *k, wide, tall, STEP);
                            let to = want + across * *k;
                            let (b, _) = places.walk(a, to - Vec2::new(a.x, a.z), wide, tall, STEP);
                            (Vec2::new(b.x, b.z).distance(to) < THERE).then_some(b)
                        });
                        let Some(b) = beside else { continue };
                        p = b;
                    }
                }
            }
            let floor = places.support(p + Vec3::Y * 0.1, wide * 0.8, STEP);
            if p.y - floor > 3.2 {
                continue;
            }
            more += (p.y - floor).max(0.0);
            p.y = floor;
            if through.is_some() && places.blocked(p, wide * 0.7, tall).is_some_and(|b| Some(b) != through) {
                continue;
            }
            let next = key(p);
            let total = cost + more;
            if seen.get(&next).is_none_or(|s| total < s.cost - 0.01) {
                seen.insert(next, Seen { at: p, cost: total, from: Some(k), through });
                open.push(Reverse((((total + guess(p)) * 100.0) as u32, next.to_array())));
            }
        }
    }
    let mut way = Way::default();
    let mut k = best.1;
    let mut steps = 0;
    while let Some(s) = seen.get(&k) {
        if s.through.is_some() {
            // Everything after it waits until it is open.
            way.points.clear();
            way.through = s.through;
        } else {
            way.points.push(s.at);
        }
        let Some(from) = s.from else { break };
        k = from;
        steps += 1;
        if steps > looks.most {
            break;
        }
    }
    way.points.reverse();
    way
}

/// The middle of a gate's chunk and number, for those who walk to it.
pub fn gate_at(places: &Places, c: IVec2, n: u16) -> Option<Vec3> {
    places.made.get(&c).and_then(|k| k.gates.get(usize::from(n))).map(|g| g.mid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_way_is_found_into_a_house_and_up() {
        let mut places = Places::new(3);
        let c = places.world.downtown;
        let mut found = 0;
        let mut tried = 0;
        for d in [IVec2::ZERO, IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
            let chunk = places.chunk(c + d);
            for (n, g) in chunk.gates.iter().enumerate().filter(|(_, g)| g.door && g.out != Vec3::ZERO) {
                places.changed.entry(c + d).or_default().gates.insert(n as u16, super::super::places::Shut { open: false, broken: false, boards: 0, health: 100.0 });
                tried += 1;
                let out = g.mid + g.out * 2.5 - Vec3::Y * g.half.y;
                let within = g.mid - g.out * 2.0 - Vec3::Y * g.half.y;
                let way = find(&places, out, within, 0.36, 1.8, true);
                found += usize::from(way.through == Some(What::Gate(c + d, n as u16)));
            }
        }
        assert!(tried > 3 && found * 4 >= tried * 3, "{found} of {tried}");
    }
}
