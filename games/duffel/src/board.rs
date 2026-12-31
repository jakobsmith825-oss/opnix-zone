//! What is written over the picture: health and breath, the gun in hand, bags carried, the way out,
//! and the map.

use crate::{
    art::{GUN_HIGH, hint, up},
    city::{LOCKDOWN_SECONDS, Loot, News},
    items::{Rarity, gun},
    kit::SLOTS,
    place::EXIT_METRES,
    round::{DRAW, HEAL, MAP, NEXT, Round, TOUCH},
    scene::map_color,
    walker::{BLEEDS_SECONDS, Busy, End, Fx, LEAVE_SECONDS, State},
};
use oz_arcade::{controls::Menu, hud::Pixels, prelude::*};
use std::f32::consts::TAU;

const PALE: Vec3 = Vec3::new(0.90, 0.90, 0.88);
const DIM: Vec3 = Vec3::new(0.60, 0.63, 0.68);
const RED: Vec3 = Vec3::new(1.0, 0.30, 0.22);
const GREEN: Vec3 = Vec3::new(0.35, 1.0, 0.60);
const GOLD: Vec3 = Vec3::new(1.0, 0.78, 0.30);
/// When the gun in hand is about to fall apart.
const WORN_SECONDS: f32 = 60.0;
const HINT_SECONDS: f32 = 14.0;
/// How long a hit is marked, and a hurt.
const MARK_SECONDS: f32 = 0.16;
const HURT_SECONDS: f32 = 0.9;
/// Tiles for a pixel of the map, and how large it is drawn.
const MAP_TILES: i32 = 2;
const MAP_WIDE: f32 = 600.0;

#[derive(Default)]
pub struct Memo {
    mark: (f32, bool),
    hurt: Vec<(Vec2, f32)>,
    xp: (u32, f32),
}

fn clock(seconds: f32) -> String {
    let s = seconds.max(0.0) as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

/// Text of which the top edge is at `off`; `side` 0 begins there, 1 ends there.
#[expect(clippy::too_many_arguments, reason = "as the one it stands for")]
fn lean(hud: &mut Hud, at: At, off: Vec2, size: f32, ink: Vec3, alpha: f32, text: impl Into<String>, loud: bool, side: f32) {
    hud.lean(at, off + Vec2::Y * size * 0.62, size, ink, alpha, text, loud, side);
}

fn word(hud: &mut Hud, at: At, off: Vec2, size: f32, ink: Vec3, text: impl Into<String>) {
    let side = if matches!(at, At::TopLeft | At::BottomLeft) { 0.0 } else { 0.5 };
    lean(hud, at, off, size, ink, 1.0, text, false, side);
}

fn loud(hud: &mut Hud, at: At, off: Vec2, size: f32, ink: Vec3, text: impl Into<String>) {
    let side = if matches!(at, At::TopLeft | At::BottomLeft) { 0.0 } else { 0.5 };
    lean(hud, at, off, size, ink, 1.0, text, true, side);
}

/// Words for what lies in one's hands now.
fn found(loot: Loot) -> Option<(String, Vec3)> {
    Some(match loot {
        Loot::Nothing => ("EMPTY".into(), DIM),
        Loot::Ammo => ("AMMUNITION".into(), PALE),
        Loot::Medkit => ("MEDKIT".into(), GREEN),
        Loot::Goods(xp) => (format!("VALUABLES  +{xp} XP"), GOLD),
        Loot::Bag(r) => (format!("{} STASH BAG", r.name()), r.color()),
    })
}

#[expect(clippy::too_many_arguments, reason = "a system asks for what it needs")]
pub fn show(r: Res<Round>, room: Res<Room>, menu: Res<Menu>, shell: Res<Shell>, settings: Res<Settings>, easel: Res<Easel>, time: Res<Time>, mut hud: ResMut<Hud>, mut memo: Local<Memo>) {
    if !room.playing() {
        return;
    }
    let (me, m, hud, dt) = (&r.me, &mut *memo, &mut *hud, time.delta_secs());
    let prompt = |a: Do| menu.prompt(&settings, a);
    let find = |hud: &Hud, p: Vec3| hud.find(&easel.eye, easel.fov, p);

    // ---- News -----------------------------------------------------------------------------------
    for news in &r.news {
        match news {
            News::Hunt => hud.toast("A GANG IS LOOKING FOR YOU", RED),
            News::Raised(id) if *id != room.me => hud.toast(format!("{} IS UP AGAIN", room.name(*id)), GREEN),
            News::Died { who: crate::shots::Who::Player(id), by, .. } if *id != room.me => {
                let by = by.map(|by| r.name_of(by, &room)).unwrap_or_default();
                hud.toast(format!("{} WAS HIT BY {by}", room.name(*id)), RED);
            }
            _ => {}
        }
    }
    for fx in &r.fx {
        match fx {
            Fx::Struck(dead) => m.mark = (MARK_SECONDS * if *dead { 2.0 } else { 1.0 }, *dead),
            Fx::Hurt { from, .. } => m.hurt.push((*from, HURT_SECONDS)),
            Fx::Xp(xp) => m.xp = (if m.xp.1 > 0.0 { m.xp.0 } else { 0 } + xp, 1.6),
            Fx::Found(loot) => {
                if let Some((text, ink)) = found(*loot) {
                    hud.toast(text, ink);
                }
            }
            Fx::Full => hud.toast(format!("YOU CAN ONLY CARRY {} STASH BAGS", me.perks.bags), RED),
            Fx::Level(level) => hud.toast(format!("LEVEL {level}: A STASH BAG WAITS AT HOME"), GOLD),
            Fx::Worn(_) => hud.toast("YOUR GUN FELL APART. BACK TO A PLAIN ONE", RED),
            Fx::Raised => hud.toast("UP AGAIN", GREEN),
            Fx::Falls => hud.toast("YOU ARE DOWN. A FRIEND CAN HELP YOU UP", RED),
            _ => {}
        }
    }
    m.mark.0 -= dt;
    m.xp.1 -= dt;
    m.hurt.iter_mut().for_each(|h| h.1 -= dt);
    m.hurt.retain(|h| h.1 > 0.0);

    // ---- After the end ------------------------------------------------------------------------
    if let Some(end) = me.end {
        let (text, ink) = if end == End::Out { ("YOU ARE OUT", GREEN) } else { ("YOU ARE DEAD", RED) };
        loud(hud, At::Top, Vec2::new(0.0, 120.0), 46.0, ink, text);
        if let Some(id) = r.watched().1 {
            word(hud, At::Top, Vec2::new(0.0, 180.0), 20.0, PALE, format!("WATCHING {}", room.name(id)));
        }
        return;
    }

    // ---- People -----------------------------------------------------------------------------------
    if settings.on("show_names") {
        for (id, p) in r.others.iter().filter(|(_, p)| p.state != State::Gone && (!r.city.free || r.place.sees(me.at, p.at))) {
            let down = p.state == State::Down;
            let (q, seen) = hud.toward(&easel.eye, easel.fov, up(p.at, 2.1));
            let ink = if down { RED } else { room.color(*id) };
            if seen {
                word(hud, At::Share(q), Vec2::new(0.0, -26.0), 15.0, ink, if down { format!("{}: DOWN", room.name(*id)) } else { room.name(*id) });
                hud.bar(At::Share(q), Vec2::new(-26.0, -4.0), Vec2::new(52.0, 4.0), p.health, ink);
            } else if !r.city.free {
                hud.diamond(At::Share(q), Vec2::ZERO, 9.0, ink, 0.9);
                word(hud, At::Share(q), Vec2::new(0.0, 12.0), 13.0, ink, format!("{} {:.0} M", room.name(*id), p.at.distance(me.at)));
            }
        }
    }
    // Shops say what they are.
    for b in r.place.buildings.iter().filter(|b| !b.sign.is_empty() && b.door.distance(me.at) < 17.0 && !b.lot.holds(me.at)) {
        if let Some(q) = find(hud, up(b.door + b.front * 0.3, 3.4)) && (0.03..0.97).contains(&q.x) && (0.05..0.88).contains(&q.y) {
            let far = b.door.distance(me.at);
            lean(hud, At::Share(q), Vec2::new(0.0, -8.0), 15.0, b.trade.light().lerp(Vec3::ONE, 0.3), ((17.0 - far) / 5.0).clamp(0.0, 0.95), b.sign, true, 0.5);
        }
    }

    // ---- What can be looked through ----------------------------------------------------------------
    let here = me.at_hand(&r.place, &r.city, &r.others);
    for (i, spot) in r.place.spots.iter().enumerate().filter(|(i, s)| s.at.distance(me.at) < 8.5 && !r.city.is_open(*i)) {
        if here == Busy::Search(i as u16) || !r.place.sees(me.at, spot.at) {
            continue;
        }
        if let Some(q) = find(hud, up(spot.at, 1.5)) {
            hud.diamond(At::Share(q), Vec2::ZERO, 5.0, hint(spot.find), 0.75 * (1.0 - (spot.at.distance(me.at) - 5.0).max(0.0) / 3.5));
        }
    }
    let (words, at) = match here {
        Busy::Search(i) => (format!("SEARCH {}", r.place.spots[i as usize].find.name()), Some(r.place.spots[i as usize].at)),
        Busy::Take(id) => r.city.drops.iter().find(|d| d.id == id).map_or((String::new(), None), |d| {
            let name = if let Loot::Bag(rarity) = d.loot { rarity.name() } else { "" };
            (if me.bags.len() >= me.perks.bags { format!("{name} STASH BAG: NO ROOM") } else { format!("TAKE {name} STASH BAG") }, Some(d.at))
        }),
        Busy::Raise(id) => (format!("HELP {} UP", room.name(id)), r.others.iter().find(|(o, _)| *o == id).map(|(_, p)| p.at)),
        _ => (String::new(), None),
    };
    if me.state == State::Up && let Some(q) = at.and_then(|at| find(hud, up(at, 1.7))) {
        hud.plate(At::Share(q), Vec2::new(-20.0, -46.0), Vec2::new(40.0, 30.0), Vec3::ZERO, 0.75, 6.0);
        lean(hud, At::Share(q), Vec2::new(0.0, -41.0), 17.0, GOLD, 1.0, prompt(TOUCH), true, 0.5);
        lean(hud, At::Share(q), Vec2::new(0.0, -11.0), 15.0, PALE, 1.0, words, false, 0.5);
    }
    // How far one is with it.
    if me.state == State::Up && me.busy != Busy::No && let Some(q) = find(hud, up(me.at, 2.2)) {
        let (what, ink) = match me.busy {
            Busy::Search(_) => ("SEARCHING", GOLD),
            Busy::Heal => ("HEALING", GREEN),
            Busy::Reload => ("RELOADING", PALE),
            Busy::Raise(_) => ("HELPING", GREEN),
            Busy::Leave => ("LEAVING", GREEN),
            _ => ("", GOLD),
        };
        hud.bar(At::Share(q), Vec2::new(-40.0, 0.0), Vec2::new(80.0, 6.0), me.done, ink);
        lean(hud, At::Share(q), Vec2::new(0.0, -20.0), 13.0, ink, 1.0, what, false, 0.5);
    }
    if me.busy == Busy::Leave {
        loud(hud, At::Top, Vec2::new(0.0, 96.0), 40.0, GREEN, format!("{:.0}", (LEAVE_SECONDS * (1.0 - me.done)).ceil()));
        word(hud, At::Top, Vec2::new(0.0, 146.0), 16.0, PALE, "STAY IN THE RING. THE WHOLE STREET HEARD THAT");
    }

    // ---- The ways out ------------------------------------------------------------------------------
    let mut exits: Vec<_> = r.place.exits.iter().map(|e| (e.at.distance(me.at), e)).collect();
    exits.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (i, (far, e)) in exits.iter().take(2).enumerate().filter(|(_, (far, _))| *far > EXIT_METRES) {
        let (q, _) = hud.toward(&easel.eye, easel.fov, up(e.at, 1.0));
        let faint = if i == 0 { 0.95 } else { 0.55 };
        hud.diamond(At::Share(q), Vec2::ZERO, 8.0, GREEN, faint);
        lean(hud, At::Share(q), Vec2::new(0.0, 12.0), 13.0, GREEN, faint, format!("{} {far:.0} M", e.name), false, 0.5);
    }

    // ---- The corners ---------------------------------------------------------------------------------
    let (level, share) = me.level();
    hud.plate(At::TopLeft, Vec2::new(18.0, 16.0), Vec2::new(250.0, 66.0), Vec3::ZERO, 0.5, 8.0);
    loud(hud, At::TopLeft, Vec2::new(30.0, 21.0), 24.0, GOLD, format!("LEVEL {level}"));
    lean(hud, At::TopLeft, Vec2::new(256.0, 27.0), 15.0, PALE, 1.0, format!("{} XP", me.xp()), false, 1.0);
    hud.bar(At::TopLeft, Vec2::new(30.0, 60.0), Vec2::new(226.0, 8.0), share, GOLD);
    let left = LOCKDOWN_SECONDS - r.city.time;
    let late = left < 180.0;
    lean(hud, At::Top, Vec2::new(0.0, 16.0), if late { 26.0 } else { 20.0 }, if late { RED } else { PALE }, 0.95, clock(left), true, 0.5);
    lean(hud, At::Top, Vec2::new(0.0, 48.0), 12.0, if late { RED } else { DIM }, 0.9, if late { "THE ARMY IS CLOSING THE CITY. GET OUT" } else { "UNTIL THE CITY IS CLOSED" }, false, 0.5);
    if m.xp.1 > 0.0 {
        lean(hud, At::TopLeft, Vec2::new(30.0, 88.0), 18.0, GOLD, m.xp.1.min(1.0), format!("+{} XP", m.xp.0), true, 0.0);
    }

    let health = me.health / me.perks.health;
    let sick = health < 0.35;
    hud.plate(At::BottomLeft, Vec2::new(18.0, -112.0), Vec2::new(270.0, 94.0), Vec3::ZERO, 0.5, 8.0);
    loud(hud, At::BottomLeft, Vec2::new(30.0, -106.0), 28.0, if sick { RED } else { PALE }, format!("{:.0}", me.health.ceil()));
    hud.bar(At::BottomLeft, Vec2::new(94.0, -94.0), Vec2::new(180.0, 12.0), health, if sick { RED } else { Vec3::new(0.85, 0.25, 0.22).lerp(GREEN, health) });
    hud.bar(At::BottomLeft, Vec2::new(94.0, -74.0), Vec2::new(180.0, 5.0), me.breath / me.full_breath(), Vec3::new(0.45, 0.75, 1.0));
    word(hud, At::BottomLeft, Vec2::new(30.0, -50.0), 15.0, if me.medkits > 0 { GREEN } else { DIM }, format!("{}  MEDKITS {}", prompt(HEAL), me.medkits));
    // What one carries home: the reason for all of it.
    let wide = me.perks.bags as f32 * 46.0;
    hud.plate(At::Bottom, Vec2::new(-wide * 0.5 - 10.0, -66.0), Vec2::new(wide + 20.0, 48.0), Vec3::ZERO, 0.5, 8.0);
    for i in 0..me.perks.bags {
        let at = Vec2::new(-wide * 0.5 + i as f32 * 46.0 + 4.0, -56.0);
        match me.bags.get(i) {
            Some(rarity) => {
                hud.plate(At::Bottom, at + Vec2::new(2.0, 6.0), Vec2::new(34.0, 21.0), rarity.color(), 0.95, 9.0);
                hud.rim(At::Bottom, at + Vec2::new(11.0, -1.0), Vec2::new(16.0, 14.0), rarity.color() * 0.8, 0.95, 7.0, 3.0);
                hud.plate(At::Bottom, at + Vec2::new(8.0, 10.0), Vec2::new(22.0, 2.0), Vec3::splat(0.05), 0.7, 1.0);
            }
            None => hud.rim(At::Bottom, at + Vec2::new(2.0, 6.0), Vec2::new(34.0, 21.0), DIM, 0.4, 9.0, 2.0),
        }
    }

    // Guns.
    if let Some(h) = me.held() {
        let g = gun(h.arm.gun);
        let many = me.guns.iter().flatten().count();
        let tall = 88.0 + if many > 1 { 24.0 } else { 0.0 };
        hud.plate(At::BottomRight, Vec2::new(-288.0, -18.0 - tall), Vec2::new(270.0, tall), Vec3::ZERO, 0.5, 8.0);
        let top = -18.0 - tall;
        hud.plate(At::BottomRight, Vec2::new(-288.0, top + 6.0), Vec2::new(5.0, tall - 12.0), h.arm.rarity.color(), 1.0, 2.0);
        lean(hud, At::BottomRight, Vec2::new(-274.0, top + 8.0), 17.0, h.arm.rarity.color(), 1.0, g.name, true, 0.0);
        let low = h.mag as f32 <= h.arm.stats().mag as f32 * 0.25;
        lean(hud, At::BottomRight, Vec2::new(-90.0, top + 30.0), 36.0, if low { RED } else { PALE }, 1.0, h.mag.to_string(), true, 1.0);
        lean(hud, At::BottomRight, Vec2::new(-82.0, top + 48.0), 18.0, DIM, 1.0, format!("/ {}", h.spare), false, 0.0);
        if let Some(left) = h.left {
            let soon = left < WORN_SECONDS;
            lean(hud, At::BottomRight, Vec2::new(-274.0, top + 48.0), 15.0, if soon { RED } else { DIM }, 1.0, format!("HOLDS {}", clock(left)), false, 0.0);
        }
        if many > 1 {
            for (n, slot) in (0..SLOTS).filter(|s| me.guns[*s].is_some()).enumerate() {
                let Some(other) = &me.guns[slot] else { continue };
                let drawn = slot == me.drawn;
                lean(hud, At::BottomRight, Vec2::new(-274.0 + n as f32 * 86.0, top + 86.0), 12.0, other.arm.rarity.color(), if drawn { 1.0 } else { 0.55 }, format!("{} {}", if menu.device.is_pad() { prompt(NEXT) } else { prompt(DRAW[slot]) }, gun(other.arm.gun).name.split(' ').next().unwrap_or("")), drawn, 0.0);
            }
        }
    }

    // ---- The crosshair ------------------------------------------------------------------------------
    if me.state == State::Down {
        loud(hud, At::Middle, Vec2::new(0.0, 90.0), 30.0, RED, "YOU ARE DOWN");
        hud.bar(At::Middle, Vec2::new(-110.0, 136.0), Vec2::new(220.0, 8.0), me.bleeds / BLEEDS_SECONDS, RED);
    } else if !shell.busy() && let Some(q) = find(hud, up(me.at + me.aim, GUN_HIGH)) {
        // As wide as shots may stray there.
        let a_metre = hud.area.y / crate::round::VIEW_METRES;
        let gap = (me.spread() * me.aim.length() * a_metre * 0.7).clamp(5.0, 70.0);
        let empty = me.held().is_some_and(|h| h.mag == 0);
        let ink = if empty { RED } else { Vec3::ONE };
        for i in 0..4 {
            let way = Vec2::from_angle(i as f32 * TAU / 4.0);
            hud.tick(At::Share(q), way * (gap + 6.0), if i % 2 == 0 { Vec2::new(10.0, 2.0) } else { Vec2::new(2.0, 10.0) }, ink, 0.95, 0.0);
        }
        hud.disc(At::Share(q), Vec2::ZERO, 1.8, ink, 1.0, 0.0);
        if m.mark.0 > 0.0 {
            for i in 0..4 {
                let a = (i as f32 + 0.5) * TAU / 4.0;
                hud.tick(At::Share(q), Vec2::from_angle(a) * 15.0, Vec2::new(13.0, 3.0), if m.mark.1 { RED } else { Vec3::ONE }, 1.0, a);
            }
        }
        // A thing in the way: this is where a shot would end.
        if !r.place.clear_shot(me.at, me.at + me.aim) {
            hud.disc(At::Share(q), Vec2::ZERO, gap + 16.0, RED, 0.35, 1.5);
        }
    }
    // Where it hurt from.
    if let Some(q) = find(hud, up(me.at, 1.0)) {
        for (from, left) in &m.hurt {
            let to = (*from - me.at).normalize_or(Vec2::Y);
            hud.tick(At::Share(q), to * 74.0, Vec2::new(9.0, 44.0), RED, left / HURT_SECONDS * 0.85, to.y.atan2(to.x));
        }
    }

    // ---- What to do -----------------------------------------------------------------------------------
    if settings.on("show_tips") && !r.map {
        if me.seconds < HINT_SECONDS {
            lean(hud, At::Bottom, Vec2::new(0.0, -128.0), 17.0, PALE, 0.95, format!("SEARCH SHOPS FOR STASH BAGS, THEN LEAVE WITH A VAN.  {}: MAP", prompt(MAP)), false, 0.5);
        } else if me.bags.len() >= me.perks.bags {
            lean(hud, At::Bottom, Vec2::new(0.0, -98.0), 16.0, GREEN, 0.95, "YOU CAN CARRY NO MORE. BRING THEM HOME", false, 0.5);
        }
    }
    if r.map {
        map(&r, &room, hud);
    }
}

fn map(r: &Round, room: &Room, hud: &mut Hud) {
    let half = MAP_WIDE * 0.5;
    let place = &r.place;
    hud.rise();
    hud.plate(At::Middle, Vec2::splat(-half - 12.0), Vec2::splat(MAP_WIDE + 24.0), Vec3::splat(0.01), 0.86, 10.0);
    let side = (place.side / MAP_TILES) as u32;
    hud.picture(At::Middle, Vec2::splat(-half), Vec2::splat(MAP_WIDE), 1.0, place.seed ^ 0x3a9, || Pixels { size: UVec2::splat(side), all: (0..side * side).map(|i| map_color(place, (i % side) as i32 * MAP_TILES, (i / side) as i32 * MAP_TILES)).collect() });
    hud.rise();
    let on = |p: Vec2| p / place.metres() * MAP_WIDE - half;
    for b in place.buildings.iter().filter(|b| !b.sign.is_empty()) {
        hud.disc(At::Middle, on(b.lot.middle()), 3.0, b.trade.light(), 0.9, 0.0);
    }
    for e in &place.exits {
        hud.diamond(At::Middle, on(e.at), 9.0, GREEN, 1.0);
        lean(hud, At::Middle, on(e.at) + Vec2::new(0.0, 9.0), 12.0, GREEN, 1.0, e.name, true, 0.5);
    }
    for (id, p) in r.others.iter().filter(|(_, p)| p.state != State::Gone && !r.city.free) {
        hud.disc(At::Middle, on(p.at), 6.0, room.color(*id), 1.0, 0.0);
    }
    for d in r.city.drops.iter().filter(|d| d.at.distance(r.me.at) < 60.0) {
        if let Loot::Bag(rarity) = d.loot {
            hud.disc(At::Middle, on(d.at), 4.0, Rarity::color(rarity), 1.0, 0.0);
        }
    }
    let me = on(r.me.at);
    hud.disc(At::Middle, me, 10.0, Vec3::ONE, 1.0, 2.0);
    hud.disc(At::Middle, me, 5.0, room.color(room.me), 1.0, 0.0);
    lean(hud, At::Middle, Vec2::new(0.0, half - 22.0), 13.0, PALE, 0.9, "YOU ARE THE WHITE RING. SHOPS ARE DOTS IN THE COLOR OF THEIR LIGHT", false, 0.5);
}
