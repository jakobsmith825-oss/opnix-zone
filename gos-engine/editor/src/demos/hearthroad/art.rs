//! What HEARTHROAD is made of: its towers in three sizes each, those who come along the road, the
//! place, and pictures of all of them for the screen, taken from the models themselves.

use glam::{Vec2, Vec3};
use oz_core::rng::Rng;
use gos_core::assets::{Form as F, Model, Part, Sprite};
use std::collections::BTreeMap;

/// The towers, in the order they stand in on the screen.
pub const TOWERS: [&str; 6] = ["bow", "mortar", "frost", "storm", "glass", "lamp"];
/// Those who come.
pub const FOES: [&str; 9] = ["shade", "hound", "mite", "shell", "moth", "mender", "brood", "giant", "king"];
/// How often a tower can be built higher, counted with the first time.
pub const LEVELS: usize = 3;

const STONE: &str = "#aeb0c0";
const DARK_STONE: &str = "#7c7e90";
const WOOD: &str = "#c08850";
const DARK_WOOD: &str = "#7e5434";
const IRON: &str = "#6c7288";
const BRASS: &str = "#d8a040";

fn block(at: [f32; 3], size: [f32; 3], paint: &str) -> Part {
    Part::new(F::Block, at, size, paint)
}
fn rod(at: [f32; 3], size: [f32; 3], paint: &str) -> Part {
    Part::new(F::Rod, at, size, paint)
}
fn ball(at: [f32; 3], size: [f32; 3], paint: &str) -> Part {
    Part::new(F::Ball, at, size, paint)
}
fn cone(at: [f32; 3], size: [f32; 3], paint: &str) -> Part {
    Part::new(F::Cone, at, size, paint)
}
fn gem(at: [f32; 3], size: [f32; 3], paint: &str) -> Part {
    Part::new(F::Gem, at, size, paint)
}
fn hoop(at: [f32; 3], wide: f32, thick: f32, paint: &str) -> Part {
    Part::new(F::Ring, at, [wide, thick, wide], paint)
}

/// The round foot every tower stands on. From the second size on it has a rim of brass, and the
/// third has lights around it: how high a tower is built is seen from afar.
fn foot(level: usize, light: &str) -> Vec<Part> {
    let mut out = vec![
        rod([0.0, 0.10, 0.0], [1.84, 0.20, 1.84], DARK_STONE).of("stone"),
        rod([0.0, 0.26, 0.0], [1.60, 0.14, 1.60], STONE).of("stone"),
    ];
    if level > 1 {
        out.push(hoop([0.0, 0.32, 0.0], 1.58, 0.09, BRASS).metal());
    }
    if level > 2 {
        out.push(ball([0.80, 0.30, 0.0], [0.20, 0.24, 0.20], light).lit(3.0).ring(6, 1, [0.0; 3]));
    }
    out
}

/// The part that stands still, of a tower of this kind and size.
fn base(kind: &str, level: usize) -> Model {
    let l = level as f32;
    let mut p = foot(level, match kind { "bow" => "#a8ff6a", "mortar" => "#ff6a2a", "frost" => "#6ae0ff", "storm" => "#c08aff", "glass" => "#ffd04a", _ => "#ffb45a" });
    match kind {
        "bow" => {
            let high = 0.75 + 0.42 * l;
            if level < 3 {
                p.push(rod([0.54, 0.3 + high * 0.5, 0.0], [0.16, high, 0.16], DARK_WOOD).of("grain").turned(0.0, 0.0, 6.0).ring(4, 1, [0.0; 3]));
                p.push(block([0.0, 0.3 + high * 0.55, 0.0], [0.94, 0.10, 0.94], WOOD).of("planks"));
            } else {
                p.push(rod([0.0, 0.3 + high * 0.5, 0.0], [1.20, high, 1.20], STONE).of("brick").taper(0.86));
                p.push(block([0.0, 1.0, 0.56], [0.16, 0.40, 0.12], "#ffcc70").lit(2.4).ring(4, 1, [0.0; 3]));
            }
            p.push(rod([0.0, 0.34 + high, 0.0], [1.40, 0.14, 1.40], WOOD).of("planks"));
            p.push(block([0.58, 0.50 + high, 0.0], [0.14, 0.24, 0.30], if level > 2 { STONE } else { WOOD }).of("planks").ring(8, 1, [0.0; 3]));
            // Its flag: green is the color of the bows.
            p.push(block([0.0, 0.30 + high * 0.62, 0.66], [0.46, 0.18 + 0.2 * l, 0.05], "#6ade5a").of("fabric").ring(if level > 1 { 4 } else { 2 }, 1, [0.0; 3]));
        }
        "mortar" => {
            p.push(rod([0.0, 0.48, 0.0], [1.44, 0.34 + 0.06 * l, 1.44], "#a4786a").of("brick").taper(0.92));
            p.push(block([0.66, 0.62, 0.0], [0.24, 0.36 + 0.10 * l, 0.44], "#c88a70").of("brick").ring(6, 1, [0.0; 3]));
            p.push(ball([0.52, 0.80, 0.52], [0.26, 0.26, 0.26], "#26262e").of("enamel"));
            if level > 1 {
                p.push(ball([-0.52, 0.82, 0.52], [0.30, 0.30, 0.30], "#26262e").of("enamel"));
                p.push(cone([0.90, 0.52, 0.0], [0.16, 0.44, 0.16], IRON).metal().turned(0.0, 0.0, -64.0).ring(6, 1, [0.0; 3]));
            }
        }
        "frost" => {
            p.push(rod([0.0, 0.56, 0.0], [1.16, 0.50, 1.16], "#90aad0").of("stone").taper(0.74));
            p.push(cone([0.58, 0.52, 0.0], [0.26, 0.44 + 0.16 * l, 0.26], "#bfeaff").lit(0.8).turned(0.0, 0.0, -18.0).ring(4 + 2 * level as u32, 1, [0.0; 3]));
        }
        "storm" => {
            let high = 0.9 + 0.45 * l;
            p.push(rod([0.0, 0.3 + high * 0.5, 0.0], [0.44, high, 0.44], IRON).of("panel").taper(0.6));
            for i in 0..=level {
                p.push(hoop([0.0, 0.62 + i as f32 * 0.36, 0.0], 1.00 - i as f32 * 0.14, 0.15, "#e08a4a").metal());
            }
            p.push(rod([0.62, 0.62, 0.0], [0.14, 0.80, 0.14], IRON).of("panel").turned(0.0, 0.0, 16.0).ring(3, 1, [0.0; 3]));
        }
        "glass" => {
            let high = 0.62 + 0.30 * l;
            p.push(rod([0.40, 0.3 + high * 0.5, 0.0], [0.15, high * 1.08, 0.15], BRASS).metal().turned(0.0, 0.0, 22.0).ring(3, 1, [0.0; 3]));
            p.push(rod([0.0, 0.3 + high, 0.0], [0.50, 0.16, 0.50], "#a8648e").of("panel"));
            if level > 1 {
                p.push(hoop([0.0, 0.3 + high * 0.5, 0.0], 0.76, 0.07, BRASS).metal());
            }
        }
        _ => {
            let high = 0.70 + 0.42 * l;
            p.push(rod([0.0, 0.3 + high * 0.5, 0.0], [0.62, high, 0.62], "#e8d4a8").of("sandstone").taper(0.72));
            p.push(rod([0.0, 0.34 + high, 0.0], [0.66, 0.14, 0.66], BRASS).metal().taper(1.5));
            if level > 1 {
                p.push(block([0.46, 0.62, 0.0], [0.40, 0.50, 0.20], "#e8d4a8").of("sandstone").ring(4, 1, [0.0; 3]));
            }
        }
    }
    Model::of(p)
}

/// How high the part that turns is set on a tower, in metres.
pub fn neck(kind: &str, level: usize) -> f32 {
    let l = level as f32;
    match kind {
        "bow" => 1.30 + 0.42 * l,
        "mortar" => 0.86 + 0.04 * l,
        "frost" => 1.45 + 0.22 * l,
        "storm" => 1.40 + 0.45 * l,
        "glass" => 1.36 + 0.30 * l,
        _ => 1.30 + 0.42 * l,
    }
}

/// The part that turns, looking along -z, its middle where it turns around.
fn head(kind: &str, level: usize) -> Model {
    let l = level as f32;
    let mut p = Vec::new();
    match kind {
        "bow" => {
            let k = 0.86 + 0.17 * l;
            let arms = |y: f32, p: &mut Vec<Part>| {
                p.push(block([0.0, y, 0.05], [0.20 * k, 0.16 * k, 1.20 * k], WOOD).of("grain"));
                p.push(rod([0.36 * k, y + 0.03, -0.30 * k], [0.12, 0.86 * k, 0.12], if level > 1 { BRASS } else { DARK_WOOD }).of("grain").turned(0.0, 26.0, 90.0).both());
                p.push(rod([0.36 * k, y + 0.06, 0.06 * k], [0.03, 0.86 * k, 0.03], "#f0e8d0").turned(0.0, -20.0, 90.0).both());
                p.push(rod([0.0, y + 0.12, -0.22 * k], [0.08, 1.00 * k, 0.08], if level > 2 { "#d8ff9a" } else { "#e8dcc0" }).lit(if level > 2 { 2.6 } else { 0.4 }).turned(90.0, 0.0, 0.0));
                p.push(cone([0.0, y + 0.12, -0.82 * k], [0.18, 0.26, 0.18], if level > 2 { "#d8ff9a" } else { "#c8d0dc" }).lit(if level > 2 { 2.6 } else { 0.3 }).turned(-90.0, 0.0, 0.0));
            };
            p.push(rod([0.0, -0.18, 0.0], [0.34, 0.34, 0.34], IRON).of("panel"));
            arms(0.06, &mut p);
            if level > 2 {
                arms(0.42, &mut p);
            }
        }
        "mortar" => {
            // It looks up: what it throws falls on them from above.
            let k = 0.84 + 0.15 * l;
            p.push(ball([0.0, 0.0, 0.10], [0.92 * k, 0.86 * k, 0.92 * k], "#b8603e").of("panel"));
            p.push(rod([0.0, 0.34 * k, -0.28 * k], [0.70 * k, 0.90 * k, 0.70 * k], "#e0784a").of("panel").turned(-42.0, 0.0, 0.0).taper(1.10));
            p.push(rod([0.0, 0.70 * k, -0.60 * k], [0.86 * k, 0.16 * k, 0.86 * k], if level > 1 { BRASS } else { IRON }).metal().turned(-42.0, 0.0, 0.0));
            p.push(rod([0.0, 0.765 * k, -0.67 * k], [0.62 * k, 0.05, 0.62 * k], if level > 2 { "#ff7a2a" } else { "#2a1410" }).lit(if level > 2 { 3.4 } else { 0.0 }).turned(-42.0, 0.0, 0.0));
            if level > 1 {
                p.push(rod([0.0, 0.36 * k, -0.30 * k], [0.84 * k, 0.12 * k, 0.84 * k], IRON).metal().turned(-42.0, 0.0, 0.0));
            }
            if level > 2 {
                p.push(cone([0.52 * k, 0.05, 0.10], [0.24, 0.46, 0.24], "#ffb04a").metal().turned(0.0, 0.0, -90.0).both());
            }
        }
        "frost" => {
            let k = 0.70 + 0.22 * l;
            p.push(gem([0.0, 0.0, 0.0], [0.62 * k, 1.30 * k, 0.62 * k], "#7ae4ff").lit(1.5));
            p.push(gem([0.0, 0.05, 0.0], [0.36 * k, 1.55 * k, 0.36 * k], "#e8fbff").lit(2.2).turned(0.0, 40.0, 0.0));
            if level > 1 {
                p.push(gem([0.62, -0.10, 0.0], [0.20, 0.44, 0.20], "#aef0ff").lit(1.8).ring(if level > 2 { 6 } else { 3 }, 1, [0.0; 3]));
            }
            if level > 2 {
                p.push(hoop([0.0, -0.02, 0.0], 1.30, 0.06, "#c8f4ff").lit(2.0).turned(14.0, 0.0, 8.0));
            }
        }
        "storm" => {
            let k = 0.50 + 0.13 * l;
            p.push(ball([0.0, 0.0, 0.0], [k, k, k], "#b48aff").lit(2.6));
            p.push(hoop([0.0, 0.0, 0.0], k * 1.5, 0.06, "#e08a4a").metal().turned(90.0, 0.0, 0.0));
            if level > 1 {
                p.push(hoop([0.0, 0.0, 0.0], k * 1.6, 0.06, "#e08a4a").metal().turned(90.0, 90.0, 0.0));
            }
            if level > 2 {
                p.push(ball([k * 0.95, 0.0, 0.0], [0.17, 0.17, 0.17], "#f0e0ff").lit(4.0).ring(4, 1, [0.0; 3]));
            }
        }
        "glass" => {
            let k = 0.66 + 0.20 * l;
            p.push(block([0.0, 0.0, 0.22], [0.26, 0.26, 0.62], "#a8648e").of("panel"));
            for i in 0..level {
                let z = -0.10 - i as f32 * 0.24;
                let k = k * (1.0 - i as f32 * 0.24);
                p.push(hoop([0.0, 0.08, z], k, 0.11, BRASS).metal().turned(90.0, 0.0, 0.0));
                p.push(ball([0.0, 0.08, z], [k * 0.86, k * 0.86, 0.10], "#ffd86a").lit(1.5));
            }
            p.push(ball([0.0, 0.08, 0.48], [0.34, 0.34, 0.34], "#ff9a2a").lit(2.8));
        }
        _ => {
            let k = 0.74 + 0.16 * l;
            p.push(gem([0.0, 0.10, 0.0], [0.42 * k, 0.70 * k, 0.42 * k], "#ffd27a").lit(4.2));
            p.push(rod([0.32 * k, 0.10, 0.0], [0.07, 0.72 * k, 0.07], BRASS).metal().ring(4, 1, [0.0; 3]));
            p.push(cone([0.0, 0.58 * k, 0.0], [0.94 * k, 0.40 * k, 0.94 * k], "#b0503c").of("tiles"));
            if level > 1 {
                p.push(hoop([0.0, 0.40 * k, 0.0], 0.92 * k, 0.07, BRASS).metal());
            }
            if level > 2 {
                p.push(Part::new(F::Outline, [0.0, 1.02 * k, 0.0], [0.44, 0.44, 0.12], "#ffe08a").lit(4.0));
                p.push(gem([0.72, 0.0, 0.0], [0.15, 0.28, 0.15], "#ffd27a").lit(4.0).ring(4, 1, [0.0; 3]));
            }
        }
    }
    Model::of(p)
}

/// How they swing their legs: right and left against each other, and the body up and down.
fn walks(m: Model, seconds: f32, swing: f32) -> Model {
    let half = seconds * 0.5;
    m.clip("walk", seconds, true, &[(0.0, "right", [swing, 0.0, 0.0]), (half, "right", [-swing, 0.0, 0.0]), (0.0, "left", [-swing, 0.0, 0.0]), (half, "left", [swing, 0.0, 0.0]), (0.0, "body", [2.0, 0.0, 4.0]), (half, "body", [2.0, 0.0, -4.0])])
}
fn legs(m: Model, high: f32, wide: f32) -> Model {
    m.limb("body", "", [0.0, high, 0.0]).limb("right", "", [wide, high, 0.0]).limb("left", "", [-wide, high, 0.0])
}

/// Those who come. They look along -z.
fn foe(kind: &str) -> Model {
    let eye = |x: f32, y: f32, z: f32, size: f32, paint: &str| ball([x, y, z], [size, size * 1.2, size * 0.7], paint).lit(4.0).both().on("body");
    match kind {
        // A hood that walks by itself.
        "shade" => walks(legs(Model::of(vec![
            rod([0.15, 0.20, 0.0], [0.17, 0.42, 0.20], "#3a2c5a").on("right"), rod([-0.15, 0.20, 0.0], [0.17, 0.42, 0.20], "#3a2c5a").on("left"),
            Part::new(F::Rod, [0.0, 0.68, 0.0], [0.82, 0.76, 0.70], "#8a5ad0").of("fabric").taper(0.52).on("body"),
            ball([0.0, 1.12, -0.02], [0.60, 0.62, 0.60], "#9c6ae4").of("fabric").on("body"), cone([0.0, 1.44, 0.12], [0.38, 0.54, 0.38], "#9c6ae4").of("fabric").turned(24.0, 0.0, 0.0).on("body"),
            ball([0.0, 1.08, -0.18], [0.44, 0.46, 0.36], "#120a20").on("body"), eye(0.10, 1.10, -0.34, 0.12, "#6affe0"),
            rod([0.42, 0.74, -0.06], [0.16, 0.52, 0.16], "#7a4cc0").of("fabric").turned(-24.0, 0.0, 18.0).both().on("body"),
        ]), 0.42, 0.15), 0.62, 34.0),
        // Quick, low and red.
        "hound" => walks(legs(Model::of(vec![
            rod([0.17, 0.22, -0.36], [0.12, 0.46, 0.14], "#a03a24").on("right"), rod([-0.17, 0.22, -0.36], [0.12, 0.46, 0.14], "#a03a24").on("left"),
            rod([0.17, 0.22, 0.38], [0.12, 0.46, 0.14], "#a03a24").on("left"), rod([-0.17, 0.22, 0.38], [0.12, 0.46, 0.14], "#a03a24").on("right"),
            ball([0.0, 0.58, 0.02], [0.46, 0.46, 1.10], "#e8603a").on("body"), ball([0.0, 0.78, -0.56], [0.40, 0.38, 0.48], "#f0703e").on("body"), ball([0.0, 0.70, -0.82], [0.20, 0.18, 0.28], "#c04a2c").on("body"),
            cone([0.13, 1.02, -0.46], [0.14, 0.30, 0.12], "#a03a24").both().on("body"), eye(0.11, 0.84, -0.76, 0.10, "#ffe84a"),
            cone([0.0, 0.84, 0.10], [0.12, 0.30, 0.20], "#a03a24").row(4, [0.0, -0.01, 0.18]).on("body"), rod([0.0, 0.78, 0.70], [0.10, 0.50, 0.10], "#e8603a").turned(48.0, 0.0, 0.0).on("body"),
        ]), 0.44, 0.17), 0.34, 46.0),
        // One is nothing. There is never one.
        "mite" => walks(legs(Model::of(vec![
            ball([0.0, 0.30, 0.02], [0.50, 0.44, 0.58], "#9ad83a").on("body"), ball([0.0, 0.34, -0.26], [0.30, 0.28, 0.24], "#c8f05a").on("body"), eye(0.08, 0.40, -0.36, 0.10, "#ff4a4a"),
            rod([0.26, 0.16, 0.0], [0.06, 0.36, 0.06], "#4a6a1a").turned(0.0, 0.0, 38.0).row(3, [0.0, 0.0, 0.15]).on("right"), rod([-0.26, 0.16, 0.0], [0.06, 0.36, 0.06], "#4a6a1a").turned(0.0, 0.0, -38.0).row(3, [0.0, 0.0, 0.15]).on("left"),
        ]), 0.26, 0.12), 0.22, 30.0),
        // All plates. Small hits do little.
        "shell" => walks(legs(Model::of(vec![
            rod([0.26, 0.22, 0.0], [0.24, 0.46, 0.28], "#3a4458").of("panel").on("right"), rod([-0.26, 0.22, 0.0], [0.24, 0.46, 0.28], "#3a4458").of("panel").on("left"),
            ball([0.0, 0.76, 0.08], [1.10, 1.00, 1.20], "#6a8ab8").of("panel").on("body"), hoop([0.0, 0.62, 0.08], 1.16, 0.12, "#d8e0f0").metal().on("body"),
            block([0.0, 1.22, 0.08], [0.12, 0.14, 0.96], "#d8e0f0").metal().on("body"), ball([0.0, 0.62, -0.58], [0.46, 0.42, 0.36], "#2a3040").on("body"), eye(0.10, 0.66, -0.74, 0.11, "#ff9a3a"),
            cone([0.50, 0.90, 0.10], [0.20, 0.36, 0.20], "#d8e0f0").metal().turned(0.0, 0.0, -58.0).both().on("body"),
        ]), 0.44, 0.26), 0.86, 26.0),
        // Over the road and everything.
        "moth" => {
            let wing = |side: f32, limb: &str| vec![
                ball([side * 0.60, 0.04, -0.10], [1.00, 0.05, 0.70], "#f8c8f0").lit(0.7).turned(0.0, side * 16.0, 0.0).on(limb), ball([side * 0.46, 0.02, 0.38], [0.66, 0.05, 0.50], "#d08ae0").lit(0.5).turned(0.0, side * -24.0, 0.0).on(limb),
                ball([side * 0.72, 0.08, -0.12], [0.26, 0.05, 0.26], "#7a2a9a").lit(0.4).on(limb),
            ];
            let mut p = vec![ball([0.0, 0.0, 0.06], [0.30, 0.30, 0.78], "#f4e4ff").on("body"), ball([0.0, 0.06, -0.38], [0.28, 0.28, 0.26], "#fff4ff").on("body"), eye(0.09, 0.08, -0.48, 0.11, "#ff5ad0"), rod([0.10, 0.24, -0.56], [0.03, 0.36, 0.03], "#d08ae0").turned(-40.0, 0.0, -20.0).both().on("body")];
            p.extend(wing(1.0, "right"));
            p.extend(wing(-1.0, "left"));
            Model::of(p).limb("body", "", [0.0; 3]).limb("right", "", [0.10, 0.0, 0.0]).limb("left", "", [-0.10, 0.0, 0.0])
                .clip("walk", 0.34, true, &[(0.0, "right", [0.0, 0.0, 44.0]), (0.17, "right", [0.0, 0.0, -30.0]), (0.0, "left", [0.0, 0.0, -44.0]), (0.17, "left", [0.0, 0.0, 30.0])])
        }
        // Makes the others whole. A ring of green light goes with it.
        "mender" => walks(legs(Model::of(vec![
            rod([0.13, 0.20, 0.0], [0.15, 0.42, 0.18], "#2a5a4a").on("right"), rod([-0.13, 0.20, 0.0], [0.15, 0.42, 0.18], "#2a5a4a").on("left"),
            rod([0.0, 0.76, 0.0], [0.86, 0.90, 0.76], "#e4f4e8").of("fabric").taper(0.44).on("body"), block([0.0, 0.70, -0.32], [0.18, 0.66, 0.06], "#4ae08a").lit(1.4).turned(-12.0, 0.0, 0.0).on("body"),
            ball([0.0, 1.34, 0.0], [0.46, 0.48, 0.46], "#e4f4e8").on("body"), ball([0.0, 1.32, -0.14], [0.32, 0.34, 0.26], "#0a2018").on("body"), eye(0.08, 1.34, -0.27, 0.09, "#5affa0"),
            hoop([0.0, 1.78, 0.0], 0.74, 0.07, "#5affa0").lit(3.6).on("body"), rod([0.48, 0.92, -0.16], [0.07, 1.70, 0.07], "#8a6a40").on("body"), gem([0.48, 1.90, -0.16], [0.26, 0.38, 0.26], "#5affa0").lit(3.6).on("body"),
        ]), 0.42, 0.13), 0.80, 26.0),
        // Full of little ones.
        "brood" => walks(legs(Model::of(vec![
            rod([0.34, 0.20, -0.20], [0.14, 0.50, 0.14], "#6a3a1a").turned(0.0, 0.0, 26.0).row(3, [0.0, 0.0, 0.24]).on("right"), rod([-0.34, 0.20, -0.20], [0.14, 0.50, 0.14], "#6a3a1a").turned(0.0, 0.0, -26.0).row(3, [0.0, 0.0, 0.24]).on("left"),
            ball([0.0, 0.76, 0.22], [1.06, 1.00, 1.12], "#d8a030").on("body"), ball([0.0, 0.58, -0.48], [0.54, 0.48, 0.48], "#a86a20").on("body"), eye(0.13, 0.66, -0.68, 0.12, "#ff4a4a"),
            ball([0.36, 0.98, 0.10], [0.36, 0.36, 0.36], "#b8f04a").lit(1.8).both().on("body"), ball([0.0, 1.18, 0.34], [0.42, 0.40, 0.42], "#b8f04a").lit(1.8).on("body"), ball([0.30, 0.80, 0.62], [0.34, 0.34, 0.34], "#b8f04a").lit(1.8).both().on("body"),
        ]), 0.40, 0.20), 0.60, 22.0),
        // A hill that has got up, fire in its cracks. The last one wears a crown.
        _ => {
            let king = kind == "king";
            let (rock, fire) = if king { ("#4a3a6a", "#ff4ad0") } else { ("#6a5a58", "#ff7a2a") };
            let mut p = vec![
                Part::new(F::Tower, [0.42, 0.46, 0.0], [0.52, 0.96, 0.60], rock).of("stone").taper(0.8).on("right"), Part::new(F::Tower, [-0.42, 0.46, 0.0], [0.52, 0.96, 0.60], rock).of("stone").taper(0.8).on("left"),
                Part::new(F::Tower, [0.0, 1.62, 0.02], [1.24, 1.46, 1.00], rock).of("stone").taper(1.35).on("body"), ball([0.0, 1.52, -0.44], [0.62, 0.66, 0.34], fire).lit(3.0).on("body"),
                block([0.42, 2.02, -0.60], [0.12, 0.52, 0.06], fire).lit(3.0).turned(0.0, 0.0, 28.0).both().on("body"), block([0.0, 2.10, 0.66], [0.10, 0.90, 0.06], fire).lit(3.0).turned(0.0, 0.0, 20.0).on("body"),
                ball([0.86, 2.20, 0.0], [0.76, 0.72, 0.76], rock).of("stone").both().on("body"), Part::new(F::Tower, [1.10, 1.28, -0.10], [0.50, 1.40, 0.54], rock).of("stone").taper(0.7).turned(-14.0, 0.0, 8.0).both().on("body"),
                ball([1.16, 0.60, -0.26], [0.62, 0.56, 0.62], rock).of("stone").both().on("body"), block([0.0, 2.62, -0.20], [0.66, 0.56, 0.60], rock).of("stone").on("body"), eye(0.16, 2.66, -0.52, 0.17, fire),
            ];
            if king {
                p.push(hoop([0.0, 2.94, -0.20], 0.72, 0.12, "#ffc83a").metal().on("body"));
                p.push(cone([0.32, 3.12, -0.20], [0.16, 0.40, 0.16], "#ffd85a").lit(1.4).ring(6, 1, [0.0, 3.12, -0.20]).on("body"));
                p.push(block([0.0, 1.50, 0.70], [1.60, 2.10, 0.08], "#8a1a5a").of("fabric").turned(10.0, 0.0, 0.0).on("body"));
            } else {
                p.push(cone([0.30, 2.92, -0.10], [0.22, 0.60, 0.22], "#c8b8a0").turned(0.0, 0.0, -34.0).both().on("body"));
            }
            walks(legs(Model::of(p), 0.94, 0.42), 1.5, 22.0)
        }
    }
}

/// A tree of dusk: `fir` in layers, or round.
fn tree(fir: bool, leaf: &str, light: &str) -> Model {
    if fir {
        return Model::of(vec![
            rod([0.0, 0.5, 0.0], [0.30, 1.0, 0.30], "#4a3226").of("grain"), cone([0.0, 1.55, 0.0], [2.10, 1.70, 2.10], leaf).of("foliage").fade(light),
            cone([0.05, 2.55, 0.0], [1.60, 1.50, 1.60], leaf).of("foliage").fade(light), cone([0.0, 3.45, 0.04], [1.06, 1.40, 1.06], leaf).of("foliage").fade(light),
        ]);
    }
    Model::of(vec![
        rod([0.0, 0.7, 0.0], [0.32, 1.5, 0.32], "#5a3e2c").of("grain").taper(0.7), rod([0.22, 1.40, 0.0], [0.14, 0.8, 0.14], "#5a3e2c").of("grain").turned(0.0, 0.0, -36.0),
        ball([0.0, 2.15, 0.0], [2.00, 1.60, 1.90], leaf).of("foliage").fade(light), ball([0.66, 1.80, 0.30], [1.20, 1.00, 1.20], leaf).of("foliage").fade(light), ball([-0.60, 1.90, -0.20], [1.30, 1.10, 1.20], leaf).of("foliage").fade(light),
    ])
}

/// The road itself, as one model: trodden earth, stones laid into it and a row of them on each side.
fn road(way: &[Vec3], wide: f32) -> Model {
    /// So far apart along the road the pieces begin.
    const PACE: usize = 4;
    let mut dice = Rng::new(11);
    let mut p = Vec::new();
    for w in way.windows(PACE + 1).step_by(PACE) {
        let (a, b) = (w[0], w[PACE]);
        let (mid, along) = ((a + b) * 0.5, b - a);
        let turn = (-along.x).atan2(-along.z).to_degrees();
        let side = Vec3::new(-along.z, 0.0, along.x).normalize_or(Vec3::X);
        p.push(block([mid.x, mid.y + 0.02, mid.z], [wide, 0.10, along.length() + 0.5], "#8a725a").of("ground").turned(0.0, turn, 0.0));
        for lane in [-0.34f32, 0.0, 0.34] {
            let at = mid + side * (lane + dice.range(-0.05, 0.05)) * wide + along.normalize_or(Vec3::X) * dice.range(-0.2, 0.2);
            let shade = ["#ccbca4", "#b8aa9c", "#d8c6a8", "#aaa29c"][dice.below(4)];
            p.push(block([at.x, at.y + 0.055, at.z], [dice.range(0.44, 0.68), 0.09, dice.range(0.44, 0.74)], shade).of("stone").turned(0.0, turn + dice.range(-16.0, 16.0), 0.0));
        }
        for side in [side, -side] {
            let at = mid + side * wide * 0.53;
            p.push(block([at.x, at.y + 0.08, at.z], [0.26, dice.range(0.20, 0.32), along.length() * 0.84], ["#a8acbe", "#969ab0"][dice.below(2)]).of("stone").turned(dice.range(-3.0, 3.0), turn + dice.range(-6.0, 6.0), 0.0));
        }
    }
    Model::of(p)
}

/// Marks at the corners of every place where one can build.
fn plots(free: &[Vec3]) -> Model {
    /// How far from the middle of a place its corners are, and how long and wide a mark is.
    const FAR: f32 = 0.84;
    const LONG: f32 = 0.30;
    const THIN: f32 = 0.05;
    Model::of(free.iter().flat_map(|c| [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)].into_iter().flat_map(move |(x, z)| {
        [block([c.x + x * (FAR - LONG * 0.5), 0.05, c.z + z * FAR], [LONG, 0.02, THIN], "#c8f0d8"), block([c.x + x * FAR, 0.05, c.z + z * (FAR - LONG * 0.5)], [THIN, 0.02, LONG], "#c8f0d8")]
    })).collect())
}

/// Everything there is to see. `way` is the middle of the road, `free` where one can build.
pub fn models(way: &[Vec3], wide: f32, free: &[Vec3]) -> BTreeMap<String, Model> {
    let mut all = BTreeMap::new();
    let mut add = |name: &str, m: Model| { all.insert(name.to_string(), m); };
    for kind in TOWERS {
        for level in 1..=LEVELS {
            add(&format!("{kind}_base_{level}"), base(kind, level));
            add(&format!("{kind}_head_{level}"), head(kind, level));
        }
    }
    FOES.iter().for_each(|k| add(k, foe(k)));
    add("road", road(way, wide));
    add("plots", plots(free));
    // What flies.
    add("arrow", Model::of(vec![rod([0.0, 0.0, 0.1], [0.07, 0.80, 0.07], "#fff0c0").lit(2.4).turned(90.0, 0.0, 0.0), cone([0.0, 0.0, -0.40], [0.16, 0.26, 0.16], "#f4ffd0").lit(3.0).turned(-90.0, 0.0, 0.0)]));
    add("bomb", Model::of(vec![ball([0.0; 3], [0.46, 0.46, 0.46], "#2a2228").of("enamel"), ball([0.0, 0.24, 0.0], [0.18, 0.18, 0.18], "#ffa03a").lit(5.0)]));
    add("shard", Model::of(vec![gem([0.0; 3], [0.24, 0.24, 0.62], "#aef4ff").lit(3.4)]));
    // Light in the air: rings, beams and the bars over their heads. One metre each, to be stretched.
    add("ring", Model::of(vec![hoop([0.0; 3], 2.0, 0.035, "#ffffff").lit(1.0)]));
    add("disc", Model::of(vec![rod([0.0; 3], [2.0, 0.01, 2.0], "#ffffff").lit(1.0)]));
    add("ray", Model::of(vec![rod([0.0, 0.0, -0.5], [1.0, 1.0, 1.0], "#ffffff").lit(1.0).turned(90.0, 0.0, 0.0)]));
    add("tile", Model::of(vec![block([0.86, 0.0, 0.0], [0.10, 0.06, 1.82], "#ffffff").lit(1.0).ring(4, 1, [0.0; 3])]));
    add("bar", Model::of(vec![block([0.0; 3], [1.0, 1.0, 1.0], "#ffffff").lit(1.0)]));
    // The place.
    for (name, fir, leaf, light) in [("fir", true, "#1e5a4a", "#4a9a78"), ("fir_blue", true, "#28506a", "#5a90a8"), ("oak", false, "#3c7a3e", "#7ab850"), ("maple", false, "#b8502c", "#f0a040")] {
        add(name, tree(fir, leaf, light));
    }
    add("rock", Model::of(vec![ball([0.0, 0.34, 0.0], [1.40, 1.00, 1.20], "#7a7e8e").of("stone"), ball([0.56, 0.18, 0.34], [0.80, 0.60, 0.70], "#6a6e7e").of("stone"), ball([-0.44, 0.60, 0.10], [0.70, 0.60, 0.70], "#8a8e9c").of("stone"), ball([0.0, 0.74, -0.04], [0.9, 0.24, 0.8], "#4a8a5a").of("foliage")]));
    add("ruin", Model::of(vec![
        rod([0.0, 0.14, 0.0], [1.24, 0.28, 1.24], "#8c8ea0").of("stone"), rod([0.0, 1.10, 0.0], [0.80, 1.80, 0.80], "#a4a6b8").of("stone"), Part::new(F::Tower, [0.06, 2.06, 0.0], [0.80, 0.34, 0.74], "#9496a8").of("stone").turned(0.0, 20.0, 12.0),
        rod([0.72, 0.26, 0.60], [0.56, 0.90, 0.56], "#9496a8").of("stone").turned(84.0, 40.0, 0.0),
    ]));
    add("grass", Model::of((0..9).map(|i| { let a = i as f32 * 2.4; let far = 0.08 + i as f32 * 0.05; cone([a.cos() * far, 0.16, a.sin() * far], [0.07, 0.30 + (i % 3) as f32 * 0.1, 0.07], ["#4a9a50", "#6ab858", "#3a8050"][i % 3]).turned(a.sin() * 18.0, 0.0, -a.cos() * 18.0) }).collect()));
    add("flowers", Model::of((0..7).flat_map(|i| { let a = i as f32 * 2.4; let (x, z) = (a.cos() * (0.1 + i as f32 * 0.07), a.sin() * (0.1 + i as f32 * 0.07)); [rod([x, 0.12, z], [0.03, 0.26, 0.03], "#4a8a4a"), ball([x, 0.28, z], [0.14, 0.12, 0.14], ["#ffe08a", "#f4a0d0", "#ffffff"][i % 3]).lit(0.5)] }).collect()));
    add("glowcap", Model::of(vec![rod([0.0, 0.20, 0.0], [0.11, 0.42, 0.11], "#d8e8e0"), ball([0.0, 0.44, 0.0], [0.50, 0.30, 0.50], "#4ac8ff").lit(2.4), rod([0.26, 0.12, 0.12], [0.07, 0.26, 0.07], "#d8e8e0"), ball([0.26, 0.27, 0.12], [0.30, 0.18, 0.30], "#6ae0ff").lit(2.4)]));
    add("reeds", Model::of((0..8).flat_map(|i| { let a = i as f32 * 2.4; let (x, z) = (a.cos() * 0.09 * i as f32, a.sin() * 0.06 * i as f32); [rod([x, 0.45, z], [0.04, 1.0 + (i % 3) as f32 * 0.2, 0.04], "#6a8a4a").turned(a.sin() * 8.0, 0.0, 0.0), rod([x, 0.96 + (i % 3) as f32 * 0.1, z], [0.09, 0.24, 0.09], "#8a5a34")] }).collect()));
    add("post", Model::of(vec![
        block([0.0, 0.14, 0.0], [0.46, 0.28, 0.46], DARK_STONE).of("stone"), rod([0.0, 1.30, 0.0], [0.13, 2.40, 0.13], DARK_WOOD).of("grain"), block([0.30, 2.42, 0.0], [0.76, 0.09, 0.09], DARK_WOOD).of("grain"),
        block([0.60, 2.06, 0.0], [0.26, 0.38, 0.26], "#ffbe6a").lit(4.0), cone([0.60, 2.34, 0.0], [0.46, 0.22, 0.46], IRON).of("panel"), block([0.60, 1.85, 0.0], [0.32, 0.06, 0.32], IRON).of("panel"),
    ]));
    add("bridge", Model::of(vec![
        block([0.0, 0.06, 0.0], [5.8, 0.16, 2.9], WOOD).of("planks"), block([-2.6, 0.17, 0.0], [0.40, 0.08, 2.9], "#a8744a").of("grain").row(11, [0.52, 0.0, 0.0]),
        block([0.0, 0.62, 1.44], [5.8, 0.12, 0.12], DARK_WOOD).of("grain"), block([0.0, 0.62, -1.44], [5.8, 0.12, 0.12], DARK_WOOD).of("grain"),
        block([-2.7, 0.36, 1.44], [0.18, 0.86, 0.18], DARK_WOOD).of("grain").row(4, [1.8, 0.0, 0.0]), block([-2.7, 0.36, -1.44], [0.18, 0.86, 0.18], DARK_WOOD).of("grain").row(4, [1.8, 0.0, 0.0]),
        rod([-1.6, -0.9, 1.2], [0.30, 2.0, 0.30], DARK_WOOD).of("grain").row(2, [3.2, 0.0, 0.0]), rod([-1.6, -0.9, -1.2], [0.30, 2.0, 0.30], DARK_WOOD).of("grain").row(2, [3.2, 0.0, 0.0]),
    ]));
    // Where they come from: a ring of old stones with another place behind it. It looks along +x.
    add("portal", Model::of((0..11).map(|i| {
        let a = (i as f32 / 10.0 * 252.0 - 36.0).to_radians();
        block([0.0, 1.70 + a.sin() * 1.90, a.cos() * 1.90], [0.84, 0.66, 0.80], if i % 2 == 0 { "#5a5670" } else { "#6c6884" }).of("stone").turned(-a.to_degrees(), 0.0, 0.0)
    }).chain([
        block([0.0, 0.12, 0.0], [2.20, 0.26, 4.40], "#5a5670").of("stone"), gem([0.10, 4.02, 0.0], [0.50, 0.86, 0.50], "#d06aff").lit(4.0),
        rod([0.30, 1.0, 2.50], [0.70, 2.0, 0.70], "#6c6884").of("stone").taper(0.8), rod([0.30, 0.7, -2.50], [0.70, 1.4, 0.70], "#6c6884").of("stone").taper(0.8), gem([0.30, 2.28, 2.50], [0.32, 0.56, 0.32], "#d06aff").lit(3.0), gem([0.30, 1.68, -2.50], [0.32, 0.56, 0.32], "#d06aff").lit(3.0),
    ]).collect()));
    add("swirl", Model::of(vec![
        rod([0.0; 3], [2.90, 0.06, 2.90], "#7a2ad0").lit(1.6).turned(0.0, 0.0, 90.0),
        ball([0.06, 0.0, 0.70], [0.10, 0.34, 1.10], "#e08aff").lit(3.0).turned(24.0, 0.0, 0.0).ring(5, 0, [0.0; 3]), ball([0.08, 0.0, 0.0], [0.12, 0.80, 0.80], "#ffd8ff").lit(3.4),
    ]));
    // What all of it is about: a hall with its fire outside, windows warm. Its door looks along -x.
    let beam = |at, size| block(at, size, DARK_WOOD).of("grain");
    let window = |z: f32| vec![block([-2.03, 1.62, z], [0.08, 0.86, 0.62], "#ffc068").lit(2.6), beam([-2.09, 1.62, z], [0.06, 0.92, 0.07]), beam([-2.09, 1.62, z], [0.06, 0.07, 0.68])];
    let mut hall = vec![
        block([0.0, 0.40, 0.0], [4.2, 0.80, 6.4], "#7c7e8c").of("stone"), block([0.0, 1.65, 0.0], [4.0, 1.90, 6.2], "#e0cca4").of("plaster"),
        Part::new(F::Wedge, [-1.26, 3.60, 0.0], [7.2, 2.10, 2.60], "#a8442e").of("tiles").turned(0.0, 90.0, 0.0), Part::new(F::Wedge, [1.26, 3.60, 0.0], [7.2, 2.10, 2.60], "#a8442e").of("tiles").turned(0.0, -90.0, 0.0),
        beam([0.0, 4.68, 0.0], [0.26, 0.20, 7.4]), beam([-2.02, 2.56, 0.0], [0.14, 0.16, 6.3]), beam([-2.02, 0.82, 0.0], [0.14, 0.14, 6.3]),
        block([-2.04, 1.16, 0.0], [0.12, 1.90, 1.16], "#6a4026").of("planks"), block([-2.10, 1.16, 0.0], [0.08, 1.60, 0.10], BRASS).metal(), beam([-2.06, 2.16, 0.0], [0.18, 0.18, 1.5]),
        block([0.9, 4.60, 1.7], [0.80, 2.00, 0.80], "#8a6a60").of("brick"), block([0.9, 5.66, 1.7], [0.96, 0.18, 0.96], "#6a5450").of("stone"),
        block([0.0, 1.62, 3.12], [0.70, 0.86, 0.06], "#ffc068").lit(2.6).row(2, [1.4, 0.0, 0.0]), block([-1.98, 1.65, 3.08], [0.20, 1.9, 0.20], DARK_WOOD).of("grain"), block([-1.98, 1.65, -3.08], [0.20, 1.9, 0.20], DARK_WOOD).of("grain"), block([1.98, 1.65, 3.08], [0.20, 1.9, 0.20], DARK_WOOD).of("grain"),
    ];
    hall.extend(window(1.75));
    hall.extend(window(-1.75));
    add("hall", Model::of(hall));
    add("hearth", Model::of(vec![
        rod([0.0, 0.16, 0.0], [2.10, 0.32, 2.10], "#8a8c9c").of("stone"), rod([0.0, 0.58, 0.0], [0.90, 0.70, 0.90], "#7a7c8c").of("stone").taper(0.8), rod([0.0, 1.06, 0.0], [1.10, 0.34, 1.10], BRASS).metal().taper(1.5),
        ball([0.0, 1.24, 0.0], [1.30, 0.20, 1.30], "#ff8a2a").lit(3.4), cone([0.0, 1.66, 0.0], [0.80, 1.10, 0.80], "#ffb04a").lit(4.0), cone([0.22, 1.50, 0.14], [0.46, 0.80, 0.46], "#ffe08a").lit(5.0), cone([-0.22, 1.46, -0.10], [0.46, 0.76, 0.46], "#ff7a2a").lit(4.0),
    ]));
    add("house", Model::of(vec![
        block([0.0, 1.0, 0.0], [2.6, 2.0, 2.2], "#cdbb98").of("plaster"), Part::new(F::Wedge, [0.0, 2.60, 0.66], [3.1, 1.30, 1.36], "#6a4a5a").of("tiles"), Part::new(F::Wedge, [0.0, 2.60, -0.66], [3.1, 1.30, 1.36], "#6a4a5a").of("tiles").turned(0.0, 180.0, 0.0),
        block([0.62, 1.10, 1.12], [0.52, 0.56, 0.06], "#ffc068").lit(3.0).both(), block([0.0, 0.74, 1.12], [0.56, 1.40, 0.06], DARK_WOOD).of("planks"), block([0.8, 3.0, -0.4], [0.44, 1.2, 0.44], "#7a6a64").of("brick"),
    ]));
    all
}

// ---- Pictures for the screen ------------------------------------------------------------------

/// How many pixels a picture of a model has each way.
const ICON: usize = 30;

/// A picture of a model, seen from the front, a little from above and from one side.
fn portrait(parts: &[Part]) -> Sprite {
    let parts: Vec<&Part> = parts.iter().collect();
    let toward = Vec3::new(-0.42, 0.50, -1.0).normalize();
    let right = Vec3::Y.cross(toward).normalize();
    let up = toward.cross(right);
    // As large as it fits.
    let (mut low, mut high) = (Vec2::MAX, Vec2::MIN);
    for p in &parts {
        let (a, b) = p.bounds();
        for i in 0..8 {
            let c = Vec3::new(if i & 1 == 0 { a.x } else { b.x }, if i & 2 == 0 { a.y } else { b.y }, if i & 4 == 0 { a.z } else { b.z });
            let c = Vec2::new(c.dot(right), c.dot(up));
            (low, high) = (low.min(c), high.max(c));
        }
    }
    let (mid, step) = ((low + high) * 0.5, (high - low).max_element() * 0.94 / ICON as f32);
    /// Farther than any model reaches, and how often the way to it is halved to find where it begins.
    const FAR: f32 = 12.0;
    const HALVES: usize = 7;
    let cell = |x: usize, y: usize| -> Option<(f32, usize)> {
        let at = right * (mid.x + (x as f32 + 0.5 - ICON as f32 * 0.5) * step) + up * (mid.y - (y as f32 + 0.5 - ICON as f32 * 0.5) * step);
        parts.iter().enumerate().filter(|(_, p)| p.meets(at + toward * FAR, at - toward * FAR)).map(|(i, p)| {
            let (mut near, mut far) = (-FAR, FAR);
            for _ in 0..HALVES {
                let half = (near + far) * 0.5;
                if p.meets(at + toward * FAR, at - toward * half) { far = half } else { near = half }
            }
            (far, i)
        }).min_by(|a, b| a.0.total_cmp(&b.0))
    };
    let all: Vec<Option<(f32, usize)>> = (0..ICON * ICON).map(|i| cell(i % ICON, i / ICON)).collect();
    let deep = |x: i32, y: i32| (x >= 0 && y >= 0 && x < ICON as i32 && y < ICON as i32).then(|| all[y as usize * ICON + x as usize]).flatten().map(|c| c.0);
    let mut inks: Vec<Vec3> = Vec::new();
    let letters = gos_core::assets::INKS.as_bytes();
    let rows = (0..ICON as i32).map(|y| (0..ICON as i32).map(|x| {
        let Some((far, i)) = all[y as usize * ICON + x as usize] else { return '.' };
        // Lit from the upper left, by how the surface leans.
        let lean = |dx: i32, dy: i32| deep(x + dx, y + dy).map_or(0.3, |d| ((d - far) / step).clamp(-1.0, 1.0));
        let light = if parts[i].glow > 0.8 { 1.1 } else { (0.78 + 0.16 * (lean(-1, 0) - lean(1, 0)) + 0.16 * (lean(0, -1) - lean(0, 1))).clamp(0.45, 1.15) };
        /// Colors are kept to so many steps, for a sprite has only so many inks.
        const STEPS: f32 = 7.0;
        let ink = ((parts[i].color * light).clamp(Vec3::ZERO, Vec3::ONE) * STEPS).round() / STEPS;
        let n = inks.iter().position(|k| k.distance(ink) < 0.01).unwrap_or_else(|| {
            if inks.len() < letters.len() { inks.push(ink); inks.len() - 1 } else { inks.iter().enumerate().min_by(|a, b| a.1.distance(ink).total_cmp(&b.1.distance(ink))).map_or(0, |k| k.0) }
        });
        letters[n] as char
    }).collect()).collect();
    Sprite { inks, frames: vec![rows], reels: Vec::new() }
}

/// The pictures on the screen: of every tower and of everybody who comes, and a few signs.
pub fn sprites(models: &BTreeMap<String, Model>) -> BTreeMap<String, Sprite> {
    let mut all = BTreeMap::new();
    for kind in TOWERS {
        let mut parts = models[&format!("{kind}_base_2")].all_parts();
        parts.extend(models[&format!("{kind}_head_2")].all_parts().into_iter().map(|mut p| { p.at.y += neck(kind, 2); p }));
        all.insert(kind.to_string(), portrait(&parts));
    }
    for kind in FOES {
        all.insert(kind.to_string(), portrait(&models[kind].all_parts()));
    }
    let sign = |rows: &[&str]| Sprite::draw(&[rows]).inks(&["#3a1010", "#e0343c", "#ff8a80", "#7a4a10", "#ffc43c", "#fff0a0", "#3a3a4c"]);
    all.insert("heart".into(), sign(&[".00...00.", "0110.0110", "012111110", "011111110", "011111110", ".0111110.", "..01110..", "...010...", "....0...."]));
    all.insert("coin".into(), sign(&["..33333..", ".3444443.", "344555443", "345444443", "345443443", "345443443", "344333443", ".3444443.", "..33333.."]));
    let star = ["......3......", ".....343.....", ".....343.....", "....34543....", "3333345433333", "3445555554443", ".34455554443.", "..344555443..", "..344444443..", ".34444344443.", ".3443...3443.", "343.......343", "33.........33"];
    all.insert("star".into(), sign(&star));
    all.insert("no_star".into(), Sprite { inks: vec![Vec3::new(0.16, 0.17, 0.24); 7], ..sign(&star) });
    all
}
