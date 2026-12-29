//! Maps to start from: played as they are, or opened in Forge and taken apart to see how a
//! map with every kind of place in it is made.

use super::{ForgeMap, ForgeObject, NEUTRAL, QUARTER, TURNS, canvas, prop};
use crate::{model::Paint, worldgen::Layout};
use glam::Vec3;
use std::f32::consts::TAU;

/// A map being laid out.
struct Lay(ForgeMap);

impl Lay {
    fn new(name: &str, layout: Layout) -> Self {
        Self(ForgeMap::blank(name, canvas(layout)))
    }

    /// Puts a prop down and hands it over for its settings.
    fn put(&mut self, id: &str, at: [f32; 3], turn: u8, set: impl FnOnce(&mut ForgeObject)) {
        let Some(kind) = prop(id) else {
            debug_assert!(false, "no prop called {id}");
            return;
        };
        let mut object = ForgeObject::new(kind, Vec3::from(at));
        object.id = self.0.objects.len() as u16 + 1;
        object.turn = turn % TURNS;
        set(&mut object);
        self.0.objects.push(object);
    }

    fn add(&mut self, id: &str, at: [f32; 3], turn: u8) {
        self.put(id, at, turn, |_| {});
    }

    /// The same for both sides: once as given, once turned half way round the middle, in the
    /// other team's colour.
    fn both(&mut self, id: &str, at: [f32; 3], turn: u8, set: impl Fn(&mut ForgeObject)) {
        for team in 0..2u8 {
            let s = if team == 0 { 1.0 } else { -1.0 };
            self.put(id, [at[0] * s, at[1], at[2] * s], turn + team * QUARTER * 2, |o| {
                o.team = team;
                set(o);
            });
        }
    }

    fn done(self) -> ForgeMap {
        self.0.sane()
    }
}

fn paint(paint: Paint) -> u8 {
    Paint::ALL.iter().position(|p| *p == paint).map_or(0, |i| i as u8 + 1)
}

/// Every starter map.
pub fn starters() -> Vec<ForgeMap> {
    vec![crosswind(), high_tide(), ring_road()]
}

/// Two bases facing each other over a raised middle, for any team game.
fn crosswind() -> ForgeMap {
    let mut m = Lay::new("CROSSWIND", Layout::ProvingField);
    // The middle: a deck to fight over, with a way up on every side.
    m.put("block_8x1x8", [0.0, 0.0, 0.0], 0, |o| { o.size = 5; o.paint = paint(Paint::Slate); });
    m.add("hill", [0.0, 1.5, 0.0], 0);
    m.add("core_stand", [0.0, 1.5, 0.0], 0);
    m.add("power_pad", [0.0, 0.0, 14.0], 0);
    m.add("shield_pad", [0.0, 0.0, -14.0], 0);
    m.both("wedge_4", [0.0, 0.0, 7.95], 0, |o| o.paint = paint(Paint::Slate));
    m.both("wedge_4", [7.95, 0.0, 0.0], QUARTER, |o| o.paint = paint(Paint::Slate));
    m.both("shield_plate", [3.5, 1.5, 3.5], 3, |_| {});
    m.both("neon_post", [5.6, 1.5, -5.6], 0, |o| o.paint = paint(if o.team == 0 { Paint::Blue } else { Paint::Red }));
    // A base at each end: a walled yard with a flag, a bomb site and somewhere to start.
    m.both("flag_stand", [-38.0, 0.0, 0.0], 0, |_| {});
    m.both("bomb_site", [-32.0, 0.0, -14.0], 0, |_| {});
    for z in [-9.0, -4.5, 4.5, 9.0] {
        m.both("spawn", [-43.0, 0.0, z], TURNS - QUARTER, |_| {});
        m.both("spawn", [-46.0, 0.0, z], TURNS - QUARTER, |_| {});
    }
    for z in [-14.0, 0.0, 14.0] {
        m.both("wall_8", [-50.0, 0.0, z * 0.6], QUARTER, |_| {});
    }
    for z in [-16.0, 16.0] {
        m.both("wall_8", [-46.0, 0.0, z], 0, |_| {});
        m.both("wall_8", [-30.0, 0.0, z], 0, |_| {});
        m.both("floodlight", [-50.0, 0.0, z], if z < 0.0 { 15 } else { 21 }, |_| {});
    }
    m.both("bunker", [-29.0, 0.0, 9.0], QUARTER, |_| {});
    m.both("weapon_pad", [-34.0, 0.0, 5.0], 0, |o| o.value = 0);
    m.both("health_pad", [-34.0, 0.0, -6.0], 0, |_| {});
    m.both("jump_pad", [-24.0, 0.0, -10.0], 0, |_| {});
    m.both("watchtower", [-20.0, 0.0, -15.0], 0, |_| {});
    // Cover down three lanes.
    m.both("container", [-17.0, 0.0, 3.0], QUARTER, |o| o.paint = paint(if o.team == 0 { Paint::Teal } else { Paint::Coral }));
    m.both("container", [-14.0, 0.0, 20.0], 0, |o| o.paint = paint(Paint::Rust));
    m.both("crate_stack", [-22.0, 0.0, 22.0], 2, |_| {});
    m.both("sandbags", [-13.0, 0.0, -6.0], 5, |_| {});
    m.both("sandbags", [-9.0, 0.0, 26.0], 0, |_| {});
    m.both("barrier", [-12.0, 0.0, -20.0], 3, |_| {});
    m.both("drums", [-6.0, 0.0, -22.0], 1, |_| {});
    m.both("truck", [-2.0, 0.0, 30.0], 7, |_| {});
    m.both("lamp_post", [-10.0, 0.0, 12.0], 0, |_| {});
    m.both("ammo_pad", [-8.0, 0.0, -14.0], 0, |_| {});
    m.both("teleporter", [-46.0, 0.0, -12.5], TURNS - QUARTER, |o| o.channel = o.team);
    m.both("teleporter", [-4.0, 0.0, 34.0], 0, |o| o.channel = o.team);
    m.done()
}

/// Decks over open water: fall and you swim.
fn high_tide() -> ForgeMap {
    let mut m = Lay::new("HIGH TIDE", Layout::OpenSea);
    m.add("hill", [0.0, 0.0, 0.0], 0);
    m.add("core_stand", [0.0, 0.0, 0.0], 0);
    m.add("lamp_post", [7.0, 0.0, 7.0], 0);
    m.add("lamp_post", [-7.0, 0.0, -7.0], 0);
    m.both("container", [-3.5, 0.0, 5.0], 1, |_| {});
    m.both("crate_stack", [5.0, 0.0, 4.0], 0, |_| {});
    // A bridge from the raft to each team's platform.
    for x in [-14.0, -25.9] {
        m.both("bridge", [x, 0.0, 0.0], QUARTER, |_| {});
    }
    for (x, z) in [(-36.0, -4.0), (-36.0, 4.0), (-44.0, -4.0), (-44.0, 4.0)] {
        m.both("block_8x1x8", [x, -0.8, z], 0, |o| o.paint = paint(if o.team == 0 { Paint::Teal } else { Paint::Coral }));
    }
    m.both("flag_stand", [-44.0, 0.2, 0.0], 0, |_| {});
    m.both("bomb_site", [-37.0, 0.2, 4.0], 0, |_| {});
    for z in [-6.0, -3.5, 3.5, 6.0] {
        m.both("spawn", [-46.0, 0.2, z], TURNS - QUARTER, |_| {});
    }
    m.both("shield_plate", [-33.0, 0.2, 2.6], QUARTER, |_| {});
    m.both("shield_plate", [-33.0, 0.2, -2.6], QUARTER, |_| {});
    m.both("weapon_pad", [-40.0, 0.2, -6.0], 0, |_| {});
    m.both("health_pad", [-40.0, 0.2, 6.0], 0, |_| {});
    m.both("brazier", [-32.6, 0.2, -7.0], 0, |_| {});
    m.both("cannon", [-34.0, 0.2, 6.4], TURNS - QUARTER, |o| o.value = 4);
    // Stepping stones the long way round.
    for (i, (x, z)) in [(-26.0, 14.0), (-16.0, 20.0), (-6.0, 22.0), (4.0, 20.0), (12.0, 15.0)].into_iter().enumerate() {
        m.both("round_deck", [x, 0.0, z], 0, |_| {});
        if i % 2 == 1 {
            m.both("glow_orb", [x, 0.2, z], 0, |_| {});
        }
    }
    m.both("power_pad", [-6.0, 0.25, 22.0], 0, |_| {});
    m.done()
}

/// A banked circuit for races, with a yard in the middle for everything else.
fn ring_road() -> ForgeMap {
    let mut m = Lay::new("RING ROAD", Layout::ProvingField);
    const GATES: usize = 8;
    let (rx, rz) = (44.0f32, 30.0f32);
    let spot = |a: f32, wide: f32| [(rx + wide) * a.cos(), 0.0, (rz + wide) * a.sin()];
    // The way round is counter-clockwise from above: facing along it at each angle.
    let along = |a: f32| {
        let (dx, dz) = (-rx * a.sin(), rz * a.cos());
        let yaw = f32::atan2(-dx, -dz);
        (yaw / TAU * TURNS as f32).round().rem_euclid(TURNS as f32) as u8
    };
    for i in 0..GATES {
        let a = TAU * i as f32 / GATES as f32;
        m.put("race_gate", spot(a, 0.0), along(a), |o| o.channel = i as u8);
        let b = a + TAU / GATES as f32 * 0.5;
        let id = match i % 4 { 0 => "booster", 1 => "jump_pad", 2 => "haste_pad", _ => "booster" };
        m.add(id, spot(b, 0.0), along(b));
        m.add("lamp_post", spot(b, 6.5), along(b));
    }
    for i in 0..40 {
        let a = TAU * (i as f32 + 0.5) / 40.0;
        if i % 2 == 0 {
            m.put("tyres", spot(a, 5.0), 0, |_| {});
        }
        m.put("barrier", spot(a, -5.0), along(a) + QUARTER, |o| o.paint = paint(if i % 2 == 0 { Paint::Coral } else { Paint::Cream }));
    }
    for i in 0..8 {
        let a = -0.10 - 0.05 * (i / 2) as f32;
        m.put("spawn", spot(a, if i % 2 == 0 { -1.6 } else { 1.6 }), along(a), |o| o.team = NEUTRAL);
    }
    m.add("trophy", [0.0, 0.0, 0.0], 0);
    m.add("hill", [0.0, 0.0, 8.0], 0);
    m.add("core_stand", [0.0, 0.0, -8.0], 0);
    m.both("flag_stand", [-26.0, 0.0, 0.0], 0, |_| {});
    m.both("market_stall", [-14.0, 0.0, 8.0], 2, |_| {});
    m.both("container", [-12.0, 0.0, -9.0], 4, |_| {});
    m.both("weapon_pad", [-20.0, 0.0, 5.0], 0, |_| {});
    m.both("floodlight", [-20.0, 0.0, 14.0], 9, |_| {});
    m.done()
}
