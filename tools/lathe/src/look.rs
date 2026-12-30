//! What a scene's `Sky` looks like: the color in every direction, the sun, the haze.

use oz_arcade::{
    easel::Air,
    prelude::*,
    sky::{fbm, stars, step},
};
use oz_lathe::{scene::Node, value::light};
use std::sync::Arc;

/// A look, before the node's own numbers are counted.
struct Recipe {
    /// Straight up, where sky meets ground, and below that.
    high: Vec3,
    rim: Vec3,
    below: Vec3,
    /// How much of the sky clouds cover, and their color.
    clouds: f32,
    cloud: Vec3,
    stars: f32,
    /// The sun's color and strength in lux, and how large its disc is.
    sun: Vec3,
    lux: f32,
    disc: f32,
    fill: f32,
    haze: Vec3,
}

fn recipe(look: &str, own: (Vec3, Vec3)) -> Recipe {
    let v = Vec3::new;
    let day = Recipe { high: v(0.06, 0.24, 0.66), rim: v(0.56, 0.76, 0.96), below: v(0.40, 0.50, 0.62), clouds: 0.6, cloud: Vec3::ONE, stars: 0.0, sun: v(1.0, 0.95, 0.84), lux: 9_000.0, disc: 0.0007, fill: 0.8, haze: v(0.50, 0.66, 0.84) };
    match look {
        "dusk" => Recipe { high: v(0.10, 0.06, 0.26), rim: v(1.0, 0.30, 0.16), below: v(0.24, 0.10, 0.20), clouds: 0.8, cloud: v(0.95, 0.24, 0.34), stars: 0.012, sun: v(1.0, 0.48, 0.26), lux: 5_200.0, disc: 0.0026, fill: 1.0, haze: v(0.46, 0.17, 0.20) },
        "night" => Recipe { high: v(0.008, 0.012, 0.045), rim: v(0.06, 0.07, 0.18), below: v(0.03, 0.03, 0.07), clouds: 0.4, cloud: v(0.06, 0.06, 0.12), stars: 0.03, sun: v(0.55, 0.65, 1.0), lux: 2_400.0, disc: 0.0011, fill: 7.0, haze: v(0.035, 0.040, 0.095) },
        "space" => Recipe { high: v(0.004, 0.004, 0.014), rim: v(0.03, 0.01, 0.06), below: v(0.005, 0.01, 0.03), clouds: 0.75, cloud: v(0.10, 0.03, 0.20), stars: 0.05, sun: v(1.0, 0.92, 0.85), lux: 6_500.0, disc: 0.0014, fill: 6.0, haze: v(0.012, 0.010, 0.030) },
        "storm" => Recipe { high: v(0.10, 0.12, 0.16), rim: v(0.28, 0.33, 0.40), below: v(0.16, 0.19, 0.23), clouds: 1.0, cloud: v(0.10, 0.12, 0.15), stars: 0.0, sun: v(0.7, 0.8, 0.95), lux: 1_100.0, disc: 0.0, fill: 1.6, haze: v(0.19, 0.22, 0.27) },
        "toxic" => Recipe { high: v(0.03, 0.10, 0.06), rim: v(0.42, 0.60, 0.10), below: v(0.10, 0.18, 0.05), clouds: 0.7, cloud: v(0.30, 0.42, 0.06), stars: 0.0, sun: v(0.85, 1.0, 0.45), lux: 3_600.0, disc: 0.002, fill: 1.3, haze: v(0.20, 0.30, 0.07) },
        "candy" => Recipe { high: v(0.30, 0.34, 0.90), rim: v(1.0, 0.62, 0.78), below: v(0.80, 0.50, 0.74), clouds: 0.7, cloud: v(1.0, 0.90, 0.95), stars: 0.0, sun: v(1.0, 0.88, 0.80), lux: 7_200.0, disc: 0.0016, fill: 0.9, haze: v(0.88, 0.58, 0.76) },
        "snow" => Recipe { high: v(0.30, 0.42, 0.62), rim: v(0.78, 0.84, 0.92), below: v(0.70, 0.76, 0.84), clouds: 0.9, cloud: v(0.85, 0.88, 0.93), stars: 0.0, sun: v(1.0, 0.94, 0.88), lux: 5_200.0, disc: 0.0009, fill: 0.9, haze: v(0.70, 0.77, 0.86) },
        "own" => {
            let (high, rim) = own;
            // (A dark sky of one's own still lets one see: less sun, more of what light there is.)
            let bright = (high + rim).element_sum() / 6.0;
            Recipe { high, rim, below: rim * 0.6, clouds: 0.3, cloud: rim.lerp(Vec3::ONE, 0.3) * (0.3 + bright).min(1.0), stars: if bright < 0.12 { 0.03 } else { 0.0 }, sun: Vec3::ONE.lerp(rim / rim.max_element().max(0.01), 0.35), lux: 1_800.0 + 7_000.0 * bright.min(1.0), disc: 0.0009, fill: (0.8 / (bright + 0.12)).min(6.0), haze: rim * 0.8 }
        }
        _ => day,
    }
}

/// How high the sun is at that hour, -1 to 1.
fn risen(hour: f32) -> f32 {
    ((hour - 6.0) / 12.0 * std::f32::consts::PI).sin()
}
/// By day the sun, by night the moon: where it stands at that hour.
fn wanderer(hour: f32, turn: f32) -> Vec3 {
    let a = (hour - 6.0).rem_euclid(12.0) / 12.0 * std::f32::consts::PI;
    Quat::from_rotation_y(turn.to_radians()) * Vec3::new(a.cos(), a.sin(), 0.42).normalize()
}

/// The sky at an hour: night, day, and red in between.
fn hours(hour: f32) -> Recipe {
    let v = Vec3::new;
    let high = risen(hour);
    let day = step(-0.12, 0.30, high);
    let red = (-(high / 0.20).powi(2)).exp();
    let mix = |night: Vec3, noon: Vec3, dusk: Vec3, k: f32| night.lerp(noon, day).lerp(dusk, red * k);
    // The sun is gone before the moon comes: no light jumps from one side to the other.
    let sun = high > 0.0;
    let strong = step(0.0, 0.16, high.abs());
    Recipe {
        high: mix(v(0.005, 0.009, 0.036), v(0.06, 0.24, 0.66), v(0.10, 0.10, 0.32), 0.7), rim: mix(v(0.035, 0.050, 0.125), v(0.52, 0.74, 0.95), v(1.0, 0.36, 0.15), 0.85), below: mix(v(0.015, 0.020, 0.045), v(0.36, 0.48, 0.60), v(0.30, 0.16, 0.18), 0.7),
        clouds: 0.62, cloud: mix(v(0.03, 0.04, 0.08), Vec3::ONE, v(1.0, 0.42, 0.30), 0.8), stars: 0.035 * (1.0 - day), sun: if sun { v(1.0, 0.95, 0.84).lerp(v(1.0, 0.46, 0.20), step(0.45, 0.0, high)) } else { v(0.50, 0.64, 1.0) },
        lux: strong * if sun { 9_000.0 } else { 1_500.0 }, disc: 0.0, fill: 5.0 + (0.85 - 5.0) * step(-0.2, 0.25, high), haze: mix(v(0.022, 0.030, 0.075), v(0.50, 0.66, 0.84), v(0.62, 0.27, 0.18), 0.75),
    }
}

/// The sun or the moon as one sees it at its hour: where, and its light. None if the sky has its own.
pub fn disc(sky: &Node) -> Option<(Vec3, f32, Vec3)> {
    if !sky.is("look", "hours") {
        return None;
    }
    let hour = sky.number("hour");
    let high = risen(hour);
    let r = hours(hour);
    // (How large it is, as a share of how far away.)
    Some((wanderer(hour, sky.number("sun_turn")), if high > 0.0 { 0.034 } else { 0.026 }, if high > 0.0 { r.sun * 14.0 } else { Vec3::new(0.95, 1.05, 1.30) * 1.6 }))
}

/// Where the sun of that node stands.
pub fn sun_from(sky: &Node) -> Vec3 {
    if sky.is("look", "hours") {
        return wanderer(sky.number("hour"), sky.number("sun_turn"));
    }
    let (high, around) = (sky.number("sun_height").to_radians(), sky.number("sun_turn").to_radians());
    Vec3::new(around.sin() * high.cos(), high.sin(), around.cos() * high.cos())
}

/// The air of a place with this `Sky`; without one, a plain day.
pub fn air(sky: Option<&Node>) -> Air {
    let usual = Node::new(oz_lathe::kinds::Kind::Sky, "Sky");
    let n = sky.unwrap_or(&usual);
    let look = n.text("look");
    let own = (light(n.vec("top")), light(n.vec("rim")));
    /// So many pictures of the sky there are for each hour.
    const FINE: f32 = 5.0;
    let hour = sky.map_or(12.0, |n| n.number("hour"));
    let r = if look == "hours" { hours(hour) } else { recipe(&look, own) };
    let from = sun_from(n);
    let (sun, fill, haze) = (r.sun * n.number("sun"), r.fill * n.number("fill"), n.number("haze"));
    // The sky's picture only depends on these.
    let name = if look == "hours" { format!("hours {:.0}", hour * FINE) } else { format!("{look} {:.0} {:.0} {}", n.number("sun_height"), n.number("sun_turn"), if look == "own" { format!("{:?}", own) } else { String::new() }) };
    let (lux, fog) = (r.lux, r.haze);
    Air { name, sky: Arc::new(move |d| paint(&r, from, d)), sun_from: from, sun, lux, fill, fog, fog_far: haze, shadow_far: haze.clamp(40.0, 90.0) }
}

fn paint(r: &Recipe, sun: Vec3, d: Vec3) -> Vec3 {
    let mut c = if d.y >= 0.0 { r.rim.lerp(r.high, d.y.powf(0.55)) } else { r.rim.lerp(r.below, step(0.0, 0.3, -d.y)) };
    if r.stars > 0.0 {
        c += stars(d, r.stars) * step(0.02, 0.4, d.y.abs());
    }
    if d.y > 0.01 && r.clouds > 0.0 {
        let p = Vec3::new(d.x, 0.0, d.z) / (d.y + 0.14);
        let k = step(0.62 - r.clouds * 0.3, 0.86 - r.clouds * 0.2, fbm(p * Vec3::new(1.0, 1.0, 1.7), 11, 5)) * step(0.01, 0.16, d.y);
        c = c.lerp(r.cloud, k * 0.8);
    }
    if r.disc > 0.0 {
        let k = d.dot(sun).max(0.0);
        c += r.sun * (step(1.0 - r.disc, 1.0 - r.disc * 0.6, k) * 12.0 + k.powf(300.0) * 1.0 + k.powf(18.0) * 0.2) * (r.lux / 9_000.0).clamp(0.25, 1.0);
    }
    c
}

/// The light things are built in at the desk: soft from all around, one warm side, nothing to
/// draw the eye away.
pub fn studio() -> Air {
    let from = Vec3::new(0.5, 0.75, 0.45).normalize();
    let high = Vec3::new(0.16, 0.175, 0.21);
    Air { name: "studio".into(), sky: Arc::new(move |d| high * (1.0 - d.y * 0.6) + Vec3::splat(0.9) * step(0.80, 0.97, d.dot(from))), sun_from: from, sun: Vec3::new(1.0, 0.93, 0.84), lux: 9_000.0, fill: 2.4, fog: high, fog_far: 400.0, shadow_far: 40.0 }
}
