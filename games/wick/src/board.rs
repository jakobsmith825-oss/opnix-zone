//! What is written over the picture: the oil, what can be touched, and what to do. It keeps to
//! the edges and says little; the place itself shows the rest.

use crate::{
    delve::{Fx, LOW, Thing},
    round::{HOOD, Round, TOUCH},
};
use oz_arcade::{controls::Menu, prelude::*};

const AMBER: Vec3 = Vec3::new(1.0, 0.62, 0.25);
const PALE: Vec3 = Vec3::new(0.86, 0.84, 0.78);
const RED: Vec3 = Vec3::new(1.0, 0.35, 0.25);
const COLD: Vec3 = Vec3::new(0.45, 0.6, 0.8);
/// How long the first hint stays.
const HINT_SECONDS: f32 = 9.0;

pub fn show(r: Res<Round>, room: Res<Room>, menu: Res<Menu>, settings: Res<Settings>, mut hud: ResMut<Hud>) {
    if !room.playing() {
        return;
    }
    let d = &r.delve;
    for fx in &r.fx {
        match fx {
            Fx::Kindled(_) if !d.all_lit() => hud.toast(format!("{} STILL COLD", d.lit.iter().filter(|lit| !**lit).count()), PALE),
            Fx::Gate => hud.toast("THE GATE IS OPENING", COLD),
            Fx::Low => hud.toast("THE OIL IS NEARLY GONE", RED),
            Fx::Out => hud.toast("FIND A FLAME", RED),
            Fx::NoFlame => hud.toast("NO FLAME TO LIGHT IT WITH", RED),
            _ => {}
        }
    }
    if d.end.is_some() {
        return;
    }
    // The oil.
    let ink = if d.oil <= LOW { RED } else { AMBER };
    hud.word(At::BottomLeft, Vec2::new(24.0, -58.0), 16.0, PALE, if !d.burning() { "LANTERN: OUT" } else if d.hooded { "OIL (HOODED)" } else { "OIL" });
    hud.bar(At::BottomLeft, Vec2::new(24.0, -40.0), Vec2::new(200.0, 10.0), d.oil, ink);
    // The braziers: filled ones burn.
    for (i, lit) in d.lit.iter().enumerate() {
        let at = Vec2::new((i as f32 - (d.lit.len() as f32 - 1.0) * 0.5) * 26.0, 30.0);
        if *lit {
            hud.disc(At::Top, at, 7.0, AMBER, 1.0, 0.0);
        } else {
            hud.disc(At::Top, at, 7.0, COLD, 0.8, 2.0);
        }
    }
    // What is in reach.
    let what = match d.reach(&r.place) {
        Some(Thing::Cold(_)) => Some("LIGHT IT"),
        Some(Thing::Burning(_)) if d.oil < 0.95 => Some("FILL THE LANTERN"),
        Some(Thing::Flask(_)) => Some("TAKE THE OIL"),
        _ => None,
    };
    if let Some(what) = what {
        hud.word(At::Middle, Vec2::new(0.0, 90.0), 20.0, PALE, format!("{}   {what}", menu.prompt(&settings, TOUCH)));
    } else if d.seconds < HINT_SECONDS {
        hud.word(At::Bottom, Vec2::new(0.0, -90.0), 18.0, PALE, "LIGHT ALL FOUR BRAZIERS TO OPEN THE GATE");
        if d.burning() {
            hud.word(At::Bottom, Vec2::new(0.0, -62.0), 16.0, PALE, format!("{}   HOOD THE LANTERN TO SAVE OIL", menu.prompt(&settings, HOOD)));
        }
    }
}
