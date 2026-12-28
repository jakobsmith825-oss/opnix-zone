//! What the buttons mean in a shooter. `oz_input` reads the keyboard, mouse and pads and
//! shapes the sticks; this turns them into one [`Controls`] resource through the player's
//! bindings, and that into the local player's input.
//!
//! | Action          | Keyboard / mouse        | Gamepad                     |
//! |-----------------|-------------------------|-----------------------------|
//! | Move / look     | WASD / mouse            | left / right stick          |
//! | Fire / aim      | LMB / RMB               | RT / LT                     |
//! | Reload / use    | R / F                   | X                           |
//! | Jump / vault    | Space                   | A                           |
//! | Sprint          | Shift                   | click left stick            |
//! | Crouch / prone  | C tap / C hold, Z       | B tap / B hold              |
//! | Stabilize scope | Shift while scoped      | click left stick while scoped |
//! | Melee           | E                       | click right stick           |
//! | Weapons         | 1-9, wheel              | Y                           |
//! | Take / leave cover | Q (near a wall)      | LB                          |
//! | Gear            | hold G to cook, release to throw, R puts the pin back | hold RB |
//! | Killstreak      | 8                       | D-pad right                 |
//! | Inspect weapon  | I                       | D-pad up                    |
//! | Class / scores  | L / hold Tab            | D-pad down / hold Back      |
//! | Chat / spectate | T / V                   | -                           |
//! | Pause / back    | Esc                     | Start / B                   |
//! | Menus           | arrows, Enter, mouse    | D-pad or stick, A, LB / RB for tabs |
//!
//! Everything but the sticks and menu buttons can be changed in SETTINGS > CONTROLS (see `bindings`).

use crate::{ClientSet, bindings::{Action, Bind, Bindings, Slot}, settings::Settings, ui::Screen};
use bevy::{
    prelude::*,
    window::{CursorGrabMode, PrimaryWindow},
};
use oz_core::arsenal::resolve;
use oz_input::{Curve, Devices, Direction, LookStick, PadFamily, Press, Rumble, shape};
use oz_sim::prelude::*;

/// Menu navigation, valid for exactly one frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct UiNav {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub accept: bool,
    pub back: bool,
    pub tab_prev: bool,
    pub tab_next: bool,
}

#[derive(Resource, Clone, Debug, Default)]
pub struct Controls {
    pub movement: Vec2,
    /// Yaw / pitch change for this frame, in radians.
    pub look: Vec2,
    pub fire: bool,
    pub fire_pressed: bool,
    pub aim: bool,
    pub aim_pressed: bool,
    pub zoom_pressed: bool,
    pub reload: bool,
    pub reload_pressed: bool,
    pub jump: bool,
    pub jump_pressed: bool,
    pub sprint: bool,
    pub sprint_pressed: bool,
    /// Crouch button (C / pad B) held: tap and hold mean different things (see `drive_player`).
    pub crouch_held: bool,
    /// Gun-butt strike this frame.
    pub melee: bool,
    /// Take-cover button held.
    pub cover_held: bool,
    /// Screw the suppressor on or off (tap D-pad up / U).
    pub suppressor: bool,
    /// Switch the flashlight (D-pad down / H).
    pub flashlight: bool,
    pub use_target: crate::use_action::UseTarget,
    pub give_up: bool,
    pub give_up_progress: f32,
    pub interact: bool,
    /// Use held down (planting or defusing a bomb).
    pub interact_held: bool,
    /// Toggle crouch this frame.
    pub crouch: bool,
    /// Toggle prone this frame.
    pub prone: bool,
    /// Throw / use equipment (held).
    pub gear: bool,
    pub inspect: bool,
    /// Open the loadout screen (versus modes).
    pub loadout: bool,
    /// Show the scoreboard (held).
    pub scoreboard: bool,
    /// Open text chat.
    pub chat: bool,
    /// Take or leave cover this frame.
    pub cover: bool,
    /// Call in a killstreak reward this frame.
    pub killstreak: bool,
    pub comms_pressed: bool,
    pub comms_held: bool,
    pub weapon_step: i32,
    pub weapon_slot: Option<u8>,
    pub pause: bool,
    pub ui: UiNav,
    /// The most recently used device, so prompts can show the right button names.
    pub gamepad: bool,
    /// Whose names that pad's buttons go by.
    pub family: PadFamily,
}

impl Controls {
    /// The button for `action` on the device in hand.
    pub fn prompt(&self, bindings: &Bindings, action: Action) -> String {
        if self.gamepad { bindings.pad_label(action, self.family) } else { bindings.label(action) }
    }

    /// A line of menu help: the first on a pad (in Xbox names, put into this pad's), else the second.
    pub fn hint(&self, pad: &str, keys: &str) -> String {
        if self.gamepad { self.family.hint(pad) } else { keys.into() }
    }
}

/// Label for the system that fills [`Controls`]; UI systems run after it.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReadDevices;

/// Label for the system that turns controls into the local `PlayerInput`.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct DrivePlayer;

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Controls>()
            .init_resource::<crate::use_action::UseContext>()
            .add_systems(OnExit(MatchPhase::Active), |mut context: ResMut<crate::use_action::UseContext>| *context = default())
            .add_systems(Update, crate::use_action::find.before(ReadDevices).in_set(ClientSet::Input).run_if(in_state(MatchPhase::Active)))
            .init_resource::<Steady>()
            .add_systems(Update, (read_devices.in_set(ReadDevices), grab_cursor, drive_player.in_set(DrivePlayer).run_if(in_state(MatchPhase::Active))).chain().in_set(ClientSet::Input))
            .add_systems(Update, rumble.in_set(ClientSet::Present).run_if(in_state(MatchPhase::Active)));
    }
}

/// Seconds the suppressor button is held before it works the flashlight instead.
const HOLD_FOR_LIGHT: f32 = 0.4;

/// What the buttons were doing before this frame.
#[derive(Default)]
struct Held {
    aim_latch: bool,
    suppressor: Press,
    look: LookStick,
    pad_use: crate::use_action::UsePress,
    key_use: crate::use_action::UsePress,
}

#[allow(clippy::too_many_arguments)]
fn read_devices(
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    devices: Res<Devices>,
    screen: Res<Screen>,
    content: Option<Res<Content>>,
    local: Query<(&Health, &Arsenal), With<LocalPlayer>>,
    context: Res<crate::use_action::UseContext>,
    mut controls: ResMut<Controls>,
    mut held: Local<Held>,
) {
    let (d, binds, dt) = (&*devices, &settings.bindings, time.delta_secs());
    let mut c = Controls { gamepad: d.is_pad(), family: d.family, ..default() };
    let down = |action| binds.0.down(d, action);
    let hit = |action| binds.0.hit(d, action);
    let pad_down = |action| binds.down(d, action, Slot::Pad);
    let pad_hit = |action| binds.hit(d, action, Slot::Pad);

    let keys = Vec2::new((down(Action::Right) as i8 - down(Action::Left) as i8) as f32, (down(Action::Forward) as i8 - down(Action::Back) as i8) as f32);
    let stick = shape(d.left, settings.move_deadzone);
    c.movement = if stick.length() > keys.length() { stick } else { keys }.clamp_length_max(1.0);

    if settings.toggle_aim && *screen == Screen::None && local.single().is_ok_and(|(health, _)| health.alive()) {
        held.aim_latch ^= hit(Action::Aim);
    } else {
        held.aim_latch = false;
    }
    c.aim = if settings.toggle_aim { held.aim_latch } else { down(Action::Aim) };
    c.aim_pressed = hit(Action::Aim);

    // Mouse and stick add up, so either works at any moment.
    let ads = if c.aim { settings.ads_sensitivity } else { 1.0 };
    held.look.deadzone = settings.look_deadzone;
    held.look.curve = if settings.dynamic_curve { Curve::Dynamic } else { Curve::Squared };
    held.look.boost = if settings.dynamic_curve && !c.aim { 0.35 } else { 0.0 };
    let turn = held.look.turn(d.right, settings.sensitivity * ads * if c.aim { 0.45 } else { 1.0 }, dt);
    c.look = d.mouse * 0.0022 * settings.sensitivity * ads + turn;
    if settings.invert_y {
        c.look.y = -c.look.y;
    }

    c.fire = down(Action::Fire);
    c.fire_pressed = hit(Action::Fire);
    c.zoom_pressed = hit(Action::ScopeZoom);
    c.reload = down(Action::Reload);
    c.reload_pressed = hit(Action::Reload);
    c.jump = down(Action::Jump);
    c.jump_pressed = hit(Action::Jump);
    c.sprint = down(Action::Sprint);
    c.sprint_pressed = hit(Action::Sprint);
    // Tap to crouch, hold to go prone: worked out in `drive_player`.
    c.crouch_held = down(Action::Crouch);
    c.crouch = binds.hit(d, Action::Crouch, Slot::Keys);
    c.prone = hit(Action::Prone);
    c.melee = hit(Action::Melee);
    c.cover = hit(Action::Cover);
    c.cover_held = down(Action::Cover);
    c.gear = down(Action::Gear);
    c.inspect = hit(Action::Inspect);
    c.loadout = hit(Action::Loadout);
    c.scoreboard = down(Action::Scoreboard);
    c.chat = hit(Action::Chat);
    c.killstreak = hit(Action::Killstreak);
    c.comms_pressed = hit(Action::TeamComms);
    c.comms_held = down(Action::TeamComms);
    c.flashlight = hit(Action::Flashlight);
    c.suppressor = binds.hit(d, Action::Suppressor, Slot::Keys);
    // On the pad one button does both: a tap for the suppressor, a hold for the flashlight.
    held.suppressor.update(pad_down(Action::Suppressor), pad_hit(Action::Suppressor), dt);
    if binds.get(Action::Flashlight, Slot::Pad).is_some() {
        c.suppressor |= pad_hit(Action::Suppressor);
    } else {
        c.suppressor |= held.suppressor.tapped(HOLD_FOR_LIGHT);
        c.flashlight |= held.suppressor.reached(HOLD_FOR_LIGHT, dt);
    }
    c.pause = d.key(KeyCode::Escape) || d.hit(Bind::Pad(GamepadButton::Start));
    c.weapon_step = i32::from(hit(Action::NextWeapon)) - d.scroll as i32;
    let digits = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9];
    c.weapon_slot = digits.iter().position(|code| d.key(*code)).map(|i| i as u8);
    c.ui = UiNav {
        up: d.nav.step == Some(Direction::Up),
        down: d.nav.step == Some(Direction::Down),
        left: d.nav.step == Some(Direction::Left),
        right: d.nav.step == Some(Direction::Right),
        accept: d.nav.accept,
        back: d.nav.back || d.hit(Bind::Pad(GamepadButton::Start)),
        tab_prev: d.nav.tab_prev,
        tab_next: d.nav.tab_next,
    };

    let used = pad_hit(Action::Interact);
    let zoom_available = used && c.aim && *screen == Screen::None && content.as_ref().is_some_and(|content| {
        local.single().is_ok_and(|(health, arsenal)| {
            health.alive() && arsenal.reload <= 0.0 && content.weapons.get(usize::from(arsenal.current))
                .zip(arsenal.state()).is_some_and(|(def, weapon)| !resolve(def, weapon, &content.attachments).zoom_steps.is_empty())
        })
    });
    held.key_use.route(binds.down(d, Action::Interact, Slot::Keys), binds.hit(d, Action::Interact, Slot::Keys), &context, false, false, dt, &mut c);
    held.pad_use.route(pad_down(Action::Interact), used, &context, true, zoom_available, dt, &mut c);
    *controls = c;
}

fn rumble(
    settings: Res<Settings>,
    role: Res<NetRole>,
    local: Query<(&Player, &Transform), With<LocalPlayer>>,
    mut events: EventReader<FxEvent>,
    mut rumble: ResMut<Rumble>,
) {
    rumble.level = settings.vibration;
    let Ok((player, transform)) = local.single() else {
        events.clear();
        return;
    };
    for event in events.read() {
        let strength = match event {
            FxEvent::Hurt { player: victim, strength } if *victim == player.id => crate::fx::hit_weight(*strength) * 0.65,
            FxEvent::Shot { by, local, .. } if *by == player.id && (*role != NetRole::Client || *local) => 0.22,
            FxEvent::Explosion { at, radius } => (1.0 - transform.translation.distance(*at) / (radius * 4.0).max(1.0)).clamp(0.0, 1.0) * 0.8,
            _ => 0.0,
        };
        if strength > 0.0 {
            rumble.kick(strength, strength * 0.7, if strength > 0.4 { 0.115 } else { 0.05 });
        }
    }
}

/// The mouse is captured only while actually playing.
fn grab_cursor(
    screen: Res<Screen>, phase: Res<State<MatchPhase>>, target: Res<crate::juice::StreakTarget>,
    controls: Res<Controls>, mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    let Ok(mut window) = windows.single_mut() else {
        return;
    };
    let playing = *phase.get() == MatchPhase::Active && *screen == Screen::None && window.focused
        && (!target.map_open() || controls.gamepad);
    let wanted = if playing { CursorGrabMode::Locked } else { CursorGrabMode::None };
    if window.cursor_options.grab_mode != wanted {
        window.cursor_options.grab_mode = wanted;
        window.cursor_options.visible = !playing;
    }
}

/// Seconds the crouch button must be held to go prone (or, from prone, stand).
const HOLD_FOR_PRONE: f32 = 0.32;

/// Scope stabilizing, for the HUD: a robot locks its servos and the sway slows to a stop.
#[derive(Resource, Default, Clone, Copy, Debug)]
pub struct Steady {
    /// Seconds of lock left right now (0 = not stabilizing).
    pub left: f32,
    /// How long this lock lasts in total.
    pub total: f32,
    /// Seconds until the servos can lock again.
    pub cooldown: f32,
    /// 0 = swaying freely, 1 = locked still.
    pub hold: f32,
}

impl Steady {
    /// How long a lock lasts: longer braced low.
    pub fn duration(stance_now: u8) -> f32 {
        [2.5, 4.0, 6.0][(stance_now as usize).min(2)]
    }
}

/// Client-side state behind [`drive_player`]: stance toggles and scope sway.
#[derive(Default)]
struct Body {
    stance: u8,
    hold_fire: bool,
    sway_time: f32,
    sway: Vec2,
    /// How long the crouch button has been down, and whether this press already acted.
    crouch_for: f32,
    crouch_done: bool,
    crouch_was: bool,
    crouch_from: u8,
    /// X vaulted: no reload from that same press.
    recoil: oz_sim::player::AimRecoil,
}

/// Stance from the crouch button. Each press does exactly one thing however long it is held,
/// so nothing flickers or repeats:
///
/// | stance when pressed | tap        | hold        |
/// |---------------------|------------|-------------|
/// | standing            | crouch (at once) | prone |
/// | crouching           | stand      | prone       |
/// | prone               | crouch     | stand       |
///
/// The prone key toggles between prone and crouching.
fn stance_from_buttons(body: &mut Body, held: bool, prone_pressed: bool, dt: f32) {
    if held && !body.crouch_was {
        body.crouch_for = 0.0;
        body.crouch_done = false;
        body.crouch_from = body.stance;
        if body.stance == stance::STAND {
            body.stance = stance::CROUCH;
        }
    }
    if held && !body.crouch_done {
        body.crouch_for += dt;
        if body.crouch_for >= HOLD_FOR_PRONE {
            body.crouch_done = true;
            body.stance = if body.crouch_from == stance::PRONE { stance::STAND } else { stance::PRONE };
        }
    }
    if !held && body.crouch_was && !body.crouch_done {
        body.crouch_done = true;
        match body.crouch_from {
            stance::CROUCH => body.stance = stance::STAND,
            stance::PRONE => body.stance = stance::CROUCH,
            _ => {}
        }
    }
    body.crouch_was = held;
    if prone_pressed {
        body.stance = if body.stance == stance::PRONE { stance::CROUCH } else { stance::PRONE };
    }
}

/// Turns [`Controls`] into the local player's [`PlayerInput`].
#[allow(clippy::too_many_arguments)]
fn drive_player(
    time: Res<Time>,
    controls: Res<Controls>,
    screen: Res<Screen>,
    settings: Res<Settings>,
    content: Res<Content>,
    placing: Res<crate::stations::Placement>,
    (map, statics): (Res<Map>, Res<Statics>),
    mut steady: ResMut<Steady>,
    (killcam, spectate): (Res<crate::killcam::KillCam>, Res<crate::spectate::Spectate>),
    (role, prediction): (Res<NetRole>, Res<crate::predict::Prediction>),
    mut players: Query<(Entity, &Transform, &mut PlayerInput, &Arsenal, &Health, &Mover), With<LocalPlayer>>,
    mut body: Local<Body>,
    mut whose: Local<Option<Entity>>,
) {
    let Ok((entity, transform, mut input, arsenal, health, mover)) = players.single_mut() else {
        return;
    };
    // Down with a kill cam coming or playing: the host holds our respawn until it is over.
    let watching = !health.alive() && killcam.holds_respawn();
    if input.watching != watching {
        input.watching = watching;
    }
    input.reload_mode = settings.reload_mode;
    if !arsenal.owns(usize::from(input.weapon)) {
        input.weapon = arsenal.current;
        input.zoom_step = 0;
    }
    // A new match (or a rejoin) is a new body: nothing carries over - not a crouch, not a held trigger.
    if *whose != Some(entity) {
        *whose = Some(entity);
        *body = Body { hold_fire: true, crouch_was: controls.crouch_held, ..default() };
        *steady = Steady::default();
        input.stance = stance::STAND;
        input.lean = 0;
        input.cover = 0;
    }
    // The pause menu (or settings opened from it): when everyone has it open, the match pauses.
    let paused = matches!(*screen, Screen::Pause) || screen.is_settings();
    if input.paused != paused {
        input.paused = paused;
    }
    if *screen != Screen::None || !health.alive() || killcam.playing() || spectate.enabled {
        // A menu is open (or we are down): stand still, keep looking where we were.
        input.movement = Vec2::ZERO;
        input.buttons = 0;
        input.interact = false;
        // The click that closes a menu must not also fire the gun.
        body.hold_fire = true;
        body.crouch_was = controls.crouch_held;
        if !health.alive() {
            body.stance = stance::STAND;
            input.stance = stance::STAND;
            *steady = Steady::default();
        }
        return;
    }
    if !controls.fire {
        body.hold_fire = false;
    }
    let dt = time.delta_secs();

    stance_from_buttons(&mut body, controls.crouch_held, controls.prone, dt);
    // Sprinting gets you up.
    if controls.sprint && controls.movement.y > 0.3 && !controls.aim {
        body.stance = stance::STAND;
    }
    // Jump from low: vault whatever is in front if there is something, else stand up.
    let mut jump = controls.jump && body.stance == stance::STAND;
    if controls.jump_pressed && body.stance != stance::STAND && mover.vault.is_none() {
        let wish = Quat::from_rotation_y(input.yaw) * Vec3::new(controls.movement.x, 0.0, -controls.movement.y);
        let dir = if wish.length() > 0.2 { wish } else { Quat::from_rotation_y(input.yaw) * Vec3::NEG_Z };
        if body.stance == stance::CROUCH && oz_sim::player::vault_target(&map, &statics, transform.translation, dir).is_some() {
            jump = true;
        }
        body.stance = stance::STAND;
    }
    if mover.vault.is_some() {
        body.stance = stance::STAND;
    }
    input.stance = body.stance;

    // Leaning out is cover's job (see `cover`).
    input.lean = 0;

    input.movement = controls.movement;
    let mut look = controls.look;
    let stats = content.weapons.get(arsenal.current as usize).zip(arsenal.state()).map(|(def, state)| resolve(def, state, &content.attachments));
    let zoom_steps = stats.as_ref().map_or(0, |stats| stats.zoom_steps.len());
    if zoom_steps == 0 {
        input.zoom_step = 0;
    } else if controls.zoom_pressed && controls.aim && arsenal.reload <= 0.0 && input.weapon == arsenal.current {
        input.zoom_step = ((usize::from(input.zoom_step) + 1) % zoom_steps) as u8;
    }
    // Through magnified glass the view turns slower, so higher zoom stays steerable: past
    // a 3x the look scales with the square root of how far the optic narrows the view.
    if controls.aim {
        let zoom = stats.map_or(1.0, |stats| {
            let fov = stats.ads_fov_at(input.zoom_step).clamp(1.0, 34.0);
            ((fov * 0.5).to_radians().tan() / 17f32.to_radians().tan()).sqrt()
        });
        look *= zoom;
    }

    // Apply the weapon's recoil to gameplay aim.
    let shots = if *role == NetRole::Client { prediction.total } else { arsenal.shots };
    look = body.recoil.step(shots, arsenal.current,
        || content.weapons.get(arsenal.current as usize).zip(stats).map(|(def, s)| {
            (def.class, s.with_support(input.brace_support(mover.speed, mover.grounded)).recoil)
        }), input.stance, controls.aim, dt, (look, controls.look.y));

    // Magnified optics sway settles when the operator braces the scope.
    let scoped = controls.aim && stats.is_some_and(|s| s.scope > 0) && arsenal.reload <= 0.0;
    steady.cooldown = (steady.cooldown - dt).max(0.0);
    if scoped {
        if controls.sprint_pressed && steady.left <= 0.0 && steady.cooldown <= 0.0 {
            steady.total = Steady::duration(body.stance);
            steady.left = steady.total;
        }
        if steady.left > 0.0 {
            steady.left -= dt;
            if steady.left <= 0.0 {
                steady.left = 0.0;
                steady.cooldown = 2.0;
            }
        }
        let wanted = if steady.left > 0.0 { 1.0 } else { 0.0 };
        steady.hold += (wanted - steady.hold) * (1.0 - (-dt * 6.0).exp());
        let amplitude = [0.012, 0.006, 0.0025][body.stance.min(2) as usize] * if stats.is_some_and(|s| s.scope == 1) { 0.5 } else { 1.0 };
        // Slowing the sway's clock (rather than shrinking it) is what keeps the aim from moving.
        body.sway_time += dt * (1.0 - steady.hold);
        let t = body.sway_time;
        let sway = Vec2::new((t * 0.8).sin() + 0.4 * (t * 2.1).sin(), 0.5 * (t * 1.6).sin() + 0.3 * (t * 0.7).cos()) * amplitude;
        look += sway - body.sway;
        body.sway = sway;
    } else {
        body.sway = Vec2::ZERO;
        if steady.left > 0.0 {
            steady.left = 0.0;
            steady.cooldown = 1.0;
        }
        steady.hold = 0.0;
    }
    let holding = scoped;
    input.yaw = (input.yaw - look.x).rem_euclid(std::f32::consts::TAU);
    input.pitch = (input.pitch - look.y).clamp(-1.45, 1.45);

    let building = placing.kind.is_some();
    let mut held = 0;
    for (on, bit) in [
        (controls.fire && !building && !body.hold_fire, buttons::FIRE),
        (controls.aim && !building, buttons::AIM),
        (controls.reload && !building, buttons::RELOAD),
        (jump, buttons::JUMP),
        // Shift steadies the scope instead of sprinting while aiming.
        (controls.sprint && !holding, buttons::SPRINT),
        (controls.gear && !building, buttons::GEAR),
        (controls.melee && !building, buttons::MELEE),
    ] {
        if on {
            held |= bit;
        }
    }
    input.buttons = held;
    input.interact = controls.interact_held && matches!(controls.use_target, crate::use_action::UseTarget::Revive(_) | crate::use_action::UseTarget::Bomb);

    // Weapon selection only ever lands on owned weapons.
    let before = input.weapon;
    let owned: Vec<u8> = (0..arsenal.weapons.len() as u8).filter(|i| arsenal.owns(*i as usize)).collect();
    if let Some(slot) = controls.weapon_slot.and_then(|slot| owned.get(slot as usize)) {
        input.weapon = *slot;
    } else if controls.weapon_step != 0 && !owned.is_empty() {
        let at = owned.iter().position(|i| *i == input.weapon).unwrap_or(0) as i32;
        input.weapon = owned[(at + controls.weapon_step).rem_euclid(owned.len() as i32) as usize];
    } else if settings.auto_swap && input.weapon == arsenal.current
        && let Some(backup) = arsenal.backup_on_empty(&content.weapons)
    {
        input.weapon = backup;
    }
    if input.weapon != before {
        input.zoom_step = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pad_x_cycles_zoom_without_reloading_or_using_until_released() {
        let mut x = crate::use_action::UsePress::default();
        let context = crate::use_action::UseContext { player: Some(Entity::PLACEHOLDER), ..default() };
        let mut controls = Controls::default();
        x.route(true, true, &context, true, true, 0.02, &mut controls);
        assert!(controls.zoom_pressed && !controls.reload && !controls.interact);
        let mut controls = Controls::default();
        x.route(true, false, &context, true, false, 0.02, &mut controls);
        assert!(!controls.zoom_pressed && !controls.reload && !controls.interact_held);
        x.route(false, false, &context, true, false, 0.02, &mut controls);
        x.route(true, true, &context, true, false, 0.02, &mut controls);
        assert!(controls.reload && !controls.interact && !controls.zoom_pressed);
    }

    #[test]
    fn pad_menus_emit_one_step_until_the_direction_is_released() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Settings>()
            .add_plugins((bevy::input::InputPlugin, oz_input::InputPlugin))
            .init_resource::<Screen>()
            .init_resource::<crate::use_action::UseContext>()
            .init_resource::<Controls>()
            .add_systems(Update, read_devices);
        let pad = app.world_mut().spawn(Gamepad::default()).id();
        app.world_mut().spawn(Gamepad::default());
        let sample = |app: &mut App, value: f32| {
            app.world_mut().get_mut::<Gamepad>(pad).unwrap().analog_mut().set(GamepadAxis::LeftStickY, value);
            app.update();
            app.world().resource::<Controls>().ui.up
        };
        assert!(sample(&mut app, 0.9));
        for value in [0.9, 0.61, 0.64, 0.5, 0.9] {
            assert!(!sample(&mut app, value), "one stick press repeated");
        }
        assert!(!sample(&mut app, 0.0));
        assert!(sample(&mut app, 0.9));
        assert!(!sample(&mut app, 0.0));

        let button = GamepadButton::DPadUp;
        app.world_mut().get_mut::<Gamepad>(pad).unwrap().digital_mut().press(button);
        assert!(sample(&mut app, 0.0));
        app.world_mut().get_mut::<Gamepad>(pad).unwrap().digital_mut().clear_just_pressed(button);
        for _ in 0..20 {
            assert!(!sample(&mut app, 0.9), "the same D-pad press also arrived as stick motion");
        }
        app.world_mut().get_mut::<Gamepad>(pad).unwrap().digital_mut().release(button);
        assert!(!sample(&mut app, 0.0));
        app.world_mut().get_mut::<Gamepad>(pad).unwrap().digital_mut().press(button);
        assert!(sample(&mut app, 0.0));
    }

    fn run(body: &mut Body, frames: usize, held: bool) {
        for _ in 0..frames {
            stance_from_buttons(body, held, false, 1.0 / 60.0);
        }
    }

    #[test]
    fn crouch_taps_and_holds_cycle_without_flicker() {
        let mut body = Body::default();
        // Tap from standing: crouch on the press, stays crouched.
        run(&mut body, 3, true);
        assert_eq!(body.stance, stance::CROUCH);
        run(&mut body, 3, false);
        assert_eq!(body.stance, stance::CROUCH);
        // Hold from a crouch: prone, and it stays prone however long the button stays down.
        run(&mut body, 120, true);
        assert_eq!(body.stance, stance::PRONE);
        run(&mut body, 3, false);
        assert_eq!(body.stance, stance::PRONE);
        // Tap from prone: up to a crouch; tap again: stand.
        run(&mut body, 3, true);
        run(&mut body, 3, false);
        assert_eq!(body.stance, stance::CROUCH);
        run(&mut body, 3, true);
        run(&mut body, 3, false);
        assert_eq!(body.stance, stance::STAND);
        // Hold from standing goes all the way down; holding from prone stands up.
        run(&mut body, 60, true);
        run(&mut body, 2, false);
        assert_eq!(body.stance, stance::PRONE);
        run(&mut body, 60, true);
        run(&mut body, 2, false);
        assert_eq!(body.stance, stance::STAND);
    }
}
