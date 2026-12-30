//! PAPER TRAIL: everything that is flat in one small game. The hero and the crows are puppets cut
//! out of paper, the gatekeeper is a puppet of pixel sprites, the ground is a tile map with layers
//! behind it, and a main menu, a book of pages and a talk are widgets.

use super::{TOP, n, put, scene};
use oz_lathe::{
    assets::{Lay, Model, Part, Song, Sound, Sprite, Tile, Tiles},
    kinds::Kind as K,
    kit::STARTERS,
    model::{Ease, Key, PAPER},
    moves,
    project::{Action, Project},
    scene::{Node, Scene},
    value::Cell,
};

/// `#` ground, `B` a block of card, `=` a plank to jump through, `*` a page, `c` a crow, `^` a
/// spring, `S` start, `K` the keeper, `D` the gate.
const LEVEL: &[&str] = &[
    "......................................................................................",
    "......................................................................................",
    "......................................................................................",
    ".....................*............................................*...................",
    ".................*....................................................................",
    "................===.........*......*...........*..*...................................",
    ".............*............................................*...........................",
    "......*.....===.........c..BBBB..........c....BB.......c.===....*....c................",
    ".S...................^....BBBBBB............BBBB..................^.....*...K....D....",
    "###################################..############..###################################",
    "###################################..############..###################################",
    "###################################..############..###################################",
];
/// How many pages there are, and how many the keeper asks for.
const PAGES: usize = 12;
const ASKED: usize = 6;

/// The keeper's sprite: his pieces side by side, as an artist draws them for a puppet. His face
/// has a second picture, with his eyes shut.
const KEEPER: [&str; 26] = [
    "....................................",
    "....66666...........66666...........",
    "...6666666.........6666666..........",
    "..66666666........66666666..........",
    "..777777777.......777777777.........",
    "...3333333.........3333333..........",
    "...33330333........33333333.........",
    "...3333033333......3330003333.......",
    "...223333333.......223333333........",
    "...222222222.......222222222........",
    "...22222222........22222222.........",
    "....222222..........222222..........",
    ".....2222............2222...........",
    "....................................",
    "....................................",
    "...444444.......55......66..........",
    "..44444444.....5555.....66..........",
    "..44544444.....5555.....66..........",
    "..44544444.....5555.....888.........",
    "..77777777......555.....8888........",
    ".4444444444.....777.................",
    ".4454444544.....33..................",
    ".4454444544.....33..................",
    ".4454444544.........................",
    ".8888888888.........................",
    "....................................",
];

/// A piece of a sheet of pixels.
fn cut(rows: &[&str], x: usize, y: usize, w: usize, h: usize) -> Vec<String> {
    (y..y + h).map(|y| (x..x + w).map(|x| rows[y].as_bytes().get(x).map_or('.', |c| *c as char)).collect()).collect()
}

/// The keeper: four sprites on sheets, hung on limbs, with every movement such limbs can make, and
/// one more in which only the picture on his face changes.
fn keeper(p: &mut Project) {
    const INKS: [&str; 9] = ["#181420", "#ffffff", "#8a94a8", "#f0c8a0", "#7a3a8a", "#a85ab8", "#3a3a5a", "#ffc43c", "#5a3a2a"];
    /// How large a pixel is, in metres.
    const PIXEL: f32 = 0.08;
    let mut add = |name: &str, frames: Vec<Vec<String>>| {
        let s = Sprite { frames, ..Sprite::default() }.inks(&INKS);
        p.sprites.insert(name.into(), s.clone());
        s
    };
    // (All of them together, for whoever wants to cut a puppet of their own: SPRITE, PUPPET.)
    add("keeper_pieces", vec![cut(&KEEPER, 0, 0, KEEPER[0].len(), KEEPER.len())]);
    let face = add("keeper_face", vec![cut(&KEEPER, 1, 1, 12, 12), cut(&KEEPER, 17, 1, 12, 12)]);
    let coat = add("keeper_coat", vec![cut(&KEEPER, 1, 15, 10, 10)]);
    let arm = add("keeper_arm", vec![cut(&KEEPER, 15, 15, 4, 8)]);
    let leg = add("keeper_leg", vec![cut(&KEEPER, 23, 15, 5, 5)]);
    let sheet = |name: &str, s: &Sprite, layer: f32, ahead: f32, high: f32| {
        let q = Part::sheet(name, s, [layer * PAPER, high, -ahead], PIXEL).named(name);
        if layer > 0.0 { q.both() } else { q }
    };
    let mut m = Model { flat: true, ..Model::default() }.limb("head", "", [0.0, 1.04, 0.0]).limb("arm_right", "", [0.05, 0.98, 0.02]).limb("arm_left", "", [-0.05, 0.98, 0.02]).limb("leg_right", "", [0.015, 0.4, 0.0]).limb("leg_left", "", [-0.015, 0.4, 0.0]);
    m.parts = vec![
        sheet("keeper_leg", &leg, 1.0, 0.03, 0.2).on("leg_right"),
        sheet("keeper_coat", &coat, 2.0, 0.0, 0.66),
        sheet("keeper_face", &face, 3.0, 0.02, 1.42).on("head"),
        sheet("keeper_arm", &arm, 4.0, -0.02, 0.72).on("arm_right"),
    ];
    m.clips = ["idle", "walk", "dance"].iter().map(|c| moves::make(&m, c)).collect();
    // He blinks: two keys that do nothing but show the other picture.
    let blink = |at: f32, picture: u32| Key { at, limb: "head".into(), turn: glam::Vec3::ZERO, shift: glam::Vec3::ZERO, ease: Ease::Soft, picture: Some(picture) };
    m.clips[0].keys.retain(|k| k.limb != "head");
    m.clips[0].keys.extend([blink(0.0, 0), blink(1.9, 1), blink(2.05, 0)]);
    p.models.insert("keeper".into(), m);
}

/// The pictures of the ground, and of the things to pick up.
fn sprites(p: &mut Project) {
    const SIDE: i32 = 12;
    let grain = |x: i32, y: i32, seed: u32| oz_arcade::sky::hash(glam::IVec3::new(x.rem_euclid(SIDE), y, 0), seed);
    let mut add = |name: &str, inks: &[&str], look: &dyn Fn(i32, i32) -> char| {
        let rows = (0..SIDE).map(|y| (0..SIDE).map(|x| look(x, y)).collect()).collect();
        p.sprites.insert(name.into(), Sprite { frames: vec![rows], ..Sprite::default() }.inks(inks));
    };
    let soil = ["#c89a6a", "#d8ae80", "#b4865a", "#7ac05a", "#a0dc78", "#5a9a48"];
    let earth = |x: i32, y: i32| if grain(x, y, 5) < 0.10 { '1' } else if grain(x, y / 2, 6) < 0.16 { '2' } else { '0' };
    add("soil", &soil, &earth);
    add("turf", &soil, &|x, y| {
        let deep = 4 + (x % 6 - 3).abs() / 2;
        if y == 0 { '4' } else if y < deep { '3' } else if y == deep { '5' } else { earth(x, y) }
    });
    add("card", &["#e8a05a", "#f4bc80", "#c07c3c"], &|x, y| if (x + y) % 6 == 0 { '1' } else if grain(x, y, 3) < 0.08 { '2' } else { '0' });
    add("hill", &["#8ab8c8", "#9cc8d6", "#7aa8ba"], &|x, y| if (x - y).rem_euclid(6) == 0 { '1' } else { '0' });
    add("far_hill", &["#b4d4de", "#c2dee6", "#a6c8d4"], &|x, y| if (x + y).rem_euclid(6) == 0 { '1' } else { '0' });
    p.sprites.insert("page".into(), Sprite::draw(&[&["111111..", "1000011.", "10220111", "10000001", "10222201", "10000001", "10222001", "10000001", "11111111"]]).inks(&["#fff8e4", "#c8a870", "#8a94b8"]));
    p.sprites.insert("spring".into(), Sprite::draw(&[&["0000000000", "1111111111", "..2....2..", "...2..2...", "....22....", "...2..2...", "..2....2..", "3333333333"]]).inks(&["#ff6a5a", "#c83a3a", "#8a94a8", "#5a6078"]));
}

fn level() -> Scene {
    let (mut cells, mut hills) = (Vec::new(), Vec::new());
    let mut things: Vec<Node> = Vec::new();
    let high = LEVEL.len() as i16;
    let wide = LEVEL[0].len() as i16;
    for (r, row) in LEVEL.iter().enumerate() {
        let y = high - 1 - r as i16;
        for (x, c) in row.chars().enumerate() {
            let (cx, at) = (x as i16, [x as f32 + 0.5, y as f32, 0.5]);
            let open = r > 0 && LEVEL[r - 1].as_bytes().get(x) != Some(&b'#');
            match c {
                '#' => (-1..=0).for_each(|z| cells.push(Cell { at: [cx, y, z], tile: if open { 0 } else { 1 }, turn: 0 })),
                'B' => (-1..=0).for_each(|z| cells.push(Cell { at: [cx, y, z], tile: 2, turn: 0 })),
                '=' => things.push(n(K::Solid, "Plank").with("size", [1.0, 0.2, 1.4]).with("color", "#d88a4a").with("surface", "planks").with("one_way", true).put(at[0], at[1] + 0.9, at[2])),
                '*' => things.push(put("page", "Page").put(at[0], at[1] + 0.5, at[2])),
                'c' => things.push(put("crow", "Crow").put(at[0], at[1] + 0.2, at[2])),
                '^' => things.push(put("spring", "Spring").put(at[0], at[1], at[2])),
                'S' => things.push(n(K::Start, "Start").put(at[0], at[1] + 0.1, at[2]).turned(0.0, -90.0, 0.0).with("scene", "hero")),
                'K' => things.push(put("keeper", "Keeper").put(at[0], at[1], at[2] - 0.6)),
                'D' => things.push(put("gate", "Gate").put(at[0], at[1], at[2])),
                _ => {}
            }
        }
    }
    // Earth past both ends.
    for x in (-16..0).chain(wide..wide + 16) {
        for y in 0..3 {
            cells.push(Cell { at: [x, y, 0], tile: if y == 2 { 0 } else { 1 }, turn: 0 });
        }
    }
    // Hills of paper, two layers of them, each lower than the one behind.
    for x in -30..wide + 30 {
        for (z, tall, slow, tile) in [(0, 5.0, 0.13, 3), (-6, 9.0, 0.08, 4)] {
            let top = (tall + (x as f32 * slow).sin() * 2.4 + (x as f32 * slow * 2.7 + 1.0).sin() * 1.3) as i16;
            (-4..top).for_each(|y| hills.push(Cell { at: [x, y, z], tile, turn: 0 }));
        }
    }
    scene(n(K::Group, "Trail").runs("trail"), |s| {
        s.add(TOP, n(K::Sky, "Sky").with("look", "day").with("flat", true).with("song", "trail").with("floor", -5.0).with("sun_height", 48.0).with("sun_turn", 324.0).with("haze", 260.0).with("fill", 1.2).with("gravity", 32.0));
        s.add(TOP, n(K::Grid, "Ground").with("tiles", "paper").with("cells", cells));
        s.add(TOP, n(K::Grid, "Hills behind").with("tiles", "paper").with("cells", hills).with("ghost", true).with("color", "#d8e4f0").put(0.0, 0.0, -9.0));
        for (x, name) in [(-0.5, "West end"), (wide as f32 + 0.5, "East end")] {
            let mut wall = n(K::Solid, name).with("size", [1.0, 60.0, 3.0]).put(x, 20.0, 0.5);
            wall.hidden = true;
            s.add(TOP, wall);
        }
        things.into_iter().for_each(|t| { s.add(TOP, t); });

        // What is on the screen while one plays.
        let top = s.add(TOP, n(K::Stack, "Status").with("way", "across").with("gap", 14.0).with("pad", 10.0).with("cover", 0.5).with("line", "middle"));
        s.add(top, n(K::Picture, "Sign").with("sprite", "page").with("scale", 3.0));
        s.add(top, n(K::Label, "Pages").with("text", "{found} / {all}").with("tall", 24.0).with("loud", true).with("color", "#fff2c8"));
        s.add(top, n(K::Bar, "Hearts").with("shows", "hearts").with("most", 3.0).with("color", "#ff5a5a").with("measure", [140.0, 14.0, 0.0]));

        // The book.
        let book = s.add(TOP, n(K::Menu, "Book").with("title", "THE BOOK").with("open", false).with("key", "book").with("anchor", "middle").with("offset", [0.0; 3]).with("accent", "#ffb45a"));
        s.add(book, n(K::Label, "How far").with("text", "{found} OF {all} PAGES").with("tall", 18.0));
        s.add(book, n(K::Slots, "Leaves").with("many", PAGES as f32).with("columns", 6.0).with("large", 64.0).with("gap", 8.0));
        s.add(book, n(K::Button, "Shut").with("text", "SHUT THE BOOK").with("does", "shut"));

        // The keeper's words.
        let talk = s.add(TOP, n(K::Menu, "Talk").with("title", "THE KEEPER").with("open", false).with("anchor", "bottom").with("offset", [0.0, -30.0, 0.0]).with("measure", [620.0, 0.0, 0.0]).with("stops", "me").with("dim", 0.0).with("accent", "#d88af0"));
        s.add(talk, n(K::Label, "Words").with("text", "{words}").with("tall", 20.0));
        s.add(talk, n(K::Button, "Yes").with("text", "{answer}"));

        // And before all of it.
        let main = s.add(TOP, n(K::Menu, "Main menu").with("title", "PAPER TRAIL").with("anchor", "left").with("offset", [90.0, 0.0, 0.0]).with("measure", [330.0, 0.0, 0.0]).with("back", false).with("dim", 0.15).with("accent", "#ffb45a"));
        s.add(main, n(K::Button, "Play").with("text", "PLAY").with("does", "shut").with("sprite", "page"));
        s.add(main, n(K::Button, "How").with("text", "HOW TO PLAY").with("does", "open").with("menu", "Help"));
        let help = s.add(TOP, n(K::Menu, "Help").with("title", "HOW TO PLAY").with("open", false).with("anchor", "middle").with("offset", [0.0; 3]).with("accent", "#ffb45a"));
        s.add(help, n(K::Label, "Lines").with("text", "PICK UP THE PAGES THE WIND HAS TAKEN.\nJUMP ON CROWS, NOT INTO THEM.\nTHE KEEPER OPENS THE GATE FOR SIX PAGES.").with("tall", 19.0));
        s.add(help, n(K::Button, "Back").with("text", "BACK").with("does", "shut"));
    })
}

/// The whole project.
pub fn make() -> Project {
    let mut p = Project::fresh("PAPER TRAIL");
    p.about.tagline = "THE WIND TOOK YOUR BOOK APART".into();
    p.about.accent = glam::Vec3::new(1.0, 0.7, 0.35);
    p.about.actions = vec![
        Action::new("jump", "JUMP", "HOLD IT TO JUMP HIGHER. LAND ON CROWS", &["SPACE", "W", "UP"], "south"),
        Action::new("book", "THE BOOK", "THE PAGES YOU FOUND", &["B", "TAB"], "north"),
    ];
    p.about.start = "trail".into();
    p.about.levels = Vec::new();
    p.about.own_menu = true;
    sprites(&mut p);
    keeper(&mut p);
    let ready = |name: &str| STARTERS.iter().find(|s| s.0 == name).map(|s| (s.1)()).unwrap_or_default();
    p.models.insert("hero".into(), ready("paper hero"));
    let mut crow = ready("paper bird");
    for q in &mut crow.parts {
        match q.name.as_str() {
            "body" | "head" | "wing" | "tail" | "belly" if q.size.z >= PAPER => q.color *= glam::Vec3::new(0.7, 0.36, 0.46),
            _ => {}
        }
    }
    p.models.insert("crow".into(), crow);
    p.tiles.insert("paper".into(), Tiles { tiles: vec![
        Tile::new("turf", Lay::Full, "#7ac05a", "plain").drawn("turf"),
        Tile::new("soil", Lay::Full, "#c89a6a", "plain").drawn("soil"),
        Tile::new("card", Lay::Full, "#e8a05a", "plain").drawn("card"),
        Tile::new("hill", Lay::Full, "#8ab8c8", "plain").drawn("hill").air(),
        Tile::new("far hill", Lay::Full, "#b4d4dc", "plain").drawn("far_hill").air(),
    ] });
    for (name, text) in [("hero", include_str!("papertrail/hero.luau")), ("crow", include_str!("papertrail/crow.luau")), ("page", include_str!("papertrail/page.luau")), ("spring", include_str!("papertrail/spring.luau")), ("keeper", include_str!("papertrail/keeper.luau")), ("gate", include_str!("papertrail/gate.luau")), ("trail", include_str!("papertrail/trail.luau"))] {
        p.scripts.insert(name.into(), text.replace("ASKED", &ASKED.to_string()));
    }
    for name in ["coin", "jump", "land", "hit", "hurt", "power", "win", "click"] {
        p.sounds.insert(name.into(), Sound::preset(name, 23));
    }
    p.songs.insert("trail".into(), Song::new(104.0, 53, "major", [1, 6, 4, 5, 1, 6, 4, 1], ["1.3.5---", "6.5.3---", "4.6.a.6.", "5---2---", "1.3.5.a.", "6.5.3.1.", "4.3.2---", "1-------"], "marimba", "soft"));

    p.scenes.insert("hero".into(), scene(n(K::Walker, "Hero").runs("hero").of("players").with("moves", "side").with("speed", 6.5).with("jump", 3.1).with("tall", 1.5).with("wide", 0.36).with("step", 0.2).with("air", 0.8), |s| {
        s.add(TOP, n(K::Model, "Look").with("model", "hero").with("clip", "idle"));
        s.add(TOP, n(K::Camera, "Camera").with("view", "side").with("far", 12.0).with("lift", 1.8).with("ahead", 2.6).with("wide", 70.0).with("soft", 0.16));
    }));
    p.scenes.insert("crow".into(), scene(n(K::Zone, "Crow").runs("crow").of("crows").with("size", [1.1, 0.8, 1.2]).with("only", "players"), |s| {
        s.add(TOP, n(K::Model, "Look").put(0.0, -0.45, 0.0).with("model", "crow").with("clip", "fly"));
    }));
    p.scenes.insert("page".into(), scene(n(K::Zone, "Page").runs("page").of("pages").with("shape", "ball").with("size", [1.0, 1.0, 1.4]).with("only", "players"), |s| {
        s.add(TOP, n(K::Sprite, "Look").put(0.0, -0.35, 0.0).with("sprite", "page").with("pixels", 12.0).with("thick", 1.0));
    }));
    p.scenes.insert("spring".into(), scene(n(K::Zone, "Spring").runs("spring").with("size", [0.9, 0.7, 1.2]).with("only", "players"), |s| {
        s.add(TOP, n(K::Sprite, "Look").with("sprite", "spring").with("pixels", 11.0).with("thick", 5.0));
    }));
    p.scenes.insert("keeper".into(), scene(n(K::Zone, "Keeper").runs("keeper").with("size", [3.0, 3.0, 3.0]).with("only", "players"), |s| {
        s.add(TOP, n(K::Model, "Look").with("model", "keeper").with("clip", "idle").turned(0.0, 90.0, 0.0));
        s.add(TOP, n(K::Lamp, "Light").put(0.0, 2.0, 1.6).with("color", "#ffd8a0").with("power", 160.0).with("reach", 6.0));
    }));
    p.scenes.insert("gate".into(), scene(n(K::Group, "Gate").runs("gate"), |s| {
        s.add(TOP, n(K::Solid, "Door").put(0.0, 1.5, 0.0).with("size", [0.5, 3.0, 1.6]).with("color", "#7a4a2a").with("surface", "planks"));
        s.add(TOP, n(K::Solid, "Lintel").put(0.0, 3.3, 0.0).with("size", [1.4, 0.6, 2.0]).with("color", "#e8a05a").with("surface", "plain"));
        s.add(TOP, n(K::Zone, "Out").put(2.6, 1.5, 0.0).with("size", [1.6, 3.0, 2.0]).with("only", "players"));
    }));
    p.scenes.insert("trail".into(), level());
    p.scenes.remove("main");
    p
}
