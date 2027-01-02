//! What lies between the houses: how dirty, green and wet the ground is at each place, and all the small things nobody put
//! there on purpose: grass, weeds along the walls, stones, fallen leaves, rubbish. None of it is in anybody's way, and none
//! of it is known to the rules.

use crate::{
    place::{Kind, Place, TILE, Tile},
    quarter::Quarter,
};
use oz_arcade::{easel::Surface, prelude::*, weather::Land};
use oz_core::{noise, rng::Rng};
use std::f32::consts::{PI, TAU};

/// How many versions there are of everything that grows.
const KINDS: usize = 5;
/// Tiles along one side of a piece of lawn.
const LAWN: i32 = 4;
/// Points of the land for each tile, each way.
const FINE: i32 = 2;

/// What grows in a quarter: the colors of its grass, leaves, firs and flowers, and its bare earth and moss.
struct Flora {
    grass: Vec3,
    leaves: Vec3,
    /// Every third tree.
    others: Vec3,
    fir: Vec3,
    flowers: [Vec3; 2],
    earth: Vec3,
    moss: Vec3,
    /// How much rain there has been, and how dirty all is.
    wet: f32,
    dirt: f32,
}

fn flora(q: Quarter) -> Flora {
    let v = Vec3::new;
    let usual = Flora { grass: v(0.072, 0.092, 0.020), leaves: v(0.070, 0.118, 0.024), others: v(0.185, 0.090, 0.016), fir: v(0.024, 0.066, 0.036), flowers: [v(0.85, 0.50, 0.03), v(0.75, 0.14, 0.05)], earth: v(0.112, 0.073, 0.044), moss: v(0.046, 0.064, 0.018), wet: 0.85, dirt: 0.9 };
    match q {
        Quarter::Downtown => Flora { leaves: v(0.055, 0.100, 0.026), earth: v(0.080, 0.066, 0.054), dirt: 0.75, ..usual },
        Quarter::OldTown => Flora { grass: v(0.096, 0.092, 0.022), leaves: v(0.230, 0.105, 0.014), others: v(0.21, 0.042, 0.014), flowers: [v(0.62, 0.16, 0.45), v(0.85, 0.62, 0.30)], earth: v(0.108, 0.074, 0.048), wet: 0.75, dirt: 1.0, ..usual },
        Quarter::Docks => Flora { grass: v(0.060, 0.080, 0.028), earth: v(0.072, 0.064, 0.054), moss: v(0.030, 0.056, 0.026), wet: 1.15, dirt: 1.0, ..usual },
        Quarter::Gardens => usual,
        Quarter::Market => Flora { leaves: v(0.085, 0.112, 0.022), others: v(0.34, 0.115, 0.17), flowers: [v(0.85, 0.20, 0.35), v(0.90, 0.55, 0.10)], wet: 0.8, ..usual },
    }
}

/// From every tile, how many tiles it is to the next one that `is` something; no more than `most`.
fn far_from(place: &Place, most: u8, is: impl Fn(i32, i32) -> bool) -> Vec<u8> {
    let side = place.side;
    let mut far = vec![most; (side * side) as usize];
    for (i, f) in far.iter_mut().enumerate() {
        if is(i as i32 % side, i as i32 / side) {
            *f = 0;
        }
    }
    // (There and back again: that is enough for anything this rough.)
    let at = |x: i32, y: i32| (y * side + x) as usize;
    for y in 0..side {
        for x in 0..side {
            let (a, b) = (if x > 0 { far[at(x - 1, y)] } else { most }, if y > 0 { far[at(x, y - 1)] } else { most });
            far[at(x, y)] = far[at(x, y)].min(a.min(b).saturating_add(1));
        }
    }
    for y in (0..side).rev() {
        for x in (0..side).rev() {
            let (a, b) = (if x + 1 < side { far[at(x + 1, y)] } else { most }, if y + 1 < side { far[at(x, y + 1)] } else { most });
            far[at(x, y)] = far[at(x, y)].min(a.min(b).saturating_add(1));
        }
    }
    far
}

/// What is known of every tile for all of this.
pub struct Survey {
    side: i32,
    /// What the ground is there, whatever stands on it; None under a roof.
    ground: Vec<Option<Tile>>,
    wall: Vec<u8>,
    green: Vec<u8>,
    walk: Vec<u8>,
}

/// No distance is measured further than this, in tiles.
const FAR: u8 = 12;

impl Survey {
    pub fn new(place: &Place, ground: impl Fn(i32, i32) -> Option<Tile>) -> Self {
        let side = place.side;
        let ground: Vec<Option<Tile>> = (0..side * side).map(|i| ground(i % side, i / side)).collect();
        let is = |t: Tile| { let ground = &ground; move |x: i32, y: i32| ground[(y * side + x) as usize] == Some(t) };
        // (Props are not walls, but nobody sweeps under them either.)
        let wall = far_from(place, FAR, |x, y| matches!(place.tile(x, y), Tile::Wall | Tile::Glass | Tile::Cover));
        let (green, walk) = (far_from(place, FAR, is(Tile::Grass)), far_from(place, FAR, |x, y| matches!(ground[(y * side + x) as usize], Some(Tile::Walk | Tile::Square))));
        Self { side, ground, wall, green, walk }
    }
    fn at(&self, x: i32, y: i32) -> usize {
        (y.clamp(0, self.side - 1) * self.side + x.clamp(0, self.side - 1)) as usize
    }
    /// What the ground is there; nothing under a roof.
    pub fn ground(&self, x: i32, y: i32) -> Option<Tile> {
        self.ground[self.at(x, y)]
    }
}

/// Near `far` tiles of something: 1 at it, 0 that far off.
fn close(tiles: u8, far: f32) -> f32 {
    (1.0 - tiles as f32 / far).clamp(0.0, 1.0)
}

/// How green, bare, wet and unswept every place is. It has just rained: water stands on the roads, most of it in the
/// gutters.
pub fn land(place: &Place, survey: &Survey) -> Land {
    let f = flora(place.quarter);
    let wide = place.side * FINE;
    let seed = place.seed;
    let mut points = Vec::with_capacity((wide * wide) as usize);
    for y in 0..wide {
        for x in 0..wide {
            let (tx, ty) = (x / FINE, y / FINE);
            let i = survey.at(tx, ty);
            let (wall, green, walk) = (survey.wall[i], survey.green[i], survey.walk[i]);
            let p = Vec2::new(x as f32, y as f32) / FINE as f32 * TILE;
            let cloud = noise::fbm(seed ^ 0x51, p.x * 0.11, p.y * 0.11, 3) * 0.5 + 0.5;
            let wander = noise::fbm(seed ^ 0x97, p.x * 0.05, p.y * 0.05, 2) * 0.5 + 0.5;
            let (grass, earth, wet, dust) = match survey.ground[i] {
                // (Worn through where people cut corners, and along the paths.)
                Some(Tile::Grass) => (1.0, (cloud - 0.50).max(0.0) * 1.9 + close(walk, 3.0) * (0.62 + 0.4 * wander) + close(wall, 2.0) * 0.25, (wander - 0.35).max(0.0) * 0.9, close(wall, 3.0) * 0.5),
                Some(Tile::Road) => (0.0, close(walk, 3.0) * 0.50 * cloud + (wander - 0.62).max(0.0) * 0.5, 0.50 + 0.18 * wander + close(walk, 3.0) * 0.30, close(walk, 2.0) * 0.45 + close(wall, 2.0) * 0.3),
                Some(Tile::Walk) => (close(green, 2.5) * 0.45, close(green, 3.0) * 0.60 + close(wall, 3.0) * 0.40 * cloud, 0.34 + 0.12 * cloud, close(wall, 4.0) * 0.8),
                Some(Tile::Square) => (close(green, 4.0) * 0.55 + (cloud - 0.55).max(0.0) * 0.9, close(green, 3.5) * 1.05 + (wander - 0.55).max(0.0) * 1.1, 0.42, close(wall, 4.0) * 0.8),
                Some(Tile::Alley) => ((cloud - 0.6).max(0.0) * 0.8, 0.20 + cloud * 0.30 + close(wall, 4.0) * 0.25, 0.54, 0.35 + close(wall, 5.0) * 0.65),
                // Indoors it is only dusty in the corners.
                _ => (0.0, 0.0, 0.0, close(wall, 2.0) * 0.45),
            };
            points.push([grass, earth, wet, dust].map(|f: f32| (f.clamp(0.0, 1.0) * 255.0) as u8));
        }
    }
    soften(&mut points, wide as usize);
    Land { from: Vec2::ZERO, size: Vec2::splat(place.side as f32 * TILE), wide: wide as u32, high: wide as u32, points, grass: f.grass, earth: f.earth, moss: f.moss, dirt: f.dirt, wet: f.wet }
}

/// Runs each place into its neighbours: what grows knows nothing of tiles.
fn soften(points: &mut [[u8; 4]], wide: usize) {
    for step in [1, wide, 1, wide] {
        let was = points.to_vec();
        for i in step..points.len() - step {
            for c in 0..4 {
                points[i][c] = ((was[i - step][c] as u32 + was[i][c] as u32 * 2 + was[i + step][c] as u32) / 4) as u8;
            }
        }
    }
}

/// The shapes of all that grows here; the same names in every quarter.
pub fn shapes(easel: &mut Easel, quarter: Quarter) {
    let f = flora(quarter);
    let green = f.grass;
    for k in 0..KINDS {
        let mut rng = Rng::new(k as u64 * 77 + quarter as u64 * 1_009 + 3);
        let mut add = |name: &str, make: &dyn Fn(&mut Sculpt, &mut Rng)| {
            let mut s = Sculpt::new();
            make(&mut s, &mut rng);
            easel.shape(format!("{name}{k}"), s);
        };
        let tree = if k % 3 == 2 { f.others } else { f.leaves };
        add("tree", &|s, rng| { s.leafy_tree(rng.range(3.1, 3.8), rng.range(2.3, 2.8), tree, rng); });
        add("fir", &|s, rng| { s.fir(rng.range(3.0, 4.1), rng.range(1.8, 2.3), f.fir, rng); });
        add("lawn", &|s, rng| {
            let field = Vec2::splat(LAWN as f32 * TILE);
            s.blades(field * 1.06, 150, 0.12, green * 1.5, rng);
            for _ in 0..3 {
                let at = Vec3::new(rng.range(-0.45, 0.45) * field.x, 0.0, rng.range(-0.45, 0.45) * field.y);
                s.tuft(at, 12, rng.range(0.18, 0.30), green * 1.7, rng);
            }
        });
        add("sprig", &|s, rng| { s.blades(Vec2::splat(TILE * 1.1), 10, 0.12, green * 1.5, rng).tuft(Vec3::ZERO, 6, 0.17, green * 1.6, rng); });
        add("weed", &|s, rng| { s.tuft(Vec3::ZERO, 11, 0.26, green * 1.5, rng).tuft(Vec3::new(0.16, 0.0, 0.08), 6, 0.16, green * 1.3, rng); });
        add("reeds", &|s, rng| {
            for i in 0..4 {
                let a = i as f32 * 1.9;
                s.tuft(Vec3::new(a.cos() * 0.25, 0.0, a.sin() * 0.2), 12, rng.range(0.42, 0.62), green * Vec3::new(1.8, 1.6, 1.1), rng);
            }
        });
        add("bush", &|s, rng| { s.bush(Vec3::ZERO, rng.range(0.9, 1.3), rng.range(0.5, 0.75), f.leaves.lerp(green, 0.5) * 1.15, rng); });
        add("flowers", &|s, rng| { s.flowers(Vec3::ZERO, 7, 0.8, f.flowers[k % 2], rng); });
        let stone = Vec3::new(0.088, 0.088, 0.092);
        add("rocks", &|s, rng| {
            s.boulder(Vec3::ZERO, Vec3::new(rng.range(0.55, 0.9), rng.range(0.4, 0.6), rng.range(0.5, 0.75)), stone, rng);
            for _ in 0..3 {
                let a = rng.range(0.0, TAU);
                let size = rng.range(0.2, 0.42);
                s.boulder(Vec3::new(a.cos(), 0.0, a.sin()) * rng.range(0.4, 0.65), Vec3::new(size * 1.2, size * 0.8, size), stone * rng.range(0.8, 1.2), rng);
            }
            s.pebbles(Vec3::ZERO, 6, 1.9, stone * 1.1, rng);
        });
        add("pebbles", &|s, rng| { s.pebbles(Vec3::ZERO, 7, 0.9, stone * 1.15, rng); });
        add("fallen", &|s, rng| { s.fallen(Vec3::ZERO, 26, 2.0, if quarter == Quarter::OldTown { f.leaves } else { f.others } * 0.85, rng); });
        add("rubbish", &|s, rng| {
            // Paper, a can, a squashed box.
            for _ in 0..4 {
                let at = Transform::from_xyz(rng.range(-0.5, 0.5), 0.012, rng.range(-0.5, 0.5)).with_rotation(Quat::from_rotation_y(rng.range(0.0, PI)) * Quat::from_rotation_x(rng.range(-0.05, 0.12)));
                s.of(Surface::Paper).block_at(at, Vec3::new(rng.range(0.10, 0.20), 0.008, rng.range(0.12, 0.24)), Vec3::splat(rng.range(0.20, 0.42)));
            }
            if k % 2 == 0 {
                let at = Transform::from_xyz(rng.range(-0.3, 0.3), 0.04, rng.range(-0.3, 0.3)).with_rotation(Quat::from_rotation_y(rng.range(0.0, PI)));
                s.of(Surface::Paper).block_at(at, Vec3::new(0.46, 0.05, 0.34), Vec3::new(0.24, 0.155, 0.085)).block_at(at * Transform::from_xyz(0.27, -0.01, 0.0), Vec3::new(0.14, 0.02, 0.32), Vec3::new(0.27, 0.18, 0.10));
            }
            s.metal(Surface::Plain);
            let (a, c) = (rng.range(0.0, PI), Vec3::new(rng.range(-0.4, 0.4), 0.035, rng.range(-0.4, 0.4)));
            let along = Vec3::new(a.cos(), 0.0, a.sin()) * 0.055;
            s.rod(c - along, c + along, 0.033, 0.033, [Vec3::new(0.5, 0.05, 0.04), Vec3::new(0.06, 0.25, 0.4), Vec3::splat(0.5)][k % 3]).plain();
        });
    }
}

/// A tree: it is put there anew in every frame, for it fades where it would hide somebody.
pub struct Tree {
    pub at: Vec2,
    pub shape: String,
    pub stands: Transform,
}

impl Tree {
    /// How much it hides who stands there: 0 is not at all, 1 is all of them. It leans away from the camera, as everything
    /// high does in the picture.
    pub fn hides(&self, who: Vec2) -> f32 {
        const CROWN_METRES: Vec2 = Vec2::new(1.5, 2.3);
        const LEAN_METRES: f32 = 2.9 * crate::round::TILT;
        let off = (who - (self.at - Vec2::Y * LEAN_METRES)) / CROWN_METRES;
        (2.0 - off.length() * 1.5).clamp(0.0, 1.0)
    }
}

/// Puts all of it there but the trees.
pub fn scatter(easel: &mut Easel, place: &Place, survey: &Survey, kerb: f32) -> Vec<Tree> {
    let mut rng = Rng::new(place.seed ^ 0x6c61_6e64);
    let mut trees = Vec::new();
    let gardens = place.quarter == Quarter::Gardens;
    let mut stand = |rng: &mut Rng, name: &str, at: Vec2, high: f32, size: f32, turned: bool, shadow: bool| {
        let turn = if turned { rng.range(0.0, TAU) } else { 0.0 };
        easel.stand(&format!("{name}{}", rng.below(KINDS)), Transform::from_translation(Vec3::new(at.x, high, at.y)).with_rotation(Quat::from_rotation_y(turn)).with_scale(Vec3::splat(size)), shadow);
    };
    let middle = |x: i32, y: i32| Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * TILE;
    let seed = place.seed;
    // (Outside the city itself, along the road in, there is enough already.)
    for y in 0..place.side {
        for x in 0..place.side {
            let Some(ground) = survey.ground(x, y) else { continue };
            let i = survey.at(x, y);
            let free = !matches!(place.tile(x, y), Tile::Wall | Tile::Glass | Tile::Cover | Tile::Low);
            let p = middle(x, y) + Vec2::new(rng.range(-0.2, 0.2), rng.range(-0.2, 0.2));
            let (wall, green, walk) = (survey.wall[i], survey.green[i], survey.walk[i]);
            match ground {
                Tile::Grass => {
                    // A whole piece of lawn where there is room for one, and single tiles of it along its edge.
                    let (px, py) = (x - x % LAWN, y - y % LAWN);
                    let whole = (0..LAWN * LAWN).all(|k| survey.ground(px + k % LAWN, py + k / LAWN) == Some(Tile::Grass));
                    if whole {
                        if (x, y) == (px, py) {
                            stand(&mut rng, "lawn", (Vec2::new(px as f32, py as f32) + LAWN as f32 * 0.5) * TILE, kerb, 1.0, false, false);
                        }
                    } else {
                        stand(&mut rng, "sprig", middle(x, y), kerb, 1.0, false, false);
                    }
                    if !free {
                        continue;
                    }
                    let thick = noise::fbm(seed ^ 0x33, p.x * 0.16, p.y * 0.16, 3) * 0.5 + 0.5;
                    let edge = close(wall, 5.0).max(0.25);
                    if thick > 0.58 && rng.chance(0.055) {
                        stand(&mut rng, "flowers", p, kerb, 1.0, false, false);
                    } else if thick < 0.44 && rng.chance(0.05 * edge * 2.0) {
                        stand(&mut rng, "bush", p, kerb, 1.0, true, true);
                    } else if thick < 0.5 && rng.chance(0.03) {
                        stand(&mut rng, "reeds", p, kerb, 1.0, false, false);
                    } else if rng.chance(if gardens { 0.016 } else { 0.010 }) {
                        stand(&mut rng, "rocks", p, kerb, 1.0, true, true);
                    } else if rng.chance(0.02) {
                        stand(&mut rng, "pebbles", p, kerb, 1.0, true, false);
                    } else if rng.chance(0.012) {
                        stand(&mut rng, "fallen", p, kerb, 1.0, true, false);
                    }
                }
                _ if !free => {}
                Tile::Walk | Tile::Square | Tile::Alley => {
                    let high = if ground == Tile::Alley { 0.04 } else { kerb };
                    let alley = (ground == Tile::Alley) as u8 as f32;
                    // (What grows, grows where nobody walks.)
                    if wall == 1 && rng.chance(0.10 + 0.10 * alley) {
                        stand(&mut rng, "weed", p, high, 0.9, false, false);
                    } else if green <= 2 && rng.chance(0.22) {
                        stand(&mut rng, "sprig", p, high, 0.9, false, false);
                    } else if (wall <= 2 || green <= 2) && rng.chance(0.045 + 0.05 * alley) {
                        stand(&mut rng, "pebbles", p, high, 0.8, true, false);
                    } else if wall <= 3 && rng.chance(0.02 + 0.035 * alley) {
                        stand(&mut rng, "rubbish", p, high, 1.0, true, false);
                    } else if green <= 5 && rng.chance(0.03) {
                        stand(&mut rng, "fallen", p, high, 1.0, true, false);
                    }
                }
                Tile::Road => {
                    if walk <= 2 && rng.chance(0.035) {
                        let what = ["fallen", "pebbles", "rubbish", "pebbles"][rng.below(4)];
                        stand(&mut rng, what, p, 0.0, 0.8, true, false);
                    } else if rng.chance(0.0015) {
                        stand(&mut rng, "rubbish", p, 0.0, 1.0, true, false);
                    }
                }
                _ => {}
            }
        }
    }
    for p in place.props.iter().filter(|p| p.kind == Kind::Tree) {
        // Firs only where it is wild.
        let on_grass = survey.ground((p.at.x / TILE) as i32, (p.at.y / TILE) as i32) == Some(Tile::Grass);
        let fir = on_grass && if gardens { p.dice % 5 < 3 } else { p.dice % 5 == 0 };
        if !fir {
            stand(&mut rng, "fallen", p.at, kerb + 0.004, 1.3, true, false);
        }
        let stands = Transform::from_translation(Vec3::new(p.at.x, kerb, p.at.y)).with_rotation(Quat::from_rotation_y(rng.range(0.0, TAU))).with_scale(Vec3::splat(0.9 + (p.dice % 7) as f32 * 0.04));
        trees.push(Tree { at: p.at, shape: format!("{}{}", if fir { "fir" } else { "tree" }, rng.below(KINDS)), stands });
    }
    trees
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_grows_on_roads_or_floors() {
        for seed in 0..6 {
            let place = Place::new(seed);
            let survey = Survey::new(&place, |x, y| place.building(Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * TILE).is_none().then(|| place.tile(x, y)));
            let land = land(&place, &survey);
            assert_eq!(land.points.len(), (land.wide * land.high) as usize);
            for y in (3..place.side - 3).step_by(3) {
                for x in (3..place.side - 3).step_by(3) {
                    let lonely = (-3..=3).all(|dy| (-3..=3).all(|dx| !matches!(survey.ground(x + dx, y + dy), Some(Tile::Grass | Tile::Walk | Tile::Square | Tile::Alley))));
                    let p = land.points[((y * FINE) * place.side * FINE + x * FINE) as usize];
                    assert!(!lonely || p[0] < 20, "seed {seed}: grass at {x} {y}");
                }
            }
        }
    }

    #[test]
    fn a_tree_hides_who_is_behind_it_and_nobody_else() {
        let tree = Tree { at: Vec2::new(10.0, 10.0), shape: String::new(), stands: Transform::IDENTITY };
        assert!(tree.hides(Vec2::new(10.0, 8.5)) > 0.9, "behind it");
        assert_eq!(tree.hides(Vec2::new(10.0, 12.5)), 0.0, "in front of it");
        assert_eq!(tree.hides(Vec2::new(14.0, 9.0)), 0.0, "beside it");
    }
}
