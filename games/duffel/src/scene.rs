//! The city as it is seen from above, and the bench at home where bags are opened.
//!
//! What never moves is built once in [`crate::art`]. Everything else is asked for anew in every
//! frame. What a player could not see from where they stand is not shown: roofs hide rooms, and
//! people behind corners fade.
//!
//! In the house with the hostage it is the same world out of one's own eyes: see `by_eye`.

use crate::{
    art::{self, GUN_HIGH, KERB, up},
    city::{Body, HANDS_UP_SECONDS, Kind as Who_, Loot, Mood, News, Shout},
    items::{Arm, Load, Rarity, What, gun},
    job::{STREET_DOOR, Task},
    kit::Kit,
    pages::{BAGS, RESULT},
    place::{EXIT_METRES, Find, Kind, Place, TILE, Tile, Trade, Way},
    quarter::Quarter,
    round::{Round, VIEW_METRES},
    shots::{EYE_METRES, Hit, Shot, Who, ahead},
    walker::{Busy, Fx, Pose, State},
};
use oz_arcade::{
    easel::Air,
    prelude::*,
    sky::{fbm, step},
};
use std::{
    collections::HashMap,
    f32::consts::{FRAC_PI_2, PI, TAU},
    sync::Arc,
};

const SUN: Vec3 = Vec3::new(-0.74, 0.60, 0.16);
/// How much darker the corners of the picture are.
const VIGNETTE: f32 = 0.55;
/// How far behind the camera stands for each metre it is up.
const TILT: f32 = 0.52;
/// How far one sees people and small things, in metres each way.
const NEAR: Vec2 = Vec2::new(25.0, 17.0);
/// People are drawn a little too large, to be read well from up here.
const TALLER: f32 = 1.18;
/// Where the bench is on which bags are opened: far below the city.
const BENCH: Vec3 = Vec3::new(-60.0, -200.0, -60.0);
/// Until the zip is open, and until all that was in it hangs in the air.
const ZIP_SECONDS: f32 = 0.8;
const RISE_SECONDS: f32 = 1.1;

const FIRE: Vec3 = Vec3::new(1.0, 0.50, 0.14);
const BLOOD: Vec3 = Vec3::new(0.16, 0.012, 0.01);
/// Home, on to the next district, and the job: each has its color everywhere.
pub const WAY_OUT: Vec3 = Vec3::new(0.25, 1.0, 0.55);
pub const NEXT_ONE: Vec3 = Vec3::new(0.30, 0.62, 1.0);
pub const CURE: Vec3 = Vec3::new(0.25, 1.0, 0.85);
/// How much smaller the small medkit and the small cure are.
const SMALL_MEDICINE: f32 = 0.62;
/// Where the dead crawl out of.
pub const NEST: Vec3 = Vec3::new(1.0, 0.16, 0.42);
pub const WORK: Vec3 = Vec3::new(1.0, 0.50, 0.14);

/// What is over one's head: it changes what light there is.
#[derive(Clone, Copy, PartialEq)]
enum Sky {
    Dusk(Quarter),
    Sick(Quarter),
    House,
    /// Down in the sewer, or in the hideout.
    Under,
}

/// A light that is only there for a moment.
struct Flash {
    at: Vec3,
    color: Vec3,
    power: f32,
    left: f32,
    life: f32,
}

#[derive(Resource, Default)]
pub struct Scene {
    /// Which city is built, how many roofs it has, and whether it is its house that stands there now.
    built: Option<(u64, usize, bool)>,
    /// By door of the house: how far it is open, and to which side.
    swung: Vec<(f32, f32)>,
    /// By room of it: how much its lamps give.
    lit: Vec<f32>,
    /// The way home, or the hideout, is shown instead of the city.
    pub homeward: bool,
    /// From where the hideout is seen behind the menu, and towards what.
    den: Option<(Vec3, Vec3)>,
    sky: Option<Sky>,
    /// Still dark from the way in or out, 1..0; and how far the gun was thrown back.
    dark: f32,
    kick: f32,
    shaped: bool,
    /// By building: how much of its roof is gone, 0..1.
    lifted: Vec<f32>,
    trees: Vec<crate::land::Tree>,
    /// By body: how much of it is seen, 0..1.
    seen: HashMap<u16, f32>,
    /// By looter: how long their hands are still up.
    hands_up: HashMap<u16, f32>,
    flashes: Vec<Flash>,
    pub shake: f32,
    focus: Option<Vec2>,
    zoom: f32,
    /// Which opening is shown on the bench, and for how long.
    bench: (u32, f32),
    /// The zip opened, or something came out: for the ears.
    pub zip: bool,
    pub reveal: Option<Rarity>,
    title: f32,
}

fn evening(d: Vec3) -> Vec3 {
    let k = d.dot(SUN.normalize()).max(0.0);
    // (Warm where the sun is, blue everywhere else: that is what fills the shadows.)
    let low = Vec3::new(0.78, 0.50, 0.34).lerp(Vec3::new(0.20, 0.25, 0.40), step(-0.5, 0.7, -d.dot(SUN.normalize())));
    let c = low.lerp(Vec3::new(0.11, 0.20, 0.38), d.y.max(0.0).powf(0.5));
    let cloud = if d.y > 0.03 { step(0.45, 0.8, fbm(Vec3::new(d.x, 0.0, d.z) / (d.y + 0.2), 5, 4)) } else { 0.0 };
    c.lerp(Vec3::new(0.62, 0.50, 0.48), cloud * 0.45) + Vec3::new(1.0, 0.5, 0.25) * k.powf(20.0) * 0.6
}

/// Over the dead hangs something green.
fn sick_air(quarter: Quarter) -> Air {
    /// So much is left of the evening this quarter has otherwise.
    const OWN: f32 = 0.45;
    let m = quarter.mood();
    let sick = move |green: Vec3, own: Vec3| green.lerp(own, OWN);
    let tint = sick(Vec3::new(0.50, 0.82, 0.42), m.sky * 0.8);
    Air { name: format!("outbreak, {}", m.name), sky: Arc::new(move |d: Vec3| evening(d) * tint), sun: sick(Vec3::new(0.70, 0.95, 0.38), m.sun), lux: m.lux * 0.70, fill: m.fill * 1.15, fog: sick(Vec3::new(0.085, 0.150, 0.065), m.fog), fog_far: m.fog_far * 0.7, ..air(quarter) }
}
/// Every quarter has an evening of its own.
fn air(quarter: Quarter) -> Air {
    let m = quarter.mood();
    Air { name: m.name.into(), sky: Arc::new(move |d: Vec3| evening(d) * m.sky), sun_from: SUN, sun: m.sun, lux: m.lux, fill: m.fill, fog: m.fog, fog_far: m.fog_far, shadow_far: 60.0 }
}

/// In the house there is no evening: what light there is comes from its lamps.
fn house_air() -> Air {
    Air { name: "house".into(), sky: Arc::new(|d: Vec3| Vec3::new(0.10, 0.09, 0.11) * (0.7 + 0.5 * d.y)), sun_from: Vec3::Y, sun: Vec3::ONE, lux: 0.0, fill: 8.0, fog: Vec3::new(0.018, 0.015, 0.017), fog_far: 60.0, shadow_far: 20.0 }
}

/// Under the city, and at home: no sky at all.
fn under_air() -> Air {
    Air { name: "under".into(), sky: Arc::new(|d: Vec3| Vec3::new(0.030, 0.032, 0.036) * (0.7 + 0.4 * d.y)), sun_from: Vec3::Y, sun: Vec3::ONE, lux: 0.0, fill: 42.0, fog: Vec3::new(0.020, 0.022, 0.020), fog_far: 55.0, shadow_far: 20.0 }
}

/// What somebody wears.
#[derive(Clone, Copy)]
pub struct Dress {
    jacket: Vec3,
    trousers: Vec3,
    skin: Vec3,
    hair: Vec3,
    /// A cap, a helmet, or neither.
    hat: Option<(&'static str, Vec3)>,
    scarf: Option<Vec3>,
    vest: bool,
    size: f32,
    /// What burns in the eyes of the dead.
    eyes: Option<Vec3>,
}

const SKINS: [Vec3; 4] = [Vec3::new(0.55, 0.36, 0.26), Vec3::new(0.34, 0.20, 0.13), Vec3::new(0.14, 0.075, 0.05), Vec3::new(0.62, 0.44, 0.34)];
const HAIRS: [Vec3; 5] = [Vec3::new(0.02, 0.015, 0.012), Vec3::new(0.10, 0.05, 0.025), Vec3::new(0.38, 0.24, 0.09), Vec3::new(0.25, 0.25, 0.25), Vec3::new(0.30, 0.07, 0.03)];
const COATS: [Vec3; 9] = [Vec3::new(0.50, 0.36, 0.20), Vec3::new(0.12, 0.24, 0.40), Vec3::new(0.55, 0.52, 0.46), Vec3::new(0.42, 0.14, 0.14), Vec3::new(0.16, 0.32, 0.22), Vec3::new(0.55, 0.42, 0.10), Vec3::new(0.32, 0.20, 0.38), Vec3::new(0.10, 0.11, 0.14), Vec3::new(0.58, 0.30, 0.34)];
/// The three gangs, by their scarves.
pub const GANGS: [Vec3; 3] = [Vec3::new(0.85, 0.10, 0.06), Vec3::new(0.95, 0.60, 0.05), Vec3::new(0.62, 0.16, 0.75)];

fn dress(b: &Body) -> Dress {
    let n = b.id as usize + b.gang as usize;
    let (skin, hair) = (SKINS[n % 4], HAIRS[n / 4 % 5]);
    let dark = Vec3::new(0.055, 0.055, 0.07);
    match b.kind {
        Who_::Folk => Dress { jacket: COATS[b.gang as usize % 9], trousers: COATS[(b.gang as usize / 9 + 4) % 9] * 0.45, skin, hair, hat: b.gang.is_multiple_of(5).then_some(("cap", COATS[n % 9])), scarf: None, vest: false, size: 0.97, eyes: None },
        Who_::Guard => Dress { jacket: Vec3::new(0.06, 0.10, 0.22), trousers: Vec3::new(0.04, 0.05, 0.08), skin, hair, hat: Some(("helmet", Vec3::new(0.10, 0.14, 0.24))), scarf: None, vest: true, size: 1.05, eyes: None },
        // (White from head to foot: nobody else dares.)
        Who_::Boss => Dress { jacket: Vec3::splat(0.72), trousers: Vec3::splat(0.55), skin, hair, hat: Some(("cap", GANGS[b.gang as usize % 3])), scarf: Some(GANGS[b.gang as usize % 3]), vest: false, size: 1.3, eyes: None },
        Who_::Looter => Dress { jacket: Vec3::new(0.40, 0.42, 0.40), trousers: Vec3::new(0.11, 0.13, 0.10), skin, hair, hat: Some(("cap", Vec3::new(0.10, 0.12, 0.09))), scarf: Some(Vec3::new(0.04, 0.05, 0.05)), vest: true, size: 1.0, eyes: None },
        // (In what they wore that day.)
        kind if kind.is_dead() => {
            let rot = [Vec3::new(0.20, 0.30, 0.14), Vec3::new(0.26, 0.31, 0.20), Vec3::new(0.15, 0.22, 0.13)][n % 3];
            let runs = kind == Who_::Runner;
            Dress { jacket: if runs { rot * 0.9 } else { COATS[n % 9] * 0.32 }, trousers: COATS[(n / 3 + 4) % 9] * 0.18, skin: rot, hair: HAIRS[n / 4 % 5] * 0.6, hat: None, scarf: None, vest: false, size: if runs { 0.93 } else { 1.03 }, eyes: Some(if runs { Vec3::new(1.0, 0.30, 0.05) } else { Vec3::new(0.65, 1.0, 0.15) }) }
        }
        kind => {
            let gang = GANGS[b.gang as usize % 3];
            Dress {
                jacket: if kind == Who_::Gunner { dark * 1.6 } else { gang * 0.35 + 0.02 }, trousers: dark, skin, hair: if kind == Who_::Thug { hair } else { gang * 0.5 },
                hat: match kind {
                    Who_::Bruiser => Some(("helmet", dark * 1.5)),
                    Who_::Gunner => Some(("cap", gang)),
                    _ => None,
                },
                scarf: Some(gang), vest: kind != Who_::Thug, size: if kind == Who_::Bruiser { 1.24 } else { 1.0 }, eyes: None,
            }
        }
    }
}

/// A player, in the color they chose.
pub fn player(color: Vec3, id: u8) -> Dress {
    Dress { jacket: color * 0.34 + Vec3::splat(0.012), trousers: Vec3::new(0.045, 0.050, 0.060), skin: SKINS[id as usize % 4], hair: HAIRS[id as usize % 5], hat: Some(("cap", color)), scarf: None, vest: true, size: 1.0, eyes: None }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Stance {
    Stands,
    /// Bent over something.
    Bent,
    /// Hands over the head.
    Scared,
    /// On the floor, hands behind the back.
    Tied,
    /// Both arms out, for whoever is in front.
    Reaches,
    Lies,
}

pub struct Figure {
    pub at: Vec2,
    pub yaw: f32,
    pub walked: f32,
    pub stance: Stance,
    pub arm: Option<Arm>,
    pub bags: usize,
    pub time: f32,
}

fn high(place: &Place, at: Vec2) -> f32 {
    if place.at(at) == Tile::Road { 0.0 } else { KERB }
}

/// From the hip to the knee.
const THIGH_METRES: f32 = 0.38;
/// From the shoulder to the elbow, and as far again to the hand.
const UPPER_ARM_METRES: f32 = 0.34;

/// Where the elbow is between a shoulder and a hand: down and outward, as far as the arm is not stretched.
fn bent(shoulder: Vec3, hand: Vec3) -> Vec3 {
    let way = hand - shoulder;
    let half = way.length() * 0.5;
    let off = (UPPER_ARM_METRES * UPPER_ARM_METRES - half * half).max(0.0).sqrt();
    let out = Vec3::new(shoulder.x.signum() * 0.8, -1.0, -0.25).reject_from(way.normalize_or(Vec3::Z)).normalize_or(Vec3::NEG_Y);
    shoulder + way * 0.5 + out * off
}

/// From there to there, for a shape a metre long along +Z.
fn along(from: Vec3, to: Vec3) -> Transform {
    let way = to - from;
    Transform::from_translation(from).with_rotation(Quat::from_rotation_arc(Vec3::Z, way.normalize_or(Vec3::Z))).with_scale(Vec3::new(1.0, 1.0, way.length().max(0.01)))
}

/// Puts somebody there, and says where the tip of their gun is.
pub fn person(easel: &mut Easel, ground: f32, d: &Dress, f: &Figure) {
    let mut base = Transform::from_translation(up(f.at, ground)).with_rotation(Quat::from_rotation_y(f.yaw)).with_scale(Vec3::splat(d.size * TALLER));
    if f.stance == Stance::Lies {
        base.translation.y += 0.17;
        base = base * Transform::from_rotation(Quat::from_rotation_x(-FRAC_PI_2)).with_translation(Vec3::new(0.0, 0.0, 0.9));
    }
    if f.stance == Stance::Tied {
        base.translation.y -= 0.66 * base.scale.y;
    }
    const STRIDE: f32 = 1.35;
    let swing = (f.walked / STRIDE * PI).sin() * if f.stance == Stance::Lies { 0.15 } else { 0.62 };
    let mut put = |name: &str, at: Transform, tint: Vec3| easel.put(name, base * at, Paint::Tint(tint));
    for (x, way) in [(-0.092, 1.0), (0.092, -1.0)] {
        // The knee bends while that leg comes forward; standing, neither is quite straight.
        let step = (f.walked / STRIDE * PI).cos() * way;
        let (hip, knee) = match f.stance {
            Stance::Tied => (-1.5, 0.25),
            Stance::Lies => (swing * way, 0.25 + 0.2 * way),
            _ if swing.abs() < 0.01 && step.abs() > 0.99 => (-0.05, 0.08),
            _ => (swing * way - 0.10, 0.14 + (-step).max(0.0) * 0.85),
        };
        let thigh = Transform::from_xyz(x, 0.80, 0.0).with_rotation(Quat::from_rotation_x(hip));
        put("thigh", thigh, d.trousers);
        put("shin", thigh * Transform::from_xyz(0.0, -THIGH_METRES, 0.0).with_rotation(Quat::from_rotation_x(knee)), d.trousers);
    }
    let bend = if f.stance == Stance::Bent { 0.75 } else { 0.10 };
    // (Above the hips, everything leans.)
    let upper = Transform::from_xyz(0.0, 0.8, 0.0).with_rotation(Quat::from_rotation_x(bend)) * Transform::from_xyz(0.0, -0.8, 0.0);
    put("torso", upper, d.jacket);
    if d.vest {
        put("vest", upper, Vec3::ONE);
    }
    put("head", upper, d.skin);
    match d.hat {
        Some((hat, tint)) => put(hat, upper, tint),
        None => put("hair", upper, d.hair),
    }
    if let Some(tint) = d.scarf {
        put("scarf", upper, tint);
    }
    // What is carried home: all in one duffel bag, slung across the back. The more is in it, the fatter it is.
    if f.bags > 0 {
        let full = ((f.bags - 1) as f32 / (BULGES - 1) as f32).min(1.0);
        let (long, thick) = (0.80 + 0.22 * full, 0.56 + 0.52 * full);
        const SLANT: f32 = 0.62;
        let turn = Quat::from_rotation_z(SLANT) * Quat::from_rotation_x(-1.15);
        // (Its middle; its shape stands on the ground.)
        let middle = Vec3::new(0.0, 1.10, -0.13 - DUFFEL_RADIUS * thick);
        let at = Transform::from_translation(middle - turn * Vec3::Y * DUFFEL_RADIUS * thick).with_rotation(turn).with_scale(Vec3::new(long, thick, thick));
        put("duffel", upper * at, Vec3::new(0.16, 0.17, 0.12));
        put("strap", upper * Transform::from_xyz(0.0, 1.17, 0.0).with_rotation(Quat::from_rotation_z(SLANT + FRAC_PI_2)).with_scale(Vec3::new(1.0, 0.86, 0.53)), Vec3::new(0.07, 0.07, 0.055));
    }
    let shoulders = [Vec3::new(-0.225, 1.29, 0.0), Vec3::new(0.225, 1.29, 0.0)];
    let hands = match (f.stance, f.arm) {
        (Stance::Scared, _) => [Vec3::new(-0.13, 1.72, 0.06), Vec3::new(0.13, 1.72, 0.06)],
        (Stance::Tied, _) => [Vec3::new(-0.10, 0.92, -0.22), Vec3::new(0.10, 0.92, -0.22)],
        (Stance::Bent, _) => {
            let s = (f.time * 11.0).sin() * 0.09;
            [Vec3::new(-0.16, 1.15 + s, 0.42), Vec3::new(0.16, 1.15 - s, 0.42)]
        }
        (Stance::Reaches, _) => {
            let s = (f.time * 3.1 + f.walked).sin() * 0.07;
            [Vec3::new(-0.20, 1.30 + s, 0.66), Vec3::new(0.18, 1.22 - s, 0.72)]
        }
        (Stance::Lies, _) => [Vec3::new(-0.62, 1.0, 0.05), Vec3::new(0.58, 1.30, 0.05)],
        (_, Some(arm)) if art::two_hands(arm.gun) => [Vec3::new(-0.02, GUN_HIGH - 0.02, 0.62), Vec3::new(0.12, GUN_HIGH - 0.08, 0.30)],
        (_, Some(_)) => [Vec3::new(0.03, GUN_HIGH - 0.06, 0.50), Vec3::new(0.09, GUN_HIGH - 0.05, 0.52)],
        _ => [Vec3::new(-0.33, 0.78, swing * 0.35), Vec3::new(0.33, 0.78, -swing * 0.35)],
    };
    for (from, to) in shoulders.into_iter().zip(hands) {
        let elbow = bent(from, to);
        put("shoulder", upper * Transform::from_translation(from), d.jacket * 0.92);
        put("arm", upper * along(from, elbow), d.jacket * 0.90);
        put("elbow", upper * Transform::from_translation(elbow), d.jacket * 0.88);
        put("arm", upper * along(elbow, to).with_scale(Vec3::new(0.86, 0.86, (to - elbow).length().max(0.01))), d.jacket * 0.86);
        put("hand", upper * Transform::from_translation(to).with_rotation(along(elbow, to).rotation), d.skin);
    }
    if let Some(arm) = f.arm.filter(|_| f.stance == Stance::Stands) {
        let grip = if art::two_hands(arm.gun) { Vec3::new(0.10, GUN_HIGH, 0.30) } else { Vec3::new(0.06, GUN_HIGH, 0.55) };
        put(&format!("gun{}", arm.gun), upper * Transform::from_translation(grip), arm.rarity.color());
    }
    if let Some(color) = d.eyes.filter(|_| f.stance != Stance::Lies) {
        for x in [-0.040, 0.040] {
            easel.put_light("ball", base * upper * Transform::from_xyz(x, 1.612, 0.118).with_scale(Vec3::splat(0.026)), Paint::Light(color * 5.0));
        }
    }
}

fn near(focus: Vec2, at: Vec2, more: f32) -> bool {
    let d = (at - focus).abs();
    d.x < NEAR.x + more && d.y < NEAR.y + more
}

/// With so many stash bags in it the bag on somebody's back is as fat as it gets; and how thick its shape is.
const BULGES: usize = 6;
const DUFFEL_RADIUS: f32 = 0.2;

#[expect(clippy::too_many_arguments, reason = "a system asks for what it needs")]
pub fn draw(mut scene: ResMut<Scene>, mut r: ResMut<Round>, room: Res<Room>, shell: Res<Shell>, kit: Res<Kit>, mut easel: ResMut<Easel>, mut sparks: ResMut<Sparks>, mut hud: ResMut<Hud>, settings: Res<Settings>, time: Res<Time>) {
    let (s, easel, sparks) = (&mut *scene, &mut *easel, &mut *sparks);
    let (dt, now) = (time.delta_secs(), time.elapsed_secs());
    (s.zip, s.reveal) = (false, None);
    if !s.shaped {
        s.shaped = true;
        art::shapes(easel);
        (easel.corners, easel.fine) = (true, true);
        easel.vignette = VIGNETTE;
    }
    if !room.playing() {
        s.title += dt;
        r.title = wander(&r.place, s.title);
    }
    let r = &*r;
    let place = &r.place;
    let indoors = room.playing() && r.indoors() && r.city.ride <= 0.0;
    if s.built.map(|b| (b.0, b.2)) != Some((place.seed, indoors)) {
        if let Some((_, roofs, _)) = s.built {
            (0..roofs).for_each(|i| easel.forget(&format!("roof{i}")));
        }
        if indoors {
            art::house(easel, place);
        } else {
            s.trees = art::city(easel, place);
            for (i, b) in place.buildings.iter().enumerate() {
                easel.shape(format!("roof{i}"), art::roof(b, place.quarter));
            }
        }
        // (Through the door: it was dark a moment before, and light comes back slowly.)
        if s.built.is_some_and(|b| b.0 == place.seed) {
            s.dark = 1.0;
        }
        s.built = Some((place.seed, if indoors { 0 } else { place.buildings.len() }, indoors));
        // (Doors that were open already do not swing once more.)
        s.swung = (0..place.house.doors.len()).map(|i| (if place.is_shut(i) { 0.0 } else { 1.0 }, 1.0)).collect();
        s.lit = vec![0.0; place.house.rooms.len()];
        (s.lifted, s.focus) = (vec![0.0; place.buildings.len()], None);
        s.seen.clear();
        s.flashes.clear();
        sparks.clear();
    }
    // (For as long as nobody is left to look at, one stays at home.)
    let homeward = r.me.home.filter(|_| room.playing() && r.watched().1.is_none());
    // (And all pages about it have it behind them; only bags are opened on the bench.)
    let den = match shell.page() {
        Some(Page::Game(page)) if !room.playing() && !matches!(page, RESULT | BAGS) => Some(page),
        _ => shell.searched().filter(|_| !room.playing()),
    };
    let home = homeward.is_some() || den.is_some();
    if s.homeward != home {
        (s.homeward, s.dark) = (home, 1.0);
        sparks.clear();
    }
    let sky = match homeward {
        Some((way, t)) if !crate::home::is_outdoors(way, t) => Sky::Under,
        Some(_) => Sky::Dusk(r.place.quarter),
        None if den.is_some() || shell.page() == Some(Page::Game(BAGS)) => Sky::Under,
        None if indoors => Sky::House,
        None if r.city.outbreak() => Sky::Sick(r.place.quarter),
        None => Sky::Dusk(r.place.quarter),
    };
    if s.sky != Some(sky) {
        s.sky = Some(sky);
        easel.air = Some(match sky { Sky::Dusk(quarter) => air(quarter), Sky::Sick(quarter) => sick_air(quarter), Sky::House => house_air(), Sky::Under => under_air() });
    }
    // (Every quarter has a sky of its own, and it takes a moment to make: nobody has to watch that.)
    s.dark = if easel.sky_ready() { (s.dark - dt * 1.7).max(0.0) } else { 1.0 };
    let going = if room.playing() && matches!(r.me.busy, Busy::Enter | Busy::Exit) { r.me.done } else { 0.0 };
    easel.dim = 1.0 - s.dark.max(going).clamp(0.0, 1.0).powi(2);
    easel.wider = 0.0;
    if shell.page() == Some(Page::Game(BAGS)) {
        bench(s, &kit, easel, sparks, now, dt);
        return;
    }
    s.bench = (kit.openings.0, 99.0);
    if let Some(page) = den {
        s.focus = None;
        crate::hideout::behind_menu(easel, page, &mut s.den, player(room.color(room.me), room.me), kit.bags, now, dt);
        return;
    }
    s.den = None;

    if let Some((way, t)) = homeward {
        s.focus = None;
        easel.dim = 1.0;
        crate::home::draw(r, way, t, player(room.color(room.me), room.me), kit.bags, easel, sparks, now, dt);
        return;
    }
    if room.playing() && r.city.ride > 0.0 {
        s.focus = None;
        crate::ride::draw(r, &room, easel, sparks, now, dt);
        return;
    }

    // ---- Where one looks from -----------------------------------------------------------------
    let on = room.playing();
    let me = &r.me;
    let (watched, friend) = r.watched();
    let playing = on && friend.is_none();
    let mut want = watched;
    let mut zoom = 1.0;
    if on {
        if me.state == State::Up {
            want += me.aim * (0.26 + 0.14 * me.focus);
            // (Who looks through a good sight sees farther.)
            let sight = me.held().and_then(|h| h.arm.parts[0]).map_or(0.0, |r| 0.05 + 0.05 * r as u8 as f32);
            zoom += (0.08 + sight) * me.focus;
        }
    } else {
        want = r.title;
        zoom = 1.25;
    }
    let k = 1.0 - (-dt * if on { 9.0 } else { 3.0 }).exp();
    let focus = s.focus.filter(|f| f.distance(want) < 40.0).map_or(want, |f| f.lerp(want, k));
    s.focus = Some(focus);
    s.zoom = if s.zoom == 0.0 { zoom } else { s.zoom + (zoom - s.zoom) * k };
    s.shake = (s.shake - dt * 2.6).max(0.0);
    let shake = s.shake.powi(2) * settings.get("shake") * 0.55;
    let jolt = Vec3::new((now * 71.0).sin(), 0.0, (now * 57.0).cos()) * shake;
    let far = VIEW_METRES * s.zoom / 2.0 / (easel.fov.clamp(0.3, 2.0) * 0.5).tan();
    let back = Vec3::new(0.0, 1.0, if on { TILT } else { 0.85 }).normalize();
    let target = up(focus, 0.6) + jolt;
    easel.eye = Transform::from_translation(target + back * far).looking_at(target, Vec3::NEG_Z);
    if indoors {
        let skin = friend.unwrap_or(room.me);
        by_eye(s, r, easel, watched, friend, player(room.color(skin), skin), shake, now, dt);
    }
    // (What is in the house and what is in the city lies side by side, but nobody sees one from the other.)
    let near = |focus: Vec2, at: Vec2, more: f32| place.in_house(at) == indoors && (indoors || near(focus, at, more));
    if indoors {
        rooms(s, r, easel, sparks, watched, dt);
    }

    // ---- Houses --------------------------------------------------------------------------------
    let aim = me.at + me.aim;
    for (i, b) in place.buildings.iter().enumerate() {
        let half = b.lot.size() * 0.5;
        if !near(focus, b.lot.middle(), half.max_element() + 4.0) {
            continue;
        }
        let open = on && b.trade != Trade::Tower && (b.lot.holds(watched) || playing && b.lot.holds(aim) && place.sees(me.at, aim));
        let lifted = &mut s.lifted[i];
        *lifted += ((open as u8 as f32) - *lifted).clamp(-dt * 5.0, dt * 6.0);
        if *lifted < 0.98 {
            easel.sheer = *lifted;
            easel.put(&format!("roof{i}"), Transform::from_translation(up(b.lot.middle(), 0.0)), Paint::Own);
            easel.sheer = 0.0;
        }
        let light = b.trade.light();
        if *lifted > 0.05 {
            for lamp in &b.lamps {
                easel.lamp(up(*lamp, 2.6), light.lerp(Vec3::ONE, 0.25), 520.0 * *lifted, 11.0);
                // (Only its light: the lamp itself hangs on the ceiling one looks through.)
            }
        } else if b.trade != Trade::Tower && near(focus, b.door, 0.0) {
            easel.lamp(up(b.door + b.front * 1.1, 2.1), light, 260.0, 7.5);
        }
    }
    if !indoors {
        /// Not more than this is taken from a tree: one still sees that it is there.
        const SHEER: f32 = 0.72;
        for tree in s.trees.iter().filter(|t| near(focus, t.at, 6.0)) {
            easel.sheer = if on { tree.hides(watched).max(tree.hides(aim) * 0.7) * SHEER } else { 0.0 };
            easel.put(&tree.shape, tree.stands, Paint::Own);
        }
        easel.sheer = 0.0;
    }
    for p in place.props.iter().filter(|p| near(focus, p.at, 5.0)) {
        match p.kind {
            Kind::StreetLamp => {
                let out = ahead(p.yaw) * -1.2;
                // (A few are broken.)
                let flicker = if p.dice.is_multiple_of(9) && (now * 13.0 + p.dice as f32).sin() * (now * 5.3).sin() > 0.35 { 0.25 } else { 1.0 };
                easel.lamp(up(p.at + out, 4.0), place.quarter.lamp(), 430.0 * flicker, 10.5);
            }
            Kind::Fountain => {
                for i in 0..2 {
                    let a = sparks.rng.range(0.0, TAU);
                    let vel = Vec3::new(a.cos() * 0.9, 2.6 + i as f32 * 0.5, a.sin() * 0.9);
                    sparks.add(oz_arcade::sparks::Spark { at: up(p.at, 1.3), vel, color: Vec3::new(0.30, 0.5, 0.65) * 0.6, size: 0.05, life: 0.9, fall: 6.0, tail: 0.04, ..default() });
                }
            }
            Kind::CashMachine => easel.lamp(up(p.at + ahead(p.yaw) * 0.9, 1.5), Vec3::new(0.25, 0.95, 0.85), 130.0, 4.0),
            Kind::Kiosk => easel.lamp(up(p.at + ahead(p.yaw) * 1.2, 2.0), place.quarter.lamp(), 200.0, 6.0),
            _ => {}
        }
    }
    for pane in &place.panes {
        let at = place.middle_of(*pane);
        if near(focus, at, 1.0) && place.at(at) == Tile::Glass {
            // (It lies along the wall it is in.)
            let across = matches!(place.at(at + Vec2::X * 0.5), Tile::Glass | Tile::Wall) && matches!(place.at(at - Vec2::X * 0.5), Tile::Glass | Tile::Wall);
            easel.put_light("pane", Transform::from_translation(up(at, 0.0)).with_rotation(Quat::from_rotation_y(if across { FRAC_PI_2 } else { 0.0 })), Paint::Haze(Vec3::new(0.07, 0.11, 0.14)));
        }
    }
    // Steam from below, so that the streets breathe.
    for c in place.crossings.iter().filter(|c| near(focus, **c, 0.0)) {
        if sparks.rng.chance(dt * 5.0) {
            sparks.puff(up(*c + Vec2::new(1.9, -1.2), 0.15), Vec3::splat(0.10), 1, 0.5);
        }
    }

    // ---- What lies about -----------------------------------------------------------------------
    let pulse = 0.5 + 0.5 * (now * 3.2).sin();
    for (i, spot) in place.spots.iter().enumerate().filter(|(_, spot)| spot.find == Find::Bag && near(focus, spot.at, 1.0)) {
        if !r.city.is_open(i) {
            bag(easel, up(spot.at, high(place, spot.at)), i as f32, Vec3::new(0.17, 0.18, 0.13), None, pulse);
        }
    }
    for d in r.city.drops.iter().filter(|d| near(focus, d.at, 1.0)) {
        let at = up(d.at, high(place, d.at));
        match d.loot {
            Loot::Bag(rarity) => bag(easel, at, d.id as f32, rarity.color() * 0.45 + 0.02, Some(rarity), pulse),
            Loot::Ammo => easel.put("ammo", Transform::from_translation(at).with_rotation(Quat::from_rotation_y(d.id as f32)), Paint::Own),
            Loot::Medkit | Loot::Bandage => easel.put("medkit", Transform::from_translation(at).with_rotation(Quat::from_rotation_y(d.id as f32)).with_scale(Vec3::splat(if d.loot == Loot::Medkit { 1.0 } else { SMALL_MEDICINE })), Paint::Own),
            Loot::Cure | Loot::Dose => {
                let size = if d.loot == Loot::Cure { 1.0 } else { SMALL_MEDICINE };
                easel.put("cure", Transform::from_translation(at).with_rotation(Quat::from_rotation_y(d.id as f32)).with_scale(Vec3::splat(1.25 * size)), Paint::Own);
                easel.lamp(at + Vec3::Y * 0.9, CURE, (120.0 + 70.0 * pulse) * size, 4.0);
            }
            Loot::Key => {
                easel.put("key", Transform::from_translation(at + Vec3::Y * (0.75 + 0.12 * pulse)).with_rotation(Quat::from_rotation_y(now * 1.6) * Quat::from_rotation_x(0.6)).with_scale(Vec3::splat(1.8)), Paint::Own);
                easel.put_light("zone", Transform::from_translation(at + Vec3::Y * 0.05).with_scale(Vec3::new(0.7, 1.6, 0.7)), Paint::Light(NEXT_ONE * (1.0 + pulse)));
                easel.lamp(at + Vec3::Y * 1.3, NEXT_ONE, 260.0, 5.0);
            }
            _ => {}
        }
    }
    // The job.
    for (i, at) in r.city.job.open().filter(|(_, at)| near(focus, *at, 2.0)) {
        if r.city.job.task == Task::Rescue {
            let house = &place.house;
            let to = house.rooms[house.cell].lot.middle() - at;
            let worn = Dress { jacket: Vec3::new(0.62, 0.60, 0.55), trousers: Vec3::new(0.12, 0.17, 0.28), skin: SKINS[place.seed as usize % 4], hair: HAIRS[place.seed as usize / 4 % 5], hat: None, scarf: Some(Vec3::new(0.5, 0.05, 0.04)), vest: false, size: 1.0 / TALLER, eyes: None };
            person(easel, KERB, &worn, &Figure { at, yaw: to.x.atan2(to.y) + (now * 2.3).sin() * 0.05, walked: 0.0, stance: Stance::Tied, arm: None, bags: 0, time: now });
            easel.lamp(up(at + to.normalize_or_zero() * 0.9, 2.2), WORK.lerp(Vec3::ONE, 0.4), 120.0 + 40.0 * pulse, 5.0);
            continue;
        }
        let shape = match (r.city.job.task, i) {
            (Task::Radios, _) => "radio",
            (_, 0) => "case",
            _ => "locker",
        };
        let ground = up(at, high(place, at));
        easel.put(shape, Transform::from_translation(ground), Paint::Own);
        easel.put_light("zone", Transform::from_translation(ground + Vec3::Y * 0.06).with_scale(Vec3::new(1.2, 1.8, 1.2)), Paint::Light(WORK * (0.8 + pulse)));
        easel.lamp(ground + Vec3::Y * 1.9, WORK, 220.0 + 140.0 * pulse, 6.0);
    }
    // The door behind which the hostage is.
    if r.city.job.task == Task::Rescue && !r.city.job.paid {
        let at = r.city.job.sites[STREET_DOOR];
        if near(focus, at, 2.0) {
            let ground = up(at, high(place, at));
            easel.put_light("zone", Transform::from_translation(ground + Vec3::Y * 0.06).with_scale(Vec3::new(1.5, 2.2, 1.5)), Paint::Light(WORK * (0.8 + pulse)));
            easel.lamp(ground + Vec3::Y * 2.1, WORK, 300.0 + 160.0 * pulse, 7.0);
        }
    }
    // The steel door.
    if place.vault_is_shut() && near(focus, place.vault.door_at, 3.0) {
        let door = up(place.vault.door_at, 0.0);
        easel.put("door", Transform::from_translation(door).with_rotation(Quat::from_rotation_y(if place.vault.along_x { 0.0 } else { FRAC_PI_2 })), Paint::Own);
        easel.lamp(door + Vec3::Y * 2.2 + up(-me.aim.normalize_or_zero() * 1.2, 0.0), Vec3::new(1.0, 0.18, 0.10), 160.0, 5.0);
        let drills = |p: &Pose| p.busy == Busy::Drill;
        if on && (drills(&me.pose()) || r.others.iter().any(|(_, p)| drills(p))) {
            let side = if me.at.distance(place.vault.door_at) < 4.0 { (me.at - place.vault.door_at).normalize_or_zero() } else { Vec2::Y };
            let at = door + up(side * 0.6, 1.1);
            sparks.spray(at, up(side, 0.5), Vec3::new(1.0, 0.7, 0.3) * 2.0, 3, 5.0, 0.8);
            easel.lamp(at, Vec3::new(1.0, 0.75, 0.4), 500.0 * sparks.rng.range(0.5, 1.0), 7.0);
        }
    }

    // The van that brought one here, and the gate it did not reach.
    if let Some(a) = place.approach.as_ref().filter(|_| !indoors) {
        let van = a.start + Vec2::new(2.75, 0.25);
        let hood = up(van - Vec2::Y * 2.2, 1.4);
        easel.put("van", Transform::from_translation(up(van, 0.0)).with_rotation(Quat::from_rotation_y(std::f32::consts::PI)), Paint::Own);
        if near(focus, a.start, 4.0) && sparks.rng.chance(dt * 16.0) {
            sparks.puff(hood, Vec3::splat(0.11), 1, 0.7);
        }
        if near(focus, a.gate, 6.0) {
            easel.lamp(up(a.gate, 3.6), GANGS[crate::city::ruler(place.seed) as usize], 520.0, 13.0);
        }
    }

    // ---- Waypoints: a pillar of light in the color of who put it there ------------------------------
    if playing {
        for (id, at) in crate::chart::waypoints(r, &room).into_iter().filter(|(_, at)| near(focus, *at, 4.0)) {
            easel.put_light("zone", Transform::from_translation(up(at, 0.05)).with_scale(Vec3::new(0.9, 5.0, 0.9)), Paint::Light(room.color(id) * (0.8 + 0.4 * pulse)));
            easel.lamp(up(at, 1.4), room.color(id), 180.0, 5.0);
        }
    }

    // ---- The ways out ------------------------------------------------------------------------
    for e in place.exits.iter().filter(|e| near(focus, e.at, 9.0)) {
        let calls = playing && me.busy == Busy::Leave && e.at.distance(me.at) < EXIT_METRES;
        let color = if e.way == Way::Van { NEXT_ONE } else { WAY_OUT };
        // (A van nobody has a key for is hardly lit.)
        let shut = playing && !me.leads(e.way);
        let glow = if calls { 1.4 + pulse } else if shut { 0.30 } else { 0.7 + 0.3 * pulse };
        easel.put_light("zone", Transform::from_translation(up(e.at, 0.05)).with_scale(Vec3::new(EXIT_METRES, 2.0, EXIT_METRES)), Paint::Light(color * glow));
        easel.lamp(up(e.at, 1.6), color, 300.0 * glow, 9.0);
        if e.way == Way::Van {
            let van = e.at + Vec2::new(-2.75, 0.25);
            easel.put("van", Transform::from_translation(up(van, 0.0)), Paint::Own);
            easel.lamp(up(van + Vec2::Y * 4.0, 0.9), Vec3::new(1.0, 0.95, 0.8), 350.0, 9.0);
        } else {
            easel.put("manhole", Transform::from_translation(up(e.at, 0.0)), Paint::Own);
            if sparks.rng.chance(dt * 6.0) {
                sparks.puff(up(e.at, 0.2), Vec3::new(0.08, 0.11, 0.09), 1, 0.6);
            }
        }
        // A flare, and its smoke.
        let flare = up(e.at + Vec2::new(2.6, -2.2), 0.1);
        easel.put_light("ball", Transform::from_translation(flare).with_scale(Vec3::splat(0.07)), Paint::Light(color * 6.0));
        if sparks.rng.chance(dt * if calls { 26.0 } else { 9.0 }) {
            sparks.puff(flare + Vec3::Y * 0.3, color * 0.16, 1, 0.6);
        }
    }

    // ---- Everybody ------------------------------------------------------------------------------
    let eyes = if playing { Some(me.at) } else { friend.map(|_| watched) };
    for news in &r.news {
        match news {
            News::Says(id, Shout::Peace) => drop(s.hands_up.insert(*id, HANDS_UP_SECONDS)),
            News::Says(id, Shout::Bags) => drop(s.hands_up.remove(id)),
            _ => {}
        }
    }
    s.hands_up.retain(|_, left| {
        *left -= dt;
        *left > 0.0
    });
    s.seen.retain(|id, _| r.city.bodies.iter().any(|b| b.id == *id));
    for b in r.city.nests().filter(|b| near(focus, b.at, 12.0)) {
        nest(easel, sparks, place, b, now, dt);
    }
    for b in r.city.bodies.iter().filter(|b| b.kind != Who_::Nest && near(focus, b.at, 1.0)) {
        let clear = eyes.is_none_or(|from| place.sees(from, b.at));
        let k = s.seen.entry(b.id).or_insert(clear as u8 as f32);
        *k += ((clear as u8 as f32) - *k).clamp(-dt * 3.0, dt * 9.0);
        if *k < 0.05 {
            continue;
        }
        easel.sheer = 1.0 - *k;
        let stance = match b.mood {
            Mood::Dead => Stance::Lies,
            _ if b.kind.is_dead() => Stance::Reaches,
            // (Hands up: they mean no harm.)
            _ if s.hands_up.contains_key(&b.id) => Stance::Scared,
            Mood::Searches => Stance::Bent,
            Mood::Flees => Stance::Scared,
            _ => Stance::Stands,
        };
        let arm = (b.kind != Who_::Folk && !b.kind.is_dead() && stance != Stance::Scared).then_some(b.arm);
        // (A friend is still to be known by their color.)
        let mut worn = dress(b);
        if let Some(id) = b.player {
            worn = Dress { skin: worn.skin, eyes: worn.eyes, ..player(room.color(id), id) };
            let ring = if b.mood == Mood::Dead { CURE * (1.0 + pulse) } else { room.color(id) * 0.9 };
            easel.put_light("zone", Transform::from_translation(up(b.at, high(place, b.at) + 0.10)).with_scale(Vec3::new(0.95, 1.6, 0.95)), Paint::Light(ring));
            easel.lamp(up(b.at, 2.2), ring, 200.0, 6.0);
        }
        if indoors {
            worn.size /= TALLER;
        }
        person(easel, high(place, b.at), &worn, &Figure { at: b.at, yaw: b.yaw, walked: b.walked, stance, arm, bags: b.bags as usize, time: now });
        easel.sheer = 0.0;
        // Whoever is after somebody is easy to tell from whoever is not.
        if matches!(b.mood, Mood::Fights) && *k > 0.5 && !indoors {
            easel.put_light("zone", Transform::from_translation(up(b.at, high(place, b.at) + 0.08)).with_scale(Vec3::new(0.66, 1.6, 0.66)), Paint::Light(Vec3::new(1.0, 0.08, 0.05) * 1.6));
        }
    }
    let mut others: Vec<(u8, Pose)> = if on { r.others.clone() } else { Vec::new() };
    if on {
        others.push((room.me, me.pose()));
    }
    for (id, p) in others.iter().filter(|(_, p)| !matches!(p.state, State::Gone | State::Turned)) {
        let color = room.color(*id);
        // (Nobody sees the one out of whose eyes one looks; nor who is in the house, from the street.)
        if indoors && (*id == room.me && playing || Some(*id) == friend) || place.in_house(p.at) != indoors || indoors && p.at.distance(watched) < 0.45 {
            continue;
        }
        let hidden = r.city.free && eyes.is_some_and(|from| !place.sees(from, p.at)) && Some(*id) != friend && *id != room.me;
        if hidden {
            continue;
        }
        let stance = match (p.state, p.busy) {
            (State::Down, _) => Stance::Lies,
            (_, Busy::Search(_) | Busy::Take(_) | Busy::Raise(_) | Busy::Heal | Busy::Inject | Busy::Job(_) | Busy::Drill | Busy::Cure(_) | Busy::Enter | Busy::Exit) => Stance::Bent,
            _ => Stance::Stands,
        };
        let worn = player(color, *id);
        let worn = Dress { size: if indoors { worn.size / TALLER } else { worn.size }, ..worn };
        person(easel, high(place, p.at), &worn, &Figure { at: p.at, yaw: p.yaw, walked: p.walked, stance, arm: (!p.empty).then_some(p.arm), bags: p.bags as usize, time: now });
        // A ring under everyone's feet, to be found again in a crowd.
        easel.put_light("zone", Transform::from_translation(up(p.at, high(place, p.at) + 0.08)).with_scale(Vec3::new(0.70, 1.6, 0.70)), Paint::Light(color * if *id == room.me { 1.6 } else { 0.9 }));
        easel.lamp(up(p.at + ahead(p.yaw) * 1.2, 2.2), Vec3::new(1.0, 0.92, 0.82), 240.0, 8.0);
    }

    // ---- What flies --------------------------------------------------------------------------------
    for shot in r.shots.iter().filter(|shot| near(focus, shot.at, 4.0)) {
        fly(easel, sparks, shot, room.me, dt);
    }
    for l in r.landed.iter().filter(|l| near(focus, l.at, 6.0)) {
        let at = up(l.at, l.shot.high().max(0.2));
        let back = up(-l.shot.vel.normalize_or_zero(), 0.4);
        if l.shot.burst_metres > 0.0 {
            sparks.blast(at, FIRE, l.shot.burst_metres * 0.55);
            sparks.puff(up(l.at, 0.6), Vec3::splat(0.035), 10, l.shot.burst_metres * 0.5);
            s.flashes.push(Flash { at: up(l.at, 1.4), color: FIRE, power: 4_000.0, left: 0.35, life: 0.35 });
            s.shake = s.shake.max(1.3 - l.at.distance(me.at) * 0.05).min(1.4);
            hud.flash(FIRE, 0.16 * (1.0 - l.at.distance(me.at) / 14.0).max(0.0));
            continue;
        }
        match (l.shot.load, l.hit) {
            (Load::Flame, Hit::Spent) => {}
            (Load::Flame, _) => sparks.puff(at, FIRE * 0.25, 1, 0.3),
            (_, Hit::Someone(_)) => {
                sparks.puff(at, BLOOD, 2, 0.18);
                sparks.spray(at, -back, BLOOD * 3.0, 4, 4.0, 0.4);
            }
            (_, Hit::Hard) => {
                sparks.spray(at, back, Vec3::new(1.0, 0.75, 0.4), 5, 5.0, 0.6);
                sparks.puff(at, Vec3::splat(0.07), 1, 0.18);
            }
            _ => {}
        }
    }
    let mut fired: Vec<(Who, crate::shots::Fire)> = r.fx.iter().filter_map(|fx| if let Fx::Fire(f) = fx { Some((Who::Player(room.me), *f)) } else { None }).collect();
    for news in &r.news {
        match news {
            News::Fire(who, f) if *who != Who::Player(room.me) || !on => fired.push((*who, *f)),
            News::Shatter(tile) => {
                let at = up(place.middle_of(*tile as usize), 1.4);
                if let Some(i) = place.house.doors.iter().position(|d| d.tiles.contains(&(*tile as usize))) {
                    if indoors {
                        // Splinters, and it flies open away from whoever is closer.
                        let d = &place.house.doors[i];
                        let who = others.iter().map(|(_, p)| p.at).min_by(|a, b| a.distance(d.at).total_cmp(&b.distance(d.at))).unwrap_or(watched);
                        s.swung[i].1 = if (d.at - who).dot(d.through()) >= 0.0 { 1.0 } else { -1.0 };
                        sparks.spray(up(d.at, 1.1), up(d.through() * s.swung[i].1, 0.3), Vec3::new(0.30, 0.20, 0.11), 14, 4.5, 0.9);
                        sparks.puff(up(d.at, 0.5), Vec3::splat(0.06), 5, 0.6);
                        s.shake = s.shake.max(0.6 - d.at.distance(watched) * 0.06);
                    }
                } else if near(focus, place.middle_of(*tile as usize), 2.0) {
                    for _ in 0..3 {
                        let drop = at + Vec3::Y * sparks.rng.range(-0.8, 0.8);
                        sparks.burst(drop, Vec3::new(0.5, 0.75, 0.9), 5, 2.6);
                    }
                }
            }
            News::Nest(at, _) if near(focus, *at, 6.0) => {
                sparks.blast(up(*at, 0.9), NEST, 1.6);
                sparks.burst(up(*at, 1.0), NEST, 50, 7.0);
                sparks.puff(up(*at, 0.8), BLOOD, 16, 1.2);
                sparks.hoop(up(*at, 0.3), Vec3::Y, NEST * 1.5, 5.0, 0.9);
                s.flashes.push(Flash { at: up(*at, 1.6), color: NEST, power: 3_000.0, left: 0.5, life: 0.5 });
                s.shake = s.shake.max(0.9);
            }
            News::Died { at, .. } if near(focus, *at, 0.0) => sparks.puff(up(*at, 0.8), BLOOD, 5, 0.35),
            News::Bite(at) if near(focus, *at, 0.0) => {
                sparks.puff(up(*at, 1.2), BLOOD, 3, 0.2);
                sparks.spray(up(*at, 1.2), Vec3::Y, BLOOD * 3.0, 6, 3.0, 0.9);
            }
            News::Cured(_, at, _) => {
                sparks.hoop(up(*at, 0.3), Vec3::Y, CURE * 1.5, 2.6, 0.8);
                sparks.burst(up(*at, 1.2), CURE, 24, 5.0);
            }
            News::Opened { spot, loot: Loot::Bag(rarity), .. } => {
                let at = place.spots[*spot as usize].at;
                sparks.hoop(up(at, 0.5), Vec3::Y, rarity.color() * 1.5, 1.6, 0.5);
            }
            News::Gone(at) => sparks.puff(up(*at, 0.8), Vec3::splat(0.1), 8, 0.8),
            _ => {}
        }
    }
    for (who, f) in fired.iter().filter(|(_, f)| near(focus, f.at, 3.0)) {
        let g = gun(f.arm.gun);
        let mine = indoors && playing && *who == Who::Player(room.me);
        let tip = if mine { easel.eye * Vec3::new(0.055, -0.05, -0.48) } else { up(f.at + ahead(f.yaw) * 0.45, GUN_HIGH + 0.1) };
        if mine {
            s.kick = (s.kick + 0.35 + g.damage * g.pellets as f32 * 0.008).min(1.4);
        }
        if g.load != Load::Flame {
            let size = 0.16 + 0.05 * (g.damage * g.pellets as f32 / 30.0).min(4.0);
            sparks.flash(tip, FIRE * 3.0 + 1.0, size * if mine { 0.35 } else { 1.6 }, 0.05);
            sparks.spray(tip, up(ahead(f.yaw), 0.0), FIRE * 2.0, 2, 7.0, 0.25);
            if g.damage * g.pellets as f32 > 60.0 && !mine {
                sparks.puff(tip, Vec3::splat(0.09), 3, 0.35);
            }
            s.flashes.push(Flash { at: tip + Vec3::Y * 0.4, color: Vec3::new(1.0, 0.7, 0.35), power: 500.0, left: 0.06, life: 0.06 });
        } else if sparks.rng.chance(0.3) {
            s.flashes.push(Flash { at: tip + up(ahead(f.yaw) * 2.5, 0.4), color: FIRE, power: 700.0, left: 0.12, life: 0.12 });
        }
        if *who == Who::Player(room.me) {
            s.shake = s.shake.max((0.10 + g.kick * 5.0 + g.damage * g.pellets as f32 * 0.0022).min(0.75));
        }
    }
    for fx in &r.fx {
        match fx {
            Fx::Hurt { amount, .. } => {
                s.shake = s.shake.max(0.35 + amount * 0.015).min(1.2);
                hud.flash(Vec3::new(0.9, 0.05, 0.03), (0.05 + amount * 0.004).min(0.20));
            }
            Fx::Level(_) => {
                sparks.hoop(up(me.at, 0.2), Vec3::Y, Vec3::new(1.0, 0.8, 0.3) * 1.5, 3.0, 0.8);
                sparks.burst(up(me.at, 1.2), Vec3::new(1.0, 0.8, 0.3), 26, 5.0);
            }
            Fx::Done => {
                sparks.hoop(up(me.at, 0.2), Vec3::Y, WORK * 1.5, 4.0, 0.9);
                sparks.burst(up(me.at, 1.2), WORK, 30, 6.0);
            }
            Fx::Turned => hud.flash(Vec3::new(0.35, 0.9, 0.10), 0.35),
            Fx::Infected(_) => hud.flash(Vec3::new(0.45, 0.8, 0.10), 0.22),
            Fx::Healed | Fx::Raised | Fx::Cured | Fx::Cleansed | Fx::Eased => sparks.hoop(up(me.at, 0.3), Vec3::Y, Vec3::new(0.3, 1.0, 0.5), 1.6, 0.5),
            _ => {}
        }
    }
    s.flashes.retain_mut(|f| {
        f.left -= dt;
        if f.left > 0.0 {
            easel.lamp(f.at, f.color, f.power * f.left / f.life, 12.0);
        }
        f.left > 0.0
    });
}

/// Out of somebody's eyes: where the head is, and what it holds before it.
#[expect(clippy::too_many_arguments, reason = "as the one it is a part of")]
fn by_eye(s: &mut Scene, r: &Round, easel: &mut Easel, watched: Vec2, friend: Option<u8>, worn: Dress, shake: f32, now: f32, dt: f32) {
    /// What is in hand is drawn so small and so near that it never reaches into a wall.
    const SMALL: f32 = 0.4;
    /// Aiming steadily: so many degrees less to be seen.
    const CLOSER_DEGREES: f32 = 18.0;
    const DOWN_METRES: f32 = 0.45;
    let me = &r.me;
    let pose = friend.and_then(|id| r.others.iter().find(|(o, _)| *o == id)).map_or_else(|| me.pose(), |(_, p)| *p);
    let (pitch, focus) = if friend.is_some() { (0.0, 0.0) } else { (me.pitch, me.focus) };
    s.kick *= (-dt * 9.0).exp();
    // (A step every so often, and the head goes with it.)
    let step = pose.walked * 2.3;
    let bob = Vec2::new((step * 0.5).sin(), step.sin()) * 0.018 * (1.0 - 0.7 * focus);
    let down = pose.state == State::Down;
    let high = if down { DOWN_METRES } else { EYE_METRES };
    let pitch = (pitch + s.kick * 0.012 + (now * 71.0).sin() * shake * 0.09).clamp(-1.5, 1.5);
    let yaw = pose.yaw + (now * 57.0).cos() * shake * 0.07;
    let way = up(ahead(yaw) * pitch.cos(), pitch.sin());
    let eye = Transform::from_translation(up(watched, high + bob.y)).looking_to(way, Vec3::Y);
    easel.eye = eye * Transform::from_rotation(Quat::from_rotation_z(if down { 0.35 } else { bob.x * 0.12 }));
    easel.wider = -CLOSER_DEGREES * focus;
    // The light on the gun: what one looks at is never quite dark.
    // (Right in front of a wall it gives less, or that would blind.)
    const FULL_METRES: f32 = 6.0;
    let wall = r.place.ray(watched, watched + ahead(yaw) * FULL_METRES, Tile::stops_shots).map_or(FULL_METRES, |(far, _)| far);
    let power = 2_800.0 * (wall / FULL_METRES).powf(2.0).max(0.03);
    let from = eye.translation + way * (wall - 0.15).clamp(0.05, 0.5) + eye.right() * 0.05;
    if pose.light && !down {
        easel.spot(from, from + way * 6.0, Vec3::new(1.0, 0.95, 0.86), power, 22.0, 0.62);
    }
    // (And that of the nearest friend.)
    let near = r.others.iter().filter(|(id, p)| Some(*id) != friend && p.light && p.state == State::Up && r.place.in_house(p.at)).min_by(|(_, a), (_, b)| a.at.distance(watched).total_cmp(&b.at.distance(watched)));
    if let Some((_, p)) = near {
        let from = up(p.at + ahead(p.yaw) * 0.6, GUN_HIGH);
        easel.spot(from, from + up(ahead(p.yaw), 0.0), Vec3::new(1.0, 0.95, 0.86), 800.0, 18.0, 0.55);
    }
    if down || pose.empty || pose.state != State::Up {
        return;
    }
    let busy = !matches!(pose.busy, Busy::No | Busy::Reload);
    let turning = if friend.is_none() && me.busy == Busy::Reload { (me.done * PI).sin() } else { 0.0 };
    let low = if busy { 0.34 } else { 0.16 * turning };
    let two = art::two_hands(pose.arm.gun);
    let side = 0.17 * (1.0 - focus) + 0.004;
    let hold = Vec3::new(side + bob.x * 0.6, -0.19 + 0.045 * focus - low + bob.y * 0.5, -0.50 + 0.10 * s.kick);
    let turn = Quat::from_rotation_x(0.10 * s.kick - 0.9 * low - 0.5 * turning) * Quat::from_rotation_z(-0.6 * turning) * Quat::from_rotation_y(0.05 * (1.0 - focus));
    // (Guns point along +Z, and one looks along -Z.)
    let grip = eye * Transform::from_scale(Vec3::splat(SMALL)) * Transform::from_translation(hold).with_rotation(turn) * Transform::from_rotation(Quat::from_rotation_y(PI));
    easel.airy = true;
    easel.put(&format!("gun{}", pose.arm.gun), grip, Paint::Tint(pose.arm.rarity.color()));
    // (In here +X is to the left.)
    let hands = if two { [(Vec3::new(-0.01, -0.09, -0.02), Vec3::new(-0.16, -0.42, -0.42)), (Vec3::new(0.02, -0.065, 0.33), Vec3::new(0.34, -0.42, -0.30))] } else { [(Vec3::new(-0.01, -0.09, -0.02), Vec3::new(-0.14, -0.42, -0.42)), (Vec3::new(0.035, -0.12, 0.01), Vec3::new(0.32, -0.42, -0.38))] };
    for (hand, elbow) in hands {
        easel.put("hand", grip * Transform::from_translation(hand).with_scale(Vec3::splat(0.8)), Paint::Tint(worn.skin));
        easel.put("arm", grip * along(elbow, hand), Paint::Tint(worn.jacket * 0.85));
    }
    easel.airy = false;
}

/// The lamps of the rooms one can look into, and the doors between them.
fn rooms(s: &mut Scene, r: &Round, easel: &mut Easel, sparks: &mut Sparks, watched: Vec2, dt: f32) {
    let house = &r.place.house;
    // (Light does not stop at walls here, so lamps behind shut doors are left out.)
    let mut steps = vec![u8::MAX; house.rooms.len()];
    if let Some(i) = house.room(watched).or_else(|| (0..steps.len()).min_by(|a, b| house.rooms[*a].lot.middle().distance(watched).total_cmp(&house.rooms[*b].lot.middle().distance(watched)))) {
        steps[i] = 0;
    }
    for step in 0..2 {
        for (_, d) in house.doors.iter().enumerate().filter(|(i, _)| !r.place.is_shut(*i)) {
            let [Some(a), Some(b)] = [-1.0, 1.0].map(|k| house.room(d.at + d.through() * k * TILE)) else { continue };
            for (a, b) in [(a, b), (b, a)] {
                if steps[a] == step {
                    steps[b] = steps[b].min(step + 1);
                }
            }
        }
    }
    for (i, room) in house.rooms.iter().enumerate() {
        let want = if steps[i] < u8::MAX { 1.0 } else { 0.0 };
        s.lit[i] += (want - s.lit[i]).clamp(-dt * 3.0, dt * 6.0);
        // (Some are about to give up: in there one wants the flashlight.)
        let weak = if !art::is_dim(i) { 1.0 } else if sparks.rng.chance(0.07) { 0.05 } else { 0.16 };
        for at in art::lamps_of(room.lot).into_iter().filter(|_| s.lit[i] > 0.02) {
            easel.lamp(up(at, crate::place::WALL_HIGH - 0.55), art::light_of(room.what), 270.0 * s.lit[i] * weak, 9.5);
        }
    }
    /// So fast a door flies open, and so far, in radians.
    const DOOR_SECONDS: f32 = 0.16;
    const OPEN: f32 = 1.75;
    for (i, d) in house.doors.iter().enumerate() {
        let (open, side) = &mut s.swung[i];
        if !r.place.is_shut(i) {
            *open = (*open + dt / DOOR_SECONDS).min(1.0);
        }
        let along = d.through().perp().abs();
        let hinge = d.at - along * (crate::house::DOOR as f32 * TILE * 0.5 - 0.07);
        // (From its hinge it reaches along X, or along Z; then it goes to the side that `through` says.)
        let (yaw, sign) = if d.along_x { (0.0, -1.0) } else { (-FRAC_PI_2, 1.0) };
        let eased = 1.0 - (1.0 - *open).powi(2);
        easel.put("leaf", Transform::from_translation(up(hinge, 0.0)).with_rotation(Quat::from_rotation_y(yaw + sign * *side * OPEN * eased)), Paint::Own);
    }
}

/// A nest: a heap of flesh that breathes, with roots along the floor; and what of it grows out of the door,
/// so that the house is known from the street.
fn nest(easel: &mut Easel, sparks: &mut Sparks, place: &Place, b: &Body, now: f32, dt: f32) {
    let foot = up(b.at, high(place, b.at));
    let mut blob = |at: Vec3, size: Vec3, paint: Paint| easel.put("ball", Transform::from_translation(at).with_scale(size), paint);
    // (It beats faster the worse it is hurt.)
    let beat = 0.5 + 0.5 * (now * (2.6 + 6.0 * (1.0 - b.health))).sin();
    let flesh = |i: usize| Paint::Tint(Vec3::new(0.24, 0.035, 0.06) * (0.7 + 0.12 * (i % 5) as f32));
    blob(foot + Vec3::Y * 0.5, Vec3::new(0.95, 0.85 + 0.10 * beat, 0.95), flesh(4));
    for i in 0..7 {
        let way = Vec2::from_angle(i as f32 * 0.9 + 0.3);
        let swell = 0.36 + 0.05 * (now * 2.1 + i as f32 * 1.7).sin();
        blob(foot + up(way * 0.85, 0.28), Vec3::splat(swell), flesh(i));
        // Sacs that shine.
        blob(foot + up(way * 0.55, 0.95 + 0.05 * beat), Vec3::splat(0.17 + 0.03 * beat), Paint::Light(NEST * (0.35 + 0.8 * beat)));
        for step in 1..5 {
            let bend = Vec2::from_angle(i as f32 * 0.9 + 0.3 + 0.25 * (step as f32 + i as f32).sin());
            let at = b.at + bend * (0.9 + 0.42 * step as f32);
            if place.fits_at(at) {
                blob(up(at, high(place, at) + 0.03), Vec3::new(0.26, 0.09, 0.26) * (1.25 - 0.17 * step as f32), flesh(i + step));
            }
        }
    }
    easel.lamp(foot + Vec3::Y * 2.0, NEST, 110.0 + 130.0 * beat, 8.0);
    if sparks.rng.chance(dt * 5.0) {
        let from = foot + Vec3::new(sparks.rng.range(-1.2, 1.2), 0.6, sparks.rng.range(-1.2, 1.2));
        sparks.add(oz_arcade::sparks::Spark { at: from, vel: Vec3::Y * 0.7, color: NEST * 1.6, size: 0.035, life: 1.8, ..default() });
    }
    let Some(house) = place.building(b.at).map(|i| &place.buildings[i]) else { return };
    let along = house.front.perp();
    for i in 0..10 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let k = (i / 2) as f32;
        let at = house.door + along * side * (0.75 + 0.22 * k) + house.front * (0.25 + 0.16 * (i as f32 * 2.3).sin().abs());
        easel.put("ball", Transform::from_translation(up(at, 0.12 + 0.42 * k)).with_scale(Vec3::splat(0.34 - 0.03 * k)), flesh(i));
    }
    easel.lamp(up(house.door + house.front * 1.0, 2.2), NEST, 200.0 + 140.0 * beat, 7.0);
}

/// Behind the title one drifts over the roofs, from crossing to crossing.
fn wander(place: &Place, t: f32) -> Vec2 {
    const LEG_SECONDS: f32 = 24.0;
    let n = place.crossings.len();
    let (i, k) = ((t / LEG_SECONDS) as usize, (t / LEG_SECONDS).fract());
    place.crossings[(i * 8 + 9) % n].lerp(place.crossings[(i * 8 + 17) % n], k * k * (3.0 - 2.0 * k))
}

/// A stash bag on the ground. When it is known how good it is, that shines out of it.
fn bag(easel: &mut Easel, at: Vec3, turn: f32, tint: Vec3, rarity: Option<Rarity>, pulse: f32) {
    let glow = rarity.map_or(Vec3::new(1.0, 0.85, 0.55), Rarity::color);
    easel.put("duffel", Transform::from_translation(at).with_rotation(Quat::from_rotation_y(turn)).with_scale(Vec3::splat(1.15)), Paint::Tint(tint));
    easel.put_light("zone", Transform::from_translation(at + Vec3::Y * 0.04).with_scale(Vec3::new(0.62 + 0.08 * pulse, 1.5, 0.62 + 0.08 * pulse)), Paint::Light(glow * (0.8 + pulse)));
    easel.lamp(at + Vec3::Y * 1.1, glow, 90.0 + 60.0 * pulse, 4.0);
}

fn fly(easel: &mut Easel, sparks: &mut Sparks, shot: &Shot, me: u8, dt: f32) {
    let mut at = up(shot.at, shot.high());
    let mine = shot.rise.is_some() && shot.by == Who::Player(me);
    let way = shot.vel.normalize_or_zero();
    // (One's own, in the house: out of the gun and not out of the eyes.)
    const MEETS_METRES: f32 = 7.0;
    if mine {
        at += (up(way.perp() * 0.10, -0.12)) * (1.0 - shot.gone / MEETS_METRES).max(0.0);
    }
    match shot.load {
        Load::Bullet => {
            let tail = at - up(way, shot.rise.unwrap_or(0.0)) * shot.gone.min(1.7);
            let color = match shot.by {
                Who::Player(id) if id == me => Vec3::new(1.0, 0.80, 0.42),
                Who::Player(_) => Vec3::new(0.7, 0.9, 1.0),
                Who::Body(_) => Vec3::new(1.0, 0.34, 0.20),
            };
            // (So near to the eye it would be a beam.)
            const SEEN_FROM_METRES: f32 = 3.0;
            if !mine || shot.gone > SEEN_FROM_METRES {
                sparks.line(tail, at, color * 2.2, if mine { 0.02 } else { 0.045 });
            }
        }
        Load::Flame => {
            let k = (shot.gone / shot.whole).clamp(0.0, 1.0);
            let color = Vec3::new(1.0, 0.62 - 0.40 * k, 0.22 - 0.2 * k) * (0.9 - 0.6 * k);
            let wobble = sparks.way() * (0.1 + 0.25 * k);
            sparks.add(oz_arcade::sparks::Spark { at: at + wobble, vel: up(shot.vel * 0.3, 0.8), color, size: 0.14 + 0.5 * k, grow: 0.8, life: 0.16, ..default() });
            if k > 0.6 && sparks.rng.chance(dt * 6.0) {
                sparks.puff(at + Vec3::Y * 0.4, Vec3::splat(0.03), 1, 0.5);
            }
        }
        Load::Grenade => {
            easel.put("ball", Transform::from_translation(at).with_scale(Vec3::splat(0.11)), Paint::Tint(Vec3::new(0.08, 0.10, 0.05)));
            sparks.line(at - up(way * 0.8, 0.0), at, Vec3::new(0.8, 0.5, 0.3) * 0.5, 0.05);
            // (Where it will come down.)
            let to = shot.at + way * shot.left_metres;
            easel.put_light("zone", Transform::from_translation(up(to, 0.14)).with_scale(Vec3::new(0.5, 1.0, 0.5)), Paint::Light(Vec3::new(1.0, 0.35, 0.15)));
        }
        Load::Rocket => {
            easel.put("ball", Transform::from_translation(at).with_rotation(Quat::from_rotation_y(way.x.atan2(way.y))).with_scale(Vec3::new(0.08, 0.08, 0.32)), Paint::Tint(Vec3::new(0.30, 0.10, 0.05)));
            sparks.puff(at - up(way * 0.4, 0.0), Vec3::splat(0.12), 2, 0.25);
            sparks.flash(at - up(way * 0.45, 0.0), FIRE * 3.0, 0.32, 0.06);
            easel.lamp(at + Vec3::Y * 0.5, FIRE, 700.0, 9.0);
        }
    }
}

/// The bench at home: the bag stands on it, opens, and what was in it rises, each in its color.
fn bench(s: &mut Scene, kit: &Kit, easel: &mut Easel, sparks: &mut Sparks, now: f32, dt: f32) {
    if s.bench.0 != kit.openings.0 {
        s.bench = (kit.openings.0, 0.0);
        s.zip = true;
    }
    let before = s.bench.1;
    s.bench.1 += dt;
    let t = s.bench.1;
    let c = BENCH;
    let eye = c + Vec3::new(0.0, 1.9, 4.3);
    // (The menu lies over the left half: the bag stands a little to the right.)
    easel.eye = Transform::from_translation(eye).looking_at(c + Vec3::new(-0.95, 0.42, 0.0), Vec3::Y);
    easel.put("bench", Transform::from_translation(c), Paint::Own);
    easel.lamp(c + Vec3::new(0.0, 3.4, 1.4), Vec3::new(1.0, 0.76, 0.48), 2_200.0, 12.0);
    easel.lamp(c + Vec3::new(-3.6, 2.2, 1.0), Vec3::new(0.35, 0.55, 1.0), 600.0, 9.0);
    let opened = !kit.fresh.is_empty();
    let kind = Rarity::of(if opened { kit.openings.1 } else { kit.bags.iter().rposition(|n| *n > 0).unwrap_or(0) });
    let shiver = if opened && t < ZIP_SECONDS { (now * 60.0).sin() * 0.03 * t / ZIP_SECONDS } else { 0.0 };
    let squash = if opened && t > ZIP_SECONDS { 1.0 - 0.35 * ((t - ZIP_SECONDS) * 5.0).min(1.0) } else { 1.0 };
    easel.put("duffel", Transform::from_translation(c + Vec3::new(shiver, 0.0, 0.1)).with_rotation(Quat::from_rotation_y(0.25)).with_scale(Vec3::new(2.0, 2.0 * squash, 2.0)), Paint::Tint(kind.color() * 0.42 + 0.02));
    if !opened {
        return;
    }
    if before < ZIP_SECONDS && t >= ZIP_SECONDS {
        let best = kit.fresh.iter().map(|i| i.rarity).max().unwrap_or(Rarity::Common);
        s.reveal = Some(best);
        sparks.blast(c + Vec3::new(0.0, 0.9, 0.1), best.color(), 0.35 + 0.12 * best as u8 as f32);
        sparks.burst(c + Vec3::new(0.0, 0.9, 0.1), best.color(), 20 + 25 * best as usize, 4.0);
    }
    let k = ((t - ZIP_SECONDS) / RISE_SECONDS).clamp(0.0, 1.0);
    if k <= 0.0 {
        return;
    }
    let k = 1.0 - (1.0 - k).powi(3);
    let n = kit.fresh.len();
    for (i, item) in kit.fresh.iter().enumerate() {
        let x = (i as f32 - (n as f32 - 1.0) * 0.5) * 1.15;
        let at = c + Vec3::new(x * k, 0.5 + (0.95 + 0.05 * (now * 1.7 + i as f32).sin()) * k, 0.5 * k);
        let turn = Transform::from_translation(at).with_rotation(Quat::from_rotation_y(now * 0.9 + i as f32 * 2.0) * Quat::from_rotation_x(-0.15));
        let color = item.rarity.color();
        match item.what {
            What::Gun(g) => easel.put(&format!("gun{g}"), turn.with_scale(Vec3::splat(1.35 * k)), Paint::Tint(color)),
            What::Part(p) => easel.put(&format!("part{}", p as usize), turn.with_scale(Vec3::splat(2.6 * k)), Paint::Own),
        }
        // Its color stands behind it like a column of light.
        let foot = c + Vec3::new(x, 0.02, 0.45 * k);
        sparks.line(foot, foot + Vec3::Y * 2.6 * k, color * 0.35, 0.34);
        easel.put_light("shield", Transform::from_translation(foot).with_scale(Vec3::new(0.36, 0.5, 0.36) * k), Paint::Light(color * 2.0));
        easel.lamp(at + Vec3::new(0.0, 0.2, 0.9), color.lerp(Vec3::ONE, 0.35), 160.0 * k, 4.0);
        if item.rarity >= Rarity::Legendary && sparks.rng.chance(dt * 14.0) {
            let from = foot + Vec3::new(sparks.rng.range(-0.3, 0.3), 0.1, 0.0);
            sparks.add(oz_arcade::sparks::Spark { at: from, vel: Vec3::Y * 1.2, color: color * 2.0, size: 0.03, life: 1.4, ..default() });
        }
    }
}

/// The color of a tile on the map.
pub fn map_color(place: &Place, x: i32, y: i32) -> [u8; 4] {
    match place.tile(x, y) {
        Tile::Road => [58, 62, 74, 255],
        Tile::Walk | Tile::Alley => [92, 94, 104, 255],
        Tile::Grass => [54, 92, 52, 255],
        Tile::Square => [122, 110, 96, 255],
        Tile::Floor => [148, 132, 110, 255],
        Tile::Wall => [24, 25, 32, 255],
        Tile::Door | Tile::Shut => [220, 60, 40, 255],
        Tile::Glass => [120, 170, 200, 255],
        Tile::Low | Tile::Cover => [84, 80, 80, 255],
    }
}


/// For the shelf of all games: somebody with full bags, the van, and what it was all for.
pub fn portrait(easel: &mut Easel) {
    crate::art::shapes(easel);
    easel.put("van", Transform::from_xyz(-1.5, 0.0, -1.2).with_rotation(Quat::from_rotation_y(0.5)), Paint::Own);
    let arm = Arm { rarity: Rarity::Legendary, ..Arm::plain(crate::items::RIFLE) };
    person(easel, 0.0, &player(Vec3::new(1.0, 0.72, 0.25), 0), &Figure { at: Vec2::new(0.9, 0.9), yaw: 0.35, walked: 0.4, stance: Stance::Stands, arm: Some(arm), bags: 2, time: 0.0 });
    for (at, rarity) in [(Vec3::new(2.3, 0.0, 0.3), Rarity::Rare), (Vec3::new(-0.6, 0.0, 1.9), Rarity::Exotic)] {
        bag(easel, at, at.x, rarity.color() * 0.45 + 0.02, Some(rarity), 0.8);
    }
}
