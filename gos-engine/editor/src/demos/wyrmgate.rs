//! WYRMGATE: a court at night, three levers and a dragon. Its models have bones, and all they do
//! is asked for by scripts: a hand takes a lever, a sword strikes while the legs run, a neck
//! follows whoever comes near.

use super::{TOP, block, n, put, scene};
use gos_core::{
    assets::{Form as F, Model, Part, Song, Sound},
    kinds::Kind as K,
    kit::{self, STARTERS},
    moves,
    project::{Action, Project},
};

fn starter(name: &str) -> Model {
    STARTERS.iter().find(|s| s.0 == name).map(|s| (s.1)()).unwrap_or_default()
}
fn part(name: &str) -> Model {
    kit::KIT.iter().flat_map(|d| d.pieces).find(|p| p.name == name).map(|p| (p.make)()).unwrap_or_default()
}

fn models(p: &mut Project) {
    let mut add = |name: &str, m: Model| p.models.insert(name.into(), m);
    let mut hero = starter("hero");
    for name in ["attack", "jump", "hurt", "fall", "dance"] {
        if !hero.clips.iter().any(|c| c.name == name) {
            hero.clips.push(moves::make(&hero, name));
        }
    }
    add("hero", hero);
    let mut dragon = starter("dragon");
    dragon.clips.push(moves::make(&dragon, "hurt"));
    add("dragon", dragon);
    add("sword", part("sword"));
    add("column", part("column"));
    add("wall_top", part("battlement"));
    add("lever", Model::of(vec![
        Part::new(F::Block, [0.0, 0.32, 0.0], [0.50, 0.64, 0.44], "#6a6c78").of("stone").round(0.2).taper(0.8).named("foot"),
        Part::new(F::Rod, [0.0, 0.64, 0.0], [0.30, 0.34, 0.30], "#c4ccd8").turned(0.0, 0.0, 90.0).metal().named("axle"),
        Part::new(F::Rod, [0.0, 0.90, -0.10], [0.07, 0.56, 0.07], "#8a5e38").of("grain").on("handle").named("shaft"),
        Part::new(F::Ball, [0.0, 1.18, -0.10], [0.16, 0.16, 0.16], "#e0343c").of("enamel").on("handle").named("knob"),
    ]).limb("handle", "", [0.0, 0.64, -0.10]));
    add("torch", Model::of(vec![
        Part::new(F::Rod, [0.0, 0.0, 0.0], [0.06, 0.34, 0.06], "#5a3a24").of("grain").taper(1.4).named("stick"),
        Part::new(F::Ball, [0.0, 0.22, 0.0], [0.12, 0.20, 0.12], "#ffb050").lit(5.0).named("ember"),
    ]));
    add("brazier", Model::of(vec![
        Part::new(F::Rod, [0.18, 0.55, 0.0], [0.07, 1.15, 0.07], "#3a3a44").metal().turned(0.0, 0.0, 9.0).ring(3, 1, [0.0; 3]).named("feet"),
        Part::new(F::Spun, [0.0, 1.22, 0.0], [0.90, 0.42, 0.90], "#4a4a56").lined(&[(0.0, -0.5), (0.26, -0.44), (0.5, 0.5), (0.42, 0.5), (0.2, -0.2), (0.0, -0.24)], true).metal().named("bowl"),
        Part::new(F::Ball, [0.0, 1.26, 0.0], [0.60, 0.20, 0.60], "#2a2024").of("stone").named("coal"),
    ]));
    add("gate", Model::of(vec![
        Part::new(F::Block, [-2.4, 2.0, 0.0], [0.14, 4.0, 0.14], "#5a5e6a").metal().round(0.4).row(7, [0.8, 0.0, 0.0]).named("bars"),
        Part::new(F::Cone, [-2.4, -0.1, 0.0], [0.18, 0.34, 0.18], "#5a5e6a").metal().turned(180.0, 0.0, 0.0).row(7, [0.8, 0.0, 0.0]).named("points"),
        Part::new(F::Block, [0.0, 0.7, 0.0], [5.2, 0.16, 0.2], "#4a4e5a").metal().round(0.3).row(4, [0.0, 0.95, 0.0]).named("bands"),
    ]));
    add("flame", Model::of(vec![Part::new(F::Ball, [0.0; 3], [0.50, 0.50, 0.50], "#ff9a2a").lit(7.0), Part::new(F::Ball, [0.0, 0.0, 0.22], [0.36, 0.36, 0.50], "#ff4a14").lit(4.0)]));
}

/// The whole project.
pub fn make() -> Project {
    /// Half of the court, in metres; how high its walls are; and where the gate is.
    const HALF: f32 = 15.0;
    const HIGH: f32 = 4.6;
    let mut p = Project::fresh("WYRMGATE");
    p.about.tagline = "THREE LEVERS OPEN THE GATE. WHAT IS BEHIND IT IS AWAKE".into();
    p.about.accent = glam::Vec3::new(1.0, 0.54, 0.24);
    p.about.actions = vec![
        Action::new("strike", "STRIKE", "THE LEGS GO ON RUNNING", &["MOUSE_LEFT", "J"], "west"),
        Action::new("use", "TAKE HOLD", "HOLD IT AT A LEVER", &["E"], "north"),
        Action::new("jump", "JUMP", "OVER THE SHOCK WHEN IT LANDS", &["SPACE"], "south"),
    ];
    models(&mut p);
    for (name, text) in [("hero", include_str!("wyrmgate/hero.luau")), ("lever", include_str!("wyrmgate/lever.luau")), ("dragon", include_str!("wyrmgate/dragon.luau")), ("flame", include_str!("wyrmgate/flame.luau")), ("court", include_str!("wyrmgate/court.luau"))] {
        p.scripts.insert(name.into(), text.into());
    }
    for name in ["hit", "hurt", "boom", "step", "click", "power", "win", "lose", "land", "jump"] {
        p.sounds.insert(name.into(), Sound::preset(name, 5));
    }
    p.sounds.insert("swing".into(), Sound::of(&[("noise", 1500.0, &[("slide", 60.0), ("rise", 0.04), ("hold", 0.03), ("fade", 0.12), ("volume", 0.6)])]));
    p.sounds.insert("fire".into(), Sound::of(&[("noise", 620.0, &[("slide", -40.0), ("rise", 0.05), ("hold", 0.12), ("fade", 0.30), ("grit", 0.4), ("volume", 0.7)])]));
    p.sounds.insert("roar".into(), Sound::of(&[("saw", 86.0, &[("slide", -26.0), ("rise", 0.10), ("hold", 0.6), ("fade", 0.9), ("grit", 0.8), ("wobble", 5.0), ("wobble_rate", 23.0), ("volume", 0.8)]), ("noise", 700.0, &[("rise", 0.2), ("hold", 0.4), ("fade", 0.9), ("volume", 0.4)])]).echo(0.4));
    p.sounds.insert("chain".into(), Sound::of(&[("noise", 2400.0, &[("fade", 0.04), ("volume", 0.4)]), ("bell", 420.0, &[("after", 0.03), ("fade", 0.08), ("volume", 0.25)])]));
    p.songs.insert("court".into(), Song { grit: 0.4, ..Song::new(104.0, 38, "harmonic", [1, 1, 4, 4, 6, 6, 5, 5], ["1---3---", "5-----4-", "6---5---", "3-------", "8---7---", "6-----5-", "7---5---", "5-------"], "strings", "march") });

    p.scenes.insert("hero".into(), scene(n(K::Walker, "Hero").runs("hero").of("players").with("speed", 6.4).with("jump", 1.7).with("tall", 1.7), |s| {
        let look = s.add(TOP, n(K::Model, "Look").with("model", "hero"));
        s.add(look, n(K::Model, "Sword").put(0.30, 0.53, -0.04).turned(-82.0, 0.0, 0.0).sized(0.9, 0.9, 0.9).with("model", "sword").with("limb", "hand_right"));
        s.add(TOP, n(K::Camera, "Camera").with("view", "behind").with("far", 7.0).with("lift", 1.8));
        s.add(TOP, n(K::Lamp, "Glow").put(0.0, 2.2, 0.8).with("color", "#ffd8a8").with("power", 70.0).with("reach", 8.0));
        s.add(TOP, n(K::Panel, "Plate").with("anchor", "bottom left").with("offset", [22.0, -22.0, 0.0]).with("measure", [250.0, 62.0, 0.0]));
        s.add(TOP, n(K::Label, "Life").with("text", "LIFE").with("anchor", "bottom left").with("offset", [40.0, -58.0, 0.0]).with("tall", 20.0));
        s.add(TOP, n(K::Bar, "Health").with("shows", "health").with("most", 100.0).with("anchor", "bottom left").with("offset", [40.0, -34.0, 0.0]).with("measure", [214.0, 12.0, 0.0]).with("color", "#ff5a4a"));
        s.add(TOP, n(K::Label, "Tip").with("text", "{tip}").with("anchor", "bottom").with("offset", [0.0, -120.0, 0.0]).with("tall", 24.0).with("color", "#ffd23c"));
    }));
    p.scenes.insert("lever".into(), scene(n(K::Group, "Lever").runs("lever").of("levers"), |s| {
        s.add(TOP, n(K::Model, "Look").with("model", "lever"));
        s.add(TOP, n(K::Solid, "Stand").put(0.0, 0.35, 0.1).with("size", [0.4, 0.7, 0.2]).hide());
        s.add(TOP, n(K::Model, "Brazier").put(1.7, 0.0, 0.3).with("model", "brazier"));
        s.add(TOP, n(K::Sparks, "Fire").put(1.7, 1.35, 0.3).with("look", "fire").with("rate", 46.0).with("scale", 1.5).with("on", false));
        s.add(TOP, n(K::Lamp, "Light").put(1.7, 2.1, 0.3).with("color", "#ff9a48").with("power", 0.0).with("reach", 16.0).with("flicker", 0.35));
    }));
    p.scenes.insert("dragon".into(), scene(n(K::Walker, "Dragon").runs("dragon").of("foes").with("moves", "script").with("speed", 3.2).with("snap", 5.0).with("tall", 3.0).with("wide", 1.3).with("air", 0.3), |s| {
        s.add(TOP, n(K::Model, "Look").sized(2.3, 2.3, 2.3).with("model", "dragon"));
        s.add(TOP, n(K::Lamp, "Ember").put(0.0, 3.0, -2.6).with("color", "#ff6a2a").with("power", 0.0).with("reach", 13.0).with("flicker", 0.4));
    }));
    p.scenes.insert("flame".into(), scene(n(K::Zone, "Flame").runs("flame").with("shape", "ball").with("size", [0.9; 3]).with("walls", true), |s| {
        s.add(TOP, n(K::Model, "Look").with("model", "flame").with("shadow", false));
        s.add(TOP, n(K::Lamp, "Glow").with("color", "#ff8a3a").with("power", 90.0).with("reach", 6.0));
    }));
    p.scenes.insert("main".into(), scene(n(K::Group, "Court").runs("court"), |s| {
        s.add(TOP, n(K::Sky, "Sky").with("look", "night").with("song", "court").with("heat", 0.15).with("haze", 90.0).with("fill", 3.0).with("sun", 1.6).with("sun_height", 40.0).with("sun_turn", 150.0));
        s.add(TOP, block("Ground", [HALF * 2.0, 1.0, HALF * 2.0], "#75777f", "stone").put(0.0, -0.5, 0.0));
        s.add(TOP, block("Lair", [14.0, 1.0, 16.0], "#5e5a62", "stone").put(0.0, -0.5, -HALF - 8.0));
        // (The wall in the north has a hole in it: the gate.)
        for (name, x, z, w, d) in [("South wall", 0.0, HALF, HALF * 2.0, 1.2), ("West wall", -HALF, 0.0, 1.2, HALF * 2.0), ("East wall", HALF, 0.0, 1.2, HALF * 2.0), ("North wall left", -9.0, -HALF, 12.0, 1.2), ("North wall right", 9.0, -HALF, 12.0, 1.2), ("Lair left", -7.0, -HALF - 8.0, 1.2, 16.0), ("Lair right", 7.0, -HALF - 8.0, 1.2, 16.0), ("Lair back", 0.0, -HALF - 16.0, 14.0, 1.2)] {
            s.add(TOP, block(name, [w, HIGH, d], "#8a8288", "brick").put(x, HIGH * 0.5, z));
        }
        s.add(TOP, block("Lintel", [6.4, 0.9, 1.5], "#6e6870", "stone").put(0.0, HIGH + 0.2, -HALF));
        for i in 0..9 {
            let along = -12.0 + i as f32 * 3.0;
            for (x, z, turn) in [(along, HALF, 0.0), (-HALF, along, 90.0), (HALF, along, 90.0)] {
                s.add(TOP, n(K::Model, "Battlement").put(x, HIGH, z).turned(0.0, turn, 0.0).sized(1.3, 1.0, 1.3).with("model", "wall_top"));
            }
        }
        for (x, z) in [(-3.6, -HALF + 1.4), (3.6, -HALF + 1.4), (-8.0, 4.0), (8.0, 4.0), (-8.0, -5.0), (8.0, -5.0)] {
            let c = s.add(TOP, n(K::Model, "Column").put(x, 0.0, z).sized(1.6, 1.7, 1.6).with("model", "column"));
            // Torches on them: warm pools in the blue night, and one sees where the walls are.
            let inward = if x < 0.0 { 0.32 } else { -0.32 };
            s.add(c, n(K::Model, "Torch").put(inward, 1.35, 0.0).with("model", "torch"));
            s.add(c, n(K::Sparks, "Fire").put(inward, 1.6, 0.0).with("look", "fire").with("rate", 16.0).with("scale", 0.6));
            s.add(c, n(K::Lamp, "Shine").put(inward * 1.8, 1.75, 0.0).with("color", "#ff9c4c").with("power", 420.0).with("reach", 13.0).with("flicker", 0.25));
            s.add(c, n(K::Solid, "Stone").put(0.0, 1.0, 0.0).with("shape", "can").with("size", [0.42, 2.0, 0.42]).hide());
        }
        let gate = s.add(TOP, n(K::Group, "Gate").put(0.0, 0.0, -HALF));
        s.add(gate, n(K::Solid, "Stop").put(0.0, 2.1, 0.0).with("size", [5.8, 4.2, 0.3]).hide());
        s.add(gate, n(K::Model, "Bars").sized(1.08, 1.05, 1.0).with("model", "gate"));
        for (i, (x, z, turn)) in [(-13.2, 1.0, -90.0), (13.2, -1.0, 90.0), (-5.6, -13.2, 180.0)].into_iter().enumerate() {
            s.add(TOP, put("lever", &format!("Lever {}", i + 1)).put(x, 0.0, z).turned(0.0, turn, 0.0));
        }
        s.add(TOP, n(K::Lamp, "Lair light").put(0.0, 4.0, -HALF - 9.0).with("color", "#ff5a30").with("power", 500.0).with("reach", 16.0).with("flicker", 0.2));
        s.add(TOP, put("dragon", "Dragon").put(0.0, 0.1, -HALF - 7.0).turned(0.0, 180.0, 0.0));
        s.add(TOP, n(K::Start, "Start").put(0.0, 0.1, 9.0).with("scene", "hero"));
        s.add(TOP, n(K::Label, "Line").with("text", "{line}").with("anchor", "top").with("offset", [0.0, 34.0, 0.0]).with("tall", 26.0).with("loud", true));
        s.add(TOP, n(K::Bar, "Wyrm").with("shows", "wyrm").with("most", 100.0).with("anchor", "top").with("offset", [0.0, 74.0, 0.0]).with("measure", [420.0, 14.0, 0.0]).with("color", "#ff8a3a").hide());
    }));
    p
}
