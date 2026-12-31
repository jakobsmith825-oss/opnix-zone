//! What is written over the picture: the oil, what can be touched, and what to do. It keeps to
//! the edges and says little; the place itself shows the rest.

use crate::{
    house::News,
    round::{HOOD, Round, TOUCH},
    small::loudness,
    walker::{Fx, LOW, Thing},
};
use oz_arcade::{controls::Menu, prelude::*};

const AMBER: Vec3 = Vec3::new(1.0, 0.62, 0.25);
const PALE: Vec3 = Vec3::new(0.86, 0.84, 0.78);
const RED: Vec3 = Vec3::new(1.0, 0.35, 0.25);
const COLD: Vec3 = Vec3::new(0.45, 0.6, 0.8);
/// The red rim: stripes, each fainter than the one before.
const RIM_STRIPS: usize = 12;
const RIM_WIDE: f32 = 9.0;
/// How long the first hint stays.
const HINT_SECONDS: f32 = 10.0;

pub fn show(r: Res<Round>, room: Res<Room>, menu: Res<Menu>, settings: Res<Settings>, easel: Res<Easel>, mut hud: ResMut<Hud>) {
    if !room.playing() {
        return;
    }
    let (d, house) = (&r.me, &r.house);
    let name = |id: u8| if id == room.me { "YOU".to_string() } else { room.name(id) };
    for news in &r.news {
        match *news {
            News::Kindled { .. } if house.nursery_next() => hud.toast("THE LAST ONE IS IN THE NURSERY", RED),
            News::Kindled { .. } if !house.all_lit() => {
                // (The copy of the house may be a moment behind the news.)
                hud.toast(format!("{} STILL COLD", house.lit.iter().filter(|lit| !**lit).count().max(1)), PALE);
            }
            News::Gate => hud.toast("THE FRONT DOOR IS OPEN", COLD),
            News::Noticed { who, .. } if who == room.me => hud.toast("IT SAW YOU", RED),
            News::Fell { who } if who != room.me => hud.toast(format!("{} IS DOWN", name(who)), RED),
            News::Lifted { who, by } if who != room.me && by != room.me => hud.toast(format!("{} IS UP AGAIN", name(who)), PALE),
            News::Shared { from, to } if from == room.me => hud.toast(format!("{} TOOK A LIGHT FROM YOU", name(to)), AMBER),
            _ => {}
        }
    }
    for fx in &r.fx {
        match fx {
            Fx::Low => hud.toast("THE OIL IS NEARLY GONE", RED),
            Fx::Out => hud.toast("FIND A FLAME", RED),
            Fx::NoFlame => hud.toast("NO FLAME TO LIGHT IT WITH", RED),
            Fx::NotYet => hud.toast("LIGHT ALL THE OTHERS FIRST", RED),
            Fx::Risen => hud.toast("YOU ARE UP AGAIN", PALE),
            _ => {}
        }
    }
    if house.end.is_some() {
        return;
    }
    // The candelabras: filled ones burn.
    for (i, lit) in house.lit.iter().enumerate() {
        let at = Vec2::new((i as f32 - (house.lit.len() as f32 - 1.0) * 0.5) * 26.0, 30.0);
        if *lit {
            hud.disc(At::Top, at, 7.0, AMBER, 1.0, 0.0);
        } else {
            hud.disc(At::Top, at, 7.0, COLD, 0.8, 2.0);
        }
    }
    // Friends: a name over those in sight, and whoever is down is marked through every wall.
    for (id, p) in &r.others {
        let far = p.at.distance(d.at);
        if p.down {
            let (at, _) = hud.toward(&easel.eye, easel.fov, Vec3::new(p.at.x, 0.6, p.at.y));
            hud.diamond(At::Share(at), Vec2::ZERO, 8.0, RED, 0.9);
            hud.word(At::Share(at), Vec2::new(0.0, 14.0), 15.0, RED, format!("{}  {:.0} M", name(*id), far));
        } else if r.place.sees(d.at, p.at)
            && let Some(at) = hud.find(&easel.eye, easel.fov, Vec3::new(p.at.x, 2.05, p.at.y))
        {
            hud.write(At::Share(at), Vec2::ZERO, 15.0, room.color(*id), 0.8, name(*id), false);
        }
    }
    if d.down() {
        hud.word(At::Bottom, Vec2::new(0.0, -90.0), 20.0, PALE, "A FRIEND CAN GET YOU UP");
        return;
    }
    if r.place.outside(d.at) {
        hud.word(At::Bottom, Vec2::new(0.0, -90.0), 20.0, PALE, "YOU ARE OUT. WAIT, OR GO BACK FOR THEM");
        return;
    }
    // How near they are and on which side, for whoever cannot hear it: the rim of the picture darkens red.
    for small in &house.small {
        let off = small.at - d.at;
        let near = loudness(off.length());
        if near < 0.12 {
            continue;
        }
        let ahead = d.ahead();
        let right = off.normalize_or_zero().dot(Vec2::new(-ahead.y, ahead.x));
        let pulse = 0.75 + 0.25 * (d.seconds * (4.0 + near * 10.0)).sin();
        for (at, x, side) in [(At::TopLeft, 0.0, -right), (At::TopRight, -1.0, right)] {
            let strength = near * pulse * (0.55 + 0.45 * side);
            for i in 0..RIM_STRIPS {
                let off = Vec2::new(if x == 0.0 { i as f32 } else { -(i as f32 + 1.0) } * RIM_WIDE, 0.0);
                hud.plate(at, off, Vec2::new(RIM_WIDE, 2000.0), Vec3::new(0.30, 0.0, 0.0), strength * (1.0 - i as f32 / RIM_STRIPS as f32).powi(2) * 0.55, 0.0);
            }
        }
    }
    // The oil.
    let ink = if d.oil <= LOW { RED } else { AMBER };
    hud.word(At::BottomLeft, Vec2::new(24.0, -58.0), 16.0, PALE, if !d.burning() { "LANTERN: OUT" } else if d.hooded { "OIL (HOODED)" } else { "OIL" });
    hud.bar(At::BottomLeft, Vec2::new(24.0, -40.0), Vec2::new(200.0, 10.0), d.oil, ink);
    // What is in reach.
    let reach = d.reach(&r.place, house, &r.others);
    let what = match reach {
        Some(Thing::Cold(_)) => Some("LIGHT THE CANDLES".to_string()),
        Some(Thing::Burning(_)) if d.oil < 0.95 => Some("FILL THE LANTERN".into()),
        Some(Thing::Flask(_)) => Some("TAKE THE OIL".into()),
        Some(Thing::Fallen(id)) => Some(format!("HOLD TO GET {} UP", name(id))),
        Some(Thing::Light(id)) => Some(format!("TAKE A LIGHT FROM {}", name(id))),
        _ => None,
    };
    if d.lifting > 0.0 {
        hud.bar(At::Middle, Vec2::new(-90.0, 122.0), Vec2::new(180.0, 8.0), d.lifting, AMBER);
    }
    if let Some(what) = what {
        hud.word(At::Middle, Vec2::new(0.0, 90.0), 20.0, PALE, format!("{}   {what}", menu.prompt(&settings, TOUCH)));
    } else if d.seconds < HINT_SECONDS {
        hud.word(At::Bottom, Vec2::new(0.0, -90.0), 18.0, PALE, if house.together { "LIGHT FOUR CANDELABRAS, THEN THE NURSERY, TO GET OUT" } else { "LIGHT ALL FOUR CANDELABRAS TO GET OUT" });
        if d.burning() {
            hud.word(At::Bottom, Vec2::new(0.0, -62.0), 16.0, PALE, format!("{}   HOOD THE LANTERN TO HIDE", menu.prompt(&settings, HOOD)));
        }
    }
}
