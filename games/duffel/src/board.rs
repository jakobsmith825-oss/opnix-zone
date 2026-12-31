//! What is written over the picture: health and breath, the gun in hand, bags carried, the way out,
//! and the map.

use crate::{
    art::{GUN_HIGH, hint, up},
    city::{GANG_NAMES, LOCKDOWN_SECONDS, Loot, Mood, News, ruler},
    items::{Rarity, gun},
    kit::SLOTS,
    job::{KINGPIN_AT, Task, is_kingpin},
    place::{EXIT_METRES, Way},
    ride,
    round::{DRAW, HEAL, LAY, MAP, NEXT, PICK, Round, TOUCH},
    scene::{NEXT_ONE, WORK, map_color},
    walker::{BLEEDS_SECONDS, Busy, End, Fx, State},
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
        Loot::Key => ("A VAN KEY! VANS GO TO THE NEXT DISTRICT".into(), NEXT_ONE),
        Loot::Bag(r) => (format!("{} STASH BAG", r.name()), r.color()),
    })
}

#[expect(clippy::too_many_arguments, reason = "a system asks for what it needs")]
pub fn show(r: Res<Round>, room: Res<Room>, menu: Res<Menu>, shell: Res<Shell>, settings: Res<Settings>, easel: Res<Easel>, time: Res<Time>, mut hud: ResMut<Hud>, mut memo: Local<Memo>) {
    if !room.playing() {
        if shell.page() == Some(Page::Title) {
            // (Shown although a menu is open.)
            hud.on_page();
            lean(&mut hud, At::BottomRight, Vec2::new(-24.0, -40.0), 15.0, PALE, 0.8, format!("BUILD {}", crate::BUILD), false, 1.0);
        }
        return;
    }
    let (me, m, hud, dt) = (&r.me, &mut *memo, &mut *hud, time.delta_secs());
    let prompt = |a: Do| menu.prompt(&settings, a);
    let find = |hud: &Hud, p: Vec3| hud.find(&easel.eye, easel.fov, p);

    if r.city.ride > 0.0 {
        let t = r.rode;
        for (at, off) in [(At::Top, Vec2::ZERO), (At::Bottom, Vec2::new(0.0, -78.0))] {
            hud.plate(at, off - Vec2::X * 2_000.0, Vec2::new(4_000.0, 78.0), Vec3::ZERO, 1.0, 0.0);
        }
        lean(hud, At::Bottom, Vec2::new(0.0, -52.0), 20.0, PALE, 0.95, ride::words(t), true, 0.5);
        if t > ride::SKIP_AFTER_SECONDS {
            lean(hud, At::BottomRight, Vec2::new(-24.0, -48.0), 14.0, DIM, 0.9, format!("{}  SKIP", prompt(TOUCH)), false, 1.0);
        }
        hud.rise();
        hud.plate(At::Middle, Vec2::splat(-2_000.0), Vec2::splat(4_000.0), Vec3::ZERO, ride::dark(t), 0.0);
        return;
    }

    // ---- News -----------------------------------------------------------------------------------
    for news in &r.news {
        match news {
            News::Alarm => hud.toast("THE VAULT IS OPEN, AND EVERYBODY KNOWS", RED),
            News::Step => hud.toast(r.city.job.words(r.city.depth), WORK),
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
            Fx::Full => hud.toast(format!("NO ROOM. HOLD {} TO SWAP IT FOR ANOTHER", prompt(TOUCH)), RED),
            Fx::Laid(rarity) => hud.toast(format!("PUT DOWN: {} STASH BAG", rarity.name()), rarity.color()),
            Fx::Done => hud.toast("JOB DONE. TAKE THE KEY AND THE BAG", WORK),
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
            (if me.bags.len() >= me.perks.bags { format!("SWAP {} FOR {name}", me.bags.get(me.chosen()).map_or("", |b| b.name())) } else { format!("TAKE {name} STASH BAG") }, Some(d.at))
        }),
        Busy::Job(i) => (r.city.job.deed().into(), Some(r.city.job.sites[i as usize % 3])),
        Busy::Drill => ("CUT THE VAULT OPEN".into(), Some(r.place.vault.door_at)),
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
            Busy::Leave if me.waiting => ("WAITING FOR YOUR FRIENDS", NEXT_ONE),
            Busy::Leave => ("LEAVING", GREEN),
            Busy::Job(_) => ("WORKING", WORK),
            Busy::Drill => ("CUTTING", WORK),
            _ => ("", GOLD),
        };
        hud.bar(At::Share(q), Vec2::new(-40.0, 0.0), Vec2::new(80.0, 6.0), me.done, ink);
        lean(hud, At::Share(q), Vec2::new(0.0, -20.0), 13.0, ink, 1.0, what, false, 0.5);
    }
    let exit = me.at_exit(&r.place).map(|i| r.place.exits[i]);
    if me.busy == Busy::Leave && !me.waiting {
        loud(hud, At::Top, Vec2::new(0.0, 96.0), 40.0, GREEN, format!("{:.0}", (me.needs * (1.0 - me.done)).ceil()));
        word(hud, At::Top, Vec2::new(0.0, 146.0), 16.0, PALE, if exit.is_some_and(|e| e.way == Way::Van) { "ON TO THE NEXT DISTRICT. THE WHOLE STREET HEARD THAT" } else { "DOWN THE SEWER AND HOME, WITH ALL YOU HAVE" });
    }

    if exit.is_some_and(|e| !me.leads(e.way)) {
        lean(hud, At::Top, Vec2::new(0.0, 104.0), 20.0, NEXT_ONE, 1.0, "THIS VAN NEEDS A KEY", true, 0.5);
        lean(hud, At::Top, Vec2::new(0.0, 132.0), 14.0, PALE, 0.95, "DO THE JOB, OR SEARCH UNTIL ONE TURNS UP. SEWERS TAKE YOU HOME", false, 0.5);
    }

    // ---- The ways out ------------------------------------------------------------------------------
    let closest = |way: Way| r.place.exits.iter().filter(|e| e.way == way).min_by(|a, b| a.at.distance(me.at).total_cmp(&b.at.distance(me.at))).map(|e| (e.at, e.name.to_string()));
    let job = r.city.job;
    let mut ways: Vec<(Vec2, String, Vec3, f32)> = Vec::new();
    let gate = r.place.approach.as_ref().filter(|_| r.on_road).map(|a| a.gate - Vec2::Y * 4.0);
    ways.extend(gate.map(|at| (at, "INTO THE CITY".to_string(), WORK, 0.95)));
    ways.extend(job.marks().into_iter().map(|at| (at, if job.task == Task::Boss { job.boss_name(r.city.depth) } else { "JOB" }.to_string(), WORK, 0.95)));
    // (A van is worth showing to whoever can start it.)
    let key = me.key || !r.city.free && r.others.iter().any(|(_, p)| p.key);
    ways.extend(closest(Way::Van).filter(|_| key).map(|(at, name)| (at, name, NEXT_ONE, 0.95)));
    ways.extend(closest(Way::Sewer).map(|(at, name)| (at, name, GREEN, 0.7)));
    // (One thing after the other.)
    ways.truncate(if gate.is_some() { 1 } else { usize::MAX });
    let mut shown = Vec::new();
    for (at, name, ink, faint) in ways.into_iter().filter(|w| w.0.distance(me.at) > EXIT_METRES) {
        let (q, _) = hud.toward(&easel.eye, easel.fov, up(at, 1.0));
        hud.diamond(At::Share(q), Vec2::ZERO, 8.0, ink, faint);
        // (Two in the same corner: one under the other.)
        const CLOSE: f32 = 0.05;
        let row = shown.iter().filter(|o: &&Vec2| o.distance(q) < CLOSE).count() as f32;
        shown.push(q);
        lean(hud, At::Share(q), Vec2::new(0.0, 12.0 + 17.0 * row), 13.0, ink, faint, format!("{name} {:.0} M", at.distance(me.at)), false, 0.5);
    }

    // The boss, while it is near enough to matter.
    if job.task == Task::Boss && let Some(b) = r.city.bodies.iter().find(|b| b.id == job.boss && b.health > 0.0 && b.health < 1.0 || b.id == job.boss && b.at.distance(me.at) < 18.0 && b.mood == Mood::Fights) {
        lean(hud, At::Top, Vec2::new(0.0, 74.0), 18.0, WORK, 1.0, job.boss_name(r.city.depth), true, 0.5);
        hud.bar(At::Top, Vec2::new(-190.0, 100.0), Vec2::new(380.0, 9.0), b.health, WORK);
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
    // What there is to do.
    let depth = r.city.depth;
    hud.plate(At::TopLeft, Vec2::new(18.0, 88.0), Vec2::new(330.0, 76.0), Vec3::ZERO, 0.5, 8.0);
    lean(hud, At::TopLeft, Vec2::new(30.0, 94.0), 15.0, PALE, 1.0, if is_kingpin(depth) { format!("DISTRICT {depth}: THE KINGPIN'S") } else { format!("DISTRICT {depth}   KINGPIN AT {}", (depth / KINGPIN_AT + 1) * KINGPIN_AT) }, true, 0.0);
    lean(hud, At::TopLeft, Vec2::new(30.0, 117.0), 14.0, if job.paid { DIM } else { WORK }, 1.0, if r.on_road { "FIGHT YOUR WAY INTO THE CITY".into() } else { job.words(depth) }, false, 0.0);
    let keys = if me.key { "VAN KEY: YOU HAVE IT. FIND A VAN" } else if key { "VAN KEY: A FRIEND HAS IT" } else { "VAN KEY: DO THE JOB, OR SEARCH" };
    lean(hud, At::TopLeft, Vec2::new(30.0, 139.0), 14.0, if key { NEXT_ONE } else { DIM }, 1.0, keys, false, 0.0);
    if m.xp.1 > 0.0 {
        lean(hud, At::TopLeft, Vec2::new(30.0, 172.0), 18.0, GOLD, m.xp.1.min(1.0), format!("+{} XP", m.xp.0), true, 0.0);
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
                // (The one that goes when a better one comes.)
                if i == me.chosen() && (me.bags.len() > 1 || me.bags.len() >= me.perks.bags) {
                    hud.rim(At::Bottom, at + Vec2::new(-2.0, -4.0), Vec2::new(42.0, 36.0), Vec3::ONE, 0.9, 8.0, 2.0);
                }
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
        let swaps = format!("{}: DROP THE MARKED BAG   {}: CHOOSE ANOTHER", prompt(LAY), prompt(PICK));
        if me.seconds < HINT_SECONDS || r.on_road && r.here < HINT_SECONDS {
            lean(hud, At::Bottom, Vec2::new(0.0, -128.0), 17.0, PALE, 0.95, if r.on_road { "THE VAN IS DONE FOR. GET THROUGH THE THREE BARRICADES".into() } else { format!("DO THE JOB FOR A VAN KEY, OR FILL YOUR BAGS AND LEAVE BY SEWER.  {}: MAP", prompt(MAP)) }, false, 0.5);
        } else if me.bags.len() >= me.perks.bags {
            lean(hud, At::Bottom, Vec2::new(0.0, -98.0), 14.0, PALE, 0.9, swaps, false, 0.5);
        }
    }
    // Which one this is.
    const ARRIVAL_SECONDS: f32 = 4.0;
    if r.here < ARRIVAL_SECONDS && !r.map {
        let k = ((ARRIVAL_SECONDS - r.here) / 0.6).min(1.0);
        lean(hud, At::Middle, Vec2::new(0.0, -210.0), 52.0, GOLD, k, if r.on_road { format!("THE ROAD TO DISTRICT {depth}") } else { format!("DISTRICT {depth}") }, true, 0.5);
        let held = format!("{} HOLD IT. WORSE GANGS, BETTER LOOT", GANG_NAMES[ruler(r.city.seed) as usize]);
        lean(hud, At::Middle, Vec2::new(0.0, -140.0), 18.0, PALE, k, if is_kingpin(depth) { "ALL THIS BELONGS TO THE KINGPIN" } else if depth > 1 { &held } else { "THE KINGPIN IS FOUR DISTRICTS FURTHER IN" }, false, 0.5);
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
    let mark = |hud: &mut Hud, at: Vec2, ink: Vec3, text: &str| {
        hud.diamond(At::Middle, on(at), 9.0, ink, 1.0);
        lean(hud, At::Middle, on(at) + Vec2::new(0.0, 9.0), 12.0, ink, 1.0, text, true, 0.5);
    };
    for e in &place.exits {
        mark(hud, e.at, if e.way == Way::Van { NEXT_ONE } else { GREEN }, e.name);
    }
    mark(hud, place.vault.lot.middle(), GOLD, "VAULT");
    for at in r.city.job.marks() {
        mark(hud, at, WORK, "JOB");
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
    lean(hud, At::Middle, Vec2::new(0.0, half - 22.0), 13.0, PALE, 0.9, "WHITE RING: YOU   GREEN: HOME   BLUE: NEXT DISTRICT, WITH A KEY   ORANGE: THE JOB", false, 0.5);
}
