//! Everything heard, made from nothing while the game runs: [`tone`] draws sound, [`band`]
//! is the instruments, [`score`] the music they play, [`cues`] everything else, and
//! [`mixer`] puts it all in a room and hands it to the ears.

pub mod band;
pub mod cues;
pub mod mixer;
pub mod score;
pub mod tone;
