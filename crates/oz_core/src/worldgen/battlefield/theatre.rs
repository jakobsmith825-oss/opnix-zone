//! The great battlefields: islands four kilometres across, no two alike.
//!
//! A [`Design`] says how the land lies (a function each for its height and its coast), what
//! places there are and which are joined by road. The rest is found by going over that ground:
//! roads look for the easiest way through the hills and bridge what they cannot go round
//! (`routes`), towns grow outward along streets that branch off them (`settle`), and then it is
//! all built, every house facing its own street (`build`). Nothing stands on a grid.
//!
//! The maps themselves are in `maps`.

use super::*;
use crate::{collide::turned, worldgen::Biome};
use std::f32::consts::PI;

mod build;
pub(in crate::worldgen) mod wild;
mod maps;
mod routes;
pub(super) mod settle;

/// Half the width of these maps, and of what is fought over.
pub const HALF_EXTENT: f32 = 1968.0;
pub const ARENA: f32 = 1700.0;
/// The size of a square of their ground.
pub const CELL: f32 = 1.5;

/// The lie of one great battlefield and what is on it.
pub(super) struct Design {
    pub seed: u64,
    pub biome: Biome,
    pub palette: Palette,
    pub places: &'static [Place],
    pub towns: &'static [Town],
    pub links: &'static [Link],
    /// Where a road may leap a gorge: from, to.
    pub leaps: &'static [((f32, f32), (f32, f32))],
    /// Height of the ground over the bed of the shallows, before anything is dug or built.
    pub relief: fn(Vec2) -> f32,
    /// How far inside the coastline a spot is.
    pub shore: fn(Vec2) -> f32,
    /// How much of the open sea's depth there is offshore (0 for a lagoon).
    pub deep: fn(Vec2) -> f32,
    /// What only this map has painted on its ground: (spot, height, how level it is, colour so far).
    pub tint: fn(Vec2, f32, f32, Vec3) -> Vec3,
    /// Where nothing grows or lies about: ice, salt, pavement.
    pub open: fn(Vec2) -> bool,
    pub rivers: &'static [Stream],
    /// Molten rock: runs down along its line, at the heights given.
    pub melts: &'static [Stream],
    pub green: Green,
    /// How much of the land is wooded, 0 to 1, and the colour of the ground there.
    pub woods: f32,
    pub litter: [f32; 3],
    /// The fields round the towns: how far out from them they go (0: nobody farms here).
    pub farms: f32,
    /// What there is to come upon between the towns.
    pub sights: &'static [wild::Sight],
}

/// A river or a stream of lava: points (x, z, height of the surface), and how far it reaches
/// to either side.
pub(super) struct Stream {
    pub line: &'static [(f32, f32, f32)],
    pub half: f32,
}

/// What a place is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// A team's headquarters with its airfield, vehicle park, runway and motor yards.
    Headquarters(u8),
    Farm,
    Village,
    Factory,
    Radio,
    Fort,
    Crash,
    Abbey,
    FuelDepot,
    DesertFort,
    Lodge,
    Derricks,
    Mine,
    /// The square in the middle of a town.
    Square,
    /// Vehicles for whoever holds the objective it belongs to.
    MotorPost,
    Guns,
    Lookout,
    Lighthouse,
    Turbine,
}

/// Somewhere on the map: its key for the links, what the players call it if it is an objective,
/// where its middle is, how far it is turned, and its height if that is not to be the land's own.
pub(super) struct Place {
    pub key: &'static str,
    pub name: &'static str,
    pub kind: Kind,
    pub at: (f32, f32),
    pub yaw: f32,
    pub level: Option<f32>,
}

/// A road from one place to another, how wide, and whether it crosses shallows on a bank of
/// sand rather than on a bridge.
pub(super) struct Link(pub &'static str, pub &'static str, pub f32, pub bool);

/// How a town's houses look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Style {
    Alpine,
    Adobe,
    Miners,
    Tropic,
    /// Towers in the middle, brick and stone round them.
    City,
    Hill,
}

/// A town: which place is its middle, how far it reaches, how many streets branch off the roads
/// through it, how many houses there are at most, and how they look.
pub(super) struct Town {
    pub key: &'static str,
    pub reach: f32,
    pub streets: usize,
    pub houses: usize,
    pub style: Style,
}

/// What grows and lies about.
pub(super) struct Green {
    /// Shares of the trees that are pines, palms, cactuses and dead.
    pub pines: f32,
    pub palms: f32,
    pub cactus: f32,
    pub dead: f32,
    pub rocks: usize,
}

/// The board a place is built on: which spot of the drawing board is its middle, what has to be
/// level (middle and half size, seen from there), where the flag stands, where roads come in and
/// which ways they run on inside.
struct Board {
    from: Vec2,
    flats: &'static [(f32, f32, f32, f32)],
    flag: (f32, f32),
    gates: &'static [(f32, f32)],
    ways: &'static [((f32, f32), (f32, f32))],
    margin: f32,
}

impl Kind {
    fn board(self) -> Board {
        let plain = |flats, flag, gates, ways, margin| Board { from: Vec2::ZERO, flats, flag, gates, ways, margin };
        match self {
            // (Seen as the west's; the east's is this turned half round.)
            Kind::Headquarters(team) => Board {
                from: Vec2::new(if team == 0 { -super::BASE_X } else { super::BASE_X }, 0.0),
                flats: &[(0.0, 0.0, 26.0, 104.0), (-54.0, 0.0, 16.0, 198.0), (-34.0, 0.0, 12.0, 12.0), (2.0, 128.0, 22.0, 24.0), (2.0, -128.0, 22.0, 24.0)],
                flag: (0.0, 0.0),
                gates: &[(40.0, 0.0)],
                ways: &[((10.0, 0.0), (40.0, 0.0)), ((-20.0, 0.0), (-44.0, 0.0)), ((26.0, -128.0), (26.0, 0.0)), ((26.0, 0.0), (26.0, 128.0))],
                margin: 46.0,
            },
            Kind::Farm => Board { from: Vec2::new(-150.0, -110.0), ..plain(&[(0.0, 0.0, 40.0, 29.0)], (0.0, 6.0), &[(-44.0, 0.0), (44.0, 0.0), (0.0, 33.0)], &[((-44.0, 0.0), (44.0, 0.0)), ((0.0, 0.0), (0.0, 33.0))], 26.0) },
            Kind::Village => Board { from: Vec2::new(-90.0, 110.0), ..plain(&[(0.0, 4.0, 38.0, 32.0)], (0.0, -6.0), &[(-42.0, 0.0), (42.0, 0.0), (0.0, -34.0)], &[((-42.0, 0.0), (42.0, 0.0)), ((0.0, 0.0), (0.0, -34.0))], 24.0) },
            Kind::Factory => Board { from: Vec2::new(90.0, -110.0), ..plain(&[(0.0, -4.0, 40.0, 33.0)], (0.0, 6.0), &[(-44.0, 0.0), (44.0, 0.0), (0.0, 34.0)], &[((-44.0, 0.0), (44.0, 0.0)), ((0.0, 0.0), (0.0, 34.0))], 26.0) },
            Kind::Radio => Board { from: Vec2::new(150.0, 110.0), ..plain(&[(0.0, 2.0, 30.0, 27.0)], (0.0, -6.0), &[(-34.0, 0.0), (34.0, 0.0), (0.0, -29.0)], &[((-34.0, 0.0), (34.0, 0.0)), ((0.0, 0.0), (0.0, -29.0))], 34.0) },
            Kind::Fort => plain(&[(0.0, 0.0, 38.0, 20.0)], (0.0, 2.0), &[(-42.0, 0.0), (42.0, 0.0)], &[((-42.0, 0.0), (42.0, 0.0))], 26.0),
            Kind::Crash => Board { from: Vec2::new(60.0, -210.0), ..plain(&[(0.0, 0.0, 28.0, 18.0)], (0.0, 12.0), &[(0.0, 22.0)], &[], 24.0) },
            Kind::Abbey => Board { from: Vec2::new(-60.0, 210.0), ..plain(&[(0.0, 0.0, 29.0, 20.0)], (-4.0, 0.0), &[(24.0, -20.0)], &[], 26.0) },
            Kind::FuelDepot => plain(&[(0.0, 0.0, 27.0, 23.0)], (0.0, 19.0), &[(0.0, 27.0)], &[], 22.0),
            Kind::DesertFort => plain(&[(0.0, 0.0, 22.0, 18.0)], (0.0, 0.0), &[(-26.0, 0.0), (26.0, 0.0), (0.0, 22.0), (0.0, -22.0)], &[((-26.0, 0.0), (26.0, 0.0)), ((0.0, -22.0), (0.0, 22.0))], 24.0),
            Kind::Lodge => plain(&[(0.0, 0.0, 24.0, 24.0)], (0.0, -6.0), &[(0.0, -26.0), (26.0, -10.0), (-26.0, -10.0)], &[((-26.0, -10.0), (26.0, -10.0)), ((0.0, -26.0), (0.0, -10.0))], 24.0),
            Kind::Derricks => plain(&[(0.0, 0.0, 36.0, 28.0)], (0.0, 0.0), &[(-39.0, 0.0), (39.0, 0.0)], &[((-39.0, 0.0), (39.0, 0.0))], 26.0),
            Kind::Mine => plain(&[(0.0, 0.0, 32.0, 26.0)], (0.0, -8.0), &[(-35.0, 0.0), (35.0, 0.0), (0.0, -29.0)], &[((-35.0, 0.0), (35.0, 0.0)), ((0.0, 0.0), (0.0, -29.0))], 26.0),
            Kind::Square => plain(&[(0.0, 0.0, 16.0, 16.0)], (0.0, 0.0), &[(-15.0, 0.0), (15.0, 0.0), (0.0, 15.0), (0.0, -15.0)], &[], 20.0),
            Kind::MotorPost => plain(&[(0.0, 0.0, 15.0, 8.0)], (0.0, 0.0), &[(0.0, -9.0)], &[], 14.0),
            Kind::Guns => Board { from: Vec2::new(-60.0, 0.0), ..plain(&[(0.0, 0.0, 10.0, 11.0)], (0.0, 0.0), &[(-10.0, 0.0)], &[], 14.0) },
            Kind::Lookout => plain(&[(0.0, 0.0, 6.0, 6.0)], (0.0, 0.0), &[(0.0, -7.0)], &[], 18.0),
            Kind::Lighthouse => plain(&[(0.0, 0.0, 9.0, 9.0)], (0.0, 0.0), &[(0.0, -9.0)], &[], 22.0),
            Kind::Turbine => plain(&[(0.0, 0.0, 3.0, 3.0)], (0.0, 0.0), &[], &[], 14.0),
        }
    }
}

/// A place with its board, where it really is.
pub(super) struct Stand {
    pub kind: Kind,
    pub key: &'static str,
    pub name: &'static str,
    pub at: Vec2,
    /// How far what is drawn on the board is turned.
    pub yaw: f32,
    pub level: f32,
    /// The objective it goes with.
    pub post: Option<u8>,
    board: Board,
}

impl Stand {
    /// From the board to the map, seen as the west's (see [`Kind::board`]).
    pub fn world(&self, p: (f32, f32)) -> Vec2 {
        let half_round = if self.kind == Kind::Headquarters(1) { PI } else { 0.0 };
        self.at + turned(Vec2::new(p.0, p.1), self.yaw + half_round)
    }

    pub fn flag(&self) -> Vec2 {
        self.world(self.board.flag)
    }

    /// How far out from its middle anything of it reaches.
    fn reach(&self) -> f32 {
        self.board.flats.iter().map(|f| Vec2::new(f.0.abs() + f.2, f.1.abs() + f.3).length()).fold(0.0, f32::max)
    }
}

/// A turned rectangle of level ground, blending out into the land round it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Level {
    pub at: Vec2,
    pub half: Vec2,
    pub yaw: f32,
    pub height: f32,
    pub margin: f32,
}

impl Level {
    /// How far outside it a spot is (0 on it).
    pub fn outside(&self, p: Vec2) -> f32 {
        (turned(p - self.at, -self.yaw).abs() - self.half).max(Vec2::ZERO).length()
    }

    pub fn corners(&self) -> [Vec2; 4] {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0f32)].map(|(x, z)| self.at + turned(self.half * Vec2::new(x, z), self.yaw))
    }

    /// Do the two come within `gap` of each other?
    pub fn meets(&self, other: &Level, gap: f32) -> bool {
        let grown = |l: &Level| Aabb::new(Vec3::new(l.at.x, 0.0, l.at.y), Vec3::new(l.half.x + gap * 0.5, 1.0, l.half.y + gap * 0.5)).turned(l.yaw);
        grown(self).overlaps(&grown(other))
    }
}

/// All the level ground of a map, found by where it is.
#[derive(Default)]
pub(super) struct Levels {
    side: usize,
    half: f32,
    squares: Vec<Vec<u32>>,
    pub all: Vec<Level>,
}

impl Levels {
    const SQUARE: f32 = 24.0;

    pub fn new(half: f32) -> Self {
        let side = (2.0 * half / Self::SQUARE).ceil() as usize + 1;
        Self { side, half, squares: vec![Vec::new(); side * side], all: Vec::new() }
    }

    fn cell(&self, v: f32) -> usize {
        (((v + self.half) / Self::SQUARE).max(0.0) as usize).min(self.side.max(1) - 1)
    }

    pub fn push(&mut self, l: Level) {
        let reach = Aabb::new(Vec3::ZERO, Vec3::new(l.half.x, 0.0, l.half.y)).turned(l.yaw).reach() + l.margin.max(8.0);
        for z in self.cell(l.at.y - reach.z)..=self.cell(l.at.y + reach.z) {
            for x in self.cell(l.at.x - reach.x)..=self.cell(l.at.x + reach.x) {
                self.squares[z * self.side + x].push(self.all.len() as u32);
            }
        }
        self.all.push(l);
    }

    pub fn near(&self, p: Vec2) -> impl Iterator<Item = &Level> {
        self.squares.get(self.cell(p.y) * self.side + self.cell(p.x)).into_iter().flatten().map(|i| &self.all[*i as usize])
    }

    /// How far a spot is from the nearest of them, if one is near.
    pub fn outside(&self, p: Vec2) -> f32 {
        self.near(p).map(|l| l.outside(p)).fold(f32::MAX, f32::min)
    }

    /// The land `h`, levelled: flat on each of them, and from one to the next by degrees.
    pub fn over(&self, p: Vec2, h: f32) -> f32 {
        let (mut sum, mut all, mut most) = (0.0, 0.0, 0.0f32);
        for l in self.near(p) {
            let d = l.outside(p);
            if d < l.margin {
                let share = 1.0 - smooth(d / l.margin);
                let pull = share / (d * d + 0.02);
                sum += l.height * pull;
                all += pull;
                most = most.max(share);
            }
        }
        if all > 0.0 { mix(h, sum / all, most) } else { h }
    }
}

/// A house in a town: where, how far turned, what it is and its half size.
#[derive(Clone, Copy, Debug)]
pub(super) struct House {
    pub level: Level,
    pub style: Style,
    pub form: settle::Form,
    pub floors: u32,
    pub seed: u64,
}

/// Everything about a great battlefield but its ground.
pub(super) struct Plan4 {
    pub stands: Vec<Stand>,
    pub houses: Vec<House>,
    pub bridges: Vec<Bridge>,
}

/// Lava: how near a spot is to it, and how high it stands there.
pub(super) struct Melt {
    near: Near,
    /// Height at the start and end of each piece, and half its width.
    pieces: Vec<(f32, f32, f32)>,
}

impl Melt {
    fn new(streams: &[Stream]) -> Self {
        let (mut lines, mut pieces) = (Vec::new(), Vec::new());
        for s in streams {
            let flat: Vec<(f32, f32)> = s.line.iter().map(|p| (p.0, p.1)).collect();
            const FINE: usize = 6;
            let line = if flat.len() > 1 { coast::curve(&flat, 1.0, FINE) } else { vec![Vec2::new(flat[0].0, flat[0].1); 2] };
            for (i, w) in line.windows(2).enumerate() {
                let height = |i: usize| {
                    let (k, t) = (i / FINE, (i % FINE) as f32 / FINE as f32);
                    let last = s.line.len() - 1;
                    mix(s.line[k.min(last)].2, s.line[(k + 1).min(last)].2, t)
                };
                lines.push((w[0], w[1]));
                pieces.push((height(i), height(i + 1), s.half));
            }
        }
        Self { near: Near::reaching(HALF_EXTENT, lines, 130.0), pieces }
    }

    /// How far outside it a spot is (below zero in it), and how high it stands there.
    pub fn at(&self, p: Vec2) -> (f32, f32) {
        let mut best = (f32::MAX, 0.0);
        for i in self.near.at(p) {
            let ((a, b), (ha, hb, half)) = (self.near.pieces[*i as usize], self.pieces[*i as usize]);
            let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-6)).clamp(0.0, 1.0);
            let d = p.distance(a.lerp(b, t)) - half;
            if d < best.0 {
                best = (d, mix(ha, hb, t));
            }
        }
        // (Its edge wanders.)
        if best.0 < 40.0 {
            best.0 += 3.0 * noise::fbm(0x1a7a, p.x * 0.05, p.y * 0.05, 2);
        }
        best
    }
}

/// The five great battlefields.
pub(super) fn design(layout: Layout) -> Option<&'static Design> {
    maps::ALL.iter().find(|(l, _)| *l == layout).map(|(_, d)| *d)
}

/// Every great battlefield, worked out the first time it is wanted.
fn worked(layout: Layout) -> &'static (Ground, Plan4) {
    static ALL: [OnceLock<(Ground, Plan4)>; maps::ALL.len()] = [const { OnceLock::new() }; maps::ALL.len()];
    let k = maps::ALL.iter().position(|(l, _)| *l == layout).unwrap_or(0);
    ALL[k].get_or_init(|| plan(maps::ALL[k].1))
}

pub(super) fn ground(layout: Layout) -> &'static Ground {
    &worked(layout).0
}

pub(super) fn plan_of(layout: Layout) -> &'static Plan4 {
    &worked(layout).1
}

/// What stands in its towns and places as seen from above: where, and the colour of its roof.
pub(super) fn roofs(layout: Layout) -> impl Iterator<Item = (Level, Vec3)> {
    plan_of(layout).houses.iter().map(|h| {
        let paints = h.style.paints();
        let shown = if paints.gable + paints.hip > 0.3 { &paints.roofs } else { &paints.walls };
        let paint = shown[h.seed as usize % shown.len()];
        (h.level, Vec3::from(paint.rgb()))
    }).chain(plan_of(layout).bridges.iter().map(|b| {
        let way = b.b - b.a;
        let level = Level { at: (b.a + b.b) * 0.5, half: Vec2::new(way.length() * 0.5, b.width * 0.5), yaw: f32::atan2(-way.y, way.x), height: b.deck, margin: 0.0 };
        (level, Vec3::new(0.62, 0.58, 0.54))
    }))
}

/// The biome a great battlefield is in: its sky and its sea.
pub(in crate::worldgen) fn biome(layout: Layout) -> Option<Biome> {
    design(layout).map(|d| d.biome)
}

/// How far a road's bank reaches out into shallows it crosses.
const BANK: f32 = 24.0;
/// How far it is from an objective to its vehicles.
const POST_NEAR: f32 = 58.0;

fn plan(d: &'static Design) -> (Ground, Plan4) {
    let mut rng = Rng::new(d.seed ^ 0x0f1a);
    let rivers: Vec<(Vec2, Vec2, f32)> = d.rivers.iter().flat_map(|s| {
        let flat: Vec<(f32, f32)> = s.line.iter().map(|p| (p.0, p.1)).collect();
        coast::curve(&flat, 1.0, 8).windows(2).map(|w| (w[0], w[1], s.half)).collect::<Vec<_>>()
    }).collect();
    let river_near = Near::reaching(HALF_EXTENT, rivers.iter().map(|r| (r.0, r.1)).collect(), 70.0);
    let river = move |p: Vec2| river_near.at(p).iter().map(|i| { let r = rivers[*i as usize]; segment(p, r.0, r.1) - r.2 }).fold(f32::MAX, f32::min).max(0.0);
    let melt = std::sync::Arc::new(Melt::new(d.melts));

    // The places, each at the height of its land.
    let natural = |p: Vec2| (d.relief)(p);
    let mut stands: Vec<Stand> = Vec::new();
    let mut levels = Levels::new(HALF_EXTENT);
    let set = |stands: &mut Vec<Stand>, levels: &mut Levels, place: &Place, post: Option<u8>| {
        let board = place.kind.board();
        let mut stand = Stand { kind: place.kind, key: place.key, name: place.name, at: Vec2::new(place.at.0, place.at.1), yaw: place.yaw, level: 0.0, post, board };
        let flats = stand.board.flats;
        let spots: Vec<f32> = flats.iter().flat_map(|f| [(0.0, 0.0), (-0.8, -0.8), (0.8, -0.8), (-0.8, 0.8), (0.8, 0.8)].map(|(x, z)| natural(stand.world((f.0 + f.2 * x, f.1 + f.3 * z))))).collect();
        stand.level = place.level.unwrap_or(spots.iter().sum::<f32>() / spots.len() as f32).max(2.6);
        let half_round = if place.kind == Kind::Headquarters(1) { PI } else { 0.0 };
        for f in flats {
            levels.push(Level { at: stand.world((f.0, f.1)), half: Vec2::new(f.2, f.3), yaw: stand.yaw + half_round, height: stand.level, margin: stand.board.margin });
        }
        stands.push(stand);
    };
    for place in d.places {
        set(&mut stands, &mut levels, place, None);
    }
    // Beside every objective, on the best ground there is, vehicles for whoever holds it.
    let objectives: Vec<usize> = (0..stands.len()).filter(|i| !stands[*i].name.is_empty()).collect();
    let mut errands: Vec<(usize, usize, f32, bool)> = Vec::new();
    for (post, i) in objectives.iter().copied().enumerate() {
        let (at, reach) = (stands[i].at, stands[i].reach());
        let best = (0..48)
            .map(|k| {
                let round = Vec2::from_angle(k as f32 * 2.4 + post as f32);
                let p = at + round * (reach.max(POST_NEAR - 22.0) + 22.0 + (k / 16) as f32 * 14.0);
                let heights = [Vec2::ZERO, Vec2::X * 14.0, Vec2::NEG_X * 14.0, Vec2::Y * 12.0, Vec2::NEG_Y * 12.0].map(|o| natural(p + o));
                let rough = heights.iter().fold(f32::MIN, |a, b| a.max(*b)) - heights.iter().fold(f32::MAX, |a, b| a.min(*b));
                let wet = if (d.shore)(p) < 34.0 || river(p) < 30.0 || melt.at(p).0 < 34.0 { 1000.0 } else { 0.0 };
                let crowd = if levels.outside(p) < 24.0 { 400.0 } else { 0.0 };
                (rough + wet + crowd + (heights[0] - stands[i].level).abs() * 0.3, p, round)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, p, round)) = best else { continue };
        // (Its way in is on the side of the objective.)
        let place = Place { key: "", name: "", kind: Kind::MotorPost, at: (p.x, p.y), yaw: f32::atan2(round.x, round.y), level: None };
        set(&mut stands, &mut levels, &place, Some(post as u8));
        errands.push((i, stands.len() - 1, 5.0, false));
    }

    // The roads: the ways through the places first, then the links, the great ones before the small.
    let key = |k: &str| stands.iter().position(|s| s.key == k);
    let mut links: Vec<(usize, usize, f32, bool)> = d.links.iter().filter_map(|Link(a, b, width, dry)| Some((key(a)?, key(b)?, *width, *dry))).collect();
    links.extend(errands);
    let mut works = routes::Works::new(d, &river, &melt, &levels);
    for s in &stands {
        for (a, b) in s.board.ways {
            works.straight(s.world(*a), s.world(*b), 6.0);
        }
    }
    for (a, b, width, dry) in links {
        works.join(&stands[a], &stands[b], width, dry);
    }
    let bridges = std::mem::take(&mut works.bridges);
    let landings: Vec<Level> = bridges.iter().flat_map(|bridge| {
        let way = (bridge.b - bridge.a).normalize_or(Vec2::X);
        [(bridge.a, -way), (bridge.b, way)].map(|(end, out)| Level { at: end + out * 5.0, half: Vec2::new(8.0, bridge.width * 0.5 + 1.5), yaw: f32::atan2(-way.y, way.x), height: bridge.deck, margin: 20.0 })
    }).collect();
    landings.iter().for_each(|l| levels.push(*l));
    let mut roads = std::mem::take(&mut works.roads);
    drop(works);

    // The towns.
    let mut houses: Vec<House> = Vec::new();
    let solid = |p: Vec2| (d.shore)(p) > 24.0 && river(p) > 22.0 && melt.at(p).0 > 26.0;
    for town in d.towns {
        if let Some(i) = key(town.key) {
            settle::grow(town, &stands[i], &mut rng, &mut roads, &mut levels, &mut houses, &natural, &solid);
        }
    }
    let mut lanes: Vec<Lane> = roads.iter().map(|r| r.lay(&levels, &natural)).collect();
    level_junctions(&mut lanes, &bridges);
    let lane_piece: Vec<(u16, u16)> = lanes.iter().enumerate().flat_map(|(k, l)| (0..l.line.len() - 1).map(move |n| (k as u16, n as u16))).collect();
    let spans = || lane_piece.iter().map(|(k, n)| (lanes[*k as usize].line[*n as usize], lanes[*k as usize].line[*n as usize + 1])).collect::<Vec<_>>();
    let lane_near = Near::new(HALF_EXTENT, spans());
    // Where a road goes over shallows there is land under it.
    let banks: Vec<(Vec2, Vec2)> = lanes.iter().zip(&roads).filter(|(_, r)| r.dry).flat_map(|(l, _)| l.line.windows(2).map(|w| (w[0], w[1]))).collect();
    let bank_near = Near::reaching(HALF_EXTENT, banks, BANK + 50.0);
    let shore = move |p: Vec2| {
        let land = (d.shore)(p);
        if land > 60.0 || bank_near.pieces.is_empty() {
            return land;
        }
        land.max(BANK + 5.0 * noise::fbm(d.seed ^ 0xba, p.x * 0.03, p.y * 0.03, 2) - bank_near.distance(p))
    };

    // Trenches: a zigzag or two on the sides of an objective that face the two headquarters.
    let hq = [0u8, 1].map(|t| stands.iter().find(|s| s.kind == Kind::Headquarters(t)).map_or(Vec2::ZERO, |s| s.at));
    let slope = |p: Vec2| (natural(p + Vec2::X * 6.0) - natural(p - Vec2::X * 6.0)).abs().max((natural(p + Vec2::Y * 6.0) - natural(p - Vec2::Y * 6.0)).abs()) / 12.0;
    let mut trenches: Vec<Vec<Vec2>> = Vec::new();
    for i in &objectives {
        let s = &stands[*i];
        let far = d.towns.iter().find(|t| t.key == s.key).map_or(s.reach(), |t| t.reach * 0.85) + rng.range(26.0, 44.0);
        for enemy in hq {
            let toward = (enemy - s.at).normalize_or(Vec2::X).to_angle();
            let mut run: Vec<Vec2> = Vec::new();
            for k in 0..=12 {
                let a = toward + (k as f32 - 6.0) * 15.0 / far;
                let p = s.at + Vec2::from_angle(a) * (far + if k % 2 == 0 { 5.0 } else { -5.0 });
                let ok = solid(p) && slope(p) < 0.22 && levels.outside(p) > 9.0 && lane_near.distance(p) > 9.0 && trenches.iter().flatten().all(|q| q.distance(p) > 14.0);
                let ok = ok && run.last().is_none_or(|q| (0..5).all(|n| lane_near.distance(q.lerp(p, n as f32 / 4.0)) > 8.0 && levels.outside(q.lerp(p, n as f32 / 4.0)) > 8.0));
                if ok {
                    run.push(p);
                } else if run.len() > 2 {
                    trenches.push(std::mem::take(&mut run));
                } else {
                    run.clear();
                }
            }
            if run.len() > 2 {
                trenches.push(run);
            }
        }
    }
    let trench_near = Near::along(HALF_EXTENT, &trenches);
    // Craters, thick round the objectives.
    let mut craters: Vec<Crater> = Vec::new();
    for _ in 0..9000 {
        if craters.len() >= 520 {
            break;
        }
        let s = &stands[objectives[rng.below(objectives.len())]];
        let p = s.at + Vec2::from_angle(rng.range(0.0, TAU)) * rng.range(40.0, 330.0);
        let r = rng.range(2.2, 6.4);
        if !solid(p) || slope(p) > 0.3 || levels.outside(p) < r + 5.0 || lane_near.distance(p) < r + 5.5 || trench_near.distance(p) < r + 4.0 || craters.iter().any(|c| c.at.distance(p) < c.r + r + 0.5) {
            continue;
        }
        craters.push(Crater { at: p, r, depth: r * rng.range(0.26, 0.36) });
    }
    let points: Vec<Vec2> = objectives.iter().map(|i| stands[*i].at).collect();
    let front = move |p: Vec2| points.iter().map(|q| smooth((210.0 - q.distance(p)) / 130.0)).fold(0.0, f32::max);
    let mut stacks = shore::stacks(d.seed, &shore, 90, HALF_EXTENT);
    // (None where a bridge goes.)
    stacks.retain(|s| bridges.iter().all(|b| segment(s.at, b.a, b.b) > s.wide * 1.25 + b.width));
    let lava = melt.clone();
    let ground = Ground {
        seed: d.seed,
        base: Box::new(natural_of(d)),
        shore: Box::new(shore),
        deep: Box::new(d.deep),
        stacks,
        river: Box::new(river),
        lava: Box::new(move |p| lava.at(p)),
        landings,
        bridges: bridges.clone(),
        gentle: 1.0,
        palette: d.palette,
        front: Box::new(front),
        tint: d.tint,
        open: d.open,
        wood: wild::woods(d),
        litter: (d.litter, 0.8),
        plot: wild::plots(d),
        levels,
        lanes,
        lane_near,
        lane_piece,
        ..Ground::laid(HALF_EXTENT, Vec::new(), trenches, craters, Vec::new())
    };
    (ground, Plan4 { stands, houses, bridges })
}

fn natural_of(d: &'static Design) -> impl Fn(Vec2) -> f32 + Send + Sync {
    |p| (d.relief)(p)
}

/// Roads that meet do so at one height (as [`coast::level_junctions`], for a great many roads).
fn level_junctions(lanes: &mut [Lane], bridges: &[Bridge]) {
    land_on_bridges(lanes, bridges);
    const EASE: f32 = 26.0;
    const MEET: f32 = 3.0;
    for _ in 0..4 {
        let mut squares = std::collections::HashMap::<(i32, i32), Vec<(usize, usize)>>::new();
        let square = |p: Vec2| ((p.x / 8.0).floor() as i32, (p.y / 8.0).floor() as i32);
        for (k, l) in lanes.iter().enumerate() {
            for (i, p) in l.line.iter().enumerate() {
                squares.entry(square(*p)).or_default().push((k, i));
            }
        }
        let shifts: Vec<Vec<f32>> = lanes
            .iter()
            .enumerate()
            .map(|(k, lane)| {
                let meets: Vec<(usize, f32)> = lane
                    .line
                    .iter()
                    .enumerate()
                    .filter_map(|(i, p)| {
                        let (x, z) = square(*p);
                        let near = (-1..=1).flat_map(|dz| (-1..=1).map(move |dx| (x + dx, z + dz))).filter_map(|s| squares.get(&s)).flatten().filter(|(j, _)| *j != k);
                        let (far, level) = near.map(|(j, n)| (lanes[*j].line[*n].distance(*p), lanes[*j].level[*n])).min_by(|a, b| a.0.total_cmp(&b.0))?;
                        (far < MEET).then(|| (i, (level - lane.level[i]) * 0.5))
                    })
                    .collect();
                (0..lane.line.len()).map(|i| meets.iter().min_by_key(|(m, _)| m.abs_diff(i)).map_or(0.0, |(m, by)| by * (1.0 - m.abs_diff(i) as f32 / EASE).max(0.0))).collect()
            })
            .collect();
        for (lane, shift) in lanes.iter_mut().zip(shifts) {
            lane.level.iter_mut().zip(shift).for_each(|(l, s)| *l += s);
        }
        land_on_bridges(lanes, bridges);
    }
}

/// Roads reach a bridge at the height of its deck, and are no steeper on the way there than can
/// be driven.
fn land_on_bridges(lanes: &mut [Lane], bridges: &[Bridge]) {
    /// How far from a bridge's end the road is still as high as its deck.
    const LANDING: f32 = 12.0;
    const RAMP: f32 = 0.16;
    for lane in lanes {
        let pins: Vec<Option<f32>> = lane.line.iter().map(|p| bridges.iter().find(|b| b.along(*p, LANDING).is_some()).map(|b| b.deck)).collect();
        if pins.iter().all(Option::is_none) {
            continue;
        }
        let n = lane.line.len();
        let mut hold = |order: &mut dyn Iterator<Item = usize>| {
            let mut last: Option<(f32, usize, f32)> = None;
            for i in order {
                if let Some(deck) = pins[i] {
                    lane.level[i] = deck;
                    last = Some((deck, i, 0.0));
                } else if let Some((deck, was, gone)) = &mut last {
                    *gone += lane.line[i].distance(lane.line[*was]) * RAMP;
                    *was = i;
                    lane.level[i] = lane.level[i].clamp(*deck - *gone, *deck + *gone);
                }
            }
        };
        hold(&mut (0..n));
        hold(&mut (0..n).rev());
    }
}
