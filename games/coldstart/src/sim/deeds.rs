//! Everything done with the hands that is not fighting: opening, boarding up, mending, making,
//! trading, building, playing the guitar. And what there is to do where one stands ([`Prompt`]).

use super::{
    bag::Item,
    body::{Do, Hand, Input, xz},
    car::{PARTS, fix_price},
    chunk::{Job, Station},
    foe::Side,
    game::{Ask, Game, Keep, News, Page, SIREN_SECONDS, Tell, Who},
    loot::{Came, Loot, thing},
    places::{BOARD_HEALTH, BOARDS, Placed},
    world::{chunk_of, chunk_seed, level_at},
};
use crate::data::{
    cues::Cue,
    fits::Fit,
    foes::Kind,
    guns::GunSeed,
    lore::{CHATTER, RADIO},
    recipes::{Made, Place, RECIPES, Works, board_price},
    skills::{Perk, Skill},
    stuff::{Heap, Rare, Stuff, heap},
};
use glam::{IVec2, Vec3};
use oz_core::rng::Rng;

/// How near something has to be to do anything with it.
const REACH: f32 = 2.6;
/// How much what is only there to be touched counts against what is of use.
const TOUCHES: f32 = -0.35;
/// And what there is one thing to do with.
const STATIONS: f32 = 0.3;
/// Seconds the button is held to begin what is held for, and for each thing after that.
const HOLD: f32 = 0.38;

/// What is in front of the hero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Thing {
    Raise(Who),
    Mate(Who),
    Car(u32, u8),
    Hood(u32),
    Boot(u32),
    Hold(IVec2, u16),
    Gate(IVec2, u16),
    Station(Station, Vec3),
    Person(IVec2, u16),
    Friend(u32),
    Event(u32),
    /// Something of a meeting.
    Meet(u32, u8),
    Drop(u32),
    Page(IVec2, u16),
    Mess(IVec2, u16),
    Placed(IVec2, u32),
    Lamp(IVec2, u16),
    /// Something is buried there.
    Hoard(Vec3),
    /// A hand that is held up.
    Five(Who),
    /// One of the many things a hand can be laid on.
    Touch(IVec2, u16),
}

/// What can be done with it: at once, and by holding on.
#[derive(Clone, Debug, PartialEq)]
pub struct Prompt {
    pub what: Thing,
    pub at: Vec3,
    pub tap: String,
    pub hold: Option<String>,
}

/// What takes a steady hand: a needle goes to and fro, and is to be stopped where the light is.
#[derive(Clone, Debug)]
pub struct Task {
    pub job: Doing,
    /// Which thing it is about, when it is one: it may be put elsewhere meanwhile, or given away.
    thing: Option<u64>,
    /// Where the needle is, from 0 to 1, and which way it goes.
    pub needle: f32,
    way: f32,
    pub pace: f32,
    /// The middle of where it should be, and how wide that is.
    pub spot: f32,
    pub room: f32,
    pub hits: u8,
    pub need: u8,
    pub misses: u8,
    pub allowed: u8,
    /// How long ago the last one was, and whether it was good.
    pub since: f32,
    pub good: bool,
}

/// How many different things a trader has: guns, a blade, a plate and parts for guns.
const THINGS: u16 = 10;
/// How often a part is made over in one's head until it goes on a gun one has.
const FIT_TRIES: usize = 30;

/// What it is for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Doing {
    Lock(IVec2, u16),
    Fix(u32, u8),
    Make(usize),
    Mend(Slot),
    Tune,
    /// What hangs on the magnet, and what is under the cross.
    Fish(Vec3),
    Dig(Vec3),
    /// Three darts, and one stroke.
    Darts((IVec2, u16)),
    Pool((IVec2, u16)),
}

impl Doing {
    pub fn name(self) -> String {
        match self {
            Doing::Lock(..) => "PICKING THE LOCK".into(),
            Doing::Fix(_, p) => format!("MENDING THE {}", PARTS[usize::from(p)]),
            Doing::Make(n) => format!("MAKING: {}", RECIPES[n].name),
            Doing::Mend(_) => "CLEANING AND MENDING".into(),
            Doing::Tune => "PLAYING".into(),
            Doing::Fish(_) => "SOMETHING PULLS".into(),
            Doing::Dig(_) => "DIGGING".into(),
            Doing::Darts(_) => "THREE DARTS".into(),
            Doing::Pool(_) => "ONE STROKE".into(),
        }
    }
}

/// Where something is worn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Gun(u8),
    Blade,
    Plate,
    Core,
    Bag(usize),
}

/// Metres from the eye to what somebody one meets has to offer.
const MEETS_FROM: f32 = 3.2;

/// What is said to whoever can carry no more things.
pub const BAG_FULL: &str = "YOUR BAG IS FULL. SELL OR STORE SOMETHING.";

/// The most a trader asks for one thing: as many tokens as anybody can carry.
pub const ASKS_MOST: u32 = 9999;
/// What somebody wants for coming along.
pub const HIRE: u16 = 60;
/// Cans that go into a tank at a time, and litres left in it below which it counts as full.
const POURS: u16 = 10;
const TANK_FULL: f32 = 0.5;
/// How good a part, or a tool, has to be for nothing to be left to mend.
const AS_NEW: f32 = 0.995;

/// What a trader gives for so much of something. Less than it costs to make it again from what they sell:
/// nobody gets rich between two counters.
pub fn heap_fetches(what: Stuff, many: u16) -> u16 {
    use crate::data::stuff::Sort;
    let of = match what.facts().sort { Sort::Ammo => 7, Sort::Thrown => 4, Sort::Meal => 5, _ => 2 };
    (u32::from(many) * what.facts().worth / of).min(9999) as u16
}
/// The same for one thing. A third of what they would ask for it is still in the price, two are not.
pub fn item_fetches(i: &Item) -> u16 {
    (i.worth() / 2).clamp(1, 9999) as u16
}

impl Game {
    // ---- What is in front ----

    /// The one thing the button would do something with.
    pub fn prompt(&self) -> Option<Prompt> {
        let h = &self.hero;
        if h.down.is_some() || h.resting || self.task.is_some() { return None }
        if let Some((id, seat)) = h.seat {
            return Some(Prompt { what: Thing::Car(id, seat), at: h.at, tap: "GET OUT".into(), hold: Some("CHANGE SEATS".into()) });
        }
        if let Some(p) = h.perch {
            let r = p.what.row();
            return Some(Prompt { what: Thing::Touch(p.spot.0, p.spot.1), at: h.at, tap: "GET UP".into(), hold: (!r.hold.is_empty()).then(|| r.hold.into()) });
        }
        if h.rides.is_some() { return Some(Prompt { what: Thing::Station(Station::Ride, h.at), at: h.at, tap: if h.rides.is_some_and(|r| r.0 == super::finds::ROPE) { "LET GO" } else { "GET OUT" }.into(), hold: None }) }
        let (eye, dir) = (h.eye(), h.dir());
        let mut best: Option<(f32, Prompt)> = None;
        let mut offer = |at: Vec3, reach: f32, weight: f32, make: &dyn Fn() -> Option<(Thing, String, Option<String>)>| {
            let d = at - eye;
            let far = d.length();
            if far > reach { return }
            // Straight ahead is what is meant; what is at one's feet may lie anywhere.
            let off = 1.0 - dir.dot(d.normalize_or(dir));
            if off > 0.55 && far > 1.1 { return }
            let worth = off * 2.2 + far * 0.25 - weight;
            if best.as_ref().is_some_and(|b| b.0 <= worth) { return }
            if let Some((what, tap, hold)) = make() { best = Some((worth, Prompt { what, at, tap, hold })) }
        };
        for m in self.mates.iter().filter(|m| m.down) {
            offer(m.at + Vec3::Y * 0.4, 3.0, 2.0, &|| Some((Thing::Raise(m.id), format!("HOLD TO GET {} UP", m.name), Some("GETTING THEM UP".into()))));
        }
        for m in self.mates.iter().filter(|m| !m.down && m.pose.seat.is_none()) {
            if self.offers_five(m.id) { offer(m.at + Vec3::Y * 1.5, 3.0, 2.0, &|| Some((Thing::Five(m.id), format!("HIGH FIVE, {}!", m.name), None))) }
            offer(m.at + Vec3::Y * 1.3, 2.4, -0.6, &|| Some((Thing::Mate(m.id), if self.wants_to_trade() == Some(m.id) { format!("YES, TRADE WITH {}", m.name) } else { format!("TRADE WITH {}", m.name) }, Some("SHARE ROUNDS".into()))));
        }
        for e in self.events.iter().filter(|e| e.waits()) {
            offer(e.at + Vec3::Y * 1.0, 3.2, 0.9, &|| { let f = e.facts(); let more = f.asks.map_or(String::new(), |h| format!(" ({} {})", h.many, h.what.name())); Some((Thing::Event(e.id), format!("{}{more}", f.verb), None)) });
        }
        // Of several that lie side by side it is the one that is looked at, and not the one that is nearer.
        let mut looked_at: Vec<(u32, super::encounters::Handle)> = Vec::new();
        let off = |at: Vec3| 1.0 - dir.dot((at - eye).normalize_or(dir));
        for (id, h) in self.meet_prompts() {
            if h.at.distance(eye) > MEETS_FROM { continue }
            match looked_at.iter_mut().find(|o| o.0 == id) { Some(o) => if off(h.at) < off(o.1.at) { o.1 = h }, None => looked_at.push((id, h)) }
        }
        for (id, h) in looked_at {
            offer(h.at, MEETS_FROM, 1.0, &|| Some((Thing::Meet(id, h.n), h.verb.clone(), None)));
        }
        for f in self.foes.iter().filter(|f| f.side == Side::Friend && f.alive()) {
            offer(f.at + Vec3::Y * 0.9, 2.2, -0.5, &|| Some((Thing::Friend(f.id), format!("{} {}", if f.kind == Kind::Hound { "PAT" } else { "TALK TO" }, f.name.as_deref().unwrap_or("YOUR FRIEND")), None)));
        }
        for d in self.drops.iter().filter(|d| d.age > 0.3 && d.age < 1.0e6) {
            if let Loot::Item(i) = d.what { offer(d.at, REACH + 0.4, 0.6, &|| Some((Thing::Drop(d.id), format!("TAKE {}", i.name()), self.place_of(&i).and_then(|s| self.worn(s)).map(|o| format!("SWAP IT FOR {}", o.name()))))) }
        }
        for c in &self.cars {
            // Nobody is asked into one that goes down.
            if c.at.distance(eye) > 7.0 || self.is_sinking(c) { continue }
            let f = c.kind.facts();
            let bike = c.kind == super::chunk::CarKind::Bike;
            for (n, s) in f.seats.iter().enumerate().filter(|(n, _)| c.seats[*n].is_none()) {
                offer(c.out(Vec3::new((f.half.x + 0.1).copysign(if s.x == 0.0 { 1.0 } else { s.x }), s.y + 0.3, s.z)), 2.3, 0.2, &|| Some((Thing::Car(c.id, n as u8), if n == 0 { format!("DRIVE THE {}", f.name) } else { "GET IN".into() }, None)));
            }
            offer(c.out(Vec3::new(0.0, f.half.y, -f.half.z)), 2.3, 0.25, &|| Some((Thing::Hood(c.id), if bike { "LOOK AT THE ENGINE" } else { "LOOK UNDER THE BONNET" }.into(), None)));
            offer(c.out(Vec3::new(0.0, f.half.y, f.half.z)), 2.3, 0.25, &|| Some((Thing::Boot(c.id), if bike { "OPEN THE BAGS" } else { "OPEN THE BACK" }.into(), None)));
        }
        let leisure = self.at_leisure();
        for at in &self.hoards { offer(*at + Vec3::Y * 0.3, REACH + 0.6, 1.0, &|| Some((Thing::Hoard(*at), "DIG".into(), None))) }
        let here = chunk_of(eye);
        for x in -1..=1 {
            for z in -1..=1 {
                let c = here + IVec2::new(x, z);
                let lo = c.as_vec2() * 64.0;
                let p = xz(eye);
                if (p - p.clamp(lo, lo + 64.0)).length() > REACH { continue }
                let Some(chunk) = self.places.made.get(&c) else { continue };
                let k = self.places.changed.get(&c);
                for (n, s) in chunk.holds.iter().enumerate() {
                    offer(s.at, REACH, 0.35, &|| self.can_open(c, n as u16).then(|| (Thing::Hold(c, n as u16), format!("{} THE {}", if s.locked { "PICK" } else { "SEARCH" }, s.kind.name()), None)));
                }
                for (n, g) in chunk.gates.iter().enumerate() {
                    let near = eye.clamp(g.mid - g.half, g.mid + g.half);
                    offer(near, 2.1, -0.1, &|| {
                        let s = self.places.shut(c, n as u16);
                        let cost = board_price(!g.door);
                        let board = (s.boards < BOARDS).then(|| format!("BOARD IT UP ({} {}, {} OF {})", cost.many, cost.what.name(), s.boards, BOARDS));
                        let tap = if s.boards > 0 { "TAKE A BOARD OFF".into() } else if s.broken { if g.door { "THE DOOR IS GONE".into() } else { "THE GLASS IS GONE".into() } } else if s.open { "SHUT IT".into() } else { "OPEN IT".into() };
                        Some((Thing::Gate(c, n as u16), tap, board))
                    });
                }
                for (s, at) in &chunk.stations {
                    offer(*at, REACH, STATIONS, &|| self.station_words(*s, *at));
                }
                for (n, p) in chunk.people.iter().enumerate() {
                    offer(p.at + Vec3::Y * 1.3, REACH + 0.4, 0.7, &|| Some((Thing::Person(c, n as u16), format!("TALK TO {}", p.name), None)));
                }
                for (n, (at, _)) in chunk.pages.iter().enumerate() {
                    offer(*at, REACH, 0.8, &|| (!k.is_some_and(|k| k.taken.contains(&(n as u16)))).then(|| (Thing::Page(c, n as u16), "READ IT".into(), None)));
                }
                for (n, at) in chunk.mess.iter().enumerate() {
                    offer(*at, 2.0, 0.0, &|| (!k.is_some_and(|k| k.cleared.contains(&(n as u16)))).then(|| (Thing::Mess(c, n as u16), "CLEAR IT AWAY".into(), None)));
                }
                for (n, l) in chunk.lamps.iter().enumerate() {
                    if chunk.home(l.at).is_some() || c == IVec2::ZERO { offer(l.at, 2.9, -0.4, &|| Some((Thing::Lamp(c, n as u16), if k.is_some_and(|k| k.dark.contains(&(n as u16))) { "LIGHT IT".into() } else { "PUT IT OUT".into() }, None))) }
                }
                // Last of all, and never when something is after one: it is in nobody's way.
                for (n, t) in chunk.touches.iter().enumerate().filter(|(_, t)| leisure || t.find.is_some()) {
                    let s = (c, n as u16);
                    offer(self.touch_at(s, t), REACH, if t.find.is_some() { STATIONS } else { TOUCHES }, &|| self.touch_words(s, t).map(|(tap, hold)| (Thing::Touch(c, s.1), tap, hold)));
                }
                for p in k.iter().flat_map(|k| &k.placed) {
                    offer(p.at + Vec3::Y * p.what.facts().half[1], REACH, 0.2, &|| Some((Thing::Placed(c, p.id), self.placed_words(p)?, Some(if burns(p) { "PUT IT OUT" } else { "TAKE IT DOWN" }.into()))));
                }
            }
        }
        best.map(|b| b.1)
    }

    fn station_words(&self, s: Station, at: Vec3) -> Option<(Thing, String, Option<String>)> {
        let words = match s {
            Station::Bench => "USE THE BENCH", Station::Stove | Station::Fire => "COOK SOMETHING", Station::Bed => "LIE DOWN", Station::Stash => "OPEN THE STASH", Station::Radio => "LISTEN", Station::Quests => "READ THE BOARD", Station::Guitar => "PLAY THE GUITAR",
            Station::Piano => "PLAY THE PIANO", Station::Tap => "DRINK", Station::Window => "LOOK OUT", Station::Dummy => return None,
            Station::Slots => return Some((Thing::Station(s, at), format!("PULL IT. {} TOKENS", super::pit::PULL), None)),
            Station::Race | Station::Range | Station::Mast | Station::Magnet | Station::Wheel | Station::Dice | Station::Ride | Station::Firework => return Some((Thing::Station(s, at), self.pastime_words(s, at)?, None)),
            Station::Bell => match self.bout { None => "RING THE BELL", Some(_) => return None },
        };
        Some((Thing::Station(s, at), words.into(), None))
    }

    fn placed_words(&self, p: &Placed) -> Option<String> {
        Some(match p.what {
            Works::Doorway => if p.on { "SHUT IT" } else { "OPEN IT" }, Works::Fire => if p.on { "COOK SOMETHING" } else { "LIGHT IT" }, Works::Lamp => if p.on { "PUT IT OUT" } else { "LIGHT IT" }, Works::Generator => if p.on { "STOP IT" } else { "START IT" },
            Works::Bench => "USE THE BENCH", Works::Cot => "LIE DOWN", Works::Chest => "OPEN IT", Works::Guitar => "PLAY THE GUITAR", Works::Radio => "ASK WHO IS OUT THERE", Works::Planter => "PICK WHAT IS RIPE", Works::Turret => "IT EATS LIGHT ROUNDS FROM A CHEST NEAR IT",
            _ if p.health < p.what.facts().health * 0.98 => "IT HAS TAKEN SOME BLOWS",
            _ => "SOUND AS A BELL",
        }.into())
    }

    // ---- The button ----

    pub(super) fn use_step(&mut self, input: &Input, dt: f32) {
        if self.task.is_some() { self.task_step(input, dt); return }
        let h = &mut self.hero;
        if h.resting && (input.tap || input.jump) { h.resting = false; return }
        if h.seat.is_none() && input.lamp { h.lamp = !h.lamp; self.cue(Cue::Lamp) }
        if input.ping { self.ping() }
        if !input.tap && !input.hold && self.hero.hold == 0.0 { return }
        let Some(p) = self.prompt() else { self.hero.hold = 0.0; return };
        let Some(_) = &p.hold else {
            if input.tap { self.act(&p) }
            self.hero.hold = 0.0;
            return;
        };
        let was = self.hero.hold;
        if input.hold {
            self.hero.hold = was + dt;
            if self.hero.hold > HOLD && was <= HOLD || self.hero.hold > HOLD && matches!(p.what, Thing::Raise(_)) {
                let again = self.held(&p, dt);
                // What takes a hammer goes on while it is held.
                if again > 0.0 { self.hero.hold = HOLD - again } else if again == 0.0 && !matches!(p.what, Thing::Raise(_)) { self.hero.hold = HOLD + 1.0 }
            }
        } else {
            if was > 0.0 && was < HOLD { self.act(&p) }
            self.hero.hold = 0.0;
        }
    }

    /// Points something out to everybody.
    pub fn ping(&mut self) {
        let (eye, dir) = (self.hero.eye(), self.hero.dir());
        let wall = self.places.ray(eye, dir, 160.0).map_or(160.0, |w| w.far);
        let far = self.mark(eye, dir, wall).map_or(wall, |m| m.far);
        let at = eye + dir * (far - 0.1).max(0.5);
        let what = self.points_at(at);
        self.ask(Ask::Ping { at, what });
    }

    /// What holding on does. Seconds until it does it again, 0 for once.
    fn held(&mut self, p: &Prompt, dt: f32) -> f32 {
        match p.what {
            Thing::Raise(who) => {
                let medic = self.hero.perk(Perk::Medic);
                self.ask(Ask::Raise { who, by: dt / 3.2 * (1.0 + medic), more: medic > 0.0 });
                0.0
            }
            Thing::Car(..) => { self.change_seat(); 0.0 }
            Thing::Mate(who) => { self.share_rounds(who); 0.0 }
            Thing::Gate(chunk, gate) => {
                let Some(g) = self.places.made.get(&chunk).map(|k| k.gates[usize::from(gate)]) else { return 0.0 };
                if self.places.shut(chunk, gate).boards >= BOARDS { self.toast("NO MORE BOARDS GO ON IT"); self.cue(Cue::Deny); return 0.0 }
                if !self.pay(&[board_price(!g.door)]) { self.lack_beside(&[board_price(!g.door)]); return 0.0 }
                let health = BOARD_HEALTH * (1.0 + self.hero.perk(Perk::Carpenter)) * (1.0 + 0.05 * self.hero.skill(Skill::Homes));
                self.ask(Ask::Board { chunk, gate, health });
                self.learn(Skill::Homes, 4.0);
                self.make_noise(14.0);
                0.55
            }
            Thing::Placed(chunk, id) if self.places.changed.get(&chunk).and_then(|k| k.placed.iter().find(|p| p.id == id)).is_some_and(burns) => { self.ask(Ask::Toggle { chunk, id }); self.cue(Cue::Sizzle); 0.0 }
            Thing::Placed(chunk, id) => { self.ask(Ask::TakeDown { chunk, id }); self.cue(Cue::WoodBreak); 0.0 }
            Thing::Drop(id) => { self.swap_for(id); 0.0 }
            Thing::Touch(c, n) => { self.touch_hold((c, n)); 0.0 }
            _ => 0.0,
        }
    }

    /// Says how much more it takes than they carry.
    pub(super) fn lack(&mut self, cost: &[Heap]) {
        self.lacks(cost, |g, s| g.hero.life.bag.has(s));
    }
    /// The same for what is also paid out of the chests beside.
    pub(super) fn lack_beside(&mut self, cost: &[Heap]) {
        self.lacks(cost, Self::to_hand);
    }
    fn lacks(&mut self, cost: &[Heap], has: impl Fn(&Self, Stuff) -> u16) {
        let short: Vec<String> = cost.iter().filter_map(|h| { let more = h.many.saturating_sub(has(self, h.what)); (more > 0).then(|| format!("{more} {}", h.what.name())) }).collect();
        self.toast(format!("YOU NEED {} MORE", short.join(", ")));
        self.cue(Cue::Deny);
    }

    fn act(&mut self, p: &Prompt) {
        match p.what {
            Thing::Raise(_) => {}
            Thing::Touch(c, n) => if self.hero.perch.is_some() { self.stands_up() } else { self.touch_tap((c, n)) },
            Thing::Mate(who) => { self.trade_with(who); self.opens(Page::Trade) }
            Thing::Car(car, seat) => if self.hero.seat.is_some() { self.leave_car() } else { self.ask(Ask::Sit { car, seat }) },
            Thing::Hood(car) => self.opens(Page::Car(car)),
            Thing::Boot(car) => self.opens(Page::Chest(Keep::Boot(car))),
            Thing::Hold(chunk, hold) => {
                let locked = self.places.made.get(&chunk).is_some_and(|k| k.holds[usize::from(hold)].locked);
                if locked { self.begin(Doing::Lock(chunk, hold)) } else { self.search(chunk, hold) }
            }
            Thing::Gate(chunk, gate) => {
                let s = self.places.shut(chunk, gate);
                if s.boards > 0 { self.ask(Ask::Unboard { chunk, gate }) } else if !s.broken { self.ask(Ask::Gate { chunk, gate }) }
            }
            Thing::Station(s, at) => self.at_station(s, at),
            Thing::Person(chunk, n) => self.talk(chunk, n),
            Thing::Friend(id) => {
                if let Some(at) = self.foes.iter().find(|f| f.id == id && f.kind == Kind::Hound).map(|f| f.at) { self.news.push(News::CueAt(Cue::Bark, at)); return }
                let words = CHATTER[self.rng.below(CHATTER.len())].to_string();
                if let Some(f) = self.foes.iter().find(|f| f.id == id) { self.news.push(News::Speech { at: f.head().0 + Vec3::Y * 0.4, words }) }
            }
            Thing::Event(event) => {
                let asks = self.events.iter().find(|e| e.id == event).and_then(|e| e.facts().asks);
                if let Some(h) = asks && !self.hero.life.bag.pay(&[h]) { self.lack(&[h]); return }
                self.ask(Ask::Answer { event });
            }
            Thing::Meet(id, n) => self.uses_meeting(id, n),
            // With a full bag there is still an empty hand, or no coat yet.
            Thing::Drop(id) if self.hero.life.bag.is_full() && self.drops.iter().find(|d| d.id == id).is_some_and(|d| if let Loot::Item(i) = d.what { self.place_of(&i).is_some_and(|s| self.worn(s).is_none()) } else { false }) => self.swap_for(id),
            Thing::Drop(id) => if self.hero.life.bag.is_full() { self.toast(BAG_FULL); self.cue(Cue::Deny) } else { self.ask(Ask::Grab { id }) },
            Thing::Page(chunk, page) => self.ask(Ask::Page { chunk, page }),
            Thing::Mess(chunk, mess) => {
                self.ask(Ask::Clear { chunk, mess });
                self.learn(Skill::Homes, 6.0);
                self.cue(Cue::StepWood);
                let what = [Stuff::Scrap, Stuff::Cloth, Stuff::Wood][self.rng.below(3)];
                self.pockets(&[heap(what, 1)]);
                self.news.push(News::Got(Loot::Heap(heap(what, 1))));
                let left = self.places.made.get(&chunk).map_or(0, |k| k.mess.len()) - self.places.changed.get(&chunk).map_or(0, |k| k.cleared.len());
                if left == 0 { self.toast("SPOTLESS. IT LOOKS LIKE SOMEBODY LIVES HERE."); self.grow(60.0); self.cue(Cue::Good) }
            }
            Thing::Placed(chunk, id) => self.at_placed(chunk, id),
            Thing::Hoard(at) => { self.cue(Cue::Dig); self.begin(Doing::Dig(at)) }
            Thing::Five(_) => self.emote(super::game::FIVES),
            Thing::Lamp(chunk, lamp) => { self.ask(Ask::Lamp { chunk, lamp }); self.cue(Cue::Click) }
        }
    }

    fn search(&mut self, chunk: IVec2, hold: u16) {
        let luck = 1.0 + 0.06 * self.hero.skill(Skill::Scavenging);
        self.ask(Ask::Open { chunk, hold, luck });
        self.learn(Skill::Scavenging, 5.0);
        self.make_noise(6.0);
    }

    fn opens(&mut self, page: Page) {
        self.news.push(News::Opens(page));
        self.cue(Cue::Accept);
    }

    fn at_station(&mut self, s: Station, at: Vec3) {
        match s {
            Station::Bench => self.opens(Page::Bench),
            Station::Stove | Station::Fire => { if s == Station::Stove { self.stove = Some((at, self.steps + STOVE_STAYS)) } self.opens(Page::Cook) }
            Station::Bed => self.rest(),
            Station::Stash => self.opens(Page::Chest(Keep::Stash)),
            Station::Quests => self.opens(Page::Quests(at)),
            Station::Radio => { let words = self.on_the_air().to_string(); self.news.push(News::Speech { at: at + Vec3::Y * 0.5, words }); self.opens(Page::Quests(at)) }
            Station::Guitar | Station::Piano => self.begin(Doing::Tune),
            Station::Tap if self.drank == self.day() + 1 => { self.cue(Cue::Splash); self.toast("THAT IS ENOUGH OF THAT FOR ONE DAY") }
            Station::Tap => { self.drank = self.day() + 1; self.hero.life.charge = (self.hero.life.charge + 3.0).min(100.0); self.cue(Cue::Splash); self.toast("COLD, AND IT TASTES OF PIPES") }
            Station::Window => {
                let eye = self.hero.eye();
                let many = self.foes.iter().filter(|f| f.alive() && f.wild() && f.awake() && f.at.distance(eye) < WINDOW_SHOWS && self.sees(eye, f.middle())).count();
                self.toast(match many { 0 => "NOTHING MOVES. THAT YOU CAN SEE.", 1 => "SOMETHING IS OUT THERE. IT HAS NOT SEEN YOU YET.", _ => "THERE ARE SOME OF THEM OUT THERE. KEEP DOWN." });
            }
            Station::Dummy => {}
            Station::Slots => self.pull(),
            Station::Bell => self.ask(Ask::Ring),
            Station::Race | Station::Range | Station::Mast | Station::Magnet | Station::Wheel | Station::Dice | Station::Ride | Station::Firework => self.at_pastime(s, at),
        }
    }

    /// What is said on the radio, of all that is still true.
    fn on_the_air(&mut self) -> &'static str {
        let (found, sun) = (self.chapter >= super::story::WALKED, self.fire_step() == super::ember::SUNRISE);
        let true_yet: Vec<&'static str> = RADIO.iter().copied().filter(|w| !(found && w.contains("STILL WALKING") || sun && w.contains("TOMORROW: DARK"))).collect();
        self.rng.pick(&true_yet).copied().unwrap_or(RADIO[0])
    }

    /// Lies down until something happens.
    fn rest(&mut self) {
        let mut near = self.foes.iter().filter(|f| f.wild() && f.alive() && f.hunts());
        let at = self.hero.at;
        if near.any(|f| f.at.distance(at) < 16.0) { self.toast("NOT WITH THAT SO NEAR"); self.cue(Cue::Deny); return }
        self.hero.resting = true;
        self.hero.vel = Vec3::ZERO;
        self.cue(Cue::Sleep);
        let late = self.phase().curfew() || self.until() < SIREN_SECONDS * 4.0;
        self.toast(if !late { "A SHORT REST. IT IS TOO EARLY TO SLEEP." } else if self.mates.is_empty() { "SLEEPING UNTIL THE BLACK HAS GONE BY" } else { "IT PASSES QUICKLY ONCE EVERYBODY LIES DOWN" });
    }

    fn at_placed(&mut self, chunk: IVec2, id: u32) {
        let Some(p) = self.places.changed.get(&chunk).and_then(|k| k.placed.iter().find(|p| p.id == id)).cloned() else { return };
        match p.what {
            Works::Fire if p.on => self.opens(Page::Cook),
            Works::Generator if !p.on && !p.heaps.iter().any(|h| h.what == Stuff::Fuel) => {
                if !self.hero.life.bag.pay(&[heap(Stuff::Fuel, 2)]) { self.lack(&[heap(Stuff::Fuel, 2)]); return }
                self.ask(Ask::Store { chest: Keep::Chest(chunk, id), heap: Some(heap(Stuff::Fuel, 2)), item: None });
                self.ask(Ask::Toggle { chunk, id });
                self.cue(Cue::Start);
            }
            Works::Doorway | Works::Fire | Works::Lamp | Works::Generator => { self.ask(Ask::Toggle { chunk, id }); self.cue(if p.what == Works::Doorway { if p.on { Cue::DoorShut } else { Cue::DoorOpen } } else { Cue::Click }) }
            Works::Bench => self.opens(Page::Bench),
            Works::Cot => self.rest(),
            Works::Chest => self.opens(Page::Chest(Keep::Chest(chunk, id))),
            Works::Guitar => self.begin(Doing::Tune),
            Works::Radio => self.opens(Page::Quests(p.at)),
            Works::Planter => {
                let ripe = p.heaps.iter().filter(|h| h.what == Stuff::Shroom).map(|h| h.many).sum::<u16>();
                if ripe == 0 { self.toast("NOTHING IS RIPE. COME BACK ONCE THE BLACK HAS GONE BY.") } else { self.ask(Ask::Fetch { chest: Keep::Chest(chunk, id), heap: Some(heap(Stuff::Shroom, ripe)), item: None }); self.learn(Skill::Cooking, 3.0) }
            }
            _ => {}
        }
    }

    // ---- A steady hand ----

    pub fn begin(&mut self, job: Doing) {
        // Nobody works for nothing: what stands in the way is said before, and not after.
        let price = match job { Doing::Fix(_, part) => Some(fix_price(usize::from(part))), Doing::Mend(_) => Some(MENDS_WITH), _ => None };
        if let Some(why) = self.is_whole_already(job) { self.toast(why); self.cue(Cue::Deny); return }
        if let Some(p) = price && !self.affords(&[p]) { self.lack_beside(&[p]); return }
        let h = &self.hero;
        let (skill, need, allowed, room) = match job {
            Doing::Lock(c, _) => (h.skill(Skill::Scavenging), 3 + self.places.made.get(&c).map_or(0, |k| k.level / 6).min(2), 3, 0.15 * (1.0 + h.perk(Perk::Locksmith))),
            Doing::Fix(..) => (h.skill(Skill::Engines), 3, 9, 0.17),
            Doing::Make(_) => (h.skill(Skill::Craft), 2, 9, 0.16),
            Doing::Mend(_) => (h.skill(Skill::Craft), 3, 9, 0.18),
            Doing::Tune => (6.0, 8, 9, 0.2),
            Doing::Fish(_) => (h.skill(Skill::Scavenging), 3, 3, 0.19),
            Doing::Dig(_) => (h.skill(Skill::Scavenging), 4, 9, 0.24),
            Doing::Darts(_) => (3.0, 3, 9, 0.16),
            Doing::Pool(_) => (3.0, 1, 3, 0.14),
        };
        let room = (room * (1.0 + 0.03 * skill)).min(0.42);
        let thing = if let Doing::Mend(s) = job { self.worn(s).map(Item::tag) } else { None };
        let mut t = Task { job, thing, needle: 0.0, way: 1.0, pace: 0.85, spot: 0.5, room, hits: 0, need, misses: 0, allowed, since: 9.0, good: false };
        t.spot = self.rng.range(0.25, 0.8);
        self.hero.vel = Vec3::ZERO;
        self.task = Some(t);
        self.cue(Cue::Click);
    }

    /// Why there is nothing to mend there, if there is not.
    fn is_whole_already(&self, job: Doing) -> Option<&'static str> {
        match job {
            Doing::Fix(car, part) => match self.cars.iter().find(|c| c.id == car) { None => Some("IT IS NOT HERE ANY MORE"), Some(c) => c.parts.get(usize::from(part)).is_none_or(|p| *p >= AS_NEW).then_some("NOTHING IS WRONG WITH THAT") },
            Doing::Mend(s) => match self.worn(s) { None => Some("IT IS NOT HERE ANY MORE"), Some(i) => (i.wear() <= 1.0 - AS_NEW).then_some("IT IS AS GOOD AS NEW") },
            _ => None,
        }
    }
    /// Where that thing is now: in its place, or somewhere else on them.
    fn slot_of(&self, was: Slot, tag: u64) -> Option<Slot> {
        let is = |s: &Slot| self.worn(*s).is_some_and(|i| i.tag() == tag);
        [was, Slot::Gun(0), Slot::Gun(1), Slot::Blade, Slot::Plate].into_iter().chain((0..self.hero.life.bag.items.len()).map(Slot::Bag)).find(is)
    }

    fn task_step(&mut self, input: &Input, dt: f32) {
        let Some(mut t) = self.task.take() else { return };
        // Stepping away ends it, and so does being hit.
        if input.dodge || input.go.length() > 0.7 || self.hero.since_hurt < 0.1 || self.hero.down.is_some() {
            if t.job == Doing::Tune && t.hits > 2 { self.done(t) }
            return;
        }
        t.since += dt;
        t.needle += t.way * t.pace * dt;
        if t.needle > 1.0 { t.needle = 2.0 - t.needle; t.way = -1.0 }
        if t.needle < 0.0 { t.needle = -t.needle; t.way = 1.0 }
        if input.tap || input.fire || input.jump {
            self.hero.asked = [9.0; 5];
            t.good = (t.needle - t.spot).abs() < t.room / 2.0;
            t.since = 0.0;
            if t.good {
                t.hits += 1;
                t.pace *= 1.07;
                self.cue(match t.job { Doing::Tune => Cue::Pluck, Doing::Lock(..) => Cue::Click, Doing::Fix(..) => Cue::Rack, Doing::Fish(_) => Cue::Reel, Doing::Dig(_) => Cue::Dig, Doing::Darts(_) => Cue::Thunk, Doing::Pool(_) => Cue::Ding, _ => Cue::Hammer });
                if t.job == Doing::Tune { self.make_noise(20.0) }
            } else {
                t.misses += 1;
                self.cue(Cue::Miss);
                self.make_noise(10.0);
            }
            t.spot = self.rng.range(0.15, 0.85);
        }
        if t.hits >= t.need { self.done(t); return }
        if t.misses >= t.allowed {
            self.toast(if matches!(t.job, Doing::Fish(_)) { "IT LET GO" } else if matches!(t.job, Doing::Lock(..)) { "THE PICK SNAPPED. EVERYTHING HEARD THAT." } else { "NOT TODAY" });
            self.make_noise(30.0);
            self.cue(Cue::Locked);
            return;
        }
        self.task = Some(t);
    }

    fn done(&mut self, t: Task) {
        // How well it went, from 0 to 1.
        let well = f32::from(t.hits) / f32::from(t.hits + t.misses).max(1.0);
        match t.job {
            Doing::Lock(c, n) => { self.learn(Skill::Scavenging, 16.0); self.search(c, n) }
            Doing::Fix(car, part) => {
                let cost = fix_price(usize::from(part));
                if let Some(why) = self.is_whole_already(t.job) { self.toast(why); self.cue(Cue::Deny); return }
                if !self.pay(&[cost]) { self.lack_beside(&[cost]); return }
                self.learn(Skill::Engines, 18.0);
                let by = (0.3 + 0.03 * self.hero.skill(Skill::Engines)) * (0.7 + 0.5 * well);
                self.ask(Ask::Fix { car, part, by });
                self.cue(Cue::Good);
            }
            Doing::Make(n) => self.make_it(n, well),
            Doing::Mend(slot) => {
                let Some(slot) = t.thing.and_then(|tag| self.slot_of(slot, tag)) else { self.toast("IT IS NOT HERE ANY MORE"); self.cue(Cue::Deny); return };
                if !self.pay(&[MENDS_WITH]) { self.lack_beside(&[MENDS_WITH]); return }
                let by = 0.35 + 0.35 * well + 0.02 * self.hero.skill(Skill::Craft);
                if let Some(w) = self.worn_mut(slot).and_then(Item::wear_mut) { *w = (*w - by).max(0.0) }
                self.learn(Skill::Craft, 9.0);
                self.cue(Cue::Good);
                self.hero.dress();
            }
            Doing::Tune => {
                let good = f32::from(t.hits) / 8.0;
                let longer = self.hero.perk(Perk::Anthem) > 0.0;
                self.ask(Ask::Tune { good, longer });
                self.grow(8.0 * good);
            }
            Doing::Fish(_) | Doing::Dig(_) => self.pastime_done(t.job, well),
            Doing::Darts(s) | Doing::Pool(s) => self.scored(s, well),
        }
    }

    // ---- The bench and the fire ----

    /// Why something cannot be made, if it cannot.
    pub fn cannot_make(&self, n: usize) -> Option<String> {
        let r = &RECIPES[n];
        if self.hero.skill(r.skill) < f32::from(r.level) { return Some(format!("NEEDS {} {}", r.skill.name(), r.level)) }
        let (bench, fire) = self.near_work();
        if (r.place == Place::Bench && !bench) || (r.place == Place::Fire && !fire) { return Some(if r.place == Place::Bench { "AT A BENCH" } else { "OVER A FIRE" }.into()) }
        (!self.affords(r.takes)).then(|| "NOT ENOUGH FOR IT".into())
    }

    /// There is a bench near, and a fire.
    pub fn near_work(&self) -> (bool, bool) {
        let at = self.hero.at;
        let mut out = (false, false);
        for (c, k) in self.places.made.iter().filter(|(c, _)| (c.as_vec2() * 64.0 + 32.0).distance(xz(at)) < 60.0) {
            for (s, p) in &k.stations { if p.distance(at) < 4.0 { match s { Station::Bench => out.0 = true, Station::Fire | Station::Stove => out.1 = true, _ => {} } } }
            for p in self.places.changed.get(c).iter().flat_map(|k| &k.placed) { if p.at.distance(at) < 4.0 { match p.what { Works::Bench => out.0 = true, Works::Fire if p.on => out.1 = true, _ => {} } } }
        }
        out
    }

    fn make_it(&mut self, n: usize, well: f32) {
        if let Some(why) = self.cannot_make(n) { self.toast(why); self.cue(Cue::Deny); return }
        let r = &RECIPES[n];
        self.pay(r.takes);
        let skill = self.hero.skill(r.skill);
        let level = self.hero.life.level.max(1);
        let luck = 1.0 + 0.22 * skill + 1.4 * well;
        match r.gives {
            Made::Heap(h) => {
                // A steady hand gets more out of the same.
                let more = 1.0 + if h.many > 1 { 0.02 * skill + if well > 0.95 { 0.2 } else { 0.0 } } else { 0.0 };
                let extra = u16::from(h.many == 1 && well > 0.95 && self.rng.chance(0.12 + 0.02 * skill));
                self.got(Loot::Heap(heap(h.what, (f32::from(h.many) * more) as u16 + extra)), Came::Made);
            }
            Made::Gun => { let mut rng = self.rng.fork(); let s = GunSeed::roll(&mut rng, level, luck); self.got(Loot::Item(Item::gun(s)), Came::Made) }
            Made::Fit => {
                // One that goes on something they have, if there is such a one.
                let mut rng = self.rng.fork();
                let mut fit = Fit::roll(&mut rng, luck);
                for _ in 0..FIT_TRIES { if self.gun_for(fit).is_some() { break } fit = Fit::roll(&mut rng, luck) }
                self.got(Loot::Item(Item::Fit { fit, id: rng.next_u64() as u32 }), Came::Made);
            }
            Made::Blade => { let mut rng = self.rng.fork(); let t = thing(&mut rng, level, luck, Rare::Plain, Some(1)); self.got(Loot::Item(t), Came::Made) }
            Made::Plate => { let mut rng = self.rng.fork(); let t = thing(&mut rng, level, luck, Rare::Plain, Some(2)); self.got(Loot::Item(t), Came::Made) }
        }
        let cost: u16 = r.takes.iter().map(|h| h.many).sum();
        self.learn(r.skill, 7.0 + f32::from(cost) * 1.2);
        self.cue(if r.place == Place::Fire { Cue::Sizzle } else { Cue::Craft });
    }

    // ---- What is worn and carried ----

    pub fn worn(&self, s: Slot) -> Option<&Item> {
        let l = &self.hero.life;
        match s { Slot::Gun(n) => l.guns.get(usize::from(n))?.as_ref(), Slot::Blade => Some(&l.blade), Slot::Plate => l.plate.as_ref(), Slot::Core => l.core.as_ref(), Slot::Bag(n) => l.bag.items.get(n) }
    }
    pub(super) fn worn_mut(&mut self, s: Slot) -> Option<&mut Item> {
        let l = &mut self.hero.life;
        match s { Slot::Gun(n) => l.guns.get_mut(usize::from(n))?.as_mut(), Slot::Blade => Some(&mut l.blade), Slot::Plate => l.plate.as_mut(), Slot::Core => l.core.as_mut(), Slot::Bag(n) => l.bag.items.get_mut(n) }
    }

    /// Puts something from the bag where it belongs. What was there goes into the bag.
    pub fn wear(&mut self, n: usize, hand: u8) {
        let l = &mut self.hero.life;
        if n >= l.bag.items.len() { return }
        // A part is hung on the gun it goes on.
        if let Item::Fit { fit, .. } = l.bag.items[n] {
            if let Some(s) = self.gun_for(fit) { self.hang(s, n); } else { self.toast("IT GOES ON NEITHER OF YOUR GUNS"); self.cue(Cue::Deny) }
            return;
        }
        let i = l.bag.items.remove(n);
        // A blow is struck with what it was begun with, or not at all.
        if matches!(i, Item::Gun { .. } | Item::Blade { .. }) && matches!(self.hero.now, Do::Strike { .. }) { self.hero.begin(Do::Stand) }
        let l = &mut self.hero.life;
        let old = match i {
            Item::Gun { .. } => l.guns[usize::from(hand.min(1))].replace(i),
            Item::Blade { .. } => Some(std::mem::replace(&mut l.blade, i)),
            Item::Plate { .. } => l.plate.replace(i),
            Item::Core { .. } => l.core.replace(i),
            Item::Fit { .. } => None,
        };
        if let Some(o) = old { l.bag.items.insert(n.min(l.bag.items.len()), o) }
        if matches!(i, Item::Gun { .. }) { l.hand = Hand::Gun(hand.min(1)); self.hero.arms.other_gun() }
        self.hero.dress();
        self.cue(Cue::Swap);
    }

    /// Takes something out of the bag.
    pub fn take_out(&mut self, n: usize) -> Option<Item> {
        let b = &mut self.hero.life.bag;
        (n < b.items.len()).then(|| b.items.remove(n))
    }
    /// Throws something down for somebody else to pick up.
    pub fn toss(&mut self, n: usize) {
        let Some(item) = self.take_out(n) else { return };
        let vel = self.hero.dir() * 4.0 + Vec3::Y * 2.0;
        let at = self.before_a_wall(self.hero.eye() + self.hero.dir() * 0.4);
        self.ask(Ask::Toss { at, vel, item });
        self.cue(Cue::Whoosh);
    }
    /// The same for part of a heap.
    pub fn toss_heap(&mut self, what: Stuff, many: u16) {
        let many = many.min(self.hero.life.bag.has(what));
        if many == 0 { self.cue(Cue::Deny); return }
        self.hero.life.bag.pay(&[heap(what, many)]);
        let at = self.hero.eye() + self.hero.dir() * 2.6;
        let at = self.before_a_wall(at);
        self.ask(Ask::Leave { at, heaps: vec![heap(what, many)] });
        self.cue(Cue::Whoosh);
    }
    /// Takes something apart.
    pub fn scrap(&mut self, n: usize) {
        if self.is_to_stay(n) { return }
        // What hangs on a gun is worth keeping, and so are the rounds in it.
        self.strip(Slot::Bag(n));
        let Some(item) = self.take_out(n) else { return };
        let more = 1.0 + 0.5 * self.hero.perk(Perk::Tinkerer);
        let mut left: Vec<Heap> = item.scrap().into_iter().map(|h| heap(h.what, (f32::from(h.many) * more) as u16)).collect();
        if let Item::Gun { seed, loaded, .. } = item { left.push(heap(seed.build().ammo, loaded)) }
        self.pockets(&left);
        self.learn(Skill::Craft, 6.0);
        self.cue(Cue::Break);
    }
    /// Whether that is marked to be kept, which is said.
    fn is_to_stay(&mut self, n: usize) -> bool {
        let b = &self.hero.life.bag;
        let stays = b.items.get(n).is_some_and(|i| b.is_kept(i));
        if stays { self.toast("YOU MARKED THAT TO KEEP"); self.cue(Cue::Deny) }
        stays
    }
    /// Learns one of the perks, if there is a point to spend.
    pub fn choose_perk(&mut self, p: Perk) -> bool {
        let l = &mut self.hero.life;
        if l.points == 0 || l.perks.contains(&p) { self.cue(Cue::Deny); return false }
        l.points -= 1;
        l.perks.push(p);
        self.cue(Cue::Perk);
        true
    }

    // ---- People ----

    fn talk(&mut self, chunk: IVec2, n: u16) {
        let Some(p) = self.places.made.get(&chunk).and_then(|k| k.people.get(usize::from(n))).cloned() else { return };
        let say = (self.steps / 90 + u64::from(p.seed)) as usize % CHATTER.len();
        self.news.push(News::Speech { at: p.at + Vec3::Y * 2.1, words: CHATTER[say].into() });
        match p.job {
            Job::Trader | Job::Cook => self.opens(Page::Shop { chunk, person: n }),
            Job::Mechanic => {
                let at = p.at;
                let car = self.cars.iter().filter(|c| c.at.distance(at) < 45.0).min_by(|a, b| a.at.distance(at).total_cmp(&b.at.distance(at))).map(|c| c.id);
                if let Some(c) = car { self.opens(Page::Car(c)) } else { self.toast("BRING ME SOMETHING WITH WHEELS") }
            }
            Job::Teacher => self.opens(Page::Teacher),
            Job::Keeper => self.opens(Page::Quests(p.at)),
            Job::Friend => {
                let friends = self.foes.iter().filter(|f| f.side == Side::Friend).count();
                if friends >= super::fair::FRIENDS { self.toast("YOU HAVE ALL THE COMPANY YOU CAN LOOK AFTER"); return }
                let cost = [heap(Stuff::Token, HIRE)];
                if !self.hero.life.bag.pay(&cost) { self.lack(&cost); return }
                self.ask(Ask::Hire { at: p.at, name: p.name });
            }
            Job::Resident => {}
        }
    }

    /// What a trader has today: things, parts for guns, and heaps, each with what it costs.
    pub fn stock(&self, chunk: IVec2, person: u16) -> Vec<(Loot, u32)> {
        let Some(k) = self.places.made.get(&chunk) else { return Vec::new() };
        let Some(p) = k.people.get(usize::from(person)) else { return Vec::new() };
        let mut rng = Rng::new(chunk_seed(u64::from(p.seed) ^ u64::from(self.day()) << 20, chunk));
        let level = level_at(xz(p.at)).max(self.hero.life.level.saturating_sub(1)).max(1);
        let heaps: &[(Stuff, u16)] = if p.job == Job::Cook { &[(Stuff::Stew, 1), (Stuff::Cocoa, 1), (Stuff::Bread, 1), (Stuff::Skewer, 1), (Stuff::Tin, 2), (Stuff::Grain, 3)] } else { &[(Stuff::Light, 30), (Stuff::Heavy, 20), (Stuff::Shell, 10), (Stuff::Cell, 24), (Stuff::Patch, 1), (Stuff::Wood, 10), (Stuff::Fuel, 5), (Stuff::Parts, 2), (Stuff::Flare, 2), (Stuff::Battery, 1)] };
        let mut out: Vec<(Loot, u32)> = heaps.iter().map(|(s, n)| (Loot::Heap(heap(*s, *n)), (s.facts().worth * u32::from(*n) * 3).div_ceil(2))).collect();
        if p.job != Job::Cook {
            for i in 0..THINGS {
                let t = thing(&mut rng, level, 1.6 + 0.2 * f32::from(self.fire_step()), if i == 0 { Rare::Fine } else { Rare::Plain }, match i { 0..=3 => Some(0), 4 => Some(1), 5 => Some(2), _ => Some(4) });
                let sold = self.bought.get(&(chunk.x, chunk.y, person * 16 + i)) == Some(&self.day());
                if !sold { out.push((Loot::Item(t), (t.worth() * 3).min(ASKS_MOST))) }
            }
        }
        out
    }

    pub fn buy(&mut self, chunk: IVec2, person: u16, n: usize) {
        let stock = self.stock(chunk, person);
        let Some((l, cost)) = stock.get(n).copied() else { return };
        // Before anything is paid: it would only lie on the floor.
        let bag = &self.hero.life.bag;
        let full = match l { Loot::Item(_) => bag.is_full().then(|| BAG_FULL.into()), Loot::Heap(h) => (bag.room(h.what) < h.many).then(|| format!("YOU CANNOT CARRY MORE {}", h.what.name())) };
        if let Some(why) = full { self.toast(why); self.cue(Cue::Deny); return }
        let cost = [heap(Stuff::Token, cost.min(ASKS_MOST) as u16)];
        if !self.hero.life.bag.pay(&cost) { self.lack(&cost); return }
        if let Loot::Item(_) = l {
            // Which of them it was: the same list, with what is gone left in.
            let day = self.day();
            let heaps = stock.iter().filter(|s| matches!(s.0, Loot::Heap(_))).count();
            let mut left = n - heaps;
            for i in 0..THINGS {
                let key = (chunk.x, chunk.y, person * 16 + i);
                if self.bought.get(&key) == Some(&day) { continue }
                if left == 0 { self.bought.insert(key, day); break }
                left -= 1;
            }
        }
        self.cue(Cue::Coin);
        self.got(l, Came::Made);
    }
    /// Sells a thing, and says whether it did.
    pub fn sell(&mut self, n: usize) -> bool {
        let Some(pays) = self.hero.life.bag.items.get(n).map(item_fetches) else { return false };
        if self.is_to_stay(n) || !self.can_take_pay(pays) { return false }
        self.hero.life.bag.items.remove(n);
        self.hero.life.bag.put(heap(Stuff::Token, pays));
        self.cue(Cue::Coin);
        true
    }
    /// Nobody sells anything for tokens they cannot carry.
    fn can_take_pay(&mut self, pays: u16) -> bool {
        let can = self.hero.life.bag.room(Stuff::Token) >= pays;
        if !can { self.toast("YOU CANNOT CARRY MORE TOKENS"); self.cue(Cue::Deny) }
        can
    }
    pub fn sell_heap(&mut self, what: Stuff, many: u16) {
        let many = many.min(self.hero.life.bag.has(what));
        if many == 0 || what == Stuff::Token { self.cue(Cue::Deny); return }
        let pays = heap_fetches(what, many);
        if pays == 0 { self.toast(if what.facts().worth == 0 { "NOBODY HERE WOULD TOUCH IT" } else { "NOT WORTH A TOKEN. BRING MORE OF IT." }); self.cue(Cue::Deny); return }
        if !self.can_take_pay(pays) { return }
        self.hero.life.bag.pay(&[heap(what, many)]);
        self.hero.life.bag.put(heap(Stuff::Token, pays));
        self.cue(Cue::Coin);
    }
    /// What a lesson costs today, if there is still one to be had.
    pub fn lesson(&self) -> Option<u16> {
        (self.taught != self.day() + 1).then(|| 30 + 10 * u16::from(self.hero.life.level))
    }
    pub fn take_lesson(&mut self, s: Skill) {
        let Some(cost) = self.lesson() else { self.toast("ENOUGH FOR ONE DAY"); self.cue(Cue::Deny); return };
        if self.hero.life.skills[s as usize].0 >= crate::data::skills::SKILL_MOST { self.toast("THERE IS NOTHING LEFT TO TEACH YOU ABOUT THAT"); self.cue(Cue::Deny); return }
        if !self.hero.life.bag.pay(&[heap(Stuff::Token, cost)]) { self.lack(&[heap(Stuff::Token, cost)]); return }
        self.taught = self.day() + 1;
        let by = crate::data::skills::skill_next(self.hero.life.skills[s as usize].0) * 0.8;
        self.learn(s, by);
        self.cue(Cue::Good);
    }
    /// What the mechanic wants for all of it.
    pub fn service_price(&self, car: u32) -> Option<u16> {
        let c = self.cars.iter().find(|c| c.id == car)?;
        let near = self.places.made.values().flat_map(|k| &k.people).any(|p| p.job == Job::Mechanic && p.at.distance(c.at) < 45.0);
        near.then(|| (20.0 + c.parts.iter().map(|p| (1.0 - p) * 45.0).sum::<f32>() + (c.kind.facts().tank - c.fuel)) as u16)
    }
    pub fn service(&mut self, car: u32) {
        let Some(cost) = self.service_price(car) else { return };
        if self.cars.iter().any(|c| c.id == car && c.parts.iter().all(|p| *p >= AS_NEW) && c.kind.facts().tank - c.fuel < TANK_FULL) { self.toast("NOTHING IS WRONG WITH IT"); self.cue(Cue::Deny); return }
        if !self.hero.life.bag.pay(&[heap(Stuff::Token, cost)]) { self.lack(&[heap(Stuff::Token, cost)]); return }
        self.ask(Ask::Service { car });
        self.cue(Cue::Good);
    }
    pub fn refuel(&mut self, car: u32) {
        let Some(room) = self.cars.iter().find(|c| c.id == car).map(|c| c.kind.facts().tank - c.fuel) else { return };
        if room < TANK_FULL { self.toast("THE TANK IS FULL"); self.cue(Cue::Deny); return }
        let have = self.hero.life.bag.has(Stuff::Fuel).min(POURS).min((room - TANK_FULL).ceil() as u16);
        if have == 0 { self.lack(&[heap(Stuff::Fuel, 1)]); return }
        self.hero.life.bag.pay(&[heap(Stuff::Fuel, have)]);
        self.ask(Ask::Refuel { car, litres: f32::from(have) });
        self.cue(Cue::Splash);
    }

    /// Mends a part. Whoever was too late has what it took back.
    pub(super) fn fixed(&mut self, who: Who, car: u32, part: u8, by: f32) {
        let part = usize::from(part);
        let broken = self.cars.iter_mut().find(|c| c.id == car).and_then(|c| { c.used = true; c.parts.get_mut(part) }).filter(|p| **p < 1.0);
        if let Some(p) = broken { *p = (*p + by).min(1.0) } else { self.tell_one(who, Tell::Refund(vec![fix_price(part)])) }
        self.show_car(car);
    }
    /// Fills it up. Cans that are not needed any more go back unopened.
    pub(super) fn filled(&mut self, who: Who, car: u32, litres: f32) {
        let mut left = litres;
        if let Some(c) = self.cars.iter_mut().find(|c| c.id == car) {
            c.used = true;
            let goes_in = litres.min(c.kind.facts().tank - c.fuel).max(0.0);
            c.fuel += goes_in;
            left -= goes_in;
        }
        if left >= 1.0 { self.tell_one(who, Tell::Refund(vec![heap(Stuff::Fuel, left as u16)])) }
        self.show_car(car);
    }

    // ---- Doors, boards and what is put up. On the machine that keeps the world ----

    pub(super) fn swing_gate(&mut self, c: IVec2, n: u16) {
        let mut s = self.places.shut(c, n);
        if s.broken || s.boards > 0 { return }
        s.open = !s.open;
        let at = super::path::gate_at(&self.places, c, n).unwrap_or(self.hero.at);
        self.change(c, |k| { k.gates.insert(n, s); });
        self.tell(Tell::Cue { cue: if s.open { Cue::DoorOpen } else { Cue::DoorShut }, at });
    }
    pub(super) fn board(&mut self, who: Who, c: IVec2, n: u16, health: f32) {
        let mut s = self.places.shut(c, n);
        let Some(g) = self.places.made.get(&c).map(|k| k.gates[usize::from(n)]) else { return };
        if s.boards >= BOARDS { self.tell_one(who, Tell::Refund(vec![board_price(!g.door)])); return }
        // What was outermost until now is kept for when it is that again.
        if s.boards > 0 {
            let below = self.boarded.entry((c.x, c.y, n)).or_default();
            below.resize(usize::from(s.boards) - 1, BOARD_HEALTH);
            below.push(s.health);
        }
        s.boards += 1;
        s.open = false;
        s.health = health.clamp(1.0, BOARD_HEALTH * 6.0);
        self.change(c, |k| { k.gates.insert(n, s); });
        self.tell(Tell::Cue { cue: Cue::Hammer, at: g.mid });
        self.did_deed(super::pastime::Deed::Board, 1);
    }
    /// How much the board holds that is outermost now, when so many are left.
    fn board_below(&mut self, c: IVec2, n: u16, left: u8) -> f32 {
        let Some(below) = self.boarded.get_mut(&(c.x, c.y, n)) else { return BOARD_HEALTH };
        below.truncate(usize::from(left));
        let holds = if below.len() == usize::from(left) { below.pop() } else { None };
        if below.is_empty() { self.boarded.remove(&(c.x, c.y, n)); }
        holds.unwrap_or(BOARD_HEALTH)
    }
    pub(super) fn unboard(&mut self, who: Who, c: IVec2, n: u16) {
        let mut s = self.places.shut(c, n);
        let Some(g) = self.places.made.get(&c).map(|k| k.gates[usize::from(n)]) else { return };
        if s.boards == 0 { return }
        s.boards -= 1;
        s.health = self.board_below(c, n, s.boards);
        self.change(c, |k| { k.gates.insert(n, s); });
        self.tell(Tell::Cue { cue: Cue::WoodBreak, at: g.mid });
        self.tell_one(who, Tell::Refund(vec![heap(Stuff::Wood, 1)]));
    }
    /// Somebody beats on it.
    pub(super) fn batter(&mut self, c: IVec2, n: u16, harm: f32, ours: bool) {
        let mut s = self.places.shut(c, n);
        let Some(g) = self.places.made.get(&c).and_then(|k| k.gates.get(usize::from(n))).copied() else { return };
        if !s.shut() || !harm.is_finite() { return }
        s.health -= harm;
        let mut cue = Cue::WoodHit;
        if s.health <= 0.0 {
            if s.boards > 0 { s.boards -= 1; s.health = if s.boards > 0 { self.board_below(c, n, s.boards) } else { 20.0 }; cue = Cue::WoodBreak; if s.boards == 0 && !g.door { s.broken = true } } else { s.broken = true; s.health = 0.0; cue = if g.door { Cue::WoodBreak } else { Cue::Glass } }
        } else if !g.door && s.boards == 0 { cue = Cue::Glass }
        self.change(c, |k| { k.gates.insert(n, s); });
        self.tell(Tell::Cue { cue, at: g.mid });
        if ours { self.heard(g.mid, 16.0) }
    }

    /// Where something would stand: in front, on a grid of its own, and whether there is room.
    pub fn would_stand(&self, what: Works, turn: u8) -> (Vec3, bool) {
        let h = &self.hero;
        let f = what.facts();
        let ahead = super::body::flat(h.yaw) * (1.7 + f.half[2].max(f.half[0]) * 0.6);
        let to = h.eye() + Vec3::new(ahead.x, 0.0, ahead.y);
        let grid = |v: f32, s: f32| (v / s).round() * s;
        let structural = matches!(what, Works::Wall | Works::Doorway | Works::Window | Works::Floor | Works::Steps | Works::Roof);
        let mut at = if structural {
            // Walls stand on the edges of squares of two metres, floors in the middle of them.
            let edge = matches!(what, Works::Wall | Works::Doorway | Works::Window);
            let (ox, oz) = if edge { if turn.is_multiple_of(2) { (0.0, 1.0) } else { (1.0, 0.0) } } else { (0.0, 0.0) };
            Vec3::new(grid(to.x - ox, 2.0) + ox, 0.0, grid(to.z - oz, 2.0) + oz)
        } else { Vec3::new(grid(to.x, 0.25), 0.0, grid(to.z, 0.25)) };
        let floor = self.places.support(Vec3::new(at.x, h.at.y + 0.5, at.z), 0.3, 0.9);
        at.y = match what {
            Works::Roof | Works::Floor if h.pitch > 0.12 => h.at.y + 2.8 + 2.0 * f.half[1],
            Works::Floor => floor + 0.12,
            _ => floor,
        };
        let taken = self.places.changed.values().flat_map(|k| &k.placed).filter(|p| p.at.distance(at) < 3.0).any(|p| same_place(p, what, at, turn) || (!structural && !matches!(p.what, Works::Floor | Works::Roof | Works::Rug) && p.at.distance(at) < 0.6));
        let half = if turn.is_multiple_of(2) { (f.half[0], f.half[2]) } else { (f.half[2], f.half[0]) };
        let (dx, dz) = (h.at.x - at.x, h.at.z - at.z);
        let on_me = f.solid && dx.abs() < half.0 + 0.3 && dz.abs() < half.1 + 0.3 && !matches!(what, Works::Floor | Works::Roof);
        // Nor on somebody else, nor through a car.
        let stands_up = f.solid && !matches!(what, Works::Floor | Works::Roof);
        let over = |p: Vec3, wide: f32, high: f32| stands_up && (p.x - at.x).abs() < half.0 + wide && (p.z - at.z).abs() < half.1 + wide && p.y < at.y + 2.0 * f.half[1] && p.y + high > at.y + STEPS_OVER;
        let on_them = self.mates.iter().any(|m| over(m.at, BODY_WIDE, BODY_HIGH)) || self.places.at(at).is_some_and(|k| k.people.iter().any(|p| over(p.at, BODY_WIDE, BODY_HIGH)));
        let on_car = stands_up && self.cars.iter().any(|c| {
            let (to, c_half) = (at + Vec3::Y * f.half[1] - c.at, c.half());
            // How far it is from the middle of the car, along it and across.
            let (ahead, d) = (super::body::flat(c.yaw), xz(to));
            let (along, across) = (d.dot(ahead).abs(), d.dot(glam::Vec2::new(-ahead.y, ahead.x)).abs());
            let reach = |way: glam::Vec2| way.x.abs() * half.0 + way.y.abs() * half.1;
            along < c_half.z + reach(ahead) && across < c_half.x + reach(glam::Vec2::new(-ahead.y, ahead.x)) && to.y.abs() < c_half.y * 2.0 + f.half[1]
        });
        // What is put down by hand is put where one can reach, and not behind a wall.
        let eye = h.eye();
        let in_reach = structural || [STEPS_OVER, 2.0 * f.half[1]].iter().any(|y| self.places.sees(eye, at + Vec3::Y * y.max(STEPS_OVER)));
        let room = structural || self.places.blocked(at + Vec3::Y * 0.35, half.0.min(half.1).min(0.4), 0.5).is_none();
        (at, !taken && !on_me && !on_them && !on_car && in_reach && room && (at.y - h.at.y).abs() < 3.4)
    }

    /// Puts it up.
    pub fn put_up(&mut self, what: Works, turn: u8) -> bool {
        let (at, room) = self.would_stand(what, turn);
        if self.hero.down.is_some() || self.hero.seat.is_some() { self.toast(if self.hero.seat.is_some() { "GET OUT FIRST" } else { "NOT WHILE YOU ARE DOWN" }); self.cue(Cue::Deny); return false }
        if !room { self.toast("NO ROOM FOR IT THERE"); self.cue(Cue::Deny); return false }
        if !self.pay(what.facts().takes) { self.lack_beside(what.facts().takes); return false }
        self.ask(Ask::Place { what, at, turn });
        self.learn(Skill::Homes, 5.0 + what.facts().takes.iter().map(|h| f32::from(h.many)).sum::<f32>() * 0.6);
        true
    }

    pub(super) fn place(&mut self, who: Who, what: Works, at: Vec3, turn: u8) {
        let c = chunk_of(at);
        let f = what.facts();
        let full = self.places.changed.get(&c).is_some_and(|k| k.placed.len() >= 400);
        // Two can put up the same in the same place at the same moment: one of them has it back.
        let there = self.places.changed.get(&c).is_some_and(|k| k.placed.iter().any(|p| same_place(p, what, at, turn)));
        if full || there || !at.is_finite() {
            self.tell_one(who, Tell::Refund(f.takes.to_vec()));
            self.tell_one(who, Tell::Toast(if there { "IT STANDS THERE ALREADY. YOU HAVE YOURS BACK." } else { "TOO MUCH STANDS HERE. YOU HAVE IT BACK." }.into()));
            return;
        }
        let id = self.new_id();
        let on = matches!(what, Works::Fire | Works::Lamp);
        self.change(c, |k| k.placed.push(Placed { id, what, at, turn: turn % 4, health: f.health, on, heaps: Vec::new(), items: Vec::new() }));
        self.tell(Tell::Cue { cue: Cue::Hammer, at });
    }
    pub(super) fn take_down(&mut self, who: Who, c: IVec2, id: u32) {
        let Some(p) = self.places.changed.get(&c).and_then(|k| k.placed.iter().find(|p| p.id == id)).cloned() else { return };
        self.change(c, |k| k.placed.retain(|p| p.id != id));
        self.tell_one(who, Tell::Refund(p.what.facts().takes.iter().map(|h| heap(h.what, h.many * 3 / 4)).filter(|h| h.many > 0).collect()));
        self.spill(&p);
    }
    fn spill(&mut self, p: &Placed) {
        for h in &p.heaps { self.throw_back(Loot::Heap(*h), p.at + Vec3::Y * 0.5, 1.0) }
        for i in &p.items { self.throw_back(Loot::Item(*i), p.at + Vec3::Y * 0.5, 1.0) }
    }
    pub(super) fn damage(&mut self, c: IVec2, id: u32, harm: f32) {
        let Some(p) = self.places.changed.get(&c).and_then(|k| k.placed.iter().find(|p| p.id == id)).cloned() else { return };
        if harm <= 0.0 || !harm.is_finite() { return }
        let gone = p.health <= harm;
        self.change(c, |k| if gone { k.placed.retain(|p| p.id != id) } else if let Some(p) = k.placed.iter_mut().find(|p| p.id == id) { p.health -= harm });
        self.tell(Tell::Cue { cue: if gone { Cue::WoodBreak } else { Cue::WoodHit }, at: p.at });
        if gone { self.spill(&p) }
    }

    /// Turrets shoot, spikes bite, engines drink.
    pub(super) fn works_step(&mut self, _dt: f32) {
        if !self.steps.is_multiple_of(24) { return }
        let near: Vec<IVec2> = self.places.changed.iter().filter(|(c, k)| !k.placed.is_empty() && self.everybody().any(|p| xz(p).distance(c.as_vec2() * 64.0 + 32.0) < 110.0)).map(|(c, _)| *c).collect();
        for c in near {
            let placed = self.places.changed[&c].placed.clone();
            for p in &placed {
                match p.what {
                    Works::Spikes => {
                        let hit: Vec<u32> = self.foes.iter().filter(|f| f.alive() && f.wild() && f.kind.aloft() == 0.0 && (f.at - p.at).abs().cmplt(Vec3::new(1.1, 0.8, 1.1)).all()).map(|f| f.id).collect();
                        for id in &hit { self.hits_foe(0, *id, 26.0 * super::foe::Foe::strength(self.party_level()).powf(1.4)) }
                        if !hit.is_empty() { self.damage(c, p.id, 4.0 * hit.len() as f32) }
                    }
                    Works::Turret => {
                        let from = p.at + Vec3::Y * 1.15;
                        let Some((id, at)) = self.foes.iter().filter(|f| f.alive() && f.wild() && f.awake() && f.at.distance(p.at) < 19.0).filter(|f| self.places.sees(from + (f.middle() - from).normalize_or_zero() * 0.6, f.middle())).min_by(|a, b| a.at.distance(p.at).total_cmp(&b.at.distance(p.at))).map(|f| (f.id, f.middle())) else { continue };
                        let Some((c, chest)) = self.fed_from(p.at) else { continue };
                        // One in four is written down: the chunk is told about each time.
                        if self.rng.chance(0.25) { self.change(c, |k| if let Some(h) = k.placed.iter_mut().find(|k| k.id == chest).and_then(|k| k.heaps.iter_mut().find(|h| h.what == Stuff::Light)) { h.many = h.many.saturating_sub(4) }) }
                        self.tell(Tell::Fired { who: 200, from, to: at, gun: TURRET });
                        self.heard(from, 40.0);
                        let harm = 15.0 * crate::data::guns::PER_LEVEL.powi(i32::from(self.party_level()) - 1);
                        self.hits_foe(0, id, harm);
                    }
                    Works::Generator if p.on => {
                        if self.steps.is_multiple_of(480) { self.heard(p.at, 34.0) }
                        if self.rng.chance(0.4 / 75.0) {
                            let id = p.id;
                            self.change(c, |k| if let Some(p) = k.placed.iter_mut().find(|p| p.id == id) {
                                if let Some(h) = p.heaps.iter_mut().find(|h| h.what == Stuff::Fuel && h.many > 0) { h.many -= 1 }
                                if !p.heaps.iter().any(|h| h.what == Stuff::Fuel && h.many > 0) { p.on = false; p.heaps.clear() }
                            });
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// The nearest chest with light rounds in it, on either side of where one piece of the land ends.
    pub fn fed_from(&self, at: Vec3) -> Option<(IVec2, u32)> {
        let here = chunk_of(at);
        let near = (-1..=1).flat_map(|x| (-1..=1).map(move |z| here + IVec2::new(x, z))).filter_map(|c| Some((c, self.places.changed.get(&c)?)));
        near.flat_map(|(c, k)| k.placed.iter().map(move |p| (c, p)))
            .filter(|(_, p)| p.what == Works::Chest && p.at.distance(at) < FEEDS && p.heaps.iter().any(|h| h.what == Stuff::Light && h.many > 0))
            .min_by(|a, b| a.1.at.distance(at).total_cmp(&b.1.at.distance(at)))
            .map(|(c, p)| (c, p.id))
    }

    /// What grows, grows in the night.
    pub(super) fn ripen(&mut self) {
        let all: Vec<IVec2> = self.places.changed.iter().filter(|(_, k)| k.placed.iter().any(|p| p.what == Works::Planter)).map(|(c, _)| *c).collect();
        for c in all { self.change(c, |k| for p in k.placed.iter_mut().filter(|p| p.what == Works::Planter) { let have: u16 = p.heaps.iter().map(|h| h.many).sum(); p.heaps = vec![heap(Stuff::Shroom, (have + 3).min(9))] }) }
    }
}

/// The same already stands there, and the same way round.
fn same_place(p: &Placed, what: Works, at: Vec3, turn: u8) -> bool {
    p.what == what && p.at.distance(at) < 0.3 && p.turn % 2 == turn % 2
}
/// Metres somebody is wide, to one side, and high; and how high above the floor something may be to be
/// stepped over.
const BODY_WIDE: f32 = 0.3;
const BODY_HIGH: f32 = 1.75;
const STEPS_OVER: f32 = 0.35;
/// What it takes to clean and mend one thing.
const MENDS_WITH: Heap = Heap { what: Stuff::Scrap, many: 2 };
/// Metres from a turret in which a chest feeds it.
const FEEDS: f32 = 12.0;
/// Metres one sees out of a window.
const WINDOW_SHOWS: f32 = 40.0;
/// Steps a stove stays warm after somebody cooked on it.
const STOVE_STAYS: u64 = 60 * 90;

/// A fire that somebody put up, and that is lit: it is put out before it is taken down.
fn burns(p: &Placed) -> bool {
    p.what == Works::Fire && p.on
}

/// What a turret shoots with.
const TURRET: GunSeed = GunSeed { seed: 77, maker: crate::data::guns::Maker::Junction, kind: crate::data::guns::GunKind::Smg, rare: Rare::Plain, level: 1, worked: crate::data::fits::Worked::NOT };
