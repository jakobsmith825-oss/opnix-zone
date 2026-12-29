//! Keeps the game smooth on big screens: an ultrawide or 4K monitor has two to four times the
//! pixels of an ordinary one, and every one of them is lit, shaded and glowed over. When frames
//! come too slowly the world is drawn with fewer pixels (the HUD stays sharp), and with more
//! again once there is time for them.

use crate::{settings::Settings, view::WorldCamera};
use bevy::{
    prelude::*,
    window::{Monitor, PrimaryWindow},
};
use oz_sim::prelude::*;

/// More pixels than this are not even tried at first (2560 x 1440).
const EASY: f32 = 3.7e6;
/// Never fewer than this (1600 x 900): the game should look the same for everybody.
const LEAST: f32 = 1.44e6;
/// Seconds of frames looked at before deciding anything.
const LOOK: f32 = 1.0;

/// The share of the wanted resolution the world is drawn at, each way.
#[derive(Resource, Debug, Clone)]
pub struct Pace {
    pub share: f32,
    clock: f32,
    frames: u32,
    /// Seconds before frames count again (a change of size is itself a slow frame).
    settle: f32,
    /// What was changed last, to see whether it helped: the share and the frame time before.
    trial: Option<(f32, f32)>,
    /// Seconds until trying more pixels, or fewer, again; and how long a failure bars it.
    up: f32,
    down: f32,
    patience: f32,
    /// Pixels wanted, to start afresh when the window or a setting changes.
    size: f32,
}

impl Default for Pace {
    fn default() -> Self {
        Self { share: 1.0, clock: 0.0, frames: 0, settle: 2.0, trial: None, up: 8.0, down: 0.0, patience: 15.0, size: 0.0 }
    }
}

impl Pace {
    fn floor(&self) -> f32 {
        (LEAST / self.size.max(1.0)).sqrt().clamp(0.6, 1.0)
    }

    /// A window of `size` pixels, all told.
    fn fit(&mut self, size: f32) {
        if (size - self.size).abs() > 1.0 {
            *self = Self { size, share: (EASY / size.max(1.0)).sqrt().min(1.0), ..default() };
        }
    }

    fn change(&mut self, share: f32, frame: f32) {
        self.trial = Some((self.share, frame));
        self.share = share;
        self.settle = 0.4;
    }

    /// One frame that took `dt` seconds, when `goal` seconds would do.
    fn frame(&mut self, dt: f32, goal: f32) {
        self.up -= dt;
        self.down -= dt;
        self.settle -= dt;
        // (A hitch says nothing about pixels.)
        if self.settle > 0.0 || dt > 0.25 {
            return;
        }
        self.clock += dt;
        self.frames += 1;
        if self.clock < LOOK {
            return;
        }
        let frame = self.clock / self.frames as f32;
        (self.clock, self.frames) = (0.0, 0);
        let slow = frame > goal * 1.08;
        if let Some((share, before)) = self.trial.take() {
            if share < self.share && slow {
                // More was too much: back, and longer until the next try.
                self.share = share;
                self.settle = 0.4;
                self.up = self.patience;
                self.patience = (self.patience * 2.0).min(240.0);
                return;
            }
            if share > self.share && frame > before * 0.95 {
                // Fewer pixels changed nothing: they are not what takes the time.
                self.share = share;
                self.settle = 0.4;
                self.down = 45.0;
                return;
            }
        }
        if slow && self.down <= 0.0 && self.share > self.floor() + 0.01 {
            // As far as it takes, if time goes with the pixels, but never a leap.
            let wanted = (goal / frame).sqrt().clamp(0.78, 0.92);
            self.change((self.share * wanted).max(self.floor()), frame);
            self.up = self.up.max(12.0);
        } else if !slow && self.up <= 0.0 && self.share < 1.0 {
            self.change((self.share * 1.09).min(1.0), frame);
            self.up = 6.0;
        }
    }
}

pub struct PacePlugin;

impl Plugin for PacePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Pace>().add_systems(Update, keep_pace.run_if(in_state(MatchPhase::Active)));
    }
}

#[allow(clippy::too_many_arguments)]
fn keep_pace(time: Res<Time<Real>>, settings: Res<Settings>, state: Option<Res<MatchState>>, windows: Query<&Window, With<PrimaryWindow>>, monitors: Query<&Monitor>, cameras: Query<(), With<WorldCamera>>, mut pace: ResMut<Pace>) {
    let Ok(window) = windows.single() else { return };
    // Retro pixels are a look, not a speed.
    if !settings.auto_resolution || settings.pixel_size > 1 {
        if pace.share != 1.0 {
            *pace = Pace::default();
        }
        return;
    }
    let pixels = (window.physical_width() * window.physical_height()) as f32 * settings.render_scale * settings.render_scale;
    pace.fit(pixels);
    if cameras.is_empty() || !window.focused || state.is_none_or(|s| s.paused) {
        pace.settle = pace.settle.max(0.5);
        return;
    }
    // As many frames as the screen shows, within reason. (The least of several screens': the
    // window may be on any of them.)
    let shown = monitors.iter().filter_map(|m| m.refresh_rate_millihertz).min().map_or(60.0, |r| r as f32 / 1000.0);
    let was = pace.share;
    pace.frame(time.delta_secs(), 1.0 / shown.clamp(50.0, 90.0));
    if pace.share != was {
        debug!("world drawn at {:.0}% ({:.1} million pixels)", pace.share * 100.0, pixels * pace.share * pace.share / 1e6);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A card that takes `fixed` ms a frame and `each` ms per million pixels, for `secs`.
    fn play(pace: &mut Pace, fixed: f32, each: f32, secs: f32) -> (f32, u32) {
        let (mut t, mut changes, mut ms) = (0.0, 0, 0.0);
        while t < secs {
            let was = pace.share;
            ms = (fixed + each * pace.size * was * was / 1e6).max(1000.0 / 60.0);
            pace.frame(ms / 1000.0, 1.0 / 60.0);
            changes += u32::from(pace.share != was);
            t += ms / 1000.0;
        }
        (ms, changes)
    }

    #[test]
    fn fewer_pixels_until_it_is_smooth_then_steady() {
        // 5120 x 1440 on a card that manages about 3 million pixels in time.
        let mut pace = Pace::default();
        pace.fit(5120.0 * 1440.0);
        assert!(pace.share < 0.75, "starts at something reasonable");
        play(&mut pace, 3.0, 4.6, 15.0);
        let (ms, _) = play(&mut pace, 3.0, 4.6, 0.5);
        assert!(ms < 18.1, "{ms} ms at {}", pace.share);
        // And does not keep fiddling: a few tries for more in the minutes after.
        let (_, changes) = play(&mut pace, 3.0, 4.6, 300.0);
        assert!(changes <= 14, "{changes} changes in five minutes");
    }

    #[test]
    fn all_the_pixels_a_quick_card_can_take() {
        let mut pace = Pace::default();
        pace.fit(3440.0 * 1440.0);
        play(&mut pace, 2.0, 1.0, 60.0);
        assert_eq!(pace.share, 1.0);
        // An ordinary screen is left alone.
        let mut pace = Pace::default();
        pace.fit(1920.0 * 1080.0);
        assert_eq!((pace.share, play(&mut pace, 4.0, 2.0, 60.0).1), (1.0, 0));
    }

    #[test]
    fn a_slow_processor_does_not_cost_sharpness() {
        let mut pace = Pace::default();
        pace.fit(1920.0 * 1080.0);
        let mut blurred = 0.0;
        for _ in 0..240 {
            play(&mut pace, 30.0, 0.1, 0.5);
            blurred += f32::from(u8::from(pace.share < 0.99)) * 0.5;
        }
        assert!(blurred < 12.0, "{blurred} s of two minutes blurred for nothing");
    }
}
