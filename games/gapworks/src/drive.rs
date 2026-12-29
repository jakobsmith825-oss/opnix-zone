//! The preview: pick a level, pick a ready-made machine, drive it. Stands in until the
//! workbench and menus have their own screens.

use crate::{play::Play, save::{self, Settings}, scene::{self, Bench, Kit, Moves, Quality, Stage}, scenery, shots};
use bevy::{app::AppExit, core_pipeline::dof::DepthOfField, input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll}, prelude::*, window::{MonitorSelection, PrimaryWindow, WindowMode}};
use oz_brick::{control::{Ctl, Pad}, levels, proven};
use oz_input::bind::Bind;

#[derive(Resource)]
struct Preview {
    settings: Settings,
    level: usize,
    machine: usize,
    play: Option<Play>,
    /// The set or the machine has to be built again.
    stale: bool,
    auto: bool,
    pretty: bool,
    help: bool,
    yaw: f32,
    pitch: f32,
    far: f32,
    focus: Vec3,
    runs: u64,
}

#[derive(Component)]
struct Words(u8);

const PADS: [(GamepadButton, Ctl); 14] = [
    (GamepadButton::South, Ctl::A), (GamepadButton::East, Ctl::B), (GamepadButton::West, Ctl::X), (GamepadButton::North, Ctl::Y),
    (GamepadButton::LeftTrigger, Ctl::LB), (GamepadButton::RightTrigger, Ctl::RB), (GamepadButton::LeftTrigger2, Ctl::LT), (GamepadButton::RightTrigger2, Ctl::RT),
    (GamepadButton::DPadUp, Ctl::DUp), (GamepadButton::DPadDown, Ctl::DDown), (GamepadButton::DPadLeft, Ctl::DLeft), (GamepadButton::DPadRight, Ctl::DRight),
    (GamepadButton::LeftThumb, Ctl::A), (GamepadButton::RightThumb, Ctl::A),
];

pub fn plugin(app: &mut App) {
    if shots::wanted().is_some() { return }
    let level = std::env::args().skip(1).find_map(|a| a.parse().ok()).unwrap_or(1).clamp(1, levels::all().len());
    app.insert_resource(Preview { settings: save::load_settings(), level, machine: 0, play: None, stale: true, auto: false, pretty: true, help: true, yaw: -0.75, pitch: 0.38, far: 62.0, focus: Vec3::ZERO, runs: 0 })
        .add_systems(Startup, words)
        .add_systems(Update, (keys, build, run, look, tell).chain());
}

fn words(mut commands: Commands) {
    for (n, size, node) in [
        (0, 26.0, Node { position_type: PositionType::Absolute, left: Val::Px(20.0), top: Val::Px(16.0), max_width: Val::Percent(60.0), ..default() }),
        (1, 17.0, Node { position_type: PositionType::Absolute, left: Val::Px(20.0), bottom: Val::Px(16.0), ..default() }),
        (2, 40.0, Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), top: Val::Percent(24.0), justify_content: JustifyContent::Center, ..default() }),
    ] {
        commands.spawn((Words(n), Text::default(), TextFont::from_font_size(size), TextColor(Color::WHITE), TextShadow::default(), TextLayout::new_with_justify(if n == 2 { JustifyText::Center } else { JustifyText::Left }), node));
    }
}

fn winners(level: usize) -> Vec<(u8, oz_brick::designs::Design, oz_brick::designs::Style)> {
    proven::all().into_iter().filter(|w| w.0 as usize == level).collect()
}

fn keys(mut p: ResMut<Preview>, keys: Res<ButtonInput<KeyCode>>, pads: Query<&Gamepad>, mut window: Single<&mut Window, With<PrimaryWindow>>, mut exit: EventWriter<AppExit>) {
    let hit = |k: KeyCode| keys.just_pressed(k);
    let pad = |b: GamepadButton| pads.iter().any(|g| g.just_pressed(b));
    let all = levels::all().len();
    let won = p.play.as_ref().is_some_and(|r| r.now.finished[0].is_some());
    let step = if hit(KeyCode::PageDown) || hit(KeyCode::Digit2) || pad(GamepadButton::DPadRight) || won && (hit(KeyCode::Enter) || pad(GamepadButton::South)) { 1 }
        else if hit(KeyCode::PageUp) || hit(KeyCode::Digit1) || pad(GamepadButton::DPadLeft) { all - 1 } else { 0 };
    if step > 0 {
        p.level = (p.level - 1 + step) % all + 1;
        (p.machine, p.stale, p.auto) = (0, true, false);
    }
    if hit(KeyCode::Tab) || pad(GamepadButton::DPadUp) { p.machine += 1; p.stale = true }
    if hit(KeyCode::KeyP) || pad(GamepadButton::DPadDown) { p.auto = !p.auto; p.play = None }
    if hit(KeyCode::KeyR) || pad(GamepadButton::Select) { p.play = None }
    if hit(KeyCode::F2) { p.pretty = !p.pretty; p.stale = true }
    if hit(KeyCode::KeyH) || pad(GamepadButton::Start) { p.help = !p.help }
    if hit(KeyCode::F11) {
        window.mode = if window.mode == WindowMode::Windowed { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed };
    }
    if hit(KeyCode::Escape) { exit.write(AppExit::Success); }
}

/// The set, the machine and the camera, whenever the level or the machine changed.
#[allow(clippy::too_many_arguments)]
fn build(mut commands: Commands, mut p: ResMut<Preview>, mut kit: ResMut<Kit>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>, old: Query<Entity, With<Stage>>) {
    if !p.stale && p.play.is_some() { return }
    let n = p.level;
    let picks = winners(n);
    p.machine %= picks.len();
    let (_, design, style) = picks[p.machine].clone();
    let mut build = design.build(n as u8);
    crate::game::dress(&mut build, (n * 7 + p.machine * 3) as u64);
    p.runs += 1;
    let mut play = Play::new(p.runs, n, vec![(build.clone(), 0.0)], 0, true);
    if p.auto { play.pilot = Some((design, style)) }
    p.focus = play.now.focus[0];
    p.play = Some(play);
    if !p.stale { return }
    p.stale = false;
    for e in &old { commands.entity(e).despawn() }
    let mut b = Bench { meshes: &mut meshes, materials: &mut materials, images: &mut images };
    let level = levels::number(n);
    scene::stage(&mut commands, &mut kit, &mut b, level, n as u32);
    scene::machine(&mut commands, &mut kit, &mut b, &build, 0);
    let eye = scene::eye(&mut b, &scenery::mood(level.place), Quality { bloom: 1.0, miniature: 0.5, shade: p.pretty }, p.far);
    let camera = commands.spawn((Stage, Camera3d::default(), Projection::Perspective(PerspectiveProjection { fov: 0.78, near: 0.5, far: 5000.0, ..default() }), Transform::default(), eye)).id();
    if !p.pretty {
        commands.entity(camera).remove::<(DepthOfField, bevy::pbr::ScreenSpaceAmbientOcclusion)>().insert(Msaa::Sample4);
    }
}

fn run(mut p: ResMut<Preview>, time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>, pads: Query<&Gamepad>, mut moving: Query<(&Moves, &mut Transform)>) {
    let p = &mut *p;
    let mut pad = Pad::default();
    let mut more = |c: Ctl, v: f32| if v > pad.get(c) { pad.set(c, v.min(1.0)) };
    for c in Ctl::ALL {
        if Bind::parse(p.settings.key(c)).is_some_and(|b| b.pressed(&keys, &mouse)) { more(c, 1.0) }
    }
    for g in &pads {
        // The D-pad picks levels here, and the right stick looks around.
        for (b, c) in PADS.iter().filter(|(b, _)| !matches!(b, GamepadButton::DPadUp | GamepadButton::DPadDown | GamepadButton::DPadLeft | GamepadButton::DPadRight)) {
            more(*c, g.get(*b).unwrap_or(0.0).max(g.pressed(*b) as u8 as f32));
        }
        let s = g.left_stick();
        let dead = p.settings.deadzone;
        for (v, c) in [(s.y, Ctl::LUp), (-s.y, Ctl::LDown), (s.x, Ctl::LRight), (-s.x, Ctl::LLeft)] {
            if v > dead { more(c, (v - dead) / (1.0 - dead)) }
        }
    }
    let Some(play) = &mut p.play else { return };
    play.advance(time.delta_secs(), pad);
    play.events.clear();
    if play.now.fell[0] && play.over > 1.6 {
        p.play = None;
        return;
    }
    scene::follow(&play.blend(), &mut moving);
}

fn look(mut p: ResMut<Preview>, time: Res<Time>, keys: Res<ButtonInput<MouseButton>>, motion: Res<AccumulatedMouseMotion>, wheel: Res<AccumulatedMouseScroll>, pads: Query<&Gamepad>, mut eye: Query<(&mut Transform, Option<&mut DepthOfField>), With<Camera3d>>) {
    let dt = time.delta_secs();
    if keys.pressed(MouseButton::Left) || keys.pressed(MouseButton::Right) {
        p.yaw -= motion.delta.x * 0.005;
        p.pitch += motion.delta.y * 0.005;
    }
    for g in &pads {
        let s = g.right_stick();
        if s.length() > 0.15 { p.yaw -= s.x * 2.2 * dt; p.pitch -= s.y * 1.6 * dt }
    }
    let notches = wheel.delta.y / if wheel.unit == bevy::input::mouse::MouseScrollUnit::Pixel { 60.0 } else { 1.0 };
    p.far = (p.far * 0.9_f32.powf(notches)).clamp(18.0, 140.0);
    p.pitch = p.pitch.clamp(0.05, 1.4);
    // Behind the scenery on the far side there is nothing to see.
    p.yaw = p.yaw.clamp(-1.9, 1.5);
    let Some(play) = &p.play else { return };
    let want = play.blend().focus[0].max(vec3(-60.0, -16.0, -20.0));
    p.focus = p.focus.lerp(want, 1.0 - (-7.0 * dt).exp());
    let out = vec3(p.yaw.sin() * p.pitch.cos(), p.pitch.sin(), p.yaw.cos() * p.pitch.cos());
    let look = p.focus + vec3(6.0, 1.0, 0.0);
    for (mut at, dof) in &mut eye {
        *at = Transform::from_translation(look + out * p.far).looking_at(look, Vec3::Y);
        if let Some(mut d) = dof { d.focal_distance = p.far }
    }
}

fn tell(p: Res<Preview>, mut words: Query<(&Words, &mut Text)>) {
    let Some(play) = &p.play else { return };
    let level = levels::number(p.level);
    for (w, mut text) in &mut words {
        let say = match w.0 {
            0 => format!("{} of {}   {}   ({})\n{}\nMachine {} of {}{}   {:.1} s", p.level, levels::all().len(), level.name, level.place.name(), level.blurb, p.machine + 1, winners(p.level).len(), if p.auto { ", driving itself" } else { "" }, play.now.finished[0].unwrap_or(play.now.time)),
            1 if p.help => "Keyboard   W/S drive, A/D steer, Space/F arm or hook out and in, G/V extra\n1/2 level   Tab other machine   R restart   P watch it drive itself\nMouse drag looks around, wheel zooms   F2 faster picture   F11 full screen   H hide this   Esc quit\n\nController   left stick or triggers drive, right stick looks, A/B arm\nD-pad left/right level, up machine, down watch   Back restarts   Start hides this".into(),
            1 => String::new(),
            _ => match (play.now.finished[0], play.now.fell[0]) {
                (Some(t), _) => format!("Made it in {t:.1} seconds!   {} of 3 stars\nEnter or A for the next level", level.stars(t, play.builds[0].parts.len())),
                (_, true) => "Down it goes...".into(),
                _ => String::new(),
            },
        };
        if text.0 != say { text.0 = say }
    }
}
