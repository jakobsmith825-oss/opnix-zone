//! Puts the game together.

use crate::{
    arcade::{self, Arcade},
    booth::{self, Booth},
    hands::{self, Me, Shades},
    hud,
    menu::{self, Menu},
    outside,
    panel::Plates,
    people::{self, Wardrobe},
    reach::Reach,
    room::Air,
    save::{self, Settings},
    session::Session,
    shape,
    shots,
    show,
    sound::{self, Sound},
    stage::{self, Quality, Stage},
    starts,
    studio::{Room, Studio},
    ui,
};
use bevy::{
    core_pipeline::{bloom::Bloom, tonemapping::Tonemapping},
    prelude::*,
    window::{PresentMode, WindowResolution},
};

pub fn run() {
    let size = std::env::var("NIGHTPATCH_SIZE").ok().and_then(|s| {
        let (w, h) = s.split_once('x')?;
        Some((w.parse::<f32>().ok()?, h.parse::<f32>().ok()?))
    });
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Nightpatch".into(),
            name: Some("nightpatch".into()),
            resolution: { let (w, h) = size.unwrap_or((1280.0, 720.0)); WindowResolution::new(w, h).with_scale_factor_override(1.0) },
            present_mode: PresentMode::AutoVsync,
            ..default()
        }),
        ..default()
    }));
    let settings = Settings::load();
    let frames = [128, 256, 512, 1024][settings.buffer as usize % 4];
    ui::install(&mut app);
    outside::install(&mut app);
    app.insert_resource(ClearColor(Color::BLACK))
        .insert_resource(AmbientLight::NONE)
        .insert_resource(Sound::open(frames, shots::wanted()))
        .insert_resource(Quality(settings.quality))
        .insert_resource(sound::midi())
        .insert_resource(settings)
        .init_resource::<Session>()
        .init_resource::<Stage>()
        .init_resource::<Plates>()
        .init_resource::<Reach>()
        .init_resource::<Air>()
        .init_resource::<Me>()
        .init_resource::<Menu>()
        .init_resource::<Arcade>()
        .init_resource::<Booth>()
        .init_resource::<Shades>()
        .init_resource::<Wardrobe>()
        .add_systems(Startup, (shape::setup, eye, open, hud::raise))
        .add_systems(Update, (tick, menu::run, hands::walk, hands::hold, hands::shades, stage::follow, stage::switch, stage::move_parts, stage::wander, outside::weather, hands::eyes, see).chain())
        .add_systems(Update, (hands::others, people::animate, people::loose_cables).chain().after(hands::hold))
        .add_systems(Update, (booth::shoot, ui::draw, ui::feel, hud::tell, hud::names, hud::pins, hud::photo).chain().after(menu::run))
        .add_systems(Update, (arcade::play, show::draw, show::dance).chain().after(stage::follow).before(hud::tell))
        .add_systems(PostUpdate, (hear, menu::goodbye));
    shots::install(&mut app);
    app.run();
}

fn open(mut session: ResMut<Session>, mut sound: ResMut<Sound>, mut menu: ResMut<Menu>, mut settings: ResMut<Settings>) {
    session.dress(&settings.name.clone(), settings.style);
    let slug = Some(settings.last_studio.clone()).filter(|s| !s.is_empty());
    let (slug, studio) = match slug.as_ref().and_then(|s| save::open(s)) {
        Some(studio) => (slug, studio),
        None => (None, starts::night()),
    };
    let mut studio = studio;
    // (For pictures: another of the first studios, or an empty room somewhere else.)
    if let Some(s) = std::env::var("NIGHTPATCH_START").ok().and_then(|n| starts::ALL.get(n.parse::<usize>().ok()?)).filter(|_| shots::wanted()) {
        studio = (s.1)();
    }
    if let Some(n) = std::env::var("NIGHTPATCH_OUTSIDE").ok().and_then(|n| n.parse().ok()).filter(|_| shots::wanted()) {
        let room = Room { outside: n, ..studio.room.clone() };
        studio = Studio { room, ..Studio::default() };
    }
    let first = slug.is_none();
    menu.move_in(slug, studio, &mut session, &mut sound, &mut settings);
    if first && !shots::wanted() {
        menu.open_help();
    }
}

/// The camera that is this player's eyes (there is another one, for catalogue pictures).
#[derive(Component)]
pub struct Eye;

fn eye(mut commands: Commands) {
    commands.spawn((
        Eye,
        IsDefaultUiCamera,
        Camera3d::default(),
        Camera { hdr: true, ..default() },
        Projection::Perspective(PerspectiveProjection { near: 0.02, far: 3000.0, fov: 65f32.to_radians(), ..default() }),
        Tonemapping::AcesFitted,
        Bloom { intensity: 0.13, ..Bloom::NATURAL },
        Msaa::Sample4,
        bevy::render::view::RenderLayers::from_layers(&[0, outside::LAYER]),
        Transform::from_xyz(0.0, 1.6, 2.0),
    ));
}

/// What the others did, and what they should know.
fn tick(time: Res<Time>, me: Res<Me>, mut session: ResMut<Session>, mut sound: ResMut<Sound>) {
    session.tick(time.delta_secs(), &me.pose(), &mut sound);
}

fn see(mut commands: Commands, mut air: ResMut<Air>, eyes: Query<Entity, With<Eye>>) {
    if air.fresh {
        for e in &eyes {
            if let Some(m) = air.map.clone() {
                commands.entity(e).insert(m);
            }
            match air.fog.clone() {
                Some(f) => drop(commands.entity(e).insert(f)),
                None => drop(commands.entity(e).remove::<DistanceFog>()),
            }
        }
    }
    air.fresh = false;
}

fn hear(time: Res<Time>, me: Res<Me>, mut sound: ResMut<Sound>, eyes: Query<&Transform, With<Eye>>) {
    // (Seen from outside, one still hears from inside one's own head.)
    if let Ok(e) = eyes.single() {
        sound.ears(if me.third { me.eyes() } else { e.translation }, e.rotation);
    }
    sound.pump(time.delta_secs());
}
