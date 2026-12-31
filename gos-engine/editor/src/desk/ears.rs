//! What is tried out in the editors of sounds and songs: made on a thread of its own, heard as
//! soon as it is ready, and a song goes on where it was when one changes it.

use crate::tune;
use oz_arcade::{
    song::{self, RATE, wav},
    speaker::{Speaker, Trial},
};
use gos_core::{assets::{Song, Sound}, project::Project};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

/// The places among the speaker's trials: songs that go round, and short things over them.
const ROUND: usize = 0;
const SHORT: usize = 1;
/// How many bars are written, and how many the whole song has.
const WRITTEN: f32 = 8.0;
const WHOLE: f32 = 40.0;
/// How much of the drums is heard while one writes.
const DRIVE: f32 = 0.7;

/// The song that is heard.
struct Round {
    name: String,
    /// With its beginning, quiet part and end, or only what is written, again and again.
    whole: bool,
    /// Of what it was made, once it is.
    mark: Option<u64>,
    /// How long it is, and where in it it was begun, in seconds.
    long: f32,
    from: f32,
}

/// What is made on a thread: of what, and the samples, both sides in turn.
type Making<T> = Receiver<T>;

#[derive(Default)]
pub struct Ears {
    round: Option<Round>,
    making: Option<Making<(u64, Vec<f32>)>>,
    short: Option<Making<Vec<u8>>>,
    hush: bool,
    at: Option<f32>,
    short_at: Option<f32>,
    /// This computer has nothing to play it with.
    pub lost: bool,
}

/// Runs it on a thread. What nobody waits for any more is thrown away.
fn made<T: Send + 'static>(make: impl FnOnce() -> T + Send + 'static) -> Making<T> {
    let (send, receive) = channel();
    std::thread::spawn(move || { let _ = send.send(make()); });
    receive
}

/// A round that begins somewhere in its middle.
fn turned(samples: &mut [f32], share: f32) -> f32 {
    let frames = samples.len() / 2;
    let first = ((frames as f32 * share.rem_euclid(1.0)) as usize).min(frames.saturating_sub(1));
    samples.rotate_left(first * 2);
    first as f32 / RATE as f32
}

impl Ears {
    /// Plays a song from its beginning.
    pub fn song(&mut self, name: &str, whole: bool) {
        (self.round, self.making, self.at) = (Some(Round { name: name.into(), whole, mark: None, long: 1.0, from: 0.0 }), None, None);
    }
    pub fn end(&mut self) {
        self.hush |= self.round.take().is_some();
        self.making = None;
    }
    /// Is it this one that plays, or is about to? And with all its parts?
    pub fn plays(&self, name: &str) -> Option<bool> {
        self.round.as_ref().filter(|r| r.name == name).map(|r| r.whole)
    }
    /// It is still being made.
    pub fn busy(&self) -> bool {
        self.making.is_some()
    }
    /// Where the song is, in bars from its beginning.
    pub fn bar(&self) -> Option<f32> {
        let r = self.round.as_ref().filter(|r| r.mark.is_some())?;
        Some(((r.from + self.at?) / r.long).fract() * if r.whole { WHOLE } else { WRITTEN })
    }
    /// A sound, at once and from its beginning.
    pub fn sound(&mut self, s: &Sound) {
        let s = s.clone();
        self.short = Some(made(move || tune::sound(&s)));
    }
    /// How far the short sound is, in seconds.
    pub fn since(&self) -> Option<f32> {
        self.short_at
    }
    /// Steps of the scale together, by the one who plays the tune or the quick notes.
    pub fn strike(&mut self, s: &Song, quick: bool, steps: Vec<i32>) {
        let s = tune::song("", s);
        self.short = Some(made(move || wav(&song::strike(&s, if quick { s.arp_voice } else { s.lead }, &steps), 2)));
    }

    /// Makes what is wanted and hands over what is ready. Call it every frame.
    pub fn tend(&mut self, project: &Project, speaker: &mut Speaker) {
        (self.at, self.short_at, self.lost) = (speaker.heard(ROUND), speaker.heard(SHORT), speaker.lost());
        if std::mem::take(&mut self.hush) {
            speaker.hold(ROUND);
        }
        match self.short.as_ref().map(Receiver::try_recv) {
            Some(Ok(wav)) => {
                speaker.audition(SHORT, Trial { wav, round: false, volume: 1.0 });
                self.short = None;
            }
            Some(Err(TryRecvError::Disconnected)) => self.short = None,
            _ => {}
        }
        let Some(r) = &mut self.round else { return };
        let Some(s) = project.songs.get(&r.name) else { return self.end() };
        match self.making.as_ref().map(Receiver::try_recv) {
            Some(Ok((mark, mut samples))) => {
                let share = if r.mark.is_some() { self.at.map_or(0.0, |at| (r.from + at) / r.long) } else { 0.0 };
                r.long = (samples.len() / 2) as f32 / RATE as f32;
                r.from = turned(&mut samples, share);
                r.mark = Some(mark);
                self.at = Some(0.0);
                speaker.audition(ROUND, Trial { wav: wav(&samples, 2), round: true, volume: 1.0 });
                self.making = None;
            }
            Some(Err(TryRecvError::Disconnected)) => self.making = None,
            _ => {}
        }
        let mark = crate::shapes::mark(s);
        if self.making.is_none() && r.mark != Some(mark) {
            let (s, whole) = (tune::song(&r.name, s), r.whole);
            self.making = Some(made(move || (mark, song::blend(&if whole { song::render(&s) } else { song::render_round(&s) }, DRIVE))));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_song_goes_on_where_it_was() {
        let mut v: Vec<f32> = (0..8).map(|i| i as f32).collect();
        let from = turned(&mut v, 1.5);
        assert_eq!((v[0], v[1]), (4.0, 5.0));
        assert_eq!(from, 2.0 / RATE as f32);
        turned(&mut [], 0.3);
    }

    /// From the press of the button to something that can be heard, and again after a change.
    #[test]
    fn a_song_is_made_and_made_anew_when_it_changes() {
        let mut p = Project::fresh("X");
        p.songs.insert("a".into(), Song::default());
        let (mut ears, mut speaker) = (Ears::default(), Speaker::default());
        let mut wait = |ears: &mut Ears, p: &Project| {
            let begun = std::time::Instant::now();
            loop {
                ears.tend(p, &mut speaker);
                if !ears.busy() {
                    return;
                }
                assert!(begun.elapsed().as_secs() < 60);
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        };
        ears.song("a", false);
        wait(&mut ears, &p);
        let first = ears.round.as_ref().and_then(|r| r.mark).expect("made");
        p.songs.insert("a".into(), Song { bpm: 150.0, ..Song::default() });
        wait(&mut ears, &p);
        assert_ne!(ears.round.as_ref().and_then(|r| r.mark), Some(first));
        p.songs.clear();
        wait(&mut ears, &p);
        assert_eq!(ears.plays("a"), None, "what is gone is not heard");
    }
}
