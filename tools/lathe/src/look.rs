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

/// Where the sun of that node stands.
pub fn sun_from(sky: &Node) -> Vec3 {
    let (high, around) = (sky.number("sun_height").to_radians(), sky.number("sun_turn").to_radians());
    Vec3::new(around.sin() * high.cos(), high.sin(), around.cos() * high.cos())
}

/// The air of a place with this `Sky`; without one, a plain day.
pub fn air(sky: Option<&Node>) -> Air {
    let usual = Node::new(oz_lathe::kinds::Kind::Sky, "Sky");
    let n = sky.unwrap_or(&usual);
    let look = n.text("look");
    let own = (light(n.vec("top")), light(n.vec("rim")));
    let r = recipe(&look, own);
    let from = sun_from(n);
    let (sun, fill, haze) = (r.sun * n.number("sun"), r.fill * n.number("fill"), n.number("haze"));
    // The sky's picture only depends on these.
    let name = format!("{look} {:.0} {:.0} {}", n.number("sun_height"), n.number("sun_turn"), if look == "own" { format!("{:?}", own) } else { String::new() });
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
    let high = Vec3::new(0.055, 0.065, 0.085);
    Air { name: "studio".into(), sky: Arc::new(move |d| high * (1.0 - d.y * 0.6) + Vec3::splat(0.9) * step(0.80, 0.97, d.dot(from))), sun_from: from, sun: Vec3::new(1.0, 0.93, 0.84), lux: 6_500.0, fill: 1.6, fog: high, fog_far: 400.0, shadow_far: 40.0 }
}
