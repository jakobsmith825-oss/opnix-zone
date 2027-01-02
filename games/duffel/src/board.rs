//! What is written over the picture: health and breath, the gun in hand, bags carried, the way out,
//! and the map.

use crate::{
    chart::{self, arrow},
    art::{GUN_HIGH, hint, up},
    city::{GANG_NAMES, LOCKDOWN_SECONDS, Loot, Mood, News, STUNNED_SECONDS, Shout, ruler},
    items::gun,
    goals::GOALS,
    kit::{Kit, SLOTS, Skill},
    home,
    job::{KINGPIN_AT, STREET_DOOR, Task, is_kingpin},
    place::{EXIT_METRES, Way},
    ride,
    round::{DRAW, HEAL, HOLSTER, HOME, LAY, LIGHT, MAP, NEXT, PICK, Round, TOUCH},
    scene::{CURE, NEST, NEXT_ONE, WORK},
    walker::{Ask, Choice, BLEEDS_SECONDS, INFECTION_WARNS, Busy, Drive, End, Extra, Fx, Pose, State},
};
use oz_arcade::{controls::Menu, prelude::*};
use std::f32::consts::TAU;

pub const PALE: Vec3 = Vec3::new(0.90, 0.90, 0.88);
pub const DIM: Vec3 = Vec3::new(0.60, 0.63, 0.68);
const RED: Vec3 = Vec3::new(1.0, 0.30, 0.22);
pub const GREEN: Vec3 = Vec3::new(0.35, 1.0, 0.60);
pub const GOLD: Vec3 = Vec3::new(1.0, 0.78, 0.30);
const HINT_SECONDS: f32 = 14.0;
/// The color of what bites leave.
const INFECTED: Vec3 = Vec3::new(0.62, 0.90, 0.15);
/// How long one reads what one just chose.
const PICKS_SECONDS: f32 = 3.0;
/// How long lost XP stay to be seen.
const LOSS_SECONDS: f32 = 3.0;
/// How long a hit is marked, and a hurt.
const MARK_SECONDS: f32 = 0.16;
const HURT_SECONDS: f32 = 0.9;

/// What the way is shown to.
struct Lead {
    at: Vec2,
    name: String,
    ink: Vec3,
    kind: Aim,
}
/// How long what somebody calls out is to be read, and when there is little time left: seconds.
const SAYS_SECONDS: f32 = 2.8;
const LATE_SECONDS: f32 = 180.0;
const LAST_SECONDS: f32 = 60.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Aim {
    Objective,
    Exit,
    Friend,
    Waypoint,
}
/// Around what, and how far from it, arrows stand: not in the edges, where other things are written.
const MIDDLE: Vec2 = Vec2::new(0.5, 0.48);
const RIM: Vec2 = Vec2::new(0.40, 0.32);
/// (Below, tips are written.)
const RIM_BELOW: f32 = 0.265;
/// So far down and to the left the corner of the minimap reaches, with room for a name.
const MINI_LOW: f32 = chart::MINI_WIDE + 50.0 + FOLLOWS_TALL;
/// The challenge one looks out for stands under it.
const FOLLOWS_TALL: f32 = 42.0;
/// How far the challenge is that one looks out for.
fn follows(r: &Round, kit: &Kit, hud: &mut Hud) {
    let Some(goal) = kit.follows.and_then(|g| GOALS.get(g as usize)) else { return };
    let (words, share) = goal.stands(&r.me.counted());
    let at = Vec2::new(-chart::MINI_WIDE - 22.0, chart::MINI_WIDE + 26.0);
    let wide = chart::MINI_WIDE + 8.0;
    hud.plate(At::TopRight, at, Vec2::new(wide, FOLLOWS_TALL - 4.0), Vec3::ZERO, 0.6, 8.0);
    lean(hud, At::TopRight, at + Vec2::new(10.0, 6.0), 13.0, GOLD, 1.0, goal.name, true, 0.0);
    lean(hud, At::TopRight, at + Vec2::new(wide - 10.0, 6.0), 13.0, PALE, 1.0, words, false, 1.0);
    hud.bar(At::TopRight, at + Vec2::new(10.0, 26.0), Vec2::new(wide - 20.0, 5.0), share, GOLD);
}
fn under_minimap(hud: &Hud, q: Vec2) -> bool {
    (1.0 - q.x) * hud.area.x < (chart::MINI_WIDE + 100.0) * hud.grow() && q.y * hud.area.y < MINI_LOW * hud.grow()
}

/// How long the bar of the infection is shown after a bite or a cure.
const INFECTION_SECONDS: f32 = 6.0;

/// A bar like the one for health, in the middle where it is seen; `since` the last bite it stands out more.
fn infection(hud: &mut Hud, k: f32, since: f32, alpha: f32, now: f32) {
    const WIDE: f32 = 340.0;
    const HIGH: f32 = 16.0;
    const POP_SECONDS: f32 = 0.35;
    let pop = (1.0 - since / POP_SECONDS).clamp(0.0, 1.0);
    // (Near the end it beats like a heart.)
    let ink = if k >= INFECTION_WARNS[1] { INFECTED.lerp(RED, 0.5 + 0.5 * (now * 7.0).sin()) } else { INFECTED };
    let (wide, y) = (WIDE * (1.0 + 0.10 * pop), -196.0 - 6.0 * pop);
    hud.plate(At::Bottom, Vec2::new(-wide * 0.5 - 14.0, y), Vec2::new(wide + 28.0, 56.0), Vec3::new(0.02, 0.05, 0.0), 0.78 * alpha, 10.0);
    hud.rim(At::Bottom, Vec2::new(-wide * 0.5 - 14.0, y), Vec2::new(wide + 28.0, 56.0), ink, (0.35 + 0.65 * pop) * alpha, 10.0, 2.0);
    lean(hud, At::Bottom, Vec2::new(-wide * 0.5, y + 7.0), 16.0, ink, alpha, "INFECTION", true, 0.0);
    lean(hud, At::Bottom, Vec2::new(wide * 0.5, y + 7.0), 16.0, ink, alpha, format!("{:.0}%", (k * 100.0).floor()), true, 1.0);
    hud.plate(At::Bottom, Vec2::new(-wide * 0.5, y + 31.0), Vec2::new(wide, HIGH), Vec3::splat(0.05), 0.9 * alpha, 5.0);
    hud.plate(At::Bottom, Vec2::new(-wide * 0.5, y + 31.0), Vec2::new(wide * k.clamp(0.0, 1.0), HIGH), ink, 0.95 * alpha, 5.0);
}

#[derive(Default)]
pub struct Memo {
    /// How long what was chosen is still named.
    picks: f32,
    mark: (f32, bool),
    hurt: Vec<(Vec2, f32)>,
    xp: (i32, f32),
    /// What looters call out, and for how long it is still to be read.
    says: Vec<(u16, Shout, f32)>,
    /// How much time was left a frame ago.
    left: f32,
    /// The infection a frame ago, how long its bar is still shown, and how long ago it grew.
    sick: (f32, f32, f32),
}

fn clock(seconds: f32) -> String {
    let s = seconds.max(0.0) as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

/// Text of which the top edge is at `off`; `side` 0 begins there, 1 ends there.
#[expect(clippy::too_many_arguments, reason = "as the one it stands for")]
pub fn lean(hud: &mut Hud, at: At, off: Vec2, size: f32, ink: Vec3, alpha: f32, text: impl Into<String>, loud: bool, side: f32) {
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

fn extra_ink(extra: Extra) -> Vec3 {
    [GREEN, CURE, NEXT_ONE, GREEN, CURE][extra as usize]
}

fn sent(bags: usize) -> String {
    if bags == 1 { "1 STASH BAG IS SAFE IN THE HIDEOUT".into() } else { format!("{bags} STASH BAGS ARE SAFE IN THE HIDEOUT") }
}

/// Words for what lies in one's hands now.
fn found(loot: Loot, depth: u32) -> Option<(String, Vec3)> {
    Some(match loot {
        Loot::Nothing => ("EMPTY".into(), DIM),
        Loot::Ammo => ("AMMUNITION".into(), PALE),
        Loot::Medkit => ("BIG MEDKIT".into(), GREEN),
        Loot::Bandage => ("SMALL MEDKIT".into(), GREEN),
        Loot::Dose => ("SMALL CURE: TAKES A PART OF YOUR INFECTION AWAY".into(), CURE),
        Loot::Goods(worth) => (format!("CASH  +${}", crate::city::cash(worth, depth)), GOLD),
        Loot::Key => ("A VAN KEY! A VAN TAKES YOU ON, OR HOME".into(), NEXT_ONE),
        Loot::Cure => ("BIG CURE: FOR ALL OF YOUR INFECTION, OR A FRIEND WHO TURNED".into(), CURE),
        Loot::Bag(r) => (format!("{} STASH BAG", r.name()), r.color()),
    })
}

#[expect(clippy::too_many_arguments, reason = "a system asks for what it needs")]
pub fn show(r: Res<Round>, kit: Res<Kit>, room: Res<Room>, menu: Res<Menu>, shell: Res<Shell>, settings: Res<Settings>, easel: Res<Easel>, time: Res<Time>, mut hud: ResMut<Hud>, mut memo: Local<Memo>) {
    if !room.playing() {
        if matches!(shell.page(), Some(Page::Title)) {
            // (Shown although a menu is open.)
            hud.on_page();
            lean(&mut hud, At::BottomRight, Vec2::new(-24.0, -40.0), 15.0, PALE, 0.8, format!("BUILD {}", crate::BUILD), false, 1.0);
        }
        return;
    }
    if shell.page() == Some(Page::Pause) {
        hud.on_page();
        lean(&mut hud, At::BottomRight, Vec2::new(-24.0, -40.0), 15.0, PALE, 0.8, format!("BUILD {}", crate::BUILD), false, 1.0);
        return;
    }
    let (me, m, hud, dt) = (&r.me, &mut *memo, &mut *hud, time.delta_secs());
    let prompt = |a: Do| menu.prompt(&settings, a);
    // (A pad takes cures with the button for medkits.)
    let find = |hud: &Hud, p: Vec3| hud.find(&easel.eye, easel.fov, p);
    // In the house one looks out of one's own eyes: what is oneself is the middle of the picture.
    let indoors = r.indoors();
    let captors = if indoors { r.city.captors(&r.place) } else { 0 };
    let myself = |hud: &Hud, high: f32| if indoors { Some(Vec2::new(0.5, 0.60)) } else { find(hud, up(me.at, high)) };

    if let Some((way, t)) = me.home.filter(|_| me.rides()) {
        for (at, off) in [(At::Top, Vec2::ZERO), (At::Bottom, Vec2::new(0.0, -78.0))] {
            hud.plate(at, off - Vec2::X * 2_000.0, Vec2::new(4_000.0, 78.0), Vec3::ZERO, 1.0, 0.0);
        }
        lean(hud, At::Bottom, Vec2::new(0.0, -52.0), 20.0, PALE, 0.95, home::words(way, t), true, 0.5);
        if t > home::SKIP_AFTER_SECONDS {
            lean(hud, At::BottomRight, Vec2::new(-24.0, -68.0), 14.0, DIM, 0.9, format!("{}  SKIP", prompt(TOUCH)), false, 1.0);
        }
        hud.rise();
        hud.plate(At::Middle, Vec2::splat(-2_000.0), Vec2::splat(4_000.0), Vec3::ZERO, home::dark(way, t), 0.0);
        return;
    }
    if r.city.ride > 0.0 {
        let t = r.rode;
        for (at, off) in [(At::Top, Vec2::ZERO), (At::Bottom, Vec2::new(0.0, -78.0))] {
            hud.plate(at, off - Vec2::X * 2_000.0, Vec2::new(4_000.0, 78.0), Vec3::ZERO, 1.0, 0.0);
        }
        lean(hud, At::Bottom, Vec2::new(0.0, -52.0), 20.0, PALE, 0.95, ride::words(t), true, 0.5);
        if r.sent_now > 0 {
            lean(hud, At::Top, Vec2::new(0.0, 28.0), 18.0, GOLD, 0.95, sent(r.sent_now), true, 0.5);
        }
        if t > ride::SKIP_AFTER_SECONDS {
            lean(hud, At::BottomRight, Vec2::new(-24.0, -68.0), 14.0, DIM, 0.9, format!("{}  SKIP", prompt(TOUCH)), false, 1.0);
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
            News::Horde => hud.toast("A HORDE LEAVES ITS NEST. IT HAS YOUR SCENT", RED),
            News::Nest(_, 0) => hud.toast("THE LAST NEST IS GONE. IT LEFT LEGENDARY STASH BAGS", GREEN),
            News::Nest(_, left) => hud.toast(format!("NEST DESTROYED. {left} LEFT"), NEST),
            News::Turned(id) if *id != room.me => hud.toast(format!("{} HAS TURNED. CURE THEM", room.name(*id)), RED),
            News::Says(id, shout) => {
                m.says.retain(|s| s.0 != *id);
                m.says.push((*id, *shout, SAYS_SECONDS));
            }
            News::Eased(id, _) if *id != room.me => hud.toast(format!("{} IS LESS INFECTED NOW", room.name(*id)), CURE),
            News::Cured(id, ..) if *id != room.me => hud.toast(format!("{} IS CURED", room.name(*id)), CURE),
            News::Left(id, _) => hud.toast(format!("{} IS GONE. WHAT THEY HAD LIES WHERE THEY STOOD", room.name(*id)), RED),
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
            Fx::Xp(xp) => m.xp = (if m.xp.1 > 0.0 { m.xp.0.max(0) } else { 0 } + *xp as i32, 1.6),
            Fx::Wronged(kind, xp) => {
                // (Gains and losses are never added up: the loss has to be seen.)
                m.xp = (if m.xp.1 > 0.0 { m.xp.0.min(0) } else { 0 } - *xp as i32, LOSS_SECONDS);
                hud.toast(if *kind == crate::city::Kind::Folk { "YOU SHOT AN INNOCENT" } else { "THAT LOOTER MEANT NO HARM. NOT ANY MORE" }, RED);
            }
            Fx::Found(loot) => {
                if let Some((text, ink)) = found(*loot, r.me.depth) {
                    hud.toast(text, ink);
                }
            }
            Fx::Full => hud.toast(format!("NO ROOM. HOLD {} TO SWAP IT FOR ANOTHER", prompt(TOUCH)), RED),
            Fx::Locked => {
                if let Some(lock) = me.locked_out(&r.place, &r.city).and_then(|i| r.place.spots[i].find.lock()) {
                    hud.toast(format!("LOCKED. LEARN {} IN THE HIDEOUT", Skill::against(lock).name()), RED);
                }
            }
            Fx::LaidExtra(extra) => hud.toast(format!("PUT DOWN: {}", extra.name()), extra_ink(*extra)),
            Fx::Turned => hud.toast("INFECTION 100%. YOU ARE ONE OF THEM NOW", RED),
            Fx::Infected(n) => hud.toast(format!("INFECTION {:.0}%. {}", INFECTION_WARNS[*n] * 100.0, if me.cures + me.doses > 0 { format!("HOLD {}: TAKE A CURE", prompt(HEAL)) } else { "FIND A CURE".into() }), if *n == 0 { NEST } else { RED }),
            Fx::Eased => hud.toast(format!("INFECTION DOWN TO {:.0}%", me.infection * 100.0), CURE),
            Fx::Useless(extra) => hud.toast(if me.has(*extra) == 0 { format!("NO {} LEFT", extra.name()) } else { me.useless(*extra).unwrap_or_default().into() }, DIM),
            Fx::Cleansed => hud.toast("THE INFECTION IS GONE", CURE),
            Fx::Cured => hud.toast("CURED. YOU ARE YOURSELF AGAIN", CURE),
            Fx::Laid(rarity) => hud.toast(format!("PUT DOWN: {} STASH BAG", rarity.name()), rarity.color()),
            // (With a road to walk, the ride before it says so.)
            Fx::Onward(_) if r.sent_now > 0 => hud.toast(sent(r.sent_now), GOLD),
            Fx::Inside(true) => hud.toast("CLEAR EVERY ROOM, THEN FREE THE HOSTAGE", WORK),
            Fx::Held(left) => hud.toast(format!("NOT YET. {left} STILL IN THE HOUSE"), RED),
            Fx::Done if r.city.job.task == Task::Rescue => hud.toast("HOSTAGE SAVED. TAKE THE KEY AND THE BAG", WORK),
            Fx::Done => hud.toast("JOB DONE. TAKE THE KEY AND THE BAG", WORK),
            Fx::Level(level) => hud.toast(format!("LEVEL {level}: A STASH BAG WAITS AT HOME"), GOLD),
            Fx::Step(step) => hud.toast(format!("{}: {} IS YOURS", step.goal().name, step.prize().name()), step.prize().color()),
            Fx::Emptied => hud.toast("YOU WERE GONE TOO LONG: YOUR THINGS LIE WHERE YOU STOOD", RED),
            Fx::Raised => hud.toast("UP AGAIN", GREEN),
            Fx::Picks => m.picks = PICKS_SECONDS,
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
        for (id, p) in r.others.iter().filter(|(_, p)| p.state != State::Gone && r.place.in_house(p.at) == indoors && (!r.city.free || r.place.sees(me.at, p.at))) {
            let turned = p.state == State::Turned;
            let down = p.state == State::Down || turned;
            let (q, seen) = hud.toward(&easel.eye, easel.fov, up(p.at, 2.1));
            let ink = if down { RED } else { room.color(*id) };
            if seen {
                word(hud, At::Share(q), Vec2::new(0.0, -26.0), 15.0, ink, if turned { format!("{}: TURNED", room.name(*id)) } else if down { format!("{}: DOWN", room.name(*id)) } else { room.name(*id) });
                // (Of who turned: what is left of the thing that has them.)
                let health = if turned { r.city.turned(*id).map_or(0.0, |b| b.health) } else { p.health };
                hud.bar(At::Share(q), Vec2::new(-26.0, -4.0), Vec2::new(52.0, 4.0), health, ink);
                if p.infection > 0.0 && !turned {
                    hud.bar(At::Share(q), Vec2::new(-26.0, 2.0), Vec2::new(52.0, 3.0), p.infection, INFECTED);
                }
            }
            // (Out of sight they are among the ways, below.)
        }
    }
    // Shops say what they are.
    for b in r.place.buildings.iter().filter(|b| !indoors && !b.sign.is_empty() && b.door.distance(me.at) < 17.0 && !b.lot.holds(me.at)) {
        if let Some(q) = find(hud, up(b.door + b.front * 0.3, 3.4)) && (0.03..0.97).contains(&q.x) && (0.05..0.88).contains(&q.y) {
            let far = b.door.distance(me.at);
            if under_minimap(hud, q) {
                continue;
            }
            lean(hud, At::Share(q), Vec2::new(0.0, -8.0), 15.0, b.trade.light().lerp(Vec3::ONE, 0.3), ((17.0 - far) / 5.0).clamp(0.0, 0.95), b.sign, true, 0.5);
        }
    }

    // ---- What somebody says, over their head ------------------------------------------------------------
    m.says.iter_mut().for_each(|s| s.2 -= dt);
    m.says.retain(|s| s.2 > 0.0);
    for (id, shout, left) in &m.says {
        let Some(b) = r.city.bodies.iter().find(|b| b.id == *id && b.mood != Mood::Dead) else { continue };
        if let Some(q) = find(hud, up(b.at, 2.5)).filter(|_| r.place.sees(me.at, b.at)) {
            let ink = if *shout == Shout::Bags { RED } else { GREEN };
            let k = (left / 0.4).min(1.0);
            let wide = shout.words().len() as f32 * 10.5 + 24.0;
            hud.plate(At::Share(q), Vec2::new(-wide * 0.5, -34.0), Vec2::new(wide, 28.0), Vec3::ZERO, 0.75 * k, 6.0);
            lean(hud, At::Share(q), Vec2::new(0.0, -30.0), 18.0, ink, k, shout.words(), true, 0.5);
        }
    }

    // ---- What can be looked through ----------------------------------------------------------------
    let here = me.at_hand(&r.place, &r.city, &r.others);
    for (i, spot) in r.place.spots.iter().enumerate().filter(|(i, s)| s.at.distance(me.at) < 8.5 && !r.city.is_open(*i)) {
        if here == Busy::Search(i as u16) || !r.place.sees(me.at, spot.at) {
            continue;
        }
        if let Some(q) = find(hud, up(spot.at, if indoors { 1.1 } else { 1.5 })) {
            // (Red, and with a bar across: not for you yet.)
            let shut = !me.perks.opens(spot.find.lock());
            if shut {
                hud.tick(At::Share(q), Vec2::ZERO, Vec2::new(14.0, 2.5), RED, 0.8, 0.0);
            }
            hud.diamond(At::Share(q), Vec2::ZERO, 5.0, if shut { RED } else { hint(spot.find) }, 0.75 * (1.0 - (spot.at.distance(me.at) - 5.0).max(0.0) / 3.5));
        }
    }
    let (words, at) = match here {
        Busy::Enter => ("GO INTO THE HOUSE".into(), Some(r.city.job.sites[STREET_DOOR])),
        Busy::Exit => ("BACK TO THE STREET".into(), Some(r.place.house.front)),
        Busy::Kick(i) => ("KICK THE DOOR IN".into(), r.place.house.doors.get(i as usize).map(|d| d.at)),
        Busy::Search(i) => (format!("SEARCH {}", r.place.spots[i as usize].find.name()), Some(r.place.spots[i as usize].at)),
        Busy::Take(id) => r.city.drops.iter().find(|d| d.id == id).map_or((String::new(), None), |d| {
            let name = if let Loot::Bag(rarity) = d.loot { rarity.name() } else { "" };
            (if me.bags.len() >= me.perks.bags { format!("SWAP {} FOR {name}", me.bags.get(me.chosen()).map_or("", |b| b.name())) } else { format!("TAKE {name} STASH BAG") }, Some(d.at))
        }),
        Busy::Job(_) if captors > 0 => (format!("FIRST CLEAR THE HOUSE: {captors} LEFT"), Some(r.place.house.hostage)),
        Busy::Job(i) => (r.city.job.deed().into(), Some(r.city.job.sites[i as usize % 3])),
        Busy::Cure(id) => {
            let friend = r.others.iter().find(|(o, p)| *o == id && p.state == State::Up).map(|(_, p)| p);
            let share = friend.map_or(1.0, |p| p.infection);
            let with = me.cure_for(share).map_or("", |e| e.name());
            (format!("GIVE {} A {with}. INFECTION {:.0}%", room.name(id), share * 100.0), r.city.turned(id).map(|b| b.at).or(friend.map(|p| p.at)))
        }
        Busy::Drill => ("CUT THE VAULT OPEN".into(), Some(r.place.vault.door_at)),
        Busy::Raise(id) => (format!("HELP {} UP", room.name(id)), r.others.iter().find(|(o, _)| *o == id).map(|(_, p)| p.at)),
        _ => (String::new(), None),
    };
    if me.state == State::Up && me.asks.is_none() && let Some(q) = at.and_then(|at| find(hud, up(at, if matches!(here, Busy::Kick(_) | Busy::Exit) { 1.85 } else if indoors { 1.25 } else { 1.7 }))) {
        hud.plate(At::Share(q), Vec2::new(-20.0, -46.0), Vec2::new(40.0, 30.0), Vec3::ZERO, 0.75, 6.0);
        lean(hud, At::Share(q), Vec2::new(0.0, -41.0), 17.0, GOLD, 1.0, prompt(TOUCH), true, 0.5);
        lean(hud, At::Share(q), Vec2::new(0.0, -11.0), 15.0, PALE, 1.0, words, false, 0.5);
    }
    // What stays shut says what it wants.
    if me.state == State::Up && here == Busy::No && let Some(i) = me.locked_out(&r.place, &r.city) {
        let spot = r.place.spots[i];
        if let Some(q) = find(hud, up(spot.at, 1.7)) && let Some(lock) = spot.find.lock() {
            lean(hud, At::Share(q), Vec2::new(0.0, -34.0), 15.0, RED, 1.0, format!("{}: LOCKED", spot.find.name()), true, 0.5);
            lean(hud, At::Share(q), Vec2::new(0.0, -13.0), 14.0, PALE, 0.95, format!("NEEDS THE SKILL {}", Skill::against(lock).name()), false, 0.5);
        }
    }
    // How far one is with it.
    if me.state == State::Up && me.busy != Busy::No && let Some(q) = myself(hud, 2.2) {
        let (what, ink) = match me.busy {
            Busy::Search(_) => ("SEARCHING", GOLD),
            Busy::Heal => ("HEALING", GREEN),
            Busy::Reload => ("RELOADING", PALE),
            Busy::Raise(_) => ("HELPING", GREEN),
            Busy::Leave if me.waiting => ("WAITING FOR YOUR FRIENDS", NEXT_ONE),
            Busy::Cure(_) | Busy::Inject => ("CURING", CURE),
            Busy::Leave if me.drive == Some(Drive::Onward) => ("DRIVING ON", NEXT_ONE),
            Busy::Leave => ("GOING HOME", GREEN),
            Busy::Job(_) if indoors => ("FREEING THE HOSTAGE", WORK),
            Busy::Job(_) => ("WORKING", WORK),
            Busy::Enter => ("GOING IN", WORK),
            Busy::Exit => ("GOING OUT", WORK),
            Busy::Drill => ("CUTTING", WORK),
            _ => ("", GOLD),
        };
        hud.bar(At::Share(q), Vec2::new(-40.0, 0.0), Vec2::new(80.0, 6.0), me.done, ink);
        lean(hud, At::Share(q), Vec2::new(0.0, -20.0), 13.0, ink, 1.0, what, false, 0.5);
    }
    // How much of a nest is left.
    const NEST_SHOWN_METRES: f32 = 14.0;
    for b in r.city.nests().filter(|b| b.at.distance(me.at) < NEST_SHOWN_METRES && r.place.sees(me.at, b.at)) {
        if let Some(q) = find(hud, up(b.at, 2.4)) {
            lean(hud, At::Share(q), Vec2::new(0.0, -20.0), 14.0, NEST, 1.0, "NEST", true, 0.5);
            hud.bar(At::Share(q), Vec2::new(-45.0, 0.0), Vec2::new(90.0, 6.0), b.health, NEST);
        }
    }
    let exit = me.at_exit(&r.place).map(|i| r.place.exits[i]);
    if me.busy == Busy::Leave && !me.waiting {
        let ink = if me.drive == Some(Drive::Onward) { NEXT_ONE } else { GREEN };
        loud(hud, At::Top, Vec2::new(0.0, 96.0), 40.0, ink, format!("{:.0}", (me.needs * (1.0 - me.done)).ceil()));
        word(hud, At::Top, Vec2::new(0.0, 146.0), 16.0, PALE, match me.drive {
            Some(Drive::Onward) => if me.bags.is_empty() { "ON TO THE NEXT DISTRICT. THE WHOLE STREET HEARD THAT" } else { "ON TO THE NEXT DISTRICT, AND YOUR BAGS TO THE HIDEOUT. THE WHOLE STREET HEARD THAT" },
            Some(Drive::Home) => "HOME BY VAN, WITH ALL YOU HAVE. THE WHOLE STREET HEARD THAT",
            None => "DOWN THE SEWER AND HOME, WITH ALL YOU HAVE",
        });
    }
    // The van asks.
    if me.state == State::Up && exit.is_some_and(|e| e.way == Way::Van && me.leads(e.way)) {
        // (Low, where no other message comes.)
        let (at, top, faint) = if me.drive.is_some() { (At::Top, 176.0, 0.7) } else { (At::Bottom, -236.0, 1.0) };
        if me.drive.is_none() {
            hud.plate(at, Vec2::new(-250.0, top - 10.0), Vec2::new(500.0, 98.0), Vec3::ZERO, 0.72, 8.0);
            lean(hud, at, Vec2::new(0.0, top), 20.0, PALE, 1.0, "WHERE TO?", true, 0.5);
        }
        for (x, button, ink, name, about, way) in [(-125.0, TOUCH, NEXT_ONE, "NEXT DISTRICT", "BAGS GO HOME, KEY IS USED UP", Drive::Onward), (125.0, HOME, GREEN, "GO HOME", "ENDS THE TRIP, KEEPS THE KEY", Drive::Home)] {
            if me.drive != Some(way) {
                let row = if me.drive.is_some() { 0.0 } else { 30.0 };
                lean(hud, at, Vec2::new(if me.drive.is_some() { 0.0 } else { x }, top + row), 18.0, ink, faint, format!("{}   {name}", prompt(button)), true, 0.5);
                if me.drive.is_none() {
                    lean(hud, at, Vec2::new(x, top + 56.0), 13.0, PALE, 0.9, about, false, 0.5);
                }
            }
        }
    }

    if exit.is_some_and(|e| !me.leads(e.way)) {
        lean(hud, At::Bottom, Vec2::new(0.0, -200.0), 20.0, NEXT_ONE, 1.0, "THIS VAN NEEDS A KEY", true, 0.5);
        lean(hud, At::Bottom, Vec2::new(0.0, -172.0), 14.0, PALE, 0.95, "DO THE JOB, OR SEARCH UNTIL ONE TURNS UP. SEWERS TAKE YOU HOME", false, 0.5);
    }

    // ---- The ways out ------------------------------------------------------------------------------
    let closest = |way: Way| r.place.exits.iter().filter(|e| e.way == way).min_by(|a, b| a.at.distance(me.at).total_cmp(&b.at.distance(me.at))).map(|e| (e.at, e.name.to_string()));
    let job = r.city.job;
    let mut ways: Vec<Lead> = Vec::new();
    let gate = r.place.approach.as_ref().filter(|_| r.on_road).map(|a| a.gate - Vec2::Y * 4.0);
    ways.extend(gate.map(|at| Lead { at, name: "INTO THE CITY".into(), ink: WORK, kind: Aim::Objective }));
    // (The job only with the map open: while one plays, the picture is kept clear of it.)
    ways.extend(job.marks().into_iter().filter(|_| r.map).map(|at| Lead { at, name: if job.task == Task::Boss { job.boss_name(r.city.depth) } else { "JOB" }.into(), ink: WORK, kind: Aim::Objective }));
    // (A van is worth showing to whoever can start it.)
    let key = me.keys > 0 || !r.city.free && r.others.iter().any(|(_, p)| p.key);
    ways.extend(closest(Way::Van).filter(|_| key).map(|(at, name)| Lead { at, name, ink: NEXT_ONE, kind: Aim::Exit }));
    ways.extend(closest(Way::Sewer).map(|(at, name)| Lead { at, name, ink: GREEN, kind: Aim::Exit }));
    // (One thing after the other.)
    ways.truncate(if gate.is_some() { 1 } else { usize::MAX });
    ways.retain(|w| w.at.distance(me.at) > EXIT_METRES);
    // (What somebody put on the map is always shown, however near.)
    ways.extend(chart::waypoints(&r, &room).into_iter().map(|(id, at)| Lead { at, name: if id == room.me { "WAYPOINT".into() } else { room.name(id) }, ink: room.color(id), kind: Aim::Waypoint }));
    if settings.on("show_names") && !r.city.free {
        let apart = |p: &Pose| !hud.toward(&easel.eye, easel.fov, up(p.at, 2.1)).1;
        ways.extend(r.others.iter().filter(|(_, p)| p.state != State::Gone && apart(p)).map(|(id, p)| Lead { at: p.at, name: room.name(*id), ink: if matches!(p.state, State::Down | State::Turned) { RED } else { room.color(*id) }, kind: Aim::Friend }));
    }
    if r.map {
        // (Ways out and friends are on the map itself, and the job is written where their arrows would be.)
        ways.retain(|w| matches!(w.kind, Aim::Objective | Aim::Waypoint));
    }
    if indoors {
        // (Nothing of the city can be walked to from in here.)
        ways.clear();
    }
    let beat = (time.elapsed_secs() * 4.5).sin();
    let mut shown = Vec::new();
    for Lead { at, name, ink, kind } in ways {
        let (mut q, seen) = hud.toward(&easel.eye, easel.fov, up(at, 1.0));
        // (One looks straight down: a way on the ground is the same way on the screen.)
        let way = (at - me.at).normalize_or(Vec2::Y);
        if !seen {
            let share = way / hud.area;
            q = MIDDLE + share / (share.abs() / if share.y > 0.0 { Vec2::new(RIM.x, RIM_BELOW) } else { RIM }).max_element().max(1e-6);
        }
        // (The corner of the minimap is taken.)
        if under_minimap(hud, q) {
            q.y = (MINI_LOW * hud.grow()) / hud.area.y;
        }
        let faint = if kind == Aim::Exit { 0.75 } else { 1.0 };
        match (kind, seen) {
            // On the screen: from above, onto it.
            (Aim::Objective, true) => arrow(hud, At::Share(q), Vec2::new(0.0, -22.0 + 5.0 * beat), Vec2::Y, 26.0, ink, faint),
            (Aim::Waypoint, true) => {
                arrow(hud, At::Share(q), Vec2::new(0.0, -14.0), Vec2::Y, 18.0, ink, faint);
                hud.disc(At::Share(q), Vec2::ZERO, 9.0, ink, faint, 2.5);
            }
            (Aim::Exit | Aim::Friend, true) => hud.diamond(At::Share(q), Vec2::ZERO, 8.0, ink, faint),
            // Out of sight: that way.
            (Aim::Objective, false) => arrow(hud, At::Share(q), way * (4.0 + 5.0 * beat), way, 34.0, ink, faint),
            (Aim::Waypoint, false) => arrow(hud, At::Share(q), Vec2::ZERO, way, 26.0, ink, faint),
            (Aim::Exit | Aim::Friend, false) => arrow(hud, At::Share(q), Vec2::ZERO, way, 18.0, ink, faint),
        }
        // (Two in the same corner: one under the other.)
        const CLOSE: Vec2 = Vec2::new(0.13, 0.05);
        let row = shown.iter().filter(|o: &&Vec2| (**o - q).abs().cmplt(CLOSE).all()).count() as f32;
        shown.push(q);
        let below = if seen { 12.0 } else { 22.0 };
        lean(hud, At::Share(q), Vec2::new(0.0, (below + 17.0 * row) * hud.grow()), if matches!(kind, Aim::Exit | Aim::Friend) { 13.0 } else { 15.0 }, ink, faint, format!("{name} {:.0} M", at.distance(me.at)), !matches!(kind, Aim::Exit | Aim::Friend), 0.5);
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
    // (The clock is on the map; here it only speaks up when it gets late.)
    let late = left < LATE_SECONDS;
    for (at, words) in [(LATE_SECONDS, "3 MINUTES LEFT. THE ARMY IS CLOSING THE CITY"), (LAST_SECONDS, "1 MINUTE LEFT. GET OUT")] {
        if m.left > at && left <= at {
            hud.toast(words, RED);
        }
    }
    m.left = left;
    // What there is to do: with the map.
    let depth = r.city.depth;
    if r.map {
        hud.plate(At::TopLeft, Vec2::new(18.0, 88.0), Vec2::new(330.0, 100.0), Vec3::ZERO, 0.5, 8.0);
        lean(hud, At::TopLeft, Vec2::new(30.0, 94.0), 15.0, PALE, 1.0, if is_kingpin(depth) { format!("DISTRICT {depth}: THE KINGPIN'S") } else { format!("DISTRICT {depth}   KINGPIN AT {}", (depth / KINGPIN_AT + 1) * KINGPIN_AT) }, true, 0.0);
        lean(hud, At::TopLeft, Vec2::new(30.0, 117.0), 14.0, if job.paid { DIM } else { WORK }, 1.0, if r.on_road { "FIGHT YOUR WAY INTO THE CITY".into() } else { job.words(depth) }, false, 0.0);
        let nests = r.city.nests().count();
        if nests > 0 {
            hud.plate(At::TopLeft, Vec2::new(18.0, 188.0), Vec2::new(330.0, 26.0), Vec3::ZERO, 0.5, 8.0);
            lean(hud, At::TopLeft, Vec2::new(30.0, 189.0), 14.0, NEST, 1.0, format!("NESTS TO DESTROY: {nests}"), false, 0.0);
        }
        let keys = if me.keys > 0 { format!("VAN KEYS: YOU HAVE {}. ON BY VAN, OR HOME", me.keys) } else if key { "VAN KEY: A FRIEND HAS ONE".into() } else { "VAN KEY: DO THE JOB, OR SEARCH".into() };
        lean(hud, At::TopLeft, Vec2::new(30.0, 139.0), 14.0, if key { NEXT_ONE } else { DIM }, 1.0, keys, false, 0.0);
        lean(hud, At::TopLeft, Vec2::new(30.0, 161.0), 14.0, if late { RED } else { PALE }, 1.0, format!("THE CITY CLOSES IN {}", clock(left)), false, 0.0);
    }
    if m.xp.1 > 0.0 && m.xp.0 != 0 {
        lean(hud, At::TopLeft, Vec2::new(30.0, if r.map { 224.0 } else { 90.0 }), if m.xp.0 < 0 { 24.0 } else { 18.0 }, if m.xp.0 < 0 { RED } else { GOLD }, m.xp.1.min(1.0), format!("{:+} XP", m.xp.0), true, 0.0);
    }

    let health = me.health / me.perks.health;
    let sick = health < 0.35;
    /// How much higher all this stands for the line with what heals.
    const LIFT: f32 = -24.0;
    let lift = LIFT;
    hud.plate(At::BottomLeft, Vec2::new(18.0, -112.0 + lift), Vec2::new(270.0, 94.0 - lift), Vec3::ZERO, 0.5, 8.0);
    loud(hud, At::BottomLeft, Vec2::new(30.0, -106.0 + lift), 28.0, if sick { RED } else { PALE }, format!("{:.0}", me.health.ceil()));
    hud.bar(At::BottomLeft, Vec2::new(94.0, -94.0 + lift), Vec2::new(180.0, 12.0), health, if sick { RED } else { Vec3::new(0.85, 0.25, 0.22).lerp(GREEN, health) });
    hud.bar(At::BottomLeft, Vec2::new(94.0, -74.0 + lift), Vec2::new(180.0, 5.0), me.breath / me.full_breath(), Vec3::new(0.45, 0.75, 1.0));
    // What heals: one button for all of it, and how much there is. Big and small ones are told apart on the wheel.
    lean(hud, At::BottomLeft, Vec2::new(30.0, -50.0 + lift), 14.0, PALE, 1.0, format!("HOLD {}: HEALING ITEMS", prompt(HEAL)), false, 0.0);
    for (name, both, x) in [("MEDKITS", [Extra::Medkit, Extra::Bandage], 30.0), ("CURES", [Extra::Cure, Extra::Dose], 150.0)] {
        let many: u8 = both.iter().map(|e| me.has(*e)).sum();
        word(hud, At::BottomLeft, Vec2::new(x, -50.0), 15.0, if many > 0 { extra_ink(both[0]) } else { DIM }, format!("{name} {many}"));
    }
    if me.cash > 0 {
        hud.plate(At::BottomLeft, Vec2::new(18.0, -146.0 + lift), Vec2::new(130.0, 28.0), Vec3::ZERO, 0.5, 8.0);
        lean(hud, At::BottomLeft, Vec2::new(30.0, -142.0 + lift), 18.0, GOLD, 1.0, format!("${}", me.cash), true, 0.0);
    }
    // How far the bites have brought one: pops up with each, goes away again, and stays when it gets serious.
    let wheel = r.wheel.filter(|w| w.open());
    let (before, shown, since) = m.sick;
    let grew = me.infection > before + 1e-4;
    let changed = grew || me.infection < before - 1e-4;
    let keeps = me.infection >= INFECTION_WARNS[1] || wheel.is_some() && me.infection > 0.0;
    m.sick = (me.infection, if changed || keeps { INFECTION_SECONDS } else { (shown - dt).max(0.0) }, if grew { 0.0 } else { since + dt });
    if m.sick.1 > 0.0 && me.state == State::Up && !r.map {
        infection(hud, me.infection, m.sick.2, (m.sick.1 / 0.5).min(1.0), time.elapsed_secs());
    }
    // What one carries home: the reason for all of it.
    let wide = me.perks.bags as f32 * 46.0;
    hud.plate(At::Bottom, Vec2::new(-wide * 0.5 - 10.0, -66.0), Vec2::new(wide + 20.0, 48.0), Vec3::ZERO, 0.5, 8.0);
    for i in 0..me.perks.bags {
        let at = Vec2::new(-wide * 0.5 + i as f32 * 46.0 + 4.0, -56.0);
        match me.bags.get(i) {
            Some(rarity) => {
                // (The one that is dropped, or goes when a better one comes.)
                if i == me.chosen() && me.marked.is_none() {
                    hud.rim(At::Bottom, at + Vec2::new(-2.0, -4.0), Vec2::new(42.0, 36.0), Vec3::ONE, 0.9, 8.0, 2.0);
                }
                hud.plate(At::Bottom, at + Vec2::new(2.0, 6.0), Vec2::new(34.0, 21.0), rarity.color(), 0.95, 9.0);
                hud.rim(At::Bottom, at + Vec2::new(11.0, -1.0), Vec2::new(16.0, 14.0), rarity.color() * 0.8, 0.95, 7.0, 3.0);
                hud.plate(At::Bottom, at + Vec2::new(8.0, 10.0), Vec2::new(22.0, 2.0), Vec3::splat(0.05), 0.7, 1.0);
            }
            None => hud.rim(At::Bottom, at + Vec2::new(2.0, 6.0), Vec2::new(34.0, 21.0), DIM, 0.4, 9.0, 2.0),
        }
    }

    // Beside the bags, a pocket of its own for the van key.
    let pocket = Vec2::new(wide * 0.5 + 20.0, -66.0);
    hud.plate(At::Bottom, pocket, Vec2::new(54.0, 48.0), Vec3::ZERO, 0.5, 8.0);
    let ink = if me.keys > 0 { NEXT_ONE } else { DIM };
    let faint = if me.keys > 0 { 1.0 } else { 0.35 };
    if me.keys > 0 {
        lean(hud, At::Bottom, pocket + Vec2::new(50.0, 2.0), 13.0, PALE, 1.0, format!("x{}", me.keys), true, 1.0);
    }
    hud.rim(At::Bottom, pocket + Vec2::new(7.0, 16.0), Vec2::new(16.0, 16.0), ink, faint, 8.0, 3.5);
    hud.plate(At::Bottom, pocket + Vec2::new(23.0, 22.5), Vec2::new(23.0, 3.5), ink, faint, 1.0);
    for x in [34.0, 41.0] {
        hud.plate(At::Bottom, pocket + Vec2::new(x, 25.0), Vec2::new(3.5, 7.0), ink, faint, 1.0);
    }
    if me.marked == Some(Extra::Key) {
        hud.rim(At::Bottom, pocket + Vec2::new(3.0, 6.0), Vec2::new(48.0, 36.0), Vec3::ONE, 0.9, 8.0, 2.0);
    }

    // Guns.
    if let Some(h) = me.held() {
        let g = gun(h.arm.gun);
        let many = me.guns.iter().flatten().count();
        let tall = 88.0 + if many > 1 { 24.0 } else { 0.0 };
        hud.plate(At::BottomRight, Vec2::new(-288.0, -18.0 - tall), Vec2::new(270.0, tall), Vec3::ZERO, 0.5, 8.0);
        let top = -18.0 - tall;
        hud.plate(At::BottomRight, Vec2::new(-288.0, top + 6.0), Vec2::new(5.0, tall - 12.0), h.arm.color(), 1.0, 2.0);
        lean(hud, At::BottomRight, Vec2::new(-274.0, top + 8.0), 17.0, h.arm.color(), 1.0, g.name, true, 0.0);
        let low = h.mag as f32 <= h.arm.stats().mag as f32 * 0.25;
        if me.holstered {
            lean(hud, At::BottomRight, Vec2::new(-30.0, top + 34.0), 22.0, NEXT_ONE, 1.0, "HOLSTERED", true, 1.0);
            lean(hud, At::BottomRight, Vec2::new(-30.0, top + 62.0), 12.0, PALE, 0.9, format!("{}: DRAW", prompt(HOLSTER)), false, 1.0);
        } else {
            lean(hud, At::BottomRight, Vec2::new(-90.0, top + 30.0), 36.0, if low { RED } else { PALE }, 1.0, h.mag.to_string(), true, 1.0);
            lean(hud, At::BottomRight, Vec2::new(-82.0, top + 48.0), 18.0, DIM, 1.0, format!("/ {}", h.spare), false, 0.0);
            lean(hud, At::BottomRight, Vec2::new(-30.0, top + 10.0), 12.0, DIM, 0.9, format!("{}: HOLSTER", prompt(HOLSTER)), false, 1.0);
        }
        if let Some(left) = h.left {
            let soon = left <= 1;
            lean(hud, At::BottomRight, Vec2::new(-274.0, top + 52.0), 12.0, if soon { RED } else { DIM }, 1.0, if soon { "LAST EXTRACT".into() } else { format!("{left} EXTRACTS") }, false, 0.0);
        }
        if many > 1 {
            for (n, slot) in (0..SLOTS).filter(|s| me.guns[*s].is_some()).enumerate() {
                let Some(other) = &me.guns[slot] else { continue };
                let drawn = slot == me.drawn;
                lean(hud, At::BottomRight, Vec2::new(-274.0 + n as f32 * 86.0, top + 86.0), 12.0, other.arm.color(), if drawn { 1.0 } else { 0.55 }, format!("{} {}", if menu.device.is_pad() { prompt(NEXT) } else { prompt(DRAW[slot]) }, gun(other.arm.gun).name.split(' ').next().unwrap_or("")), drawn, 0.0);
            }
        }
    }

    // ---- The crosshair ------------------------------------------------------------------------------
    if me.state == State::Turned {
        loud(hud, At::Middle, Vec2::new(0.0, 90.0), 30.0, CURE, "YOU HAVE TURNED");
        word(hud, At::Middle, Vec2::new(0.0, 130.0), 16.0, PALE, "IT HUNTS YOUR FRIENDS. A FRIEND'S CURE BRINGS YOU BACK, WITH ALL YOU HAD");
    } else if me.state == State::Down {
        loud(hud, At::Middle, Vec2::new(0.0, 90.0), 30.0, RED, "YOU ARE DOWN");
        hud.bar(At::Middle, Vec2::new(-110.0, 136.0), Vec2::new(220.0, 8.0), me.bleeds / BLEEDS_SECONDS, RED);
    } else if !shell.busy() && !r.map && me.asks.is_none() && let Some(q) = if indoors { Some(Vec2::splat(0.5)) } else { find(hud, up(me.at + me.aim, GUN_HIGH)) } {
        // As wide as shots may stray there.
        let a_metre = hud.area.y / crate::round::VIEW_METRES;
        let gap = if indoors { me.spread() * hud.area.y / easel.fov * 0.7 } else { me.spread() * me.aim.length() * a_metre * 0.7 }.clamp(5.0, 70.0);
        let empty = me.held().is_some_and(|h| h.mag == 0);
        let ink = if empty { RED } else { Vec3::ONE };
        // (Nothing in hand: only where one looks.)
        for i in 0..if me.holstered { 0 } else { 4 } {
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
        if !indoors && !me.holstered && !r.place.clear_shot(me.at, me.at + me.aim) {
            hud.disc(At::Share(q), Vec2::ZERO, gap + 16.0, RED, 0.35, 1.5);
        }
    }
    // Where it hurt from.
    if let Some(q) = if indoors { Some(Vec2::splat(0.5)) } else { find(hud, up(me.at, 1.0)) } {
        for (from, left) in &m.hurt {
            let to = (*from - me.at).normalize_or(Vec2::Y);
            // (Ahead is up, in the house.)
            let front = me.aim.normalize_or(Vec2::Y);
            let to = if indoors { Vec2::new(to.dot(front.perp()), -to.dot(front)) } else { to };
            hud.tick(At::Share(q), to * 74.0, Vec2::new(9.0, 44.0), RED, left / HURT_SECONDS * 0.85, to.y.atan2(to.x));
        }
    }

    // ---- A question -----------------------------------------------------------------------------------
    if let Some(ask) = me.asks {
        let (title, about, yes, no) = match ask {
            Ask::Free => ("FREE THE HOSTAGE?", "YOU WILL BE RETURNED TO THE CITY AFTER FREEING THEM.", "FREE THEM", "NOT YET"),
            Ask::Back => ("THE HOSTAGE IS FREE", "YOUR FRIEND FREED THEM. RETURN TO THE CITY NOW?", "RETURN", "STAY A LITTLE"),
        };
        hud.rise();
        hud.plate(At::Middle, Vec2::new(-290.0, -110.0), Vec2::new(580.0, 220.0), Vec3::splat(0.012), 0.94, 12.0);
        hud.rim(At::Middle, Vec2::new(-290.0, -110.0), Vec2::new(580.0, 220.0), WORK, 0.9, 12.0, 2.0);
        lean(hud, At::Middle, Vec2::new(0.0, -90.0), 32.0, WORK, 1.0, title, true, 0.5);
        lean(hud, At::Middle, Vec2::new(0.0, -34.0), 17.0, PALE, 1.0, about, false, 0.5);
        lean(hud, At::Middle, Vec2::new(0.0, -8.0), 15.0, DIM, 1.0, "WHAT YOU HAVE NOT SEARCHED IN THE HOUSE STAYS THERE", false, 0.5);
        for (x, button, text, ink) in [(-140.0, TOUCH, yes, GREEN), (140.0, HEAL, no, PALE)] {
            hud.plate(At::Middle, Vec2::new(x - 125.0, 34.0), Vec2::new(250.0, 52.0), ink * 0.16, 1.0, 8.0);
            lean(hud, At::Middle, Vec2::new(x, 48.0), 20.0, ink, 1.0, format!("{}   {text}", prompt(button)), true, 0.5);
        }
        return;
    }

    // ---- The wheel of medicine ---------------------------------------------------------------------
    if let Some(w) = &wheel {
        if !indoors {
            chart::minimap(&r, &room, hud);
        }
        crate::wheel::draw(hud, w, me, extra_ink, menu.device.is_pad(), &match prompt(crate::wheel::drops_with(menu.device.is_pad())) {
            button if button == "MOUSE2" => "RIGHT CLICK".into(),
            button => button,
        });
        return;
    }

    // ---- What is chosen -------------------------------------------------------------------------------
    m.picks -= dt;
    let choose = if menu.device.is_pad() { prompt(PICK) } else { "SCROLL".into() };
    if m.picks > 0.0 && !r.map && me.state == State::Up {
        let called = |c: Choice| match c {
            Choice::Key => (format!("VAN KEY x{}", me.keys), NEXT_ONE),
            Choice::Bag(i) => (format!("{} STASH BAG", me.bags[i].name()), me.bags[i].color()),
        };
        /// How far to the side of it stands what comes before and after.
        const BESIDE: f32 = 130.0;
        hud.plate(At::Bottom, Vec2::new(-320.0, -126.0), Vec2::new(640.0, 54.0), Vec3::ZERO, 0.45, 8.0);
        for (further, way) in [(-1, 1.0), (1, 0.0)] {
            if let Some(other) = me.choice(further).filter(|c| me.choice(0) != Some(*c)) {
                let (name, ink) = called(other);
                lean(hud, At::Bottom, Vec2::new(BESIDE * (1.0 - 2.0 * way), -118.0), 14.0, ink, 0.9, if further < 0 { format!("{name}  <") } else { format!(">  {name}") }, false, way);
            }
        }
        if let Some((name, ink)) = me.choice(0).map(called) {
            lean(hud, At::Bottom, Vec2::new(0.0, -122.0), 20.0, ink, 1.0, name, true, 0.5);
            lean(hud, At::Bottom, Vec2::new(0.0, -94.0), 14.0, PALE, 0.95, format!("{}: DROP   {choose}: NEXT", prompt(LAY)), false, 0.5);
        }
    }

    // ---- What to do -----------------------------------------------------------------------------------
    if settings.on("show_tips") && !r.map && me.state == State::Up {
        if m.picks > 0.0 {
            // (What was just chosen is named below.)
        } else if indoors {
            lean(hud, At::Bottom, Vec2::new(0.0, -98.0), 14.0, PALE, 0.9, if r.city.job.paid { "THE HOSTAGE IS SAFE. LEAVE BY THE FRONT DOOR".into() } else if captors == 0 { format!("GO TO THE HOSTAGE.  {}: FLASHLIGHT {}", prompt(LIGHT), if me.light { "OFF" } else { "ON" }) } else { format!("{}: KICK DOORS IN, SEARCH.  {}: FLASHLIGHT {}", prompt(TOUCH), prompt(LIGHT), if me.light { "OFF" } else { "ON" }) }, false, 0.5);
        } else if me.seconds < HINT_SECONDS || r.on_road && r.here < HINT_SECONDS {
            lean(hud, At::Bottom, Vec2::new(0.0, -128.0), 17.0, PALE, 0.95, if r.on_road { "THE VAN IS DONE FOR. GET THROUGH THE THREE BARRICADES".into() } else { format!("DO THE JOB FOR A VAN KEY, OR FILL YOUR BAGS AND LEAVE BY SEWER.  {}: MAP", prompt(MAP)) }, false, 0.5);
        } else if let Some(id) = r.city.bodies.iter().filter(|b| b.at.distance(me.at) < 14.0).find_map(|b| b.player) {
            let words = if me.cures > 0 { format!("KNOCK {} DOWN, THEN HOLD {} TO CURE THEM. THEY LIE FOR {STUNNED_SECONDS:.0} SECONDS", room.name(id), prompt(TOUCH)) } else { format!("{} NEEDS A BIG CURE. SEARCH FOR ONE: PHARMACIES ARE BEST", room.name(id)) };
            lean(hud, At::Bottom, Vec2::new(0.0, -98.0), 15.0, CURE, 0.95, words, false, 0.5);
        } else if me.bags.len() >= me.perks.bags {
            lean(hud, At::Bottom, Vec2::new(0.0, -98.0), 14.0, PALE, 0.9, format!("BAGS FULL.  {choose}: CHOOSE   {}: DROP", prompt(LAY)), false, 0.5);
        }
    }
    // Which one this is.
    const ARRIVAL_SECONDS: f32 = 4.0;
    if r.here < ARRIVAL_SECONDS && !r.map {
        let k = ((ARRIVAL_SECONDS - r.here) / 0.6).min(1.0);
        lean(hud, At::Middle, Vec2::new(0.0, -210.0), 52.0, GOLD, k, if r.on_road { format!("THE ROAD TO {}", r.place.quarter.name()) } else { format!("DISTRICT {depth}: {}", r.place.quarter.name()) }, true, 0.5);
        let held = format!("{} HOLD IT. WORSE GANGS, BETTER LOOT", GANG_NAMES[ruler(r.city.seed) as usize]);
        if r.city.outbreak() {
            lean(hud, At::Middle, Vec2::new(0.0, -108.0), 24.0, CURE, k, "OUTBREAK: DESTROY THE NESTS, OR THE DEAD KEEP COMING", true, 0.5);
        }
        lean(hud, At::Middle, Vec2::new(0.0, -140.0), 18.0, PALE, k, if is_kingpin(depth) { "ALL THIS BELONGS TO THE KINGPIN" } else if depth > 1 { &held } else { "THE KINGPIN IS FOUR DISTRICTS FURTHER IN" }, false, 0.5);
    }
    if r.map {
        chart::map(&r, &room, &menu, &settings, hud);
    } else if indoors {
        // (Where the minimap is in the street.)
        let clear = captors == 0;
        hud.plate(At::TopRight, Vec2::new(-288.0, 16.0), Vec2::new(270.0, 66.0), Vec3::ZERO, 0.6, 8.0);
        lean(hud, At::TopRight, Vec2::new(-30.0, 22.0), 24.0, if clear { GREEN } else { WORK }, 1.0, if clear { "HOUSE CLEAR".into() } else { format!("{captors} LEFT") }, true, 1.0);
        lean(hud, At::TopRight, Vec2::new(-30.0, 54.0), 14.0, PALE, 1.0, if r.city.job.paid { "LEAVE BY THE FRONT DOOR" } else if clear { "FREE THE HOSTAGE" } else { "CLEAR THE HOUSE" }, false, 1.0);
    } else {
        chart::minimap(&r, &room, hud);
        follows(&r, &kit, hud);
    }
}
