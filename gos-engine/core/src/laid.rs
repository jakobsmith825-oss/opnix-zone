//! What a grid is laid with: cells in pieces of 16 to a side, so that a world of a million of
//! them can change in one place without anybody looking at the rest. And the light in it, which
//! falls from the sky and from what shines, around corners and into caves, and gets less with
//! every cell.

use crate::assets::{Sprite, Tiles};
use glam::Vec3;
use std::{collections::{BTreeMap, BTreeSet, VecDeque}, sync::Arc};

/// Cells along each side of a piece.
pub const PIECE: i32 = 16;
/// Cells in a piece.
const CELLS: usize = (PIECE * PIECE * PIECE) as usize;
/// The brightest there is; light gets one less with every cell.
pub const BRIGHT: u8 = 15;
/// Beside one another, and which of them is down.
const SIDES: [[i16; 3]; 6] = [[0, -1, 0], [0, 1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
const DOWN: usize = 0;
/// Where the light of the sky stands in the light of a cell; before it are red, green and blue.
const SKY: usize = 3;

/// Where a cell is, or a piece, counted in whole ones.
pub type At = [i16; 3];
type Sheet = Arc<[u16; CELLS]>;

/// The piece a cell is in.
pub fn piece(at: At) -> At {
    at.map(|v| v.div_euclid(PIECE as i16))
}
/// Its place in there. (Layer by layer, so that runs of the same are long.)
fn index(at: At) -> usize {
    let [x, y, z] = at.map(|v| v.rem_euclid(PIECE as i16) as usize);
    (y * PIECE as usize + z) * PIECE as usize + x
}
/// And back.
fn cell_of(piece: At, i: usize) -> At {
    let n = PIECE as usize;
    let inside = [i % n, i / (n * n), i / n % n];
    std::array::from_fn(|k| piece[k] * PIECE as i16 + inside[k] as i16)
}
/// The one beside it; none at the end of the world.
fn beside(at: At, by: [i16; 3]) -> Option<At> {
    Some([at[0].checked_add(by[0])?, at[1].checked_add(by[1])?, at[2].checked_add(by[2])?])
}
/// All pieces that can see a cell: its own, and those it touches.
pub fn touched(at: At) -> impl Iterator<Item = At> {
    let mut all = BTreeSet::new();
    for x in [-1, 1] {
        for y in [-1, 1] {
            for z in [-1, 1] {
                all.extend(beside(at, [x, y, z]).map(piece));
            }
        }
    }
    all.into_iter()
}

/// A tile and its turn in one number; 0 is nothing.
fn small(cell: Option<(u8, u8)>) -> u16 {
    cell.map_or(0, |(tile, turn)| (tile as u16 + 1) | (turn as u16 & 3) << 9)
}
fn large(cell: u16) -> Option<(u8, u8)> {
    let tile = cell & 0x1ff;
    (tile > 0).then(|| ((tile - 1) as u8, (cell >> 9 & 3) as u8))
}

/// A piece as runs of the same: how many, and of what.
pub type Runs = Vec<(u16, u16)>;

/// Every cell that is laid. Cheap to copy: pieces are shared until one of them changes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Laid {
    pieces: BTreeMap<At, Sheet>,
    many: usize,
}

impl Laid {
    /// What is in a cell: the number of its tile and its quarter turns.
    pub fn get(&self, at: At) -> Option<(u8, u8)> {
        large(self.pieces.get(&piece(at))?[index(at)])
    }
    /// Lays a cell or takes it. Gives what was there.
    pub fn set(&mut self, at: At, cell: Option<(u8, u8)>) -> Option<(u8, u8)> {
        let key = piece(at);
        if cell.is_none() && !self.pieces.contains_key(&key) {
            return None;
        }
        let sheet = self.pieces.entry(key).or_insert_with(|| Arc::new([0; CELLS]));
        let (i, to) = (index(at), small(cell));
        let was = sheet[i];
        if was != to {
            Arc::make_mut(sheet)[i] = to;
        }
        self.many = self.many + (to != 0) as usize - (was != 0) as usize;
        large(was)
    }
    /// How many cells are laid.
    pub fn len(&self) -> usize {
        self.many
    }
    /// Whether nothing is.
    pub fn is_empty(&self) -> bool {
        self.many == 0
    }
    /// The pieces there are, in order. One that was emptied is still there.
    pub fn pieces(&self) -> impl Iterator<Item = At> + '_ {
        self.pieces.keys().copied()
    }
    /// All cells of a piece.
    pub fn of(&self, key: At) -> impl Iterator<Item = (At, (u8, u8))> + '_ {
        self.pieces.get(&key).into_iter().flat_map(move |s| s.iter().enumerate().filter_map(move |(i, c)| Some((cell_of(key, i), large(*c)?))))
    }
    /// All cells.
    pub fn iter(&self) -> impl Iterator<Item = (At, (u8, u8))> + '_ {
        self.pieces.keys().flat_map(|k| self.of(*k))
    }
    /// The highest cell of a column that has something `wanted` in it.
    pub fn top(&self, x: i16, z: i16, wanted: impl Fn(u8) -> bool) -> Option<i16> {
        let [px, _, pz] = piece([x, 0, z]);
        let column = self.pieces.keys().filter(|k| k[0] == px && k[2] == pz).map(|k| k[1]).max()?;
        let low = self.pieces.keys().filter(|k| k[0] == px && k[2] == pz).map(|k| k[1]).min()?;
        (low * PIECE as i16..(column + 1).saturating_mul(PIECE as i16)).rev().find(|y| self.get([x, *y, z]).is_some_and(|c| wanted(c.0)))
    }
    /// A piece in few numbers.
    pub fn pack(&self, key: At) -> Runs {
        let mut out: Runs = Vec::new();
        for c in self.pieces.get(&key).into_iter().flat_map(|s| s.iter()) {
            match out.last_mut() {
                Some(l) if l.1 == *c => l.0 += 1,
                _ => out.push((1, *c)),
            }
        }
        out
    }
    /// Puts a whole piece in place of what is there.
    pub fn unpack(&mut self, key: At, runs: &[(u16, u16)]) {
        let mut sheet = [0; CELLS];
        let mut i = 0;
        for (many, c) in runs {
            let to = (i + *many as usize).min(CELLS);
            sheet[i..to].fill(*c);
            i = to;
        }
        let count = |s: &[u16; CELLS]| s.iter().filter(|c| **c != 0).count();
        let was = self.pieces.get(&key).map_or(0, |s| count(s));
        self.many = self.many + count(&sheet) - was;
        self.pieces.insert(key, Arc::new(sheet));
    }
    /// The pieces that are not as they are in another.
    pub fn unlike<'a>(&'a self, other: &'a Laid) -> impl Iterator<Item = At> + 'a {
        let gone = other.pieces.keys().filter(|k| !self.pieces.contains_key(*k)).copied();
        self.pieces.iter().filter(|(k, s)| other.pieces.get(*k).is_none_or(|o| !Arc::ptr_eq(s, o) && s != &o)).map(|(k, _)| *k).chain(gone)
    }
}

impl FromIterator<(At, (u8, u8))> for Laid {
    fn from_iter<T: IntoIterator<Item = (At, (u8, u8))>>(all: T) -> Self {
        let mut out = Self::default();
        all.into_iter().for_each(|(at, c)| { out.set(at, Some(c)); });
        out
    }
}

/// How a tile stands to light and to whoever goes through it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Nature {
    /// Light does not get through, and what is behind it is not seen.
    pub dense: bool,
    /// So much light is lost in it, besides what every cell takes.
    pub dims: u8,
    /// The light it gives: red, green and blue, each up to [`BRIGHT`].
    pub gives: [u8; 3],
    /// One swims in it.
    pub wet: bool,
}

/// The natures of a set of tiles.
pub fn natures<'a>(set: &Tiles, sprite: impl Fn(&str) -> Option<&'a Sprite>) -> Arc<[Nature]> {
    set.tiles.iter().map(|t| {
        let holes = [&t.sprite, &t.top, &t.under].iter().any(|s| sprite(s).is_some_and(Sprite::holed));
        let full = t.form == crate::assets::Lay::Full && t.model.is_empty();
        let whole = crate::value::light(t.color);
        let give = whole / whole.max_element().max(1e-3) * t.casts.clamp(0.0, BRIGHT as f32);
        Nature { dense: full && !holes && t.sheer <= 0.0, dims: (full && t.sheer > 0.0) as u8, gives: give.to_array().map(|v| v.round() as u8), wet: t.wet }
    }).collect()
}

/// How bright it is in every cell of a grid.
#[derive(Clone, Debug, Default)]
pub struct Light {
    pieces: BTreeMap<At, Sheet>,
    /// The highest piece over each place: above it is only sky.
    tops: BTreeMap<(i16, i16), i16>,
}

fn part(all: u16, which: usize) -> u8 {
    (all >> (which * 4) & 15) as u8
}
fn with(all: u16, which: usize, to: u8) -> u16 {
    all & !(15 << (which * 4)) | (to as u16) << (which * 4)
}
/// Nothing but sky.
const OPEN: u16 = (BRIGHT as u16) << (SKY * 4);

impl Light {
    /// Red, green, blue, and how much of the sky's: each up to [`BRIGHT`].
    pub fn at(&self, at: At) -> [u8; 4] {
        let all = self.all(at);
        std::array::from_fn(|i| part(all, i))
    }
    fn all(&self, at: At) -> u16 {
        let key = piece(at);
        self.pieces.get(&key).map_or_else(|| self.usual(key), |s| s[index(at)])
    }
    /// What it is where nobody has looked: day above everything, night below.
    fn usual(&self, key: At) -> u16 {
        if self.tops.get(&(key[0], key[2])).is_some_and(|t| key[1] < *t) { 0 } else { OPEN }
    }
    fn set(&mut self, at: At, which: usize, to: u8) -> bool {
        let Some(s) = self.pieces.get_mut(&piece(at)) else { return false };
        let i = index(at);
        let (was, now) = (s[i], with(s[i], which, to));
        if was != now {
            Arc::make_mut(s)[i] = now;
        }
        was != now
    }

    /// All of it, worked out from nothing.
    pub fn of(laid: &Laid, natures: &[Nature]) -> Self {
        /// A grid that reaches so far that this many cells lie in between is left in daylight.
        const MOST: usize = 48_000_000;
        let mut out = Self::default();
        let Some((mut lo, mut hi)) = laid.pieces().map(|p| (p, p)).reduce(|a, b| (std::array::from_fn(|i| a.0[i].min(b.0[i])), std::array::from_fn(|i| a.1[i].max(b.1[i])))) else { return out };
        // (One more all around: what stands at the edge is lit from outside too.)
        (lo, hi) = (lo.map(|v| v.saturating_sub(1)), hi.map(|v| v.saturating_add(1)));
        let size: [usize; 3] = std::array::from_fn(|i| (hi[i] as i32 - lo[i] as i32 + 1) as usize * PIECE as usize);
        if size[0].saturating_mul(size[1]).saturating_mul(size[2]) > MOST {
            return out;
        }
        let first = lo.map(|v| v as i32 * PIECE);
        let (dx, dy, dz) = (1, size[0] * size[2], size[0]);
        let at = |x: usize, y: usize, z: usize| y * dy + z * dz + x;
        let mut stuff = vec![Nature::default(); 1];
        stuff.extend(natures);
        let mut cells = vec![0u8; dy * size[1]];
        let mut light = vec![0u16; cells.len()];
        let mut todo: VecDeque<u32> = VecDeque::new();
        for (c, (tile, _)) in laid.iter() {
            let i = at((c[0] as i32 - first[0]) as usize, (c[1] as i32 - first[1]) as usize, (c[2] as i32 - first[2]) as usize);
            // (Tile 255 would not fit; there are never so many.)
            cells[i] = tile.saturating_add(1);
            let gives = natures.get(tile as usize).map_or([0; 3], |n| n.gives);
            if gives != [0; 3] {
                light[i] = gives.iter().enumerate().fold(0, |all, (k, v)| with(all, k, *v));
                todo.push_back(i as u32);
            }
        }
        let nature = |i: usize| stuff.get(cells[i] as usize).copied().unwrap_or_default();
        // The sky falls straight down until something is in its way.
        for z in 0..size[2] {
            for x in 0..size[0] {
                let mut left = BRIGHT;
                for y in (0..size[1]).rev() {
                    let i = at(x, y, z);
                    let n = nature(i);
                    if n.dense {
                        break;
                    }
                    left = left.saturating_sub(n.dims + (left < BRIGHT) as u8);
                    if left == 0 {
                        break;
                    }
                    light[i] = with(light[i], SKY, left);
                }
            }
        }
        for y in 0..size[1] {
            for z in 0..size[2] {
                for x in 0..size[0] {
                    let i = at(x, y, z);
                    let own = part(light[i], SKY);
                    if own > 1 {
                        let dark = |i: usize| part(light[i], SKY) + 1 < own && !nature(i).dense;
                        if x > 0 && dark(i - dx) || x + 1 < size[0] && dark(i + dx) || z > 0 && dark(i - dz) || z + 1 < size[2] && dark(i + dz) || y > 0 && dark(i - dy) {
                            todo.push_back(i as u32);
                        }
                    }
                }
            }
        }
        while let Some(i) = todo.pop_front() {
            let i = i as usize;
            let own = light[i];
            let (x, y, z) = (i % dz, i / dy, i % dy / dz);
            let next = [(y > 0).then(|| i - dy), (y + 1 < size[1]).then(|| i + dy), (x + 1 < size[0]).then(|| i + dx), (x > 0).then(|| i - dx), (z + 1 < size[2]).then(|| i + dz), (z > 0).then(|| i - dz)];
            for (side, next) in next.into_iter().enumerate() {
                let Some(next) = next else { continue };
                let n = nature(next);
                if n.dense {
                    continue;
                }
                let mut now = light[next];
                for k in 0..4 {
                    let to = onward(part(own, k), k, side, n.dims);
                    if to > part(now, k) {
                        now = with(now, k, to);
                    }
                }
                if now != light[next] {
                    light[next] = now;
                    todo.push_back(next as u32);
                }
            }
        }
        let n = PIECE as usize;
        for py in 0..size[1] / n {
            for pz in 0..size[2] / n {
                for px in 0..size[0] / n {
                    let mut sheet = [0; CELLS];
                    for (k, row) in sheet.chunks_exact_mut(n).enumerate() {
                        let from = at(px * n, py * n + k / n, pz * n + k % n);
                        row.copy_from_slice(&light[from..from + n]);
                    }
                    out.pieces.insert([lo[0] + px as i16, lo[1] + py as i16, lo[2] + pz as i16], Arc::new(sheet));
                }
            }
        }
        for k in laid.pieces() {
            let top = out.tops.entry((k[0], k[2])).or_insert(k[1]);
            *top = k[1].max(*top);
        }
        out
    }

    /// One cell has become another. Gives the cells where the light is different now.
    pub fn mend(&mut self, laid: &Laid, natures: &[Nature], at: At) -> Vec<At> {
        let mut changed = Vec::new();
        self.widen(piece(at));
        let nature = |at: At| laid.get(at).and_then(|c| natures.get(c.0 as usize)).copied().unwrap_or_default();
        let mut gone: VecDeque<(At, u8)> = VecDeque::new();
        let mut todo: VecDeque<At> = VecDeque::new();
        for k in 0..4 {
            let own = |at: At| if k < SKY { nature(at).gives[k] } else { 0 };
            // What came through here or from here goes out first...
            let was = part(self.all(at), k);
            if self.set(at, k, 0) {
                changed.push(at);
            }
            gone.push_back((at, was));
            while let Some((from, was)) = gone.pop_front() {
                for (side, by) in SIDES.iter().enumerate() {
                    let Some(next) = beside(from, *by) else { continue };
                    let there = part(self.all(next), k);
                    if there == 0 {
                        continue;
                    }
                    if there < was || k == SKY && side == DOWN && was == BRIGHT && there == BRIGHT {
                        if self.set(next, k, 0) {
                            changed.push(next);
                            gone.push_back((next, there));
                        }
                        if own(next) > 0 {
                            self.set(next, k, own(next));
                            todo.push_back(next);
                        }
                    } else {
                        todo.push_back(next);
                    }
                }
            }
            // ...and what is around flows in.
            if own(at) > 0 {
                self.set(at, k, own(at));
                todo.push_back(at);
            }
            while let Some(from) = todo.pop_front() {
                let light = part(self.all(from), k);
                for (side, by) in SIDES.iter().enumerate() {
                    let Some(next) = beside(from, *by) else { continue };
                    let n = nature(next);
                    let to = onward(light, k, side, n.dims);
                    if !n.dense && to > part(self.all(next), k) && self.set(next, k, to) {
                        changed.push(next);
                        todo.push_back(next);
                    }
                }
            }
        }
        changed.sort_unstable();
        changed.dedup();
        changed
    }

    /// Makes room around a piece, filled with what was there anyway.
    fn widen(&mut self, key: At) {
        for x in -1..=1 {
            for y in -1..=1 {
                for z in -1..=1 {
                    let Some(k) = beside(key, [x, y, z]) else { continue };
                    if !self.pieces.contains_key(&k) {
                        let usual = self.usual(k);
                        self.pieces.insert(k, Arc::new([usual; CELLS]));
                    }
                }
            }
        }
        let top = self.tops.entry((key[0], key[2])).or_insert(key[1]);
        *top = key[1].max(*top);
    }

    /// As one sees it: the color of what lamps give, and the share of the sky, 0 to 1.
    pub fn seen(&self, at: At) -> (Vec3, f32) {
        let l = self.at(at).map(|v| v as f32 / BRIGHT as f32);
        (Vec3::new(l[0], l[1], l[2]), l[SKY])
    }
}

/// How much light is left of so much, one cell on.
fn onward(light: u8, which: usize, side: usize, dims: u8) -> u8 {
    // (Straight down from the open sky nothing is lost.)
    let falls = which == SKY && side == DOWN && light == BRIGHT;
    light.saturating_sub(dims + !falls as u8)
}

// ---- As words ---------------------------------------------------------------------------------

/// The letters numbers are written with in [`write`].
const LETTERS: &[u8; 64] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz-_";

fn put(out: &mut String, mut n: u32) {
    // Five bits a letter; the sixth says that more follow.
    loop {
        let more = n > 31;
        out.push(LETTERS[(n & 31) as usize | (more as usize) << 5] as char);
        n >>= 5;
        if !more {
            return;
        }
    }
}
fn read(from: &mut std::slice::Iter<u8>) -> Option<u32> {
    let (mut n, mut shift) = (0u32, 0);
    loop {
        let v = LETTERS.iter().position(|l| Some(l) == from.as_slice().first())? as u32;
        from.next();
        n |= (v & 31).checked_shl(shift)?;
        shift += 5;
        if v < 32 {
            return Some(n);
        }
    }
}

/// Some pieces as letters, for a file.
pub fn write(laid: &Laid, pieces: impl Iterator<Item = At>) -> String {
    let mut out = String::new();
    for key in pieces {
        key.iter().for_each(|v| put(&mut out, (*v as i32 + 32_768) as u32));
        let runs = laid.pack(key);
        put(&mut out, runs.len() as u32);
        for (many, c) in runs {
            put(&mut out, many as u32);
            put(&mut out, c as u32);
        }
    }
    out
}

/// And back. None if it is not whole.
pub fn parse(words: &str) -> Option<Vec<(At, Runs)>> {
    let mut from = words.as_bytes().iter();
    let mut out = Vec::new();
    while !from.as_slice().is_empty() {
        let mut key = [0; 3];
        for v in &mut key {
            *v = i16::try_from(read(&mut from)? as i64 - 32_768).ok()?;
        }
        let many = read(&mut from)?;
        let mut runs = Vec::new();
        for _ in 0..many.min(CELLS as u32) {
            runs.push((u16::try_from(read(&mut from)?).ok()?, u16::try_from(read(&mut from)?).ok()?));
        }
        out.push((key, runs));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const STONE: Nature = Nature { dense: true, dims: 0, gives: [0; 3], wet: false };
    const LAMP: Nature = Nature { dense: false, dims: 0, gives: [15, 9, 0], wet: false };

    fn ground() -> Laid {
        (-20..20).flat_map(|x| (-20..20).flat_map(move |z| (-12..3).map(move |y| ([x, y, z], (0, 0))))).collect()
    }

    #[test]
    fn cells_come_back_as_they_were_laid() {
        let mut l = Laid::default();
        assert_eq!(l.set([-1, 5, 300], Some((7, 3))), None);
        assert_eq!(l.get([-1, 5, 300]), Some((7, 3)));
        assert_eq!(l.iter().collect::<Vec<_>>(), [([-1, 5, 300], (7, 3))]);
        assert_eq!((l.set([-1, 5, 300], None), l.len()), (Some((7, 3)), 0));
    }

    #[test]
    fn what_has_changed_can_be_written_down_and_put_back() {
        let was = ground();
        let mut now = was.clone();
        now.set([3, 2, -7], None);
        now.set([3, 40, -7], Some((1, 2)));
        let changed: Vec<At> = now.unlike(&was).collect();
        assert_eq!(changed.len(), 2, "only two pieces are different");
        let words = write(&now, changed.into_iter());
        assert!(words.len() < 200, "{}", words.len());
        let mut again = was.clone();
        for (key, runs) in parse(&words).unwrap() {
            again.unpack(key, &runs);
        }
        assert_eq!(again, now);
        assert_eq!(parse("!"), None);
    }

    #[test]
    fn light_falls_into_a_shaft_and_fades_around_the_corner() {
        let mut l = ground();
        for y in -5..3 {
            l.set([0, y, 0], None);
        }
        for x in 1..9 {
            l.set([x, -5, 0], None);
        }
        let light = Light::of(&l, &[STONE, LAMP]);
        assert_eq!(light.at([0, -5, 0])[SKY], 15);
        assert_eq!(light.at([1, -5, 0])[SKY], 14);
        assert_eq!(light.at([8, -5, 0])[SKY], 7);
        assert_eq!(light.at([8, -6, 0]), [0; 4]);
    }

    /// Whatever is changed, one cell at a time, ends as if all were worked out anew.
    #[test]
    fn mended_light_is_the_same_as_new_light() {
        let kinds = [STONE, LAMP, Nature { dims: 1, ..Nature::default() }];
        let mut l = ground();
        let mut light = Light::of(&l, &kinds);
        let mut dice = oz_core::rng::Rng::new(4);
        for i in 0..400 {
            let at = [0, 0, 0].map(|_: i32| (dice.unit() * 12.0) as i16 - 6);
            let tile = (dice.unit() * 5.0) as u8;
            l.set(at, (tile < 3).then_some((tile, 0)));
            light.mend(&l, &kinds, at);
            if i % 40 == 39 {
                let new = Light::of(&l, &kinds);
                for x in -24..24 {
                    for y in -14..10 {
                        for z in -24..24 {
                            assert_eq!(light.at([x, y, z]), new.at([x, y, z]), "at {x} {y} {z} after {i}");
                        }
                    }
                }
            }
        }
    }
}
