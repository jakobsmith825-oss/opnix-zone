//! Where one comes home to: an old garage that nobody asks about.
//!
//! The garage itself ("den") never changes. All that stands in it is a [`Fitting`]: what it is, where, and which
//! way it looks. [`FURNISHED`] is how everybody begins; whoever lets players arrange it themselves only has to
//! hand out another list in [`arranged`].

use crate::{
    art::up,
    items::{Arm, Rarity},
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
}

impl Piece {
    const ALL: [Piece; 14] = [Piece::Workbench, Piece::Shelf, Piece::Bed, Piece::Lockers, Piece::Sofa, Piece::Television, Piece::CoffeeTable, Piece::Rug, Piece::MapTable, Piece::Fridge, Piece::Plant, Piece::Crates, Piece::PunchBag, Piece::Neon];

    fn shape(self) -> String {
        format!("den_{self:?}")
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
    stands(Piece::Plant, -3.3, -6.0, 1.0),
];

/// How it is arranged now. All that shows the hideout asks here, so that it is the same place on the way
/// home and behind the menu.
pub fn arranged() -> &'static [Fitting] {
    &FURNISHED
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
        // (The menu lies over the left of it.)
        _ => (EYE, v(-2.1, 0.7, -3.0)),
    }
}

#[expect(clippy::too_many_arguments, reason = "a picture of all there is")]
/// Behind the menu: the van is in, and whoever lives here stands at the map, or looks at the gun on the `bench`. `seen` is where the picture was
/// taken from before, and glides to where the page wants it.
pub fn behind_menu(easel: &mut Easel, crowd: &mut Crowd, page: u8, seen: &mut Option<(Vec3, Vec3)>, worn: Dress, stash: [u32; 5], bench: Option<Arm>, now: f32, dt: f32) {
    const GLIDE: f32 = 3.5;
    draw(easel, DEN, arranged(), stash, 0.0, now);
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
    let (to, k) = (view(page), 1.0 - (-dt * GLIDE).exp());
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

/// All of it, with the middle of its floor at `stage`. `open`: how far the gate is up.
pub fn draw(easel: &mut Easel, stage: Vec3, fittings: &[Fitting], stash: [u32; 5], open: f32, now: f32) {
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
            let bags = (0..5).rev().flat_map(|i| std::iter::repeat_n(i, stash[i] as usize));
            for (n, rarity) in bags.take(SLOTS).enumerate() {
                easel.put("duffel", at * Transform::from_translation(slot(n)).with_rotation(Quat::from_rotation_y(0.12 * ((n * 7 % 5) as f32 - 2.0))).with_scale(Vec3::splat(0.78)), Paint::Tint(Rarity::of(rarity).color() * 0.7 + 0.03));
            }
        }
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_stands_in_anything_else() {
        for (i, f) in FURNISHED.iter().enumerate().filter(|(_, f)| f.piece.size() != Vec2::ZERO) {
            let turned = (f.yaw / FRAC_PI_2).round() as i32 % 2 != 0;
            let half = if turned { f.piece.size().yx() } else { f.piece.size() } * 0.5;
            assert!((f.at.abs() + half).cmple(HALF + 0.03).all(), "{:?} is in a wall", f.piece);
            assert!(!f.blocks(HATCH, 0.7) && !f.blocks(SHELF, 0.3), "{:?} is in the way", f.piece);
            for other in &FURNISHED[i + 1..] {
                for (x, z) in (0..5).flat_map(|x| (0..5).map(move |z| (x, z))) {
                    let at = f.at + half * Vec2::new(x as f32 * 0.5 - 1.0, z as f32 * 0.5 - 1.0);
                    assert!(!other.blocks(at, 0.01), "{:?} and {:?}", f.piece, other.piece);
                }
            }
        }
    }
}
