//! BRIGHTHOLM: an island made of blocks. Dig, build, make tools, stay in the light at night, and
//! kindle the lamp of the tower again. Every game rises on another island; what is built is kept.

mod art;

use super::{TOP, n, scene};
use oz_lathe::{
    assets::{Form as F, Lay, Model, Part, Song, Sound, Tile, Tiles},
    kinds::Kind as K,
    project::{Action, Project},
    scene::{Id, Scene},
};

/// The color of its menus.
const ACCENT: &str = "#ffc83a";
/// How many blocks wide the island's part of the sea is, and how high the water stands. (`isle.luau` has them too.)
const WIDE: f32 = 128.0;
const SEA: f32 = 20.0;

fn tiles() -> Tiles {
    let full = |name: &str, sprite: &str| Tile::new(name, Lay::Full, "#808080", "plain").faced(sprite);
    let capped = |name: &str, around: &str, top: &str, under: &str| full(name, around).capped(top, under);
    let plant = |name: &str| Tile::new(name, Lay::Cross, "#6aa84a", "plain").faced(&format!("x_{name}")).air();
    let model = |name: &str, form: Lay, ink: &str| Tile::new(name, form, ink, "plain").shaped(name);
    Tiles { tiles: vec![
        capped("turf", "x_turf_side", "x_turf", "x_soil"), capped("heath", "x_heath_side", "x_heath", "x_soil"), capped("snow", "x_snow_side", "x_snow", "x_soil"), full("soil", "x_soil"), full("sand", "x_sand"), full("gravel", "x_gravel"), full("clay", "x_clay"),
        full("stone", "x_stone"), full("rubble", "x_rubble"), full("smooth", "x_smooth"), full("heartstone", "x_heart"), full("brick", "x_brick"), full("white", "x_white"), full("red", "x_red"),
        full("coal_ore", "x_coal"), full("copper_ore", "x_copper"), full("iron_ore", "x_iron"), { let mut t = full("sunstone_ore", "x_sunstone").casts(5.0); t.color = glam::Vec3::new(1.0, 0.72, 0.25); t },
        capped("log", "x_log", "x_log_top", "x_log_top"), capped("pine", "x_pine", "x_pine_top", "x_pine_top"), capped("birch", "x_birch", "x_birch_top", "x_birch_top"), full("planks", "x_planks"),
        full("leaves", "x_leaves"), full("needles", "x_needles"), full("gold", "x_gold"), full("moss_block", "x_moss"), full("glass", "x_glass"),
        capped("workbench", "x_bench", "x_bench_top", "x_planks"), { let mut t = capped("kiln", "x_kiln", "x_kiln_top", "x_kiln_top").casts(7.0); t.color = glam::Vec3::new(1.0, 0.55, 0.22); t }, full("socket", "x_socket"),
        Tile::new("slab", Lay::Half, "#a2a8b2", "plain").faced("x_smooth"), Tile::new("stairs", Lay::Ramp, "#b98a54", "plain").faced("x_planks"), model("fence", Lay::Fence, "#b98a54"),
        model("torch", Lay::Post, "#ffbc74").casts(13.0).air(), model("torch_wall", Lay::Post, "#ffbc74").casts(13.0).air(), model("lantern", Lay::Post, "#ffd094").casts(15.0).air(), model("great_lamp", Lay::Full, "#ffd070").casts(15.0),
        model("door_low", Lay::Fence, "#ad7e4a"), model("door_high", Lay::Fence, "#ad7e4a"), model("door_low_open", Lay::Fence, "#ad7e4a").air(), model("door_high_open", Lay::Fence, "#ad7e4a").air(),
        model("bedroll", Lay::Plate, "#5a8aac"), model("chest", Lay::Full, "#ad7e4a"),
        plant("grass"), plant("flower_red"), plant("flower_blue"), plant("mushroom").casts(5.0), plant("sapling"), plant("bush"), plant("bush_ripe"), plant("wheat_1"), plant("wheat_2"), plant("wheat_3"),
        full("water", "x_water").sheer(0.34).wet(),
    ] }.dyed("mushroom", "#58d8c0")
}

/// Another color for one tile, which is the color of its light.
trait Dyed {
    fn dyed(self, name: &str, ink: &str) -> Self;
}
impl Dyed for Tiles {
    fn dyed(mut self, name: &str, ink: &str) -> Self {
        let ink = oz_lathe::value::color(ink).unwrap_or(glam::Vec3::ONE);
        self.tiles.iter_mut().filter(|t| t.name == name).for_each(|t| t.color = ink);
        self
    }
}

fn sounds(p: &mut Project) {
    for name in ["hit", "hurt", "win", "lose"] {
        p.sounds.insert(name.into(), Sound::preset(name, 11));
    }
    let mut add = |name: &str, s: Sound| p.sounds.insert(name.into(), s);
    // What blocks are made of: heard when they are dug and laid, and softer under one's feet.
    let grounds: [(&str, [f32; 3], f32); 6] = [("soil", [420.0, 0.09, 0.8], 90.0), ("sand", [2_200.0, 0.12, 0.5], 0.0), ("stone", [1_500.0, 0.07, 0.8], 190.0), ("wood", [700.0, 0.06, 0.6], 150.0), ("leaf", [3_400.0, 0.10, 0.4], 0.0), ("glass", [4_200.0, 0.06, 0.4], 1_300.0)];
    for (name, [pitch, fade, loud], body) in grounds {
        let mut tones: Vec<(&str, f32, &[(&str, f32)])> = Vec::new();
        let noise = [("slide", -40.0), ("hold", 0.0), ("fade", fade), ("volume", loud)];
        let second = [("after", 0.035), ("hold", 0.0), ("fade", fade * 0.7), ("volume", loud * 0.5)];
        let thump = [("slide", -50.0), ("hold", 0.0), ("fade", fade * 1.3), ("volume", 0.9)];
        tones.extend([("noise", pitch, &noise[..]), ("noise", pitch * 0.7, &second[..])]);
        if body > 0.0 {
            tones.push((if name == "glass" { "bell" } else { "sine" }, body, &thump[..]));
        }
        add(name, Sound::of(&tones).echo(0.06));
        let soft = [("hold", 0.0), ("fade", fade * 0.6), ("volume", loud * 0.6)];
        let foot = [("slide", -60.0), ("hold", 0.0), ("fade", 0.05), ("volume", 0.5)];
        add(&format!("step_{name}"), Sound::of(&[("noise", pitch * 0.8, &soft), ("sine", 110.0, &foot)]));
    }
    add("pop", Sound::of(&[("sine", 620.0, &[("slide", 70.0), ("hold", 0.0), ("fade", 0.07), ("volume", 0.7)])]));
    add("make", Sound::of(&[("noise", 1_800.0, &[("hold", 0.0), ("fade", 0.05), ("volume", 0.6)]), ("triangle", 520.0, &[("after", 0.05), ("hold", 0.01), ("fade", 0.12), ("volume", 0.6)]), ("triangle", 780.0, &[("after", 0.12), ("hold", 0.01), ("fade", 0.2), ("volume", 0.6)])]).echo(0.1));
    add("no", Sound::of(&[("triangle", 190.0, &[("slide", -30.0), ("hold", 0.03), ("fade", 0.12), ("volume", 0.7)])]));
    add("page", Sound::of(&[("noise", 2_600.0, &[("rise", 0.03), ("hold", 0.0), ("fade", 0.12), ("volume", 0.35)])]));
    add("eat", Sound::of(&[("noise", 900.0, &[("hold", 0.01), ("fade", 0.06), ("volume", 0.7)]), ("noise", 1_100.0, &[("after", 0.13), ("hold", 0.01), ("fade", 0.06), ("volume", 0.7)]), ("noise", 800.0, &[("after", 0.26), ("hold", 0.01), ("fade", 0.08), ("volume", 0.7)])]));
    add("door", Sound::of(&[("saw", 150.0, &[("slide", 30.0), ("rise", 0.02), ("hold", 0.05), ("fade", 0.12), ("wobble", 3.0), ("wobble_rate", 30.0), ("volume", 0.25)]), ("noise", 600.0, &[("after", 0.14), ("hold", 0.0), ("fade", 0.08), ("volume", 0.8)])]).echo(0.1));
    add("splash", Sound::of(&[("noise", 1_400.0, &[("slide", -40.0), ("rise", 0.01), ("hold", 0.05), ("fade", 0.35), ("volume", 0.7)]), ("sine", 260.0, &[("slide", 60.0), ("hold", 0.0), ("fade", 0.12), ("volume", 0.4)])]).echo(0.15));
    add("grunt", Sound::of(&[("saw", 130.0, &[("slide", -30.0), ("rise", 0.01), ("hold", 0.05), ("fade", 0.12), ("wobble", 4.0), ("wobble_rate", 26.0), ("volume", 0.4)]), ("saw", 150.0, &[("after", 0.17), ("slide", -40.0), ("hold", 0.03), ("fade", 0.10), ("wobble", 4.0), ("wobble_rate", 28.0), ("volume", 0.35)])]));
    add("whisper", Sound::of(&[("noise", 700.0, &[("slide", 30.0), ("rise", 0.3), ("hold", 0.2), ("fade", 0.6), ("volume", 0.4)]), ("sine", 210.0, &[("slide", -12.0), ("rise", 0.3), ("hold", 0.2), ("fade", 0.6), ("wobble", 1.4), ("wobble_rate", 5.0), ("volume", 0.4)])]).echo(0.4));
    add("hiss", Sound::of(&[("noise", 2_600.0, &[("slide", -50.0), ("rise", 0.04), ("hold", 0.05), ("fade", 0.25), ("volume", 0.6)]), ("saw", 90.0, &[("slide", 60.0), ("fade", 0.25), ("grit", 0.5), ("volume", 0.35)])]).echo(0.2));
    add("click_claw", Sound::of(&[("noise", 3_000.0, &[("hold", 0.0), ("fade", 0.03), ("volume", 0.6)]), ("noise", 2_500.0, &[("after", 0.06), ("hold", 0.0), ("fade", 0.03), ("volume", 0.6)]), ("noise", 3_300.0, &[("after", 0.11), ("hold", 0.0), ("fade", 0.03), ("volume", 0.5)])]).echo(0.25));
    add("fade", Sound::of(&[("noise", 1_200.0, &[("slide", -24.0), ("rise", 0.05), ("hold", 0.1), ("fade", 0.8), ("volume", 0.5)]), ("sine", 420.0, &[("slide", -40.0), ("fade", 0.7), ("wobble", 1.0), ("wobble_rate", 9.0), ("volume", 0.4)])]).echo(0.4));
    add("howl", Sound::of(&[("sine", 240.0, &[("slide", 9.0), ("rise", 0.6), ("hold", 0.6), ("fade", 1.6), ("wobble", 0.5), ("wobble_rate", 4.0), ("volume", 0.6)]), ("sine", 180.0, &[("after", 0.5), ("slide", -5.0), ("rise", 0.6), ("hold", 0.6), ("fade", 1.8), ("wobble", 0.5), ("wobble_rate", 3.0), ("volume", 0.5)])]).echo(0.5));
    add("morning", Sound::of(&[("bell", 659.0, &[("fade", 0.8), ("volume", 0.3)]), ("bell", 880.0, &[("after", 0.2), ("fade", 0.8), ("volume", 0.3)]), ("bell", 1_109.0, &[("after", 0.4), ("fade", 1.4), ("volume", 0.35)])]).echo(0.4));
    add("horn", Sound::of(&[("saw", 98.0, &[("rise", 0.2), ("hold", 1.3), ("fade", 1.2), ("volume", 0.6)]), ("saw", 147.0, &[("rise", 0.3), ("hold", 1.2), ("fade", 1.2), ("volume", 0.4)]), ("sine", 49.0, &[("rise", 0.2), ("hold", 1.3), ("fade", 1.2), ("volume", 0.8)])]).echo(0.5));
    add("sea", Sound::of(&[("noise", 420.0, &[("rise", 2.2), ("hold", 0.6), ("fade", 2.8), ("volume", 0.4)])]));
    p.songs.insert("day".into(), Song { arp: [0, 2, 1, 3, 0, 2, 4, 2], arp_voice: "pluck".into(), pad: "warm".into(), grit: 0.0, swing: 0.1, ..Song::new(84.0, 45, "major", [1, 5, 6, 4, 1, 3, 4, 5], ["5---3---", "2---5---", "6-----5-", "4---1---", "3---5-6-", "7---5---", "6-5-4-2-", "5-------"], "flute", "soft") });
    p.songs.insert("night".into(), Song { arp: [0, 0, 1, 0, 2, 0, 1, 0], arp_voice: "bell".into(), pad: "glass".into(), grit: 0.1, ..Song::new(66.0, 42, "dorian", [1, 1, 6, 6, 4, 4, 1, 5], ["1-------", "----3---", "6-------", "----5---", "4-------", "----3---", "1-------", "--------"], "string", "half") });
}

fn models(p: &mut Project) {
    // Two arms of light, wide where they end.
    let arm = |turn: f32| Part::new(F::Tower, [0.0, 0.0, if turn > 0.0 { 24.0 } else { -24.0 }], [2.4, 46.0, 2.4], "#000000").fade("#57503c").taper(0.18).lit(1.0).turned(if turn > 0.0 { -90.0 } else { 90.0 }, 0.0, 0.0);
    p.models.insert("beam".into(), Model::of(vec![arm(0.0), arm(180.0)]));
}

/// The nodes of somebody who plays.
fn hero() -> Scene {
    scene(n(K::Walker, "Digger").runs("hero").of("players").with("moves", "look").with("speed", 0.0).with("jump", 1.28).with("snap", 13.0).with("air", 0.45).with("tall", 1.7).with("wide", 0.3).with("step", 0.55), |s| {
        s.add(TOP, n(K::Robot, "Robot").hide());
        let eye = s.add(TOP, n(K::Camera, "Camera").put(0.0, 1.58, 0.0).with("view", "eyes").with("lift", 1.58).with("wide", 88.0));
        let hand = s.add(eye, n(K::Group, "Hand").put(0.36, -0.30, -0.62));
        s.add(hand, n(K::Model, "Cube").put(0.0, -0.10, 0.0).turned(8.0, 32.0, 0.0).sized(0.38, 0.38, 0.38).with("shadow", false).hide());
        s.add(hand, n(K::Sprite, "Card").put(0.02, 0.0, 0.0).turned(4.0, 70.0, 8.0).sized(0.38, 0.38, 0.38).with("pixels", 16.0).with("thick", 1.0).hide());
        s.add(hand, n(K::Model, "Arm").put(0.06, -0.10, 0.10).turned(16.0, 22.0, 6.0).with("model", "hand").with("shadow", false));
        s.add(TOP, n(K::Model, "Frame").with("model", "frame").with("shadow", false).hide());
        s.add(TOP, n(K::Model, "Crack").with("model", "crack_1").with("shadow", false).hide());

        // Under water everything is blue.
        s.add(TOP, n(K::Panel, "Water").with("anchor", "middle").with("offset", [0.0; 3]).with("measure", [4_000.0, 3_000.0, 0.0]).with("color", "#1a5a9a").with("cover", 0.42).with("round", 0.0).hide());
        let screen = s.add(TOP, n(K::Group, "Screen").hide());
        for (name, size) in [("Dash", [16.0, 2.0, 0.0]), ("Upright", [2.0, 16.0, 0.0])] {
            s.add(screen, n(K::Panel, name).with("anchor", "middle").with("offset", [0.0; 3]).with("measure", size).with("color", "#ffffff").with("cover", 0.75).with("round", 0.0));
        }
        s.add(screen, n(K::Slots, "Hotbar").with("items", "{hot}").with("many", 9.0).with("columns", 9.0).with("large", 52.0).with("gap", 4.0).with("at", 1.0).with("quick", true).with("anchor", "bottom").with("offset", [0.0, -16.0, 0.0]).with("color", "#0a0e18"));
        let plate = s.add(screen, n(K::Group, "Plate"));
        for (name, sprite, x, rows) in [("Hearts", "heart", -250.0, ["hearts", "hearts_half", "hearts_gone"]), ("Loaves", "loaf", 28.0, ["loaves", "loaves_half", "loaves_gone"])] {
            let row = s.add(plate, n(K::Stack, name).with("way", "across").with("gap", 0.0).with("pad", 0.0).with("cover", 0.0).with("anchor", "bottom").with("offset", [x + 111.0, -78.0, 0.0]).with("measure", [222.0, 16.0, 0.0]).with("line", "start"));
            for (i, shows) in rows.into_iter().enumerate() {
                let picture = match i { 0 => sprite.to_string(), 1 => format!("{sprite}_half"), _ => format!("{sprite}_gone") };
                s.add(row, n(K::Picture, &format!("{name} {i}")).with("sprite", picture).with("scale", 2.4).with("times", shows));
            }
        }
        s.add(plate, n(K::Picture, "Bubbles").with("sprite", "bubble").with("scale", 2.4).with("times", "bubbles").with("anchor", "bottom").with("offset", [139.0, -102.0, 0.0]));
        s.add(screen, n(K::Label, "Name").with("text", "").with("anchor", "bottom").with("offset", [0.0, -122.0, 0.0]).with("tall", 20.0));
        s.add(screen, n(K::Label, "Tip").with("text", "{tip}").with("anchor", "middle").with("offset", [0.0, 46.0, 0.0]).with("tall", 20.0).with("color", "#ffe8a0"));
        s.add(screen, n(K::Label, "Goal").with("text", "{goal}").with("anchor", "top").with("offset", [0.0, 26.0, 0.0]).with("tall", 19.0).with("color", "#ffe8a0"));
        s.add(screen, n(K::Label, "Clock").with("text", "{clock}").with("anchor", "top right").with("offset", [-24.0, 26.0, 0.0]).with("tall", 19.0));

        let panel = |name: &str, title: &str| n(K::Menu, name).with("title", title).with("open", false).with("anchor", "middle").with("offset", [0.0; 3]).with("stops", "me").with("dim", 0.45).with("accent", ACCENT);
        let slots = |name: &str, items: &str, many: f32, columns: f32, large: f32| n(K::Slots, name).with("items", items).with("many", many).with("columns", columns).with("large", large).with("gap", 4.0).with("color", "#1c2434");
        let bag = s.add(TOP, panel("Bag", "").with("key", "bag").with("measure", [1_010.0, 0.0, 0.0]));
        let across = s.add(bag, n(K::Stack, "Both").with("way", "across").with("gap", 26.0).with("pad", 0.0).with("cover", 0.0).with("line", "start"));
        for (name, title, inside) in [("Left", "BAG", slots("Things", "{things}", 36.0, 9.0, 52.0)), ("Right", "MAKE", slots("Makes", "{recipes}", 40.0, 8.0, 52.0))] {
            let side = s.add(across, n(K::Stack, name).with("title", title).with("gap", 6.0).with("pad", 6.0).with("cover", 0.0).with("accent", ACCENT));
            s.add(side, inside);
        }
        s.add(bag, n(K::Label, "About").with("text", "{about}").with("tall", 18.0).with("color", "#ffe8a0"));
        let chest = s.add(TOP, panel("Chest", "CHEST"));
        s.add(chest, slots("In chest", "{chest_things}", 18.0, 9.0, 52.0));
        s.add(chest, n(K::Label, "Yours").with("text", "YOUR BAG").with("tall", 18.0).with("color", ACCENT));
        s.add(chest, slots("In bag", "{things}", 36.0, 9.0, 52.0));
    })
}

fn island() -> Scene {
    scene(n(K::Group, "Isle").runs("isle"), |s| {
        s.add(TOP, n(K::Sky, "Sky").with("look", "hours").with("hour", 8.0).with("haze", 420.0).with("song", "day").with("heat", 0.4).with("floor", -20.0).with("gravity", 24.0));
        s.add(TOP, n(K::Grid, "Ground").with("tiles", "blocks").with("lit", true).with("far", 150.0));
        // The sea goes on where the blocks end, and nobody swims out into it.
        let half = WIDE * 0.5;
        const OUT: f32 = 700.0;
        for (name, x, z, w, d) in [("West sea", -OUT * 0.5, half, OUT, OUT * 2.0 + WIDE), ("East sea", WIDE + OUT * 0.5, half, OUT, OUT * 2.0 + WIDE), ("North sea", half, -OUT * 0.5, WIDE, OUT), ("South sea", half, WIDE + OUT * 0.5, WIDE, OUT)] {
            s.add(TOP, n(K::Solid, name).with("size", [w, 1.0, d]).with("color", "#30719f").with("surface", "plain").with("shadow", false).put(x, SEA + 0.38, z));
        }
        for (name, x, z, w, d) in [("West end", -0.5, half, 1.0, WIDE), ("East end", WIDE + 0.5, half, 1.0, WIDE), ("North end", half, -0.5, WIDE, 1.0), ("South end", half, WIDE + 0.5, WIDE, 1.0)] {
            s.add(TOP, n(K::Solid, name).with("size", [w, 160.0, d]).put(x, 40.0, z).hide());
        }
        s.add(TOP, n(K::Start, "Start").put(half, 40.0, half).with("scene", "hero"));
        s.add(TOP, n(K::Camera, "Postcard").put(half, 46.0, -6.0).turned(-14.0, 180.0, 0.0).with("view", "still").with("wide", 74.0));
        s.add(TOP, n(K::Sound, "Sea").with("sound", "sea").with("again", 5.0).with("everywhere", true).with("volume", 0.35));
        s.add(TOP, n(K::Label, "Sign").with("text", "{sign}").with("anchor", "top").with("offset", [0.0, 54.0, 0.0]).with("tall", 17.0).with("color", ACCENT));
        s.add(TOP, n(K::Label, "Line").with("text", "{line}").with("anchor", "bottom").with("offset", [0.0, -96.0, 0.0]).with("tall", 24.0).with("loud", true));
        menus(s);
    })
}

fn menus(s: &mut Scene) {
    let button = |name: &str, text: &str, sprite: &str| n(K::Button, name).with("text", text).with("sprite", sprite).with("measure", [330.0, 46.0, 0.0]);
    let main: Id = s.add(TOP, n(K::Menu, "Main menu").with("title", "BRIGHTHOLM").with("anchor", "left").with("offset", [90.0, 0.0, 0.0]).with("measure", [370.0, 0.0, 0.0]).with("back", false).with("stops", "me").with("dim", 0.1).with("accent", ACCENT));
    s.add(main, button("Continue", "GO ON", "sunstone"));
    s.add(main, button("New", "NEW ISLAND", "stone_pick"));
    s.add(main, button("Build on", "GO ON BUILDING", "chest"));
    s.add(main, button("Free", "BUILD FREELY", "brick"));
    s.add(main, button("How", "HOW TO PLAY", "torch").with("does", "open").with("menu", "Help"));
    let help = s.add(TOP, n(K::Menu, "Help").with("title", "HOW TO PLAY").with("open", false).with("anchor", "middle").with("offset", [0.0; 3]).with("stops", "me").with("accent", ACCENT));
    s.add(help, n(K::Label, "Lines").with("text", "HOLD [dig] TO DIG, PRESS [lay] TO BUILD, OPEN AND EAT.\nMAKE TOOLS IN THE BAG [bag]. A WORKBENCH OR KILN NEAR YOU LETS YOU MAKE MORE.\nBETTER PICKS GET BETTER ORE: STONE FOR IRON, IRON FOR SUNSTONE.\nAT NIGHT AND IN CAVES GLOOMS COME. THEY FEAR TORCHES.\nTHREE SUNSTONES MAKE THE GREAT LAMP. LIGHT IT AT THE TOP OF THE TOWER.\nA NEW ISLAND TAKES THE PLACE OF THE OLD ONE.").with("tall", 18.0));
    s.add(help, n(K::Button, "Back").with("text", "BACK").with("does", "shut"));
    let done = s.add(TOP, n(K::Menu, "Done").with("title", "THE LIGHT BURNS AGAIN").with("open", false).with("anchor", "middle").with("offset", [0.0; 3]).with("stops", "me").with("accent", ACCENT));
    s.add(done, n(K::Label, "Words").with("text", "SHIPS WILL FIND THEIR WAY, AND NO GLOOM COMES NEAR THE TOWER.\nIT TOOK YOU {took}.").with("tall", 19.0));
    s.add(done, n(K::Button, "Stay").with("text", "STAY ON THE ISLAND").with("does", "shut"));
    s.add(done, n(K::Button, "Finish").with("text", "FINISH"));
}

/// The whole project.
pub fn make() -> Project {
    let mut p = Project::fresh("BRIGHTHOLM");
    p.scenes.remove("main");
    p.about.tagline = "DIG. BUILD. KEEP THE LIGHT ON".into();
    p.about.accent = glam::Vec3::new(1.0, 0.78, 0.25);
    p.about.most = 4;
    p.about.actions = vec![
        Action::new("dig", "DIG, STRIKE", "HOLD IT. THE RIGHT TOOL IS QUICKER", &["MOUSE_LEFT", "J"], "right_trigger"),
        Action::new("lay", "BUILD, USE, EAT", "PUTS DOWN WHAT IS IN YOUR HAND, OR OPENS WHAT YOU LOOK AT", &["MOUSE_RIGHT", "K"], "left_trigger"),
        Action::new("jump", "JUMP, SWIM, FLY UP", "HOLD IT IN THE WATER", &["SPACE"], "south"),
        Action::new("run", "RUN", "HOLD IT. IT MAKES HUNGRY", &["SHIFT_LEFT"], "left_stick"),
        Action::new("bag", "BAG", "WHAT YOU HAVE, AND WHAT CAN BE MADE OF IT", &["E", "TAB"], "north"),
        Action::new("drop", "DROP", "FOR A FRIEND", &["Q"], "dpad_down"),
    ];
    p.about.start = "isle".into();
    p.about.levels = Vec::new();
    p.about.song = "day".into();
    p.about.own_menu = true;
    art::paint(&mut p);
    models(&mut p);
    sounds(&mut p);
    p.tiles.insert("blocks".into(), tiles());
    for (name, text) in [("goods", include_str!("brightholm/goods.luau")), ("isle", include_str!("brightholm/isle.luau")), ("hero", include_str!("brightholm/hero.luau")), ("drop", include_str!("brightholm/drop.luau")), ("hog", include_str!("brightholm/hog.luau")), ("gloom", include_str!("brightholm/gloom.luau")), ("beam", include_str!("brightholm/beam.luau"))] {
        p.scripts.insert(name.into(), text.into());
    }
    p.scenes.insert("hero".into(), hero());
    p.scenes.insert("isle".into(), island());
    p.scenes.insert("drop".into(), scene(n(K::Group, "Drop").runs("drop").of("drops"), |s| {
        let look = s.add(TOP, n(K::Group, "Look"));
        s.add(look, n(K::Model, "Cube").put(0.0, 0.04, 0.0).sized(0.5, 0.5, 0.5).hide());
        s.add(look, n(K::Sprite, "Card").put(0.0, 0.18, 0.0).sized(0.32, 0.32, 0.32).with("thick", 1.0).hide());
    }));
    let walker = |name: &str, script: &str, group: &str| n(K::Walker, name).runs(script).of("creatures").of(group).with("moves", "script").with("step", 0.55).with("snap", 9.0);
    p.scenes.insert("hog".into(), scene(walker("Hog", "hog", "hogs").with("speed", 1.3).with("tall", 1.0).with("wide", 0.42).with("jump", 1.2), |s| {
        s.add(TOP, n(K::Model, "Look").with("model", "hog"));
    }));
    p.scenes.insert("gloom".into(), scene(walker("Gloom", "gloom", "glooms").with("speed", 2.9).with("tall", 1.7).with("wide", 0.34).with("jump", 1.25), |s| {
        s.add(TOP, n(K::Model, "Look").with("model", "gloom").with("clip", "float"));
        s.add(TOP, n(K::Sparks, "Smoke").put(0.0, 0.5, 0.0).with("look", "smoke").with("color", "#2c2446").with("rate", 7.0).with("spread", 0.5).with("scale", 0.7));
    }));
    let mut skitter = walker("Skitter", "gloom", "glooms").with("speed", 3.6).with("tall", 0.7).with("wide", 0.36).with("jump", 1.25);
    for (name, value) in [("hits", oz_lathe::value::Value::Number(3.0)), ("life", 14.0.into()), ("leaps", true.into()), ("gives", "coal".into()), ("share", 0.6.into()), ("pace", 3.6.into()), ("burns", false.into())] {
        skitter.vars.insert(name.into(), value);
    }
    p.scenes.insert("skitter".into(), scene(skitter, |s| {
        s.add(TOP, n(K::Model, "Look").with("model", "skitter").with("clip", "walk"));
    }));
    p.scenes.insert("beam".into(), scene(n(K::Group, "Beam").runs("beam"), |s| {
        s.add(TOP, n(K::Model, "Arms").with("model", "beam").with("shadow", false).with("airy", true));
        s.add(TOP, n(K::Lamp, "Glow").put(0.0, 3.0, 0.0).with("color", "#ffe0a0").with("power", 3_000.0).with("reach", 60.0));
    }));
    p
}
