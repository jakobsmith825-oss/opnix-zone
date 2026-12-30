//! HEARTHROAD: a road winds through a valley at night, from a gate nobody built to the fire of your
//! hall. Towers beside it keep the dark away. All that moves is numbers in one script; nodes only
//! show them, and are used again, so that hundreds may come at once.

use super::{TOP, n, scene};
use glam::{Vec2, Vec3};
use oz_core::rng::Rng;
use oz_lathe::{
    assets::{Song, Sound},
    kinds::Kind as K,
    project::{Action, Project},
    scene::Scene,
};

mod art;

/// How large one place to build on is, in metres, and how many there are across and down.
const CELL: f32 = 2.0;
const ACROSS: i32 = 22;
const DOWN: i32 = 11;
/// Where the road turns, counted in places.
const TURNS: [(f32, f32); 10] = [(-0.9, 1.0), (7.0, 1.0), (7.0, 4.0), (2.0, 4.0), (2.0, 8.0), (10.0, 8.0), (10.0, 2.0), (17.0, 2.0), (17.0, 7.0), (19.3, 7.0)];
/// How wide it is, in metres, and how far apart its points are.
const ROAD_WIDE: f32 = 2.4;
const PACE: f32 = 0.25;
/// Nearer to the middle of the road, or of the river, nobody can build, in metres.
const ROAD_KEEPS: f32 = 1.75;
const RIVER_KEEPS: f32 = 3.7;
/// How far a lamp shines, in metres. Farther, all of them would lie over each other, and that is
/// what costs a weak machine most: 15 instead of 8 made a picture take ten times as long.
const LANTERN: f32 = 8.0;
/// How high the water stands.
const WATER: f32 = -0.45;
/// The color of the game: a fire at night.
const ACCENT: &str = "#ffb45a";

/// The middle of a place, on the ground.
fn cell(x: f32, z: f32) -> Vec3 {
    Vec3::new((x - (ACROSS - 1) as f32 * 0.5) * CELL, 0.0, (z - (DOWN - 1) as f32 * 0.5) * CELL)
}

/// The middle of the road, its corners made round.
fn way() -> Vec<Vec3> {
    let turns: Vec<Vec3> = TURNS.iter().map(|t| cell(t.0, t.1)).collect();
    let mut rough = vec![turns[0]];
    /// How far before a corner the bend begins, in metres, and in how many pieces it goes round.
    const BEND: f32 = 2.2;
    const PIECES: usize = 12;
    for w in turns.windows(3) {
        let (a, b) = (w[1] + (w[0] - w[1]).normalize() * BEND, w[1] + (w[2] - w[1]).normalize() * BEND);
        rough.extend((0..=PIECES).map(|i| { let k = i as f32 / PIECES as f32; a.lerp(w[1], k).lerp(w[1].lerp(b, k), k) }));
    }
    rough.extend(turns.last());
    // Then points that are all as far apart as each other.
    let mut out = vec![rough[0]];
    let mut left = PACE;
    for w in rough.windows(2) {
        let long = w[0].distance(w[1]);
        let mut at = left;
        while at <= long {
            out.push(w[0].lerp(w[1], at / long));
            at += PACE;
        }
        left = at - long;
    }
    out
}

/// The river, from behind the hills to where one looks from.
fn river() -> Vec<Vec3> {
    (0..=16).map(|i| { let z = -44.0 + i as f32 * 5.5; Vec3::new(6.4 + (z * 0.16).sin() * 1.3 + if z < -14.0 { (-14.0 - z) * 0.35 } else { 0.0 }, -2.0, z) }).collect()
}
fn off(line: &[Vec3], at: Vec3) -> f32 {
    line.windows(2).map(|w| {
        let (from, along) = (Vec2::new(w[0].x, w[0].z), Vec2::new(w[1].x - w[0].x, w[1].z - w[0].z));
        let p = Vec2::new(at.x, at.z) - from;
        p.distance(along * (p.dot(along) / along.length_squared()).clamp(0.0, 1.0))
    }).fold(f32::MAX, f32::min)
}

/// What stands on places where one could build otherwise.
const STANDS: [(&str, i32, i32); 17] = [
    ("oak", 0, 3), ("fir", 0, 6), ("maple", 4, 6), ("rock", 5, 2), ("ruin", 9, 4), ("fir_blue", 0, 10), ("maple", 12, 9), ("rock", 7, 10), ("oak", 12, 5), ("fir", 15, 5), ("ruin", 15, 9),
    ("oak", 20, 1), ("maple", 21, 3), ("rock", 8, 6), ("fir_blue", 20, 10), ("fir", 12, 0), ("glowcap", 5, 10),
];

/// Where one can build.
fn free(way: &[Vec3]) -> Vec<(i32, i32)> {
    let river = river();
    (0..DOWN).flat_map(|z| (0..ACROSS).map(move |x| (x, z))).filter(|(x, z)| {
        let at = cell(*x as f32, *z as f32);
        // (The hall, its fire and the gate need room too.)
        let taken = *x >= 19 && (4..=9).contains(z) || *x == 0 && *z <= 2;
        off(way, at) > ROAD_KEEPS && off(&river, at) > RIVER_KEEPS && !taken && !STANDS.iter().any(|s| (s.1, s.2) == (*x, *z))
    }).collect()
}

/// What the scripts have to know of the place.
fn track(way: &[Vec3], free: &[(i32, i32)]) -> String {
    let points: String = way.iter().map(|v| format!("vec({:.2},{:.2},{:.2}),", v.x, v.y, v.z)).collect();
    let cells: String = free.iter().map(|(x, z)| format!("[{}]=true,", z * ACROSS + x)).collect();
    let necks: String = art::TOWERS.iter().map(|k| format!("{k}={{{}}},", (1..=art::LEVELS).map(|l| format!("{:.2}", art::neck(k, l))).collect::<Vec<_>>().join(","))).collect();
    format!("--- Where the road goes and where one can build. Written by the program that made this place.\nway = {{{points}}}\npace, cell, across, down = {PACE}, {CELL}, {ACROSS}, {DOWN}\nfree = {{{cells}}}\nnecks = {{{necks}}}\n\
--- The number of a place, or nothing outside of all of them.\nfunction number(x, z)\n    if x < 0 or z < 0 or x >= across or z >= down then return nil end\n    return z * across + x\nend\n\
--- The middle of a place.\nfunction middle(n)\n    return vec((n % across - (across - 1) / 2) * cell, 0, (n // across - (down - 1) / 2) * cell)\nend\n\
--- The place under a point of the ground.\nfunction under(at)\n    return number(math.round(at.x / cell + (across - 1) / 2), math.round(at.z / cell + (down - 1) / 2))\nend\n\
--- So far along the road: where that is, and which way it goes there.\nfunction along(far)\n    local i = math.clamp(far / pace + 1, 1, #way - 1.001)\n    local k = math.floor(i)\n    return lerp(way[k], way[k + 1], i - k), way[k + 1] - way[k]\nend\nlong = (#way - 1) * pace\n")
}

fn sounds(p: &mut Project) {
    let mut add = |name: &str, s: Sound| p.sounds.insert(name.into(), s);
    add("bow", Sound::of(&[("triangle", 210.0, &[("slide", -60.0), ("hold", 0.0), ("fade", 0.12), ("wobble", 1.5), ("wobble_rate", 30.0), ("volume", 0.8)]), ("noise", 2600.0, &[("slide", -40.0), ("rise", 0.01), ("hold", 0.0), ("fade", 0.10), ("volume", 0.3)])]));
    add("mortar", Sound::of(&[("sine", 130.0, &[("slide", -70.0), ("hold", 0.03), ("fade", 0.22), ("volume", 1.2)]), ("noise", 500.0, &[("slide", -30.0), ("hold", 0.01), ("fade", 0.16), ("volume", 0.7)])]));
    add("boom", Sound::preset("boom", 2));
    add("frost", Sound::of(&[("bell", 1500.0, &[("fade", 0.4), ("volume", 0.3)]), ("noise", 4200.0, &[("slide", -30.0), ("rise", 0.03), ("fade", 0.25), ("volume", 0.25)])]));
    add("storm", Sound::of(&[("noise", 3000.0, &[("slide", -90.0), ("hold", 0.03), ("fade", 0.35), ("grit", 0.5), ("volume", 0.8)]), ("saw", 90.0, &[("wobble", 5.0), ("wobble_rate", 34.0), ("hold", 0.06), ("fade", 0.25), ("grit", 0.5), ("volume", 0.4)])]).echo(0.3));
    add("glass", Sound::of(&[("sine", 620.0, &[("rise", 0.08), ("hold", 0.20), ("fade", 0.20), ("wobble", 0.4), ("wobble_rate", 16.0), ("volume", 0.3)]), ("noise", 5200.0, &[("rise", 0.08), ("hold", 0.2), ("fade", 0.2), ("volume", 0.10)])]));
    add("hit", Sound::preset("hit", 6));
    add("clank", Sound::of(&[("bell", 1300.0, &[("fade", 0.10), ("volume", 0.30)]), ("noise", 3800.0, &[("fade", 0.04), ("volume", 0.3)])]));
    add("die", Sound::of(&[("saw", 240.0, &[("slide", -60.0), ("hold", 0.02), ("fade", 0.22), ("grit", 0.4), ("volume", 0.4)]), ("noise", 800.0, &[("slide", -30.0), ("fade", 0.22), ("volume", 0.5)])]));
    add("fall", Sound::of(&[("noise", 240.0, &[("slide", -14.0), ("hold", 0.2), ("fade", 1.4), ("grit", 0.4), ("volume", 1.3)]), ("saw", 80.0, &[("slide", -14.0), ("hold", 0.3), ("fade", 1.1), ("grit", 0.7), ("volume", 0.7)])]).echo(0.5));
    add("roar", Sound::of(&[("saw", 74.0, &[("rise", 0.1), ("hold", 0.4), ("fade", 0.9), ("slide", -8.0), ("grit", 0.8), ("wobble", 2.0), ("wobble_rate", 17.0), ("volume", 0.8)]), ("noise", 340.0, &[("rise", 0.1), ("hold", 0.4), ("fade", 0.8), ("grit", 0.4), ("volume", 0.6)])]).echo(0.4));
    add("horn", Sound::of(&[("saw", 147.0, &[("rise", 0.08), ("hold", 0.4), ("fade", 0.6), ("volume", 0.35)]), ("saw", 220.0, &[("after", 0.25), ("rise", 0.08), ("hold", 0.4), ("fade", 0.8), ("volume", 0.3)])]).echo(0.5));
    add("build", Sound::of(&[("noise", 420.0, &[("fade", 0.10), ("volume", 0.9)]), ("sine", 120.0, &[("slide", -40.0), ("fade", 0.12), ("volume", 0.9)]), ("noise", 900.0, &[("after", 0.12), ("fade", 0.08), ("volume", 0.7)]), ("bell", 780.0, &[("after", 0.20), ("fade", 0.4), ("volume", 0.3)])]));
    add("raise", Sound::of(&[("bell", 587.0, &[("fade", 0.3), ("volume", 0.35)]), ("bell", 740.0, &[("after", 0.08), ("fade", 0.3), ("volume", 0.35)]), ("bell", 988.0, &[("after", 0.16), ("fade", 0.7), ("volume", 0.4)]), ("noise", 500.0, &[("fade", 0.14), ("volume", 0.5)])]));
    add("sell", Sound::of(&[("noise", 300.0, &[("hold", 0.03), ("fade", 0.2), ("volume", 0.8)]), ("bell", 1200.0, &[("after", 0.10), ("fade", 0.2), ("volume", 0.3)]), ("bell", 1500.0, &[("after", 0.17), ("fade", 0.3), ("volume", 0.3)])]));
    add("no", Sound::of(&[("square", 170.0, &[("hold", 0.05), ("fade", 0.05), ("volume", 0.3)]), ("square", 130.0, &[("after", 0.09), ("hold", 0.06), ("fade", 0.07), ("volume", 0.3)])]));
    add("coin", Sound::preset("coin", 3));
    add("move", Sound::of(&[("triangle", 640.0, &[("hold", 0.0), ("fade", 0.03), ("volume", 0.25)])]).echo(0.0));
    add("click", Sound::preset("click", 1));
    add("ouch", Sound::of(&[("sine", 92.0, &[("slide", -24.0), ("hold", 0.05), ("fade", 0.5), ("volume", 1.3)]), ("bell", 220.0, &[("fade", 0.9), ("volume", 0.5)]), ("noise", 300.0, &[("fade", 0.3), ("grit", 0.3), ("volume", 0.8)])]).echo(0.4));
    add("heal", Sound::of(&[("bell", 880.0, &[("rise", 0.03), ("fade", 0.4), ("volume", 0.2)]), ("bell", 1174.0, &[("after", 0.07), ("fade", 0.5), ("volume", 0.2)])]));
    add("win", Sound::preset("win", 0));
    add("lose", Sound::preset("lose", 0));
    add("river", Sound::of(&[("noise", 900.0, &[("rise", 1.0), ("hold", 2.2), ("fade", 1.4), ("wobble", 3.0), ("wobble_rate", 1.1), ("volume", 0.22)])]));
    add("fire", Sound::of(&[("noise", 360.0, &[("rise", 0.4), ("hold", 1.2), ("fade", 0.8), ("grit", 0.5), ("wobble", 5.0), ("wobble_rate", 9.0), ("volume", 0.35)])]));
    add("crickets", Sound::of(&[("sine", 4300.0, &[("rise", 0.05), ("hold", 0.5), ("fade", 0.1), ("wobble", 1.0), ("wobble_rate", 30.0), ("volume", 0.05)]), ("sine", 3900.0, &[("after", 0.9), ("rise", 0.05), ("hold", 0.4), ("fade", 0.1), ("wobble", 1.0), ("wobble_rate", 26.0), ("volume", 0.04)])]));
    p.songs.insert("dusk".into(), Song { arp: [0, 2, 3, 2, 4, 3, 2, 1], arp_voice: "pluck".into(), grit: 0.25, pad: "warm".into(), swing: 0.2, ..Song::new(104.0, 45, "dorian", [1, 1, 4, 4, 6, 6, 7, 5], ["5---3-1-", "2-3-5---", "6---5-4-", "6-------", "a---6-5-", "3-5-6---", "7---5-4-", "5-------"], "flute", "soft") });
    p.songs.insert("siege".into(), Song { arp: [0, 1, 2, 3, 4, 3, 2, 1], arp_voice: "string".into(), grit: 0.6, pump: true, pad: "choir".into(), ..Song::new(126.0, 45, "harmonic", [1, 1, 6, 6, 4, 4, 5, 5], ["1---3-5-", "a---7-5-", "6---4-3-", "4-------", "4---6-a-", "c---b-a-", "7---5-2-", "7-------"], "brass", "factory") });
}

/// What each player has: a hand over the land, with what it is about to build, and a card of the
/// tower it is on.
fn hand() -> Scene {
    scene(n(K::Group, "Hand").runs("hand").of("hands"), |s| {
        let light = |name: &str, model: &str| n(K::Model, name).with("model", model).with("shadow", false).with("airy", true);
        s.add(TOP, light("Tile", "tile"));
        s.add(TOP, light("Ring", "ring"));
        s.add(TOP, light("Disc", "disc"));
        let ghost = s.add(TOP, n(K::Group, "Ghost"));
        s.add(ghost, light("Base", "bow_base_1"));
        s.add(ghost, light("Head", "bow_head_1"));
        s.add(TOP, n(K::Words, "Tag").with("text", "").with("tall", 0.5).with("facing", "camera").with("glow", 1.6));
        let screen = s.add(TOP, n(K::Group, "Screen").hide());
        // What can be built.
        s.add(screen, n(K::Panel, "Shelf").with("anchor", "bottom").with("offset", [0.0, -10.0, 0.0]).with("measure", [500.0, 122.0, 0.0]).with("cover", 0.78).with("round", 14.0));
        s.add(screen, n(K::Slots, "Bar").with("items", "{shelf}").with("many", 6.0).with("columns", 6.0).with("large", 72.0).with("gap", 8.0).with("quick", true).with("anchor", "bottom").with("offset", [0.0, -20.0, 0.0]).with("color", "#1a2234").with("ink", "#ffe08a").with("tall", 20.0));
        for i in 0..6 {
            s.add(screen, n(K::Label, &format!("Key {}", i + 1)).with("text", format!("[tower_{}]", i + 1)).with("anchor", "bottom").with("offset", [i as f32 * 80.0 - 226.0, -80.0, 0.0]).with("tall", 14.0).with("color", "#9ab0c8"));
        }
        s.add(screen, n(K::Label, "About").with("text", "{about}").with("anchor", "bottom").with("offset", [0.0, -112.0, 0.0]).with("tall", 17.0).with("color", "#ffe8c0"));
        // The tower it is on.
        let card = s.add(screen, n(K::Stack, "Card").with("anchor", "bottom right").with("offset", [-18.0, -18.0, 0.0]).with("measure", [292.0, 0.0, 0.0]).with("gap", 7.0).with("pad", 14.0).with("accent", ACCENT).hide());
        s.add(card, n(K::Label, "Name").with("text", "{name}").with("tall", 24.0).with("color", ACCENT).with("loud", true));
        s.add(card, n(K::Label, "Numbers").with("text", "{numbers}").with("tall", 16.0).with("color", "#d0dcec"));
        s.add(card, n(K::Label, "Next").with("text", "{after_next}").with("tall", 16.0).with("color", "#8affb0"));
        let button = |name: &str, text: &str| n(K::Button, name).with("text", text).with("tall", 18.0).with("measure", [264.0, 36.0, 0.0]);
        s.add(card, button("Upgrade", "{upgrade_words}").with("color", "#2a5a3c"));
        s.add(card, button("Aim", "AIM: {aim_words}   [aim]").with("color", "#24344c"));
        s.add(card, button("Sell", "{sell_words}").with("color", "#5a2a30"));
    })
}

/// Everything all of them see.
fn screen(s: &mut Scene) {
    let screen = s.add(TOP, n(K::Group, "Screen").hide());
    s.add(screen, n(K::Panel, "Purse").with("offset", [18.0, 16.0, 0.0]).with("measure", [252.0, 52.0, 0.0]).with("cover", 0.78).with("round", 14.0));
    s.add(screen, n(K::Picture, "Heart").with("sprite", "heart").with("offset", [32.0, 28.0, 0.0]).with("scale", 3.0));
    s.add(screen, n(K::Label, "Lives").with("text", "{lives}").with("offset", [68.0, 42.0, 0.0]).with("tall", 28.0).with("loud", true).with("color", "#ff9a90"));
    s.add(screen, n(K::Picture, "Coin").with("sprite", "coin").with("offset", [136.0, 28.0, 0.0]).with("scale", 3.0));
    s.add(screen, n(K::Label, "Coins").with("text", "{coins}").with("offset", [172.0, 42.0, 0.0]).with("tall", 28.0).with("loud", true).with("color", "#ffd86a"));
    let button = |name: &str, text: &str, wide: f32| n(K::Button, name).with("text", text).with("tall", 18.0).with("measure", [wide, 38.0, 0.0]);
    // Which wave it is and who comes next.
    let next = s.add(screen, n(K::Stack, "Coming").with("anchor", "top").with("offset", [0.0, 12.0, 0.0]).with("way", "across").with("line", "middle").with("gap", 14.0).with("pad", 9.0).with("cover", 0.78));
    s.add(next, n(K::Label, "Wave").with("text", "{wave_words}").with("tall", 20.0).with("loud", true));
    s.add(next, n(K::Slots, "Who").with("items", "{coming}").with("many", 4.0).with("columns", 4.0).with("large", 46.0).with("gap", 5.0).with("color", "#2a2038").with("tall", 15.0));
    s.add(next, button("Next", "{next_words}   [next]", 178.0).with("color", "#6a4418"));
    s.add(screen, n(K::Label, "Hint").with("text", "{hint}").with("anchor", "top").with("offset", [0.0, 96.0, 0.0]).with("tall", 16.0).with("color", "#c8d4e8"));
    let pace = s.add(screen, n(K::Stack, "Pace").with("anchor", "top right").with("offset", [-18.0, 16.0, 0.0]).with("way", "across").with("gap", 8.0).with("cover", 0.0));
    s.add(pace, button("Hold", "{hold_words}   [hold]", 128.0));
    s.add(pace, button("Speed", "X{speed}   [speed]", 96.0));
    let boss = s.add(screen, n(K::Group, "Boss").hide());
    s.add(boss, n(K::Label, "Title").with("text", "{boss_name}").with("anchor", "top").with("offset", [0.0, 124.0, 0.0]).with("tall", 20.0).with("loud", true).with("color", "#ff9ae0"));
    s.add(boss, n(K::Bar, "Life").with("shows", "boss_life").with("most", 1.0).with("anchor", "top").with("offset", [0.0, 144.0, 0.0]).with("measure", [420.0, 12.0, 0.0]).with("color", "#ff4a8a"));
    s.add(screen, n(K::Label, "Tip").with("text", "{tip}").with("anchor", "bottom").with("offset", [0.0, -160.0, 0.0]).with("tall", 20.0).with("color", "#ffe08a"));
}

fn menus(s: &mut Scene) {
    let menu = |name: &str, title: &str| n(K::Menu, name).with("title", title).with("anchor", "middle").with("offset", [0.0; 3]).with("accent", ACCENT);
    let button = |name: &str, text: &str| n(K::Button, name).with("text", text).with("measure", [360.0, 46.0, 0.0]);
    let main = s.add(TOP, menu("Main menu", "HEARTHROAD").with("anchor", "left").with("offset", [80.0, 0.0, 0.0]).with("measure", [400.0, 0.0, 0.0]).with("back", false).with("stops", "me").with("dim", 0.05));
    s.add(main, n(K::Label, "Line").with("text", "THE ROAD LEADS THEM TO YOUR FIRE.\nBUILD BESIDE IT.").with("tall", 18.0).with("color", "#d8c8b0"));
    for (name, about) in [("Easy", "EASY   {easy_best}"), ("Normal", "NORMAL   {normal_best}"), ("Hard", "HARD   {hard_best}")] {
        s.add(main, button(name, about));
    }
    s.add(main, button("How", "HOW TO PLAY").with("does", "open").with("menu", "Help"));
    let help = s.add(TOP, menu("Help", "HOW TO PLAY").with("open", false).with("stops", "me"));
    s.add(help, n(K::Label, "Lines").with("tall", 18.0).with("text", "BUILD WHERE THE GROUND IS MARKED. EACH TOWER IS GOOD AT SOMETHING:\nBOWS HIT ALL, MORTARS HIT MANY, FROST SLOWS, STORMS LEAP FROM ONE TO THE NEXT,\nA SUNGLASS BURNS HOTTER THE LONGER IT HOLDS ONE, A BEACON HELPS THE TOWERS BESIDE IT.\n\nCHOOSE A TOWER TO MAKE IT STRONGER [upgrade], SELL IT [sell] OR SAY WHOM IT AIMS AT [aim].\nCALL THE NEXT WAVE EARLY [next] FOR MORE COINS. [speed] MAKES TIME GO FASTER.\n[hold] STOPS TIME. YOU CAN BUILD WHILE IT STANDS STILL.\nMOTHS FLY PAST THE ROAD. SMALL HITS DO LITTLE TO SHELLS."));
    s.add(help, n(K::Button, "Back").with("text", "BACK").with("does", "shut"));
    let end = s.add(TOP, menu("End", "").with("open", false).with("back", false).with("stops", "me").with("line", "middle").with("measure", [440.0, 0.0, 0.0]).with("dim", 0.35));
    s.add(end, n(K::Label, "Title").with("text", "{end_title}").with("tall", 34.0).with("loud", true).with("color", ACCENT));
    let row = s.add(end, n(K::Stack, "Stars").with("way", "across").with("gap", 14.0).with("cover", 0.0));
    for i in 1..=3 {
        s.add(row, n(K::Picture, &format!("Star {i}")).with("sprite", "no_star").with("scale", 5.0));
    }
    for line in ["{end_how}", "{end_count}", "{end_time}"] {
        s.add(end, n(K::Label, "Words").with("text", line).with("tall", 18.0).with("color", "#d8dcec"));
    }
    s.add(end, button("Again", "PLAY AGAIN"));
    s.add(end, button("Menu", "MAIN MENU"));
}

fn valley(way: &[Vec3], free: &[(i32, i32)]) -> Scene {
    scene(n(K::Group, "Keep").runs("keep"), |s| {
        s.add(TOP, n(K::Sky, "Sky").with("look", "own").with("top", "#1c2860").with("rim", "#5a5a9a").with("song", "dusk").with("heat", 0.15).with("haze", 150.0).with("sun", 2.8).with("fill", 2.7).with("sun_height", 44.0).with("sun_turn", 215.0));
        s.add(TOP, n(K::Camera, "Eye").put(0.0, 29.0, 24.0).turned(-52.0, 0.0, 0.0).with("view", "still").with("wide", 64.0).with("points", true));
        // The land is made twice as large and shown at half its size, so that the banks of its river are soft.
        const FINE: f32 = 2.0;
        let bed: Vec<Vec3> = river().iter().map(|v| *v * FINE).collect();
        s.add(TOP, n(K::Land, "Valley").sized(1.0 / FINE, 1.0 / FINE, 1.0 / FINE).with("wide", 250.0).with("high", 30.0).with("apart", 46.0).with("flat", 60.0).with("seed", 7.0).with("low", "#5a9a58").with("top", "#6a8a7a").with("surface", "ground").with("road", bed).with("road_wide", 1.2 * FINE).with("road_color", "#5a5a50").with("water", WATER * FINE));
        s.add(TOP, n(K::Model, "Road").with("model", "road"));
        s.add(TOP, n(K::Model, "Plots").hide().with("model", "plots").with("shadow", false).with("airy", true).with("color", "#4a6a5c"));
        let bridge = cell(0.0, 2.0);
        let over = (0..200).map(|i| i as f32 * 0.1).min_by(|a, b| off(&river(), Vec3::new(*a, 0.0, bridge.z)).total_cmp(&off(&river(), Vec3::new(*b, 0.0, bridge.z)))).unwrap_or(6.4);
        s.add(TOP, n(K::Model, "Bridge").put(over, 0.02, bridge.z).with("model", "bridge"));
        let lantern = |s: &mut Scene, x: f32, z: f32, turn: f32| {
            let at = cell(x, z);
            let post = s.add(TOP, n(K::Model, "Post").with("model", "post").put(at.x, 0.0, at.z).turned(0.0, turn, 0.0));
            s.add(post, n(K::Lamp, "Light").put(0.7, 1.9, 0.0).with("color", "#ffa850").with("power", 1900.0).with("reach", LANTERN).with("flicker", 0.08));
        };
        // Beside the road, where it bends, and by the bridge.
        for (x, z, turn) in [(4.0, 0.05, -90.0), (7.95, 5.0, 180.0), (1.05, 5.0, 0.0), (6.0, 8.95, 90.0), (10.95, 7.0, 180.0), (11.0, 1.05, -90.0), (16.0, 1.05, -90.0), (17.95, 4.4, 180.0)] {
            lantern(s, x, z, turn);
        }
        let gate = s.add(TOP, n(K::Group, "Gate").put(way[0].x, 0.0, way[0].z));
        s.add(gate, n(K::Model, "Stones").with("model", "portal"));
        s.add(gate, n(K::Model, "Swirl").put(-0.05, 1.75, 0.0).with("model", "swirl").with("shadow", false).with("airy", true));
        s.add(gate, n(K::Lamp, "Glow").put(1.6, 2.0, 0.0).with("color", "#b45aff").with("power", 2400.0).with("reach", LANTERN).with("flicker", 0.2));
        s.add(gate, n(K::Sparks, "Motes").put(0.3, 1.8, 0.0).with("look", "magic").with("color", "#c07aff").with("rate", 16.0).with("spread", 2.6).with("speed", 0.7));
        let end = way[way.len() - 1];
        let home = s.add(TOP, n(K::Group, "Home").put(end.x, 0.0, end.z));
        s.add(home, n(K::Model, "Hall").put(4.2, 0.0, 0.0).with("model", "hall"));
        let fire = s.add(home, n(K::Group, "Hearth").put(0.6, 0.0, 0.0));
        s.add(fire, n(K::Model, "Bowl").with("model", "hearth"));
        s.add(fire, n(K::Lamp, "Glow").put(-0.4, 2.6, 0.6).with("color", "#ff9a40").with("power", 3200.0).with("reach", LANTERN).with("flicker", 0.25));
        s.add(fire, n(K::Sparks, "Flames").put(0.0, 1.5, 0.0).with("look", "fire").with("rate", 34.0).with("spread", 0.5).with("scale", 1.2));
        s.add(home, n(K::Sparks, "Smoke").put(5.1, 5.9, 1.7).with("look", "smoke").with("color", "#6a6c80").with("rate", 5.0).with("spread", 0.3).with("scale", 1.4));
        for (name, x, z) in [("oak", 4.0, 5.2), ("maple", 4.6, -5.4)] {
            s.add(home, n(K::Model, "Tree").put(x, 0.0, z).with("model", name));
        }
        plants(s, way, free);
        s.add(TOP, n(K::Sparks, "Fireflies").put(0.0, 1.2, 0.0).with("look", "magic").with("color", "#ffe08a").with("rate", 9.0).with("spread", 44.0).with("speed", 0.25).with("scale", 0.6));
        for (sound, again, x, z, loud) in [("river", 4.0, over, 0.0, 0.7), ("fire", 2.2, end.x, end.z, 0.5), ("crickets", 3.7, -8.0, 6.0, 0.6)] {
            s.add(TOP, n(K::Sound, sound).put(x, 0.5, z).with("sound", sound).with("again", again).with("volume", loud).with("everywhere", true));
        }
        s.add(TOP, n(K::Start, "Start").with("scene", "hand").with("apart", 0.0));
        screen(s);
        menus(s);
    })
}

/// Trees, stones and what grows between them, and a few lit windows in the hills.
fn plants(s: &mut Scene, way: &[Vec3], free: &[(i32, i32)]) {
    let mut dice = Rng::new(5);
    let river = river();
    for (kind, x, z) in STANDS {
        let (at, k) = (cell(x as f32, z as f32), if kind == "rock" || kind == "ruin" { 0.95 } else if kind == "glowcap" { 1.5 } else { 0.80 });
        s.add(TOP, n(K::Model, kind).with("model", kind).put(at.x, 0.0, at.z).turned(0.0, dice.range(0.0, 360.0), 0.0).sized(k, k, k));
    }
    // (How high the hills are is asked of the land, so that everything stands on it.)
    let land = s.nodes.iter().find(|n| n.kind == K::Land).cloned();
    let relief = land.as_ref().map(oz_lathe::land::Relief::of);
    let ground = |x: f32, z: f32| relief.as_ref().map_or(0.0, |r| r.height(x * 2.0, z * 2.0) * 0.5);
    /// How far trees stand from the places to build on, on each side, in metres.
    const SIDE: f32 = 24.5;
    const BACK: f32 = -12.5;
    const FRONT: f32 = 13.5;
    let mut wood = Vec::new();
    for _ in 0..900 {
        let at = Vec3::new(dice.range(-46.0, 46.0), 0.0, dice.range(-40.0, 19.0));
        let inside = at.x.abs() < SIDE && at.z > BACK && at.z < FRONT;
        // (In front they would stand in the way.)
        let blind = at.z > FRONT && at.x.abs() < 40.0;
        if inside || blind || off(&river, at) < 4.6 || off(way, at) < 4.0 || at.distance(Vec3::new(22.0, 0.0, 4.0)) < 7.5 || wood.iter().any(|w: &Vec3| w.distance(at) < 2.6) {
            continue;
        }
        wood.push(at);
    }
    for (i, at) in wood.iter().take(150).enumerate() {
        let k = dice.range(0.85, 1.5);
        let kind = ["fir", "fir_blue", "fir", "oak", "fir_blue", "maple", "fir", "rock"][i % 8];
        s.add(TOP, n(K::Model, kind).with("model", kind).put(at.x, ground(at.x, at.z) - 0.05, at.z).turned(0.0, dice.range(0.0, 360.0), 0.0).sized(k, k, k));
    }
    for (x, z, turn) in [(-14.0, -19.0, 14.0), (17.5, -17.5, -20.0), (22.5, -20.5, -34.0), (-30.0, -8.0, 60.0)] {
        s.add(TOP, n(K::Model, "House").with("model", "house").put(x, ground(x, z) - 0.1, z).turned(0.0, turn, 0.0).sized(1.15, 1.15, 1.15));
    }
    // Small things where nobody builds, so that they never stand in a tower.
    for _ in 0..150 {
        let at = Vec3::new(dice.range(-24.0, 26.0), 0.0, dice.range(-13.0, 13.6));
        let place = (((at.x / CELL) + (ACROSS - 1) as f32 * 0.5).round() as i32, ((at.z / CELL) + (DOWN - 1) as f32 * 0.5).round() as i32);
        let wet = off(&river, at);
        if free.contains(&place) || off(way, at) < 1.7 || wet < 2.5 || at.x > 17.0 && at.z > -2.0 && at.z < 9.0 {
            continue;
        }
        let kind = if wet < 3.1 { "reeds" } else { ["grass", "flowers", "grass", "grass", "flowers"][dice.below(5)] };
        s.add(TOP, n(K::Model, kind).with("model", kind).with("shadow", false).put(at.x, if wet < 3.1 { -0.35 } else { 0.0 }, at.z).turned(0.0, dice.range(0.0, 360.0), 0.0));
    }
}

/// The whole project.
pub fn make() -> Project {
    let mut p = Project::fresh("HEARTHROAD");
    p.scenes.remove("main");
    p.about.tagline = "THE ROAD LEADS THEM TO YOUR FIRE. BUILD BESIDE IT".into();
    p.about.accent = Vec3::new(1.0, 0.70, 0.35);
    p.about.most = 4;
    p.about.start = "valley".into();
    p.about.song = "dusk".into();
    p.about.own_menu = true;
    p.about.actions = vec![
        Action::new("build", "BUILD, CHOOSE", "BUILDS WHAT IS IN YOUR HAND, OR CHOOSES A TOWER", &["SPACE", "ENTER"], "south"),
        Action::new("point", "BUILD WITH THE MOUSE", "THE SAME, WHERE THE POINTER IS", &["MOUSE_LEFT"], ""),
        Action::new("away", "EMPTY HAND", "LETS GO OF WHAT YOU HAVE CHOSEN", &["MOUSE_RIGHT", "BACKSPACE"], "east"),
        Action::new("upgrade", "MAKE STRONGER", "THE TOWER YOU ARE ON", &["U", "E"], "north"),
        Action::new("sell", "SELL", "PRESS IT TWICE", &["X", "DELETE"], "west"),
        Action::new("aim", "WHOM IT AIMS AT", "THE FIRST, THE STRONGEST OR THE NEAREST", &["G"], "dpad_right"),
        Action::new("next", "NEXT WAVE", "THE EARLIER, THE MORE COINS", &["N"], "right_trigger"),
        Action::new("speed", "SPEED", "ONCE, TWICE, THREE TIMES AS FAST", &["F"], "left_trigger"),
        Action::new("hold", "STOP TIME", "YOU CAN STILL BUILD", &["H"], "dpad_down"),
    ];
    for i in 1..=art::TOWERS.len() {
        p.about.actions.push(Action::new(&format!("tower_{i}"), &format!("TOWER {i}"), "", &[&i.to_string()], ""));
    }
    let way = way();
    let free = free(&way);
    p.models = art::models(&way, ROAD_WIDE, &free.iter().map(|(x, z)| cell(*x as f32, *z as f32)).collect::<Vec<_>>());
    p.sprites = art::sprites(&p.models);
    sounds(&mut p);
    p.scripts.insert("track".into(), track(&way, &free));
    for (name, text) in [("book", include_str!("hearthroad/book.luau")), ("keep", include_str!("hearthroad/keep.luau")), ("hand", include_str!("hearthroad/hand.luau"))] {
        p.scripts.insert(name.into(), text.into());
    }
    p.scenes.insert("hand".into(), hand());
    p.scenes.insert("tower".into(), scene(n(K::Group, "Tower").of("towers"), |s| {
        s.add(TOP, n(K::Model, "Base").with("model", "bow_base_1"));
        s.add(TOP, n(K::Model, "Head").with("model", "bow_head_1"));
    }));
    for kind in art::FOES {
        p.scenes.insert(kind.into(), scene(n(K::Model, kind).of("foes").with("model", kind).with("clip", "walk"), |_| {}));
    }
    for kind in ["arrow", "bomb", "shard", "ray"] {
        p.scenes.insert(kind.into(), scene(n(K::Model, kind).with("model", kind).with("shadow", kind == "bomb").with("airy", kind == "ray"), |_| {}));
    }
    // A bar over somebody's head: dark, and what is left of it in front.
    p.scenes.insert("bar".into(), scene(n(K::Group, "Bar"), |s| {
        s.add(TOP, n(K::Model, "Back").with("model", "bar").with("color", "#0a0a12").with("shadow", false));
        s.add(TOP, n(K::Model, "Fill").with("model", "bar").with("shadow", false).with("glow", 0.6).put(0.0, 0.0, 0.03));
    }));
    p.scenes.insert("valley".into(), valley(&way, &free));
    p
}
