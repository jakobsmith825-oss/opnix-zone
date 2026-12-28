//! `oz_input` - the controller, keyboard and mouse framework every Opnix game runs on.
//!
//! Games never read a device themselves. [`InputPlugin`] gathers every keyboard, mouse and
//! pad into one [`Devices`] resource at the start of the frame, and games ask that for
//! what they need, usually through an [`ActionMap`] the player can rebind.
//!
//! What it takes care of, so that no game has to:
//!
//! * **Sticks** ([`stick`]): a round deadzone at the centre and another at the rim (worn
//!   sticks never reach 100%), a response curve, and a turn boost for a stick held at the edge.
//! * **Triggers** fire at a third of their travel, not three quarters.
//! * **Presses** ([`press`]): remembered for a moment, so a button pressed slightly early
//!   still counts; taps and holds told apart.
//! * **Prompts** ([`device`]): which device is really in use (a nudged mouse or a drifting
//!   stick does not flip them) and what its buttons are called - A on an Xbox pad is CROSS
//!   on a PlayStation one.
//! * **Menus** ([`nav`]): D-pad, stick and arrow keys as one, repeating while held.
//! * **Rebinding** ([`map`]) for keyboard and mouse and for the pad, saved as text.
//! * **Rumble** ([`rumble`]): one place that mixes it, so a small tick never cuts off a big hit.
//! * **Losing the window** lets go of everything: no key stays stuck down.

pub mod bind;
pub mod device;
pub mod map;
pub mod nav;
pub mod press;
pub mod rumble;
pub mod stick;

pub use bind::Bind;
pub use device::{Device, PadFamily};
pub use map::{Action, ActionMap};
pub use nav::{Direction, Nav};
pub use press::Press;
pub use rumble::Rumble;
pub use stick::{Curve, LookStick, shape};

use bevy::{
    input::{
        InputSystem,
        gamepad::{AxisSettings, ButtonSettings, GamepadSettings},
        mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    },
    platform::collections::HashSet,
    prelude::*,
    window::WindowFocused,
};

/// Trigger travel that counts as pressed, and the travel it must drop back under.
pub const TRIGGER_ON: f32 = 0.33;
pub const TRIGGER_OFF: f32 = 0.22;

/// Everything every device is doing this frame.
#[derive(Resource, Default, Debug, Clone)]
pub struct Devices {
    down: HashSet<Bind>,
    hit: HashSet<Bind>,
    up: HashSet<Bind>,
    /// Raw sticks, the furthest-pushed of all pads. Shape them with [`shape`] or [`LookStick`].
    pub left: Vec2,
    pub right: Vec2,
    /// Mouse movement this frame, in counts.
    pub mouse: Vec2,
    /// Wheel movement this frame: +1 up, -1 down.
    pub scroll: f32,
    /// How far each trigger is pulled, 0..1.
    pub triggers: [f32; 2],
    /// The device the player is using, and the kind of pad if it is one.
    pub device: Device,
    pub family: PadFamily,
    /// The pad in use, for rumble.
    pub pad: Option<Entity>,
    /// Menu navigation, valid for this frame.
    pub nav: Nav,
}

impl Devices {
    pub fn down(&self, bind: Bind) -> bool {
        self.down.contains(&bind)
    }

    /// Went down this frame.
    pub fn hit(&self, bind: Bind) -> bool {
        self.hit.contains(&bind)
    }

    /// Was let go this frame.
    pub fn up(&self, bind: Bind) -> bool {
        self.up.contains(&bind)
    }

    pub fn key(&self, key: KeyCode) -> bool {
        self.hit(Bind::Key(key))
    }

    pub fn is_pad(&self) -> bool {
        self.device == Device::Pad
    }

    /// The first thing pressed this frame on keyboard or mouse, or on a pad: for rebinding.
    pub fn first_hit(&self, pad: bool) -> Option<Bind> {
        self.hit.iter().copied().find(|bind| bind.is_pad() == pad)
    }

    pub fn anything_down(&self) -> bool {
        !self.down.is_empty()
    }

    /// What to call a binding on screen: pad buttons by the name on the pad in hand.
    pub fn label(&self, bind: Bind) -> String {
        bind.label(self.family)
    }

    /// Fakes a press, for tests and demo runs.
    pub fn press(&mut self, bind: Bind) {
        if self.down.insert(bind) {
            self.hit.insert(bind);
        }
    }

    pub fn release(&mut self, bind: Bind) {
        if self.down.remove(&bind) {
            self.up.insert(bind);
        }
    }

    /// Lets go of everything at once.
    pub fn let_go(&mut self) {
        self.up = std::mem::take(&mut self.down);
        self.hit.clear();
        (self.left, self.right, self.mouse, self.scroll) = (Vec2::ZERO, Vec2::ZERO, Vec2::ZERO, 0.0);
        self.triggers = [0.0; 2];
        self.nav = Nav::default();
    }
}

/// The system set that fills [`Devices`], in `PreUpdate`.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct GatherInput;

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Devices>()
            .init_resource::<Rumble>()
            .add_event::<WindowFocused>()
            .add_systems(PreUpdate, (tune_pads, gather).chain().in_set(GatherInput).after(InputSystem))
            .add_systems(Last, rumble::play);
    }
}

/// Bevy cuts a square out of every stick's middle and asks for a deep trigger pull. The
/// round deadzones here do the first job better, and the second makes a sword feel late.
fn tune_pads(mut pads: Query<&mut GamepadSettings, Added<GamepadSettings>>) {
    for mut settings in &mut pads {
        if let Ok(button) = ButtonSettings::new(TRIGGER_ON, TRIGGER_OFF) {
            settings.default_button_settings = button;
        }
        if let Ok(axis) = AxisSettings::new(-1.0, 0.0, 0.0, 1.0, 0.004) {
            settings.default_axis_settings = axis;
        }
    }
}

#[derive(Default)]
struct Memory {
    nav: nav::Repeat,
    who: device::Watch,
    muted: HashSet<Bind>,
}

#[allow(clippy::too_many_arguments)]
fn gather(
    time: Res<Time<Real>>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    pads: Query<(Entity, &Gamepad, Option<&Name>)>,
    mut focus: EventReader<WindowFocused>,
    mut devices: ResMut<Devices>,
    mut memory: Local<Memory>,
) {
    let lost = focus.read().any(|event| !event.focused);
    if lost {
        // Whatever was held stays dead until it is really let go and pressed again.
        let held: Vec<Bind> = devices.down.iter().copied().collect();
        memory.muted.extend(held);
        devices.let_go();
        return;
    }
    let d = &mut *devices;
    let mut down: HashSet<Bind> = keys.get_pressed().map(|k| Bind::Key(*k)).chain(mouse.get_pressed().map(|b| Bind::Mouse(*b))).collect();
    // A tap that began and ended between two frames still counts as a press.
    let mut quick: HashSet<Bind> = keys.get_just_pressed().map(|k| Bind::Key(*k)).chain(mouse.get_just_pressed().map(|b| Bind::Mouse(*b))).collect();
    let typed = !quick.is_empty();
    (d.left, d.right, d.triggers) = (Vec2::ZERO, Vec2::ZERO, [0.0; 2]);
    let mut pad_used = None;
    for (entity, pad, name) in &pads {
        down.extend(pad.get_pressed().map(|b| Bind::Pad(*b)));
        quick.extend(pad.get_just_pressed().map(|b| Bind::Pad(*b)));
        let (left, right) = (pad.left_stick(), pad.right_stick());
        if left.length_squared() > d.left.length_squared() {
            d.left = left;
        }
        if right.length_squared() > d.right.length_squared() {
            d.right = right;
        }
        for (slot, button) in d.triggers.iter_mut().zip([GamepadButton::LeftTrigger2, GamepadButton::RightTrigger2]) {
            *slot = slot.max(pad.get(button).unwrap_or(0.0));
        }
        let moved = left.length().max(right.length());
        if pad.get_just_pressed().next().is_some() || moved > device::STICK_WAKES {
            pad_used = Some((entity, PadFamily::of(pad.vendor_id(), name.map_or("", |n| n.as_str()))));
        }
        if d.pad.is_none() {
            d.pad = Some(entity);
        }
    }
    if d.pad.is_some_and(|pad| !pads.contains(pad)) {
        d.pad = pads.iter().next().map(|(entity, ..)| entity);
        if d.pad.is_none() {
            d.device = Device::Keyboard;
        }
    }
    if !memory.muted.is_empty() {
        memory.muted.retain(|bind| down.contains(bind));
        down.retain(|bind| !memory.muted.contains(bind));
        quick.retain(|bind| !memory.muted.contains(bind));
    }
    let gone: HashSet<Bind> = d.down.difference(&down).copied().chain(quick.difference(&down).copied()).collect();
    d.hit = down.difference(&d.down).copied().chain(quick).collect();
    d.up = gone;
    d.down = down;
    d.mouse = motion.delta;
    d.scroll = if scroll.delta.y > 0.0 { 1.0 } else if scroll.delta.y < 0.0 { -1.0 } else { 0.0 };
    if let Some((entity, family)) = pad_used {
        d.pad = Some(entity);
        d.family = family;
    }
    d.device = memory.who.judge(d.device, typed || d.scroll != 0.0, motion.delta, pad_used.is_some(), time.delta_secs());
    d.nav = memory.nav.step(d, time.delta_secs());
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::InputPlugin as BevyInput;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, BevyInput, InputPlugin));
        app
    }

    #[test]
    fn a_key_is_hit_once_then_held_then_let_go() {
        let mut app = app();
        let jump = Bind::Key(KeyCode::Space);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Space);
        app.update();
        let read = |app: &App| {
            let d = app.world().resource::<Devices>();
            (d.hit(jump), d.down(jump), d.up(jump))
        };
        assert_eq!(read(&app), (true, true, false));
        app.update();
        assert_eq!(read(&app), (false, true, false));
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().release(KeyCode::Space);
        app.update();
        assert_eq!(read(&app), (false, false, true));
    }

    #[test]
    fn losing_the_window_lets_go_of_everything() {
        let mut d = Devices { left: Vec2::X, ..default() };
        d.press(Bind::Key(KeyCode::KeyW));
        d.let_go();
        assert!(!d.anything_down() && d.left == Vec2::ZERO && d.up(Bind::Key(KeyCode::KeyW)));
    }
}
