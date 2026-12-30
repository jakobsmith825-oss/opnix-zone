//! MOONBOXES: a puzzle on cells: push each crate onto a moon. No physics at all; the levels are
//! letters in a script, and any step can be taken back.

use super::{TOP, n, scene};
use oz_lathe::{
    assets::{Form as F, Model, Part, Song, Sound},
    kinds::Kind as K,
    project::{Action, Project},
};

fn models(p: &mut Project) {
    let mut add = |name: &str, m: Model| p.models.insert(name.into(), m);
    add("floor", Model::of(vec![Part::new(F::Block, [0.0, -0.1, 0.0], [0.96, 0.2, 0.96], "#46507a").of("stone")]));
    add("wall", Model::of(vec![Part::new(F::Block, [0.0, 0.35, 0.0], [1.0, 1.1, 1.0], "#6a74a8").of("brick"), Part::new(F::Block, [0.0, 0.93, 0.0], [1.06, 0.12, 1.06], "#8a94c8").of("stone")]));
    add("moon", Model::of(vec![Part::new(F::Ring, [0.0, 0.03, 0.0], [0.72, 0.08, 0.72], "#ffe9a0").lit(2.4), Part::new(F::Rod, [0.0, 0.01, 0.0], [0.30, 0.03, 0.30], "#ffe9a0").lit(1.6)]));
    add("crate", Model::of(vec![
        Part::new(F::Block, [0.0, 0.42, 0.0], [0.80, 0.80, 0.80], "#c08a54").of("planks"), Part::new(F::Block, [0.38, 0.42, 0.38], [0.12, 0.86, 0.12], "#7a5230").of("grain").both(), Part::new(F::Block, [0.38, 0.42, -0.38], [0.12, 0.86, 0.12], "#7a5230").of("grain").both(),
        Part::new(F::Ring, [0.0, 0.84, 0.0], [0.46, 0.06, 0.46], "#ffe9a0").lit(0.6),
    ]));
    add("cat", Model::of(vec![
        Part::new(F::Ball, [0.0, 0.32, 0.08], [0.46, 0.44, 0.60], "#e8e4f0"), Part::new(F::Ball, [0.0, 0.68, -0.14], [0.48, 0.42, 0.42], "#f4f0fa"), Part::new(F::Cone, [0.15, 0.92, -0.12], [0.16, 0.22, 0.12], "#f4f0fa").both(),
        Part::new(F::Ball, [0.11, 0.70, -0.33], [0.09, 0.12, 0.06], "#3ac8a0").lit(1.6).both(), Part::new(F::Ball, [0.0, 0.62, -0.36], [0.06, 0.05, 0.05], "#ff8aa0"),
        Part::new(F::Rod, [0.13, 0.12, -0.12], [0.12, 0.26, 0.12], "#e8e4f0").both(), Part::new(F::Rod, [0.13, 0.12, 0.24], [0.12, 0.26, 0.12], "#e8e4f0").both(), Part::new(F::Rod, [0.0, 0.56, 0.46], [0.09, 0.56, 0.09], "#c8c0d8").turned(24.0, 0.0, 0.0).on("tail"),
        Part::new(F::Ring, [0.0, 0.50, -0.06], [0.36, 0.07, 0.36], "#e0406a"),
    ]).limb("tail", "", [0.0, 0.34, 0.36]).clip("idle", 1.8, true, &[(0.0, "tail", [0.0, 0.0, 16.0]), (0.9, "tail", [0.0, 0.0, -16.0])]));
}

/// The whole project.
pub fn make() -> Project {
    let mut p = Project::fresh("MOONBOXES");
    p.about.tagline = "A CAT, SOME CRATES, AND A MOON FOR EACH".into();
    p.about.accent = glam::Vec3::new(1.0, 0.91, 0.62);
    p.about.most = 1;
    p.about.actions = vec![Action::new("back", "TAKE BACK", "ONE STEP, AS OFTEN AS YOU LIKE", &["Z", "BACKSPACE", "MOUSE_RIGHT"], "west"), Action::new("again", "START OVER", "THIS LEVEL, FROM ITS BEGINNING", &["R"], "north")];
    models(&mut p);
    p.scripts.insert("board".into(), include_str!("moonboxes/board.luau").into());
    for name in ["step", "power", "win", "click"] {
        p.sounds.insert(name.into(), Sound::preset(name, 4));
    }
    p.sounds.insert("shove".into(), Sound::of(&[("noise", 420.0, &[("rise", 0.02), ("hold", 0.08), ("fade", 0.10), ("volume", 0.7)])]));
    p.sounds.insert("moon".into(), Sound::of(&[("bell", 660.0, &[("fade", 0.7), ("volume", 0.5)]), ("bell", 990.0, &[("after", 0.07), ("fade", 0.7), ("volume", 0.4)])]).echo(0.4));
    p.songs.insert("moon".into(), Song { arp: [0, 2, 4, 2, 3, 2, 4, 5], arp_voice: "bell".into(), grit: 0.0, pump: false, pad: "glass".into(), ..Song::new(84.0, 53, "lydian", [1, 1, 2, 2, 6, 6, 5, 5], ["5---7---", "a---7-5-", "4---6---", "b-------", "a---c---", "b---a-6-", "7-------", "5-------"], "flute", "soft") });
    // The one who plays is only a pair of hands here: the board moves the cat.
    p.scenes.insert("hands".into(), scene(n(K::Group, "Hands"), |_| {}));
    for (id, model) in [("floor", "floor"), ("wall", "wall"), ("moon", "moon"), ("crate", "crate"), ("cat", "cat")] {
        p.scenes.insert(id.into(), scene(n(K::Model, id).with("model", model), |s| {
            match id {
                "moon" => { s.add(TOP, n(K::Lamp, "Shine").put(0.0, 0.5, 0.0).with("color", "#ffe9a0").with("power", 50.0).with("reach", 4.0)); }
                "cat" => { s.add(TOP, n(K::Lamp, "Light").put(0.0, 1.8, 0.2).with("color", "#ffd8b0").with("power", 200.0).with("reach", 7.0)); }
                _ => {}
            }
        }));
    }
    p.scenes.insert("main".into(), scene(n(K::Group, "Board").runs("board"), |s| {
        s.add(TOP, n(K::Sky, "Sky").with("look", "night").with("song", "moon").with("heat", 0.4).with("haze", 300.0).with("sun", 1.6).with("fill", 1.3).with("sun_height", 52.0).with("sun_turn", 40.0));
        s.add(TOP, n(K::Start, "Start").with("scene", "hands"));
        s.add(TOP, n(K::Group, "Pieces"));
        s.add(TOP, n(K::Camera, "Camera").put(0.0, 11.0, 7.0).turned(-58.0, 0.0, 0.0).with("wide", 58.0));
        s.add(TOP, n(K::Sparks, "Stars").put(0.0, -4.0, 0.0).with("look", "magic").with("color", "#8a9aff").with("rate", 14.0).with("spread", 18.0));
        s.add(TOP, n(K::Label, "Level").with("text", "{title}").with("anchor", "top").with("offset", [0.0, 34.0, 0.0]).with("tall", 28.0).with("loud", true).with("color", "#ffe9a0"));
        s.add(TOP, n(K::Label, "Steps").with("text", "{steps} STEPS").with("anchor", "top right").with("offset", [-28.0, 34.0, 0.0]).with("tall", 22.0));
        s.add(TOP, n(K::Label, "Keys").with("text", "[back] TAKE BACK    [again] START OVER").with("anchor", "bottom").with("offset", [0.0, -34.0, 0.0]).with("tall", 20.0));
    }));
    p
}
