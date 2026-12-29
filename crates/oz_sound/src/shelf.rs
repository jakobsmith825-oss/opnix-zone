//! Sounds that are made when they are first wanted, on other threads, so that nothing has to be
//! waited for. A game says what its sounds are ([`Cue`]) and how each is made.

use crate::band::Sample;
use std::{
    collections::HashMap,
    hash::Hash,
    sync::{Arc, Condvar, Mutex},
};

/// The name of a sound: usually an enum of everything a game can make heard.
pub trait Cue: Copy + Eq + Hash + Send + Sync + 'static {
    /// How many ways of making it there are, so that none is heard twice together.
    fn takes(self) -> u32 {
        1
    }
    /// Makes one of them, at [`crate::tone::RATE`]; see [`crate::tone::Tape`].
    fn draw(self, take: u32) -> Vec<i16>;
}

/// Sounds, made by other hands when they are first wanted, and kept.
pub struct Shelf<C> {
    made: Mutex<HashMap<(C, u32), Option<Arc<Sample>>>>,
    asked: Mutex<Vec<(C, u32)>>,
    bell: Condvar,
}

impl<C: Cue> Shelf<C> {
    /// With this many threads making them.
    pub fn open(hands: usize) -> Arc<Self> {
        let shelf = Arc::new(Self { made: Mutex::default(), asked: Mutex::default(), bell: Condvar::new() });
        for _ in 0..hands.max(1) {
            let s = shelf.clone();
            std::thread::Builder::new().name("sound".into()).spawn(move || loop {
                let next = {
                    let mut asked = s.asked.lock().expect("nobody drops this");
                    loop {
                        // The last asked for is the most wanted.
                        if let Some(job) = asked.pop() {
                            break job;
                        }
                        asked = s.bell.wait(asked).expect("nobody drops this");
                    }
                };
                let sample = Arc::new(Sample { data: next.0.draw(next.1), note: 0.0, round: None });
                s.made.lock().expect("nobody drops this").insert(next, Some(sample));
            }).ok();
        }
        shelf
    }

    /// Has these made, in this order.
    pub fn want(&self, cues: &[C]) {
        let mut new = Vec::new();
        {
            let mut made = self.made.lock().expect("nobody drops this");
            for c in cues {
                for t in 0..c.takes() {
                    made.entry((*c, t)).or_insert_with(|| {
                        new.push((*c, t));
                        None
                    });
                }
            }
        }
        if !new.is_empty() {
            new.reverse();
            self.asked.lock().expect("nobody drops this").extend(new);
            self.bell.notify_all();
        }
    }

    /// One of the ways it can sound; nothing, if it has not been made yet, but it soon will be.
    pub fn take(&self, cue: C, chance: u32) -> Option<Arc<Sample>> {
        let n = cue.takes();
        {
            let made = self.made.lock().expect("nobody drops this");
            for i in 0..n {
                if let Some(Some(s)) = made.get(&(cue, (chance + i) % n)) {
                    return Some(s.clone());
                }
            }
        }
        self.want(&[cue]);
        None
    }
}
