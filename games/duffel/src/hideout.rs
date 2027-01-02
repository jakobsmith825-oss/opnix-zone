//! Where one comes home to: an old garage that nobody asks about.
//!
//! The garage itself ("den") never changes. All that stands in it is a [`Fitting`]: what it is, where, and which
//! way it looks. [`FURNISHED`] is how everybody begins; whoever lets players arrange it themselves only has to
//! hand out another list in [`arranged`].

use crate::{
    art::up,
    goals::{MANY_STATIONS, Station, TOP_STAGE},
    items::{Arm, FOUND, GUNS, Rarity},
    pages, pictures,
    home::{LADDER_HIGH, LADDER_Z},
    people::{Crowd, Dress, Figure, PLAYERS, RAIL_X, person},
};
use oz_arcade::{
    easel::{Surface, around},
    prelude::*,
};
use std::f32::consts::{FRAC_PI_2, PI};

/// Half of it across and deep, and how high it is, in metres.
const HALF: Vec2 = Vec2::new(9.0, 6.5);
const HIGH: f32 = 4.2;
/// The middle of the gate in the wall at the back, and how wide and high that is.
pub const GATE: Vec2 = Vec2::new(-5.6, -6.5);
const GATE_SIZE: Vec2 = Vec2::new(3.4, 3.0);
/// The ladder from the sewer comes up here.
pub const HATCH: Vec2 = Vec2::new(0.9, 3.4);
/// Where one stands to put bags away.
pub const SHELF: Vec2 = Vec2::new(5.2, -4.9);
/// Where the van stops, by its middle.
pub const PARKS_Z: f32 = -2.6;
/// Where all of it is: far from every city, and from the road.
/// On the workbench, where there is room for a gun.
const BENCH: Vec3 = Vec3::new(-0.6, 0.95, -5.72);
pub const DEN: Vec3 = Vec3::new(-1200.0, 0.0, 900.0);
/// From where one sees all of it.
pub const EYE: Vec3 = Vec3::new(-0.9, 3.35, 6.0);
pub const LOOKS_AT: Vec3 = Vec3::new(0.7, 0.7, -3.0);

const BRICK: Vec3 = Vec3::new(0.24, 0.12, 0.085);
const WOOD: Vec3 = Vec3::new(0.30, 0.17, 0.09);
const DARK: Vec3 = Vec3::new(0.045, 0.045, 0.055);
const STEEL: Vec3 = Vec3::new(0.32, 0.34, 0.37);
const WARM: Vec3 = Vec3::new(1.0, 0.70, 0.38);
const GOLD: Vec3 = Vec3::new(1.0, 0.66, 0.18);

/// So many guns are won, not found.
pub const SPECIAL: usize = GUNS.len() - FOUND as usize;

/// How it is at home, as far as one can see it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Home {
    /// Unopened bags, by rarity: they lie on the shelf.
    pub bags: [u32; 5],
    /// How far each station is built.
    pub built: [u8; MANY_STATIONS],
    /// Which special guns hang on the wall.
    pub won: [bool; SPECIAL],
}

/// What can stand, lie or hang in the hideout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// A workbench, and guns on the wall behind it.
    Workbench,
    /// For stash bags: as many lie on it as one has.
    Shelf,
    Bed,
    Lockers,
    Sofa,
    Television,
    CoffeeTable,
    Rug,
    /// A table with a map of the city.
    MapTable,
    Fridge,
    Plant,
    Crates,
    PunchBag,
    /// A bag of light, on a wall.
    Neon,
    /// What one had built, this far. At 0 there are only lines on the floor where it will be.
    Built(Station, u8),
}

impl Piece {
    const ALL: [Piece; 14] = [Piece::Workbench, Piece::Shelf, Piece::Bed, Piece::Lockers, Piece::Sofa, Piece::Television, Piece::CoffeeTable, Piece::Rug, Piece::MapTable, Piece::Fridge, Piece::Plant, Piece::Crates, Piece::PunchBag, Piece::Neon];

    fn shape(self) -> String {
        match self {
            Piece::Built(station, stage) => format!("den_{station:?}{stage}"),
            _ => format!("den_{self:?}"),
        }
    }
    /// How much of the floor it takes, in metres: nothing for what hangs or lies flat.
    pub fn size(self) -> Vec2 {
        match self {
            Piece::Workbench => Vec2::new(3.0, 0.9),
            Piece::Shelf => Vec2::new(3.6, 0.8),
            Piece::Bed => Vec2::new(1.5, 2.3),
            Piece::Lockers => Vec2::new(1.9, 0.6),
            Piece::Sofa => Vec2::new(2.3, 0.95),
            Piece::Television => Vec2::new(1.3, 0.6),
            Piece::CoffeeTable => Vec2::new(1.2, 0.7),
            Piece::MapTable => Vec2::new(1.9, 1.2),
            Piece::Fridge => Vec2::new(0.8, 0.75),
            Piece::Plant => Vec2::splat(0.5),
            Piece::Crates => Vec2::new(1.7, 1.1),
            Piece::PunchBag => Vec2::splat(0.5),
            Piece::Built(Station::Tools, _) => Vec2::new(0.86, 0.72),
            Piece::Built(Station::Clinic, _) => Vec2::new(1.3, 0.6),
            Piece::Built(Station::Armory, _) => Vec2::new(1.4, 0.7),
            Piece::Built(Station::Scanner, _) => Vec2::new(1.5, 0.75),
            Piece::Built(Station::Gym, _) => Vec2::new(1.5, 1.9),
            Piece::Built(Station::Market, _) => Vec2::new(1.9, 1.0),
            Piece::Rug | Piece::Neon => Vec2::ZERO,
        }
    }
    /// The light it gives: from where, in what color, how strong, and how far.
    fn light(self) -> Option<(Vec3, Vec3, f32, f32)> {
        match self {
            Piece::Workbench => Some((Vec3::new(0.0, 2.35, 0.75), Vec3::new(0.88, 0.94, 1.0), 330.0, 5.5)),
            Piece::MapTable => Some((Vec3::new(0.0, 2.15, 0.0), WARM, 900.0, 9.0)),
            Piece::Television => Some((Vec3::new(0.0, 1.1, 1.0), Vec3::new(0.35, 0.60, 1.0), 170.0, 4.5)),
            Piece::Neon => Some((Vec3::new(0.0, 0.0, 0.9), GOLD, 300.0, 6.0)),
            Piece::Bed => Some((Vec3::new(0.95, 1.1, -0.8), WARM, 130.0, 4.0)),
            Piece::Built(Station::Clinic, 1..) => Some((Vec3::new(0.0, 1.7, 0.9), Vec3::new(0.75, 1.0, 0.95), 150.0, 4.0)),
            Piece::Built(Station::Scanner, 1..) => Some((Vec3::new(0.0, 1.4, 0.8), Vec3::new(0.30, 1.0, 0.55), 110.0, 3.5)),
            Piece::Built(Station::Market, 1..) => Some((Vec3::new(0.0, 2.0, 1.0), Vec3::new(1.0, 0.35, 0.85), 220.0, 5.0)),
            Piece::Built(Station::Armory, 2..) => Some((Vec3::new(0.0, 1.9, 0.9), WARM, 110.0, 3.5)),
            _ => None,
        }
    }
}

/// One thing in the hideout. Its front looks along +Z when `yaw` is 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fitting {
    pub piece: Piece,
    /// From the middle of the room, in metres.
    pub at: Vec2,
    /// How high it hangs: 0 for all that stands.
    pub high: f32,
    pub yaw: f32,
}
impl Fitting {
    /// Whether it is in the way of somebody so wide who is there.
    pub fn blocks(&self, at: Vec2, radius: f32) -> bool {
        let size = self.piece.size();
        let off = Vec2::from_angle(self.yaw).rotate(at - self.at).abs() - size * 0.5;
        size != Vec2::ZERO && off.max(Vec2::ZERO).length() < radius
    }
}

const fn stands(piece: Piece, x: f32, z: f32, yaw: f32) -> Fitting {
    Fitting { piece, at: Vec2::new(x, z), high: 0.0, yaw }
}

/// How it is when one moves in.
pub const FURNISHED: [Fitting; 15] = [
    stands(Piece::Workbench, -0.6, -6.0, 0.0),
    stands(Piece::Shelf, 5.2, -6.05, 0.0),
    Fitting { piece: Piece::Neon, at: Vec2::new(5.2, -6.42), high: 3.15, yaw: 0.0 },
    stands(Piece::Bed, 7.75, -2.6, -FRAC_PI_2),
    stands(Piece::Lockers, 8.65, 0.3, -FRAC_PI_2),
    stands(Piece::Rug, 4.9, 0.9, 0.0),
    stands(Piece::Television, 4.9, -1.5, 0.0),
    stands(Piece::CoffeeTable, 4.9, 0.7, 0.0),
    stands(Piece::Sofa, 4.9, 2.2, PI),
    stands(Piece::MapTable, -0.6, -1.6, 0.0),
    stands(Piece::Fridge, 2.25, -6.05, 0.0),
    stands(Piece::Plant, 8.4, 2.4, 0.0),
    stands(Piece::Crates, -8.0, 0.6, FRAC_PI_2),
    stands(Piece::PunchBag, 8.1, -5.2, 0.0),
    stands(Piece::Plant, 3.02, -6.15, 1.0),
];

/// Where each station has its place.
fn plot(station: Station) -> Fitting {
    let piece = Piece::Built(station, 0);
    match station {
        Station::Tools => stands(piece, 1.38, -6.08, 0.0),
        Station::Clinic => stands(piece, 8.65, -4.2, -FRAC_PI_2),
        Station::Armory => stands(piece, -2.95, -6.08, 0.0),
        Station::Scanner => stands(piece, -0.9, 0.35, 0.0),
        Station::Gym => stands(piece, -2.9, 2.6, 0.0),
        Station::Market => stands(piece, -8.4, 3.6, FRAC_PI_2),
    }
}

/// How it is arranged now. All that shows the hideout asks here, so that it is the same place on the way
/// home and behind the menu.
pub fn arranged(home: &Home) -> Vec<Fitting> {
    let built = Station::ALL.map(|s| Fitting { piece: Piece::Built(s, home.built[s as usize].min(TOP_STAGE)), ..plot(s) });
    FURNISHED.into_iter().chain(built).collect()
}

/// From where one looks at a station, and where to: from before it, a little to the side.
fn view_of(station: Station) -> (Vec3, Vec3) {
    let at = plot(station);
    let (front, high) = match station {
        Station::Scanner | Station::Gym => (Vec3::new(1.5, 2.1, 2.9), 0.6),
        Station::Market => (Vec3::new(-0.9, 2.0, 3.6), 1.0),
        _ => (Vec3::new(0.5, 1.9, 3.3), 1.0),
    };
    let turned = Quat::from_rotation_y(at.yaw);
    // (The menu lies over the left of it, so it is looked at from further left.)
    let aside = turned * Vec3::X * -0.95;
    (up(at.at, 0.0) + turned * front + aside, up(at.at, high) + aside)
}

/// From where it is seen behind a page of the menu, and towards what: each has a corner of its own.
pub fn view(page: u8) -> (Vec3, Vec3) {
    match page {
        pages::LOADOUT => (v(1.5, 2.0, -2.9), v(-1.5, 1.45, -6.0)),
        pages::MODIFY => (v(-0.6, 1.38, -4.25), v(-0.6, 1.14, -6.0)),
        pages::THINGS => (v(2.6, 2.1, -2.3), v(4.3, 1.25, -6.0)),
        pages::SCRAP => (v(-3.4, 2.3, 4.4), v(-8.2, 0.8, 0.3)),
        pages::SHOP => (v(1.3, 2.4, 1.3), v(-1.3, 0.8, -2.2)),
        pages::SKILLS => (v(3.9, 2.2, -2.6), v(7.0, 1.3, -5.0)),
        // (What was won hangs over the workbench.)
        pages::CHALLENGES => (v(-1.9, 2.3, -2.5), v(-1.9, 2.75, -6.2)),
        // (The menu lies over the left of it.)
        _ => (EYE, v(-2.1, 0.7, -3.0)),
    }
}

#[expect(clippy::too_many_arguments, reason = "a picture of all there is")]
/// Behind the menu: the van is in, and whoever lives here stands at the map, or looks at the gun on the `bench`. `station`: one that is looked at just now. `seen` is where the picture was
/// taken from before, and glides to where the page wants it.
pub fn behind_menu(easel: &mut Easel, crowd: &mut Crowd, page: u8, seen: &mut Option<(Vec3, Vec3)>, worn: Dress, home: &Home, bench: Option<Arm>, station: Option<Station>, now: f32, dt: f32) {
    const GLIDE: f32 = 3.5;
    draw(easel, DEN, &arranged(home), home, 0.0, now);
    crate::cars::put_van(easel, Transform::from_translation(DEN + up(Vec2::new(GATE.x, PARKS_Z), 0.0)), 0.0);
    if let Some(arm) = bench {
        // (It turns a little this way and that, so that one sees all of it; and a light of its own is on it.)
        let at = DEN + BENCH + Vec3::Y * 0.44;
        pictures::on_bench(easel, &arm, Transform::from_translation(at).with_rotation(Quat::from_rotation_y((now * 0.5).sin() * 0.32)).with_scale(Vec3::splat(0.52)));
        easel.lamp(at + v(0.5, 0.75, 1.1), v(1.0, 0.90, 0.76), 260.0, 4.0);
    } else {
        let at = Vec2::new(DEN.x - 0.6, DEN.z - 2.65);
        person(easel, crowd, &worn, &Figure { who: PLAYERS, at, ..default() }, now, dt);
    }
    let (to, k) = (station.map_or(view(page), view_of), 1.0 - (-dt * GLIDE).exp());
    let (eye, looks) = seen.map_or(to, |was| (was.0.lerp(to.0, k), was.1.lerp(to.1, k)));
    *seen = Some((eye, looks));
    let drift = v((now * 0.21).sin() * 0.25, (now * 0.17).sin() * 0.06, 0.0);
    easel.eye = Transform::from_translation(DEN + eye + drift).looking_at(DEN + looks, Vec3::Y);
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Where the nth bag lies on the shelf, from the shelf's foot.
fn slot(n: usize) -> Vec3 {
    const ROW: usize = 4;
    v((n % ROW) as f32 * 0.86 - 1.29, [0.92, 1.67, 0.17][n / ROW % 3], 0.0)
}
const SLOTS: usize = 12;

/// Where the nth special gun hangs, over the workbench, and how large it is there.
fn trophy(n: usize) -> Vec3 {
    const ROW: usize = 3;
    v(-1.55 + (n % ROW) as f32 * 0.95, [3.24, 2.86][n / ROW % 2], -6.40)
}
const TROPHY: f32 = 0.42;

/// All of it, with the middle of its floor at `stage`. `open`: how far the gate is up.
pub fn draw(easel: &mut Easel, stage: Vec3, fittings: &[Fitting], home: &Home, open: f32, now: f32) {
    easel.put("den", Transform::from_translation(stage), Paint::Own);
    // (It rolls up: what is left of it hangs from the top.)
    let gate = Transform::from_translation(stage + up(GATE, GATE_SIZE.y)).with_scale(v(1.0, 1.0 - 0.96 * open, 1.0));
    easel.put("den_gate", gate, Paint::Own);
    for f in fittings {
        let at = Transform::from_translation(stage + up(f.at, f.high)).with_rotation(Quat::from_rotation_y(f.yaw));
        easel.put(&f.piece.shape(), at, Paint::Own);
        if let Some((off, color, power, reach)) = f.piece.light() {
            // (Pictures move on the television, and neon is never quite still.)
            let k = match f.piece {
                Piece::Television => 0.75 + 0.25 * (now * 3.1).sin() * (now * 7.7).sin(),
                Piece::Neon => 0.92 + 0.08 * (now * 23.0).sin(),
                _ => 1.0,
            };
            easel.lamp(at * off, color, power * k, reach);
        }
        if f.piece == Piece::Shelf {
            // (The best ones first: they are what one wants to see.)
            let bags = (0..5).rev().flat_map(|i| std::iter::repeat_n(i, home.bags[i] as usize));
            for (n, rarity) in bags.take(SLOTS).enumerate() {
                easel.put("duffel", at * Transform::from_translation(slot(n)).with_rotation(Quat::from_rotation_y(0.12 * ((n * 7 % 5) as f32 - 2.0))).with_scale(Vec3::splat(0.78)), Paint::Tint(Rarity::of(rarity).color() * 0.7 + 0.03));
            }
        }
    }
    for (i, _) in home.won.iter().enumerate().filter(|(_, won)| **won) {
        let at = Transform::from_translation(stage + trophy(i)).with_scale(Vec3::splat(TROPHY));
        pictures::on_bench(easel, &Arm::own(FOUND + i as u8), at);
    }
    easel.lamp(stage + v(4.9, 3.0, 2.0), WARM, 1_000.0, 11.0);
    easel.lamp(stage + v(-5.6, 3.3, -0.8), v(0.80, 0.90, 1.0), 800.0, 11.0);
}

/// The shapes all this is made of.
pub fn shapes(easel: &mut Easel) {
    let mut add = |name: String, make: &dyn Fn(&mut Sculpt)| {
        let mut s = Sculpt::new();
        make(&mut s);
        s.plain();
        easel.shape(name, s);
    };
    add("den".into(), &garage);
    add("den_gate".into(), &|s| {
        // (From its upper edge down.)
        s.of(Surface::Sheet).block(v(0.0, -GATE_SIZE.y * 0.5, 0.0), v(GATE_SIZE.x, GATE_SIZE.y, 0.08), v(0.20, 0.23, 0.26));
        for i in 0..10 {
            s.block(v(0.0, -0.15 - i as f32 * 0.3, 0.05), v(GATE_SIZE.x, 0.05, 0.05), v(0.13, 0.15, 0.17));
        }
        s.of(Surface::Chipped).block(v(0.0, -GATE_SIZE.y + 0.08, 0.05), v(GATE_SIZE.x, 0.16, 0.08), v(0.60, 0.42, 0.04));
    });
    for piece in Piece::ALL {
        add(piece.shape(), &|s| furniture(s, piece));
    }
    for station in Station::ALL {
        for stage in 0..=TOP_STAGE {
            let piece = Piece::Built(station, stage);
            add(piece.shape(), &|s| if stage == 0 { lines(s, piece.size()) } else { built(s, station, stage) });
        }
    }
}

fn garage(s: &mut Sculpt) {
    let (w, d) = (HALF.x, HALF.y);
    s.of(Surface::Concrete).block(v(0.0, -0.1, 0.0), v(w * 2.0, 0.2, d * 2.0), v(0.15, 0.145, 0.14));
    // Yellow lines where the van belongs, and what it has lost there.
    for x in [-1.65, 1.65] {
        s.of(Surface::Chipped).block(v(GATE.x + x, 0.004, -2.8), v(0.10, 0.012, 7.2), v(0.55, 0.38, 0.04));
    }
    s.wet(Surface::Concrete).rod(v(GATE.x + 0.3, 0.0, -1.0), v(GATE.x + 0.3, 0.006, -1.0), 0.6, 0.6, v(0.03, 0.03, 0.035));
    // Walls: brick, darker below; the one at the back has a hole for the gate.
    s.of(Surface::Brick);
    let (left, right) = (GATE.x - GATE_SIZE.x * 0.5, GATE.x + GATE_SIZE.x * 0.5);
    s.block(v((left - w) * 0.5, HIGH * 0.5, -d - 0.15), v(left + w, HIGH, 0.3), BRICK);
    s.block(v((right + w) * 0.5, HIGH * 0.5, -d - 0.15), v(w - right, HIGH, 0.3), BRICK);
    s.block(v(GATE.x, (GATE_SIZE.y + HIGH) * 0.5, -d - 0.15), v(GATE_SIZE.x, HIGH - GATE_SIZE.y, 0.3), BRICK);
    s.block(v(0.0, HIGH * 0.5, d + 0.15), v(w * 2.0, HIGH, 0.3), BRICK);
    for x in [-1.0, 1.0] {
        s.block(v(x * (w + 0.15), HIGH * 0.5, 0.0), v(0.3, HIGH, d * 2.0 + 0.6), BRICK);
        s.of(Surface::Chipped).block(v(x * (w - 0.01), 0.6, 0.0), v(0.03, 1.2, d * 2.0), v(0.09, 0.14, 0.14)).of(Surface::Brick);
    }
    s.of(Surface::Chipped).block(v((right + w) * 0.5, 0.6, -d + 0.01), v(w - right, 1.2, 0.03), v(0.09, 0.14, 0.14));
    // The frame of the gate, in warning stripes.
    for i in 0..10 {
        let tint = if i % 2 == 0 { v(0.60, 0.42, 0.04) } else { DARK };
        for x in [left - 0.09, right + 0.09] {
            s.block(v(x, 0.15 + i as f32 * 0.3, -d + 0.04), v(0.18, 0.3, 0.12), tint);
        }
    }
    // The roof: sheet metal on beams, and a pipe along it.
    s.of(Surface::Sheet).block(v(0.0, HIGH + 0.08, 0.0), v(w * 2.0 + 0.6, 0.16, d * 2.0 + 0.6), v(0.10, 0.10, 0.11));
    for z in [-4.4, -1.4, 1.6, 4.6] {
        s.of(Surface::Corroded).block(v(0.0, HIGH - 0.14, z), v(w * 2.0, 0.28, 0.16), v(0.16, 0.09, 0.06));
    }
    s.metal(Surface::Grime).rod(v(-w, HIGH - 0.5, -d + 0.25), v(w, HIGH - 0.5, -d + 0.25), 0.07, 0.07, STEEL * 0.6).rod(v(2.9, 0.0, -d + 0.2), v(2.9, HIGH - 0.5, -d + 0.2), 0.05, 0.05, STEEL * 0.6);
    // Lamps on cords: over the van, and where one sits.
    for (x, y, z) in [(GATE.x, 3.45, -0.8), (4.9, 3.15, 2.0)] {
        s.of(Surface::Grime).rod(v(x, HIGH, z), v(x, y + 0.1, z), 0.012, 0.012, DARK).rod(v(x, y, z), v(x, y + 0.16, z), 0.30, 0.07, v(0.08, 0.16, 0.14));
        s.glow(6.0).ball(v(x, y - 0.02, z), Vec3::splat(0.09), WARM).plain();
    }
    // A string of small ones, from wall to wall, hanging through.
    const BULBS: usize = 23;
    let string = |i: usize| {
        let k = i as f32 / (BULBS - 1) as f32;
        let sag = (k * 3.0).fract() * 2.0 - 1.0;
        v(-w + 0.1 + k * (w * 2.0 - 0.2), HIGH - 0.72 + 0.34 * sag * sag, -3.4 + 1.2 * (k * 4.0).sin())
    };
    for i in 0..BULBS {
        if i > 0 {
            s.of(Surface::Grime).rod(string(i - 1), string(i), 0.008, 0.008, DARK);
        }
        s.glow(3.2).gem(string(i) - Vec3::Y * 0.05, Vec3::splat(0.045), [WARM, v(1.0, 0.40, 0.22), v(0.35, 0.85, 0.75)][i % 3]).plain();
    }
    // The hatch: a hole with a rim, its lid beside it, and the top of a ladder.
    let h = up(HATCH, 0.0);
    s.rod(h, h + Vec3::Y * 0.012, 0.56, 0.56, Vec3::splat(0.004));
    s.metal(Surface::Grime).ring(h + Vec3::Y * 0.02, Vec3::Y, 0.60, 0.05, v(0.45, 0.33, 0.05)).rod(h + v(-1.25, 0.0, 0.25), h + v(-1.25, 0.07, 0.25), 0.60, 0.60, v(0.12, 0.12, 0.13));
    // (One comes up between its sides: over the floor it has no rungs.)
    for x in [-RAIL_X, RAIL_X] {
        let foot = Vec3::new(HATCH.x + x, 0.0, LADDER_Z);
        s.rod(foot, foot + Vec3::Y * LADDER_HIGH, 0.026, 0.026, v(0.60, 0.45, 0.06)).ball(foot + Vec3::Y * LADDER_HIGH, Vec3::splat(0.034), v(0.60, 0.45, 0.06));
    }
    // Posters and a clock, so that the walls say that somebody lives here.
    for (x, y, tint) in [(7.6, 2.4, v(0.45, 0.10, 0.08)), (8.3, 2.2, v(0.08, 0.22, 0.34))] {
        s.of(Surface::Paper).block(v(x, y, -d + 0.02), v(0.56, 0.8, 0.02), tint).block(v(x, y + 0.1, -d + 0.035), v(0.34, 0.34, 0.01), v(0.75, 0.68, 0.50));
    }
    s.of(Surface::Enamel).rod(v(2.25, 2.75, -d), v(2.25, 2.75, -d + 0.06), 0.24, 0.24, Vec3::splat(0.6)).plain().block(v(2.25, 2.82, -d + 0.07), v(0.02, 0.15, 0.01), DARK).block(v(2.31, 2.75, -d + 0.07), v(0.12, 0.02, 0.01), DARK);
}

/// Chalk on the floor: something will stand here.
fn lines(s: &mut Sculpt, size: Vec2) {
    const WIDE: f32 = 0.05;
    let chalk = v(0.50, 0.46, 0.30);
    s.of(Surface::Chipped);
    for side in [-0.5, 0.5] {
        s.block(v(0.0, 0.006, side * (size.y - WIDE)), v(size.x, 0.008, WIDE), chalk);
        s.block(v(side * (size.x - WIDE), 0.006, 0.0), v(WIDE, 0.008, size.y - WIDE * 2.0), chalk);
    }
    for turn in [-0.5, 0.5] {
        s.block_at(Transform::from_xyz(0.0, 0.006, 0.0).with_rotation(Quat::from_rotation_y(turn * FRAC_PI_2)), v(0.42, 0.006 + turn * 0.004, WIDE), chalk);
    }
}

/// A station: whatever it has at one level it still has at the next.
fn built(s: &mut Sculpt, station: Station, stage: u8) {
    let red = v(0.42, 0.06, 0.04);
    match station {
        Station::Tools => {
            // A chest of drawers on wheels; then a grinder on it; then a whole board of tools.
            s.of(Surface::Panel).block(v(0.0, 0.52, 0.0), v(0.80, 0.80, 0.62), red);
            for i in 0..4 {
                s.metal(Surface::Grime).block(v(0.0, 0.24 + i as f32 * 0.19, 0.317), v(0.72, 0.15, 0.02), red * 1.5).block(v(0.0, 0.28 + i as f32 * 0.19, 0.335), v(0.40, 0.025, 0.03), STEEL);
            }
            for (x, z) in [(-0.32, -0.22), (0.32, -0.22), (-0.32, 0.22), (0.32, 0.22)] {
                s.of(Surface::Tread).rod(v(x - 0.03, 0.06, z), v(x + 0.03, 0.06, z), 0.06, 0.06, DARK);
            }
            s.of(Surface::Tread).block(v(0.0, 0.93, 0.0), v(0.82, 0.03, 0.64), DARK);
            if stage >= 2 {
                s.metal(Surface::Panel).rod(v(-0.16, 1.14, 0.02), v(0.16, 1.14, 0.02), 0.095, 0.095, v(0.10, 0.28, 0.16)).block(v(0.0, 1.0, 0.02), v(0.22, 0.12, 0.2), v(0.10, 0.28, 0.16));
                for x in [-0.23, 0.23] {
                    s.of(Surface::Concrete).rod(v(x - 0.03, 1.14, 0.02), v(x + 0.03, 1.14, 0.02), 0.13, 0.13, Vec3::splat(0.36));
                }
            }
            if stage >= 3 {
                s.of(Surface::Planks).block(v(0.0, 1.78, -0.33), v(0.80, 0.90, 0.04), WOOD * 1.1);
                for i in 0..5 {
                    let (x, long) = (-0.30 + i as f32 * 0.15, 0.34 - 0.05 * (i % 3) as f32);
                    s.metal(Surface::Grime).block(v(x, 1.98 - long * 0.3, -0.29), v(0.035, long, 0.03), STEEL * 1.3).block(v(x, 2.02, -0.285), v(0.085, 0.07, 0.03), STEEL);
                    s.of(Surface::Chipped).block(v(x, 1.55, -0.29), v(0.05, 0.20, 0.035), if i % 2 == 0 { v(0.60, 0.42, 0.04) } else { red });
                }
                s.glow(4.0).block(v(0.0, 2.27, -0.22), v(0.70, 0.03, 0.06), v(0.88, 0.94, 1.0)).plain();
            }
        }
        Station::Clinic => {
            // A cabinet with a cross; then bottles in it and a drip; then a fridge for the cures, glowing.
            let white = v(0.58, 0.62, 0.60);
            s.of(Surface::Enamel).block(v(-0.28, 0.48, 0.0), v(0.70, 0.96, 0.5), white).plain().block(v(-0.28, 0.50, 0.255), v(0.012, 0.86, 0.01), DARK);
            s.of(Surface::Enamel).block(v(-0.28, 1.62, -0.10), v(0.70, 0.70, 0.30), white);
            for size in [v(0.32, 0.10, 0.02), v(0.10, 0.32, 0.02)] {
                s.glow(2.2).block(v(-0.28, 1.64, 0.062 + size.x * 0.01), size, v(0.85, 0.06, 0.05)).plain();
            }
            s.metal(Surface::Grime).block(v(-0.28, 0.98, 0.0), v(0.74, 0.03, 0.54), STEEL);
            if stage >= 2 {
                for (i, tint) in [v(0.10, 0.45, 0.30), v(0.55, 0.30, 0.05), v(0.12, 0.25, 0.55), v(0.55, 0.50, 0.45)].into_iter().enumerate() {
                    let x = -0.54 + i as f32 * 0.16;
                    s.of(Surface::Enamel).rod(v(x, 0.99, 0.10), v(x, 1.13 + 0.03 * (i % 2) as f32, 0.10), 0.05, 0.05, tint).rod(v(x, 1.12, 0.10), v(x, 1.20, 0.10), 0.025, 0.025, Vec3::splat(0.7));
                }
                s.metal(Surface::Grime).rod(v(0.50, 0.0, 0.12), v(0.50, 1.85, 0.12), 0.016, 0.016, STEEL).rod(v(0.38, 1.85, 0.12), v(0.62, 1.85, 0.12), 0.012, 0.012, STEEL).rod(v(0.36, 0.03, 0.12), v(0.64, 0.03, 0.12), 0.02, 0.02, STEEL);
                s.glow(0.5).ball(v(0.60, 1.66, 0.12), v(0.07, 0.13, 0.03), v(0.55, 0.10, 0.10)).plain();
            }
            if stage >= 3 {
                s.of(Surface::Enamel).block(v(0.35, 0.42, -0.06), v(0.48, 0.84, 0.44), v(0.20, 0.23, 0.25)).glow(2.4).block(v(0.35, 0.45, 0.168), v(0.36, 0.62, 0.012), v(0.10, 0.55, 0.50)).plain();
                for i in 0..6 {
                    let (x, y) = (0.24 + (i % 3) as f32 * 0.11, 0.24 + (i / 3) as f32 * 0.30);
                    s.glow(3.5).rod(v(x, y, 0.19), v(x, y + 0.16, 0.19), 0.028, 0.028, v(0.25, 1.0, 0.60)).plain();
                }
            }
        }
        Station::Armory => {
            // Ammunition boxes; then a rack with rifles; then a steel safe full of it beside them.
            let olive = v(0.13, 0.17, 0.08);
            for (x, y, z) in [(-0.45, 0.13, 0.06), (-0.45, 0.39, 0.02), (0.0, 0.13, 0.08), (-0.02, 0.39, 0.06)] {
                s.metal(Surface::Chipped).block(v(x, y, z), v(0.40, 0.25, 0.24), olive * (1.0 + y)).block(v(x, y + 0.125, z), v(0.42, 0.03, 0.26), olive * 0.7).block(v(x, y + 0.155, z), v(0.14, 0.03, 0.04), STEEL);
                s.of(Surface::Plain).block(v(x, y, z + 0.123), v(0.20, 0.06, 0.006), v(0.62, 0.50, 0.10));
            }
            if stage >= 2 {
                s.of(Surface::Planks).block(v(-0.22, 1.45, -0.31), v(0.94, 1.5, 0.05), WOOD * 0.8).block(v(-0.22, 0.78, -0.20), v(0.94, 0.06, 0.22), WOOD).block(v(-0.22, 1.72, -0.24), v(0.94, 0.07, 0.10), WOOD);
                for i in 0..4 {
                    let x = -0.58 + i as f32 * 0.24;
                    s.metal(Surface::Grime).rod(v(x, 1.20, -0.20), v(x, 2.02, -0.22), 0.016, 0.016, STEEL * 0.7).block(v(x, 1.32, -0.20), v(0.05, 0.34, 0.07), DARK * 1.5).block(v(x + 0.0, 1.20, -0.13), v(0.04, 0.10, 0.10), DARK * 1.4);
                    s.of(Surface::Planks).block(v(x, 0.98, -0.19), v(0.05, 0.34, 0.11), WOOD * 1.2);
                }
            }
            if stage >= 3 {
                s.metal(Surface::Panel).block(v(0.49, 0.90, 0.0), v(0.40, 1.8, 0.62), v(0.10, 0.12, 0.14)).block(v(0.49, 0.90, 0.315), v(0.33, 1.68, 0.02), v(0.15, 0.17, 0.20));
                s.ring(v(0.49, 1.0, 0.36), Vec3::Z, 0.085, 0.014, STEEL * 1.4).rod(v(0.49, 1.0, 0.32), v(0.49, 1.0, 0.37), 0.02, 0.02, STEEL);
                s.glow(3.0).ball(v(0.49, 1.26, 0.33), Vec3::splat(0.018), v(0.2, 1.0, 0.3)).plain();
            }
        }
        Station::Scanner => {
            // A radio on a desk; then screens; then a mast with a dish.
            s.of(Surface::Planks).block(v(0.0, 0.72, 0.0), v(1.5, 0.06, 0.72), WOOD * 0.8);
            for x in [-0.66, 0.66] {
                s.metal(Surface::Grime).block(v(x, 0.35, 0.0), v(0.06, 0.69, 0.62), STEEL * 0.5);
            }
            s.metal(Surface::Panel).block(v(-0.42, 0.88, -0.05), v(0.50, 0.26, 0.34), DARK * 1.8).glow(2.6).block(v(-0.42, 0.93, 0.126), v(0.30, 0.07, 0.01), v(0.25, 1.0, 0.45)).plain();
            for i in 0..4 {
                s.metal(Surface::Plain).rod(v(-0.60 + i as f32 * 0.12, 0.81, 0.12), v(-0.60 + i as f32 * 0.12, 0.81, 0.15), 0.022, 0.022, STEEL);
            }
            s.metal(Surface::Grime).rod(v(-0.62, 1.01, -0.14), v(-0.70, 1.55, -0.18), 0.008, 0.004, STEEL);
            if stage >= 2 {
                for (x, turn) in [(0.08, 0.15), (0.50, -0.20)] {
                    let at = |off: Vec3| Transform::from_xyz(x, 1.02, -0.08).with_rotation(Quat::from_rotation_y(turn)) * Transform::from_translation(off);
                    s.of(Surface::Panel).block_at(at(Vec3::ZERO), v(0.40, 0.32, 0.20), DARK * 1.5).block_at(at(v(0.0, -0.20, 0.0)), v(0.16, 0.10, 0.14), DARK);
                    s.glow(1.8).block_at(at(v(0.0, 0.0, 0.103)), v(0.33, 0.25, 0.01), v(0.05, 0.30, 0.16)).glow(4.0).block_at(at(v(-0.06, 0.04, 0.110)), v(0.03, 0.03, 0.01), v(1.0, 0.20, 0.12)).block_at(at(v(0.09, -0.05, 0.110)), v(0.03, 0.03, 0.01), v(1.0, 0.20, 0.12)).plain();
                }
            }
            if stage >= 3 {
                s.metal(Surface::Grime).rod(v(0.70, 0.0, -0.31), v(0.70, 2.05, -0.31), 0.022, 0.018, STEEL).rod(v(0.70, 1.92, -0.31), v(0.58, 2.00, -0.10), 0.05, 0.24, STEEL * 1.3).rod(v(0.58, 2.00, -0.10), v(0.52, 2.04, 0.02), 0.01, 0.01, STEEL);
                s.glow(5.0).ball(v(0.70, 2.08, -0.31), Vec3::splat(0.028), v(1.0, 0.12, 0.08)).plain();
            }
        }
        Station::Gym => {
            // A mat with dumbbells; then a bench with a bar over it; then twice the iron, and a rack of it.
            s.of(Surface::Tread).block(v(0.0, 0.012, 0.0), v(1.5, 0.024, 1.9), v(0.05, 0.06, 0.08));
            let bell = |s: &mut Sculpt, x: f32, y: f32, z: f32, size: f32| {
                s.metal(Surface::Grime).rod(v(x - 0.14, y, z), v(x + 0.14, y, z), 0.016, 0.016, STEEL);
                for side in [-1.0, 1.0] {
                    s.rod(v(x + side * 0.09, y, z), v(x + side * 0.17, y, z), size, size, DARK * 1.8);
                }
            };
            bell(s, 0.48, 0.094, 0.72, 0.07);
            bell(s, 0.50, 0.094, 0.50, 0.07);
            bell(s, -0.50, 0.104, 0.74, 0.08);
            if stage >= 2 {
                s.of(Surface::Fabric).block(v(0.0, 0.45, 0.10), v(0.30, 0.09, 1.2), v(0.34, 0.05, 0.04));
                for z in [-0.38, 0.58] {
                    s.metal(Surface::Grime).block(v(0.0, 0.21, z), v(0.06, 0.40, 0.06), STEEL * 0.7).block(v(0.0, 0.05, z), v(0.46, 0.05, 0.06), STEEL * 0.7);
                }
                for x in [-0.42, 0.42] {
                    s.rod(v(x, 0.02, -0.58), v(x, 1.10, -0.58), 0.026, 0.026, STEEL * 0.8).block(v(x, 1.0, -0.54), v(0.05, 0.05, 0.12), STEEL);
                }
                s.rod(v(-0.74, 1.05, -0.52), v(0.74, 1.05, -0.52), 0.014, 0.014, STEEL * 1.5);
                let plates = if stage >= 3 { 3 } else { 1 };
                for side in [-1.0, 1.0] {
                    for i in 0..plates {
                        let x = side * (0.54 + i as f32 * 0.07);
                        s.of(Surface::Tread).rod(v(x - 0.022, 1.05, -0.52), v(x + 0.022, 1.05, -0.52), 0.21 - i as f32 * 0.03, 0.21 - i as f32 * 0.03, [DARK * 1.4, v(0.45, 0.06, 0.04), v(0.55, 0.40, 0.04)][i]).metal(Surface::Grime);
                    }
                }
            }
            if stage >= 3 {
                for y in [0.22, 0.52] {
                    s.metal(Surface::Grime).block(v(-0.58, y, -0.10), v(0.28, 0.03, 0.80), STEEL * 0.6);
                    for i in 0..3 {
                        bell(s, -0.58, y + 0.085, -0.38 + i as f32 * 0.28, 0.07);
                    }
                }
                for z in [-0.48, 0.28] {
                    s.metal(Surface::Grime).block(v(-0.70, 0.30, z), v(0.04, 0.58, 0.04), STEEL * 0.6);
                }
            }
        }
        Station::Market => {
            // A counter of crates with a phone; then a till and goods; then a roof of cloth and a sign.
            let pink = v(1.0, 0.25, 0.75);
            s.of(Surface::Planks).block(v(-0.45, 0.42, 0.10), v(0.88, 0.84, 0.60), v(0.20, 0.15, 0.09)).block(v(0.47, 0.42, 0.10), v(0.90, 0.84, 0.60), v(0.16, 0.13, 0.09)).block(v(0.0, 0.87, 0.10), v(1.88, 0.06, 0.70), WOOD * 1.1);
            for x in [-0.45, 0.47] {
                s.of(Surface::Chipped).block(v(x, 0.42, 0.408), v(0.90, 0.10, 0.02), v(0.10, 0.08, 0.05));
            }
            s.of(Surface::Panel).block(v(-0.66, 0.95, 0.12), v(0.22, 0.10, 0.20), red).block(v(-0.66, 1.03, 0.12), v(0.28, 0.05, 0.07), red * 1.4);
            s.glow(2.5).ball(v(-0.60, 0.99, 0.225), Vec3::splat(0.014), v(0.2, 1.0, 0.3)).plain();
            if stage >= 2 {
                s.metal(Surface::Panel).block(v(0.60, 1.02, 0.05), v(0.34, 0.24, 0.30), v(0.12, 0.12, 0.14)).block_at(Transform::from_xyz(0.60, 1.18, 0.02).with_rotation(Quat::from_rotation_x(-0.5)), v(0.28, 0.14, 0.04), v(0.16, 0.16, 0.19)).glow(2.5).block_at(Transform::from_xyz(0.60, 1.19, 0.045).with_rotation(Quat::from_rotation_x(-0.5)), v(0.20, 0.06, 0.012), v(0.25, 1.0, 0.45)).plain();
                for i in 0..5 {
                    let (x, y) = (-0.28 + (i % 3) as f32 * 0.17 + (i / 3) as f32 * 0.08, 0.93 + (i / 3) as f32 * 0.062);
                    s.of(Surface::Paper).block(v(x, y, 0.16), v(0.15, 0.055, 0.075), v(0.16, 0.34, 0.16)).block(v(x, y, 0.16), v(0.035, 0.060, 0.080), v(0.55, 0.50, 0.36));
                }
            }
            if stage >= 3 {
                for x in [-0.90, 0.90] {
                    s.metal(Surface::Grime).rod(v(x, 0.0, -0.42), v(x, 2.25, -0.42), 0.025, 0.025, STEEL * 0.7).rod(v(x, 0.90, 0.38), v(x, 1.98, 0.38), 0.022, 0.022, STEEL * 0.7);
                }
                let slope = Quat::from_rotation_x(0.33);
                for i in 0..8 {
                    let x = -0.84 + i as f32 * 0.24;
                    s.of(Surface::Fabric).block_at(Transform::from_xyz(x, 2.12, 0.0).with_rotation(slope), v(0.235, 0.03, 1.0), if i % 2 == 0 { v(0.30, 0.05, 0.20) } else { v(0.50, 0.46, 0.42) });
                }
                // (A dollar out of light.)
                s.glow(5.0);
                for (a, b) in [((0.11, 0.15), (-0.11, 0.15)), ((-0.11, 0.15), (-0.11, 0.0)), ((-0.11, 0.0), (0.11, 0.0)), ((0.11, 0.0), (0.11, -0.15)), ((0.11, -0.15), (-0.11, -0.15)), ((0.0, 0.22), (0.0, -0.22))] {
                    s.rod(v(a.0, 1.55 + a.1, -0.40), v(b.0, 1.55 + b.1, -0.40), 0.016, 0.016, pink);
                }
                s.plain();
            }
        }
    }
}

fn furniture(s: &mut Sculpt, piece: Piece) {
    match piece {
        Piece::Workbench => {
            s.of(Surface::Planks).block(v(0.0, 0.9, 0.0), v(3.0, 0.10, 0.85), WOOD);
            for x in [-1.3, 1.3] {
                s.of(Surface::Panel).block(v(x, 0.43, 0.0), v(0.32, 0.85, 0.75), v(0.36, 0.05, 0.04));
            }
            // The board behind it: guns, and tools.
            s.of(Surface::Planks).block(v(0.0, 1.85, -0.44), v(2.9, 1.3, 0.05), WOOD * 0.6);
            for (y, long) in [(2.30, 0.95), (1.95, 0.80)] {
                for x in [-0.72, 0.72] {
                    s.metal(Surface::Grime).block(v(x, y, -0.38), v(long, 0.09, 0.05), DARK * 1.4).block(v(x - long * 0.36, y - 0.06, -0.38), v(long * 0.25, 0.14, 0.05), WOOD * 0.7).block(v(x - 0.05, y - 0.12, -0.38), v(0.06, 0.17, 0.05), DARK * 1.4).rod(v(x + long * 0.4, y + 0.01, -0.38), v(x + long * 0.68, y + 0.01, -0.38), 0.016, 0.016, STEEL * 0.6);
                }
            }
            for i in 0..7 {
                s.metal(Surface::Grime).block(v(-1.1 + i as f32 * 0.36, 1.48, -0.39), v(0.05, 0.24 - 0.02 * (i % 3) as f32, 0.04), STEEL).of(Surface::Chipped).block(v(-1.1 + i as f32 * 0.36, 1.37, -0.38), v(0.07, 0.10, 0.05), v(0.5, 0.10, 0.05));
            }
            // What is being worked on, a vice, and the lamp over it.
            s.metal(Surface::Grime).block_at(Transform::from_xyz(-0.2, 1.0, 0.08).with_rotation(Quat::from_rotation_y(0.3)), v(0.7, 0.08, 0.07), DARK * 1.5).block(v(1.15, 1.05, 0.2), v(0.2, 0.22, 0.3), v(0.10, 0.20, 0.34));
            s.of(Surface::Panel).block(v(-1.05, 1.08, -0.05), v(0.42, 0.26, 0.26), v(0.50, 0.33, 0.06));
            s.block(v(0.0, 2.62, 0.15), v(1.5, 0.06, 0.18), DARK).glow(4.5).block(v(0.0, 2.58, 0.15), v(1.4, 0.03, 0.10), v(0.88, 0.94, 1.0));
        }
        Piece::Shelf => {
            for x in [-1.75, 0.0, 1.75] {
                for z in [-0.34, 0.34] {
                    s.metal(Surface::Grime).block(v(x, 1.15, z), v(0.06, 2.3, 0.06), STEEL * 0.7);
                }
            }
            for y in [0.12, 0.87, 1.62, 2.3] {
                s.of(Surface::Planks).block(v(0.0, y, 0.0), v(3.55, 0.05, 0.74), WOOD * 0.9);
            }
        }
        Piece::Bed => {
            s.metal(Surface::Grime);
            for (x, z) in [(-0.68, -1.1), (0.68, -1.1), (-0.68, 1.1), (0.68, 1.1)] {
                s.rod(v(x, 0.0, z), v(x, if z < 0.0 { 0.95 } else { 0.6 }, z), 0.03, 0.03, STEEL * 0.7);
            }
            s.rod(v(-0.68, 0.92, -1.1), v(0.68, 0.92, -1.1), 0.025, 0.025, STEEL * 0.7);
            s.of(Surface::Fabric).block(v(0.0, 0.42, 0.0), v(1.34, 0.22, 2.2), v(0.50, 0.48, 0.42)).block(v(0.0, 0.50, 0.35), v(1.42, 0.14, 1.5), v(0.13, 0.20, 0.14)).block(v(0.0, 0.58, -0.82), v(0.8, 0.14, 0.42), Vec3::splat(0.6));
            // A crate with a lamp on it.
            s.of(Surface::Planks).block(v(0.98, 0.26, -0.85), v(0.42, 0.52, 0.42), WOOD).of(Surface::Grime).rod(v(0.98, 0.52, -0.85), v(0.98, 0.8, -0.85), 0.02, 0.02, DARK).glow(3.0).rod(v(0.98, 0.78, -0.85), v(0.98, 0.98, -0.85), 0.15, 0.08, WARM);
        }
        Piece::Lockers => {
            for i in 0..3 {
                let x = -0.62 + i as f32 * 0.62;
                s.of(Surface::Panel).block(v(x, 1.0, 0.0), v(0.59, 2.0, 0.55), [v(0.12, 0.22, 0.24), v(0.12, 0.22, 0.24), v(0.30, 0.10, 0.06)][i]);
                for y in [1.55, 1.64, 1.73] {
                    s.of(Surface::Plain).block(v(x, y, 0.28), v(0.34, 0.025, 0.01), DARK);
                }
                s.block(v(x + 0.2, 1.05, 0.29), v(0.04, 0.14, 0.03), STEEL);
            }
        }
        Piece::Sofa => {
            let hue = v(0.26, 0.11, 0.06);
            s.of(Surface::Fabric).block(v(0.0, 0.28, 0.06), v(2.2, 0.36, 0.84), hue).block(v(0.0, 0.66, -0.36), v(2.2, 0.64, 0.24), hue * 0.85);
            for x in [-1.02, 1.02] {
                s.block(v(x, 0.44, 0.06), v(0.22, 0.50, 0.86), hue * 0.85);
            }
            for x in [-0.45, 0.45] {
                s.block(v(x, 0.50, 0.08), v(0.86, 0.14, 0.72), hue * 1.25);
            }
            s.block_at(Transform::from_xyz(0.66, 0.72, -0.10).with_rotation(Quat::from_rotation_z(0.4)), v(0.42, 0.42, 0.14), v(0.50, 0.34, 0.06));
        }
        Piece::Television => {
            s.of(Surface::Planks).block(v(0.0, 0.25, 0.0), v(1.3, 0.5, 0.55), WOOD * 0.8).of(Surface::Panel).block(v(0.0, 0.89, -0.04), v(1.05, 0.76, 0.42), DARK * 1.3);
            s.glow(1.8).block(v(-0.1, 0.90, 0.18), v(0.74, 0.56, 0.02), v(0.22, 0.45, 0.80)).block(v(-0.1, 0.80, 0.192), v(0.74, 0.20, 0.01), v(0.10, 0.50, 0.30)).of(Surface::Plain).glow(0.0);
            for y in [0.78, 0.95] {
                s.rod(v(0.40, y, 0.16), v(0.40, y, 0.20), 0.04, 0.04, STEEL);
            }
            for x in [-1.0, 1.0] {
                s.metal(Surface::Grime).rod(v(0.0, 1.27, 0.0), v(x * 0.34, 1.72, -0.05), 0.010, 0.006, STEEL);
            }
        }
        Piece::CoffeeTable => {
            s.of(Surface::Planks).block(v(0.0, 0.34, 0.0), v(1.2, 0.08, 0.7), WOOD);
            for x in [-0.45, 0.0, 0.45] {
                s.block(v(x, 0.15, 0.0), v(0.10, 0.30, 0.62), WOOD * 0.7);
            }
            s.of(Surface::Enamel).rod(v(-0.35, 0.38, 0.1), v(-0.35, 0.49, 0.1), 0.045, 0.05, v(0.6, 0.1, 0.06)).rod(v(-0.15, 0.38, -0.15), v(-0.15, 0.56, -0.15), 0.035, 0.03, v(0.10, 0.34, 0.16));
            s.of(Surface::Paper).block_at(Transform::from_xyz(0.28, 0.40, 0.0).with_rotation(Quat::from_rotation_y(0.4)), v(0.42, 0.05, 0.42), v(0.55, 0.40, 0.22));
        }
        Piece::Rug => {
            s.of(Surface::Fabric).block(v(0.0, 0.008, 0.0), v(3.9, 0.016, 3.1), v(0.20, 0.035, 0.03)).block(v(0.0, 0.012, 0.0), v(3.5, 0.016, 2.7), v(0.40, 0.25, 0.10)).block(v(0.0, 0.016, 0.0), v(3.3, 0.016, 2.5), v(0.23, 0.05, 0.04));
            for i in 0..3 {
                s.block_at(Transform::from_xyz(-1.05 + i as f32 * 1.05, 0.022, 0.0).with_rotation(Quat::from_rotation_y(PI / 4.0)), v(0.55, 0.014, 0.55), v(0.40, 0.25, 0.10));
            }
        }
        Piece::MapTable => {
            s.of(Surface::Planks).block(v(0.0, 0.82, 0.0), v(1.9, 0.08, 1.2), WOOD * 0.9);
            for (x, z) in [(-0.85, -0.5), (0.85, -0.5), (-0.85, 0.5), (0.85, 0.5)] {
                s.block(v(x, 0.4, z), v(0.09, 0.8, 0.09), WOOD * 0.6);
            }
            // The city: blocks, a park, and a red line that somebody drew.
            s.of(Surface::Paper).block(v(0.0, 0.865, 0.0), v(1.5, 0.01, 0.95), v(0.56, 0.52, 0.42));
            for i in 0..5 {
                for k in 0..3 {
                    let tint = if (i, k) == (3, 1) { v(0.12, 0.30, 0.12) } else { v(0.22, 0.24, 0.28) };
                    s.block(v(-0.58 + i as f32 * 0.29, 0.872, -0.30 + k as f32 * 0.30), v(0.21, 0.008, 0.21), tint);
                }
            }
            s.plain().block(v(-0.15, 0.880, 0.15), v(0.86, 0.006, 0.022), v(0.75, 0.05, 0.03)).block(v(0.28, 0.880, -0.06), v(0.022, 0.006, 0.42), v(0.75, 0.05, 0.03));
            for (x, z, tint) in [(-0.58, 0.15, v(0.1, 0.7, 0.3)), (0.28, -0.27, v(0.8, 0.5, 0.05))] {
                s.rod(v(x, 0.87, z), v(x, 1.0, z), 0.006, 0.006, STEEL).ball(v(x, 1.0, z), Vec3::splat(0.03), tint);
            }
            s.of(Surface::Grime).rod(v(0.0, HIGH, 0.0), v(0.0, 2.6, 0.0), 0.012, 0.012, DARK).rod(v(0.0, 2.42, 0.0), v(0.0, 2.62, 0.0), 0.40, 0.08, v(0.10, 0.20, 0.13)).glow(6.0).ball(v(0.0, 2.42, 0.0), Vec3::splat(0.09), WARM);
        }
        Piece::Fridge => {
            s.of(Surface::Enamel).block(v(0.0, 0.85, 0.0), v(0.78, 1.7, 0.72), v(0.42, 0.50, 0.44)).plain().block(v(0.0, 1.18, 0.365), v(0.78, 0.02, 0.01), DARK);
            s.metal(Surface::Panel).block(v(-0.3, 1.42, 0.39), v(0.03, 0.3, 0.03), STEEL).block(v(-0.3, 0.9, 0.39), v(0.03, 0.3, 0.03), STEEL);
            s.of(Surface::Paper).block(v(0.14, 1.45, 0.37), v(0.18, 0.22, 0.01), v(0.7, 0.62, 0.25));
        }
        Piece::Plant => {
            s.of(Surface::Adobe).rod(Vec3::ZERO, v(0.0, 0.42, 0.0), 0.18, 0.25, v(0.40, 0.18, 0.10)).of(Surface::Foliage);
            for (i, (_, way)) in around(7).enumerate() {
                s.gem(v(0.0, 0.85 + 0.08 * (i % 3) as f32, 0.0) + way * 0.24, v(0.22, 0.44, 0.22), v(0.06, 0.24, 0.07) * (0.8 + 0.12 * (i % 4) as f32));
            }
        }
        Piece::Crates => {
            for (x, y, z, size, turn) in [(-0.4, 0.45, 0.0, 0.9, 0.0), (0.5, 0.35, 0.1, 0.7, 0.2), (-0.35, 1.2, 0.0, 0.6, 0.35)] {
                let at = Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_y(turn));
                s.of(Surface::Planks).block_at(at, Vec3::splat(size), v(0.16, 0.20, 0.12)).of(Surface::Chipped).block_at(at, v(size * 1.02, size * 0.14, size * 1.02), v(0.55, 0.42, 0.08));
            }
        }
        Piece::PunchBag => {
            s.metal(Surface::Grime).rod(v(0.0, HIGH, 0.0), v(0.0, 2.0, 0.0), 0.015, 0.015, STEEL).of(Surface::Fabric).rod(v(0.0, 0.85, 0.0), v(0.0, 2.0, 0.0), 0.21, 0.21, v(0.42, 0.05, 0.035)).rod(v(0.0, 1.30, 0.0), v(0.0, 1.42, 0.0), 0.216, 0.216, v(0.50, 0.48, 0.42));
        }
        Piece::Neon => {
            let c = |x: f32, y: f32| v(x, y, 0.06);
            s.glow(4.5);
            let corners = [c(-0.62, -0.26), c(0.62, -0.26), c(0.74, -0.12), c(0.74, 0.10), c(0.62, 0.22), c(-0.62, 0.22), c(-0.74, 0.10), c(-0.74, -0.12)];
            for i in 0..corners.len() {
                s.rod(corners[i], corners[(i + 1) % corners.len()], 0.022, 0.022, GOLD);
            }
            for (a, b) in [(c(-0.30, 0.22), c(-0.22, 0.48)), (c(-0.22, 0.48), c(0.22, 0.48)), (c(0.22, 0.48), c(0.30, 0.22))] {
                s.rod(a, b, 0.022, 0.022, v(1.0, 0.32, 0.12));
            }
            s.rod(c(-0.52, 0.06), c(0.52, 0.06), 0.016, 0.016, v(0.35, 0.85, 1.0));
        }
        Piece::Built(station, stage) => built(s, station, stage),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_stands_in_anything_else() {
        let all = arranged(&Home::default());
        for (i, f) in all.iter().enumerate().filter(|(_, f)| f.piece.size() != Vec2::ZERO) {
            let turned = (f.yaw / FRAC_PI_2).round() as i32 % 2 != 0;
            let half = if turned { f.piece.size().yx() } else { f.piece.size() } * 0.5;
            assert!((f.at.abs() + half).cmple(HALF + 0.03).all(), "{:?} is in a wall", f.piece);
            assert!(!f.blocks(HATCH, 0.7) && !f.blocks(SHELF, 0.3), "{:?} is in the way", f.piece);
            for other in &all[i + 1..] {
                for (x, z) in (0..5).flat_map(|x| (0..5).map(move |z| (x, z))) {
                    let at = f.at + half * Vec2::new(x as f32 * 0.5 - 1.0, z as f32 * 0.5 - 1.0);
                    assert!(!other.blocks(at, 0.01), "{:?} and {:?}", f.piece, other.piece);
                }
            }
        }
    }
}
