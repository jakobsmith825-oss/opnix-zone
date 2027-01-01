//! What there is to do in a district beside filling bags: one job in each, the same for everyone.
//!
//! Doing it pays with a good bag and a van key; the van goes to the next district, where all is
//! harder and worth more. Every fifth district belongs to the kingpin.

use crate::place::{Place, Trade};
use oz_arcade::prelude::*;
use oz_core::rng::Rng;

/// The district one has to reach to win; there are more behind it.
pub const KINGPIN_AT: u32 = 5;
pub const RADIOS: usize = 3;
/// Hands on a radio, on the case, at the drop.
pub const WORK_SECONDS: f32 = 3.5;
/// About so far from where one sets out the door to the hostage is.
const RESCUE_METRES: f32 = 110.0;
/// XP for a job, before the district's share on top.
pub const PAY: f32 = 220.0;

const BOSSES: [&str; 8] = ["MAGPIE", "BIG SUNDAY", "THE DENTIST", "MOTHER RUST", "NINE LIVES", "CORPORAL SMILE", "OLD GASKET", "VELVET"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Task {
    /// Somebody has to go.
    Boss,
    /// Three gang radios, to be switched off.
    Radios,
    /// A case, from one place to another.
    Case,
    /// Somebody is held in a house: everyone who guards them has to go first.
    Rescue,
}
/// For a rescue: the door in the street, and the hostage in the house.
pub const STREET_DOOR: usize = 0;
pub const HOSTAGE: usize = 1;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Job {
    pub task: Task,
    /// Where it is done. A boss has one, and walks around with it.
    pub sites: [Vec2; RADIOS],
    /// By site: whether that is done.
    pub done: [bool; RADIOS],
    /// Which body the boss is.
    pub boss: u16,
    pub paid: bool,
    name: u8,
}

pub fn is_kingpin(depth: u32) -> bool {
    depth.is_multiple_of(KINGPIN_AT)
}

impl Job {
    pub fn new(place: &Place, depth: u32, starts: &[Vec2], rng: &mut Rng) -> Self {
        let task = match (is_kingpin(depth), rng.below(5)) {
            (true, _) | (_, 0) => Task::Boss,
            (_, 1) => Task::Radios,
            (_, 2) => Task::Case,
            // (Two in five: it is the one there is most to do in.)
            _ => Task::Rescue,
        };
        // In rooms, far from where one sets out, and from each other.
        let mut sites: Vec<Vec2> = Vec::new();
        for i in 0..4000 {
            let apart = 60.0 * (1.0 - i as f32 / 4000.0);
            let b = &place.buildings[rng.below(place.buildings.len())];
            if sites.len() < RADIOS && !matches!(b.trade, Trade::Tower | Trade::Vault) && starts.iter().chain(&sites).all(|s| s.distance(b.door) > apart) && let Some(at) = place.stand_near(b.lot.middle(), 3.5, rng).filter(|at| b.lot.holds(*at)) {
                sites.push(at);
            }
        }
        if task == Task::Rescue {
            // One of the tall houses nobody else gets into, and not where one sets out.
            let street = |b: &crate::place::Building| (1..12).map(|i| b.door + b.front * (0.5 + 0.25 * i as f32)).find(|at| place.fits_at(*at));
            let far = |at: &Vec2| (starts.iter().map(|s| s.distance(*at)).fold(f32::INFINITY, f32::min) - RESCUE_METRES).abs();
            let mut doors: Vec<Vec2> = place.buildings.iter().filter(|b| b.trade == Trade::Tower).filter_map(street).collect();
            doors.sort_by(|a, b| far(a).total_cmp(&far(b)));
            let near = doors.len().min(3);
            sites = vec![if near > 0 { doors[rng.below(near)] } else { place.crossings[0] }, place.house.hostage];
        }
        let site = |i: usize| sites.get(i).copied().unwrap_or(place.starts[0]);
        Self { task, sites: std::array::from_fn(site), done: [false; RADIOS], boss: 0, paid: false, name: rng.below(BOSSES.len()) as u8 }
    }
    /// Where hands are needed now.
    pub fn open(&self) -> impl Iterator<Item = (usize, Vec2)> + '_ {
        let now = move |i: &usize| {
            !self.paid && !self.done[*i]
                && match self.task {
                    Task::Boss => false,
                    Task::Radios => true,
                    // (First the case, then where it goes.)
                    Task::Case => *i == 0 || *i == 1 && self.done[0],
                    Task::Rescue => *i == HOSTAGE,
                }
        };
        (0..RADIOS).filter(now).map(|i| (i, self.sites[i]))
    }
    pub fn next_site(&self) -> Option<usize> {
        self.open().next().map(|(i, _)| i)
    }
    /// Where the way leads now.
    pub fn marks(&self) -> Vec<Vec2> {
        if matches!(self.task, Task::Boss | Task::Rescue) && !self.paid { vec![self.sites[0]] } else { self.open().map(|(_, at)| at).collect() }
    }
    /// A site is done. True: that was all of it.
    pub fn finish(&mut self, site: usize) -> bool {
        if !self.open().any(|(i, _)| i == site) {
            return false;
        }
        self.done[site] = true;
        self.paid = match self.task {
            Task::Boss => false,
            Task::Radios => self.done == [true; RADIOS],
            Task::Case => self.done[1],
            Task::Rescue => self.done[HOSTAGE],
        };
        self.paid
    }
    pub fn boss_name(&self, depth: u32) -> &'static str {
        if is_kingpin(depth) { "THE KINGPIN" } else { BOSSES[self.name as usize % BOSSES.len()] }
    }
    /// What to do now, in a few words.
    pub fn words(&self, depth: u32) -> String {
        match self.task {
            _ if self.paid => "JOB DONE".into(),
            Task::Boss => format!("TAKE OUT {}", self.boss_name(depth)),
            Task::Radios => format!("SWITCH OFF GANG RADIOS  {} OF {RADIOS}", self.done.iter().filter(|d| **d).count()),
            Task::Case if self.done[0] => "BRING THE CASE TO THE DEAD DROP".into(),
            Task::Rescue => "SAVE THE HOSTAGE: GO INTO THE HOUSE".into(),
            Task::Case => "STEAL THE GANG'S CASE".into(),
        }
    }
    /// What the hands would do at a site.
    pub fn deed(&self) -> &'static str {
        match self.task {
            Task::Radios => "SWITCH OFF RADIO",
            Task::Rescue => "FREE THE HOSTAGE",
            Task::Case if self.done[0] => "HAND OVER THE CASE",
            _ => "TAKE THE CASE",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_job_can_be_done_once() {
        let mut seen = std::collections::HashSet::new();
        for seed in 0..24 {
            let place = Place::new(seed);
            let mut rng = Rng::new(seed);
            let mut job = Job::new(&place, 1, &place.starts[..1], &mut rng);
            seen.insert(format!("{:?}", job.task));
            let sites = if job.task == Task::Rescue { 1 } else { RADIOS };
            assert!(job.sites[..sites].iter().all(|s| place.fits_at(*s) && s.distance(place.starts[0]) > 20.0), "seed {seed}");
            let mut steps = 0;
            while let Some(site) = job.next_site() {
                let last = job.finish(site);
                assert!(!job.finish(site) && last == job.paid);
                steps += 1;
            }
            assert_eq!(steps, match job.task { Task::Boss => 0, Task::Radios => 3, Task::Case => 2, Task::Rescue => 1 });
            assert_eq!(Job::new(&place, KINGPIN_AT, &place.starts[..1], &mut rng).task, Task::Boss);
        }
        assert_eq!(seen.len(), 4);
    }
}
