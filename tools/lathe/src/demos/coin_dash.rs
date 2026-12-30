//! COIN DASH: islands in the sky, coins, slimes and a flag. The game the tutorial builds.

use super::{TOP, block, n, put, scene};
use oz_lathe::{
    assets::{Form as F, Model, Part, Song, Sound},
    kinds::Kind as K,
    project::{Action, Project},
};

fn models(p: &mut Project) {
    let mut add = |name: &str, m: Model| p.models.insert(name.into(), m);
    add("coin", Model::of(vec![
        Part::new(F::Rod, [0.0, 0.0, 0.0], [0.62, 0.10, 0.62], "#ffc531").turned(90.0, 0.0, 0.0).lit(1.6),
        Part::new(F::Ring, [0.0, 0.0, 0.0], [0.78, 0.15, 0.78], "#ff9d1f").turned(90.0, 0.0, 0.0).lit(1.2),
        Part::new(F::Block, [0.0, 0.0, 0.0], [0.12, 0.30, 0.14], "#ffeaa0").lit(2.4),
    ]).clip("spin", 2.4, true, &[(0.0, "", [0.0, 0.0, 0.0]), (0.8, "", [0.0, 120.0, 0.0]), (1.6, "", [0.0, 240.0, 0.0])]));
    add("slime", Model::of(vec![
        Part::new(F::Ball, [0.0, 0.34, 0.0], [1.05, 0.80, 1.05], "#58d06a"),
        Part::new(F::Ball, [0.0, 0.14, 0.0], [1.30, 0.34, 1.30], "#3fae56"),
        Part::new(F::Ball, [0.21, 0.50, -0.42], [0.22, 0.28, 0.16], "#ffffff").lit(0.9).both(),
        Part::new(F::Ball, [0.21, 0.49, -0.50], [0.10, 0.15, 0.08], "#101418").both(),
        Part::new(F::Cone, [0.0, 0.86, 0.05], [0.24, 0.30, 0.24], "#9df0a0"),
    ]).soft(0.09).clip("idle", 0.7, true, &[(0.0, "", [0.0, 0.0, 0.0]), (0.35, "", [5.0, 0.0, 0.0])]));
    add("tree", Model::of(vec![
        Part::new(F::Rod, [0.0, 0.7, 0.0], [0.42, 1.5, 0.42], "#7a4f30").of("grain").taper(0.7),
        Part::new(F::Ball, [0.0, 2.0, 0.0], [2.0, 1.6, 2.0], "#3f8f4a").of("foliage"),
        Part::new(F::Ball, [0.5, 2.6, 0.2], [1.4, 1.2, 1.4], "#5fae52").of("foliage"),
        Part::new(F::Ball, [-0.45, 2.75, -0.2], [1.1, 1.0, 1.1], "#77c25a").of("foliage"),
    ]));
    add("bush", Model::of(vec![
        Part::new(F::Ball, [0.0, 0.25, 0.0], [1.1, 0.8, 0.9], "#4c9a4b").of("foliage"),
        Part::new(F::Ball, [0.45, 0.2, 0.2], [0.7, 0.6, 0.7], "#69b455").of("foliage"),
        Part::new(F::Ball, [-0.1, 0.62, -0.3], [0.16, 0.16, 0.16], "#ff5a6e").lit(0.5),
        Part::new(F::Ball, [0.35, 0.52, -0.25], [0.14, 0.14, 0.14], "#ff5a6e").lit(0.5),
    ]));
    // The underside of an island: rock that gets thinner on its way down.
    add("root", Model::of(vec![
        Part::new(F::Tower, [0.0, -0.5, 0.0], [1.0, 1.0, 1.0], "#8a6a4a").of("stone").turned(180.0, 0.0, 0.0).taper(0.45),
        Part::new(F::Tower, [0.12, -1.15, -0.06], [0.42, 0.7, 0.42], "#75583f").of("stone").turned(180.0, 0.0, 0.0).taper(0.2),
    ]));
    add("crystal", Model::of(vec![
        Part::new(F::Gem, [0.0, 0.8, 0.0], [0.5, 1.9, 0.5], "#6ad8ff").lit(1.5),
        Part::new(F::Gem, [0.4, 0.45, 0.1], [0.32, 1.1, 0.32], "#4aa8ff").turned(0.0, 0.0, -20.0).lit(1.3),
        Part::new(F::Gem, [-0.32, 0.4, 0.15], [0.28, 0.9, 0.28], "#a48aff").turned(12.0, 0.0, 22.0).lit(1.3),
        Part::new(F::Ball, [0.0, 0.02, 0.0], [1.2, 0.35, 1.0], "#6a5a50").of("stone"),
    ]));
    add("flag", Model::of(vec![
        Part::new(F::Rod, [0.0, 2.0, 0.0], [0.13, 4.0, 0.13], "#e8e8f0").of("panel"),
        Part::new(F::Ball, [0.0, 4.1, 0.0], [0.34, 0.34, 0.34], "#ffc531").lit(2.0),
        Part::new(F::Block, [0.55, 3.45, 0.0], [1.0, 0.75, 0.06], "#ff4a5a").of("fabric").on("cloth"),
        Part::new(F::Block, [1.35, 3.45, 0.0], [0.7, 0.60, 0.06], "#ff7a6a").of("fabric").on("tip"),
        Part::new(F::Rod, [0.0, 0.12, 0.0], [1.3, 0.24, 1.3], "#7a7f8c").of("stone").taper(0.8),
    ]).limb("cloth", "", [0.05, 3.45, 0.0]).limb("tip", "cloth", [1.0, 3.45, 0.0])
        .clip("wave", 1.6, true, &[(0.0, "cloth", [0.0, -14.0, 0.0]), (0.8, "cloth", [0.0, 14.0, 0.0]), (0.0, "tip", [0.0, 24.0, 0.0]), (0.8, "tip", [0.0, -24.0, 0.0])]));
    add("spring", Model::of(vec![
        Part::new(F::Rod, [0.0, 0.10, 0.0], [1.3, 0.2, 1.3], "#4a5060").of("panel"),
        Part::new(F::Ring, [0.0, 0.30, 0.0], [0.8, 0.12, 0.8], "#c0c8d8").of("panel"),
        Part::new(F::Ring, [0.0, 0.42, 0.0], [0.8, 0.12, 0.8], "#c0c8d8").of("panel"),
        Part::new(F::Rod, [0.0, 0.58, 0.0], [1.15, 0.18, 1.15], "#ff5ab0").lit(0.7),
    ]));
}

/// The whole project.
pub fn make() -> Project {
    let mut p = Project::fresh("COIN DASH");
    p.about.tagline = "GRAB EVERY COIN, MIND THE SLIMES, REACH THE FLAG".into();
    p.about.accent = glam::Vec3::new(1.0, 0.77, 0.19);
    p.about.most = 8;
    p.about.actions = vec![
        Action::new("jump", "JUMP", "TWICE IN THE AIR FOR A DOUBLE JUMP. ONTO A SLIME, AND IT IS GONE", &["SPACE", "MOUSE_LEFT"], "south"),
        Action::new("dash", "DASH", "A SHORT RUSH THE WAY YOU GO, OVER GAPS TOO", &["SHIFT_LEFT", "MOUSE_RIGHT"], "west"),
    ];
    models(&mut p);
    for (name, text) in [("hero", include_str!("coin_dash/hero.luau")), ("coin", include_str!("coin_dash/coin.luau")), ("slime", include_str!("coin_dash/slime.luau")), ("spring", include_str!("coin_dash/spring.luau")), ("rules", include_str!("coin_dash/rules.luau"))] {
        p.scripts.insert(name.into(), text.into());
    }
    p.sounds.insert("coin".into(), Sound::preset("coin", 3));
    p.sounds.insert("hurt".into(), Sound::preset("hurt", 1));
    p.sounds.insert("dash".into(), Sound::of(&[("noise", 700.0, &[("slide", 60.0), ("rise", 0.03), ("hold", 0.04), ("fade", 0.22), ("volume", 0.7)])]));
    p.sounds.insert("boing".into(), Sound::of(&[("sine", 190.0, &[("slide", 55.0), ("hold", 0.08), ("fade", 0.3), ("wobble", 1.2), ("wobble_rate", 16.0), ("volume", 0.9)])]));
    p.songs.insert("theme".into(), Song { arp: [0, 2, 4, 2, 3, 2, 4, 2], grit: 0.2, pump: true, ..Song::new(124.0, 50, "major", [1, 5, 6, 4, 1, 5, 4, 5], ["5-5-3-5-", "b---a-7-", "a-a-5-a-", "6---5-4-", "5-5-3-5-", "b---d-b-", "a-6-4-6-", "5-------"], "pluck", "disco") });

    p.scenes.insert("hero".into(), scene(n(K::Walker, "Hero").runs("hero").of("players").with("speed", 7.0).with("jump", 2.4).with("jumps", 2.0), |s| {
        s.add(TOP, n(K::Robot, "Robot"));
        s.add(TOP, n(K::Camera, "Camera").with("view", "behind").with("far", 7.5).with("lift", 1.7));
        let trail = s.add(TOP, n(K::Sparks, "Trail").put(0.0, 0.5, 0.3).with("look", "magic").with("rate", 90.0).with("on", false));
        let _ = trail;
        s.add(TOP, n(K::Label, "Coins").with("text", "{coins}").with("anchor", "top left").with("offset", [74.0, 38.0, 0.0]).with("tall", 34.0).with("color", "#ffd76a").with("loud", true));
        s.add(TOP, n(K::Panel, "Plate").with("anchor", "top left").with("offset", [18.0, 14.0, 0.0]).with("measure", [150.0, 50.0, 0.0]).with("cover", 0.5));
        s.add(TOP, n(K::Label, "Sign").with("text", "O").with("anchor", "top left").with("offset", [36.0, 38.0, 0.0]).with("tall", 30.0).with("color", "#ffc531"));
    }));
    p.scenes.insert("coin".into(), scene(n(K::Zone, "Coin").runs("coin").with("shape", "ball").with("size", [1.3, 1.3, 1.3]).with("only", "players").of("coins"), |s| {
        s.add(TOP, n(K::Model, "Look").with("model", "coin").with("clip", "spin"));
    }));
    p.scenes.insert("slime".into(), scene(n(K::Walker, "Slime").runs("slime").of("slimes").with("moves", "script").with("speed", 2.2).with("tall", 0.9).with("wide", 0.5).with("jump", 0.8), |s| {
        s.add(TOP, n(K::Model, "Look").with("model", "slime"));
        s.add(TOP, n(K::Zone, "Bite").put(0.0, 0.45, 0.0).with("size", [1.3, 0.9, 1.3]).with("only", "players"));
    }));
    p.scenes.insert("spring".into(), scene(n(K::Group, "Spring").runs("spring"), |s| {
        s.add(TOP, n(K::Model, "Look").with("model", "spring"));
        s.add(TOP, n(K::Zone, "Pad").put(0.0, 0.7, 0.0).with("size", [1.2, 0.6, 1.2]).with("only", "players"));
    }));

    // The way: an island is a green block on a root of rock.
    p.scenes.insert("main".into(), scene(n(K::Group, "Sky islands").runs("rules"), |s| {
        s.add(TOP, n(K::Sky, "Sky").with("look", "day").with("song", "theme").with("floor", -14.0).with("sun_height", 38.0).with("sun_turn", 60.0).with("haze", 170.0).with("heat", 0.7));
        s.add(TOP, n(K::Start, "Start").put(0.0, 0.2, 3.0).with("scene", "hero"));
        let island = |s: &mut oz_lathe::scene::Scene, name: &str, at: [f32; 3], wide: f32, long: f32| {
            let top = s.add(TOP, block(name, [wide, 1.0, long], "#69b84a", "ground").put(at[0], at[1] - 0.5, at[2]));
            s.add(top, n(K::Model, "Root").put(0.0, -0.45, 0.0).with("model", "root").sized(wide * 0.98, wide.min(long) * 0.7, long * 0.98));
            top
        };
        let first = island(s, "First island", [0.0, 0.0, 0.0], 13.0, 13.0);
        let second = island(s, "Second island", [0.0, 0.8, -15.0], 9.0, 8.0);
        let third = island(s, "Third island", [13.0, 2.4, -24.0], 10.0, 9.0);
        let high = island(s, "High island", [13.0, 8.0, -42.0], 11.0, 11.0);
        let last = island(s, "Last island", [-9.0, 9.4, -52.0], 13.0, 13.0);
        for (on, x, z, k) in [(first, -5.0, -4.6, 1.0), (first, 5.2, -4.0, 0.8), (first, -5.1, 3.4, 1.2), (second, 3.4, -2.8, 0.9), (third, 3.8, -3.2, 1.1), (high, -4.2, 3.6, 0.9), (high, 4.2, -4.0, 1.2), (last, 5.0, -4.6, 1.2), (last, -5.0, -4.8, 1.0), (last, -5.2, 4.4, 0.8)] {
            s.add(on, n(K::Model, "Tree").put(x, 0.5, z).turned(0.0, x * 50.0, 0.0).sized(k, k, k).with("model", "tree"));
        }
        for (on, x, z) in [(first, 3.0, -5.4), (first, 5.4, 1.5), (second, -3.6, 2.6), (third, -3.8, 3.2), (high, 4.4, 2.0), (last, 3.0, 5.2)] {
            s.add(on, n(K::Model, "Bush").put(x, 0.5, z).turned(0.0, z * 70.0, 0.0).with("model", "bush"));
        }
        for (on, x, z) in [(second, -3.4, -2.8), (high, -4.2, -4.2), (last, 5.2, 3.4)] {
            let c = s.add(on, n(K::Model, "Crystal").put(x, 0.5, z).with("model", "crystal"));
            s.add(c, n(K::Lamp, "Glow").put(0.0, 1.2, 0.0).with("color", "#6ac8ff").with("power", 240.0).with("reach", 9.0));
        }
        // Stones to step on, and what moves.
        for (i, at) in [[0.0, 0.1, -8.4], [-2.4, 0.5, -10.0]].into_iter().enumerate() {
            s.add(TOP, block(&format!("Stone {}", i + 1), [2.0, 0.6, 2.0], "#c9b79a", "stone").put(at[0], at[1] - 0.3, at[2]));
        }
        s.add(TOP, n(K::Mover, "Ferry").put(4.6, 1.4, -17.0).with("size", [3.0, 0.5, 3.0]).with("color", "#ffb347").with("surface", "planks").with("path", vec![glam::Vec3::ZERO, glam::Vec3::new(3.6, 0.8, -4.0)]).with("speed", 2.4).with("rest", 0.7));
        s.add(TOP, n(K::Mover, "Lift").put(13.0, 2.2, -31.0).with("size", [3.4, 0.5, 3.4]).with("color", "#ff7a9a").with("surface", "planks").with("path", vec![glam::Vec3::ZERO, glam::Vec3::new(0.0, 5.6, -3.0)]).with("speed", 2.6).with("rest", 1.0));
        s.add(TOP, n(K::Mover, "Wheel").put(2.4, 8.6, -47.0).with("size", [6.5, 0.4, 1.6]).with("color", "#8fd6ff").with("surface", "planks").with("path", vec![glam::Vec3::ZERO]).with("spin", [0.0, 38.0, 0.0]));
        s.add(TOP, put("spring", "Spring").put(-3.6, 0.0, 0.5));
        // Coins: along the way, high over the spring, over the gaps.
        let coins = s.add(TOP, n(K::Group, "Coins"));
        let mut coin = |x: f32, y: f32, z: f32| { s.add(coins, put("coin", "Coin").put(x, y, z)); };
        for i in 0..5 { coin(0.0, 0.9, 0.5 - i as f32 * 1.4); }
        for i in 0..4 { coin(-3.6, 3.6 + i as f32 * 1.2, 0.5); }
        coin(0.0, 1.6, -8.4);
        coin(-2.4, 2.0, -10.0);
        for i in 0..6 { let a = i as f32 / 6.0 * std::f32::consts::TAU; coin(a.cos() * 2.4, 1.7, -15.0 + a.sin() * 2.2); }
        for i in 0..3 { coin(6.4, 3.2 + i as f32 * 0.1, -18.8 - i as f32 * 1.2); }
        for i in 0..6 { let a = i as f32 / 6.0 * std::f32::consts::TAU; coin(13.0 + a.cos() * 2.6, 3.3, -24.0 + a.sin() * 2.4); }
        for i in 0..4 { coin(13.0, 4.6 + i as f32 * 1.3, -32.0 - i as f32 * 0.6); }
        for i in 0..5 { coin(9.0 + i as f32 * 2.0, 8.9, -42.0 + (i % 2) as f32 * 1.6); }
        for i in 0..5 { coin(5.0 - i as f32 * 1.4, 9.8, -47.0); }
        for i in 0..8 { let a = i as f32 / 8.0 * std::f32::consts::TAU; coin(-9.0 + a.cos() * 3.4, 10.3, -52.0 + a.sin() * 3.4); }
        for (x, y, z, far) in [(1.5, 0.9, -16.0, 2.6), (13.5, 2.5, -23.0, 3.0), (11.0, 8.1, -43.0, 3.2), (16.0, 8.1, -40.0, 3.0), (-7.0, 9.5, -49.0, 3.5)] {
            s.add(TOP, put("slime", "Slime").put(x, y, z).var("roams", far));
        }
        let goal = s.add(TOP, n(K::Zone, "Goal").put(-9.0, 10.9, -54.0).with("size", [2.4, 3.0, 2.4]).with("only", "players"));
        s.add(goal, n(K::Model, "Flag").put(0.0, -1.5, 0.0).with("model", "flag").with("clip", "wave"));
        s.add(goal, n(K::Lamp, "Light").put(0.0, 2.6, 0.0).with("color", "#ffd27a").with("power", 300.0));
        s.add(goal, n(K::Sparks, "Sparkle").with("look", "magic").with("color", "#ffd27a").with("spread", 2.0).with("rate", 24.0));
        s.add(TOP, n(K::Label, "Clock").with("text", "{clock}").with("anchor", "top").with("offset", [0.0, 34.0, 0.0]).with("tall", 30.0).with("loud", true));
        s.add(TOP, n(K::Label, "Left").with("text", "{left} COINS LEFT").with("anchor", "top right").with("offset", [-24.0, 34.0, 0.0]).with("tall", 22.0).with("color", "#ffd76a"));
        // Far off, more islands: nobody goes there, but the sky is not empty.
        for (x, y, z, w) in [(-40.0, -6.0, -30.0, 16.0), (52.0, 4.0, -48.0, 20.0), (-46.0, 10.0, -84.0, 24.0), (30.0, 14.0, -92.0, 18.0), (34.0, -9.0, 10.0, 14.0), (-34.0, -3.0, 24.0, 13.0)] {
            let far = island(s, "Far island", [x, y, z], w, w * 0.8);
            s.add(far, n(K::Model, "Tree").put(w * 0.2, 0.5, 0.0).sized(2.0, 2.0, 2.0).with("model", "tree"));
            s.add(far, n(K::Model, "Tree").put(-w * 0.25, 0.5, w * 0.1).sized(1.6, 1.6, 1.6).with("model", "tree"));
        }
    }));
    p
}
