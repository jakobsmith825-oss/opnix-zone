//! LAST WATCH: out of your own eyes: a yard at night, six waves, a rifle and friends.

use super::{TOP, block, n, put, scene};
use oz_lathe::{
    assets::{Form as F, Model, Part, Song, Sound},
    kinds::Kind as K,
    project::{Action, Project},
};

fn models(p: &mut Project) {
    let mut add = |name: &str, m: Model| p.models.insert(name.into(), m);
    add("rifle", Model::of(vec![
        Part::new(F::Block, [0.0, 0.0, 0.0], [0.09, 0.14, 0.62], "#3a4454").of("panel"), Part::new(F::Rod, [0.0, 0.03, -0.52], [0.05, 0.50, 0.05], "#20242c").of("panel").turned(90.0, 0.0, 0.0),
        Part::new(F::Rod, [0.0, 0.03, -0.72], [0.08, 0.12, 0.08], "#20242c").turned(90.0, 0.0, 0.0), Part::new(F::Block, [0.0, -0.16, 0.10], [0.07, 0.22, 0.10], "#7a5230").of("grain").turned(-14.0, 0.0, 0.0),
        Part::new(F::Block, [0.0, -0.17, -0.12], [0.06, 0.22, 0.10], "#2a3040").of("panel").turned(10.0, 0.0, 0.0), Part::new(F::Block, [0.0, -0.04, 0.42], [0.07, 0.16, 0.30], "#7a5230").of("grain"),
        Part::new(F::Rod, [0.0, 0.13, -0.05], [0.07, 0.24, 0.07], "#20242c").of("panel").turned(90.0, 0.0, 0.0), Part::new(F::Block, [0.05, 0.02, -0.18], [0.02, 0.03, 0.22], "#4ad8ff").lit(3.0).both(),
    ]).limb("all", "", [0.0, -0.1, 0.3]).clip("fire", 0.16, false, &[(0.0, "", [0.0, 0.0, 0.0]), (0.03, "", [5.0, 0.0, 0.0]), (0.16, "", [0.0, 0.0, 0.0])]).clip("load", 1.3, false, &[(0.0, "", [0.0, 0.0, 0.0]), (0.3, "", [-38.0, 0.0, 24.0]), (0.95, "", [-34.0, 0.0, 20.0]), (1.3, "", [0.0, 0.0, 0.0])]));
    add("husk", Model::of(vec![
        Part::new(F::Block, [0.0, 1.10, 0.0], [0.46, 0.60, 0.28], "#5a6478").of("corroded"), Part::new(F::Block, [0.0, 1.14, -0.15], [0.20, 0.20, 0.05], "#ff5a2a").lit(3.5),
        Part::new(F::Ball, [0.0, 1.62, -0.02], [0.32, 0.34, 0.32], "#8a94a4").of("corroded"), Part::new(F::Block, [0.0, 1.64, -0.17], [0.22, 0.06, 0.04], "#ff7a3a").lit(5.0),
        Part::new(F::Rod, [0.32, 1.10, 0.0], [0.13, 0.62, 0.13], "#4a5264").of("sheet").both().on("arm_right"), Part::new(F::Cone, [0.32, 0.72, -0.02], [0.14, 0.26, 0.14], "#c0c8d0").turned(180.0, 0.0, 0.0).both().on("arm_right"),
        Part::new(F::Rod, [0.14, 0.42, 0.0], [0.16, 0.80, 0.16], "#4a5264").of("sheet").both().on("leg_right"),
    ]).limb("arm_right", "", [0.32, 1.36, 0.0]).limb("arm_left", "", [-0.32, 1.36, 0.0]).limb("leg_right", "", [0.14, 0.82, 0.0]).limb("leg_left", "", [-0.14, 0.82, 0.0])
        .clip("run", 0.6, true, &[(0.0, "leg_right", [38.0, 0.0, 0.0]), (0.3, "leg_right", [-38.0, 0.0, 0.0]), (0.0, "leg_left", [-38.0, 0.0, 0.0]), (0.3, "leg_left", [38.0, 0.0, 0.0]), (0.0, "arm_right", [70.0, 0.0, 0.0]), (0.3, "arm_right", [95.0, 0.0, 0.0]), (0.0, "arm_left", [95.0, 0.0, 0.0]), (0.3, "arm_left", [70.0, 0.0, 0.0])])
        .clip("claw", 0.45, false, &[(0.0, "arm_right", [80.0, 0.0, 0.0]), (0.15, "arm_right", [165.0, 0.0, 0.0]), (0.28, "arm_right", [30.0, 0.0, 0.0]), (0.0, "arm_left", [80.0, 0.0, 0.0]), (0.18, "arm_left", [165.0, 0.0, 0.0]), (0.32, "arm_left", [30.0, 0.0, 0.0])]));
    add("eye", Model::of(vec![
        Part::new(F::Ball, [0.0, 0.0, 0.0], [0.62, 0.62, 0.62], "#5a5f78").of("panel"), Part::new(F::Ball, [0.0, 0.0, -0.22], [0.34, 0.34, 0.26], "#6ae0ff").lit(4.0), Part::new(F::Ring, [0.0, 0.0, 0.0], [1.0, 0.10, 1.0], "#8a90a8").of("panel").on("ring"),
        Part::new(F::Cone, [0.0, -0.42, 0.0], [0.20, 0.34, 0.20], "#ffb040").lit(2.0).turned(180.0, 0.0, 0.0),
    ]).limb("ring", "", [0.0, 0.0, 0.0]).clip("fly", 2.0, true, &[(0.0, "ring", [12.0, 0.0, 0.0]), (0.5, "ring", [0.0, 90.0, 12.0]), (1.0, "ring", [-12.0, 180.0, 0.0]), (1.5, "ring", [0.0, 270.0, -12.0])]));
    add("ball", Model::of(vec![Part::new(F::Ball, [0.0, 0.0, 0.0], [0.34, 0.34, 0.34], "#6ae0ff").lit(5.0)]));
    add("box", Model::of(vec![Part::new(F::Block, [0.0, 0.25, 0.0], [0.62, 0.5, 0.44], "#e8f0f0").of("panel"), Part::new(F::Block, [0.0, 0.25, -0.23], [0.30, 0.10, 0.03], "#ff3a4a").lit(3.0), Part::new(F::Block, [0.0, 0.25, -0.23], [0.10, 0.30, 0.03], "#ff3a4a").lit(3.0)]));
}

/// The whole project.
pub fn make() -> Project {
    /// Half of the yard, in metres, and how high its walls are.
    const HALF: f32 = 22.0;
    const HIGH: f32 = 5.0;
    let mut p = Project::fresh("LAST WATCH");
    p.about.tagline = "SIX WAVES UNTIL THE MORNING. SHOOT STRAIGHT".into();
    p.about.accent = glam::Vec3::new(0.42, 0.86, 1.0);
    p.about.actions = vec![
        Action::new("fire", "FIRE", "HOLD IT. THE HEAD COUNTS TWICE", &["MOUSE_LEFT", "J"], "right_trigger"),
        Action::new("jump", "JUMP", "OVER THE CRATES", &["SPACE"], "south"),
        Action::new("load", "RELOAD", "IT HAPPENS BY ITSELF WHEN IT IS EMPTY", &["R"], "west"),
        Action::new("run", "RUN", "HOLD IT", &["SHIFT_LEFT"], "left_stick"),
    ];
    models(&mut p);
    for (name, text) in [("guard", include_str!("last_watch/guard.luau")), ("husk", include_str!("last_watch/husk.luau")), ("eye", include_str!("last_watch/eye.luau")), ("ball", include_str!("last_watch/ball.luau")), ("box", include_str!("last_watch/box.luau")), ("waves", include_str!("last_watch/waves.luau"))] {
        p.scripts.insert(name.into(), text.into());
    }
    for name in ["hit", "hurt", "boom", "step", "click", "power", "win", "lose", "land"] {
        p.sounds.insert(name.into(), Sound::preset(name, 8));
    }
    p.sounds.insert("rifle".into(), Sound::of(&[("noise", 1900.0, &[("slide", -90.0), ("hold", 0.01), ("fade", 0.16), ("volume", 1.1), ("grit", 0.3)]), ("sine", 170.0, &[("slide", -150.0), ("hold", 0.01), ("fade", 0.12), ("volume", 1.0)])]).echo(0.25));
    p.sounds.insert("load".into(), Sound::of(&[("noise", 2600.0, &[("fade", 0.05), ("volume", 0.5)]), ("noise", 1500.0, &[("after", 0.5), ("fade", 0.06), ("volume", 0.6)]), ("noise", 3000.0, &[("after", 1.0), ("fade", 0.05), ("volume", 0.7)])]));
    p.sounds.insert("growl".into(), Sound::of(&[("saw", 70.0, &[("slide", 12.0), ("rise", 0.1), ("hold", 0.2), ("fade", 0.4), ("grit", 0.7), ("wobble", 3.0), ("wobble_rate", 19.0), ("volume", 0.5)])]));
    p.sounds.insert("wind".into(), Sound::of(&[("noise", 320.0, &[("rise", 1.6), ("hold", 2.0), ("fade", 2.0), ("volume", 0.3)])]));
    p.songs.insert("watch".into(), Song { arp: [0, 0, 2, 0, 3, 0, 2, 1], arp_voice: "saw".into(), grit: 0.7, pump: true, ..Song::new(116.0, 41, "harmonic", [1, 1, 6, 6, 4, 4, 5, 5], ["1-----5-", "3---2-1-", "6-----5-", "4---3---", "4---6-a-", "c---b-a-", "7---5---", "7-------"], "brass", "factory") });

    p.scenes.insert("guard".into(), scene(n(K::Walker, "Guard").runs("guard").of("players").with("moves", "look").with("speed", 5.5).with("jump", 1.3).with("snap", 14.0), |s| {
        s.add(TOP, n(K::Robot, "Robot"));
        let eye = s.add(TOP, n(K::Camera, "Camera").put(0.0, 1.55, 0.0).with("view", "eyes").with("lift", 1.58).with("wide", 92.0));
        s.add(eye, n(K::Model, "Rifle").put(0.26, -0.25, -0.62).with("model", "rifle").with("shadow", false));
        s.add(eye, n(K::Lamp, "Torch").put(0.3, -0.1, -1.6).with("color", "#cfe8ff").with("power", 300.0).with("reach", 16.0));
        for (name, at, size) in [("Dot", [0.0, 0.0, 0.0], [4.0, 4.0, 0.0]), ("Dash left", [-12.0, 0.0, 0.0], [8.0, 2.0, 0.0]), ("Dash right", [12.0, 0.0, 0.0], [8.0, 2.0, 0.0])] {
            s.add(TOP, n(K::Panel, name).with("anchor", "middle").with("offset", at).with("measure", size).with("color", "#ffffff").with("cover", 0.85).with("round", 1.0));
        }
        s.add(TOP, n(K::Panel, "Plate").with("anchor", "bottom left").with("offset", [22.0, -22.0, 0.0]).with("measure", [250.0, 62.0, 0.0]));
        s.add(TOP, n(K::Label, "Life").with("text", "{health}").with("anchor", "bottom left").with("offset", [40.0, -62.0, 0.0]).with("tall", 30.0).with("loud", true));
        s.add(TOP, n(K::Bar, "Health").with("shows", "health").with("most", 100.0).with("anchor", "bottom left").with("offset", [40.0, -32.0, 0.0]).with("measure", [214.0, 10.0, 0.0]).with("color", "#ff4a4a"));
        s.add(TOP, n(K::Label, "Rounds").with("text", "{rounds}").with("anchor", "bottom right").with("offset", [-34.0, -48.0, 0.0]).with("tall", 46.0).with("color", "#6ae0ff").with("loud", true));
        s.add(TOP, n(K::Label, "Tip").with("text", "{tip}").with("anchor", "bottom").with("offset", [0.0, -120.0, 0.0]).with("tall", 22.0).with("color", "#ffd23c"));
    }));
    p.scenes.insert("husk".into(), scene(n(K::Walker, "Husk").runs("husk").of("foes").with("moves", "script").with("speed", 3.6).with("jump", 0.0).with("wide", 0.38).with("tall", 1.8), |s| {
        s.add(TOP, n(K::Model, "Look").with("model", "husk").with("clip", "run"));
    }));
    p.scenes.insert("eye".into(), scene(n(K::Walker, "Eye").runs("eye").of("foes").with("moves", "fly").with("weight", 0.0).with("speed", 4.0).with("snap", 3.0).with("tall", 0.7).with("wide", 0.34).with("faces", false), |s| {
        s.add(TOP, n(K::Model, "Look").put(0.0, 0.35, 0.0).with("model", "eye").with("clip", "fly"));
        s.add(TOP, n(K::Lamp, "Glow").put(0.0, 0.3, -0.8).with("color", "#6ae0ff").with("power", 140.0).with("reach", 7.0));
    }));
    p.scenes.insert("ball".into(), scene(n(K::Zone, "Ball").runs("ball").with("shape", "ball").with("size", [0.5; 3]).with("walls", true), |s| {
        s.add(TOP, n(K::Model, "Look").with("model", "ball").with("shadow", false));
        s.add(TOP, n(K::Lamp, "Glow").with("color", "#6ae0ff").with("power", 120.0).with("reach", 6.0));
    }));
    p.scenes.insert("box".into(), scene(n(K::Zone, "Box").runs("box").with("size", [1.4, 1.4, 1.4]).with("only", "players"), |s| {
        s.add(TOP, n(K::Model, "Look").with("model", "box"));
        s.add(TOP, n(K::Lamp, "Glow").put(0.0, 1.0, 0.0).with("color", "#ff5a6a").with("power", 120.0).with("reach", 5.0));
    }));
    p.scenes.insert("main".into(), scene(n(K::Group, "Yard").runs("waves"), |s| {
        s.add(TOP, n(K::Sky, "Sky").with("look", "night").with("song", "watch").with("heat", 0.1).with("haze", 75.0).with("fill", 2.2).with("sun_height", 34.0));
        s.add(TOP, block("Ground", [HALF * 2.0, 1.0, HALF * 2.0], "#6a7078", "concrete").put(0.0, -0.5, 0.0));
        for (name, x, z, w, d) in [("North wall", 0.0, -HALF, HALF * 2.0, 1.0), ("South wall", 0.0, HALF, HALF * 2.0, 1.0), ("West wall", -HALF, 0.0, 1.0, HALF * 2.0), ("East wall", HALF, 0.0, 1.0, HALF * 2.0)] {
            s.add(TOP, block(name, [w, HIGH, d], "#8a7a74", "brick").put(x, HIGH * 0.5, z));
        }
        // The house in the middle: a roof on posts, to run around, and steps up to it.
        s.add(TOP, block("Deck", [9.0, 1.2, 7.0], "#7a828c", "concrete").put(0.0, 0.6, -2.0));
        for (i, z) in [2.0, 2.7, 3.4].into_iter().enumerate() {
            s.add(TOP, block("Step", [3.4, 0.9 - i as f32 * 0.3, 0.7], "#6a727c", "concrete").put(0.0, 0.45 - i as f32 * 0.15, z - 0.15));
        }
        for (x, z) in [(-4.0, -5.0), (4.0, -5.0), (-4.0, 1.0), (4.0, 1.0)] {
            s.add(TOP, block("Pillar", [0.5, 3.4, 0.5], "#9a8a80", "brick").put(x, 2.9, z));
        }
        s.add(TOP, block("Roof", [10.0, 0.4, 8.0], "#4a4450", "sheet").put(0.0, 4.8, -2.0));
        s.add(TOP, n(K::Lamp, "Roof lamp").put(0.0, 4.2, -2.0).with("color", "#ffb45a").with("power", 900.0).with("reach", 15.0));
        s.add(TOP, block("Bulb", [0.7, 0.12, 0.7], "#ffd090", "plain").with("glow", 5.0).put(0.0, 4.54, -2.0));
        for (x, z, w, turn) in [(-11.0, -9.0, 2.0, 12.0), (-12.6, -8.2, 1.4, 40.0), (11.0, -12.0, 2.2, -8.0), (13.0, 6.0, 2.0, 30.0), (-10.0, 9.0, 2.4, 5.0), (-14.5, 3.0, 1.6, 60.0), (8.0, 13.0, 2.0, -20.0), (15.5, -3.0, 1.6, 15.0)] {
            s.add(TOP, block("Crate", [w, w * 0.6, w], "#a88458", "planks").put(x, w * 0.3, z).turned(0.0, turn, 0.0));
        }
        for (x, z, ink) in [(-20.8, -14.0, "#ff8a3a"), (20.8, -14.0, "#ff8a3a"), (-20.8, 14.0, "#5a9aff"), (20.8, 14.0, "#5a9aff"), (0.0, -20.8, "#ff8a3a"), (0.0, 20.8, "#5a9aff")] {
            let side = if x == 0.0 { 0.0 } else { 90.0 };
            let l = s.add(TOP, block("Wall light", [1.3, 0.24, 0.24], ink, "plain").with("glow", 5.0).put(x, 3.7, z).turned(0.0, side, 0.0));
            s.add(l, n(K::Lamp, "Shine").put(0.0, -0.4, 0.0).with("color", ink).with("power", 620.0).with("reach", 17.0));
        }
        // Where they come in: holes in the wall, black and smoking.
        for (i, (x, z, turn)) in [(-21.4, -4.0, 90.0), (21.4, 5.0, 90.0), (9.0, -21.4, 0.0), (-9.0, 21.4, 0.0)].into_iter().enumerate() {
            let g = s.add(TOP, n(K::Group, &format!("Gate {}", i + 1)).of("gates").put(x, 0.0, z).turned(0.0, turn, 0.0));
            s.add(g, block("Hole", [2.6, 3.0, 0.3], "#08060a", "plain").put(0.0, 1.5, 0.0));
            s.add(g, block("Lintel", [3.4, 0.5, 0.7], "#6a5a54", "stone").put(0.0, 3.2, 0.0));
            s.add(g, n(K::Sparks, "Smoke").put(0.0, 0.3, 0.0).with("look", "smoke").with("color", "#403848").with("rate", 5.0).with("spread", 1.6));
        }
        s.add(TOP, n(K::Start, "Start").put(0.0, 0.1, 9.0).with("scene", "guard"));
        s.add(TOP, n(K::Sound, "Wind").with("sound", "wind").with("again", 5.0).with("everywhere", true).with("volume", 0.5));
        for (i, (x, z)) in [(-15.0, -15.0), (15.0, 15.0)].into_iter().enumerate() {
            s.add(TOP, put("box", &format!("Box {}", i + 1)).put(x, 0.0, z));
        }
        s.add(TOP, n(K::Label, "Wave").with("text", "{line}").with("anchor", "top").with("offset", [0.0, 34.0, 0.0]).with("tall", 26.0).with("loud", true));
        s.add(TOP, n(K::Label, "Score").with("text", "{score}").with("anchor", "top right").with("offset", [-28.0, 34.0, 0.0]).with("tall", 26.0).with("color", "#ffd23c").with("loud", true));
    }));
    p
}
