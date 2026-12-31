//! TOPPLE: a cannon, five shots, and towers of loose blocks with idols on them. Everything that
//! falls here falls by physics.

use super::{TOP, n, put, scene};
use gos_core::{
    assets::{Form as F, Model, Part, Song, Sound},
    kinds::Kind as K,
    project::{Action, Project},
    scene::Scene,
};

fn models(p: &mut Project) {
    let mut add = |name: &str, m: Model| p.models.insert(name.into(), m);
    add("barrel", Model::of(vec![
        Part::new(F::Rod, [0.0, 0.0, -0.7], [0.56, 2.0, 0.56], "#3e4452").of("panel").turned(-90.0, 0.0, 0.0).taper(0.82), Part::new(F::Ball, [0.0, 0.0, 0.32], [0.62, 0.62, 0.62], "#3e4452").of("panel"),
        Part::new(F::Ring, [0.0, 0.0, -1.62], [0.66, 0.16, 0.66], "#d8a23c").of("panel").turned(90.0, 0.0, 0.0), Part::new(F::Ring, [0.0, 0.0, -0.3], [0.70, 0.12, 0.70], "#d8a23c").of("panel").turned(90.0, 0.0, 0.0), Part::new(F::Ball, [0.0, 0.0, 0.70], [0.20, 0.20, 0.20], "#d8a23c").of("panel"),
    ]));
    add("carriage", Model::of(vec![
        Part::new(F::Block, [0.42, 0.55, 0.15], [0.16, 0.50, 1.5], "#8a4a34").of("planks").both(), Part::new(F::Rod, [0.62, 0.42, -0.25], [0.84, 0.16, 0.84], "#6a3a2a").of("planks").turned(0.0, 0.0, 90.0).both(), Part::new(F::Rod, [0.62, 0.42, -0.25], [0.24, 0.24, 0.24], "#d8a23c").of("panel").turned(0.0, 0.0, 90.0).both(),
        Part::new(F::Block, [0.0, 0.35, 0.7], [0.9, 0.14, 0.4], "#8a4a34").of("planks"),
    ]));
    add("idol", Model::of(vec![
        Part::new(F::Tower, [0.0, -0.15, 0.0], [0.62, 0.70, 0.62], "#f0a820").of("enamel").taper(0.7), Part::new(F::Ball, [0.0, 0.34, 0.0], [0.52, 0.46, 0.52], "#f8b830").of("enamel"),
        Part::new(F::Ball, [0.12, 0.38, -0.21], [0.12, 0.14, 0.10], "#20140a").both(), Part::new(F::Cone, [0.0, 0.64, 0.0], [0.34, 0.24, 0.34], "#e0563a").lit(0.5), Part::new(F::Block, [0.0, 0.24, -0.24], [0.16, 0.04, 0.04], "#20140a"),
    ]));
    add("ball", Model::of(vec![Part::new(F::Ball, [0.0, 0.0, 0.0], [0.6; 3], "#2a2e38").of("panel")]));
    add("dot", Model::of(vec![Part::new(F::Ball, [0.0, 0.0, 0.0], [0.22; 3], "#fff4d0").lit(2.5)]));
    add("palm", Model::of(vec![
        Part::new(F::Rod, [0.0, 1.8, 0.0], [0.34, 3.7, 0.34], "#8a6a44").of("grain").turned(0.0, 0.0, 6.0).taper(0.6), Part::new(F::Ball, [-0.25, 3.7, 0.0], [0.5, 0.4, 0.5], "#6a5030"),
        Part::new(F::Ball, [0.75, 3.75, 0.0], [2.1, 0.16, 0.6], "#4aa05a").of("foliage").turned(0.0, 0.0, -22.0), Part::new(F::Ball, [-1.2, 3.75, 0.0], [2.1, 0.16, 0.6], "#4aa05a").of("foliage").turned(0.0, 0.0, 22.0),
        Part::new(F::Ball, [-0.25, 3.75, 0.95], [0.6, 0.16, 2.1], "#5ab05e").of("foliage").turned(22.0, 0.0, 0.0), Part::new(F::Ball, [-0.25, 3.75, -0.95], [0.6, 0.16, 2.1], "#5ab05e").of("foliage").turned(-22.0, 0.0, 0.0),
    ]));
}

/// A loose block.
fn loose(s: &mut Scene, at: [f32; 3], size: [f32; 3], look: usize) {
    let (color, surface, heavy) = [("#d8c49a", "sandstone", 1.0), ("#b87a4a", "planks", 0.5), ("#8a94a4", "stone", 1.6)][look % 3];
    /// Kilograms of a cubic metre.
    const DENSE: f32 = 22.0;
    s.add(TOP, n(K::Body, "Block").of("blocks").runs("block").with("size", size).with("color", color).with("surface", surface).with("mass", size.iter().product::<f32>() * DENSE * heavy).with("grip", 0.8).put(at[0], at[1], at[2]));
}
fn idol(s: &mut Scene, x: f32, y: f32, z: f32) {
    s.add(TOP, put("idol", "Idol").put(x, y + 0.5, z));
}
/// A gate: two posts and a beam. Gives how high its top is.
fn gate(s: &mut Scene, x: f32, y: f32, z: f32, look: usize) -> f32 {
    loose(s, [x - 1.1, y + 0.9, z], [0.5, 1.8, 0.9], look);
    loose(s, [x + 1.1, y + 0.9, z], [0.5, 1.8, 0.9], look);
    loose(s, [x, y + 1.95, z], [3.2, 0.3, 1.1], look + 1);
    y + 2.1
}

fn beach(name: &str, look: &str, build: impl FnOnce(&mut Scene)) -> Scene {
    scene(n(K::Group, name).runs("range").of("range"), |s| {
        s.add(TOP, n(K::Sky, "Sky").with("look", look).with("song", "beach").with("haze", 200.0).with("sun_height", 36.0).with("sun_turn", 320.0).with("floor", -12.0).with("gravity", 14.0));
        s.add(TOP, n(K::Land, "Isle").with("wide", 170.0).with("high", 5.0).with("apart", 30.0).with("flat", 34.0).with("low", "#e0c890").with("top", "#c8b078").with("surface", "sand").with("water", -0.6).with("seed", 4.0).put(0.0, 0.0, -14.0));
        s.add(TOP, n(K::Start, "Start").put(0.0, 0.0, 8.0).with("scene", "cannon").with("apart", 3.4));
        for (x, z, k) in [(-13.0, -26.0, 1.2), (14.0, -24.0, 1.0), (-15.0, -8.0, 0.9), (17.0, -4.0, 1.3), (-9.0, -31.0, 1.0), (10.0, -33.0, 1.2)] {
            s.add(TOP, n(K::Model, "Palm").with("model", "palm").put(x, 0.0, z).turned(0.0, x * 33.0, 0.0).sized(k, k, k));
        }
        build(s);
        s.add(TOP, n(K::Label, "Shots").with("text", "{shots} SHOTS LEFT").with("anchor", "top left").with("offset", [30.0, 34.0, 0.0]).with("tall", 26.0).with("loud", true));
        s.add(TOP, n(K::Label, "Idols").with("text", "{idols} IDOLS STAND").with("anchor", "top right").with("offset", [-30.0, 34.0, 0.0]).with("tall", 26.0).with("color", "#ffd23c").with("loud", true));
    })
}

/// The whole project.
pub fn make() -> Project {
    let mut p = Project::fresh("TOPPLE");
    p.about.tagline = "FIVE SHOTS. NO IDOL MAY STAY UP".into();
    p.about.accent = glam::Vec3::new(1.0, 0.78, 0.22);
    p.about.actions = vec![Action::new("fire", "FIRE", "HOLD IT FOR A STRONGER SHOT, LET GO", &["SPACE", "MOUSE_LEFT"], "south"), Action::new("again", "START OVER", "THE SAME TOWERS, ALL SHOTS", &["R"], "north")];
    p.about.start = "arch".into();
    p.about.levels = vec!["arch".into(), "tower".into(), "castle".into()];
    models(&mut p);
    for (name, text) in [("cannon", include_str!("topple/cannon.luau")), ("block", include_str!("topple/block.luau")), ("idol", include_str!("topple/idol.luau")), ("ball", include_str!("topple/ball.luau")), ("range", include_str!("topple/range.luau"))] {
        p.scripts.insert(name.into(), text.into());
    }
    for name in ["boom", "hit", "win", "lose", "power"] {
        p.sounds.insert(name.into(), Sound::preset(name, 6));
    }
    p.sounds.insert("knock".into(), Sound::of(&[("noise", 700.0, &[("slide", -60.0), ("hold", 0.0), ("fade", 0.09), ("volume", 0.8)]), ("sine", 150.0, &[("slide", -40.0), ("hold", 0.0), ("fade", 0.10), ("volume", 0.9)])]));
    p.songs.insert("beach".into(), Song { arp: [0, 2, 3, 2, 4, 2, 3, 2], arp_voice: "marimba".into(), grit: 0.1, pump: true, swing: 0.3, ..Song::new(104.0, 48, "mixo", [1, 1, 7, 7, 4, 4, 1, 5], ["5-3-5-6-", "5-3-1---", "7-6-4-6-", "7-------", "a-6-4-6-", "a-b-a-6-", "5-3-2-3-", "2-------"], "flute", "funk") });
    p.scenes.insert("cannon".into(), scene(n(K::Group, "Cannon").runs("cannon").of("players"), |s| {
        s.add(TOP, n(K::Model, "Carriage").with("model", "carriage"));
        let tilt = s.add(TOP, n(K::Group, "Tilt").put(0.0, 0.92, 0.0));
        s.add(tilt, n(K::Model, "Barrel").with("model", "barrel"));
        // Dots along the way the ball will go.
        for i in 0..14 {
            s.add(TOP, n(K::Model, &format!("Dot {}", i + 1)).with("model", "dot").with("shadow", false));
        }
        s.add(TOP, n(K::Camera, "Camera").with("view", "follow").with("far", 9.5).with("lift", 3.4).with("wide", 74.0));
        s.add(TOP, n(K::Bar, "Force").with("shows", "force").with("anchor", "bottom").with("offset", [0.0, -46.0, 0.0]).with("measure", [380.0, 18.0, 0.0]).with("color", "#ff8a2a"));
        s.add(TOP, n(K::Label, "How").with("text", "HOLD [fire], LET GO").with("anchor", "bottom").with("offset", [0.0, -78.0, 0.0]).with("tall", 20.0));
    }));
    p.scenes.insert("ball".into(), scene(n(K::Body, "Ball").runs("ball").with("shape", "ball").with("size", [0.6; 3]).with("model", "ball").with("mass", 34.0).with("quick", true).with("bounce", 0.15), |s| {
        s.add(TOP, n(K::Sparks, "Smoke").with("look", "smoke").with("rate", 40.0).with("scale", 0.6));
    }));
    p.scenes.insert("idol".into(), scene(n(K::Body, "Idol").runs("idol").of("idols").with("shape", "can").with("size", [0.6, 1.0, 0.6]).with("mass", 6.0).with("model", "idol"), |_| {}));
    p.scenes.insert("arch".into(), beach("The arch", "day", |s| {
        let y = gate(s, 0.0, 0.0, -14.0, 0);
        idol(s, 0.0, y, -14.0);
        for x in [-5.0, 5.0] {
            (0..4).for_each(|i| loose(s, [x, 0.5 + i as f32, -14.0], [1.0; 3], i));
            idol(s, x, 4.0, -14.0);
        }
    }));
    p.scenes.insert("tower".into(), beach("The tower", "dusk", |s| {
        let mut y = 0.0;
        for i in 0..4 {
            y = gate(s, 0.0, y, -17.0, i);
            idol(s, 0.0, y - 2.1, -17.0);
        }
        idol(s, 0.0, y, -17.0);
        for x in [-4.6, 4.6] {
            let y = gate(s, x, 0.0, -15.0, 1);
            idol(s, x, y, -15.0);
        }
    }));
    p.scenes.insert("castle".into(), beach("The castle", "candy", |s| {
        for r in 0..6 {
            for c in 0..(9 - r % 2) {
                loose(s, [c as f32 * 1.22 - 4.88 + (r % 2) as f32 * 0.61, 0.4 + r as f32 * 0.8, -16.0], [1.2, 0.8, 1.0], if r % 2 == 0 { 0 } else { 2 });
            }
        }
        (0..4).for_each(|i| idol(s, i as f32 * 2.6 - 3.9, 4.8, -16.0));
        for (x, _) in [(-7.6, 0), (7.6, 1)] {
            (0..5).for_each(|i| loose(s, [x, 0.6 + i as f32 * 1.2, -19.0], [1.6, 1.2, 1.6], 2));
            idol(s, x, 6.0, -19.0);
        }
    }));
    p.scenes.remove("main");
    p
}
