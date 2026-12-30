//! SWARM: hundreds come, you walk, your lamp shoots by itself, and every level you choose what
//! grows. One script moves all of them: that is how a crowd stays quick.

use super::{TOP, block, n, scene};
use oz_lathe::{
    assets::{Form as F, Model, Part, Song, Sound},
    kinds::Kind as K,
    project::{Action, Project},
};

fn models(p: &mut Project) {
    let mut add = |name: &str, m: Model| p.models.insert(name.into(), m);
    let bug = |shell: &str, belly: &str, eyes: &str| Model::of(vec![
        Part::new(F::Ball, [0.0, 0.42, 0.10], [0.72, 0.56, 0.92], shell),
        Part::new(F::Ball, [0.0, 0.34, -0.42], [0.46, 0.40, 0.40], belly),
        Part::new(F::Ball, [0.13, 0.42, -0.58], [0.15, 0.15, 0.12], eyes).lit(3.0).both(),
        Part::new(F::Rod, [0.42, 0.24, -0.16], [0.07, 0.56, 0.07], belly).turned(0.0, 0.0, 50.0).on("legs_right"),
        Part::new(F::Rod, [0.44, 0.24, 0.14], [0.07, 0.56, 0.07], belly).turned(0.0, 0.0, 50.0).on("legs_right"),
        Part::new(F::Rod, [-0.42, 0.24, -0.16], [0.07, 0.56, 0.07], belly).turned(0.0, 0.0, -50.0).on("legs_left"),
        Part::new(F::Rod, [-0.44, 0.24, 0.14], [0.07, 0.56, 0.07], belly).turned(0.0, 0.0, -50.0).on("legs_left"),
    ]).limb("legs_right", "", [0.2, 0.4, 0.0]).limb("legs_left", "", [-0.2, 0.4, 0.0])
        .clip("run", 0.26, true, &[(0.0, "legs_right", [0.0, 24.0, 0.0]), (0.13, "legs_right", [0.0, -24.0, 0.0]), (0.0, "legs_left", [0.0, 24.0, 0.0]), (0.13, "legs_left", [0.0, -24.0, 0.0])]);
    add("mite", bug("#7a4ac8", "#3a2a5a", "#ff5a3a"));
    add("runner", bug("#e06a3a", "#5a2a2a", "#ffe03a"));
    add("brute", bug("#3a8a7a", "#1a4a4a", "#8affc8"));
    add("gem", Model::of(vec![Part::new(F::Gem, [0.0, 0.35, 0.0], [0.24, 0.42, 0.24], "#4affc8").lit(2.4)]));
    add("bolt", Model::of(vec![Part::new(F::Ball, [0.0, 0.0, 0.0], [0.22, 0.22, 0.60], "#ffe08a").lit(5.0)]));
    add("lamp", Model::of(vec![
        Part::new(F::Rod, [0.0, 0.1, 0.0], [0.30, 0.06, 0.30], "#4a4a58").of("panel"), Part::new(F::Ball, [0.0, 0.28, 0.0], [0.24, 0.30, 0.24], "#ffd890").lit(4.0), Part::new(F::Cone, [0.0, 0.50, 0.0], [0.34, 0.16, 0.34], "#4a4a58").of("panel"),
    ]));
    add("stone", Model::of(vec![Part::new(F::Ball, [0.0, 0.2, 0.0], [1.5, 1.1, 1.3], "#5a5f70").of("stone"), Part::new(F::Ball, [0.6, 0.1, 0.3], [0.8, 0.6, 0.8], "#4a4f60").of("stone")]));
    add("post", Model::of(vec![
        Part::new(F::Rod, [0.0, 1.3, 0.0], [0.16, 2.6, 0.16], "#3a3a48").of("panel"), Part::new(F::Ball, [0.0, 2.75, 0.0], [0.42, 0.42, 0.42], "#ffb45a").lit(4.0), Part::new(F::Rod, [0.0, 0.1, 0.0], [0.6, 0.2, 0.6], "#4a4a58").of("stone"),
    ]));
}

/// The whole project.
pub fn make() -> Project {
    /// How far the meadow reaches from its middle, in metres.
    const HALF: f32 = 34.0;
    let mut p = Project::fresh("SWARM");
    p.about.tagline = "WALK. YOUR LAMP DOES THE SHOOTING. LAST FOUR MINUTES".into();
    p.about.accent = glam::Vec3::new(0.35, 1.0, 0.78);
    p.about.actions = vec![Action::new("dash", "DASH", "THROUGH THEM, UNHARMED", &["SPACE", "MOUSE_LEFT"], "south")];
    models(&mut p);
    for (name, text) in [("hero", include_str!("swarm/hero.luau")), ("night", include_str!("swarm/night.luau"))] {
        p.scripts.insert(name.into(), text.into());
    }
    for name in ["coin", "hit", "hurt", "shoot", "boom", "power", "win", "lose"] {
        p.sounds.insert(name.into(), Sound::preset(name, 5));
    }
    p.sounds.insert("dash".into(), Sound::of(&[("noise", 700.0, &[("slide", 60.0), ("rise", 0.03), ("hold", 0.04), ("fade", 0.22), ("volume", 0.7)])]));
    p.songs.insert("night".into(), Song { arp: [0, 1, 2, 3, 4, 3, 2, 1], arp_voice: "saw".into(), grit: 0.6, pump: true, pad: "glass".into(), ..Song::new(132.0, 45, "phrygian", [1, 1, 2, 2, 1, 1, 7, 7], ["1-1-5---", "3-2-1---", "2-2-6---", "4-3-2---", "a-a-5---", "c-b-a---", "7-7-5---", "2-------"], "saw", "trance") });
    p.scenes.insert("hero".into(), scene(n(K::Walker, "Hero").runs("hero").of("players").with("speed", 6.5).with("jump", 0.0).with("snap", 18.0), |s| {
        s.add(TOP, n(K::Robot, "Robot"));
        s.add(TOP, n(K::Model, "Lamp").put(0.0, 1.75, 0.0).with("model", "lamp"));
        s.add(TOP, n(K::Lamp, "Light").put(0.0, 3.0, 0.0).with("color", "#ffd8a0").with("power", 2200.0).with("reach", 20.0).with("flicker", 0.1));
        s.add(TOP, n(K::Camera, "Camera").with("view", "above").with("far", 21.0).with("lift", 0.5).with("wide", 68.0));
        s.add(TOP, n(K::Bar, "Health").with("shows", "health").with("most", 100.0).with("anchor", "bottom").with("offset", [0.0, -46.0, 0.0]).with("measure", [360.0, 14.0, 0.0]).with("color", "#ff4a4a"));
        s.add(TOP, n(K::Bar, "Growth").with("shows", "growth").with("anchor", "top").with("offset", [0.0, 14.0, 0.0]).with("measure", [900.0, 10.0, 0.0]).with("color", "#4affc8"));
    }));
    for (id, model, k) in [("mite", "mite", 1.0), ("runner", "runner", 0.8), ("brute", "brute", 2.1)] {
        p.scenes.insert(id.into(), scene(n(K::Walker, id).of("bugs").with("moves", "script").with("ghost", true).with("tall", 0.7 * k).with("wide", 0.35 * k).with("speed", 3.0).with("snap", 7.0).with("jump", 0.0), |s| {
            s.add(TOP, n(K::Model, "Look").with("model", model).with("clip", "run").sized(k, k, k));
        }));
    }
    p.scenes.insert("gem".into(), scene(n(K::Model, "Gem").of("gems").with("model", "gem").with("shadow", false), |_| {}));
    p.scenes.insert("bolt".into(), scene(n(K::Model, "Bolt").with("model", "bolt").with("shadow", false), |_| {}));
    p.scenes.insert("main".into(), scene(n(K::Group, "Night").runs("night"), |s| {
        s.add(TOP, n(K::Sky, "Sky").with("look", "night").with("song", "night").with("heat", 0.3).with("haze", 80.0).with("fill", 2.0).with("sun", 1.8));
        s.add(TOP, block("Meadow", [HALF * 2.0 + 8.0, 1.0, HALF * 2.0 + 8.0], "#5f8a62", "ground").put(0.0, -0.5, 0.0));
        for (i, (x, z, w, d)) in [(0.0, -HALF, HALF * 2.0, 1.0), (0.0, HALF, HALF * 2.0, 1.0), (-HALF, 0.0, 1.0, HALF * 2.0), (HALF, 0.0, 1.0, HALF * 2.0)].into_iter().enumerate() {
            s.add(TOP, block(&format!("Wall {}", i + 1), [w, 1.6, d], "#5a5f70", "stone").put(x, 0.8, z));
        }
        for i in 0..16 {
            let a = i as f32 * 2.399;
            let far = 7.0 + i as f32 * 1.55;
            let (x, z) = (a.cos() * far, a.sin() * far);
            if i % 3 == 0 {
                let post = s.add(TOP, n(K::Solid, "Post").with("shape", "can").with("size", [0.5, 3.0, 0.5]).with("model", "post").put(x, 0.0, z));
                s.add(post, n(K::Lamp, "Light").put(0.0, 3.0, 0.0).with("color", "#ffa84a").with("power", 420.0).with("reach", 13.0));
            } else {
                s.add(TOP, n(K::Solid, "Stone").with("shape", "can").with("size", [1.4, 1.2, 1.4]).with("model", "stone").put(x, 0.0, z).turned(0.0, x * 40.0, 0.0));
            }
        }
        s.add(TOP, n(K::Start, "Start").put(0.0, 0.1, 0.0).with("scene", "hero"));
        s.add(TOP, n(K::Label, "Clock").with("text", "{clock}").with("anchor", "top").with("offset", [0.0, 46.0, 0.0]).with("tall", 34.0).with("loud", true));
        s.add(TOP, n(K::Label, "Kills").with("text", "{kills} BUGS   LEVEL {level}").with("anchor", "top right").with("offset", [-24.0, 46.0, 0.0]).with("tall", 20.0).with("color", "#8affc8"));
    }));
    p
}
