//! EMBERHOP: a cave from the side, drawn in pixels: jump, stomp, light the lanterns, find the door.
//! Its levels are written as letters below; the desk paints the same thing by hand.

use super::{TOP, n, put, scene};
use gos_core::{
    assets::{Lay, Song, Sound, Sprite, Tile, Tiles},
    kinds::Kind as K,
    project::{Action, Project},
    scene::{Node, Scene},
    value::Cell,
};

/// `#` earth, `B` brick, `=` a plank to jump through, `~` lava, `^` spikes, `o` ember, `b` beetle,
/// `L` lantern, `S` start, `D` door, `-` a platform that goes to the right and back, `|` one that goes up.
const LEVELS: &[(&str, &str, &[&str])] = &[
    ("The mouth", "day", &[
        "................................................................................",
        "................................................................................",
        "................................................................................",
        "..............................o.o...............................................",
        "............................ooooo............................o..................",
        "............................=====......................ooo...o..................",
        "................o.o...................................=====..o......oo..........",
        "...........o...ooooo.....BBB.................o..............###.................",
        ".........ooo...=====.....................o..ooo..o.........####.........D.......",
        ".S.....o.....................b........L.....................####..b..o..........",
        "###############...############################~~~###########################....",
        "###############...############################~~~###############################",
        "###############~~~############################~~~###############################",
    ]),
    ("The deep", "night", &[
        "..........................................................................................",
        "..........................................................................................",
        "............................................o.o.o.........................................",
        "...........................................ooooooo........................................",
        "............................................=====.....................o.o.................",
        ".............................o.o.....................................ooooo................",
        "...............o............=====...................BB...............=====................",
        ".............ooooo.................o...............BBBB.....oo................o............",
        "..............===................#####............BBBBBB...............................D..",
        ".S......o..............b.......#######....L..b.............b.......b....L.....b..b........",
        "############~~############^^################################..####^^#######...############",
        "############~~#############################################...#############...############",
        "############~~#############################################~~~#############~~~############",
    ]),
];

fn sprites(p: &mut Project) {
    // A small flame with feet. Two pictures of it standing, four running, one in the air.
    let head = ["......5.....", ".....55.....", "....5665..5.", "...566665.5.", "..56666665..", "..5677776 5.", "..5607706 5.", "..56777765..", "...566665..."];
    let with = |feet: [&str; 2]| -> Vec<String> { head.iter().map(|r| r.replace(' ', ".")).chain(feet.iter().map(|f| f.to_string())).collect() };
    let calm: Vec<String> = with(["...55..55...", "...d....d..."]);
    let mut low = with(["...55..55...", "...d....d..."]);
    low[0] = ".....5......".into();
    let frames = vec![calm, low, with(["...55.55....", "..d....d...."]), with(["....555.....", "....d.d....."]), with(["...55.55....", "...d...d...."]), with(["....555.....", ".....dd....."]), with(["..55...55...", ".d.......d.."])];
    /// The inks everybody has, but for the seventh: the heart of a flame instead of green.
    const FLAME: [&str; 14] = ["#0c0c14", "#3a3a4c", "#8a90a0", "#f4f4f0", "#e0343c", "#ff7a2a", "#ffc23c", "#fff2b8", "#1f7a4a", "#3ac8e8", "#3a62e0", "#7a3ac8", "#ff7ac0", "#8a5230"];
    let mut s = Sprite { frames, ..Sprite::default() }.inks(&FLAME);
    s = s.reel("idle", 0, 1, 3.0).reel("run", 2, 5, 14.0).reel("air", 6, 6, 1.0);
    p.sprites.insert("ember".into(), s);
    p.sprites.insert("beetle".into(), Sprite::draw(&[
        &["............", "............", "...bbbbbb...", "..bbccbbbb..", ".bbccbbbbbb.", ".bbcbbbbbbb.", ".bbbbbbbb303", "bbbbbbbbb333", ".0.0..0.0...", ".0..0.0..0.."],
        &["............", "............", "...bbbbbb...", "..bbccbbbb..", ".bbccbbbbbb.", ".bbcbbbbbbb.", ".bbbbbbbb303", "bbbbbbbbb333", "..0.0.0.0...", ".0..0..0.0.."],
        &["............", "............", "............", "............", "............", "............", "............", "............", ".bbccbbbbbb.", "bbbbbbbb3333"],
    ]).reel("walk", 0, 1, 7.0).reel("flat", 2, 2, 1.0));
    p.sprites.insert("spark".into(), Sprite::draw(&[
        &["..5..", ".565.", "56765", ".565.", "..5.."],
        &[".....", ".555.", ".575.", ".555.", "....."],
    ])
        .inks(&FLAME).reel("glow", 0, 1, 5.0));
    p.sprites.insert("door".into(), Sprite::draw(&[&[
        "....222222....", "..2211111122..", ".221666666122.", ".216677776612.", "22167777776122", "21667777776612", "21667777776612", "21667777776612", "21667777776612", "21667777776612", "21667777776612", "21667777776612", "21667777776612", "21667777776612", "22222222222222",
    ]]).inks(&FLAME));
    p.sprites.insert("lantern".into(), Sprite::draw(&[
        &["..111..", ".1...1.", ".22222.", ".21112.", ".21112.", ".21112.", ".22222.", "...2...", "...2...", "...2...", "...2...", "..222.."],
        &["..111..", ".1...1.", ".22222.", ".26762.", ".27772.", ".26762.", ".22222.", "...2...", "...2...", "...2...", "...2...", "..222.."],
    ]).inks(&FLAME).reel("dark", 0, 0, 1.0).reel("lit", 1, 1, 1.0));
    p.sprites.insert("spikes".into(), Sprite::draw(&[&["...3...........3", "...3.....3.....3", "..323....3....32", "..323...323...32", ".32123..323..321", ".32123.32123.321", "3211123321123321", "3211113211112211"]]));
}

/// The pictures of the rock: earth with stones, moss that hangs over it, and bricks.
fn rock(p: &mut Project) {
    const SIDE: i32 = 12;
    let grain = |x: i32, y: i32, seed: u32| oz_arcade::sky::hash(glam::IVec3::new(x.rem_euclid(SIDE), y, 0), seed);
    // (0 earth, 1 lighter, 2 darker, 3 stone, 4 moss, 5 light moss, 6 dark moss, 7 mortar.)
    let earth = |x: i32, y: i32| {
        let stone = [(8, 8)].iter().any(|(a, b)| (x - a).pow(2) + (y - b) * (y - b) * 2 <= 3);
        if stone { '3' } else if grain(x, y, 5) < 0.12 { '1' } else if grain(x, y, 6) < 0.2 { '2' } else { '0' }
    };
    let moss = |x: i32, y: i32| {
        let deep = 3 + (grain(x, 0, 9) * 4.0) as i32;
        if y < deep - 1 { if grain(x, y, 4) < 0.25 { '5' } else { '4' } } else if y < deep { '6' } else { earth(x, y) }
    };
    let brick = |x: i32, y: i32| {
        let row = y / 4;
        if y % 4 == 3 || (x + row % 2 * 3) % 6 == 5 { '7' } else if y % 4 == 0 { '1' } else if grain(x / 6, row, 2) < 0.4 { '2' } else { '0' }
    };
    let soil = ["#6a4c44", "#7e5c50", "#553b36", "#7d6a66", "#5f9a52", "#86c262", "#3d7040", "#4a3a3a"];
    let clay = ["#a86a52", "#c88a6a", "#935a48", "#8a8088", "#5f9a52", "#86c262", "#3d7040", "#54403c"];
    let mut add = |name: &str, inks: &[&str], look: &dyn Fn(i32, i32) -> char| {
        let rows = (0..SIDE).map(|y| (0..SIDE).map(|x| look(x, y)).collect()).collect();
        p.sprites.insert(name.into(), Sprite { frames: vec![rows], ..Sprite::default() }.inks(inks));
    };
    add("moss", &soil, &moss);
    add("earth", &soil, &earth);
    add("brick", &clay, &brick);
}

fn level(name: &str, look: &str, rows: &[&str]) -> Scene {
    let mut cells = Vec::new();
    let mut things: Vec<Node> = Vec::new();
    let high = rows.len() as i16;
    for (r, row) in rows.iter().enumerate() {
        let y = high - 1 - r as i16;
        for (x, c) in row.chars().enumerate() {
            let (cx, at) = (x as i16, [x as f32 + 0.5, y as f32, 0.5]);
            let open = r > 0 && rows[r - 1].as_bytes().get(x).is_some_and(|c| !matches!(c, b'#' | b'B'));
            let mut lay = |tile: u8, z: i16| cells.push(Cell { at: [cx, y, z], tile, turn: 0 });
            match c {
                '#' => (-1..=1).for_each(|z| lay(if open { 0 } else { 1 }, z)),
                'B' => (-1..=0).for_each(|z| lay(2, z)),
                '~' => (-1..=1).for_each(|z| lay(3, z)),
                '^' => { lay(1, 0); lay(0, -1); things.push(n(K::Zone, "Spikes").runs("sharp").with("size", [0.8, 0.5, 1.0]).with("only", "players").put(at[0], at[1] + 1.25, at[2])); }
                '=' => things.push(n(K::Solid, "Plank").with("size", [1.0, 0.25, 1.4]).with("color", "#a87a4a").with("surface", "planks").with("one_way", true).put(at[0], at[1] + 0.87, at[2])),
                'o' => things.push(put("spark", "Ember").put(at[0], at[1] + 0.5, at[2])),
                'b' => things.push(put("beetle", "Beetle").put(at[0], at[1] + 0.05, at[2])),
                'L' => things.push(put("lantern", "Lantern").put(at[0], at[1], at[2])),
                'D' => things.push(put("door", "Door").put(at[0], at[1] - if r == 8 { 1.0 } else { 0.0 } + 0.02, at[2])),
                'S' => things.push(n(K::Start, "Start").put(at[0], at[1] + 0.1, at[2]).with("scene", "ember")),
                _ => {}
            }
        }
    }
    // The wall behind, in shades: here and there a hole one sees the sky through.
    let wide = rows.iter().map(|r| r.len()).max().unwrap_or(1) as i16;
    for x in -14..wide + 14 {
        for y in -2..high + 3 {
            let hole = ((x as f32 * 0.21).sin() * 2.6 + (x as f32 * 0.083).cos() * 2.0 + 6.4 - y as f32).abs() < 2.2 + (x as f32 * 0.37).sin();
            if !hole {
                cells.push(Cell { at: [x, y, -4 - (x * 7 + y * 5).rem_euclid(3) / 2], tile: 4, turn: 0 });
            }
        }
    }
    // Earth at both ends and far down, so that the eye never sees where the level stops.
    const DEEP: i16 = 9;
    for x in -14..wide + 14 {
        let ends = x < 0 || x >= wide;
        for y in -DEEP..if ends { 3 } else { 0 } {
            (if ends && y == 2 { -1..=1 } else { 1..=1 }).for_each(|z| cells.push(Cell { at: [x, y, z], tile: if y == 2 { 0 } else { 1 }, turn: 0 }));
        }
    }
    scene(n(K::Group, name).runs("cave"), |s| {
        s.add(TOP, n(K::Sky, "Sky").with("look", look).with("flat", true).with("song", "cave").with("floor", -6.0).with("sun_height", 34.0).with("sun_turn", 330.0).with("haze", 90.0).with("fill", 1.5).with("gravity", 34.0));
        s.add(TOP, n(K::Grid, "Rock").with("tiles", "cave").with("cells", cells));
        // Walls nobody sees at both ends.
        for (x, name) in [(-0.5, "West end"), (wide as f32 + 0.5, "East end")] {
            let mut wall = n(K::Solid, name).with("size", [1.0, 60.0, 3.0]).put(x, 20.0, 0.5);
            wall.hidden = true;
            s.add(TOP, wall);
        }
        for t in things {
            s.add(TOP, t);
        }
        for (r, row) in rows.iter().enumerate() {
            let y = high as f32 - 1.0 - r as f32;
            let mut x = 0;
            while let Some(at) = row[x..].find('~') {
                let long = row[x + at..].bytes().take_while(|c| *c == b'~').count();
                if rows[r.saturating_sub(1)].as_bytes()[x + at] != b'~' {
                    let l = s.add(TOP, n(K::Lamp, "Lava light").put((x + at) as f32 + long as f32 * 0.5, y + 1.6, 1.4).with("color", "#ff6a2a").with("power", 420.0).with("reach", 9.0).with("flicker", 0.25));
                    s.add(l, n(K::Sparks, "Lava sparks").put(0.0, -0.8, -0.9).with("look", "sparks").with("rate", 5.0).with("color", "#ff8a3a").with("spread", 1.6));
                }
                x += at + long;
            }
        }
        s.add(TOP, n(K::Label, "Embers").with("text", "{found} / {all}").with("anchor", "top left").with("offset", [64.0, 38.0, 0.0]).with("tall", 28.0).with("color", "#ffd23c").with("loud", true));
        s.add(TOP, n(K::Picture, "Sign").with("sprite", "spark").with("clip", "glow").with("anchor", "top left").with("offset", [26.0, 24.0, 0.0]).with("scale", 5.0));
    })
}

/// The whole project.
pub fn make() -> Project {
    let mut p = Project::fresh("EMBERHOP");
    p.about.tagline = "A SPARK, A CAVE, AND A DOOR SOMEWHERE ON THE RIGHT".into();
    p.about.accent = glam::Vec3::new(1.0, 0.54, 0.16);
    p.about.actions = vec![Action::new("jump", "JUMP", "HOLD IT TO JUMP HIGHER. LAND ON BEETLES", &["SPACE", "W", "UP", "MOUSE_LEFT"], "south")];
    p.about.start = "level1".into();
    p.about.levels = vec!["level1".into(), "level2".into()];
    sprites(&mut p);
    for (name, text) in [("ember", include_str!("emberhop/ember.luau")), ("spark", include_str!("emberhop/spark.luau")), ("beetle", include_str!("emberhop/beetle.luau")), ("lantern", include_str!("emberhop/lantern.luau")), ("door", include_str!("emberhop/door.luau")), ("sharp", "--- Whoever comes here is out.\nfunction enter(who) who:burn() end\n"), ("cave", include_str!("emberhop/cave.luau"))] {
        p.scripts.insert(name.into(), text.into());
    }
    for name in ["coin", "jump", "land", "hit", "hurt", "power", "win"] {
        p.sounds.insert(name.into(), Sound::preset(name, 11));
    }
    p.songs.insert("cave".into(), Song { arp: [0, 3, 1, 3, 2, 3, 1, 3], arp_voice: "chip".into(), grit: 0.4, pump: true, ..Song::new(128.0, 45, "dorian", [1, 1, 4, 4, 6, 7, 1, 1], ["1.3.5.3.", "b-a-5---", "4.6.b.6.", "a-6-4---", "6.b.c.b.", "7.b.d.b.", "e-d-b-a-", "5-------"], "chip", "funk") });
    rock(&mut p);
    let set = vec![Tile::new("moss", Lay::Full, "#5f9a52", "ground").drawn("moss"), Tile::new("earth", Lay::Full, "#6a4c44", "ground").drawn("earth"), Tile::new("brick", Lay::Full, "#a86a52", "brick").drawn("brick"), Tile::new("lava", Lay::Full, "#ff9a30", "plain").lit(1.5).air(), Tile::new("back", Lay::Full, "#3c3450", "stone").air()];
    p.tiles.insert("cave".into(), Tiles { tiles: set });

    p.scenes.insert("ember".into(), scene(n(K::Walker, "Ember").runs("ember").of("players").with("moves", "side").with("speed", 7.5).with("jump", 3.3).with("tall", 0.85).with("wide", 0.32).with("faces", false).with("step", 0.2).with("air", 0.8), |s| {
        s.add(TOP, n(K::Sprite, "Look").put(0.0, 0.0, 0.0).with("sprite", "ember").with("clip", "idle").with("pixels", 11.0).with("thick", 2.0).with("glow", 0.7));
        s.add(TOP, n(K::Lamp, "Glow").put(0.0, 0.7, 1.4).with("color", "#ffb060").with("power", 520.0).with("reach", 12.0).with("flicker", 0.15));
        s.add(TOP, n(K::Camera, "Camera").with("view", "side").with("far", 12.0).with("lift", 1.6).with("ahead", 3.0).with("wide", 74.0).with("soft", 0.16));
    }));
    p.scenes.insert("spark".into(), scene(n(K::Zone, "Ember").runs("spark").of("sparks").with("shape", "ball").with("size", [0.9, 0.9, 1.6]).with("only", "players"), |s| {
        s.add(TOP, n(K::Sprite, "Look").put(0.0, -0.22, 0.0).with("sprite", "spark").with("clip", "glow").with("pixels", 11.0).with("glow", 1.6));
    }));
    p.scenes.insert("beetle".into(), scene(n(K::Walker, "Beetle").runs("beetle").of("beetles").with("moves", "script").with("speed", 2.2).with("tall", 0.7).with("wide", 0.4).with("faces", false).with("jump", 0.0), |s| {
        s.add(TOP, n(K::Sprite, "Look").with("sprite", "beetle").with("clip", "walk").with("pixels", 11.0).with("thick", 3.0));
        s.add(TOP, n(K::Zone, "Bite").put(0.0, 0.4, 0.0).with("size", [0.95, 0.8, 1.0]).with("only", "players"));
    }));
    p.scenes.insert("lantern".into(), scene(n(K::Zone, "Lantern").runs("lantern").with("size", [1.4, 3.0, 2.0]).with("only", "players"), |s| {
        s.add(TOP, n(K::Sprite, "Look").with("sprite", "lantern").with("clip", "dark").with("pixels", 8.0).put(0.0, 0.0, -0.4));
        s.add(TOP, n(K::Lamp, "Light").put(0.0, 1.1, 0.6).with("color", "#ffd080").with("power", 0.0).with("reach", 13.0));
    }));
    p.scenes.insert("door".into(), scene(n(K::Zone, "Door").runs("door").with("size", [1.0, 2.0, 2.0]).with("only", "players"), |s| {
        s.add(TOP, n(K::Sprite, "Look").with("sprite", "door").with("pixels", 7.0).with("glow", 0.8).put(0.0, 0.0, -0.4));
        s.add(TOP, n(K::Lamp, "Light").put(0.0, 1.2, 1.0).with("color", "#ffd23c").with("power", 420.0).with("reach", 11.0));
        s.add(TOP, n(K::Sparks, "Dust").put(0.0, 0.8, 0.2).with("look", "magic").with("color", "#ffd23c").with("rate", 14.0).with("spread", 0.8));
    }));
    for (i, (name, look, rows)) in LEVELS.iter().enumerate() {
        p.scenes.insert(format!("level{}", i + 1), level(name, look, rows));
    }
    p.scenes.remove("main");
    p
}
