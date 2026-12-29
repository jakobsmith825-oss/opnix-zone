//! Playing together. One machine is host and runs the only simulation; the others send their
//! controller and show the frames that come back. Transport, codes and routers: `oz_net`.
//!
//! `Party` is the referee: plain state with messages in and out, so tests can play whole
//! matches over the loopback without a window.

use crate::{play::{Frame, Play}, save::{Settings, sound}};
use oz_brick::{build::Build, control::Pad, levels};
use oz_net::{ClientEvent, HostEvent, meet::{Attempt, Lobby, Progress}, rendezvous::Boards};
use serde::{Deserialize, Serialize};

pub const PORT: u16 = 27_690;
/// Frames a second from the host.
pub const FRAMES: f32 = 20.0;
pub const MOST: usize = 8;
const VERSION: u16 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    #[default]
    Lobby,
    Build,
    Drive,
    Score,
    Final,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Match {
    /// Points for getting there first, and for getting furthest.
    Race,
    /// Points for using few parts.
    Thrifty,
    /// Everyone wins when everyone is across.
    Together,
}

impl Match {
    pub const ALL: [Match; 3] = [Match::Race, Match::Thrifty, Match::Together];
    pub fn name(self) -> &'static str {
        match self {
            Match::Race => "Race",
            Match::Thrifty => "Fewest parts",
            Match::Together => "Co-op",
        }
    }
    pub fn blurb(self) -> &'static str {
        match self {
            Match::Race => "First over the gap wins the round.",
            Match::Thrifty => "Get across with fewer parts than the others.",
            Match::Together => "Everyone has to get across. Tow, push and carry each other.",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rules {
    pub kind: Match,
    /// Levels of the rounds; 0 = a surprise.
    pub level: u8,
    pub rounds: u8,
    pub build_time: u16,
    pub drive_time: u16,
    /// Every part, or only what the level's story place has.
    pub all_parts: bool,
    pub bump: bool,
}

impl Default for Rules {
    fn default() -> Self {
        Self { kind: Match::Race, level: 0, rounds: 5, build_time: 240, drive_time: 60, all_parts: false, bump: false }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub id: u64,
    pub name: String,
    pub paint: u8,
    pub ready: bool,
    pub score: u16,
    /// This round's points and result.
    pub gained: u16,
    pub time: Option<f32>,
    pub reach: f32,
    pub parts: u16,
    /// Which machine in the arena is theirs.
    pub machine: Option<u8>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Room {
    pub phase: Phase,
    pub rules: Rules,
    pub round: u8,
    pub level: u8,
    pub left: f32,
    pub players: Vec<Player>,
    pub won: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Say {
    Hello { version: u16, name: String, paint: u8 },
    Ready(Option<Build>),
    /// The work in progress, so time running out never means an empty mat.
    Draft(Build),
    Pad([u8; 20]),
    Cheer(u8),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Tell {
    Welcome(u64),
    Refused(String),
    Room(Room),
    Machines(Vec<Build>),
    Frame(Frame),
    Cheer(u64, u8),
}

pub const CHEERS: [&str; 6] = ["Nice!", "Oops", "Wait for me", "Ready?", "How?!", "Good game"];

/// The referee.
pub struct Party {
    pub room: Room,
    builds: Vec<(u64, Build)>,
    pads: Vec<(u64, Pad)>,
    pub arena: Option<Play>,
    pub out: Vec<(Option<u64>, Tell)>,
    seed: u64,
    changed: bool,
    since_frame: f32,
    since_room: f32,
    runs: u64,
    /// Where each receiver began.
    starts: Vec<f32>,
}

/// The host's own number.
pub const HOST: u64 = 0;

impl Party {
    pub fn new(name: &str, paint: u8, seed: u64) -> Self {
        let mut p = Self { room: Room::default(), builds: Vec::new(), pads: Vec::new(), arena: None, out: Vec::new(), seed, changed: true, since_frame: 0.0, since_room: 0.0, runs: 1, starts: Vec::new() };
        p.join(HOST, name, paint);
        p
    }

    fn join(&mut self, id: u64, name: &str, paint: u8) {
        let name = oz_client::settings::sanitize(name, 16);
        self.room.players.push(Player { id, name: if name.trim().is_empty() { format!("Player {}", self.room.players.len() + 1) } else { name }, paint: paint % 8, ready: false, score: 0, gained: 0, time: None, reach: 0.0, parts: 0, machine: None });
        self.changed = true;
    }

    fn player(&mut self, id: u64) -> Option<&mut Player> {
        self.room.players.iter_mut().find(|p| p.id == id)
    }

    pub fn leave(&mut self, id: u64) {
        self.room.players.retain(|p| p.id != id);
        self.builds.retain(|b| b.0 != id);
        self.changed = true;
    }

    pub fn set_rules(&mut self, change: impl FnOnce(&mut Rules)) {
        if self.room.phase == Phase::Lobby {
            change(&mut self.room.rules);
            self.changed = true;
        }
    }

    pub fn hear(&mut self, from: u64, say: Say) {
        let known = self.room.players.iter().any(|p| p.id == from);
        match say {
            Say::Hello { version, name, paint } if !known => {
                let why = if version != VERSION { "Different versions of the game" } else if self.room.players.len() >= MOST { "The room is full" } else { "" };
                if why.is_empty() {
                    self.join(from, &name, paint);
                    self.out.push((Some(from), Tell::Welcome(from)));
                    if let Some(a) = &self.arena { self.out.push((Some(from), Tell::Machines(a.builds.clone()))) }
                } else {
                    self.out.push((Some(from), Tell::Refused(why.into())));
                }
            }
            _ if !known => {}
            Say::Hello { .. } => {}
            Say::Ready(build) => {
                let ok = match build { Some(b) => self.hand_in(from, b), None => self.room.phase != Phase::Build || self.builds.iter().any(|b| b.0 == from) };
                if let Some(p) = self.player(from) { p.ready = ok && !p.ready }
                self.changed = true;
            }
            Say::Draft(b) => { self.hand_in(from, b); }
            Say::Pad(p) => match self.pads.iter_mut().find(|q| q.0 == from) {
                Some(q) => q.1 = Pad::unpack(p),
                None => self.pads.push((from, Pad::unpack(p))),
            },
            Say::Cheer(c) => self.out.push((None, Tell::Cheer(from, c % CHEERS.len() as u8))),
        }
    }

    /// Only machines that could have been built here are let in.
    fn hand_in(&mut self, from: u64, b: Build) -> bool {
        let owned = self.parts_level();
        let fair = self.room.phase == Phase::Build && sound(&b) && b.parts.iter().all(|p| p.def().unlock < owned) && crate::play::may_start(&b, levels::number(self.room.level as usize)).is_ok();
        if fair {
            self.builds.retain(|x| x.0 != from);
            self.builds.push((from, b));
        }
        fair
    }

    /// Parts with `unlock` below this may be used.
    pub fn parts_level(&self) -> u8 {
        parts_level(&self.room)
    }

    /// Host presses start (lobby), or everyone goes on.
    pub fn start(&mut self) {
        if matches!(self.room.phase, Phase::Lobby | Phase::Final) {
            for p in &mut self.room.players { p.score = 0 }
            self.room.round = 0;
            self.next_round();
        }
    }

    pub fn to_lobby(&mut self) {
        self.room.phase = Phase::Lobby;
        self.arena = None;
        for p in &mut self.room.players { p.ready = false; }
        self.changed = true;
    }

    fn next_round(&mut self) {
        self.room.round += 1;
        self.arena = None;
        self.builds.clear();
        self.pads.clear();
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let count = levels::all().len() as u64;
        // Surprises climb: early rounds early levels.
        let spread = (count / self.room.rules.rounds.max(1) as u64).max(1);
        self.room.level = if self.room.rules.level == 0 { ((self.room.round as u64 - 1) * spread + (self.seed >> 33) % spread + 1).min(count) as u8 } else { (self.room.rules.level as u64 + self.room.round as u64 - 2).min(count - 1) as u8 + 1 };
        self.phase(Phase::Build, self.room.rules.build_time as f32);
        for p in &mut self.room.players { (p.gained, p.time, p.reach, p.machine) = (0, None, 0.0, None); }
    }

    fn phase(&mut self, phase: Phase, time: f32) {
        (self.room.phase, self.room.left) = (phase, time);
        for p in &mut self.room.players { p.ready = false; }
        self.changed = true;
    }

    pub fn tick(&mut self, dt: f32) {
        self.room.left -= dt;
        let everyone = self.room.players.iter().all(|p| p.ready);
        match self.room.phase {
            Phase::Lobby | Phase::Final => {}
            Phase::Build => {
                if everyone { self.room.left = self.room.left.min(0.0) }
                if self.room.left <= 0.0 { self.line_up() }
            }
            Phase::Drive => self.drive(dt),
            Phase::Score => {
                if everyone || self.room.left <= 0.0 {
                    if self.room.round >= self.room.rules.rounds { self.phase(Phase::Final, 0.0) } else { self.next_round() }
                }
            }
        }
        self.since_room += dt;
        if self.changed || self.since_room > 1.0 {
            self.changed = false;
            self.since_room = 0.0;
            self.out.push((None, Tell::Room(self.room.clone())));
        }
    }

    fn line_up(&mut self) {
        let bump = self.room.rules.bump || self.room.rules.kind == Match::Together;
        let n = self.builds.len();
        // Up to three abreast; without bumping, everyone may share the middle.
        let lane = |i: usize| if bump { ((i % 3) as f32 - (n.min(3) - 1) as f32 * 0.5) * 8.0 } else { (i as f32 - (n - 1) as f32 * 0.5) * 1.5 };
        let start: Vec<(Build, f32)> = self.builds.iter().enumerate().map(|(i, b)| (b.1.clone(), lane(i))).collect();
        for (i, (id, b)) in self.builds.clone().iter().enumerate() {
            if let Some(p) = self.player(*id) { (p.machine, p.parts) = (Some(i as u8), b.parts.len() as u16) }
        }
        self.out.push((None, Tell::Machines(start.iter().map(|b| b.0.clone()).collect())));
        self.runs += 1;
        // The machines beyond the third wait their turn behind; without room they pass through each other.
        self.arena = Some(Play::new(self.runs, self.room.level as usize, start, usize::MAX, bump && n <= 3));
        self.starts = self.arena.iter().flat_map(|a| a.now.focus.iter().map(|f| f.x)).collect();
        self.phase(Phase::Drive, self.room.rules.drive_time as f32 + COUNTDOWN);
    }

    fn drive(&mut self, dt: f32) {
        let Some(arena) = &mut self.arena else { return self.phase(Phase::Score, 1.0) };
        let go = self.room.left < self.room.rules.drive_time as f32;
        if let Some(sim) = &mut arena.sim {
            for p in &self.room.players {
                let Some(m) = p.machine.and_then(|m| sim.machines.get_mut(m as usize)) else { continue };
                m.pad = if go { self.pads.iter().find(|q| q.0 == p.id).map_or(Pad::default(), |q| q.1) } else { Pad::default() };
            }
        }
        arena.advance(dt, Pad::default());
        self.since_frame += dt;
        if self.since_frame >= 1.0 / FRAMES {
            self.since_frame %= 1.0 / FRAMES;
            self.out.push((None, Tell::Frame(Frame::of(&arena.now, &arena.events))));
        }
        for p in &mut self.room.players {
            let Some(m) = p.machine.map(|m| m as usize) else { continue };
            p.reach = p.reach.max(arena.now.focus[m].x - self.starts.get(m).copied().unwrap_or_default());
            if p.time.is_none() && let Some(t) = arena.now.finished[m] {
                p.time = Some(t);
                self.changed = true;
            }
        }
        let done = self.room.players.iter().filter_map(|p| p.machine).all(|m| arena.now.finished[m as usize].is_some() || arena.now.fell[m as usize]);
        if self.room.left <= 0.0 || done {
            self.score();
        }
    }

    fn score(&mut self) {
        let kind = self.room.rules.kind;
        let players = &mut self.room.players;
        let racers = players.iter().filter(|p| p.machine.is_some()).count();
        self.room.won = racers > 0 && players.iter().all(|p| p.machine.is_none() || p.time.is_some());
        if kind == Match::Together {
            let gain = if self.room.won { 10 } else { 0 };
            for p in players.iter_mut() { p.gained = gain; p.score += gain; }
        } else {
            // Those who arrived come first, then by distance.
            let mut order: Vec<usize> = (0..players.len()).filter(|i| players[*i].machine.is_some()).collect();
            let key = |p: &Player| match (p.time, kind) {
                (Some(t), Match::Thrifty) => (0, p.parts as f32 + t * 0.001),
                (Some(t), _) => (0, t),
                (None, _) => (1, -p.reach),
            };
            order.sort_by(|a, b| key(&players[*a]).partial_cmp(&key(&players[*b])).unwrap_or(std::cmp::Ordering::Equal));
            for (place, i) in order.into_iter().enumerate() {
                let p = &mut players[i];
                p.gained = if p.time.is_some() { [10, 7, 5, 4, 3, 2, 2, 2][place.min(7)] } else { u16::from(p.reach > 5.0) };
                p.score += p.gained;
            }
        }
        self.phase(Phase::Score, 12.0);
    }
}

pub const COUNTDOWN: f32 = 3.0;

pub fn parts_level(room: &Room) -> u8 {
    if room.rules.all_parts || room.level == 0 { u8::MAX } else { room.level.max(6) }
}

pub enum Link {
    Host(Box<Lobby<Say, Tell>>, Box<Party>),
    Guest(Box<Attempt<Tell, Say>>, bool),
}

/// A seat at the table, host or guest.
pub struct Online {
    pub link: Link,
    pub room: Room,
    pub me: u64,
    pub trouble: Option<String>,
    pub cheers: Vec<(String, String, f32)>,
    /// Set when machines are on the mat and a scene is wanted.
    pub machines: Option<Vec<Build>>,
    pub frames: Vec<Frame>,
    since_pad: f32,
    since_draft: f32,
    peers: Vec<(u64, oz_net::PeerId)>,
    next: u64,
}

impl Online {
    pub fn host(s: &Settings) -> Result<Self, String> {
        let boards = s.public_lobby.then(Boards::public);
        let lobby = Lobby::open(PORT, boards).map_err(|e| format!("Could not open a room: {e}"))?;
        Ok(Self::with(lobby, s))
    }

    fn with(lobby: Lobby<Say, Tell>, s: &Settings) -> Self {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64);
        let party = Party::new(&s.name, s.paint, seed);
        Self { room: party.room.clone(), link: Link::Host(Box::new(lobby), Box::new(party)), me: HOST, trouble: None, cheers: Vec::new(), machines: None, frames: Vec::new(), since_pad: 0.0, since_draft: 0.0, peers: Vec::new(), next: 1 }
    }

    pub fn join(target: &str) -> Result<Self, String> {
        let attempt = Attempt::join(target.trim(), Boards::public()).map_err(|e| format!("That did not work: {e}"))?;
        Ok(Self { link: Link::Guest(Box::new(attempt), false), room: Room::default(), me: u64::MAX, trouble: None, cheers: Vec::new(), machines: None, frames: Vec::new(), since_pad: 0.0, since_draft: 0.0, peers: Vec::new(), next: 1 })
    }

    pub fn is_host(&self) -> bool {
        matches!(self.link, Link::Host(..))
    }

    pub fn code(&self) -> Option<String> {
        match &self.link { Link::Host(l, _) => Some(l.code().map_or_else(|| format!("127.0.0.1:{}", l.port()), str::to_string)), Link::Guest(..) => None }
    }

    pub fn status(&self) -> String {
        match &self.link {
            Link::Host(..) => "Waiting for friends".into(),
            Link::Guest(a, _) => match a.progress() {
                Progress::LookingUp => "Looking for the room...".into(),
                Progress::Connecting => "Found it. Connecting...".into(),
                Progress::Connected => "Connected".into(),
                Progress::Failed(why) => { let low = why.to_lowercase(); low[..1].to_uppercase() + &low[1..] }
            },
        }
    }

    pub fn mine(&self) -> Option<&Player> {
        self.room.players.iter().find(|p| p.id == self.me)
    }

    pub fn say(&mut self, say: Say) {
        match &mut self.link {
            Link::Host(_, party) => party.hear(HOST, say),
            Link::Guest(a, _) => if matches!(say, Say::Pad(_)) { a.client.send_latest(&say) } else { a.client.send(&say) },
        }
    }

    pub fn party(&mut self) -> Option<&mut Party> {
        match &mut self.link { Link::Host(_, p) => Some(p), Link::Guest(..) => None }
    }

    /// Once a frame. `pad` is this player's controller, `draft` their bench.
    pub fn update(&mut self, dt: f32, pad: Pad, draft: Option<&Build>, s: &Settings) {
        self.since_pad += dt;
        self.since_draft += dt;
        if self.room.phase == Phase::Drive && self.since_pad > 1.0 / 30.0 {
            self.since_pad = 0.0;
            self.say(Say::Pad(pad.pack()));
        }
        if self.room.phase == Phase::Build && self.since_draft > 5.0 && let Some(b) = draft {
            self.since_draft = 0.0;
            self.say(Say::Draft(b.clone()));
        }
        self.cheers.iter_mut().for_each(|c| c.2 -= dt);
        self.cheers.retain(|c| c.2 > 0.0);
        let mut heard = Vec::new();
        match &mut self.link {
            Link::Host(lobby, party) => {
                for e in lobby.poll() {
                    match e {
                        HostEvent::Connected(peer) => { self.peers.push((self.next, peer)); self.next += 1; }
                        HostEvent::Disconnected(peer) => if let Some(i) = self.peers.iter().position(|p| p.1 == peer) { party.leave(self.peers.remove(i).0) },
                        HostEvent::Message(peer, say) => if let Some(p) = self.peers.iter().find(|p| p.1 == peer) { party.hear(p.0, say) },
                    }
                }
                party.tick(dt);
                for (to, tell) in std::mem::take(&mut party.out) {
                    let latest = matches!(tell, Tell::Frame(_));
                    for (id, peer) in &self.peers {
                        if to.is_none_or(|t| t == *id) && party.room.players.iter().any(|p| p.id == *id) || matches!(tell, Tell::Refused(_)) && to == Some(*id) {
                            if latest { lobby.host.send_latest(*peer, &tell) } else { lobby.host.send(*peer, &tell) }
                        }
                    }
                    if to.is_none_or(|t| t == HOST) { heard.push(tell) }
                }
                lobby.host.flush();
            }
            Link::Guest(a, greeted) => {
                for e in a.poll() {
                    match e {
                        ClientEvent::Message(t) => heard.push(t),
                        ClientEvent::Disconnected => self.trouble = Some("The host has left".into()),
                    }
                }
                if !*greeted && a.progress() == Progress::Connected {
                    *greeted = true;
                    a.client.send(&Say::Hello { version: VERSION, name: s.name.clone(), paint: s.paint });
                }
                if let Progress::Failed(_) = a.progress() && self.trouble.is_none() {
                    self.trouble = Some(self.status_text());
                }
                if let Link::Guest(a, _) = &mut self.link { a.client.flush() }
            }
        }
        for t in heard {
            match t {
                Tell::Welcome(id) => self.me = id,
                Tell::Refused(why) => self.trouble = Some(why),
                Tell::Room(r) => self.room = r,
                Tell::Machines(m) => if m.iter().all(sound) { self.machines = Some(m) },
                Tell::Frame(f) => self.frames.push(f),
                Tell::Cheer(who, what) => {
                    let name = self.room.players.iter().find(|p| p.id == who).map_or(String::new(), |p| p.name.clone());
                    self.cheers.push((name, CHEERS[what as usize % CHEERS.len()].into(), 3.0));
                }
            }
        }
    }

    fn status_text(&self) -> String {
        self.status()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oz_brick::{control::Ctl, proven};

    fn settings(name: &str) -> Settings {
        Settings { name: name.into(), ..Settings::default() }
    }

    #[test]
    fn two_players_build_race_and_score_over_the_network() {
        let mut host = Online::with(Lobby::open(0, None).unwrap(), &settings("Ann"));
        let mut guest = Online::join(&host.code().unwrap()).unwrap();
        let (a, b) = (settings("Ann"), settings("Bo"));
        let mut pads = [Pad::default(); 2];
        let mut frames = 0;
        let mut seen = Vec::new();
        for i in 0..40_000 {
            host.update(1.0 / 60.0, pads[0], None, &a);
            guest.update(1.0 / 60.0, pads[1], None, &b);
            if guest.room.phase != *seen.last().unwrap_or(&Phase::Final) { seen.push(guest.room.phase) }
            match host.room.phase {
                Phase::Lobby if host.room.players.len() == 2 => {
                    let p = host.party().unwrap();
                    p.set_rules(|r| { r.level = 1; r.rounds = 1; r.drive_time = 20; });
                    p.start();
                }
                Phase::Build if i % 30 == 0 => {
                    let win = proven::all()[0].1.build(1);
                    if host.mine().is_some_and(|p| !p.ready) { host.say(Say::Ready(Some(win.clone()))) }
                    if guest.room.phase == Phase::Build && guest.mine().is_some_and(|p| !p.ready) { guest.say(Say::Ready(Some(win))) }
                }
                Phase::Drive => {
                    // Bo holds the throttle, Ann forgets to.
                    pads[1] = Pad::default().with(Ctl::LUp, 1.0);
                    frames += guest.frames.len();
                    guest.frames.clear();
                    host.frames.clear();
                }
                Phase::Final => break,
                _ => {}
            }
            if i % 4 == 0 { std::thread::sleep(std::time::Duration::from_millis(1)) }
        }
        assert_eq!(host.room.phase, Phase::Final, "saw {seen:?}");
        for _ in 0..200 { host.update(0.02, pads[0], None, &a); guest.update(0.02, pads[1], None, &b); std::thread::sleep(std::time::Duration::from_millis(1)); }
        assert!(frames > 20, "{frames} frames");
        let score = |n: &str| guest.room.players.iter().find(|p| p.name == n).unwrap().score;
        assert!(score("Bo") == 10 && score("Ann") == 0, "Bo {} Ann {}", score("Bo"), score("Ann"));
    }

    #[test]
    fn the_referee_turns_away_what_is_not_fair() {
        let mut p = Party::new("Ann", 0, 1);
        p.set_rules(|r| r.level = 1);
        p.start();
        assert_eq!(p.room.level, 1);
        let mut b = proven::all()[0].1.build(1);
        assert!(p.hand_in(HOST, b.clone()));
        b.parts[0].kind = oz_brick::catalog::kind("rocket");
        assert!(!p.hand_in(HOST, b), "rockets are not out yet on level 1");
        assert!(!p.hand_in(HOST, Build::default()), "an empty mat is no machine");
        // A stranger's messages are ignored until they say hello.
        p.hear(9, Say::Ready(None));
        p.hear(9, Say::Hello { version: 99, name: "x".into(), paint: 0 });
        assert_eq!(p.room.players.len(), 1);
    }

    #[test]
    fn a_match_climbs_through_its_rounds() {
        let mut p = Party::new("Ann", 0, 5);
        p.set_rules(|r| { r.rounds = 3; r.build_time = 1; r.drive_time = 2; });
        p.start();
        let mut levels = Vec::new();
        for _ in 0..60 * 60 {
            if levels.last() != Some(&p.room.level) { levels.push(p.room.level) }
            p.tick(1.0 / 60.0);
            p.out.clear();
            if p.room.phase == Phase::Final { break }
        }
        assert_eq!(p.room.phase, Phase::Final);
        assert!(levels.windows(2).all(|w| w[0] < w[1]) && levels.len() == 3, "{levels:?}");
    }
}
