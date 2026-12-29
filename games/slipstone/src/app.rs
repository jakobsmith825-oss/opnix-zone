//! Puts the game together.

use crate::{controls, editor, face, fx, hud, marbles, menus, race, save, shots, sound, stage, ui};
use bevy::{
    prelude::*,
    render::view::ColorGrading,
    window::{PresentMode, PrimaryWindow, WindowMode, WindowResolution},
};

pub fn run() {
    let settings = save::Settings::load();
    let mode = |full: bool| if full { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed };
    let size = std::env::var("SLIPSTONE_SIZE").ok().and_then(|s| {
        let (w, h) = s.split_once('x')?;
        Some((w.parse::<f32>().ok()?, h.parse::<f32>().ok()?))
    });
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Slipstone".into(),
            name: Some("slipstone".into()),
            resolution: { let (w, h) = size.unwrap_or((1280.0, 720.0)); WindowResolution::new(w as u32, h as u32).with_scale_factor_override(1.0) },
            mode: mode(settings.fullscreen),
            present_mode: if settings.vsync { PresentMode::AutoVsync } else { PresentMode::AutoNoVsync },
            ..default()
        }),
        ..default()
    }));
    face::install(&mut app);
    app.insert_resource(settings)
        .insert_resource(save::Profile::load())
        .insert_resource(ClearColor(Color::BLACK))
        .insert_resource(GlobalAmbientLight::NONE)
        .init_resource::<controls::Menu>()
        .init_resource::<marbles::Wardrobe>()
        .init_resource::<shots::Lift>()
        .init_resource::<hud::Frames>()
        .add_plugins((stage::StagePlugin, race::RacePlugin, fx::FxPlugin, sound::SoundPlugin, editor::EditorPlugin, menus::MenuPlugin, crate::picture::PicturePlugin))
        .add_systems(Startup, (marbles::open, ui::overlay))
        .add_systems(PreUpdate, controls::read_menu.after(bevy::input::InputSystems))
        .add_systems(First, shots::lift)
        .add_systems(Update, (marbles::whirl, marbles::stand_out, apply, hud::frames, ui::scale, (hud::show, hud::update, hud::plates).chain().after(race::Racing)));
    shots::install(&mut app);
    app.run();
}

/// Window and picture settings take effect as they are changed.
fn apply(
    settings: Res<save::Settings>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut cameras: Query<(Ref<race::Rig>, &mut ColorGrading)>,
) {
    for (rig, mut grade) in &mut cameras {
        if !settings.is_changed() && !rig.is_added() {
            continue;
        }
        grade.global.exposure = settings.brightness.log2();
        grade.global.post_saturation = 1.12 * settings.color;
    }
    if !settings.is_changed() || settings.is_added() {
        return;
    }
    let Ok(mut window) = windows.single_mut() else { return };
    let mode = if settings.fullscreen { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed };
    if window.mode != mode {
        window.mode = mode;
    }
    let present = if settings.vsync { PresentMode::AutoVsync } else { PresentMode::AutoNoVsync };
    if window.present_mode != present {
        window.present_mode = present;
    }
}
