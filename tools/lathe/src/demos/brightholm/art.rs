//! How BRIGHTHOLM looks: the pictures on its blocks, the small ones in the bag, what is held in
//! the hand, and those who live there. All of it is drawn here, pixel by pixel, by rules.

use oz_arcade::sky::hash;
use oz_lathe::{
    assets::{Form as F, Model, Part, Sprite},
    project::Project,
    value::color,
};

/// Pixels along a side of a block, and of a picture in the bag.
const SIDE: i32 = 16;
const ICON: i32 = 24;

type Ink = [u8; 3];

/// A picture while it is drawn.
#[derive(Clone)]
struct Art {
    wide: i32,
    high: i32,
    all: Vec<Option<Ink>>,
}

fn ink(name: &str) -> Ink {
    let c = color(name).unwrap_or(glam::Vec3::ONE);
    [c.x, c.y, c.z].map(|v| (v * 255.0).round() as u8)
}
fn shade(c: Ink, k: f32) -> Ink {
    c.map(|v| (v as f32 * k).clamp(0.0, 255.0) as u8)
}

/// By chance, but always the same for the same place.
fn dice(x: i32, y: i32, seed: u32) -> f32 {
    hash(glam::IVec3::new(x.rem_euclid(SIDE), y.rem_euclid(SIDE), 0), seed)
}
/// Soft blotches so many pixels wide, 0 to 1, that go on from one block to the next.
fn blot(x: i32, y: i32, wide: i32, seed: u32) -> f32 {
    let many = (SIDE / wide).max(1);
    let at = |i: i32, j: i32| hash(glam::IVec3::new(i.rem_euclid(many), j.rem_euclid(many), 1), seed);
    let (i, j) = (x.div_euclid(wide), y.div_euclid(wide));
    let soft = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (soft(x.rem_euclid(wide) as f32 / wide as f32), soft(y.rem_euclid(wide) as f32 / wide as f32));
    let (a, b) = (at(i, j) * (1.0 - u) + at(i + 1, j) * u, at(i, j + 1) * (1.0 - u) + at(i + 1, j + 1) * u);
    a * (1.0 - v) + b * v
}

impl Art {
    /// By a rule: for each pixel the number of an ink; below 0 is nothing.
    fn rule(inks: &[&str], look: impl Fn(i32, i32) -> i32) -> Self {
        let inks: Vec<Ink> = inks.iter().map(|i| ink(i)).collect();
        Self { wide: SIDE, high: SIDE, all: (0..SIDE * SIDE).map(|i| usize::try_from(look(i % SIDE, i / SIDE)).ok().and_then(|k| inks.get(k)).copied()).collect() }
    }
    fn at(&self, x: i32, y: i32) -> Option<Ink> {
        if x < 0 || y < 0 || x >= self.wide || y >= self.high { None } else { self.all[(y * self.wide + x) as usize] }
    }
    /// With another picture over it.
    fn over(mut self, look: impl Fn(i32, i32) -> Option<&'static str>) -> Self {
        for i in 0..self.all.len() as i32 {
            if let Some(name) = look(i % self.wide, i / self.wide) {
                self.all[i as usize] = Some(ink(name));
            }
        }
        self
    }
    /// As a sprite. More colors than one can have become the nearest that are there.
    fn sprite(&self) -> Sprite {
        const LETTERS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
        let mut inks: Vec<Ink> = Vec::new();
        let rows = (0..self.high).map(|y| (0..self.wide).map(|x| {
            let Some(c) = self.at(x, y) else { return '.' };
            let i = inks.iter().position(|i| *i == c).unwrap_or_else(|| {
                if inks.len() < LETTERS.len() {
                    inks.push(c);
                    return inks.len() - 1;
                }
                let far = |i: &Ink| (0..3).map(|k| (i[k] as i32 - c[k] as i32).pow(2)).sum::<i32>();
                (0..inks.len()).min_by_key(|i| far(&inks[*i])).unwrap_or(0)
            });
            LETTERS[i] as char
        }).collect()).collect();
        Sprite { inks: inks.iter().map(|c| glam::Vec3::from(c.map(|v| v as f32 / 255.0))).collect(), frames: vec![rows], reels: Vec::new() }
    }
}

/// A block seen from a corner, for the bag.
fn corner(top: &Art, side: &Art, tall: f32) -> Art {
    let half = ICON / 2;
    let mut out = Art { wide: ICON, high: ICON, all: vec![None; (ICON * ICON) as usize] };
    for y in 0..ICON {
        for x in 0..ICON {
            let (fx, fy) = (x as f32 + 0.5 - half as f32, y as f32 + 0.5);
            // The upper side is a rhombus, twice as wide as high.
            let low = (1.0 - tall) * half as f32;
            let (u, v) = ((fx / half as f32 + (fy - low) / (half as f32 * 0.5)) * 0.5, ((fy - low) / (half as f32 * 0.5) - fx / half as f32) * 0.5);
            let pixel = |t: f32| ((t * SIDE as f32) as i32).clamp(0, SIDE - 1);
            let here = if (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v) {
                top.at(pixel(u), pixel(v)).map(|c| shade(c, 1.06))
            } else {
                let edge = low + half as f32 - fx.abs() * 0.5;
                let down = (fy - edge) / half as f32;
                if (0.0..tall).contains(&down) {
                    let along = if fx < 0.0 { fx / half as f32 + 1.0 } else { fx / half as f32 };
                    side.at(pixel(along), pixel(down)).map(|c| shade(c, if fx < 0.0 { 0.82 } else { 0.62 }))
                } else {
                    None
                }
            };
            out.all[(y * ICON + x) as usize] = here;
        }
    }
    out
}

/// A small block of these pictures, for the hand and for what lies about.
fn cube(top: &Art, side: &Art, tall: f32) -> Model {
    /// Spots along an edge, how large the whole is, and how far spots stand out, in metres.
    const SPOTS: i32 = 8;
    const LARGE: f32 = 0.5;
    const PROUD: f32 = 0.004;
    let spot = LARGE / SPOTS as f32;
    let step = SIDE / SPOTS;
    let mut parts = vec![Part::new(F::Block, [0.0, LARGE * tall * 0.5, 0.0], [LARGE - PROUD, LARGE * tall - PROUD, LARGE - PROUD], &hex(side.at(5, 9).unwrap_or([128; 3])))];
    let mut face = |art: &Art, high: f32, place: &dyn Fn(f32, f32) -> ([f32; 3], [f32; 3])| {
        for row in 0..SPOTS {
            let mut x = 0;
            while x < SPOTS {
                let c = art.at(x * step, row * step);
                let many = (x..SPOTS).take_while(|i| art.at(i * step, row * step) == c).count() as i32;
                if let Some(c) = c {
                    let (at, size) = place((x as f32 + many as f32 * 0.5) * spot - LARGE * 0.5, (row as f32 + 0.5) * spot * high);
                    let long = |v: f32| if v == 1.0 { many as f32 * spot } else if v == 2.0 { spot * high } else { PROUD };
                    parts.push(Part::new(F::Block, at, size.map(long), &hex(c)));
                }
                x += many;
            }
        }
    };
    let (h, top_y) = (LARGE * 0.5, LARGE * tall);
    face(top, 1.0, &|a, b| ([a, top_y, b - h], [1.0, 0.0, 2.0]));
    face(side, tall, &|a, b| ([a, top_y - b, h], [1.0, 2.0, 0.0]));
    face(side, tall, &|a, b| ([-a, top_y - b, -h], [1.0, 2.0, 0.0]));
    face(side, tall, &|a, b| ([h, top_y - b, -a], [0.0, 2.0, 1.0]));
    face(side, tall, &|a, b| ([-h, top_y - b, a], [0.0, 2.0, 1.0]));
    Model::of(parts)
}
fn hex(c: Ink) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

/// Of rows of letters; each stands for an ink, `.` for nothing.
fn drawn(rows: &[&str], inks: &[(char, &str)]) -> Art {
    let wide = rows.iter().map(|r| r.len()).max().unwrap_or(1) as i32;
    let letter = |c: char| inks.iter().find(|i| i.0 == c).map(|i| ink(i.1));
    Art { wide, high: rows.len() as i32, all: rows.iter().flat_map(|r| r.chars().chain(std::iter::repeat('.')).take(wide as usize).map(letter).collect::<Vec<_>>()).collect() }
}

// ---- Blocks -----------------------------------------------------------------------------------

/// Rock with cracks: lighter above an edge, darker below it.
fn rock(inks: [&str; 4], seed: u32) -> Art {
    let deep = move |x: i32, y: i32| blot(x, y, 4, seed) * 0.6 + blot(x, y, 8, seed + 1) * 0.4;
    Art::rule(&inks, move |x, y| {
        let (here, above) = (deep(x, y), deep(x, y - 1));
        if here > 0.5 && above <= 0.5 { 2 } else if here <= 0.5 && above > 0.5 { 3 } else if here > 0.5 { 1 } else if dice(x, y, seed + 2) < 0.06 { 3 } else { 0 }
    })
}
/// Stones laid beside one another, each rounded.
fn cobbles(inks: [&str; 4], seed: u32) -> Art {
    let near = move |x: i32, y: i32| {
        let mut best = [(99.0f32, 0.0f32); 2];
        for j in -1..=4 {
            for i in -1..=4 {
                let (a, b) = (i * 4 + (j & 1) * 2, j * 4);
                let (px, py) = (a as f32 + 1.0 + dice(a, b, seed) * 2.0, b as f32 + 1.0 + dice(a, b, seed + 1) * 2.0);
                let far = ((x as f32 - px).powi(2) + (y as f32 - py).powi(2)).sqrt();
                if far < best[0].0 { best = [(far, y as f32 - py), best[0]] } else if far < best[1].0 { best[1] = (far, 0.0) }
            }
        }
        (best[1].0 - best[0].0, best[0].1)
    };
    Art::rule(&inks, move |x, y| {
        let (gap, low) = near(x, y);
        if gap < 0.75 { 3 } else if low < -0.8 { 2 } else if low > 1.0 { 1 } else { 0 }
    })
}
/// Crumbs of several colors.
fn crumbs(inks: &[&str], seed: u32, rough: f32) -> Art {
    let last = inks.len() as i32 - 1;
    Art::rule(inks, move |x, y| {
        let k = blot(x, y, 4, seed) * 0.55 + dice(x, y, seed + 1) * rough;
        if k < 0.32 { 1 } else if k > 0.82 { last.min(3) } else if k > 0.66 { 2 } else { 0 }
    })
}
/// Lumps of something in rock.
fn ore(lumps: [&'static str; 3], seed: u32) -> Art {
    let deep = move |x: i32, y: i32| blot(x, y, 4, seed) + dice(x, y, seed + 5) * 0.12;
    rock(STONE, 3).over(move |x, y| {
        let (here, above, below) = (deep(x, y) > 0.67, deep(x, y - 1) > 0.67, deep(x, y + 1) > 0.67);
        if here { Some(if !above { lumps[2] } else if !below { lumps[1] } else { lumps[0] }) } else if above { Some("#5c626e") } else { None }
    })
}
const STONE: [&str; 4] = ["#8b919c", "#979da7", "#a9aeb6", "#747a86"];
const SOIL: [&str; 4] = ["#8a5f43", "#77503a", "#9a6e50", "#ab8163"];

fn bark(inks: [&str; 4], seed: u32, rings: bool) -> Art {
    Art::rule(&inks, move |x, y| {
        let wave = x + ((y as f32 / 16.0 * std::f32::consts::TAU).sin() * 0.8 + dice(x / 3, 0, seed)) as i32;
        let gap = wave.rem_euclid(4);
        if rings && dice(x / 4, y, seed + 1) < 0.09 { 3 } else if gap == 0 { 1 } else if gap == 1 { 2 } else { 0 }
    })
}
fn rings(edge: &'static str, inks: [&str; 2]) -> Art {
    Art::rule(&inks, |x, y| (((x as f32 - 7.5).powi(2) + (y as f32 - 7.5).powi(2)).sqrt() * 0.62) as i32 & 1).over(move |x, y| (x == 0 || y == 0 || x == 15 || y == 15).then_some(edge))
}
fn boards(inks: [&str; 4]) -> Art {
    Art::rule(&inks, |x, y| {
        let row = y / 4;
        let seam = (row * 7 + 3) % SIDE;
        if y % 4 == 3 || x == seam && y % 4 != 3 { 3 } else if y % 4 == 0 { 2 } else if dice(x / 5 + row * 3, y, 41) < 0.35 { 1 } else { 0 }
    })
}
fn leaves(inks: [&str; 4], seed: u32, open: f32) -> Art {
    Art::rule(&inks, move |x, y| {
        let k = blot(x, y, 4, seed) * 0.45 + dice(x / 2, y / 2, seed + 1) * 0.35 + dice(x, y, seed + 2) * 0.3;
        if k < open { -1 } else if k < 0.42 { 1 } else if k > 0.76 { 3 } else if k > 0.6 { 2 } else { 0 }
    })
}
fn bricks(inks: [&str; 4]) -> Art {
    Art::rule(&inks, |x, y| {
        let row = y / 4;
        let along = x + (row & 1) * 4;
        if y % 4 == 3 || along % 8 == 7 { 3 } else if y % 4 == 0 { 2 } else if dice(along / 8, row, 9) < 0.4 { 1 } else { 0 }
    })
}
/// Grass that hangs over the edge of what is under it.
fn fringe(under: Art, inks: [&'static str; 3], seed: u32) -> Art {
    under.over(move |x, y| {
        let deep = 3 + (dice(x, 0, seed) * 3.4) as i32;
        if y < deep { Some(if y == 0 { inks[2] } else if y == deep - 1 { inks[1] } else { inks[0] }) } else { None }
    })
}
fn turf_top(inks: &[&str; 4], seed: u32) -> Art {
    // (Short strokes, as of a brush.)
    Art::rule(inks, move |x, y| {
        let stroke = dice(x, y / 3, seed) * 0.6 + blot(x, y, 8, seed + 1) * 0.5;
        if stroke < 0.36 { 1 } else if stroke > 0.84 { 3 } else if stroke > 0.64 { 2 } else { 0 }
    })
}
fn bench_top() -> Art {
    boards(PLANK).over(|x, y| {
        if x == 0 || y == 0 || x == 15 || y == 15 { return Some("#6e4a2c") }
        match (x, y) {
            (3..=9, 4) => Some("#c4ccd6"),
            (3..=9, 5) if x % 2 == 0 => Some("#8a94a2"),
            (10..=12, 3..=5) => Some("#7a3f2c"),
            (4..=5, 9..=12) => Some("#7a3f2c"),
            (2..=7, 8) => Some("#8a94a2"),
            (11..=12, 9..=12) => Some("#e8dcc0"),
            _ => None,
        }
    })
}
fn bench_side() -> Art {
    boards(PLANK).over(|x, y| {
        if y < 3 { return Some(if y == 2 { "#6e4a2c" } else { "#c89a62" }) }
        if !(2..=13).contains(&x) { return Some("#8a5f3a") }
        ((5..=10).contains(&y) && (4..=11).contains(&x)).then_some(if y == 5 { "#4a3020" } else if (7..=8).contains(&x) && y == 8 { "#e0c078" } else { "#9a6e42" })
    })
}
fn kiln_front(lit: bool) -> Art {
    cobbles(["#7c828e", "#6c727e", "#9aa0aa", "#525864"], 12).over(move |x, y| {
        let mouth = ((x as f32 - 7.5) / 4.6).powi(2) + ((y as f32 - 14.5) / 8.0).powi(2);
        if mouth < 1.0 && y < 15 {
            return Some(if !lit { if y == 14 { "#2c2420" } else { "#17141a" } } else if y > 12 { "#ffe08a" } else if y > 10 || dice(x, y, 8) > 0.5 { "#ff9a3a" } else { "#c8401c" });
        }
        (mouth < 1.55 && y < 15).then_some("#a8644a")
    })
}
const PLANK: [&str; 4] = ["#b98a54", "#ad7e4a", "#caa06a", "#8a5f38"];
const LEAF: [&str; 4] = ["#4c8f3c", "#3a7634", "#62a848", "#86c25a"];

/// All pictures of blocks, by what they are called.
fn blocks() -> Vec<(&'static str, Art)> {
    let soil = || crumbs(&SOIL, 5, 0.5);
    let grass = ["#6aa84a", "#5a9640", "#7cba56", "#92cc66"];
    let plant = |rows: &[&str], inks: &[(char, &str)]| drawn(rows, inks);
    let stem = [('g', "#5a9640"), ('d', "#44803a"), ('l', "#86c25a")];
    let with = |more: &[(char, &'static str)]| stem.iter().copied().chain(more.iter().copied()).collect::<Vec<_>>();
    let glass = Art::rule(&["#d8f0f4", "#ffffff"], |x, y| {
        let edge = x == 0 || y == 0 || x == 15 || y == 15;
        if edge { 0 } else if (x + y == 9 || x + y == 10) && x > 1 && y > 1 || x + y == 22 && x > 8 { 1 } else { -1 }
    });
    vec![
        ("x_turf", turf_top(&grass, 11)), ("x_turf_side", fringe(soil(), ["#6aa84a", "#4f8a3a", "#7cba56"], 13)), ("x_soil", soil()),
        ("x_heath", turf_top(&["#a88a4c", "#96783e", "#b89c5c", "#c86a5a"], 15)), ("x_heath_side", fringe(soil(), ["#a88a4c", "#8a6c38", "#b89c5c"], 17)),
        ("x_snow", crumbs(&["#eef4fa", "#e0eaf4", "#f8fcff"], 19, 0.4)), ("x_snow_side", fringe(soil(), ["#eef4fa", "#d2e0ee", "#ffffff"], 21)),
        ("x_sand", crumbs(&["#e2cd98", "#d8c08a", "#ecdaaa", "#c8ae78"], 23, 0.5)), ("x_gravel", cobbles(["#9a958f", "#88837e", "#b4aea6", "#6c6864"], 25)), ("x_clay", crumbs(&["#a4b0bc", "#98a4b2", "#b0bcc8"], 27, 0.2)),
        ("x_stone", rock(STONE, 3)), ("x_rubble", cobbles(["#868c98", "#767c88", "#a2a8b2", "#5a606c"], 7)), ("x_heart", rock(["#2e2c3c", "#38364a", "#484660", "#201e2c"], 31)),
        ("x_coal", ore(["#2c2c34", "#1c1c22", "#4c4c58"], 33)), ("x_copper", ore(["#d8804a", "#a8583a", "#f4aa70"], 36)), ("x_iron", ore(["#d8c4b0", "#a89484", "#f4e8da"], 39)), ("x_sunstone", ore(["#ffc83a", "#f08a1e", "#fff0a0"], 42)),
        ("x_log", bark(["#7a5638", "#5e4029", "#8c6644", "#4c3322"], 45, false)), ("x_log_top", rings("#6a4a30", ["#c89a62", "#b08450"])),
        ("x_pine", bark(["#6a4438", "#50322a", "#7c5444", "#3e2620"], 47, false)), ("x_pine_top", rings("#50322a", ["#b88458", "#a07048"])),
        ("x_birch", bark(["#e4e0d4", "#d0cabc", "#f0ece2", "#4a443e"], 49, true)), ("x_birch_top", rings("#d0cabc", ["#dcc08c", "#c8a874"])),
        ("x_leaves", leaves(LEAF, 51, 0.27)), ("x_needles", leaves(["#2f6a4e", "#245640", "#3e8060", "#549a74"], 53, 0.24)), ("x_gold", leaves(["#d89a34", "#b87a28", "#ecb84a", "#f8d870"], 55, 0.27)),
        ("x_planks", boards(PLANK)), ("x_brick", bricks(["#b0604a", "#a2553f", "#c67a60", "#d8c8b4"])), ("x_smooth", Art::rule(&["#a2a8b2", "#8a909c", "#b8bec6"], |x, y| if x == 15 || y == 15 { 1 } else if x == 0 || y == 0 { 2 } else { 0 })),
        ("x_white", crumbs(&["#ece6da", "#e6dfd3", "#f0ebe1"], 57, 0.3)), ("x_red", crumbs(&["#c8463c", "#c04138", "#ce4d42"], 57, 0.3)), ("x_glass", glass),
        ("x_moss", crumbs(&["#7a9a5a", "#6a8a4e", "#8cac6a", "#a4c280"], 59, 0.6)), ("x_bench_top", bench_top()), ("x_bench", bench_side()), ("x_kiln", kiln_front(true)), ("x_kiln_top", rock(["#7c828e", "#868c98", "#9aa0aa", "#5c626e"], 61)),
        ("x_water", Art::rule(&["#2f78b8", "#3a86c4", "#5ea6d8"], |x, y| {
            let wave = ((x as f32 / 16.0 * std::f32::consts::TAU + (y / 4) as f32 * 2.4).sin() * 1.4) as i32;
            if (y + wave).rem_euclid(8) == 0 && dice(x / 4, y / 8, 63) > 0.3 { 2 } else if blot(x, y, 8, 64) > 0.55 { 1 } else { 0 }
        })),
        ("x_socket", rock(["#54506a", "#605c78", "#76728e", "#3e3a50"], 65).over(|x, y| {
            let far = (x as f32 - 7.5).abs().max((y as f32 - 7.5).abs());
            if (4.0..5.0).contains(&far) { Some("#e8b84a") } else if far < 4.0 { Some("#1e1c28") } else { None }
        })),
        ("x_grass", plant(&["................", "................", "................", "................", ".....l..........", "..l..g.....l....", "..g..g..l..g..l.", "..g..g..g..g..g.", "..dg.g..g.gg.g..", "...g.dg.g.g..g..", "...d..g.g.g.g...", "...gg.g.d.g.g...", "....g.d.g.d.d...", "....d.g.g.g.g...", "....g.g.d.g.d...", "....d.d.d.d.d..."], &stem)),
        ("x_flower_red", plant(&["................", "................", "................", "......rr........", ".....rRRr.......", ".....rRyr...rr..", "......rr...rRRr.", "......g....ryRr.", "......g.....rr..", "......g..l..g...", "...l..g.l...g...", "...gl.g.g..g....", "....g.dg..gg....", "....gdg..g......", ".....gg.g.......", "......dd........"], &with(&[('r', "#e0483c"), ('R', "#ff7a5a"), ('y', "#ffe070")]))),
        ("x_flower_blue", plant(&["................", "................", "....b...........", "...bBb....b.....", "....b....bBb....", "....g.....b.....", "...bg..b..g..b..", "..bBb.bBb.g.bBb.", "...bg..b..g..b..", "....g..g..g..g..", ".l..g..g..g.g...", ".gl.dg.g.g..g...", "..g..g.g.g.g....", "..dg.g.d.dg.....", "...g.dg.gg......", "....dd.dd......."], &with(&[('b', "#5a7ae8"), ('B', "#a8c0ff")]))),
        ("x_mushroom", plant(&["................", "................", "................", "................", "................", "................", "................", "......cccc......", "....ccCccCcc....", "...ccccccccCc...", "...pp.wwww.pp...", "......wWWw......", "..cc..wWWw......", ".cCcc.wWWw......", "..ww..wWWw......", "..ww..wwww......"], &[('c', "#48b8a8"), ('C', "#c0fff0"), ('p', "#2c7a74"), ('w', "#d8d4c4"), ('W', "#f0ece0")])),
        ("x_bush", plant(&["................", "................", "................", "................", ".....l...ll.....", "...lggl.lggl....", "..lgddgggddgl...", ".lgdgggdgggdgl..", ".gdgglgggdgggg..", ".ggdgggglggdgg..", "..gggdgggggggd..", ".dgglggdglggdg..", "..dggggggdggd...", "...ddgdggddd....", ".....dd.dd......", ".....d...d......"], &stem)),
        ("x_bush_ripe", plant(&["................", "................", "................", "................", ".....l...ll.....", "...lggl.lgrl....", "..lgdRgggdRrl...", ".lgdrrgdgggdgl..", ".gdgglgggdgRgg..", ".gRdgggglggrrg..", "..rrgdgRgggggd..", ".dgglggrrggRdg..", "..dgggggdgrrd...", "...ddgdggddd....", ".....dd.dd......", ".....d...d......"], &with(&[('r', "#c8305a"), ('R', "#ff7a96")]))),
        ("x_sapling", plant(&["................", "................", "................", "................", "......ll........", ".....lggl.l.....", "....lggdglgl....", "....gdgggdgg....", ".....gglggd.....", "......dgd.......", ".......b........", "...l...b..l.....", "....gl.b.g......", ".....dgbg.......", ".......b........", ".......b........"], &with(&[('b', "#7a5638")]))),
        ("x_wheat_1", plant(&["................", "................", "................", "................", "................", "................", "................", "................", "................", "................", "................", "..l....l....l...", "..g.l..g.l..g.l.", "..gg...gg...gg..", "..g....g....g...", "..d....d....d..."], &stem)),
        ("x_wheat_2", plant(&["................", "................", "................", "................", "................", "................", "..l....l....l...", ".lg...lg...lg...", "..g.l..g.l..g.l.", "..gg...gg...gg..", ".lg...lg...lg...", "..g.l..g.l..g.l.", "..gg...gg...gg..", "..g....g....g...", "..g....g....g...", "..d....d....d..."], &stem)),
        ("x_wheat_3", plant(&["................", "..y....y....y...", ".yYy..yYy..yYy..", ".yYy..yYy..yYy..", ".yYy..yYy..yYy..", "..y....y....y...", "..o.y..o.y..o.y.", "..oy...oy...oy..", "..o....o....o...", ".yo...yo...yo...", "..o....o....o...", "..o.y..o.y..o.y.", "..oy...oy...oy..", "..o....o....o...", "..o....o....o...", "..o....o....o..."], &[('y', "#d8ac3c"), ('Y', "#f8dc7a"), ('o', "#b88c34")])),
    ]
}

// ---- Things -----------------------------------------------------------------------------------

const HANDLE: [(char, &str); 2] = [('h', "#8a5f38"), ('H', "#b98a54")];

fn tools() -> Vec<(String, Art)> {
    let kinds: [(&str, &[&str]); 4] = [
        ("pick", &["................", ".....mmmmm......", "....mMMMMMm.....", "...d....hHMm....", ".......hH.mMm...", "......hH...mMm..", ".....hH.....mMm.", "....hH......mMm.", "...hH........mM.", "..hH.........mM.", ".hH..........dm.", "hH............d.", "h..............."]),
        ("axe", &["................", ".......mm.......", "......mMMm......", ".....mMMMMhH....", ".....mMMMhHm....", ".....mMMhHMm....", "......mhHMm.....", "......hHmd......", ".....hH.........", "....hH..........", "...hH...........", "..hH............", ".hH.............", ".h.............."]),
        ("spade", &["................", "..........mmm...", ".........mMMMm..", ".........MMMMm..", ".........MMMMm..", "........hHMMd...", ".......hH.d.....", "......hH........", ".....hH.........", "....hH..........", "...hH...........", "..hH............", ".hh............."]),
        ("blade", &["................", ".............mm.", "............mMm.", "...........mMm..", "..........mMm...", ".........mMm....", "........mMm.....", "...d...mMm......", "...md.mMm.......", "....mdMm........", ".....md.........", "....hHmd........", "...hH..dd.......", "..hH............", ".h.............."]),
    ];
    let metals = [("wood", ["#a87a48", "#d0a468", "#7a5230"]), ("stone", ["#868c98", "#b4bac4", "#5c626e"]), ("iron", ["#b8c0cc", "#f0f4f8", "#7c8694"]), ("sun", ["#f0a02a", "#fff0a0", "#c06a18"])];
    metals.iter().flat_map(|(metal, [m, light, dark])| kinds.iter().map(move |(kind, rows)| {
        let inks: Vec<(char, &str)> = HANDLE.into_iter().chain([('m', *m), ('M', *light), ('d', *dark)]).collect();
        (format!("{metal}_{kind}"), drawn(rows, &inks))
    })).collect()
}

fn things() -> Vec<(&'static str, Art)> {
    let bar = |m: &'static str, l: &'static str, d: &'static str| drawn(&["................", "................", "................", "................", ".......mmmmmmm..", "......mLLLLLLmd.", ".....mLLLLLLmmd.", "....mmmmmmmmmmd.", "....mmmmmmmmmdd.", "....mmmmmmmmmd..", "....dddddddddd..", "................"], &[('m', m), ('L', l), ('d', d)]);
    let lump = |m: &'static str, l: &'static str, d: &'static str| drawn(&["................", "................", "................", ".....mmm........", "....mLLmm.......", "...mLLmmmd.mm...", "...mLmmmmdmLmm..", "...mmmmmddmmmmd.", "....mmmddLmmmdd.", "....dddmLmmmmd..", "......mmmmmdd...", ".......dddd.....", "................"], &[('m', m), ('L', l), ('d', d)]);
    vec![
        ("stick", drawn(&["................", "................", "............hH..", "...........hH...", "..........hH....", ".........hH.....", "........hH......", ".......hH.......", "......hH........", ".....hH.........", "....hH..........", "...hH...........", "...h............"], &HANDLE)),
        ("coal", lump("#2c2c34", "#5c5c6a", "#17171c")), ("copper", lump("#d8804a", "#f8b88a", "#9a5034")), ("iron", lump("#cbb6a4", "#f0e4d8", "#94806e")),
        ("copper_bar", bar("#d8804a", "#ffb48a", "#9a5034")), ("iron_bar", bar("#b8c0cc", "#f4f8fc", "#7c8694")),
        ("sunstone", drawn(&["................", "................", ".......yy.......", "......yYYo......", ".....yYWYyo.....", "....yYWYyyoo....", "...yYYYyyyooo...", "...yyyyyyoood...", "....yyyyoood....", ".....yyoood.....", "......oood......", ".......dd.......", "................"], &[('y', "#ffc83a"), ('Y', "#ffe88a"), ('W', "#ffffff"), ('o', "#f08a1e"), ('d', "#b85c14")])),
        ("meat", drawn(&["................", "................", ".....rrrrr......", "...rrpPPprr.....", "..rrpPPPPprr....", "..rppPPPpprr....", "..rrpppppprr....", "...rrrppprrr....", "....rrrrrrwww...", "......rrr.wWWw..", "..........wWw...", "...........w....", "................"], &[('r', "#b03a44"), ('p', "#e07078"), ('P', "#f8a8a4"), ('w', "#d8d0c0"), ('W', "#ffffff")])),
        ("roast", drawn(&["................", "................", ".....rrrrr......", "...rrpPPprr.....", "..rrpPPPPprr....", "..rppPPPpprr....", "..rrpppppprr....", "...rrrppprrr....", "....rrrrrrwww...", "......rrr.wWWw..", "..........wWw...", "...........w....", "................"], &[('r', "#74401e"), ('p', "#a8642e"), ('P', "#d89a54"), ('w', "#d8d0c0"), ('W', "#ffffff")])),
        ("moss", drawn(&["................", "................", ".....mmmm.......", "...mmLLmmmm.....", "..mLLmmLLmmm....", "..mLmmLLmmmdm...", ".mmmmmmmmLmmd...", ".mLLmmdmLLmmd...", "..mmmddmmmmdd...", "..dmmmmmdmmd....", "...ddmmdddd.....", ".....ddd........", "................"], &[('m', "#7a9a5a"), ('L', "#a4c280"), ('d', "#55703e")])),
        ("grain", drawn(&["................", "...........yy...", "....y.....yYy...", "...yYy...yYyo...", "...yYyo..yYy.y..", "....yYy.yYyoyYy.", ".y...yYoyYy.yYy.", "yYy...yoYy.yYy..", "yYyy..yoo.yYy...", ".yYYyyooyyYy....", "..yyYyoooyy.....", "......oo........", ".....oo.........", "....oo.........."], &[('y', "#d8ac3c"), ('Y', "#f8dc7a"), ('o', "#a87a2c")])),
        ("bread", drawn(&["................", "................", "................", "......bbbbbb....", "....bbBBbBBbb...", "...bBBbBBbBBbb..", "..bBBbBBbBBbbd..", "..bbbbbbbbbbbd..", "..bbbbbbbbbbdd..", "...ddddddddd....", "................"], &[('b', "#c08438"), ('B', "#eec07a"), ('d', "#8a5824")])),
        ("berries", drawn(&["................", ".......g........", "......ggg.......", "....rr.g.rr.....", "...rRrrgrRrr....", "...rrrrrrrrr....", "....rrRrrrr.....", ".....rrrRrrd....", "....rRrrrrrd....", "....rrrd.dd.....", ".....dd.........", "................"], &[('r', "#c8305a"), ('R', "#ff9ab0"), ('d', "#80203c"), ('g', "#5a9640")])),
        ("seeds", drawn(&["................", "................", "................", "....s.....s.....", "...sSs...sSs....", "...sSs...sSs....", "....s..s..s.....", "......sSs.......", "..s...sSs...s...", ".sSs...s...sSs..", ".sSs.......sSs..", "..s.........s...", "................"], &[('s', "#6a8a3a"), ('S', "#c0d878")])),
        ("torch", drawn(&["................", ".......y........", "......yYy.......", "......yWYo......", ".....oYWYo......", "......oYo.......", ".......h........", "......hHh.......", "......hHh.......", "......hHh.......", "......hHh.......", "......hHh.......", "......hHh.......", "......hhh......."], &[('h', "#7a5230"), ('H', "#b98a54"), ('y', "#ffb43a"), ('Y', "#ffe070"), ('W', "#ffffff"), ('o', "#ff7a1e")])),
        ("lantern", drawn(&["................", ".......cc.......", "......c..c......", ".....cccccc.....", "....cCCCCCCc....", "....cyYYYYyc....", "....cYWWWWYc....", "....cYWWWWYc....", "....cyYYYYyc....", "....cCCCCCCc....", ".....cccccc.....", "................"], &[('c', "#8a4a30"), ('C', "#d8804a"), ('y', "#ffb43a"), ('Y', "#ffe070"), ('W', "#ffffff")])),
        ("door", drawn(&["....dddddddd....", "....dpPpPpPd....", "....dgGdgGpd....", "....dgGdgGpd....", "....dddddddd....", "....dpPpPpPd....", "....dpPpPpPd....", "....dpPpPyPd....", "....dpPpPpPd....", "....dpPpPpPd....", "....dddddddd....", "....dpPpPpPd....", "....dpPpPpPd....", "....dddddddd...."], &[('d', "#6e4a2c"), ('p', "#ad7e4a"), ('P', "#caa06a"), ('g', "#a8d8e8"), ('G', "#e0f4fa"), ('y', "#f0c040")])),
        ("bedroll", drawn(&["................", "................", "................", "................", ".........wwww...", ".......rrwWWWw..", ".....rrRRrwwwd..", "...rrRRRRRrrdd..", "..rRRRRRRrrdd...", "..rrRRRrrddd....", "..drrrrddd......", "...dddd.........", "................"], &[('r', "#4c7a9a"), ('R', "#78aac8"), ('w', "#d8d0c0"), ('W', "#ffffff"), ('d', "#34546c")])),
        ("chest", drawn(&["................", "................", "...dddddddddd...", "..dpPPPPPPPPpd..", "..dpppppppppPd..", "..dpppppppppPd..", "..ddddcccddddd..", "..dpppcyCppppd..", "..dpppcccppppd..", "..dpppppppppPd..", "..dpppppppppPd..", "..dddddddddddd..", "................"], &[('d', "#6e4a2c"), ('p', "#ad7e4a"), ('P', "#caa06a"), ('c', "#d8804a"), ('C', "#8a4a30"), ('y', "#ffe070")])),
        ("great_lamp", drawn(&[".......cc.......", "......cCCc......", ".....cccccc.....", "....cyYYYYyc....", "...cyYWWWWYyc...", "...cYWWWWWWYc...", "...cYWWWWWWYc...", "...cYWWWWWWYc...", "...cYWWWWWWYc...", "...cyYWWWWYyc...", "....cyYYYYyc....", ".....cccccc.....", "....cCCCCCCc....", "...cccccccccc..."], &[('c', "#a8583a"), ('C', "#f4aa70"), ('y', "#ffb43a"), ('Y', "#ffe070"), ('W', "#fffbe8")])),
        ("heart", drawn(&[".rr..rr.", "rRRrrrrr", "rRrrrrrd", "rrrrrrrd", ".rrrrrd.", "..rrrd..", "...rd..."], &[('r', "#e8404c"), ('R', "#ffb0b0"), ('d', "#a02438")])),
        ("heart_half", drawn(&[".rr..kk.", "rRRrkkkk", "rRrrkkkk", "rrrrkkkk", ".rrrkkk.", "..rrkk..", "...rk..."], &[('r', "#e8404c"), ('R', "#ffb0b0"), ('k', "#2c2430")])),
        ("loaf", drawn(&["..bbbb..", ".bBBBBb.", "bBBbBBbd", "bBbBBbbd", "bbbbbbbd", ".dddddd.", "........"], &[('b', "#d8984a"), ('B', "#f8d08a"), ('d', "#94602c")])),
        ("loaf_half", drawn(&["..bbkk..", ".bBBkkk.", "bBBbkkkk", "bBbBkkkk", "bbbbkkkk", ".dddkkk.", "........"], &[('b', "#d8984a"), ('B', "#f8d08a"), ('d', "#94602c"), ('k', "#2c2430")])),
        ("heart_gone", drawn(&[".kk..kk.", "kkkkkkkk", "kkkkkkkk", "kkkkkkkk", ".kkkkkk.", "..kkkk..", "...kk..."], &[('k', "#2c2430")])),
        ("loaf_gone", drawn(&["..kkkk..", ".kkkkkk.", "kkkkkkkk", "kkkkkkkk", "kkkkkkkk", ".kkkkkk.", "........"], &[('k', "#2c2430")])),
        ("bubble", drawn(&["..bbbb..", ".b.WW.b.", "b.W....b", "b......b", "b......b", ".b....b.", "..bbbb.."], &[('b', "#8ad8f8"), ('W', "#ffffff")])),
    ]
}

/// Blocks that can be in the bag: their name, the pictures above and around, how high they are.
const PACKED: &[(&str, &str, &str, f32)] = &[
    ("turf", "x_turf", "x_turf_side", 1.0), ("heath", "x_heath", "x_heath_side", 1.0), ("snow", "x_snow", "x_snow_side", 1.0), ("soil", "x_soil", "x_soil", 1.0), ("sand", "x_sand", "x_sand", 1.0), ("gravel", "x_gravel", "x_gravel", 1.0), ("clay", "x_clay", "x_clay", 1.0),
    ("stone", "x_stone", "x_stone", 1.0), ("rubble", "x_rubble", "x_rubble", 1.0), ("smooth", "x_smooth", "x_smooth", 1.0), ("brick", "x_brick", "x_brick", 1.0), ("white", "x_white", "x_white", 1.0), ("red", "x_red", "x_red", 1.0),
    ("log", "x_log_top", "x_log", 1.0), ("pine", "x_pine_top", "x_pine", 1.0), ("birch", "x_birch_top", "x_birch", 1.0), ("planks", "x_planks", "x_planks", 1.0), ("leaves", "x_leaves", "x_leaves", 1.0), ("needles", "x_needles", "x_needles", 1.0), ("gold", "x_gold", "x_gold", 1.0),
    ("glass", "x_glass", "x_glass", 1.0), ("moss_block", "x_moss", "x_moss", 1.0), ("workbench", "x_bench_top", "x_bench", 1.0), ("kiln", "x_kiln_top", "x_kiln", 1.0), ("slab", "x_smooth", "x_smooth", 0.5), ("stairs", "x_planks", "x_planks", 0.75), ("fence", "x_planks", "x_planks", 0.9),
];
/// What is in the bag as the picture that stands in the world.
const FLAT: [(&str, &str); 6] = [("grass", "x_grass"), ("flower_red", "x_flower_red"), ("flower_blue", "x_flower_blue"), ("mushroom", "x_mushroom"), ("sapling", "x_sapling"), ("bush", "x_bush")];

// ---- Models -----------------------------------------------------------------------------------

/// Lines around a block, for the one that is meant.
fn frame() -> Model {
    /// A hair larger than a cell; and how thick the lines are.
    const HALF: f32 = 0.504;
    const THIN: f32 = 0.014;
    let mut parts = Vec::new();
    for (a, b) in [(-HALF, -HALF), (-HALF, HALF), (HALF, -HALF), (HALF, HALF)] {
        for (at, size) in [([a, b, 0.0], [THIN, THIN, 1.0]), ([a, 0.0, b], [THIN, 1.0, THIN]), ([0.0, a, b], [1.0, THIN, THIN])] {
            parts.push(Part::new(F::Block, at, size, "#14121c"));
        }
    }
    Model::of(parts)
}
/// Cracks on all sides of a block; the longer one digs, the more there are.
fn cracks(stage: i32) -> Model {
    const PIECES: i32 = 5;
    const OUT: f32 = 0.504;
    let mut parts = Vec::new();
    for side in 0..6 {
        for line in 0..=stage {
            let seed = (side * 31 + line * 7) as u32;
            let roll = |n: i32| hash(glam::IVec3::new(n, side, line), seed);
            let (mut u, mut v) = ((roll(1) - 0.5) * 0.35, (roll(2) - 0.5) * 0.35);
            let mut way = roll(3) * std::f32::consts::TAU;
            for piece in 0..PIECES {
                way += (roll(10 + piece) - 0.5) * 1.8;
                let long = 0.09 + roll(20 + piece) * 0.06;
                let (nu, nv) = ((u + way.cos() * long).clamp(-0.48, 0.48), (v + way.sin() * long).clamp(-0.48, 0.48));
                let (mu, mv, turn) = ((u + nu) * 0.5, (v + nv) * 0.5, (nv - v).atan2(nu - u).to_degrees());
                let size = [((nu - u).powi(2) + (nv - v).powi(2)).sqrt() + 0.02, 0.026 - piece as f32 * 0.002, 0.006];
                let part = |at: [f32; 3]| Part::new(F::Block, at, size, "#16141c");
                parts.push(match side {
                    0 => part([mu, mv, OUT]).turned(0.0, 0.0, turn),
                    1 => part([-mu, mv, -OUT]).turned(0.0, 180.0, turn),
                    2 => part([OUT, mv, -mu]).turned(0.0, 90.0, turn),
                    3 => part([-OUT, mv, mu]).turned(0.0, -90.0, turn),
                    4 => part([mu, OUT, -mv]).turned(-90.0, 0.0, turn),
                    _ => part([mu, -OUT, mv]).turned(90.0, 0.0, turn),
                });
                (u, v) = (nu, nv);
            }
        }
    }
    Model::of(parts)
}

fn furniture() -> Vec<(&'static str, Model)> {
    let b = |at: [f32; 3], size: [f32; 3], ink: &str| Part::new(F::Block, at, size, ink);
    let torch = |lean: f32, back: f32, up: f32| {
        // (It leans on a wall that is at +z.)
        let (sin, cos) = lean.to_radians().sin_cos();
        let along = |y: f32| [0.0, up + y * cos, back - y * sin];
        vec![b(along(0.26), [0.10, 0.52, 0.10], "#8a5f38").of("grain").turned(-lean, 0.0, 0.0), b(along(0.55), [0.125, 0.10, 0.125], "#4a3424").turned(-lean, 0.0, 0.0), b(along(0.65), [0.13, 0.13, 0.13], "#ffb03a").lit(5.0).turned(-lean, 45.0, 0.0), b(along(0.75), [0.07, 0.10, 0.07], "#ffe890").lit(8.0).turned(-lean, 0.0, 0.0)]
    };
    let door = |open: bool, top: bool| {
        let turned = |p: Part| if open { let mut q = p; q.at = glam::Vec3::new(-0.42 , q.at.y, 0.5 + q.at.x - 0.06); q.size = glam::Vec3::new(q.size.z, q.size.y, q.size.x); q } else { p };
        let mut parts = vec![b([-0.43, 0.5, 0.0], [0.14, 1.0, 0.13], "#8a5f38").of("grain"), b([0.43, 0.5, 0.0], [0.14, 1.0, 0.13], "#8a5f38").of("grain")];
        if top {
            parts.extend([b([0.0, 0.94, 0.0], [0.74, 0.12, 0.13], "#8a5f38").of("grain"), b([0.0, 0.14, 0.0], [0.74, 0.28, 0.10], "#b98a54").of("planks"), b([0.0, 0.58, 0.0], [0.05, 0.62, 0.11], "#8a5f38"), b([0.0, 0.58, 0.0], [0.74, 0.60, 0.03], "#bfe4ee").of("enamel")]);
        } else {
            parts.extend([b([0.0, 0.06, 0.0], [0.74, 0.12, 0.13], "#8a5f38").of("grain"), b([0.0, 0.56, 0.0], [0.74, 0.88, 0.10], "#b98a54").of("planks"), b([0.32, 0.80, -0.09], [0.07, 0.07, 0.08], "#f0c040").of("panel"), b([0.32, 0.80, 0.09], [0.07, 0.07, 0.08], "#f0c040").of("panel")]);
        }
        Model::of(parts.into_iter().map(turned).collect())
    };
    let mut lantern = vec![b([0.0, 0.05, 0.0], [0.38, 0.10, 0.38], "#a8583a").of("panel"), b([0.0, 0.27, 0.0], [0.26, 0.32, 0.26], "#ffd070").lit(4.5), b([0.0, 0.48, 0.0], [0.38, 0.09, 0.38], "#a8583a").of("panel"), b([0.0, 0.56, 0.0], [0.20, 0.08, 0.20], "#d8804a").of("panel")];
    lantern.extend([(-0.16, -0.16), (0.16, -0.16), (-0.16, 0.16), (0.16, 0.16)].map(|(x, z)| b([x, 0.27, z], [0.05, 0.34, 0.05], "#a8583a")));
    let mut lamp = vec![b([0.0, 0.07, 0.0], [0.86, 0.14, 0.86], "#a8583a").of("panel"), Part::new(F::Ball, [0.0, 0.50, 0.0], [0.56, 0.62, 0.56], "#ffd860").lit(7.0), b([0.0, 0.92, 0.0], [0.70, 0.12, 0.70], "#d8804a").of("panel"), Part::new(F::Cone, [0.0, 1.06, 0.0], [0.44, 0.18, 0.44], "#d8804a").of("panel")];
    lamp.extend([(-0.32, -0.32), (0.32, -0.32), (-0.32, 0.32), (0.32, 0.32)].map(|(x, z)| b([x, 0.5, z], [0.07, 0.76, 0.07], "#d8804a").of("panel")));
    vec![
        ("torch", Model::of(torch(0.0, 0.0, 0.0))), ("torch_wall", Model::of(torch(24.0, 0.42, 0.18))), ("lantern", Model::of(lantern)), ("great_lamp", Model::of(lamp)),
        ("door_low", door(false, false)), ("door_high", door(false, true)), ("door_low_open", door(true, false)), ("door_high_open", door(true, true)),
        ("bedroll", Model::of(vec![b([0.0, 0.10, 0.08], [0.86, 0.20, 0.80], "#5a8aac").of("fabric"), b([0.0, 0.215, 0.20], [0.88, 0.04, 0.50], "#78aac8").of("fabric"), b([0.0, 0.17, -0.34], [0.74, 0.18, 0.26], "#ece6da").of("fabric"), b([0.0, 0.22, 0.02], [0.89, 0.05, 0.08], "#e8c060").of("fabric")])),
        ("chest", Model::of(vec![b([0.0, 0.26, 0.0], [0.84, 0.52, 0.64], "#ad7e4a").of("planks"), b([0.0, 0.64, 0.0], [0.88, 0.24, 0.68], "#b98a54").of("planks"), b([-0.34, 0.39, 0.0], [0.08, 0.78, 0.70], "#a8583a").of("panel"), b([0.34, 0.39, 0.0], [0.08, 0.78, 0.70], "#a8583a").of("panel"), b([0.0, 0.52, -0.35], [0.16, 0.20, 0.06], "#f0c040").of("panel")])),
        ("fence", Model::of(vec![b([0.0, 0.5, 0.0], [0.20, 1.0, 0.20], "#a87a4a").of("grain"), b([0.0, 0.78, 0.0], [1.0, 0.13, 0.09], "#b98a54").of("grain"), b([0.0, 0.40, 0.0], [1.0, 0.13, 0.09], "#b98a54").of("grain")])),
        ("hand", Model::of(vec![b([0.0, 0.0, 0.0], [0.13, 0.13, 0.52], "#5a4a98"), b([0.0, 0.0, -0.24], [0.14, 0.14, 0.05], "#7a68c0"), b([0.0, 0.0, -0.33], [0.12, 0.12, 0.14], "#e8b890")])),
    ]
}

/// Those who live here.
fn creatures() -> Vec<(&'static str, Model)> {
    let b = |at: [f32; 3], size: [f32; 3], ink: &str| Part::new(F::Block, at, size, ink);
    let walk = |name: &str, seconds: f32, wide: f32| [(0.0, name.to_string(), wide), (seconds * 0.5, name.to_string(), -wide), (seconds, name.to_string(), wide)];
    let legs = |m: Model, seconds: f32, wide: f32| {
        let keys: Vec<(f32, String, f32)> = [("leg_front_right", wide), ("leg_front_left", -wide), ("leg_back_right", -wide), ("leg_back_left", wide)].iter().flat_map(|(n, w)| walk(n, seconds, *w)).collect();
        let keys: Vec<(f32, &str, [f32; 3])> = keys.iter().map(|(t, n, w)| (*t, n.as_str(), [*w, 0.0, 0.0])).collect();
        m.clip("walk", seconds, true, &keys)
    };
    let mut hog = vec![
        b([0.0, 0.56, 0.04], [0.60, 0.50, 0.88], "#8a6a52").of("fabric"), b([0.0, 0.80, 0.08], [0.66, 0.16, 0.86], "#7a9a5a").of("foliage"), b([0.24, 0.90, -0.10], [0.16, 0.10, 0.20], "#a4c280").of("foliage"), b([-0.12, 0.92, 0.26], [0.22, 0.12, 0.18], "#8cac6a").of("foliage"),
        b([-0.10, 1.0, 0.24], [0.05, 0.14, 0.05], "#5a9640"), b([-0.10, 1.09, 0.24], [0.12, 0.07, 0.12], "#ff8a9a"),
        b([0.0, 0.60, -0.54], [0.44, 0.40, 0.34], "#96745a").of("fabric").on("head"), b([0.0, 0.52, -0.75], [0.24, 0.18, 0.12], "#d8a088").on("head"), b([0.06, 0.52, -0.815], [0.04, 0.06, 0.01], "#5a3a34").both().on("head"),
        b([0.15, 0.68, -0.715], [0.07, 0.09, 0.02], "#1c1820").both().on("head"), b([0.165, 0.70, -0.728], [0.025, 0.03, 0.01], "#ffffff").both().on("head"), b([0.20, 0.84, -0.50], [0.12, 0.14, 0.05], "#7a5a46").turned(0.0, 0.0, -20.0).both().on("head"), b([0.13, 0.43, -0.76], [0.05, 0.12, 0.05], "#f0e8d8").turned(-20.0, 0.0, 0.0).both().on("head"),
        b([0.0, 0.66, 0.52], [0.07, 0.07, 0.16], "#6a5040").turned(-40.0, 0.0, 0.0),
    ];
    hog.extend([("leg_front_right", 0.2, -0.26), ("leg_front_left", -0.2, -0.26), ("leg_back_right", 0.2, 0.32), ("leg_back_left", -0.2, 0.32)].map(|(n, x, z)| b([x, 0.17, z], [0.16, 0.36, 0.16], "#6a5040").on(n)));
    let hog = Model::of(hog).limb("head", "", [0.0, 0.62, -0.38]).limb("leg_front_right", "", [0.2, 0.36, -0.26]).limb("leg_front_left", "", [-0.2, 0.36, -0.26]).limb("leg_back_right", "", [0.2, 0.36, 0.32]).limb("leg_back_left", "", [-0.2, 0.36, 0.32]);
    let hog = legs(hog, 0.7, 34.0).clip("graze", 2.4, true, &[(0.0, "head", [0.0, 0.0, 0.0]), (0.5, "head", [-48.0, 0.0, 0.0]), (0.9, "head", [-40.0, 0.0, 0.0]), (1.3, "head", [-50.0, 0.0, 0.0]), (1.9, "head", [-44.0, 0.0, 0.0]), (2.4, "head", [0.0, 0.0, 0.0])]);

    // A gloom: a cloak of shadow with nothing in it but two eyes.
    let mut gloom = vec![
        b([0.0, 1.30, 0.0], [0.62, 0.62, 0.56], "#231d38").of("fabric").on("head"), b([0.0, 1.30, -0.27], [0.44, 0.40, 0.04], "#08060e").on("head"), b([0.11, 1.34, -0.30], [0.10, 0.13, 0.02], "#b8a0ff").lit(5.0).both().on("head"),
        b([0.0, 1.66, 0.06], [0.40, 0.14, 0.38], "#2c2446").of("fabric").on("head"), b([0.0, 1.78, 0.14], [0.20, 0.14, 0.20], "#352b54").of("fabric").on("head"),
        b([0.0, 0.78, 0.02], [0.78, 0.54, 0.58], "#1e1830").of("fabric"),
        b([0.46, 0.90, -0.10], [0.16, 0.56, 0.18], "#2c2446").of("fabric").both().on("arm_right"), b([0.46, 0.58, -0.10], [0.05, 0.16, 0.05], "#b8a0ff").lit(1.5).both().on("arm_right"),
    ];
    for i in 0..5 {
        let x = i as f32 * 0.17 - 0.34;
        gloom.push(b([x, 0.40 + (i % 2) as f32 * 0.07, 0.02], [0.15, 0.34, 0.50 - (i % 3) as f32 * 0.08], "#181226").of("fabric").on("hem"));
    }
    let gloom = Model::of(gloom).limb("head", "", [0.0, 1.02, 0.0]).limb("arm_right", "", [0.44, 1.14, 0.0]).limb("arm_left", "", [-0.44, 1.14, 0.0]).limb("hem", "", [0.0, 0.62, 0.0])
        .clip("float", 2.0, true, &[(0.0, "head", [0.0, 0.0, 4.0]), (1.0, "head", [0.0, 0.0, -4.0]), (2.0, "head", [0.0, 0.0, 4.0]), (0.0, "hem", [10.0, 0.0, 0.0]), (1.0, "hem", [22.0, 0.0, 0.0]), (2.0, "hem", [10.0, 0.0, 0.0]), (0.0, "arm_right", [60.0, 0.0, 0.0]), (1.0, "arm_right", [74.0, 0.0, 0.0]), (2.0, "arm_right", [60.0, 0.0, 0.0]), (0.0, "arm_left", [74.0, 0.0, 0.0]), (1.0, "arm_left", [60.0, 0.0, 0.0]), (2.0, "arm_left", [74.0, 0.0, 0.0])])
        .clip("claw", 0.5, false, &[(0.0, "arm_right", [70.0, 0.0, 0.0]), (0.2, "arm_right", [165.0, 0.0, 0.0]), (0.32, "arm_right", [30.0, 0.0, 0.0]), (0.5, "arm_right", [60.0, 0.0, 0.0]), (0.0, "arm_left", [70.0, 0.0, 0.0]), (0.2, "arm_left", [165.0, 0.0, 0.0]), (0.32, "arm_left", [30.0, 0.0, 0.0]), (0.5, "arm_left", [74.0, 0.0, 0.0])]);

    // A skitter: a crab of the caves, with crystals on its back.
    let mut crab = vec![
        b([0.0, 0.34, 0.0], [0.58, 0.24, 0.52], "#4a4258").of("stone"), b([0.0, 0.48, 0.05], [0.42, 0.10, 0.36], "#5e5470").of("stone"), b([0.10, 0.64, 0.10], [0.12, 0.34, 0.12], "#5ae0d0").lit(2.2).turned(0.0, 0.0, -14.0), b([-0.10, 0.60, 0.02], [0.10, 0.24, 0.10], "#5ae0d0").lit(2.2).turned(8.0, 20.0, 16.0),
        b([0.10, 0.40, -0.27], [0.08, 0.08, 0.03], "#ff6a4a").lit(4.5).both(), b([0.24, 0.24, -0.36], [0.12, 0.12, 0.22], "#6e6284").of("stone").both().on("claw_right"),
    ];
    crab.extend([("leg_front_right", 0.40, -0.14), ("leg_front_left", -0.40, -0.14), ("leg_back_right", 0.40, 0.16), ("leg_back_left", -0.40, 0.16)].map(|(n, x, z)| b([x, 0.18, z], [0.09, 0.38, 0.09], "#3c3548").turned(0.0, 0.0, if x > 0.0 { 24.0 } else { -24.0 }).on(n)));
    let crab = Model::of(crab).limb("claw_right", "", [0.2, 0.28, -0.2]).limb("claw_left", "", [-0.2, 0.28, -0.2]).limb("leg_front_right", "", [0.3, 0.34, -0.14]).limb("leg_front_left", "", [-0.3, 0.34, -0.14]).limb("leg_back_right", "", [0.3, 0.34, 0.16]).limb("leg_back_left", "", [-0.3, 0.34, 0.16]);
    let crab = legs(crab, 0.3, 30.0).clip("claw", 0.4, false, &[(0.0, "claw_right", [0.0, 0.0, 0.0]), (0.14, "claw_right", [60.0, 0.0, 0.0]), (0.26, "claw_right", [-20.0, 0.0, 0.0]), (0.4, "claw_right", [0.0, 0.0, 0.0]), (0.0, "claw_left", [0.0, 0.0, 0.0]), (0.14, "claw_left", [60.0, 0.0, 0.0]), (0.26, "claw_left", [-20.0, 0.0, 0.0]), (0.4, "claw_left", [0.0, 0.0, 0.0])]);
    vec![("hog", hog), ("gloom", gloom), ("skitter", crab)]
}

/// Puts all of it into the project.
pub fn paint(p: &mut Project) {
    let blocks = blocks();
    let find = |name: &str| blocks.iter().find(|b| b.0 == name).map(|b| b.1.clone()).unwrap_or_else(|| Art::rule(&["#ff00ff"], |_, _| 0));
    for (name, top, side, tall) in PACKED {
        let (top, side) = (find(top), find(side));
        p.sprites.insert((*name).into(), corner(&top, &side, *tall).sprite());
        p.models.insert(format!("cube_{name}"), cube(&top, &side, *tall));
    }
    for (name, from) in FLAT {
        p.sprites.insert(name.into(), find(from).sprite());
    }
    p.sprites.extend(blocks.iter().map(|(name, art)| (name.to_string(), art.sprite())));
    p.sprites.extend(things().into_iter().map(|(name, art)| (name.to_string(), art.sprite())));
    p.sprites.extend(tools().into_iter().map(|(name, art)| (name, art.sprite())));
    p.models.extend(furniture().into_iter().chain(creatures()).map(|(name, m)| (name.to_string(), m)));
    p.models.insert("frame".into(), frame());
    p.models.extend((0..4).map(|i| (format!("crack_{}", i + 1), cracks(i * 2))));
}
