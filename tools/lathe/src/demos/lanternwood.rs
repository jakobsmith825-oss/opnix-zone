//! LANTERNWOOD: a whole small role-playing game. A village with people who want something, a land
//! with camps and a wood, shops, spells, levels, a crypt with riddles and a king at its end.
//! Everything one owns is kept, and up to four play it together.

use super::{TOP, block, n, put, scene};
use glam::Vec3;
use oz_lathe::{
    assets::{Form as F, Lay, Model, Part, Song, Sound, Tile, Tiles},
    kinds::Kind as K,
    land::Relief,
    project::{Action, Project},
    scene::{Id, Node, Scene},
    value::Cell,
};

// ---- Models -----------------------------------------------------------------------------------

/// The colors of somebody with arms and legs.
struct Dress {
    skin: &'static str,
    shirt: &'static str,
    legs: &'static str,
    boots: &'static str,
    surface: &'static str,
}

/// Somebody 1.7 metres tall with joints, before hair, hats and beards.
fn person(d: Dress, mut more: Vec<Part>) -> Model {
    let mut all = vec![
        Part::new(F::Block, [0.0, 1.06, 0.0], [0.46, 0.56, 0.27], d.shirt).of(d.surface).on("torso"),
        Part::new(F::Block, [0.0, 0.79, 0.0], [0.42, 0.12, 0.29], d.boots).of("grain").on("torso"),
        Part::new(F::Ball, [0.0, 1.53, 0.0], [0.34, 0.38, 0.34], d.skin).on("head"),
        Part::new(F::Ball, [0.075, 1.56, -0.155], [0.055, 0.075, 0.04], "#14161c").both().on("head"),
        Part::new(F::Ball, [0.29, 1.27, 0.0], [0.21, 0.21, 0.23], d.shirt).of(d.surface).both().on("arm_right"),
        Part::new(F::Rod, [0.30, 1.02, 0.0], [0.15, 0.46, 0.15], d.shirt).of(d.surface).both().on("arm_right"),
        Part::new(F::Ball, [0.30, 0.76, 0.0], [0.15, 0.16, 0.15], d.skin).both().on("arm_right"),
        Part::new(F::Rod, [0.12, 0.55, 0.0], [0.18, 0.46, 0.19], d.legs).both().on("leg_right"),
        Part::new(F::Rod, [0.12, 0.22, 0.0], [0.17, 0.34, 0.18], d.boots).of("grain").both().on("leg_right"),
        Part::new(F::Block, [0.12, 0.05, -0.05], [0.17, 0.10, 0.30], d.boots).of("grain").both().on("leg_right"),
    ];
    all.append(&mut more);
    moves(Model::of(all).soft(0.02))
}

/// The joints of somebody with arms and legs, and all they can do.
fn moves(m: Model) -> Model {
    let (r, l, a, b, t, h) = ("leg_right", "leg_left", "arm_right", "arm_left", "torso", "head");
    m.limb(t, "", [0.0, 0.80, 0.0]).limb(h, t, [0.0, 1.36, 0.0]).limb(a, t, [0.27, 1.27, 0.0]).limb(b, t, [-0.27, 1.27, 0.0]).limb(r, "", [0.12, 0.78, 0.0]).limb(l, "", [-0.12, 0.78, 0.0])
        .clip("idle", 2.6, true, &[(0.0, a, [4.0, 0.0, 5.0]), (1.3, a, [8.0, 0.0, 8.0]), (0.0, b, [4.0, 0.0, -5.0]), (1.3, b, [8.0, 0.0, -8.0]), (0.0, h, [0.0, 0.0, 0.0]), (1.3, h, [3.0, 4.0, 0.0])])
        .clip("run", 0.62, true, &[(0.0, r, [42.0, 0.0, 0.0]), (0.31, r, [-38.0, 0.0, 0.0]), (0.0, l, [-38.0, 0.0, 0.0]), (0.31, l, [42.0, 0.0, 0.0]), (0.0, a, [-40.0, 0.0, 6.0]), (0.31, a, [42.0, 0.0, 6.0]), (0.0, b, [42.0, 0.0, -6.0]), (0.31, b, [-40.0, 0.0, -6.0]), (0.0, t, [-9.0, 7.0, 0.0]), (0.31, t, [-9.0, -7.0, 0.0])])
        .clip("jump", 0.4, false, &[(0.0, r, [10.0, 0.0, 0.0]), (0.2, r, [50.0, 0.0, 0.0]), (0.2, l, [-20.0, 0.0, 0.0]), (0.2, a, [70.0, 0.0, 30.0]), (0.2, b, [70.0, 0.0, -30.0])])
        .clip("slash1", 0.30, false, &[(0.0, t, [0.0, -38.0, 0.0]), (0.17, t, [-10.0, 34.0, 0.0]), (0.30, t, [-6.0, 26.0, 0.0]), (0.0, a, [95.0, -70.0, 0.0]), (0.17, a, [80.0, 62.0, 0.0]), (0.30, a, [60.0, 60.0, 0.0]), (0.0, r, [-14.0, 0.0, 0.0]), (0.17, r, [26.0, 0.0, 0.0]), (0.17, l, [-22.0, 0.0, 0.0])])
        .clip("slash2", 0.30, false, &[(0.0, t, [-6.0, 36.0, 0.0]), (0.17, t, [-10.0, -36.0, 0.0]), (0.30, t, [-4.0, -26.0, 0.0]), (0.0, a, [80.0, 66.0, 0.0]), (0.17, a, [92.0, -62.0, 0.0]), (0.30, a, [70.0, -58.0, 0.0]), (0.17, l, [26.0, 0.0, 0.0]), (0.17, r, [-22.0, 0.0, 0.0])])
        .clip("slash3", 0.46, false, &[(0.0, t, [6.0, 0.0, 0.0]), (0.12, t, [16.0, 0.0, 0.0]), (0.24, t, [-26.0, 0.0, 0.0]), (0.46, t, [-18.0, 0.0, 0.0]), (0.0, a, [120.0, 0.0, 0.0]), (0.12, a, [205.0, 0.0, 0.0]), (0.24, a, [46.0, 0.0, 0.0]), (0.46, a, [38.0, 0.0, 0.0]), (0.12, b, [150.0, 20.0, 0.0]), (0.24, b, [40.0, 20.0, 0.0]), (0.24, r, [34.0, 0.0, 0.0]), (0.24, l, [-30.0, 0.0, 0.0])])
        .clip("shoot", 0.42, false, &[(0.0, t, [0.0, -50.0, 0.0]), (0.42, t, [0.0, -46.0, 0.0]), (0.0, b, [90.0, 50.0, 0.0]), (0.42, b, [88.0, 48.0, 0.0]), (0.0, a, [90.0, 40.0, 0.0]), (0.10, a, [84.0, -30.0, 0.0]), (0.42, a, [40.0, -40.0, 0.0])])
        .clip("cast", 0.50, false, &[(0.0, a, [60.0, 0.0, 30.0]), (0.12, a, [160.0, 0.0, 20.0]), (0.24, a, [92.0, 0.0, 0.0]), (0.50, a, [84.0, 0.0, 0.0]), (0.0, b, [60.0, 0.0, -30.0]), (0.12, b, [160.0, 0.0, -20.0]), (0.24, b, [92.0, 0.0, 0.0]), (0.50, b, [84.0, 0.0, 0.0]), (0.24, t, [-12.0, 0.0, 0.0])])
        .clip("roll", 0.42, false, &[(0.0, "", [0.0, 0.0, 0.0]), (0.14, "", [-120.0, 0.0, 0.0]), (0.28, "", [-240.0, 0.0, 0.0]), (0.42, "", [-360.0, 0.0, 0.0]), (0.1, r, [100.0, 0.0, 0.0]), (0.1, l, [100.0, 0.0, 0.0]), (0.1, a, [80.0, 0.0, 0.0]), (0.1, b, [80.0, 0.0, 0.0]), (0.1, t, [-30.0, 0.0, 0.0])])
        .clip("wind", 0.36, false, &[(0.0, a, [40.0, 0.0, 0.0]), (0.34, a, [190.0, 0.0, 14.0]), (0.34, t, [12.0, -14.0, 0.0]), (0.34, b, [50.0, 0.0, -20.0])])
        .clip("strike", 0.30, false, &[(0.0, a, [190.0, 0.0, 14.0]), (0.12, a, [40.0, 20.0, 0.0]), (0.30, a, [34.0, 20.0, 0.0]), (0.0, t, [12.0, 0.0, 0.0]), (0.12, t, [-24.0, 10.0, 0.0])])
        .clip("fallen", 0.55, false, &[(0.0, "", [0.0, 0.0, 0.0]), (0.4, "", [86.0, 0.0, 0.0]), (0.46, "", [82.0, 0.0, 0.0]), (0.55, "", [86.0, 0.0, 0.0]), (0.4, a, [40.0, 0.0, 60.0]), (0.4, b, [20.0, 0.0, -70.0])])
        .clip("wave", 1.2, true, &[(0.0, a, [0.0, 0.0, 150.0]), (0.6, a, [0.0, 0.0, 120.0])])
}

fn people(p: &mut Project) {
    let mut add = |name: &str, m: Model| p.models.insert(name.into(), m);
    let head = |form, at, size, paint| Part::new(form, at, size, paint).on("head");
    let torso = |form, at, size, paint| Part::new(form, at, size, paint).on("torso");
    // The hero: a hooded cloak over chain, and a lantern on the belt.
    add("hero", person(Dress { skin: "#e8b088", shirt: "#3f5c7a", legs: "#3a3340", boots: "#5a3c28", surface: "fabric" }, vec![
        head(F::Ball, [0.0, 1.60, 0.045], [0.42, 0.42, 0.40], "#a8342c").of("fabric"),
        head(F::Cone, [0.0, 1.74, 0.17], [0.26, 0.30, 0.26], "#a8342c").of("fabric").turned(62.0, 0.0, 0.0),
        torso(F::Block, [0.0, 1.30, 0.03], [0.54, 0.12, 0.34], "#a8342c").of("fabric"),
        torso(F::Block, [0.0, 0.93, 0.19], [0.50, 0.84, 0.05], "#8c2a26").of("fabric").turned(7.0, 0.0, 0.0),
        torso(F::Block, [0.0, 1.10, -0.14], [0.10, 0.50, 0.03], "#c8a050").of("grain").turned(0.0, 0.0, 32.0),
        torso(F::Ball, [-0.24, 0.74, -0.08], [0.12, 0.16, 0.12], "#ffc86a").lit(2.6),
        torso(F::Rod, [-0.24, 0.84, -0.08], [0.09, 0.04, 0.09], "#4a4038").of("panel"),
        Part::new(F::Rod, [0.30, 0.90, 0.0], [0.18, 0.18, 0.18], "#7a5236").of("grain").both().on("arm_right"),
    ]));
    add("marn", person(Dress { skin: "#d8a880", shirt: "#6a5a8a", legs: "#4a4060", boots: "#4a3424", surface: "fabric" }, vec![
        torso(F::Cone, [0.0, 0.62, 0.0], [0.62, 0.90, 0.50], "#6a5a8a").of("fabric"),
        head(F::Ball, [0.0, 1.38, -0.12], [0.28, 0.42, 0.18], "#e8e4dc").of("fabric"),
        head(F::Ball, [0.0, 1.64, 0.04], [0.38, 0.26, 0.38], "#e8e4dc").of("fabric"),
        Part::new(F::Rod, [0.38, 0.95, -0.14], [0.06, 1.9, 0.06], "#7a5434").of("grain").on("arm_right"),
        Part::new(F::Gem, [0.38, 1.98, -0.14], [0.16, 0.26, 0.16], "#ffd890").lit(2.0).on("arm_right"),
    ]));
    add("isa", person(Dress { skin: "#a8704c", shirt: "#4a9a78", legs: "#3a6a58", boots: "#4a3424", surface: "fabric" }, vec![
        torso(F::Cone, [0.0, 0.60, 0.0], [0.70, 0.96, 0.56], "#e8e0cc").of("fabric"),
        head(F::Ball, [0.0, 1.62, 0.05], [0.42, 0.36, 0.40], "#1c1418"),
        head(F::Ball, [0.0, 1.70, 0.24], [0.24, 0.24, 0.24], "#1c1418"),
        head(F::Ring, [0.0, 1.66, 0.02], [0.42, 0.06, 0.42], "#6ad8a8").lit(0.5),
    ]));
    add("bron", person(Dress { skin: "#c88860", shirt: "#8a4a34", legs: "#3a3438", boots: "#2a2422", surface: "fabric" }, vec![
        torso(F::Block, [0.0, 0.98, -0.15], [0.40, 0.72, 0.04], "#4a3428").of("grain"),
        head(F::Ball, [0.0, 1.42, -0.10], [0.32, 0.26, 0.24], "#c8582a").of("fabric"),
        Part::new(F::Ball, [0.31, 1.10, 0.0], [0.24, 0.40, 0.24], "#c88860").both().on("arm_right"),
    ]));
    add("wick", person(Dress { skin: "#f0c8a0", shirt: "#c8963c", legs: "#5a4a30", boots: "#3a2a20", surface: "fabric" }, vec![
        head(F::Rod, [0.0, 1.70, 0.0], [0.62, 0.04, 0.62], "#4a6a3a").of("fabric"),
        head(F::Rod, [0.0, 1.82, 0.0], [0.34, 0.22, 0.34], "#4a6a3a").of("fabric").taper(0.8),
        torso(F::Block, [0.0, 1.08, 0.24], [0.46, 0.56, 0.24], "#8a5a34").of("grain"),
        torso(F::Rod, [0.0, 1.42, 0.24], [0.18, 0.54, 0.18], "#b87a50").of("fabric").turned(0.0, 0.0, 90.0),
    ]));
    let raider = |cloth| Dress { skin: "#c89870", shirt: cloth, legs: "#4a4034", boots: "#2e241c", surface: "fabric" };
    let mask = || head(F::Block, [0.0, 1.46, -0.10], [0.34, 0.16, 0.20], "#2a2630").of("fabric");
    let hood = || head(F::Ball, [0.0, 1.60, 0.04], [0.42, 0.40, 0.40], "#3c3440").of("fabric");
    add("raider", person(raider("#6a3c34"), vec![mask(), hood(), torso(F::Block, [0.0, 1.10, -0.13], [0.34, 0.34, 0.05], "#5a5248").of("corroded")]));
    add("raider_archer", person(raider("#4c5a34"), vec![mask(), hood(), torso(F::Rod, [0.12, 1.16, 0.20], [0.14, 0.50, 0.14], "#7a5434").of("grain").turned(0.0, 0.0, 20.0)]));
    add("chief", person(raider("#8a2c24"), vec![
        head(F::Ball, [0.0, 1.62, 0.02], [0.42, 0.34, 0.42], "#8a8e98").of("corroded"),
        head(F::Cone, [0.22, 1.80, 0.0], [0.10, 0.34, 0.10], "#e8e0c8").turned(0.0, 0.0, -34.0).both(),
        head(F::Ball, [0.0, 1.38, -0.12], [0.26, 0.30, 0.18], "#2a1c14").of("fabric"),
        Part::new(F::Ball, [0.32, 1.34, 0.0], [0.34, 0.26, 0.36], "#8a8e98").of("corroded").both().on("arm_right"),
        torso(F::Ball, [0.0, 1.30, 0.12], [0.66, 0.34, 0.34], "#5a4634").of("foliage"),
    ]));
    // Bones: the same joints, much less on them.
    let bone = |form, at, size, on: &str| Part::new(form, at, size, "#d8d0b8").of("chipped").on(on);
    let bones = |more: Vec<Part>| {
        let mut all = vec![
            bone(F::Rod, [0.0, 1.05, 0.04], [0.09, 0.56, 0.09], "torso"), bone(F::Block, [0.0, 0.80, 0.0], [0.32, 0.10, 0.16], "torso"),
            bone(F::Ring, [0.0, 1.24, 0.0], [0.42, 0.10, 0.28], "torso"), bone(F::Ring, [0.0, 1.12, 0.0], [0.38, 0.10, 0.26], "torso"), bone(F::Ring, [0.0, 1.00, 0.0], [0.32, 0.10, 0.22], "torso"),
            bone(F::Ball, [0.0, 1.55, 0.0], [0.32, 0.34, 0.34], "head"), bone(F::Block, [0.0, 1.41, -0.07], [0.20, 0.10, 0.18], "head"),
            Part::new(F::Ball, [0.075, 1.55, -0.14], [0.09, 0.10, 0.08], "#b06aff").lit(3.0).both().on("head"),
            bone(F::Rod, [0.28, 1.02, 0.0], [0.07, 0.52, 0.07], "arm_right").both(), bone(F::Ball, [0.28, 0.76, 0.0], [0.12, 0.12, 0.12], "arm_right").both(),
            bone(F::Rod, [0.12, 0.42, 0.0], [0.08, 0.76, 0.08], "leg_right").both(), bone(F::Block, [0.12, 0.04, -0.05], [0.12, 0.07, 0.26], "leg_right").both(),
        ];
        all.extend(more);
        moves(Model::of(all))
    };
    add("bones", bones(vec![]));
    let robe = |form, at, size, on: &str| Part::new(form, at, size, "#3a2a5a").of("fabric").on(on);
    add("king", bones(vec![
        robe(F::Cone, [0.0, 0.56, 0.0], [0.90, 1.10, 0.80], "torso"), robe(F::Ball, [0.32, 1.32, 0.0], [0.40, 0.30, 0.42], "arm_right").both(), robe(F::Block, [0.0, 0.90, 0.24], [0.80, 1.40, 0.06], "torso").turned(10.0, 0.0, 0.0),
        head(F::Ring, [0.0, 1.70, 0.0], [0.40, 0.14, 0.40], "#ffc84a").lit(0.9),
        head(F::Cone, [0.0, 1.82, -0.17], [0.08, 0.22, 0.08], "#ffc84a").lit(0.9), head(F::Cone, [0.16, 1.80, -0.05], [0.07, 0.18, 0.07], "#ffc84a").lit(0.9).both(), head(F::Cone, [0.10, 1.80, 0.14], [0.07, 0.18, 0.07], "#ffc84a").lit(0.9).both(),
        torso(F::Gem, [0.0, 1.14, -0.10], [0.18, 0.24, 0.18], "#ff9a3a").lit(4.0),
    ]));
}

fn beasts(p: &mut Project) {
    let mut add = |name: &str, m: Model| p.models.insert(name.into(), m);
    add("mudling", Model::of(vec![
        Part::new(F::Ball, [0.0, 0.34, 0.0], [0.86, 0.74, 0.80], "#6a4c32").of("ground"),
        Part::new(F::Ball, [0.0, 0.10, 0.0], [1.06, 0.26, 1.00], "#573c28").of("ground"),
        Part::new(F::Ball, [0.17, 0.50, -0.30], [0.18, 0.20, 0.14], "#ffe27a").lit(1.6).both(),
        Part::new(F::Ball, [0.17, 0.50, -0.37], [0.07, 0.12, 0.05], "#1a120c").both(),
        Part::new(F::Ball, [0.42, 0.34, -0.12], [0.24, 0.34, 0.24], "#7a5a3c").of("ground").on("arm_right").both(),
        Part::new(F::Rod, [0.0, 0.76, 0.05], [0.04, 0.26, 0.04], "#5aa84a").of("grain"),
        Part::new(F::Ball, [0.09, 0.90, 0.05], [0.20, 0.07, 0.13], "#6ac85a").of("foliage").turned(0.0, 0.0, 22.0).both(),
    ]).soft(0.07).limb("arm_right", "", [0.32, 0.46, 0.0]).limb("arm_left", "", [-0.32, 0.46, 0.0])
        .clip("idle", 1.2, true, &[(0.0, "", [0.0, 0.0, -2.0]), (0.6, "", [0.0, 0.0, 2.0])])
        .clip("run", 0.5, true, &[(0.0, "", [-6.0, 0.0, -8.0]), (0.25, "", [-6.0, 0.0, 8.0]), (0.0, "arm_right", [50.0, 0.0, 20.0]), (0.25, "arm_right", [-50.0, 0.0, 20.0]), (0.0, "arm_left", [-50.0, 0.0, -20.0]), (0.25, "arm_left", [50.0, 0.0, -20.0])])
        .clip("wind", 0.36, false, &[(0.34, "", [20.0, 0.0, 0.0]), (0.34, "arm_right", [150.0, 0.0, 30.0]), (0.34, "arm_left", [150.0, 0.0, -30.0])])
        .clip("strike", 0.3, false, &[(0.0, "", [20.0, 0.0, 0.0]), (0.12, "", [-26.0, 0.0, 0.0]), (0.0, "arm_right", [150.0, 0.0, 30.0]), (0.12, "arm_right", [40.0, 0.0, 0.0]), (0.0, "arm_left", [150.0, 0.0, -30.0]), (0.12, "arm_left", [40.0, 0.0, 0.0])])
        .clip("fallen", 0.5, false, &[(0.0, "", [0.0, 0.0, 0.0]), (0.4, "", [70.0, 0.0, 40.0])]));
    let fur = |form, at, size, on: &str| Part::new(form, at, size, "#46505c").of("foliage").on(on);
    add("hound", Model::of(vec![
        fur(F::Ball, [0.0, 0.62, -0.18], [0.44, 0.48, 0.70], ""), fur(F::Ball, [0.0, 0.60, 0.30], [0.36, 0.38, 0.62], ""),
        fur(F::Ball, [0.0, 0.86, -0.56], [0.32, 0.32, 0.38], "head"), fur(F::Block, [0.0, 0.80, -0.78], [0.16, 0.14, 0.26], "head"),
        fur(F::Cone, [0.10, 1.06, -0.50], [0.10, 0.22, 0.10], "head").both(),
        Part::new(F::Ball, [0.10, 0.90, -0.71], [0.07, 0.07, 0.05], "#ff5a3a").lit(3.0).both().on("head"),
        Part::new(F::Cone, [0.0, 0.94, -0.10], [0.10, 0.36, 0.10], "#7ab04a").of("foliage"), Part::new(F::Cone, [0.0, 0.90, 0.14], [0.09, 0.32, 0.09], "#7ab04a").of("foliage"), Part::new(F::Cone, [0.0, 0.86, 0.36], [0.08, 0.26, 0.08], "#7ab04a").of("foliage"),
        fur(F::Rod, [0.0, 0.72, 0.70], [0.10, 0.44, 0.10], "tail").turned(60.0, 0.0, 0.0),
        fur(F::Rod, [0.15, 0.28, -0.34], [0.12, 0.56, 0.13], "fore_right").both(), fur(F::Rod, [0.14, 0.28, 0.44], [0.12, 0.56, 0.13], "hind_right").both(),
    ]).soft(0.05).limb("head", "", [0.0, 0.76, -0.42]).limb("tail", "", [0.0, 0.66, 0.54]).limb("fore_right", "", [0.15, 0.54, -0.34]).limb("fore_left", "", [-0.15, 0.54, -0.34]).limb("hind_right", "", [0.14, 0.54, 0.44]).limb("hind_left", "", [-0.14, 0.54, 0.44])
        .clip("idle", 1.8, true, &[(0.0, "tail", [0.0, -16.0, 0.0]), (0.9, "tail", [0.0, 16.0, 0.0]), (0.0, "head", [0.0, 0.0, 0.0]), (0.9, "head", [-6.0, 10.0, 0.0])])
        .clip("run", 0.42, true, &[(0.0, "fore_right", [50.0, 0.0, 0.0]), (0.21, "fore_right", [-46.0, 0.0, 0.0]), (0.0, "fore_left", [30.0, 0.0, 0.0]), (0.21, "fore_left", [-50.0, 0.0, 0.0]), (0.0, "hind_right", [-46.0, 0.0, 0.0]), (0.21, "hind_right", [46.0, 0.0, 0.0]), (0.0, "hind_left", [-30.0, 0.0, 0.0]), (0.21, "hind_left", [50.0, 0.0, 0.0]), (0.0, "", [5.0, 0.0, 0.0]), (0.21, "", [-5.0, 0.0, 0.0])])
        .clip("wind", 0.36, false, &[(0.34, "", [-12.0, 0.0, 0.0]), (0.34, "head", [24.0, 0.0, 0.0]), (0.34, "hind_right", [-24.0, 0.0, 0.0]), (0.34, "hind_left", [-24.0, 0.0, 0.0])])
        .clip("strike", 0.3, false, &[(0.0, "", [-12.0, 0.0, 0.0]), (0.12, "", [18.0, 0.0, 0.0]), (0.12, "fore_right", [80.0, 0.0, 0.0]), (0.12, "fore_left", [80.0, 0.0, 0.0]), (0.12, "head", [-20.0, 0.0, 0.0])])
        .clip("fallen", 0.5, false, &[(0.0, "", [0.0, 0.0, 0.0]), (0.4, "", [0.0, 0.0, 88.0])]));
    add("wisp", Model::of(vec![
        Part::new(F::Ball, [0.0, 0.9, 0.0], [0.30, 0.34, 0.30], "#9ae8ff").lit(3.4),
        Part::new(F::Cone, [0.0, 1.16, 0.08], [0.22, 0.40, 0.22], "#5ab0ff").lit(2.4).turned(14.0, 0.0, 0.0),
        Part::new(F::Ball, [0.07, 0.94, -0.14], [0.05, 0.09, 0.04], "#06141e").both(),
        Part::new(F::Gem, [0.34, 0.9, 0.0], [0.08, 0.18, 0.08], "#d8f6ff").lit(2.4).on("ring"), Part::new(F::Gem, [-0.17, 0.9, 0.30], [0.08, 0.18, 0.08], "#d8f6ff").lit(2.4).on("ring"), Part::new(F::Gem, [-0.17, 0.9, -0.30], [0.08, 0.18, 0.08], "#d8f6ff").lit(2.4).on("ring"),
    ]).limb("ring", "", [0.0, 0.9, 0.0]).clip("idle", 1.8, true, &[(0.0, "ring", [0.0, 0.0, 8.0]), (0.6, "ring", [0.0, 120.0, 8.0]), (1.2, "ring", [0.0, 240.0, 8.0])])
        .clip("wind", 0.5, false, &[(0.0, "ring", [0.0, 0.0, 0.0]), (0.25, "ring", [0.0, 170.0, 0.0]), (0.5, "ring", [0.0, 340.0, 60.0])])
        .clip("fallen", 0.4, false, &[(0.0, "", [0.0, 0.0, 0.0]), (0.4, "", [0.0, 160.0, 60.0])]));
}

fn tools(p: &mut Project) {
    let mut add = |name: &str, m: Model| p.models.insert(name.into(), m);
    // Blades point up from the hand.
    let blade = |paint: &str, surface: &str, glow: f32, long: f32, hilt: &str| Model::of(vec![
        Part::new(F::Block, [0.0, 0.12 + long * 0.5, 0.0], [0.085, long, 0.025], paint).of(surface).lit(glow),
        Part::new(F::Cone, [0.0, 0.12 + long + 0.06, 0.0], [0.085, 0.14, 0.025], paint).of(surface).lit(glow),
        Part::new(F::Block, [0.0, 0.10, 0.0], [0.26, 0.05, 0.06], hilt).of("panel"),
        Part::new(F::Rod, [0.0, 0.0, 0.0], [0.045, 0.18, 0.045], "#4a3020").of("grain"), Part::new(F::Ball, [0.0, -0.10, 0.0], [0.07, 0.07, 0.07], hilt).of("panel"),
    ]);
    add("sword_rusty", blade("#a08a78", "corroded", 0.0, 0.70, "#6a5a4a"));
    add("sword_steel", blade("#d8e0ec", "sheet", 0.0, 0.84, "#c8a050"));
    add("sword_ember", blade("#ff9a4a", "plain", 2.6, 0.92, "#3a2a30"));
    add("club", Model::of(vec![Part::new(F::Rod, [0.0, 0.36, 0.0], [0.13, 0.80, 0.13], "#6a4a30").of("grain"), Part::new(F::Cone, [0.09, 0.60, 0.0], [0.05, 0.12, 0.05], "#c8ccd4").turned(0.0, 0.0, -90.0).both()]));
    add("hammer", Model::of(vec![Part::new(F::Rod, [0.0, 0.42, 0.0], [0.06, 1.0, 0.06], "#6a4a30").of("grain"), Part::new(F::Block, [0.0, 0.94, 0.0], [0.24, 0.24, 0.46], "#9aa4b4").of("panel"), Part::new(F::Block, [0.0, 0.94, 0.0], [0.26, 0.10, 0.30], "#ff9a3a").lit(1.2)]));
    let bow = || Model::of(vec![
        Part::new(F::Rod, [0.0, 0.22, -0.05], [0.04, 0.50, 0.04], "#8a5a34").of("grain").turned(-18.0, 0.0, 0.0), Part::new(F::Rod, [0.0, -0.22, -0.05], [0.04, 0.50, 0.04], "#8a5a34").of("grain").turned(18.0, 0.0, 0.0),
        Part::new(F::Rod, [0.0, 0.0, 0.03], [0.012, 0.90, 0.012], "#e8e4d8"),
    ]);
    add("bow", bow());
    add("great", blade("#8a7ac8", "sheet", 0.8, 1.5, "#ffc84a"));
    add("arrow", Model::of(vec![Part::new(F::Rod, [0.0, 0.0, 0.0], [0.035, 0.70, 0.035], "#c8a878").of("grain").turned(90.0, 0.0, 0.0), Part::new(F::Cone, [0.0, 0.0, -0.40], [0.07, 0.14, 0.07], "#fff4d8").lit(1.6).turned(-90.0, 0.0, 0.0), Part::new(F::Block, [0.0, 0.0, 0.30], [0.12, 0.01, 0.14], "#e85a4a")]));
    add("fire", Model::of(vec![Part::new(F::Ball, [0.0, 0.0, 0.0], [0.34, 0.34, 0.44], "#ffb04a").lit(6.0), Part::new(F::Cone, [0.0, 0.0, 0.34], [0.30, 0.50, 0.30], "#ff5a1a").lit(3.0).turned(90.0, 0.0, 0.0)]));
    add("frost", Model::of(vec![Part::new(F::Gem, [0.0, 0.0, 0.0], [0.22, 0.70, 0.22], "#bff0ff").lit(3.0).turned(90.0, 0.0, 0.0), Part::new(F::Gem, [0.12, 0.05, 0.14], [0.10, 0.34, 0.10], "#6ad8ff").lit(3.0).turned(80.0, 0.0, 20.0).both()]));
    add("soul", Model::of(vec![Part::new(F::Ball, [0.0, 0.0, 0.0], [0.36, 0.36, 0.36], "#c49aff").lit(4.0), Part::new(F::Cone, [0.0, 0.0, 0.34], [0.26, 0.50, 0.26], "#7a4aff").lit(2.4).turned(90.0, 0.0, 0.0)]));
    // A blade's trail: a piece of a ring, brightest at its end.
    add("swoosh", Model::of((0..9).map(|i| {
        let a = (i as f32 - 4.0) * 17.0_f32.to_radians();
        let k = 1.0 - (i as f32 - 4.0).abs() / 5.0;
        Part::new(F::Block, [a.sin() * 1.45, 0.0, -a.cos() * 1.45], [0.46, 0.015, 0.10 + 0.26 * k], "#fff0d0").lit(1.0 + 2.2 * k).turned(0.0, -a.to_degrees(), 0.0)
    }).collect()));
    add("mark", Model::of(vec![Part::new(F::Ring, [0.0, 0.03, 0.0], [2.0, 0.05, 2.0], "#c46aff").lit(3.0), Part::new(F::Rod, [0.0, 0.01, 0.0], [1.9, 0.015, 1.9], "#6a2ab0").lit(0.8)]));
    add("needle", Model::of(vec![Part::new(F::Cone, [0.0, 0.10, -1.15], [0.20, 0.38, 0.06], "#ffd070").lit(2.2).turned(-90.0, 0.0, 0.0)]));
    add("coin", Model::of(vec![Part::new(F::Rod, [0.0, 0.0, 0.0], [0.24, 0.05, 0.24], "#ffc531").lit(1.4).turned(90.0, 0.0, 0.0)]));
    let flask = |paint| Model::of(vec![Part::new(F::Ball, [0.0, 0.16, 0.0], [0.28, 0.28, 0.28], paint).lit(1.3), Part::new(F::Rod, [0.0, 0.34, 0.0], [0.09, 0.16, 0.09], "#d8e8f0"), Part::new(F::Rod, [0.0, 0.43, 0.0], [0.11, 0.06, 0.11], "#8a5a34").of("grain")]);
    add("flask", flask("#ff4a4a"));
}

fn places(p: &mut Project) {
    let mut add = |name: &str, m: Model| p.models.insert(name.into(), m);
    for (name, dark, bright, tall) in [("pine", "#1f4a36", "#356a44", 1.0), ("pine_old", "#1a3c34", "#2c5a48", 1.35)] {
        add(name, Model::of(vec![
            Part::new(F::Rod, [0.0, 0.9 * tall, 0.0], [0.42, 1.9 * tall, 0.42], "#5a4030").of("grain").taper(0.75),
            Part::new(F::Cone, [0.0, 2.3 * tall, 0.0], [3.0, 2.4 * tall, 3.0], dark).of("foliage"), Part::new(F::Cone, [0.08, 3.6 * tall, 0.0], [2.3, 2.1 * tall, 2.3], dark).of("foliage").turned(0.0, 40.0, 2.0), Part::new(F::Cone, [0.0, 4.8 * tall, 0.05], [1.5, 1.9 * tall, 1.5], bright).of("foliage").turned(0.0, 80.0, 0.0),
        ]));
    }
    add("oak", Model::of(vec![
        Part::new(F::Rod, [0.0, 1.1, 0.0], [0.62, 2.3, 0.62], "#6a4a34").of("grain").taper(0.65), Part::new(F::Rod, [0.5, 2.3, 0.0], [0.22, 1.2, 0.22], "#6a4a34").of("grain").turned(0.0, 0.0, -42.0),
        Part::new(F::Ball, [0.0, 3.4, 0.0], [3.0, 2.2, 2.9], "#4a7a34").of("foliage"), Part::new(F::Ball, [1.1, 2.9, 0.4], [1.9, 1.5, 1.8], "#5c8c3c").of("foliage"), Part::new(F::Ball, [-0.9, 3.9, -0.3], [1.9, 1.6, 1.9], "#6a9a40").of("foliage"),
    ]));
    add("rock", Model::of(vec![Part::new(F::Ball, [0.0, 0.25, 0.0], [1.5, 1.1, 1.2], "#7a7c84").of("stone").turned(0.0, 20.0, 9.0), Part::new(F::Ball, [0.6, 0.1, 0.3], [0.8, 0.6, 0.7], "#686a74").of("stone")]));
    add("cliff", Model::of(vec![Part::new(F::Tower, [0.0, 3.0, 0.0], [6.0, 9.0, 5.0], "#5c606c").of("stone").taper(0.45).turned(4.0, 12.0, 3.0), Part::new(F::Tower, [2.6, 1.6, 0.8], [4.0, 6.0, 4.0], "#545864").of("stone").taper(0.5).turned(-3.0, 40.0, -6.0)]));
    add("grass", Model::of((0..7).map(|i| {
        let a = i as f32 * 2.4;
        let far = 0.10 + 0.07 * i as f32;
        Part::new(F::Cone, [a.cos() * far, 0.17, a.sin() * far], [0.07, 0.42, 0.03], ["#5a8a3a", "#6a9a44", "#7aa84c"][i % 3]).turned(a.sin() * 18.0, i as f32 * 50.0, -a.cos() * 18.0)
    }).collect()));
    add("flowers", Model::of((0..6).map(|i| {
        let a = i as f32 * 1.9;
        Part::new(F::Ball, [a.cos() * 0.4, 0.24 + 0.03 * i as f32, a.sin() * 0.36], [0.11, 0.09, 0.11], ["#f0e080", "#e87a9a", "#c8a0ff"][i % 3]).lit(0.25)
    }).chain((0..6).map(|i| {
        let a = i as f32 * 1.9;
        Part::new(F::Rod, [a.cos() * 0.4, 0.12, a.sin() * 0.36], [0.02, 0.26, 0.02], "#4a7a34")
    })).collect()));
    // A house: stone below, plaster and beams, a steep roof. Its door looks at the viewer.
    for (name, roof, wall) in [("house_red", "#8a3c30", "#d8c8a8"), ("house_blue", "#3c5470", "#cfc4b0"), ("house_green", "#4a5c38", "#d8ccb4")] {
        let beam = |at, size| Part::new(F::Block, at, size, "#4a3224").of("grain");
        add(name, Model::of(vec![
            Part::new(F::Block, [0.0, 0.35, 0.0], [5.0, 0.7, 4.4], "#7a7a80").of("stone"), Part::new(F::Block, [0.0, 1.75, 0.0], [4.7, 2.2, 4.1], wall).of("plaster"),
            Part::new(F::Wedge, [0.0, 3.85, 1.22], [5.6, 2.1, 2.5], roof).of("tiles").turned(0.0, 0.0, 0.0), Part::new(F::Wedge, [0.0, 3.85, -1.22], [5.6, 2.1, 2.5], roof).of("tiles").turned(0.0, 180.0, 0.0),
            beam([2.36, 1.75, 2.06], [0.18, 2.2, 0.12]).both(), beam([0.0, 2.80, 2.07], [4.9, 0.16, 0.12]), beam([0.0, 0.76, 2.07], [4.9, 0.14, 0.12]), beam([0.78, 1.75, 2.07], [0.12, 2.0, 0.10]).both(),
            Part::new(F::Block, [0.0, 1.05, 2.06], [1.05, 2.0, 0.12], "#5a3a24").of("planks"), Part::new(F::Ball, [0.36, 1.05, 2.16], [0.09, 0.09, 0.09], "#d8a840").of("panel"),
            Part::new(F::Block, [1.55, 1.75, 2.07], [0.80, 0.80, 0.08], "#ffc070").lit(1.5).both(), beam([1.55, 1.75, 2.13], [0.06, 0.84, 0.05]).both(), beam([1.55, 1.75, 2.13], [0.84, 0.06, 0.05]).both(),
            Part::new(F::Block, [1.5, 5.0, -0.8], [0.7, 1.8, 0.7], "#7a6a64").of("brick"),
        ]));
    }
    add("forge", Model::of(vec![
        Part::new(F::Block, [0.0, 0.45, 0.0], [1.8, 0.9, 1.3], "#5a5458").of("stone"), Part::new(F::Block, [0.0, 0.93, 0.0], [1.3, 0.10, 0.8], "#ff7a2a").lit(4.0), Part::new(F::Tower, [0.0, 2.2, -0.35], [1.7, 1.9, 0.9], "#4a4448").of("brick").taper(0.45),
        Part::new(F::Block, [1.9, 0.30, 0.3], [0.5, 0.6, 0.5], "#6a4a30").of("grain"), Part::new(F::Block, [1.9, 0.72, 0.3], [0.34, 0.24, 0.80], "#3a3e48").of("panel"), Part::new(F::Cone, [1.9, 0.74, -0.22], [0.22, 0.34, 0.22], "#3a3e48").of("panel").turned(-90.0, 0.0, 0.0),
    ]));
    add("stall", Model::of(vec![
        Part::new(F::Block, [0.0, 0.5, 0.0], [2.8, 1.0, 0.9], "#7a5434").of("planks"), Part::new(F::Rod, [1.3, 1.3, 0.4], [0.10, 2.6, 0.10], "#5a3c28").of("grain").both(), Part::new(F::Rod, [1.3, 1.1, -0.9], [0.10, 2.2, 0.10], "#5a3c28").of("grain").both(),
        Part::new(F::Block, [0.0, 2.45, -0.25], [3.1, 0.08, 1.7], "#c8503c").of("fabric").turned(-14.0, 0.0, 0.0), Part::new(F::Block, [0.0, 2.50, -0.25], [1.0, 0.09, 1.72], "#e8dcc0").of("fabric").turned(-14.0, 0.0, 0.0),
        Part::new(F::Ball, [-0.9, 1.12, 0.0], [0.24, 0.24, 0.24], "#ff4a4a").lit(1.2), Part::new(F::Ball, [-0.5, 1.12, 0.1], [0.24, 0.24, 0.24], "#4a7aff").lit(1.2), Part::new(F::Ball, [-0.1, 1.12, 0.0], [0.24, 0.24, 0.24], "#5ae07a").lit(1.2), Part::new(F::Block, [0.7, 1.12, 0.0], [0.6, 0.24, 0.5], "#b8884c").of("fabric"),
    ]));
    add("well", Model::of(vec![
        Part::new(F::Rod, [0.0, 0.45, 0.0], [2.0, 0.9, 2.0], "#7a7c84").of("stone"), Part::new(F::Rod, [0.0, 0.91, 0.0], [1.5, 0.02, 1.5], "#0c2030").of("enamel"),
        Part::new(F::Rod, [0.95, 1.5, 0.0], [0.13, 2.4, 0.13], "#5a3c28").of("grain").both(), Part::new(F::Rod, [0.0, 2.2, 0.0], [0.11, 1.9, 0.11], "#5a3c28").of("grain").turned(0.0, 0.0, 90.0),
        Part::new(F::Wedge, [0.0, 2.95, 0.5], [2.5, 0.7, 1.0], "#8a3c30").of("tiles"), Part::new(F::Wedge, [0.0, 2.95, -0.5], [2.5, 0.7, 1.0], "#8a3c30").of("tiles").turned(0.0, 180.0, 0.0), Part::new(F::Rod, [0.0, 1.6, 0.0], [0.34, 0.34, 0.34], "#6a4a30").of("planks"),
    ]));
    add("post", Model::of(vec![Part::new(F::Rod, [0.0, 1.5, 0.0], [0.16, 3.0, 0.16], "#3c3a44").of("panel"), Part::new(F::Block, [0.35, 2.95, 0.0], [0.8, 0.09, 0.09], "#3c3a44").of("panel"), Part::new(F::Rod, [0.68, 2.40, 0.0], [0.38, 0.05, 0.38], "#3c3a44").of("panel"), Part::new(F::Cone, [0.68, 2.86, 0.0], [0.44, 0.20, 0.44], "#3c3a44").of("panel")]));
    add("flame", Model::of(vec![Part::new(F::Rod, [0.0, 0.0, 0.0], [0.26, 0.36, 0.26], "#ffc880")]));
    add("fence", Model::of(vec![Part::new(F::Rod, [0.9, 0.5, 0.0], [0.13, 1.1, 0.13], "#6a4c34").of("grain").both(), Part::new(F::Block, [0.0, 0.78, 0.0], [2.0, 0.12, 0.06], "#7a5a3c").of("planks").turned(0.0, 0.0, 2.0), Part::new(F::Block, [0.0, 0.42, 0.0], [2.0, 0.12, 0.06], "#7a5a3c").of("planks").turned(0.0, 0.0, -2.0)]));
    add("stakes", Model::of((0..5).map(|i| Part::new(F::Cone, [i as f32 * 0.5 - 1.0, 1.15 + 0.1 * (i % 2) as f32, 0.0], [0.42, 2.9, 0.42], "#5c4430").of("grain").turned(6.0, i as f32 * 30.0, (i % 3) as f32 * 2.0 - 2.0)).collect()));
    add("tent", Model::of(vec![Part::new(F::Wedge, [0.0, 1.05, 0.75], [3.0, 2.1, 1.5], "#8a7454").of("fabric"), Part::new(F::Wedge, [0.0, 1.05, -0.75], [3.0, 2.1, 1.5], "#7c6848").of("fabric").turned(0.0, 180.0, 0.0), Part::new(F::Rod, [0.0, 2.1, 0.0], [0.09, 3.5, 0.09], "#5a3c28").of("grain").turned(0.0, 0.0, 90.0)]));
    add("logs", Model::of(vec![Part::new(F::Rod, [0.0, 0.14, 0.0], [0.20, 1.1, 0.20], "#4a3424").of("grain").turned(90.0, 30.0, 0.0), Part::new(F::Rod, [0.0, 0.18, 0.0], [0.20, 1.1, 0.20], "#5a4030").of("grain").turned(90.0, -40.0, 0.0), Part::new(F::Ball, [0.0, 0.16, 0.0], [0.7, 0.24, 0.7], "#ff6a1a").lit(3.0), Part::new(F::Ring, [0.0, 0.08, 0.0], [1.6, 0.24, 1.6], "#5c5e68").of("stone")]));
    add("grave", Model::of(vec![Part::new(F::Block, [0.0, 0.5, 0.0], [0.7, 1.1, 0.18], "#6c707c").of("stone").turned(4.0, 0.0, 5.0), Part::new(F::Rod, [0.0, 1.02, 0.0], [0.7, 0.18, 0.7], "#6c707c").of("stone").turned(94.0, 0.0, 5.0)]));
    add("arch", Model::of(vec![
        Part::new(F::Block, [2.1, 2.0, 0.0], [1.3, 4.2, 1.6], "#565a68").of("stone").both(), Part::new(F::Block, [0.0, 4.4, 0.0], [6.2, 1.0, 1.9], "#5e6272").of("stone"), Part::new(F::Wedge, [0.0, 5.2, 0.0], [3.4, 0.8, 1.6], "#565a68").of("stone"),
        Part::new(F::Block, [0.0, 1.9, 0.5], [3.0, 3.9, 0.10], "#0a0614"), Part::new(F::Gem, [0.0, 4.4, 1.0], [0.34, 0.56, 0.34], "#b06aff").lit(3.6), Part::new(F::Rod, [2.1, 2.6, 0.95], [0.18, 0.18, 0.4], "#3a3a44").of("panel").both(),
    ]));
    add("altar", Model::of(vec![
        Part::new(F::Rod, [0.0, 0.2, 0.0], [1.9, 0.4, 1.9], "#7a7c88").of("stone"), Part::new(F::Tower, [0.0, 0.7, 0.0], [0.7, 0.8, 0.7], "#6a6c78").of("stone").taper(0.7), Part::new(F::Rod, [0.0, 1.16, 0.0], [0.9, 0.18, 0.9], "#8a7a50").of("panel").taper(1.3), Part::new(F::Ball, [0.0, 1.26, 0.0], [0.6, 0.24, 0.6], "#ffb050").lit(4.0),
    ]));
    add("sign", Model::of(vec![Part::new(F::Rod, [0.0, 0.7, 0.0], [0.12, 1.5, 0.12], "#5a3c28").of("grain"), Part::new(F::Block, [0.0, 1.25, -0.08], [1.2, 0.6, 0.08], "#8a6440").of("planks"), Part::new(F::Block, [0.0, 1.33, -0.13], [0.9, 0.06, 0.02], "#2a1c14"), Part::new(F::Block, [-0.1, 1.18, -0.13], [0.7, 0.06, 0.02], "#2a1c14")]));
    add("stone", Model::of(vec![Part::new(F::Tower, [0.0, 1.1, 0.0], [0.9, 2.4, 0.5], "#5a6070").of("stone").taper(0.7).turned(3.0, 0.0, -4.0), Part::new(F::Ring, [0.0, 1.4, -0.24], [0.5, 0.08, 0.5], "#6ad8ff").lit(2.0).turned(86.0, 0.0, 0.0)]));
    add("glowcap", Model::of(vec![
        Part::new(F::Rod, [0.0, 0.22, 0.0], [0.11, 0.46, 0.11], "#d8e8e0"), Part::new(F::Ball, [0.0, 0.48, 0.0], [0.52, 0.30, 0.52], "#4ac8ff").lit(2.6), Part::new(F::Rod, [0.26, 0.13, 0.12], [0.07, 0.28, 0.07], "#d8e8e0"), Part::new(F::Ball, [0.26, 0.29, 0.12], [0.28, 0.17, 0.28], "#6ae0ff").lit(2.6),
    ]));
    add("chest", Model::of(vec![
        Part::new(F::Block, [0.0, 0.28, 0.0], [1.0, 0.54, 0.64], "#7a4c2c").of("planks"), Part::new(F::Block, [0.40, 0.28, 0.0], [0.10, 0.57, 0.67], "#c89a40").of("panel").both(), Part::new(F::Block, [0.0, 0.54, 0.0], [0.86, 0.04, 0.50], "#ffd060").lit(2.4),
        Part::new(F::Rod, [0.0, 0.58, 0.0], [0.64, 1.0, 0.56], "#8a5834").of("planks").turned(0.0, 0.0, 90.0).on("lid"), Part::new(F::Rod, [0.40, 0.58, 0.0], [0.67, 0.10, 0.59], "#c89a40").of("panel").turned(0.0, 0.0, 90.0).both().on("lid"), Part::new(F::Block, [0.0, 0.54, -0.34], [0.18, 0.22, 0.06], "#c89a40").of("panel").on("lid"),
    ]).limb("lid", "", [0.0, 0.55, 0.32]).clip("opened", 0.6, false, &[(0.0, "lid", [0.0, 0.0, 0.0]), (0.4, "lid", [-112.0, 0.0, 0.0]), (0.6, "lid", [-104.0, 0.0, 0.0])]));
    add("bowl", Model::of(vec![Part::new(F::Tower, [0.0, 0.4, 0.0], [0.6, 0.8, 0.6], "#5a5a6a").of("stone").taper(0.6), Part::new(F::Rod, [0.0, 0.9, 0.0], [0.8, 0.24, 0.8], "#8a7a50").of("panel").taper(1.3)]));
    add("jar", Model::of(vec![Part::new(F::Ball, [0.0, 0.32, 0.0], [0.56, 0.62, 0.56], "#b87048").of("grain"), Part::new(F::Rod, [0.0, 0.62, 0.0], [0.28, 0.14, 0.28], "#a86038").of("grain"), Part::new(F::Ring, [0.0, 0.40, 0.0], [0.59, 0.06, 0.59], "#e8c890")]));
    add("torch", Model::of(vec![Part::new(F::Rod, [0.0, 0.0, 0.12], [0.09, 0.6, 0.09], "#5a3c28").of("grain").turned(-24.0, 0.0, 0.0), Part::new(F::Ball, [0.0, 0.36, 0.26], [0.17, 0.26, 0.17], "#ffa03a").lit(5.0)]));
    add("column", Model::of(vec![Part::new(F::Rod, [0.0, 2.0, 0.0], [0.8, 4.0, 0.8], "#6a6880").of("stone"), Part::new(F::Block, [0.0, 0.2, 0.0], [1.2, 0.4, 1.2], "#5c5a70").of("stone"), Part::new(F::Block, [0.0, 3.85, 0.0], [1.2, 0.4, 1.2], "#5c5a70").of("stone")]));
}

// ---- Sound -----------------------------------------------------------------------------------

fn sounds(p: &mut Project) {
    let mut add = |name: &str, s: Sound| p.sounds.insert(name.into(), s);
    add("swing", Sound::of(&[("noise", 1500.0, &[("slide", -70.0), ("rise", 0.03), ("hold", 0.01), ("fade", 0.13), ("volume", 0.6)])]));
    add("hit", Sound::preset("hit", 4));
    add("crit", Sound::of(&[("noise", 1800.0, &[("slide", -60.0), ("hold", 0.02), ("fade", 0.2), ("volume", 1.0)]), ("bell", 620.0, &[("fade", 0.3), ("volume", 0.35)]), ("sine", 110.0, &[("slide", -40.0), ("fade", 0.2), ("volume", 1.0)])]));
    add("hurt", Sound::preset("hurt", 3));
    add("die", Sound::of(&[("saw", 220.0, &[("slide", -50.0), ("hold", 0.05), ("fade", 0.4), ("grit", 0.4), ("wobble", 1.5), ("volume", 0.5)]), ("noise", 700.0, &[("after", 0.1), ("slide", -30.0), ("fade", 0.35), ("volume", 0.6)])]));
    add("bow", Sound::of(&[("triangle", 190.0, &[("slide", -60.0), ("hold", 0.0), ("fade", 0.14), ("wobble", 1.5), ("wobble_rate", 30.0), ("volume", 0.9)]), ("noise", 2600.0, &[("slide", -40.0), ("rise", 0.01), ("hold", 0.0), ("fade", 0.12), ("volume", 0.35)])]));
    add("fire", Sound::of(&[("noise", 500.0, &[("slide", 30.0), ("rise", 0.05), ("hold", 0.08), ("fade", 0.4), ("volume", 0.9), ("grit", 0.2)]), ("saw", 130.0, &[("slide", 40.0), ("fade", 0.3), ("volume", 0.3)])]));
    add("frost", Sound::of(&[("bell", 1400.0, &[("fade", 0.5), ("volume", 0.35)]), ("bell", 1870.0, &[("after", 0.06), ("fade", 0.5), ("volume", 0.3)]), ("noise", 4200.0, &[("slide", -30.0), ("rise", 0.04), ("fade", 0.35), ("volume", 0.3)])]));
    add("storm", Sound::of(&[("noise", 3000.0, &[("slide", -90.0), ("hold", 0.05), ("fade", 0.5), ("grit", 0.5), ("volume", 1.0)]), ("saw", 90.0, &[("wobble", 5.0), ("wobble_rate", 34.0), ("hold", 0.1), ("fade", 0.4), ("grit", 0.5), ("volume", 0.6)])]).echo(0.35));
    add("boom", Sound::preset("boom", 2));
    add("coin", Sound::preset("coin", 3));
    add("pick", Sound::preset("coin", 7));
    add("chest", Sound::of(&[("noise", 300.0, &[("hold", 0.05), ("fade", 0.2), ("grit", 0.3), ("volume", 0.6)]), ("bell", 660.0, &[("after", 0.18), ("fade", 0.4), ("volume", 0.4)]), ("bell", 990.0, &[("after", 0.30), ("fade", 0.7), ("volume", 0.4)])]));
    add("door", Sound::of(&[("noise", 160.0, &[("rise", 0.1), ("hold", 0.7), ("fade", 0.5), ("grit", 0.4), ("volume", 1.0)]), ("sine", 52.0, &[("hold", 0.8), ("fade", 0.4), ("wobble", 1.0), ("wobble_rate", 11.0), ("volume", 0.9)])]).echo(0.4));
    add("level", Sound::preset("win", 0));
    add("quest", Sound::of(&[("bell", 587.0, &[("fade", 0.4), ("volume", 0.4)]), ("bell", 880.0, &[("after", 0.12), ("fade", 0.8), ("volume", 0.4)])]).echo(0.3));
    add("talk", Sound::of(&[("triangle", 240.0, &[("slide", 20.0), ("hold", 0.04), ("fade", 0.06), ("volume", 0.6)]), ("triangle", 300.0, &[("after", 0.10), ("slide", -20.0), ("hold", 0.04), ("fade", 0.08), ("volume", 0.6)])]));
    add("roar", Sound::of(&[("saw", 74.0, &[("rise", 0.1), ("hold", 0.4), ("fade", 0.9), ("slide", -8.0), ("grit", 0.8), ("wobble", 2.0), ("wobble_rate", 17.0), ("volume", 0.9)]), ("noise", 340.0, &[("rise", 0.1), ("hold", 0.4), ("fade", 0.8), ("grit", 0.4), ("volume", 0.7)])]).echo(0.5));
    add("roll", Sound::of(&[("noise", 420.0, &[("rise", 0.06), ("hold", 0.1), ("fade", 0.2), ("volume", 0.7)])]));
    add("drink", Sound::of(&[("sine", 420.0, &[("slide", 50.0), ("fade", 0.09), ("volume", 0.7)]), ("sine", 520.0, &[("after", 0.12), ("slide", 50.0), ("fade", 0.09), ("volume", 0.7)]), ("bell", 1050.0, &[("after", 0.26), ("fade", 0.5), ("volume", 0.3)])]));
    add("no", Sound::of(&[("square", 170.0, &[("hold", 0.06), ("fade", 0.06), ("volume", 0.35)]), ("square", 130.0, &[("after", 0.10), ("hold", 0.08), ("fade", 0.08), ("volume", 0.35)])]));
    add("break", Sound::of(&[("noise", 2400.0, &[("fade", 0.12), ("grit", 0.3), ("volume", 0.8)]), ("bell", 900.0, &[("after", 0.03), ("fade", 0.1), ("volume", 0.3)]), ("bell", 1300.0, &[("after", 0.07), ("fade", 0.1), ("volume", 0.3)])]));
    add("click", Sound::preset("click", 1));
    add("jump", Sound::preset("jump", 2));
    add("land", Sound::preset("land", 1));
    add("step", Sound::preset("step", 2));
    add("win", Sound::preset("win", 0));
    add("lose", Sound::preset("lose", 0));
    add("bell", Sound::of(&[("bell", 523.0, &[("fade", 1.6), ("volume", 0.4)]), ("bell", 784.0, &[("fade", 1.0), ("volume", 0.2)])]).echo(0.4));
    add("crackle", Sound::of(&[("noise", 900.0, &[("hold", 1.4), ("fade", 0.6), ("rise", 0.5), ("grit", 0.6), ("volume", 0.25)]), ("noise", 3000.0, &[("after", 0.5), ("fade", 0.03), ("volume", 0.4)]), ("noise", 2500.0, &[("after", 1.1), ("fade", 0.03), ("volume", 0.4)])]));
    add("wind", Sound::of(&[("noise", 260.0, &[("rise", 1.8), ("hold", 1.2), ("fade", 3.0), ("wobble", 4.0), ("wobble_rate", 0.3), ("volume", 0.35)])]));
    add("drip", Sound::of(&[("sine", 1300.0, &[("slide", 60.0), ("fade", 0.05), ("volume", 0.5)])]).echo(0.7));

    let mut song = |name: &str, s: Song| p.songs.insert(name.into(), s);
    song("vale", Song { arp: [0, 2, 4, 5, 4, 2, 3, 2], arp_voice: "pluck".into(), pad: "warm".into(), grit: 0.15, ..Song::new(92.0, 50, "dorian", [1, 1, 4, 4, 7, 7, 1, 5], ["1-3-5---", "a---5-3-", "4-6-b---", "a---6-4-", "7-d-c---", "b---7-5-", "1-3-5-a-", "5-------"], "flute", "soft") });
    song("crypt", Song { arp: [0, 1, 2, 1, 0, 3, 2, 1], arp_voice: "bell".into(), pad: "choir".into(), grit: 0.3, ..Song::new(76.0, 45, "phrygian", [1, 1, 2, 2, 1, 1, 7, 1], ["1-------", "..2-1---", "2---5---", "4-2-----", "1---3---", "5---4-3-", "2-------", "1-------"], "string", "half") });
    song("king", Song { arp: [0, 2, 1, 2, 0, 3, 2, 3], arp_voice: "string".into(), pad: "organ".into(), grit: 0.7, pump: true, ..Song::new(148.0, 45, "harmonic", [1, 1, 6, 6, 4, 4, 5, 5], ["1-1-5-3-", "a-7-5---", "6-5-6-a-", "c---a---", "4-4-a-6-", "b-a-6---", "5-7-b-7-", "d---b---"], "brass", "drums") });
}

// ---- What lives ------------------------------------------------------------------------------

/// Turned so that a blade that points up points ahead out of a hand that hangs down.
fn held(model: &str, name: &str) -> Node {
    n(K::Model, name).with("model", model).with("limb", "arm_right").put(0.30, 0.74, -0.02).turned(-112.0, 0.0, 0.0)
}

fn hero(p: &mut Project) {
    p.scenes.insert("hero".into(), scene(n(K::Walker, "Hero").runs("hero").of("players").with("speed", 6.2).with("jump", 1.5).with("tall", 1.7), |s| {
        let look = s.add(TOP, n(K::Model, "Look").with("model", "hero"));
        s.add(look, held("sword_rusty", "Sword"));
        s.add(look, n(K::Model, "Bow").with("model", "bow").with("limb", "torso").put(0.0, 1.10, 0.27).turned(0.0, 90.0, 38.0));
        s.add(TOP, n(K::Camera, "Camera").with("view", "behind").with("far", 6.6).with("lift", 1.75));
        s.add(TOP, n(K::Lamp, "Belt light").put(0.0, 1.5, -0.6).with("color", "#ffc890").with("power", 60.0).with("reach", 9.0).with("flicker", 0.15));
        s.add(TOP, n(K::Model, "Needle").with("model", "needle").with("shadow", false).put(0.0, 0.05, 0.0));
        let bar = |name: &str, shows: &str, y: f32, wide: f32, high: f32, color: &str| n(K::Bar, name).with("shows", shows).with("anchor", "top left").with("offset", [30.0, y, 0.0]).with("measure", [wide, high, 0.0]).with("color", color);
        let word = |name: &str, text: &str, at: &str, x: f32, y: f32, tall: f32, color: &str| n(K::Label, name).with("text", text).with("anchor", at).with("offset", [x, y, 0.0]).with("tall", tall).with("color", color);
        s.add(TOP, n(K::Panel, "Plate").with("anchor", "top left").with("offset", [16.0, 14.0, 0.0]).with("measure", [318.0, 132.0, 0.0]).with("color", "#0a0c14").with("cover", 0.62).with("round", 12.0));
        s.add(TOP, word("Level", "LEVEL {level}", "top left", 30.0, 32.0, 18.0, "gold").with("loud", true));
        s.add(TOP, word("Gold", "{gold} GOLD", "top left", 190.0, 32.0, 17.0, "#ffd76a"));
        s.add(TOP, bar("Health", "health_share", 50.0, 288.0, 18.0, "#e8443c"));
        s.add(TOP, bar("Mana", "mana_share", 74.0, 288.0, 11.0, "#4a7aff"));
        s.add(TOP, bar("Xp", "xp_share", 91.0, 288.0, 5.0, "#b8a0ff"));
        s.add(TOP, word("Potions", "[drink] {red} RED  {blue} BLUE", "top left", 30.0, 116.0, 14.0, "#ffb0a0"));
        s.add(TOP, word("Spell", "[cast] {spell_name}", "top left", 216.0, 116.0, 14.0, "#ff8a2a"));
        s.add(TOP, word("Quest", "{quest_line}", "top right", -26.0, 32.0, 17.0, "#ffe9a8"));
        s.add(TOP, word("Where", "{where_line}", "top right", -26.0, 78.0, 15.0, "#ffd070"));
        s.add(TOP, word("Hint", "{hint}", "bottom", 0.0, -96.0, 22.0, "white").with("loud", true));
    }));
}

/// Somebody to fight, with the numbers of `foe.luau`.
struct Foe {
    id: &'static str,
    model: &'static str,
    title: &'static str,
    kind: &'static str,
    way: &'static str,
    health: f32,
    hits: f32,
    speed: f32,
    sees: f32,
    reach: f32,
    rest: f32,
    xp: f32,
    gold: f32,
    ink: &'static str,
    holds: &'static str,
    missile: &'static str,
    size: f32,
}

fn living(p: &mut Project) {
    const PLAIN: Foe = Foe { id: "", model: "", title: "", kind: "", way: "fight", health: 30.0, hits: 6.0, speed: 3.2, sees: 11.0, reach: 1.7, rest: 0.9, xp: 12.0, gold: 4.0, ink: "white", holds: "", missile: "arrow", size: 1.0 };
    let all = [
        Foe { id: "mudling", model: "mudling", title: "MUDLING", kind: "mudling", way: "leap", health: 26.0, hits: 8.0, ink: "#8a6a40", sees: 10.0, ..PLAIN },
        Foe { id: "hound", model: "hound", title: "THORNHOUND", kind: "hound", way: "leap", health: 44.0, hits: 12.0, speed: 5.4, sees: 14.0, reach: 2.6, rest: 1.1, xp: 20.0, gold: 5.0, ink: "#7ab04a", ..PLAIN },
        Foe { id: "wisp", model: "wisp", title: "WISP", kind: "wisp", way: "shoot", health: 34.0, hits: 12.0, speed: 3.8, sees: 15.0, rest: 1.3, xp: 24.0, gold: 6.0, ink: "#9ae8ff", missile: "soul", ..PLAIN },
        Foe { id: "raider", model: "raider", title: "RAIDER", kind: "raider", health: 58.0, hits: 14.0, speed: 4.2, sees: 13.0, xp: 26.0, gold: 10.0, ink: "#d84a3a", holds: "club", ..PLAIN },
        Foe { id: "raider_archer", model: "raider_archer", title: "RAIDER ARCHER", kind: "raider", way: "shoot", health: 40.0, hits: 11.0, speed: 3.8, sees: 18.0, rest: 1.4, xp: 26.0, gold: 10.0, ink: "#d84a3a", ..PLAIN },
        Foe { id: "chief", model: "chief", title: "THE RAIDER CHIEF", kind: "chief", health: 240.0, hits: 24.0, speed: 4.4, sees: 15.0, reach: 2.4, rest: 0.8, xp: 90.0, gold: 60.0, ink: "#d84a3a", holds: "hammer", size: 1.35, ..PLAIN },
        Foe { id: "bones", model: "bones", title: "BONES", kind: "bones", health: 66.0, hits: 17.0, speed: 3.6, sees: 13.0, xp: 28.0, gold: 8.0, ink: "#e8e0c8", holds: "sword_rusty", ..PLAIN },
        Foe { id: "bones_archer", model: "bones", title: "BONE ARCHER", kind: "bones", way: "shoot", health: 48.0, hits: 14.0, speed: 3.2, sees: 16.0, rest: 1.5, xp: 30.0, gold: 8.0, ink: "#e8e0c8", ..PLAIN },
    ];
    for f in all {
        let top = n(K::Walker, f.title).runs("foe").of("foes").with("moves", "script").with("speed", f.speed).with("tall", if f.model == "hound" || f.model == "mudling" { 1.0 } else { 1.6 * f.size }).with("wide", 0.4 * f.size).with("jump", 1.0)
            .var("title", f.title).var("breed", f.kind).var("health", f.health).var("hits", f.hits).var("way", f.way).var("sees", f.sees).var("reach", f.reach).var("rest", f.rest).var("xp", f.xp).var("gold", f.gold).var("ink", f.ink).var("missile", f.missile);
        p.scenes.insert(f.id.into(), scene(top, |s| {
            let look = s.add(TOP, n(K::Model, "Look").with("model", f.model).sized(f.size, f.size, f.size));
            if !f.holds.is_empty() {
                s.add(look, held(f.holds, "Weapon"));
            } else if f.way == "shoot" && f.id != "wisp" {
                s.add(look, n(K::Model, "Weapon").with("model", "bow").with("limb", "arm_right").put(0.30, 0.74, -0.05).turned(-90.0, 0.0, 0.0));
            }
            if f.id == "wisp" {
                s.add(TOP, n(K::Lamp, "Glow").put(0.0, 1.0, 0.0).with("color", "#7ac8ff").with("power", 90.0).with("reach", 7.0));
            }
            let high = if f.model == "hound" || f.model == "mudling" { 1.45 } else { 2.15 * f.size };
            s.add(TOP, n(K::Words, "Life").put(0.0, high, 0.0).with("text", "{life}").with("tall", 0.20).with("color", "#ff6a5a").with("facing", "camera"));
        }));
    }
    p.scenes.insert("king".into(), scene(n(K::Walker, "Hollow King").runs("king").of("foes").with("moves", "script").with("speed", 3.4).with("tall", 3.0).with("wide", 0.8).with("air", 0.0).with("weight", 1.0), |s| {
        let look = s.add(TOP, n(K::Model, "Look").with("model", "king").sized(1.9, 1.9, 1.9));
        s.add(look, held("great", "Weapon"));
        s.add(TOP, n(K::Lamp, "Heart").put(0.0, 2.2, -0.9).with("color", "#ffa050").with("power", 260.0).with("reach", 12.0).with("flicker", 0.3));
        s.add(TOP, n(K::Sparks, "Souls").put(0.0, 1.0, 0.0).with("look", "magic").with("color", "#b06aff").with("rate", 26.0).with("spread", 1.0));
    }));
    for (id, title, who, lines, trade, needs, holds) in [
        ("marn", "OLD MARN", "marn", "WHEN I WAS YOUNG WE HAD NO LANTERNS EITHER. WE HAD MORE FOXES.|REST AT THE FLAME WHEN YOU ARE HURT. IT COSTS NOTHING.", "none", "", ""),
        ("isa", "ISA THE HEALER", "isa", "ROLL WHEN THEY RAISE THEIR ARMS. NOT BEFORE.|FIRE HITS ALL AROUND. FROST BUYS YOU TIME.", "none", "", ""),
        ("bron", "BRON THE SMITH", "bron", "NO HAMMER, NO STEEL.|I CAN HEAR THE RAIDERS LAUGH FROM HERE.", "steel", "hammer", "hammer"),
        ("wick", "WICK", "wick", "", "potions", "", ""),
    ] {
        p.scenes.insert(id.into(), scene(n(K::Walker, title).runs("npc").with("moves", "script").with("push", 0.0).var("who", who).var("title", title).var("lines", lines).var("trade", trade).var("needs", needs), |s| {
            let look = s.add(TOP, n(K::Model, "Look").with("model", id));
            let _ = (look, holds);
            s.add(TOP, n(K::Words, "Mark").put(0.0, 2.25, 0.0).with("text", "{mark}").with("tall", 0.62).with("color", "gold").with("glow", 2.6).with("facing", "camera"));
        }));
    }
}

fn things(p: &mut Project) {
    for (id, model, kind, ink, wide, lamp) in [("arrow", "arrow", "arrow", "#ffe0a0", 0.35, 0.0), ("fire", "fire", "fire", "#ff8a2a", 0.7, 260.0), ("frost", "frost", "frost", "#9ae8ff", 0.7, 180.0), ("soul", "soul", "arrow", "#c49aff", 0.6, 120.0)] {
        p.scenes.insert(id.into(), scene(n(K::Zone, "Shot").runs("shot").with("shape", "ball").with("size", [wide, wide, wide]).with("walls", true).var("magic", kind).var("ink", ink), |s| {
            s.add(TOP, n(K::Model, "Look").with("model", model).with("shadow", false));
            if lamp > 0.0 {
                s.add(TOP, n(K::Lamp, "Glow").with("color", ink).with("power", lamp).with("reach", 9.0));
                s.add(TOP, n(K::Sparks, "Trail").with("look", if kind == "fire" { "fire" } else { "magic" }).with("color", ink).with("rate", 50.0));
            }
        }));
    }
    p.scenes.insert("swoosh".into(), scene(n(K::Group, "Swoosh").runs("swoosh").sized(0.9, 1.0, 0.9), |s| { s.add(TOP, n(K::Model, "Look").with("model", "swoosh").with("shadow", false)); }));
    p.scenes.insert("mark".into(), scene(n(K::Group, "Mark").runs("mark"), |s| { s.add(TOP, n(K::Model, "Look").with("model", "mark").with("shadow", false)); }));
    for (id, model, what) in [("gold", "coin", "gold"), ("potion", "flask", "red")] {
        p.scenes.insert(id.into(), scene(n(K::Body, "Loot").runs("loot").with("shape", "ball").with("size", [0.26, 0.26, 0.26]).with("mass", 0.3).with("bounce", 0.4).with("model", model).var("what", what), |_| {}));
    }
    p.scenes.insert("jar".into(), scene(n(K::Body, "Jar").runs("jar").with("shape", "can").with("size", [0.56, 0.7, 0.56]).with("mass", 12.0).with("model", "jar"), |_| {}));
    let thing = |what: &str, model: &str| n(K::Solid, "Thing").runs("thing").with("size", [0.9, 1.0, 0.7]).with("model", model).var("what", what);
    p.scenes.insert("glowcap".into(), scene(n(K::Group, "Glowcap").runs("thing").var("what", "glowcap"), |s| {
        s.add(TOP, n(K::Model, "Look").with("model", "glowcap"));
        s.add(TOP, n(K::Lamp, "Glow").put(0.0, 0.9, 0.0).with("color", "#4ac8ff").with("power", 90.0).with("reach", 7.0));
        s.add(TOP, n(K::Sparks, "Spores").put(0.0, 0.5, 0.0).with("look", "magic").with("color", "#6ad8ff").with("rate", 6.0).with("spread", 0.6));
    }));
    p.scenes.insert("chest".into(), scene(n(K::Solid, "Chest").runs("thing").with("size", [1.0, 1.3, 0.7]).var("what", "chest").with("model", "blank"), |s| { s.add(TOP, n(K::Model, "Look").with("model", "chest")); }));
    p.models.insert("blank".into(), Model::of(vec![]));
    p.scenes.insert("sign".into(), scene(thing("sign", "sign"), |_| {}));
    p.scenes.insert("first_stone".into(), scene(thing("stone", "stone"), |_| {}));
    p.scenes.insert("altar".into(), scene(n(K::Solid, "Flame").runs("thing").of("flames").with("shape", "can").with("size", [1.6, 1.0, 1.6]).with("model", "altar").var("what", "flame"), |s| {
        s.add(TOP, n(K::Sparks, "Fire").put(0.0, 1.35, 0.0).with("look", "fire").with("rate", 30.0).with("spread", 0.3));
        s.add(TOP, n(K::Lamp, "Glow").put(0.0, 2.1, 0.0).with("color", "#ffb060").with("power", 460.0).with("reach", 16.0).with("flicker", 0.3));
        s.add(TOP, n(K::Sound, "Crackle").put(0.0, 1.0, 0.0).with("sound", "crackle").with("again", 2.0).with("volume", 0.5));
    }));
    p.scenes.insert("lantern".into(), scene(n(K::Solid, "Lantern").of("lanterns").with("shape", "can").with("size", [0.3, 3.0, 0.3]).with("model", "post"), |s| {
        s.add(TOP, n(K::Model, "Flame").with("model", "flame").put(0.68, 2.6, 0.0).with("color", "#ffd8a0"));
        s.add(TOP, n(K::Lamp, "Light").put(0.68, 2.5, 0.0).with("color", "#ffbe70").with("power", 0.0).with("reach", 15.0).with("flicker", 0.1));
    }));
    p.scenes.insert("bowl".into(), scene(n(K::Solid, "Bowl").runs("bowl").with("shape", "can").with("size", [0.7, 1.0, 0.7]).with("model", "bowl"), |s| {
        s.add(TOP, n(K::Sparks, "Fire").put(0.0, 1.1, 0.0).with("look", "fire").with("rate", 40.0).with("spread", 0.3).with("on", false));
        s.add(TOP, n(K::Lamp, "Glow").put(0.0, 1.9, 0.0).with("color", "#ff9a40").with("power", 0.0).with("reach", 13.0).with("flicker", 0.35));
    }));
    p.scenes.insert("camp".into(), scene(n(K::Group, "Camp").runs("camp"), |_| {}));
    p.scenes.insert("torch".into(), scene(n(K::Group, "Torch"), |s| {
        s.add(TOP, n(K::Model, "Look").with("model", "torch").with("shadow", false));
        s.add(TOP, n(K::Sparks, "Fire").put(0.0, 0.42, 0.28).with("look", "fire").with("rate", 16.0).with("scale", 0.6).with("spread", 0.1));
        s.add(TOP, n(K::Lamp, "Glow").put(0.0, 0.7, 0.7).with("color", "#ff9a48").with("power", 620.0).with("reach", 16.0).with("flicker", 0.4));
    }));
    p.scenes.insert("flame_free".into(), scene(n(K::Group, "Flame"), |s| {
        s.add(TOP, n(K::Model, "Look").with("model", "fire").turned(90.0, 0.0, 0.0).sized(1.4, 1.4, 1.4));
        s.add(TOP, n(K::Sparks, "Fire").with("look", "fire").with("rate", 60.0));
        s.add(TOP, n(K::Lamp, "Glow").with("color", "#ffb060").with("power", 900.0).with("reach", 24.0));
    }));
}

// ---- The land --------------------------------------------------------------------------------

const VILLAGE: Vec3 = Vec3::ZERO;
const FIELD: Vec3 = Vec3::new(4.0, 0.0, 52.0);
const CAMP: Vec3 = Vec3::new(78.0, 2.0, 6.0);
const SHORE: Vec3 = Vec3::new(-66.0, 0.0, 10.0);
const WOOD: Vec3 = Vec3::new(-14.0, 1.0, -48.0);
const GATE: Vec3 = Vec3::new(24.0, 3.0, -92.0);

/// Numbers that look like chance and are the same every time.
struct Dice(u32);
impl Dice {
    fn roll(&mut self, from: f32, to: f32) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        from + (to - from) * ((self.0 >> 8) as f32 / (1u32 << 24) as f32)
    }
}

fn vale() -> Scene {
    let ground = n(K::Land, "Land").with("wide", 250.0).with("high", 13.0).with("apart", 46.0).with("seed", 12.0).with("flat", 20.0).with("water", -2.4).with("low", "#6c9c48").with("top", "#98a062").with("road_wide", 3.6).with("road_color", "#c4a474")
        .with("road", vec![FIELD, VILLAGE, Vec3::new(36.0, 0.5, 4.0), CAMP, Vec3::new(36.0, 0.5, 4.0), VILLAGE, Vec3::new(-34.0, 0.0, 4.0), SHORE, Vec3::new(-34.0, 0.0, 4.0), VILLAGE, WOOD, Vec3::new(10.0, 1.5, -72.0), GATE]);
    let relief = Relief::of(&ground);
    let away = {
        let ground = ground.clone();
        move |x: f32, z: f32| oz_lathe::land::road(&ground, x, z).map_or(99.0, |r| r.0)
    };
    let mut dice = Dice(7);
    scene(n(K::Group, "Vale").runs("vale"), |s| {
        s.add(TOP, n(K::Sky, "Sky").with("look", "day").with("song", "vale").with("heat", 0.1).with("sun_height", 40.0).with("sun_turn", 40.0).with("haze", 190.0).with("fill", 1.35).with("sun", 1.25).with("floor", -30.0));
        s.add(TOP, ground);
        s.add(TOP, n(K::Start, "Start").put(2.0, 0.3, 9.0).with("scene", "hero"));
        s.add(TOP, n(K::Sound, "Wind").with("sound", "wind").with("again", 5.0).with("everywhere", true).with("volume", 0.5));
        let at = |x: f32, z: f32| [x, relief.height(x, z), z];
        let stand = |node: Node, x: f32, z: f32, turn: f32| { let [x, y, z] = at(x, z); node.put(x, y, z).turned(0.0, turn, 0.0) };
        // The village around the well.
        let village = s.add(TOP, n(K::Group, "Village"));
        s.add(village, n(K::Solid, "Well").with("shape", "can").with("size", [2.0, 2.0, 2.0]).with("model", "well").put(0.0, 0.0, 0.0));
        for (model, x, z, turn) in [("house_red", -9.5, -10.0, 28.0), ("house_blue", 2.5, -14.5, -4.0), ("house_green", 12.5, -8.0, -42.0), ("house_blue", -15.0, 0.5, 84.0), ("house_red", -9.0, 13.5, 148.0)] {
            // (As high as it looks: the box begins at its middle, which is on the ground.)
            s.add(village, n(K::Solid, "House").with("size", [4.8, 9.0, 4.2]).with("model", model).put(x, 0.0, z).turned(0.0, turn, 0.0));
        }
        s.add(village, n(K::Solid, "Forge").with("size", [1.9, 3.0, 1.4]).with("model", "forge").put(12.0, 0.0, 4.6).turned(0.0, -96.0, 0.0));
        s.add(village, n(K::Lamp, "Forge glow").put(11.0, 1.9, 4.6).with("color", "#ff7a30").with("power", 330.0).with("reach", 12.0).with("flicker", 0.35));
        s.add(village, n(K::Sparks, "Forge sparks").put(12.0, 1.1, 4.6).with("look", "sparks").with("rate", 10.0));
        s.add(village, n(K::Solid, "Stall").with("size", [2.9, 2.0, 1.0]).with("model", "stall").put(6.6, 0.0, 12.0).turned(0.0, 30.0, 0.0));
        for (scene, x, z, name) in [("marn", -2.8, -1.4, "marn"), ("isa", -7.2, -5.4, "isa"), ("bron", 9.4, 3.2, "bron"), ("wick", 7.1, 13.2, "wick")] {
            s.add(village, put(scene, name).put(x, 0.1, z));
        }
        s.add(village, put("altar", "Village flame").put(-4.6, 0.0, 5.4));
        s.add(village, put("first_stone", "First stone").put(-11.5, 0.0, 7.2).turned(0.0, 60.0, 0.0));
        s.add(village, put("sign", "Signpost").put(3.6, 0.0, 4.2).turned(0.0, 200.0, 0.0).var("words", "SOUTH: THE FIELDS.\nEAST: RAIDERS. TURN BACK.\nWEST: THE LAKE.\nNORTH: THE WOOD, AND WHAT IS BEHIND IT."));
        let lanterns = s.add(TOP, n(K::Group, "Lanterns"));
        for (x, z, turn) in [(4.0, -4.6, 0.0), (-5.6, -9.0, 40.0), (8.4, 8.2, 180.0), (-10.4, 3.0, 90.0), (2.6, 17.0, 0.0), (18.0, 3.8, 90.0), (-19.0, 5.6, 270.0), (-5.6, -19.5, 20.0), (3.0, 34.0, 180.0), (36.0, 7.4, 90.0), (-36.0, 7.0, 90.0)] {
            s.add(lanterns, stand(put("lantern", "Lantern"), x, z, turn));
        }
        // The fields, and what crawls there.
        for i in 0..9 {
            let k = i as f32 * 2.0;
            for (x, z, turn) in [(-6.0 - k, 30.0, 0.0), (12.0 + k * 0.9, 30.0, 0.0), (-23.0, 32.0 + k, 90.0), (30.0, 32.0 + k, 90.0)] {
                s.add(TOP, stand(n(K::Solid, "Fence").with("size", [2.0, 1.8, 0.2]).with("model", "fence"), x, z, turn));
            }
        }
        let camp = |scene: &str, many: f32, wide: f32| put("camp", "Camp").var("dweller", scene).var("many", many).var("wide", wide);
        s.add(TOP, stand(n(K::Group, "Mudling field"), FIELD.x, FIELD.z - 6.0, 0.0));
        s.add(TOP, stand(camp("mudling", 5.0, 8.0), 4.0, 48.0, 0.0));
        s.add(TOP, stand(camp("mudling", 3.0, 5.0), 18.0, 60.0, 0.0));
        // The lake in the west.
        s.add(TOP, stand(n(K::Group, "Glowcap shore"), SHORE.x + 4.0, SHORE.z, 0.0));
        for (x, z) in [(-58.0, 15.0), (-63.0, 3.0), (-70.0, 14.0), (-72.0, 5.0), (-54.0, 0.0), (-66.0, 21.0)] {
            s.add(TOP, stand(put("glowcap", "Glowcap"), x, z, x * 40.0));
        }
        s.add(TOP, stand(camp("wisp", 3.0, 7.0), -66.0, 9.0, 0.0));
        // The raiders in the east.
        s.add(TOP, stand(n(K::Group, "Raider camp"), CAMP.x, CAMP.z, 0.0));
        for i in 0..22 {
            let a = i as f32 / 22.0 * std::f32::consts::TAU;
            if (a - std::f32::consts::PI).abs() > 0.34 {
                s.add(TOP, stand(n(K::Solid, "Stakes").with("size", [2.6, 5.0, 0.6]).with("model", "stakes"), CAMP.x + a.cos() * 14.5, CAMP.z + a.sin() * 14.5, 90.0 - a.to_degrees()));
            }
        }
        for (x, z, turn) in [(84.0, -2.0, 30.0), (87.0, 7.0, 80.0), (82.0, 14.0, 140.0), (72.0, -4.0, -20.0)] {
            s.add(TOP, stand(n(K::Solid, "Tent").with("size", [2.8, 3.6, 2.6]).with("model", "tent"), x, z, turn));
        }
        let fire = s.add(TOP, stand(n(K::Model, "Camp fire").with("model", "logs"), CAMP.x, CAMP.z, 0.0));
        s.add(fire, n(K::Sparks, "Fire").put(0.0, 0.3, 0.0).with("look", "fire").with("rate", 46.0).with("spread", 0.5));
        s.add(fire, n(K::Lamp, "Glow").put(0.0, 1.6, 0.0).with("color", "#ff8a3a").with("power", 700.0).with("reach", 18.0).with("flicker", 0.4));
        s.add(TOP, stand(camp("raider", 4.0, 7.0), CAMP.x, CAMP.z, 0.0));
        s.add(TOP, stand(camp("raider_archer", 2.0, 9.0), CAMP.x + 2.0, CAMP.z, 0.0));
        s.add(TOP, stand(camp("chief", 1.0, 0.0).var("once", "hammer"), CAMP.x + 6.0, CAMP.z + 1.0, 0.0));
        // The wood in the north, and the gate behind it.
        s.add(TOP, stand(camp("hound", 3.0, 7.0), WOOD.x, WOOD.z - 2.0, 0.0));
        s.add(TOP, stand(camp("hound", 2.0, 5.0), 6.0, -68.0, 0.0));
        s.add(TOP, stand(camp("bones", 3.0, 7.0), GATE.x - 2.0, GATE.z + 13.0, 0.0));
        s.add(TOP, stand(put("altar", "Wood flame"), -9.0, -50.0, 0.0));
        let arch = s.add(TOP, stand(n(K::Solid, "Arch").with("model", "arch").with("size", [6.4, 11.0, 1.0]), GATE.x, GATE.z - 1.0, 0.0));
        s.add(arch, n(K::Zone, "Crypt gate").runs("gate").with("only", "players").with("size", [3.0, 3.0, 1.6]).put(0.0, 1.5, 1.4).var("to", "crypt").var("from", "vale").var("quest", "king"));
        s.add(arch, n(K::Lamp, "Left light").put(-2.4, 3.0, 2.2).with("color", "#a86aff").with("power", 420.0).with("reach", 14.0).with("flicker", 0.2));
        s.add(arch, n(K::Lamp, "Right light").put(2.4, 3.0, 2.2).with("color", "#a86aff").with("power", 420.0).with("reach", 14.0).with("flicker", 0.2));
        s.add(TOP, stand(n(K::Group, "From crypt"), GATE.x, GATE.z + 5.0, 180.0));
        for i in 0..14 {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let (x, z) = (GATE.x + side * dice.roll(4.0, 11.0), GATE.z + dice.roll(4.0, 20.0));
            s.add(TOP, stand(n(K::Solid, "Grave").with("size", [0.7, 2.0, 0.3]).with("model", "grave"), x, z, dice.roll(-24.0, 24.0)));
        }
        for (id, x, z, turn, gold, gives) in [("shore", -76.0, 24.0, 120.0, 25.0, "blue"), ("camp", 88.0, 1.0, -70.0, 45.0, "red"), ("wood", -34.0, -56.0, 40.0, 30.0, "red"), ("field", 32.0, 66.0, 200.0, 20.0, "blue")] {
            s.add(TOP, stand(put("chest", "Chest"), x, z, turn).var("id", id).var("gold", gold).var("gives", gives));
        }
        // Trees, rocks and grass: the same dice every time, off the roads and out of the water.
        let trees = s.add(TOP, n(K::Group, "Trees"));
        let mut placed: Vec<(f32, f32)> = Vec::new();
        while placed.len() < 300 {
            let (x, z) = (dice.roll(-116.0, 116.0), dice.roll(-116.0, 116.0));
            let y = relief.height(x, z);
            let wood = z < -26.0 && z > -80.0 && x.abs() < 50.0;
            let bare = x.hypot(z) < 25.0 || (z > 28.0 && z < 72.0 && x.abs() < 34.0) || (x - CAMP.x).hypot(z - CAMP.z) < 18.0 || (x - SHORE.x).hypot(z - SHORE.z) < 15.0 || (x - GATE.x).hypot(z - GATE.z) < 13.0;
            if y < -1.9 || bare || away(x, z) < 4.5 || !wood && dice.roll(0.0, 1.0) > 0.55 || placed.iter().any(|p| (p.0 - x).hypot(p.1 - z) < 2.8) {
                continue;
            }
            placed.push((x, z));
            let model = if wood { if dice.roll(0.0, 1.0) > 0.4 { "pine" } else { "pine_old" } } else { ["oak", "pine", "oak"][placed.len() % 3] };
            let k = dice.roll(0.85, 1.35);
            s.add(trees, n(K::Solid, "Tree").with("shape", "can").with("size", [0.6, 5.0, 0.6]).with("model", model).put(x, y - 0.1, z).turned(0.0, dice.roll(0.0, 360.0), 0.0).sized(k, k, k));
        }
        let small = s.add(TOP, n(K::Group, "Undergrowth"));
        let mut left = 330;
        while left > 0 {
            let (x, z) = (dice.roll(-90.0, 90.0), dice.roll(-90.0, 90.0));
            let y = relief.height(x, z);
            if y < -2.1 || away(x, z) < 2.4 || x.hypot(z) < 6.0 {
                continue;
            }
            left -= 1;
            let (model, k) = if left % 12 == 0 { ("rock", dice.roll(0.5, 1.4)) } else if left % 5 == 0 { ("flowers", 1.0) } else { ("grass", dice.roll(0.9, 1.6)) };
            s.add(small, n(K::Model, model).with("model", model).with("shadow", model == "rock").put(x, y - 0.02, z).turned(0.0, dice.roll(0.0, 360.0), 0.0).sized(k, k, k));
        }
        // The end of the world is a wall of rock.
        let rim = s.add(TOP, n(K::Group, "Rim"));
        for i in 0..72 {
            let a = i as f32 / 72.0 * std::f32::consts::TAU;
            let (x, z) = (a.cos() * 119.0, a.sin() * 119.0);
            let k = dice.roll(1.2, 2.2);
            s.add(rim, n(K::Solid, "Cliff").with("size", [6.0, 24.0, 5.0]).with("model", "cliff").put(x, relief.height(x, z) - 1.0, z).turned(0.0, 90.0 - a.to_degrees(), 0.0).sized(k, k, k));
        }
    })
}

/// The crypt from above, two metres a letter: `#` wall, `.` floor, and letters for what stands there.
const CRYPT: [&str; 21] = [
    "#####################", //
    "######.........######", //
    "#####.O.......O.#####", //
    "#####...........#####", //
    "#####.....K.....#####", //
    "#####...........#####", //
    "######.O.....O.######", //
    "##########D##########", //
    "#.....###...###....j#", //
    "#.1.2.###.H.###.....#", //
    "#C....A.......B..R.T#", //
    "#..3..###...###.....#", //
    "#j....###j.j###....j#", //
    "##########.##########", //
    "########j...j########", //
    "########..b..########", //
    "########.....########", //
    "########j.a.j########", //
    "##########.##########", //
    "##########S##########", //
    "#####################",
];

fn crypt(p: &mut Project) -> Scene {
    const CELL: f32 = 2.0;
    const HIGH: i16 = 2;
    p.tiles.insert("crypt".into(), Tiles { tiles: vec![Tile::new("wall", Lay::Full, "#5c5870", "brick"), Tile::new("floor", Lay::Full, "#4a4860", "stone"), Tile::new("slab", Lay::Full, "#57546e", "tiles"), Tile::new("top", Lay::Full, "#2a2838", "stone")] });
    let mut cells = Vec::new();
    let mut stands = Vec::new();
    for (z, row) in CRYPT.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            let (cx, cz) = (x as i16, z as i16);
            let mut lay = |y: i16, tile: u8| cells.push(Cell { at: [cx, y, cz], tile, turn: 0 });
            if c == '#' {
                (0..HIGH).for_each(|y| lay(y, if y + 1 == HIGH { 3 } else { 0 }));
            } else {
                lay(-1, if (x + z) % 2 == 0 { 1 } else { 2 });
                if c != '.' {
                    stands.push((c, (x as f32 + 0.5) * CELL, (z as f32 + 0.5) * CELL));
                }
            }
        }
    }
    scene(n(K::Group, "Crypt").runs("crypt"), |s| {
        s.add(TOP, n(K::Sky, "Sky").with("look", "own").with("top", "#05040c").with("rim", "#1a1430").with("song", "crypt").with("heat", 0.35).with("sun", 0.6).with("fill", 1.3).with("sun_height", 62.0).with("haze", 60.0).with("floor", -20.0));
        s.add(TOP, n(K::Grid, "Walls").with("tiles", "crypt").with("cell", CELL).with("cells", cells));
        for (c, x, z) in stands {
            let mut add = |node: Node| -> Id { let y = node.place.at.y; s.add(TOP, node.put(x, y, z)) };
            match c {
                'S' => {
                    add(n(K::Start, "Start").put(0.0, 0.2, 0.0).with("scene", "hero"));
                    add(n(K::Group, "From vale").put(0.0, 0.1, 0.0));
                    add(put("sign", "Warning").var("words", "HERE LIE KINGS. THE MOON RISES BEFORE THE SUN, AND THE STAR COMES LAST."));
                }
                'K' => { add(put("king", "King").put(0.0, 0.2, 0.0)); }
                'H' => { add(put("altar", "Crypt flame")); }
                'D' => { add(slab("King door").var("key", "key")); }
                // (The chest stands on the way in, behind the bowls.)
                'A' => { add(n(K::Group, "Bowl arch")); }
                'B' => { add(slab("Ambush door").turned(0.0, 90.0, 0.0).var("begins", false)); }
                'C' => { add(put("chest", "Key chest").turned(0.0, 90.0, 0.0).var("id", "crypt_key").var("gold", 40.0).var("gives", "key")); }
                'T' => { add(put("chest", "Storm chest").turned(0.0, -90.0, 0.0).var("id", "crypt_storm").var("gold", 60.0).var("gives", "storm")); }
                'R' => { add(n(K::Zone, "Ambush").runs("").with("only", "players").with("size", [7.0, 3.0, 9.0]).put(0.0, 1.0, 0.0)); }
                '1' | '2' | '3' => {
                    let (name, ink) = match c { '1' => ("Sun", "#ffc84a"), '2' => ("Moon", "#9ac8ff"), _ => ("Star", "#ff8ad0") };
                    let bowl = add(put("bowl", name));
                    s.add(bowl, n(K::Words, "Name").put(0.0, 1.9, 0.0).with("text", name.to_uppercase()).with("tall", 0.34).with("color", ink).with("glow", 2.0).with("facing", "camera"));
                }
                'O' => { add(n(K::Solid, "Column").with("shape", "can").with("size", [0.9, 8.0, 0.9]).with("model", "column")); }
                'a' | 'b' => { add(put("camp", "Camp").put(0.0, 0.2, 0.0).var("dweller", if c == 'a' { "bones" } else { "bones_archer" }).var("many", 2.0).var("wide", 2.4)); }
                'j' => { add(put("jar", "Jar").put(0.0, 0.36, 0.0)); }
                _ => {}
            }
        }
        // Behind the king's bars the key; the bars go when the bowls burn in their order.
        s.add(TOP, slab("Bowl door").put(4.2, 2.0, 21.0).turned(0.0, 90.0, 0.0).with("size", [10.0, 4.0, 0.4]));
        s.add(TOP, n(K::Group, "Bowl room").put(7.0, 0.0, 21.0));
        let out = s.add(TOP, n(K::Zone, "Way out").runs("gate").with("only", "players").with("size", [1.8, 3.0, 0.8]).put(21.0, 1.5, 39.8).var("to", "vale").var("from", "crypt"));
        s.add(out, n(K::Lamp, "Daylight").put(0.0, 1.0, -0.6).with("color", "#a8c8ff").with("power", 500.0).with("reach", 12.0));
        for (x, z, turn) in [(17.0, 33.0, 90.0), (25.0, 29.4, -90.0), (17.0, 29.4, 90.0), (25.0, 33.0, -90.0), (18.0, 19.0, 90.0), (24.0, 23.0, -90.0), (7.0, 16.0, 0.0), (37.0, 16.0, 0.0), (30.0, 25.5, 90.0), (12.0, 7.0, 90.0), (30.0, 7.0, -90.0), (17.0, 2.0, 0.0), (25.0, 2.0, 0.0)] {
            s.add(TOP, put("torch", "Torch").put(x, 2.0, z).turned(0.0, turn, 0.0));
        }
        // Moonlight through a hole over the throne: the king is seen against it.
        s.add(TOP, n(K::Lamp, "Moonlight").put(21.0, 5.2, 4.0).with("color", "#7a8cff").with("power", 1500.0).with("reach", 20.0));
        let bar = s.add(TOP, n(K::Group, "Boss bar").var("share", 1.0));
        s.add(bar, n(K::Panel, "Plate").with("anchor", "bottom").with("offset", [0.0, -18.0, 0.0]).with("measure", [660.0, 58.0, 0.0]).with("color", "#0a0814").with("cover", 0.7).with("round", 10.0));
        s.add(bar, n(K::Label, "Name").with("anchor", "bottom").with("offset", [0.0, -60.0, 0.0]).with("text", "THE HOLLOW KING").with("tall", 18.0).with("color", "#c49aff").with("loud", true));
        s.add(bar, n(K::Bar, "Life").with("anchor", "bottom").with("offset", [0.0, -30.0, 0.0]).with("measure", [620.0, 14.0, 0.0]).with("shows", "share").with("color", "#b06aff"));
    })
}

/// A door of stone.
fn slab(name: &str) -> Node {
    block(name, [2.0, 4.0, 0.5], "#6a6480", "panel").runs("door").put(0.0, 2.0, 0.0)
}

/// The whole project.
pub fn make() -> Project {
    let mut p = Project::fresh("LANTERNWOOD");
    p.about.tagline = "THE LANTERNS WENT OUT. FIND WHO TOOK THE FLAME".into();
    p.about.accent = Vec3::new(1.0, 0.72, 0.32);
    p.about.most = 4;
    p.about.start = "vale".into();
    p.about.song = "vale".into();
    p.about.actions = vec![
        Action::new("strike", "STRIKE", "THREE IN A ROW, AND THE THIRD HITS HARDEST", &["MOUSE_LEFT", "J"], "west"),
        Action::new("shoot", "BOW", "AN ARROW AT WHOEVER YOU LOOK AT", &["MOUSE_RIGHT", "K"], "right_trigger"),
        Action::new("cast", "SPELL", "COSTS MANA, WHICH COMES BACK BY ITSELF", &["Q"], "right_shoulder"),
        Action::new("dodge", "ROLL", "NOTHING HITS YOU WHILE YOU ROLL", &["SHIFT_LEFT"], "east"),
        Action::new("jump", "JUMP", "OVER FENCES", &["SPACE"], "south"),
        Action::new("use", "USE AND TALK", "PEOPLE, CHESTS, DOORS, FRIENDS WHO HAVE FALLEN", &["E"], "north"),
        Action::new("drink", "DRINK A POTION", "A RED ONE HEALS", &["R"], "left_shoulder"),
        Action::new("swap", "NEXT SPELL", "ONCE YOU KNOW MORE THAN ONE", &["F"], "dpad_left"),
        Action::new("bag", "BAG", "WHAT YOU HAVE, AND HOW FAR YOU ARE", &["I", "B"], "dpad_down"),
    ];
    people(&mut p);
    beasts(&mut p);
    tools(&mut p);
    places(&mut p);
    sounds(&mut p);
    macro_rules! scripts {
        ($($name:literal),*) => { $(p.scripts.insert($name.into(), include_str!(concat!("lanternwood/", $name, ".luau")).into());)* };
    }
    scripts!("book", "hero", "foe", "shot", "npc", "thing", "loot", "camp", "gate", "vale", "crypt", "bowl", "door", "mark", "king", "jar", "swoosh");
    hero(&mut p);
    living(&mut p);
    things(&mut p);
    p.scenes.insert("vale".into(), vale());
    let crypt = crypt(&mut p);
    p.scenes.insert("crypt".into(), crypt);
    p.scenes.remove("main");
    p
}
