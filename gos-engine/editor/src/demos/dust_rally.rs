//! DUST RALLY: three laps round a mesa against drivers of the engine's own, or friends. The road
//! is a list of points: the land grows round it, and the drivers follow it.

use super::{TOP, block, n, scene};
use glam::Vec3;
use gos_core::{
    assets::{Form as F, Model, Part, Song, Sound},
    kinds::Kind as K,
    project::{Action, Project},
};

fn models(p: &mut Project) {
    let mut add = |name: &str, m: Model| p.models.insert(name.into(), m);
    let wheel = |x: f32, z: f32, limb: &str| [Part::new(F::Rod, [x, 0.36, z], [0.72, 0.34, 0.72], "#1c1e24").turned(0.0, 0.0, 90.0).on(limb), Part::new(F::Block, [x * 1.16, 0.36, z], [0.06, 0.44, 0.12], "#c8ccd4").on(limb)];
    let mut parts = vec![
        // (White here is painted in the driver's color.)
        Part::new(F::Block, [0.0, 0.58, 0.05], [1.30, 0.34, 2.70], "#ffffff").of("enamel"), Part::new(F::Wedge, [0.0, 0.88, -0.78], [1.10, 0.26, 0.80], "#ffffff").of("enamel"),
        Part::new(F::Block, [0.0, 0.98, 0.34], [1.02, 0.50, 1.10], "#24303c").of("panel"), Part::new(F::Block, [0.0, 1.25, 0.36], [0.96, 0.10, 0.96], "#ffffff").of("enamel"),
        Part::new(F::Block, [0.0, 1.08, 1.34], [1.40, 0.08, 0.34], "#ffffff").of("enamel"), Part::new(F::Block, [0.46, 0.92, 1.32], [0.08, 0.30, 0.20], "#30343c").both(),
        Part::new(F::Ball, [0.44, 0.64, -1.32], [0.26, 0.20, 0.12], "#fff0c0").lit(4.0).both(), Part::new(F::Block, [0.46, 0.64, 1.41], [0.28, 0.12, 0.05], "#ff2a2a").lit(3.0).both(), Part::new(F::Block, [0.0, 0.42, -1.36], [1.36, 0.16, 0.16], "#30343c"),
    ];
    for (x, z, limb) in [(0.70, -0.86, "fr"), (-0.70, -0.86, "fl"), (0.70, 0.92, "br"), (-0.70, 0.92, "bl")] {
        parts.extend(wheel(x, z, limb));
    }
    let mut car = Model::of(parts);
    let mut keys = Vec::new();
    for (limb, x, z) in [("fr", 0.7, -0.86), ("fl", -0.7, -0.86), ("br", 0.7, 0.92), ("bl", -0.7, 0.92)] {
        car = car.limb(limb, "", [x, 0.36, z]);
        keys.extend([(0.0, limb, [0.0, 0.0, 0.0]), (0.1, limb, [-120.0, 0.0, 0.0]), (0.2, limb, [-240.0, 0.0, 0.0])]);
    }
    add("car", car.clip("roll", 0.3, true, &keys));
    add("cactus", Model::of(vec![
        Part::new(F::Rod, [0.0, 1.1, 0.0], [0.44, 2.3, 0.44], "#5a8a4a").of("foliage"), Part::new(F::Ball, [0.0, 2.25, 0.0], [0.44, 0.44, 0.44], "#5a8a4a").of("foliage"), Part::new(F::Rod, [0.46, 1.1, 0.0], [0.26, 0.6, 0.26], "#5a8a4a").of("foliage").turned(0.0, 0.0, 90.0),
        Part::new(F::Rod, [0.70, 1.45, 0.0], [0.26, 0.8, 0.26], "#5a8a4a").of("foliage"), Part::new(F::Rod, [-0.52, 1.45, 0.0], [0.24, 0.7, 0.24], "#5a8a4a").of("foliage"), Part::new(F::Ball, [0.0, 2.5, 0.0], [0.2, 0.2, 0.2], "#ff6a8a").lit(0.6),
    ]));
    add("rock", Model::of(vec![Part::new(F::Ball, [0.0, 0.5, 0.0], [2.2, 1.7, 1.9], "#a8644a").of("stone"), Part::new(F::Ball, [0.9, 0.3, 0.5], [1.2, 1.0, 1.2], "#94563e").of("stone")]));
    add("mesa", Model::of(vec![Part::new(F::Tower, [0.0, 0.5, 0.0], [1.0, 1.0, 1.0], "#b86a48").of("sandstone").taper(0.72), Part::new(F::Tower, [0.0, 1.0, 0.0], [0.74, 0.06, 0.74], "#d88a5a").of("sandstone").taper(0.96)]));
    add("dash", Model::of(vec![Part::new(F::Block, [0.0, 0.0, 0.0], [0.24, 0.05, 1.7], "#ffd88a").lit(0.5)]));
    add("arrow", Model::of(vec![Part::new(F::Rod, [0.0, 0.7, 0.0], [0.12, 1.4, 0.12], "#e8e8e8"), Part::new(F::Block, [0.0, 1.6, 0.0], [1.5, 0.7, 0.10], "#ff4a3a").of("panel"), Part::new(F::Block, [0.0, 1.6, -0.06], [0.9, 0.16, 0.04], "#ffffff").lit(1.2)]));
}

/// The road, once round: x, height, z.
const ROAD: &[[f32; 3]] = &[
    [0.0, 1.0, 40.0], [-26.0, 1.0, 41.0], [-48.0, 1.5, 34.0], [-60.0, 3.0, 16.0], [-56.0, 5.0, -6.0], [-38.0, 6.0, -16.0], [-22.0, 5.0, -8.0], [-10.0, 3.5, 6.0], [6.0, 3.0, 4.0], [12.0, 3.5, -14.0], [2.0, 5.0, -34.0], [14.0, 6.0, -52.0], [38.0, 5.0, -54.0], [56.0, 3.5, -38.0], [50.0, 2.5, -16.0], [58.0, 2.0, 6.0], [50.0, 1.0, 28.0], [28.0, 1.0, 39.0],
];

/// The same with a soft way between the points.
fn road() -> Vec<Vec3> {
    let p = |i: usize| Vec3::from(ROAD[i % ROAD.len()]);
    /// Pieces from one point to the next.
    const FINE: usize = 6;
    (0..ROAD.len() * FINE).map(|k| {
        let (i, t) = (k / FINE + ROAD.len(), (k % FINE) as f32 / FINE as f32);
        let (a, b, c, d) = (p(i - 1), p(i), p(i + 1), p(i + 2));
        0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t)
    }).collect()
}

/// The whole project.
pub fn make() -> Project {
    const ROAD_WIDE: f32 = 9.0;
    let mut p = Project::fresh("DUST RALLY");
    p.about.tagline = "THREE LAPS ROUND THE MESA".into();
    p.about.accent = Vec3::new(1.0, 0.45, 0.24);
    p.about.most = 6;
    p.about.actions = vec![Action::new("boost", "BOOST", "WHILE THE BAR LASTS. IT FILLS BY ITSELF", &["SPACE", "SHIFT_LEFT", "MOUSE_LEFT"], "south"), Action::new("back", "BACK ON THE ROAD", "WHEN YOU ARE STUCK", &["R"], "north")];
    models(&mut p);
    let way = road();
    let list = way.iter().map(|v| format!("    vec({:.2}, {:.2}, {:.2}),\n", v.x, v.y, v.z)).collect::<String>();
    p.scripts.insert("track".into(), format!("--- The road, once round, for whoever wants to follow it.\nroad = {{\n{list}}}\nwide = {ROAD_WIDE}\n--- The number of the nearest place on the road, looked for from the last one on, and how far off it is.\nfunction near(at, last)\n    local best, far = last, 1e9\n    for i = last - 4, last + 8 do\n        local k = (i - 1) % #road + 1\n        local d = (road[k] - at):flat():length()\n        if d < far then best, far = k, d end\n    end\n    return best, far\nend\n"));
    for (name, text) in [("car", include_str!("dust_rally/car.luau")), ("race", include_str!("dust_rally/race.luau"))] {
        p.scripts.insert(name.into(), text.into());
    }
    for name in ["hit", "power", "win", "lose", "click", "land"] {
        p.sounds.insert(name.into(), Sound::preset(name, 9));
    }
    p.sounds.insert("motor".into(), Sound::of(&[("saw", 62.0, &[("rise", 0.02), ("hold", 0.12), ("fade", 0.06), ("grit", 0.5), ("volume", 0.45)]), ("square", 93.0, &[("rise", 0.02), ("hold", 0.12), ("fade", 0.06), ("volume", 0.25)])]));
    p.sounds.insert("boost".into(), Sound::of(&[("noise", 500.0, &[("slide", 40.0), ("rise", 0.05), ("hold", 0.2), ("fade", 0.4), ("volume", 0.9)])]));
    p.songs.insert("rally".into(), Song { arp: [0, 2, 3, 4, 3, 2, 1, 2], arp_voice: "saw".into(), grit: 0.6, pump: true, ..Song::new(142.0, 45, "mixo", [1, 1, 7, 7, 4, 4, 1, 5], ["1-3-5-5-", "6-5-3---", "7-7-b-a-", "7-6-4---", "4-6-a-a-", "b-a-6---", "5-5-a-5-", "2---5---"], "brass", "drums") });
    let car = |name: &str, driver: &str| n(K::Walker, name).runs("car").of("cars").var("driver", driver).with("moves", if driver == "player" { "drive" } else { "script" }).with("speed", 21.0).with("snap", if driver == "player" { 7.0 } else { 3.0 }).with("jump", 0.0).with("tall", 1.2).with("wide", 0.95).with("step", 0.5).with("faces", driver != "player");
    p.scenes.insert("car".into(), scene(car("Car", "player").of("players"), |s| {
        s.add(TOP, n(K::Model, "Look").with("model", "car").with("clip", "roll").with("pace", 0.0));
        s.add(TOP, n(K::Sparks, "Dust").put(0.0, 0.2, 1.3).with("look", "dust").with("color", "#e0b088").with("rate", 40.0).with("spread", 1.0).with("on", false));
        s.add(TOP, n(K::Sparks, "Flame").put(0.0, 0.5, 1.6).with("look", "fire").with("rate", 90.0).with("on", false));
        s.add(TOP, n(K::Camera, "Camera").with("view", "behind").with("far", 7.2).with("lift", 2.0).with("wide", 88.0).with("soft", 0.08));
        s.add(TOP, n(K::Label, "Place").with("text", "{place}").with("anchor", "top left").with("offset", [30.0, 44.0, 0.0]).with("tall", 52.0).with("loud", true).with("color", "#ffd23c"));
        s.add(TOP, n(K::Label, "Lap").with("text", "LAP {lap} / {laps}").with("anchor", "top right").with("offset", [-30.0, 34.0, 0.0]).with("tall", 28.0).with("loud", true));
        s.add(TOP, n(K::Label, "Speed").with("text", "{shown_speed} KM/H").with("anchor", "bottom right").with("offset", [-30.0, -56.0, 0.0]).with("tall", 30.0).with("loud", true));
        s.add(TOP, n(K::Bar, "Boost").with("shows", "fuel").with("anchor", "bottom right").with("offset", [-30.0, -30.0, 0.0]).with("measure", [240.0, 12.0, 0.0]).with("color", "#ff8a2a"));
        s.add(TOP, n(K::Label, "Tip").with("text", "{tip}").with("anchor", "bottom").with("offset", [0.0, -110.0, 0.0]).with("tall", 26.0).with("color", "#ffd23c"));
    }));
    p.scenes.insert("rival".into(), scene(car("Rival", "engine"), |s| {
        s.add(TOP, n(K::Model, "Look").with("model", "car").with("clip", "roll").with("pace", 0.0));
        s.add(TOP, n(K::Sparks, "Dust").put(0.0, 0.2, 1.3).with("look", "dust").with("color", "#e0b088").with("rate", 24.0).with("spread", 1.0).with("on", false));
    }));
    p.scenes.insert("main".into(), scene(n(K::Group, "Rally").runs("race"), |s| {
        s.add(TOP, n(K::Sky, "Sky").with("look", "day").with("song", "rally").with("haze", 260.0).with("sun_height", 38.0).with("sun_turn", 60.0).with("fill", 1.2).with("heat", 0.5));
        let mut closed = way.clone();
        closed.push(way[0]);
        s.add(TOP, n(K::Land, "Desert").with("wide", 220.0).with("high", 13.0).with("apart", 38.0).with("flat", 0.0).with("seed", 21.0).with("low", "#c87a50").with("top", "#e8a870").with("surface", "sand").with("road", closed).with("road_wide", ROAD_WIDE).with("road_color", "#24222a"));
        for (i, (x, z, w, h)) in [(-32.0, 12.0, 20.0, 24.0), (30.0, -22.0, 22.0, 30.0), (26.0, 16.0, 16.0, 20.0), (-20.0, -46.0, 26.0, 34.0), (-86.0, -30.0, 34.0, 44.0), (84.0, -60.0, 36.0, 40.0), (-80.0, 62.0, 30.0, 32.0), (10.0, 82.0, 46.0, 38.0), (88.0, 40.0, 30.0, 36.0)].into_iter().enumerate() {
            s.add(TOP, n(K::Model, &format!("Mesa {}", i + 1)).with("model", "mesa").put(x, -2.0, z).turned(0.0, x * 7.0, 0.0).sized(w, h, w));
        }
        // Beside the road: arrows where it turns, cacti and rocks elsewhere.
        for (i, at) in way.iter().enumerate() {
            let (before, after) = (way[(i + way.len() - 3) % way.len()], way[(i + 3) % way.len()]);
            let (a, b) = ((*at - before).normalize(), (after - *at).normalize());
            let right = Vec3::new(-(a + b).z, 0.0, (a + b).x).normalize();
            let bend = a.cross(b).y;
            if bend.abs() > 0.30 && i % 2 == 0 {
                let out = *at + right * bend.signum() * (ROAD_WIDE * 0.5 + 2.4);
                s.add(TOP, n(K::Model, "Arrow").with("model", "arrow").put(out.x, at.y, out.z).turned(0.0, (-(a + b).x).atan2(-(a + b).z).to_degrees() + 180.0, 0.0));
            } else if i % 3 == 0 {
                let out = *at + right * if i % 2 == 0 { 1.0 } else { -1.0 } * (ROAD_WIDE * 0.5 + 4.0 + (i % 5) as f32);
                s.add(TOP, n(K::Model, "Plant").runs("sits").with("model", if i % 9 == 0 { "rock" } else { "cactus" }).put(out.x, at.y, out.z).turned(0.0, i as f32 * 70.0, 0.0));
            }
        }
        for (i, at) in way.iter().enumerate().step_by(2) {
            let ahead = way[(i + 1) % way.len()] - *at;
            s.add(TOP, n(K::Model, "Dash").runs("sits").var("lift", 0.03).with("model", "dash").with("shadow", false).put(at.x, at.y + 0.03, at.z).turned((ahead.y / ahead.length()).asin().to_degrees(), (-ahead.x).atan2(-ahead.z).to_degrees(), 0.0));
        }
        let gate = s.add(TOP, n(K::Group, "Finish").put(way[0].x, way[0].y, way[0].z));
        for x in [-6.0, 6.0] {
            s.add(gate, block("Post", [0.5, 6.0, 0.5], "#e8e8e8", "panel").put(0.0, 3.0, x));
        }
        for i in 0..12 {
            s.add(gate, block("Square", [0.3, 1.0, 1.0], if i % 2 == 0 { "#f4f4f4" } else { "#16181c" }, "panel").put(0.0, 5.6, i as f32 - 5.5));
        }
        s.add(gate, n(K::Lamp, "Light").put(0.0, 4.6, 0.0).with("color", "#ffe0b0").with("power", 700.0).with("reach", 16.0));
        s.add(TOP, n(K::Start, "Start").put(way[way.len() - 5].x, way[0].y + 0.2, way[way.len() - 5].z).turned(0.0, 90.0, 0.0).with("scene", "car").with("apart", 3.0));
        s.add(TOP, n(K::Label, "Go").with("text", "{big}").with("anchor", "middle").with("offset", [0.0, -90.0, 0.0]).with("tall", 90.0).with("loud", true).with("color", "#ffd23c"));
    }));
    p.scripts.insert("sits".into(), "--- Stands on the ground, however high that is here.\nlocal lift = export(\"lift\", -0.1, \"How far above it.\", -1, 1)\nfunction start()\n    local y = world.ground(self.at + vec(0, 30, 0))\n    if y then self.at = vec(self.at.x, y + lift, self.at.z) end\nend\n".into());
    p
}
