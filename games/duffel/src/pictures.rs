//! Pictures of guns and parts for the stash, and guns put where one sees them: with all that is on them, on the
//! bench and in a hand. They point to +X, and a band on each has the color of its rarity.

use crate::{guns::{self, Seen, part, weapon}, items::{Arm, Class, GUNS, Part, Rarity, gun}};
use oz_arcade::{prelude::*, snap::snap, tiles::LARGE};

/// Where parts sit on the nth gun, as x and y in its own measure: the top its sight stands on, what its grip hangs
/// from, where its magazine is, and the end of its barrel.
fn mounts(n: u8) -> [Vec2; 4] {
    let at = |p: [(f32, f32); 4]| p.map(|(x, y)| Vec2::new(x, y));
    at(match gun(n).looks() {
        "PISTOL" => [(0.05, 0.20), (0.22, -0.07), (-0.24, -0.44), (0.44, 0.11)],
        "REVOLVER" => [(0.0, 0.22), (0.36, 0.02), (-0.02, -0.14), (0.62, 0.12)],
        "MACHINE PISTOL" => [(0.05, 0.22), (0.27, 0.0), (-0.155, -0.46), (0.52, 0.12)],
        "SMG" => [(0.05, 0.235), (0.44, 0.03), (0.17, -0.33), (0.68, 0.10)],
        "SHOTGUN" => [(-0.05, 0.17), (0.52, -0.07), (0.05, -0.14), (0.98, 0.12)],
        "ASSAULT RIFLE" => [(-0.02, 0.225), (0.46, 0.01), (0.13, -0.28), (1.02, 0.08)],
        "MARKSMAN RIFLE" => [(0.02, 0.185), (0.40, 0.0), (0.08, -0.18), (1.28, 0.08)],
        "BURST CARBINE" => [(0.0, 0.31), (0.37, 0.0), (-0.32, -0.33), (0.76, 0.09)],
        "LMG" => [(-0.05, 0.26), (0.50, 0.02), (0.07, -0.30), (1.12, 0.09)],
        "FLAMETHROWER" => [(-0.05, 0.16), (0.58, -0.06), (0.02, -0.16), (0.98, 0.08)],
        "GRENADE LAUNCHER" => [(-0.05, 0.24), (0.62, 0.0), (0.07, -0.18), (0.78, 0.10)],
        "RPG" => [(0.0, 0.19), (0.48, -0.03), (-0.14, -0.16), (0.60, 0.06)],
        "MINIGUN" => [(-0.10, 0.40), (0.30, -0.12), (-0.17, -0.42), (0.98, 0.05)],
        _ => [(0.0, 0.18), (0.30, 0.0), (0.10, -0.20), (0.80, 0.10)],
    })
}

/// A gun with all that is on it, in somebody's hand: `at` points along +Z and has the hand in its middle.
pub fn in_hand(easel: &mut Easel, arm: &Arm, at: Transform) {
    /// From the middle of `at` to what the fingers close around.
    const PALM: Vec3 = Vec3::new(0.0, -0.085, -0.015);
    let (grip, size) = guns::held(arm.gun);
    let turn = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2);
    let to = PALM - turn * grip.extend(0.0) * size;
    on_bench(easel, arm, at * Transform { translation: to, rotation: turn, scale: Vec3::splat(size) });
}

/// A gun with all that is on it, as large as life and as fine as its picture, on two feet. It points to +X of `at`.
pub fn on_bench(easel: &mut Easel, arm: &Arm, at: Transform) {
    let mut put = |name: String, make: &dyn Fn(&mut Sculpt), at: Transform| {
        // (Made when it is first looked at: nobody has them all.)
        if !easel.knows(&name) {
            let mut s = Sculpt::new();
            make(&mut s);
            easel.shape(name.clone(), s);
        }
        easel.put(&name, at, Paint::Own);
    };
    let bare = arm.parts[Part::Sight as usize].is_some();
    put(format!("bench {}{}", of_gun(arm.gun, arm.rarity), if bare { " bare" } else { "" }), &|s| weapon(s, arm.gun, arm.color(), Seen::World, bare), at);
    for (part, on) in Part::ALL.into_iter().zip(mounts(arm.gun)) {
        let Some(rarity) = arm.parts[part as usize] else { continue };
        // (Their pictures are as large as those of guns; and each hangs by another end.)
        let (off, size) = match part {
            Part::Sight => (Vec2::new(0.0, if rarity == Rarity::Common { 0.06 } else { 0.105 }), Vec3::splat(0.40)),
            Part::Grip => (Vec2::new(0.0, -0.13), Vec3::new(0.38, 0.38, 0.50)),
            Part::Magazine => (Vec2::new(0.0, 0.02), Vec3::new(0.58, 0.58, 0.85)),
            Part::Muzzle => (Vec2::new(0.14, 0.0), Vec3::new(0.34, 0.46, 0.46)),
        };
        put(format!("bench {}", of_part(part, rarity)), &|s| guns::part(s, part, rarity, Seen::World), at * Transform::from_translation((on + off).extend(0.0)).with_scale(size));
    }
}

/// What the picture of a gun is called.
pub fn of_gun(n: u8, rarity: Rarity) -> String {
    format!("gun{n}/{}", rarity as usize)
}
pub fn of_part(which: Part, rarity: Rarity) -> String {
    format!("part{}/{}", which as usize, rarity as usize)
}
pub fn of_bag(rarity: Rarity) -> String {
    format!("bag/{}", rarity as usize)
}
pub const OF_KEY: &str = "key";

/// Draws all of them, each small and large: see [`oz_arcade::snap::develop`].
pub fn all() -> Vec<(String, Image)> {
    const TILE_PIXELS: usize = 128;
    const LARGE_PIXELS: usize = 288;
    let mut made = Vec::new();
    let mut take = |name: String, sculpt: &Sculpt, turn: Quat, tint: Vec3| {
        made.push((format!("{name}{LARGE}"), snap(sculpt, turn, tint, LARGE_PIXELS)));
        made.push((name, snap(sculpt, turn, tint, TILE_PIXELS)));
    };
    // (As one would lay them out: pointing up to the right, seen a little from above and from the front.)
    let lies = |up: f32, round: f32| Quat::from_rotation_z(up) * Quat::from_rotation_x(0.32) * Quat::from_rotation_y(round);
    for rarity in Rarity::ALL {
        for n in (0..GUNS.len() as u8).filter(|n| gun(*n).from <= rarity) {
            let mut s = Sculpt::new();
            weapon(&mut s, n, Arm { rarity, ..Arm::plain(n) }.color(), Seen::Picture, false);
            // (What is long fills its square better the steeper it lies.)
            let up = if gun(n).class == Class::Sidearm { 0.32 } else { 0.62 };
            take(of_gun(n, rarity), &s, lies(up, -0.38), Vec3::ONE);
        }
        for which in Part::ALL {
            let mut s = Sculpt::new();
            part(&mut s, which, rarity, Seen::Picture);
            take(of_part(which, rarity), &s, lies(0.18, -0.60), Vec3::ONE);
        }
    }
    let mut easel = Easel::default();
    crate::art::shapes(&mut easel);
    if let Some(bag) = easel.take("duffel") {
        Rarity::ALL.iter().for_each(|r| take(of_bag(*r), &bag, Quat::from_rotation_x(0.45) * Quat::from_rotation_y(0.45), r.color() * 0.7 + 0.03));
    }
    if let Some(key) = easel.take("key") {
        take(OF_KEY.into(), &key, Quat::from_rotation_z(-0.6) * Quat::from_rotation_x(0.3) * Quat::from_rotation_y(0.3), Vec3::ONE);
    }
    made
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever can lie in the stash has a picture, and there is something on it.
    #[test]
    fn everything_has_a_picture() {
        let made = all();
        let seen = |name: String| made.iter().find(|m| m.0 == name).and_then(|m| m.1.data.as_ref()).is_some_and(|d| d.as_chunks::<4>().0.iter().filter(|p| p[3] > 128).count() > 1200);
        for rarity in Rarity::ALL {
            for n in (0..GUNS.len() as u8).filter(|n| gun(*n).from <= rarity) {
                assert!(seen(of_gun(n, rarity)) && seen(format!("{}{LARGE}", of_gun(n, rarity))), "{}", gun(n).name);
            }
            assert!(Part::ALL.iter().all(|p| seen(of_part(*p, rarity))) && seen(of_bag(rarity)));
        }
        assert!(seen(OF_KEY.into()));
        // (`PICTURES=dir`: to look at them.)
        if let Some(dir) = std::env::var_os("PICTURES") {
            for (name, image) in made.iter().filter(|m| m.0.ends_with(LARGE)) {
                let mut bytes = format!("P6 {} {} 255\n", image.width(), image.height()).into_bytes();
                for p in image.data.iter().flat_map(|d| d.as_chunks::<4>().0) {
                    bytes.extend([0, 1, 2].map(|c| (p[c] as u32 * p[3] as u32 / 255 + 120 * (255 - p[3] as u32) / 255) as u8));
                }
                let _ = std::fs::write(std::path::Path::new(&dir).join(format!("{}.ppm", name.replace('/', "-"))), bytes);
            }
        }
    }

    /// `PICTURES=dir cargo test -p duffel sheet` writes all of them side by side, to look at.
    #[test]
    fn sheet() {
        let Ok(dir) = std::env::var("PICTURES") else { return };
        const WIDE: usize = 9;
        const SIDE: usize = 128;
        let small: Vec<_> = all().into_iter().filter(|m| !m.0.ends_with(LARGE)).collect();
        let high = small.len().div_ceil(WIDE) * SIDE;
        let mut out = vec![[50u8, 54, 66]; WIDE * SIDE * high];
        for (i, (_, image)) in small.iter().enumerate() {
            for (k, p) in image.data.as_ref().unwrap().as_chunks::<4>().0.iter().enumerate() {
                let to = &mut out[(i / WIDE * SIDE + k / SIDE) * WIDE * SIDE + i % WIDE * SIDE + k % SIDE];
                (0..3).for_each(|c| to[c] = ((to[c] as u32 * (255 - p[3] as u32) + p[c] as u32 * p[3] as u32) / 255) as u8);
            }
        }
        let mut file = format!("P6 {} {high} 255\n", WIDE * SIDE).into_bytes();
        file.extend(out.into_flattened());
        std::fs::write(format!("{dir}/sheet.ppm"), file).unwrap();
    }
}
