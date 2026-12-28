//! Drives the game from a script, for pictures and for checking screens without hands:
//! `SLIPSTONE_SCRIPT="wait 1; key Enter; shot title" SLIPSTONE_SHOTS=dir slipstone`.
//! One frame is a thirtieth of a second here however long it takes to draw.

use crate::{
    campaign,
    controls::Hold,
    level::Level,
    race::{Launch, Racer, Source, demo_pilot},
    save::Settings,
};
use bevy::{
    input::{InputSystem, gamepad::{RawGamepadAxisChangedEvent, RawGamepadButtonChangedEvent, RawGamepadEvent}},
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured},
    time::TimeUpdateStrategy,
};
use oz_input::bind::KEYS;
use std::{collections::VecDeque, path::PathBuf, time::Duration};

#[derive(Resource)]
struct Script {
    steps: VecDeque<Vec<String>>,
    wait: u32,
    held: Vec<(KeyCode, u32)>,
    dir: PathBuf,
}

pub fn install(app: &mut App) {
    let Ok(script) = std::env::var("SLIPSTONE_SCRIPT") else { return };
    let steps = script.split(';').map(|s| s.split_whitespace().map(String::from).collect::<Vec<_>>()).filter(|s| !s.is_empty()).collect();
    let dir = std::env::var_os("SLIPSTONE_SHOTS").map_or_else(|| PathBuf::from("."), PathBuf::from);
    app.insert_resource(Script { steps, wait: 5, held: Vec::new(), dir })
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(1.0 / 30.0)))
        .add_systems(PreUpdate, play.after(InputSystem).before(crate::controls::read_menu));
}

fn play(
    mut commands: Commands,
    mut script: ResMut<Script>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut launch: EventWriter<Launch>,
    mut racers: Query<&mut Racer>,
    mut settings: ResMut<Settings>,
    mut exit: EventWriter<AppExit>,
    mut plug: EventWriter<bevy::input::gamepad::GamepadConnectionEvent>,
    mut keyboard: EventWriter<bevy::input::keyboard::KeyboardInput>,
    windows: Query<Entity, With<Window>>,
) {
    let mut up = Vec::new();
    for (key, left) in &mut script.held {
        *left = left.saturating_sub(1);
        if *left == 0 {
            up.push(*key);
        }
    }
    script.held.retain(|(_, left)| *left > 0);
    for key in up {
        keys.release(key);
    }
    if script.wait > 0 {
        script.wait -= 1;
        return;
    }
    let Some(step) = script.steps.pop_front() else {
        exit.write(AppExit::Success);
        return;
    };
    let word = |i: usize| step.get(i).map_or("", String::as_str);
    let number = |i: usize| word(i).parse::<f32>().unwrap_or(0.0);
    let named = |name: &str| if name == "Escape" { Some(KeyCode::Escape) } else { KEYS.iter().find(|(k, _)| format!("{k:?}").eq_ignore_ascii_case(name)).map(|(k, _)| *k) };
    match word(0) {
        "wait" => script.wait = (number(1) * 30.0) as u32,
        // `key Enter`, or held: `key KeyW 2`.
        "key" => {
            if let Some(key) = named(word(1)) {
                keys.press(key);
                script.held.push((key, (number(2) * 30.0) as u32 + 1));
                if number(2) == 0.0 {
                    script.wait = 2;
                }
            } else {
                error!("no key called {}", word(1));
            }
        }
        "type" => {
            if let Ok(window) = windows.single() {
                for c in word(1).chars() {
                    keyboard.write(bevy::input::keyboard::KeyboardInput { key_code: KeyCode::F24, logical_key: bevy::input::keyboard::Key::Character(c.to_string().into()), state: bevy::input::ButtonState::Pressed, text: Some(c.to_string().into()), repeat: false, window });
                }
            }
            script.wait = 2;
        }
        "pad" => {
            let gamepad = commands.spawn(Name::new("Xbox pad")).id();
            plug.write(bevy::input::gamepad::GamepadConnectionEvent { gamepad, connection: bevy::input::gamepad::GamepadConnection::Connected { name: "Xbox pad".into(), vendor_id: Some(0x045e), product_id: None } });
            commands.insert_resource(FakePad(gamepad));
            script.wait = 2;
        }
        // `hold`: a button without waiting for it to come up.
        "button" | "hold" | "stick" | "rstick" => {
            let step = step.clone();
            let hold = if step[0] == "hold" { 0.1 } else if step[0] == "button" { number(2) } else { number(3) };
            script.wait = (hold * 30.0) as u32 + 1;
            commands.queue(move |world: &mut World| {
                let Some(FakePad(gamepad)) = world.get_resource::<FakePad>().copied() else { return };
                let f = |i: usize| step.get(i).and_then(|s| s.parse::<f32>().ok()).unwrap_or(0.0);
                if step[0] == "button" || step[0] == "hold" {
                    let Some(button) = oz_input::pad::button_named(&step[1]) else { return };
                    world.send_event(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(gamepad, button, 1.0)));
                    world.resource_mut::<Lift>().0.push((gamepad, button, (f(2) * 30.0) as u32 + 1));
                } else {
                    let axes = if step[0] == "stick" { [GamepadAxis::LeftStickX, GamepadAxis::LeftStickY] } else { [GamepadAxis::RightStickX, GamepadAxis::RightStickY] };
                    for (axis, v) in axes.into_iter().zip([f(1), f(2)]) {
                        world.send_event(RawGamepadEvent::Axis(RawGamepadAxisChangedEvent::new(gamepad, axis, v)));
                    }
                }
            });
        }
        // `level 7`, with a pilot at the wheel; `level 7 2` for two of them.
        "level" => {
            let index = number(1) as usize % campaign::all().len();
            let count = (number(2) as usize).max(1);
            let level: Level = campaign::all()[index].level.clone();
            launch.write(Launch { source: Source::Campaign(index), level, players: vec![Hold::Anything; count], from: None, again: false });
            script.wait = 3;
        }
        "pilot" => {
            for mut racer in &mut racers {
                let name = campaign::all()[number(1) as usize % campaign::all().len()].level.clone();
                racer.pilot = demo_pilot(&name);
                let nerve = 0.9 + racer.seat.unwrap_or(0) as f32 * 0.1;
                if let Some(pilot) = &mut racer.pilot {
                    pilot.nerve = nerve;
                }
                racer.run.ticks = 1;
            }
            commands.queue(|world: &mut World| {
                let mut run = world.resource_mut::<crate::race::Run>();
                if run.phase == crate::race::Phase::Ready {
                    run.phase = crate::race::Phase::Going;
                }
            });
        }
        // `edit 7`: a campaign level in the editor (a copy).
        "edit" => {
            let level = campaign::all()[number(1) as usize % campaign::all().len()].level.clone();
            commands.queue(move |world: &mut World| {
                world.send_event(crate::editor::Edit { file: "shot".into(), level });
            });
            script.wait = 3;
        }
        // `parts 0`: a row of new parts to look at, in the editor.
        "parts" => {
            use crate::level::{Kind as K, Level, Piece, Skin};
            let world = number(1) as u8;
            let mut level = Level { name: "PARTS".into(), world, pieces: Vec::new(), ..default() };
            let kinds = [K::Corkscrew, K::Kicker, K::Funnel, K::Rails, K::Lift, K::Carousel, K::Flipper, K::Swing, K::Pusher, K::Piano, K::Roller, K::Door, K::Smash, K::Trampoline, K::Saw, K::Key];
            for (i, kind) in kinds.into_iter().enumerate() {
                level.pieces.push(Piece::new(kind, IVec3::new((i as i32 % 4) * 40 - 60, 0, -(i as i32 / 4) * 50)));
            }
            for (i, skin) in Skin::ALL.into_iter().enumerate() {
                level.pieces.push(Piece { skin, ..Piece::new(K::Box, IVec3::new(i as i32 * 9 - 63, 0, 30)) });
            }
            for n in 0..7 {
                let mut p = Piece::new(K::Power, IVec3::new(n as i32 * 9 - 27, 0, 30));
                p.p[0] = n;
                level.pieces.push(p);
            }
            level.pieces.push(Piece::new(K::Start, IVec3::new(0, 0, 44)));
            commands.queue(move |world: &mut World| {
                world.send_event(crate::editor::Edit { file: "shot".into(), level });
            });
            script.wait = 3;
        }
        "marble" => {
            settings.marbles[number(1) as usize % 4] = number(2) as u8;
            settings.trails[number(1) as usize % 4] = number(3) as u8;
        }
        "shot" => {
            // (A plain bitmap: the game itself never needs a picture format.)
            let path = script.dir.join(format!("{}.ppm", word(1)));
            commands.spawn(Screenshot::primary_window()).observe(move |shot: Trigger<ScreenshotCaptured>| {
                let Ok(picture) = shot.event().0.clone().try_into_dynamic() else { return };
                let picture = picture.to_rgb8();
                let mut bytes = format!("P6 {} {} 255\n", picture.width(), picture.height()).into_bytes();
                bytes.extend(picture.as_raw());
                if let Err(e) = std::fs::write(&path, bytes) {
                    error!("{}: {e}", path.display());
                }
            });
            script.wait = 4;
        }
        other => error!("the script has no {other:?}"),
    }
}

#[derive(Resource, Clone, Copy)]
struct FakePad(Entity);

#[derive(Resource, Default)]
pub struct Lift(Vec<(Entity, GamepadButton, u32)>);

pub fn lift(mut lift: ResMut<Lift>, mut raw: EventWriter<RawGamepadEvent>) {
    for (pad, button, left) in &mut lift.0 {
        *left = left.saturating_sub(1);
        if *left == 0 {
            raw.write(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(*pad, *button, 0.0)));
        }
    }
    lift.0.retain(|l| l.2 > 0);
}
