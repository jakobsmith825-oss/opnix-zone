//! What is written over the picture: the batteries, what is carried, what can be touched, and what to do. It keeps to
//! the edges and says little; the place itself shows the rest.

use crate::{
    house::News,
    round::{DRAW, LIGHT, NEXT, Round, STRIKE, TOUCH},
    small::loudness,
    place::{LEVELS, Weapon},
    walker::{Fx, GRAB_SECONDS, LOW, Thing},
};
use oz_arcade::{controls::Menu, prelude::*};
use oz_input::device::Device;

const AMBER: Vec3 = Vec3::new(1.0, 0.62, 0.25);
const PALE: Vec3 = Vec3::new(0.86, 0.84, 0.78);
const RED: Vec3 = Vec3::new(1.0, 0.35, 0.25);
const COLD: Vec3 = Vec3::new(0.45, 0.6, 0.8);
/// The red rim: stripes, each fainter than the one before.
const RIM_STRIPS: usize = 12;
const RIM_WIDE: f32 = 9.0;
/// How long the name of a part of the house stays.
const NAME_SECONDS: f32 = 5.0;
/// How long the first hint stays.
const HINT_SECONDS: f32 = 10.0;

fn name_of(weapon: Weapon) -> &'static str {
    match weapon {
        Weapon::Knife => "KNIFE",
        Weapon::Poker => "POKER",
    }
}

pub fn show(r: Res<Round>, room: Res<Room>, menu: Res<Menu>, settings: Res<Settings>, easel: Res<Easel>, mut hud: ResMut<Hud>) {
    if !room.playing() {
        return;
    }
    let (d, house) = (&r.me, &r.house);
    let name = |id: u8| if id == room.me { "YOU".to_string() } else { room.name(id) };
    for news in &r.news {
        match *news {
            News::Freed { .. } if house.nursery_next() => hud.toast(format!("THE LAST CHILD IS IN {}", r.place.about().last), RED),
            News::Freed { which, .. } if !house.all_lit() => {
                // (The copy of the house may be a moment behind the news.)
                hud.toast(format!("{} STILL CAGED", house.lit.iter().enumerate().filter(|(i, lit)| !**lit && *i != which as usize).count().max(1)), PALE);
            }
            News::Gate => hud.toast(if r.place.is_last() { "THE FRONT DOOR IS OPEN" } else { "THE WAY DEEPER INTO THE HOUSE IS OPEN" }, COLD),
            News::Tall(true) => hud.toast("SHE IS HERE", RED),
            News::Tall(false) => hud.toast("SHE IS GONE, FOR NOW", PALE),
            News::Noticed { who, .. } if who == room.me => hud.toast("IT SAW YOU", RED),
            News::Fell { who } if who != room.me => hud.toast(format!("{} IS DOWN", name(who)), RED),
            News::Lifted { who, by } if who != room.me && by != room.me => hud.toast(format!("{} IS UP AGAIN", name(who)), PALE),
            News::Shared { from, to } if from == room.me => hud.toast(format!("{} TOOK A BATTERY FROM YOU", name(to)), AMBER),
            _ => {}
        }
    }
    for fx in &r.fx {
        match fx {
            Fx::Low => hud.toast("THE BATTERIES ARE NEARLY EMPTY", RED),
            Fx::Out => hud.toast("FIND A LAMP OR A BATTERY", RED),
            Fx::NotYet => hud.toast("FREE ALL THE OTHERS FIRST", RED),
            Fx::Winded => hud.toast("OUT OF BREATH", PALE),
            Fx::Risen => hud.toast("YOU ARE UP AGAIN", PALE),
            _ => {}
        }
    }
    if house.end.is_some() {
        return;
    }
    // Where one has got to.
    if d.seconds < NAME_SECONDS {
        let ink = PALE * (d.seconds * 1.2).min(1.0) * ((NAME_SECONDS - d.seconds) * 1.2).clamp(0.0, 1.0);
        hud.word(At::Middle, Vec2::new(0.0, -172.0), 18.0, ink * 0.8, format!("PART {} OF {}", r.place.level + 1, LEVELS.len()));
        hud.loud(At::Middle, Vec2::new(0.0, -124.0), 44.0, ink, r.place.about().name);
    }
    // The children: filled ones are free.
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
        } else if r.place.sees(d.at, p.at, &house.doors)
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
        hud.word(At::Bottom, Vec2::new(0.0, -90.0), 20.0, PALE, if r.place.is_last() { "YOU ARE OUT. WAIT, OR GO BACK FOR THEM" } else { "WAIT FOR THE OTHERS, OR GO BACK FOR THEM" });
        return;
    }
    if let Some((_, since)) = d.grab {
        hud.loud(At::Middle, Vec2::new(0.0, 250.0), 44.0, RED, format!("{}  STRIKE", menu.prompt(&settings, STRIKE)));
        hud.bar(At::Middle, Vec2::new(-120.0, 306.0), Vec2::new(240.0, 10.0), 1.0 - since / GRAB_SECONDS, RED);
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
    // The batteries.
    let ink = if d.charge <= LOW { RED } else { AMBER };
    hud.word(At::BottomLeft, Vec2::new(24.0, -58.0), 16.0, PALE, if !d.charged() { "BATTERY EMPTY" } else if d.unlit { "FLASHLIGHT OFF" } else { "BATTERY" });
    hud.bar(At::BottomLeft, Vec2::new(24.0, -40.0), Vec2::new(200.0, 10.0), d.charge, ink);
    if d.breath < 1.0 {
        hud.bar(At::BottomLeft, Vec2::new(24.0, -24.0), Vec2::new(200.0, 4.0), d.breath, PALE);
    }
    // What is carried: three places, and the one in hand stands out.
    const SLOT: Vec2 = Vec2::new(92.0, 46.0);
    const GAP: f32 = 8.0;
    let pad = matches!(menu.device, Device::Pad(_));
    for (i, slot) in d.bag.iter().enumerate() {
        let held = i == d.hand;
        let at = Vec2::new(-24.0 - (SLOT.x + GAP) * (d.bag.len() - i) as f32 + GAP, -24.0 - SLOT.y);
        hud.plate(At::BottomRight, at, SLOT, if held { Vec3::new(0.10, 0.07, 0.04) } else { Vec3::splat(0.02) }, if held { 0.85 } else { 0.5 }, 6.0);
        if held {
            hud.plate(At::BottomRight, at + Vec2::new(0.0, SLOT.y - 3.0), Vec2::new(SLOT.x, 3.0), AMBER, 0.9, 1.0);
        }
        // (A pad has one button for all of them.)
        let key = if pad { (i + 1).to_string() } else { menu.prompt(&settings, DRAW[i]) };
        hud.lean(At::BottomRight, at + Vec2::new(SLOT.x * 0.5, 4.0), 12.0, COLD, 1.0, key, false, 0.5);
        if let Some(weapon) = slot {
            hud.lean(At::BottomRight, at + Vec2::new(SLOT.x * 0.5, 20.0), 17.0, if held { AMBER } else { PALE }, 1.0, name_of(*weapon), false, 0.5);
        }
    }
    if d.weapon().is_some() {
        let swap = if pad && d.bag.iter().flatten().count() > 1 { format!("     {}   NEXT", menu.prompt(&settings, NEXT)) } else { String::new() };
        hud.word(At::BottomRight, Vec2::new(-24.0 - SLOT.x * 1.5 - GAP, -96.0), 15.0, PALE, format!("{}   STRIKE{swap}", menu.prompt(&settings, STRIKE)));
    }
    // What is in reach.
    let reach = d.reach(&r.place, house, &r.others);
    let what = match reach {
        // (While the key turns there is nothing to say.)
        Some(Thing::Caged(_)) if d.lifting > 0.0 => None,
        Some(Thing::Caged(i)) if house.ready(i) && r.place.at_lock(r.place.stands[i], d.at) => Some("HOLD TO UNLOCK THE CAGE".to_string()),
        Some(Thing::Caged(i)) if house.ready(i) => {
            hud.word(At::Middle, Vec2::new(0.0, 90.0), 20.0, PALE, "THE LOCK IS ON THE OTHER SIDE");
            return;
        }
        Some(Thing::Freed(_)) if d.charge < 0.95 => Some("CHARGE THE FLASHLIGHT".to_string()),
        Some(Thing::Battery(_)) => Some("TAKE THE BATTERY".into()),
        Some(Thing::Weapon(i)) => Some(format!("TAKE THE {}", name_of(r.place.weapons[i].1))),
        Some(Thing::Door(i)) => Some(if house.doors[i] { "SHUT THE DOOR" } else { "OPEN THE DOOR" }.into()),
        Some(Thing::Fallen(id)) => Some(format!("HOLD TO GET {} UP", name(id))),
        Some(Thing::Light(id)) => Some(format!("TAKE A BATTERY FROM {}", name(id))),
        _ => None,
    };
    if d.lifting > 0.0 {
        hud.bar(At::Middle, Vec2::new(-90.0, 185.0), Vec2::new(180.0, 8.0), d.lifting, AMBER);
    }
    if let Some(what) = what {
        hud.word(At::Middle, Vec2::new(0.0, 90.0), 20.0, PALE, format!("{}   {what}", menu.prompt(&settings, TOUCH)));
    } else if d.seconds < HINT_SECONDS {
        hud.word(At::Bottom, Vec2::new(0.0, -90.0), 18.0, PALE, if house.together { format!("UNLOCK EVERY CAGE. THE LAST ONE IS IN {}", r.place.about().last) } else { format!("UNLOCK {} CAGES. FREE THE CHILDREN TO GET ON", house.lit.len()) });
        if d.charged() {
            hud.word(At::Bottom, Vec2::new(0.0, -62.0), 16.0, PALE, format!("{}   SWITCH THE LIGHT OFF TO HIDE", menu.prompt(&settings, LIGHT)));
        }
    }
}
