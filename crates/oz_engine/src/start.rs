//! What every game begins with.

use crate::{art::ArtPlugin, capture::{CapturePlugin, window_size}, eye::EyePlugin, frugal, lod::LodPlugin, retro::RetroPlugin, surfaces::SurfacesPlugin, warmup::WarmupPlugin};
use bevy::{
    log::{BoxedLayer, LogPlugin},
    prelude::*,
    window::{PresentMode, WindowMode},
};

/// Bevy with the engine's own drawing on top of it, and a window. Add one of
/// [`crate::present::PresentPlugin`] and [`crate::present::PresentOverPlugin`] to it, and
/// `oz_input`'s `InputPlugin`.
pub struct EnginePlugin {
    /// What the window is called.
    pub title: String,
    /// Waits for the screen, so that no picture is torn.
    pub vsync: bool,
    pub fullscreen: bool,
    /// Where else what is logged should go.
    pub log: fn(&mut App) -> Option<BoxedLayer>,
}

impl EnginePlugin {
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), vsync: true, fullscreen: false, log: |_| None }
    }

    fn window(&self) -> Window {
        Window {
            title: self.title.clone(),
            resolution: window_size().into(),
            present_mode: present_mode(self.vsync),
            mode: window_mode(self.fullscreen),
            ..default()
        }
    }
}

pub fn present_mode(vsync: bool) -> PresentMode {
    if vsync { PresentMode::AutoVsync } else { PresentMode::AutoNoVsync }
}

pub fn window_mode(fullscreen: bool) -> WindowMode {
    if fullscreen { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed }
}

/// The profiler listens to the log too, when it is there.
fn log_layer(app: &mut App) -> Option<BoxedLayer> {
    #[cfg(feature = "profile")]
    if let Some(clock) = crate::profile::layer(app) {
        return Some(clock);
    }
    let layer = app.world().get_resource::<GameLog>()?.0;
    layer(app)
}

#[derive(Resource)]
struct GameLog(fn(&mut App) -> Option<BoxedLayer>);

impl Plugin for EnginePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GameLog(self.log)).add_plugins((
            DefaultPlugins
                .set(WindowPlugin { primary_window: Some(self.window()), ..default() })
                .set(ImagePlugin::default_nearest())
                .set(frugal::meshes())
                .set(LogPlugin { custom_layer: log_layer, ..default() }),
            ArtPlugin,
            SurfacesPlugin,
            RetroPlugin,
            WarmupPlugin,
            LodPlugin,
            EyePlugin,
            CapturePlugin,
        ));
    }
}
