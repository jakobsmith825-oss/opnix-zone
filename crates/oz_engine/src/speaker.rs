//! `oz_sound` to the ears: [`start`] the mixer once and tell it everything through the channel it
//! gives.

use bevy::{
    audio::{AddAudioSource, ChannelCount, Decodable, SampleRate, Source},
    prelude::*,
};
use oz_sound::{
    band::Band,
    mixer::{Command, Mixer},
    tone::RATE,
};
use std::{
    num::NonZero,
    sync::{Arc, Mutex, mpsc::{Sender, channel}},
    time::Duration,
};

pub struct SpeakerPlugin;

impl Plugin for SpeakerPlugin {
    fn build(&self, app: &mut App) {
        app.add_audio_source::<Live>();
    }
}

/// The mixer, waiting to be taken up by whatever plays sound here.
#[derive(Asset, TypePath)]
pub struct Live(Mutex<Option<Mixer>>);

pub struct Stream(Option<Mixer>);

impl Iterator for Stream {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        self.0.as_mut()?.next()
    }
}
impl Source for Stream {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> ChannelCount {
        const { NonZero::new(2).unwrap() }
    }
    fn sample_rate(&self) -> SampleRate {
        const { NonZero::new(RATE).unwrap() }
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}
impl Decodable for Live {
    type Decoder = Stream;
    fn decoder(&self) -> Stream {
        Stream(self.0.lock().ok().and_then(|mut m| m.take()))
    }
}

/// Threads that may be spent on making sound: half of what there is, and never many.
pub fn spare_threads() -> usize {
    std::thread::available_parallelism().map_or(2, |n| (n.get() / 2).clamp(1, 4))
}

/// Begins to play, once, when the game starts. The instruments are made on other threads and come
/// in when they are ready: there is no music for the first second or so.
pub fn start(commands: &mut Commands, live: &mut Assets<Live>) -> Sender<Command> {
    let (say, ears) = channel();
    commands.spawn(AudioPlayer(live.add(Live(Mutex::new(Some(Mixer::new(ears)))))));
    let to = say.clone();
    let made = std::thread::Builder::new().name("band".into()).spawn(move || {
        let began = std::time::Instant::now();
        let band = Band::gather(spare_threads());
        info!("the band is {:.1} MB, in {:.2} s", band.weigh() as f32 / 1e6, began.elapsed().as_secs_f32());
        // Nobody listens any more if the game has been closed meanwhile.
        to.send(Command::Band(Arc::new(band))).ok();
    });
    if let Err(e) = made {
        warn!("there will be no music: {e}");
    }
    say
}
