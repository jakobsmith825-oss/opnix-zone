//! Remappable controls, for keyboard and mouse and for the pad.
//!
//! Every gameplay action reads its key through [`Bindings`], which lives in
//! the settings file as `bind.<action>=<key>` and `pad.<action>=<button>` lines. The
//! CONTROLS screen (from SETTINGS) lists them; pick one and press the new key, mouse
//! button or pad button. One already used elsewhere swaps places, so nothing is lost.
//! Weapon number keys, Escape, Start, the sticks and the menu buttons stay fixed.

use crate::{
    ClientSet,
    input::Controls,
    settings::Settings,
    ui::{self, Act, ActEvent, Order, Screen, UiDirty},
};
use bevy::prelude::*;
pub use oz_input::{Bind, Devices, PadFamily, map::Slot};
use oz_input::{ActionMap, bind::KEYS};
use oz_sim::prelude::MatchPhase;

/// Everything a player can rebind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Forward,
    Back,
    Left,
    Right,
    Fire,
    Aim,
    Reload,
    Interact,
    Jump,
    Sprint,
    Crouch,
    Prone,
    Cover,
    Gear,
    Inspect,
    Loadout,
    Scoreboard,
    Chat,
    Killstreak,
    TeamComms,
    Melee,
    Suppressor,
    Flashlight,
    ScopeZoom,
    NextWeapon,
}

impl Action {
    pub const ALL: [Action; 25] = [
        Action::Forward,
        Action::Back,
        Action::Left,
        Action::Right,
        Action::Fire,
        Action::Aim,
        Action::Reload,
        Action::Interact,
        Action::Jump,
        Action::Sprint,
        Action::Crouch,
        Action::Prone,
        Action::Cover,
        Action::Gear,
        Action::Inspect,
        Action::Loadout,
        Action::Scoreboard,
        Action::Chat,
        Action::Killstreak,
        Action::TeamComms,
        Action::Melee,
        Action::Suppressor,
        Action::Flashlight,
        Action::ScopeZoom,
        Action::NextWeapon,
    ];

    /// Shown on the controls screen.
    pub fn title(self) -> &'static str {
        match self {
            Action::Forward => "MOVE FORWARD",
            Action::Back => "MOVE BACK",
            Action::Left => "MOVE LEFT",
            Action::Right => "MOVE RIGHT",
            Action::Fire => "FIRE",
            Action::Aim => "AIM",
            Action::Reload => "RELOAD",
            Action::Interact => "USE",
            Action::Jump => "JUMP / VAULT",
            Action::Sprint => "SPRINT / STABILIZE",
            Action::Crouch => "CROUCH (HOLD: PRONE)",
            Action::Prone => "PRONE",
            Action::Melee => "MELEE",
            Action::Suppressor => "SUPPRESSOR ON / OFF",
            Action::Flashlight => "FLASHLIGHT",
            Action::ScopeZoom => "CYCLE SCOPE ZOOM",
            Action::NextWeapon => "NEXT WEAPON",
            Action::Cover => "TAKE COVER",
            Action::Killstreak => "KILLSTREAK",
            Action::TeamComms => "TEAM PING / HOLD FOR COMMS",
            Action::Gear => "THROW GEAR",
            Action::Inspect => "INSPECT WEAPON",
            Action::Loadout => "CHANGE CLASS",
            Action::Scoreboard => "SCOREBOARD",
            Action::Chat => "CHAT",
        }
    }

    /// Key in the settings file.
    fn id(self) -> &'static str {
        match self {
            Action::Forward => "forward",
            Action::Back => "back",
            Action::Left => "left",
            Action::Right => "right",
            Action::Fire => "fire",
            Action::Aim => "aim",
            Action::Reload => "reload",
            Action::Interact => "use",
            Action::Jump => "jump",
            Action::Sprint => "sprint",
            Action::Crouch => "crouch",
            Action::Prone => "prone",
            Action::Melee => "melee",
            Action::Suppressor => "suppressor",
            Action::Flashlight => "flashlight",
            Action::ScopeZoom => "scope_zoom",
            Action::NextWeapon => "next_weapon",
            Action::Cover => "cover",
            Action::Killstreak => "killstreak",
            Action::TeamComms => "team_comms",
            Action::Gear => "gear",
            Action::Inspect => "inspect",
            Action::Loadout => "loadout",
            Action::Scoreboard => "scoreboard",
            Action::Chat => "chat",
        }
    }

    fn default_key(self) -> Option<Bind> {
        use KeyCode as K;
        Some(match self {
            Action::Forward => Bind::Key(K::KeyW),
            Action::Back => Bind::Key(K::KeyS),
            Action::Left => Bind::Key(K::KeyA),
            Action::Right => Bind::Key(K::KeyD),
            Action::Fire => Bind::Mouse(MouseButton::Left),
            Action::Aim => Bind::Mouse(MouseButton::Right),
            Action::Reload => Bind::Key(K::KeyR),
            Action::Interact => Bind::Key(K::KeyF),
            Action::Jump => Bind::Key(K::Space),
            Action::Sprint => Bind::Key(K::ShiftLeft),
            Action::Crouch => Bind::Key(K::KeyC),
            Action::Prone => Bind::Key(K::KeyZ),
            Action::Cover => Bind::Key(K::KeyQ),
            Action::Killstreak => Bind::Key(K::Digit8),
            Action::Gear => Bind::Key(K::KeyG),
            Action::Inspect => Bind::Key(K::KeyI),
            Action::Loadout => Bind::Key(K::KeyL),
            Action::Scoreboard => Bind::Key(K::Tab),
            Action::Chat => Bind::Key(K::KeyT),
            Action::Melee => Bind::Key(K::KeyE),
            Action::Suppressor => Bind::Key(K::KeyU),
            Action::Flashlight => Bind::Key(K::KeyH),
            Action::TeamComms => Bind::Key(K::KeyN),
            Action::ScopeZoom => Bind::Key(K::KeyX),
            // The wheel and the number keys do this already.
            Action::NextWeapon => return None,
        })
    }

    /// `None` for what a stick does, or what shares another action's button ([`Action::shares`]).
    fn default_pad(self) -> Option<Bind> {
        use GamepadButton as G;
        Some(Bind::Pad(match self {
            Action::Fire => G::RightTrigger2,
            Action::Aim => G::LeftTrigger2,
            Action::Interact => G::West,
            Action::Jump => G::South,
            Action::Sprint => G::LeftThumb,
            Action::Crouch => G::East,
            Action::Cover => G::LeftTrigger,
            Action::Gear => G::RightTrigger,
            Action::Inspect => G::DPadUp,
            Action::Scoreboard => G::Select,
            Action::Killstreak => G::DPadRight,
            Action::TeamComms => G::DPadLeft,
            Action::Melee => G::RightThumb,
            Action::Suppressor => G::DPadDown,
            Action::NextWeapon => G::North,
            _ => return None,
        }))
    }

    /// The action whose pad button also does this one, until it is given its own: use also
    /// reloads and steps the zoom, holding crouch goes prone, holding the suppressor button
    /// switches the flashlight.
    pub fn shares(self) -> Option<Action> {
        match self {
            Action::Reload | Action::ScopeZoom => Some(Action::Interact),
            Action::Prone => Some(Action::Crouch),
            Action::Flashlight => Some(Action::Suppressor),
            _ => None,
        }
    }
}

impl oz_input::Action for Action {
    fn all() -> &'static [Self] {
        &Self::ALL
    }
    fn id(self) -> &'static str {
        self.id()
    }
    fn title(self) -> &'static str {
        self.title()
    }
    fn defaults(self) -> [Option<Bind>; 2] {
        [self.default_key(), self.default_pad()]
    }
}

/// The current buttons for every [`Action`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bindings(pub ActionMap<Action>);

impl Bindings {
    pub fn get(&self, action: Action, slot: Slot) -> Option<Bind> {
        self.0.get(action, slot)
    }

    pub fn down(&self, d: &Devices, action: Action, slot: Slot) -> bool {
        self.get(action, slot).is_some_and(|bind| d.down(bind))
    }

    pub fn hit(&self, d: &Devices, action: Action, slot: Slot) -> bool {
        self.get(action, slot).is_some_and(|bind| d.hit(bind))
    }

    /// Short name of an action's key, for on-screen prompts.
    pub fn label(&self, action: Action) -> String {
        self.get(action, Slot::Keys).map_or("-".into(), Bind::name)
    }

    /// Name of an action's pad button, on this kind of pad.
    pub fn pad_label(&self, action: Action, family: PadFamily) -> String {
        let own = self.get(action, Slot::Pad);
        own.or_else(|| self.get(action.shares()?, Slot::Pad)).map_or_else(|| self.label(action), |bind| bind.label(family))
    }

    /// Binds `action` on whichever device `bind` is on; the action that held it takes the old one.
    pub fn set(&mut self, action: Action, bind: Bind) {
        self.0.set(action, bind);
    }

    /// Reads a `bind.<id>` or `pad.<id>` line from the settings file.
    pub fn load_line(&mut self, key: &str, value: &str) {
        self.0.load_line(key, value);
    }

    pub fn save_lines(&self) -> String {
        self.0.save_lines()
    }

    // Older preferences could bind X to another action before zoom was added.
    pub(crate) fn keep_scope_binding_unique(&mut self) {
        let taken = |key| Action::ALL.iter().any(|&action| action != Action::ScopeZoom && self.get(action, Slot::Keys) == Some(key));
        if self.get(Action::ScopeZoom, Slot::Keys).is_some_and(taken) {
            let keys = [KeyCode::KeyO, KeyCode::KeyP].into_iter().chain(KEYS.iter().map(|&(key, _)| key));
            if let Some(free) = keys.map(Bind::Key).find(|&key| !taken(key)) {
                self.0.set(Action::ScopeZoom, free);
            }
        }
    }
}

/// The action waiting for a new key, if any.
#[derive(Resource, Default)]
pub struct Capture {
    pub action: Option<Action>,
    /// Becomes true once every button from the click that started the capture is released.
    armed: bool,
}

pub struct BindingsPlugin;

impl Plugin for BindingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Capture>().add_systems(Update, (capture, binding_actions).chain().in_set(ClientSet::Input).after(crate::input::ReadDevices).before(crate::menu::MenuActions));
    }
}

fn capture(
    devices: Res<Devices>,
    mut capture: ResMut<Capture>,
    mut settings: ResMut<Settings>,
    mut controls: ResMut<Controls>,
    mut dirty: ResMut<UiDirty>,
    screen: Res<Screen>,
    buttons: Query<(&Interaction, &ui::Clickable)>,
) {
    let Some(action) = capture.action else { return };
    if *screen != Screen::Controls {
        capture.action = None;
        return;
    }
    if devices.hit(Bind::Mouse(MouseButton::Left))
        && buttons.iter().any(|(interaction, button)| *interaction == Interaction::Pressed && button.act == Act::Back)
    {
        capture.action = None;
        return;
    }
    // Nothing else in the menus reacts while a key is being chosen.
    controls.ui = default();
    if !capture.armed {
        capture.armed = !devices.anything_down();
        return;
    }
    let Some(bind) = devices.first_hit(false).or_else(|| devices.first_hit(true)) else { return };
    capture.action = None;
    dirty.0 = true;
    if bind == Bind::Key(KeyCode::Escape) || bind == Bind::Pad(GamepadButton::Start) {
        return;
    }
    if bind.name() != "?" {
        settings.bindings.set(action, bind);
        settings.save();
    }
}

fn binding_actions(mut events: EventReader<ActEvent>, mut capture: ResMut<Capture>, mut settings: ResMut<Settings>, mut dirty: ResMut<UiDirty>) {
    for ActEvent(act) in events.read() {
        match act {
            Act::Rebind(index) => {
                if let Some(action) = Action::ALL.get(*index as usize) {
                    *capture = Capture { action: Some(*action), armed: false };
                    dirty.0 = true;
                }
            }
            Act::ResetBindings => {
                settings.bindings = Bindings::default();
                settings.save();
                dirty.0 = true;
            }
            _ => {}
        }
    }
}

/// The CONTROLS screen: two columns of actions and their keys.
pub fn build_controls(mut commands: Commands, dirty: Res<UiDirty>, screen: Res<Screen>, settings: Res<Settings>, capture: Res<Capture>, controls: Res<Controls>, phase: Res<State<MatchPhase>>) {
    if *screen != Screen::Controls || !dirty.0 {
        return;
    }
    let mut order = Order::default();
    let order = &mut order;
    let in_match = *phase.get() == MatchPhase::Active;
    let mut root = if in_match { ui::root(&mut commands, 0.75) } else { ui::root_left(&mut commands, 0.0) };
    root.with_children(|root| {
        ui::label(root, "CONTROLS", 34.0, ui::TEXT);
        root.spawn(ui::panel(880.0)).with_children(|panel| {
            panel.spawn(ui::row(8.0)).with_children(|grid| {
                for (index, action) in Action::ALL.iter().enumerate() {
                    let binds = &settings.bindings;
                    let pad = binds.get(*action, Slot::Pad).map(|bind| bind.label(controls.family));
                    let pad = pad.or_else(|| Some(format!("({})", binds.get(action.shares()?, Slot::Pad)?.label(controls.family)))).unwrap_or("-".into());
                    let key = if capture.action == Some(*action) { "PRESS A BUTTON".to_string() } else { format!("{:<9}{pad}", binds.label(*action)) };
                    ui::sized_button(grid, order, format!("{:<27}{key}", action.title()), Act::Rebind(index as u8), None, Val::Px(410.0));
                }
            });
            let hint = if capture.action.is_some() { "PRESS ANY KEY, MOUSE BUTTON OR PAD BUTTON.  ESC OR START CANCELS." } else { "PICK AN ACTION, THEN PRESS ITS NEW BUTTON. ONE IN USE SWAPS PLACES." };
            ui::label(panel, hint, 13.0, if capture.action.is_some() { ui::GOOD } else { ui::DIM });
            ui::label(panel, "1-9 / SCROLL WEAPONS    ESC / START PAUSE    (BRACKETS): SHARES THAT BUTTON", 13.0, ui::DIM);
            ui::sized_button(panel, order, "RESET TO DEFAULTS", Act::ResetBindings, None, Val::Px(320.0));
        });
        ui::back_button(root, order);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rebinding_swaps_and_survives_the_settings_file() {
        let mut binds = Bindings::default();
        binds.set(Action::Jump, Bind::Key(KeyCode::KeyC));
        assert_eq!(binds.get(Action::Jump, Slot::Keys), Some(Bind::Key(KeyCode::KeyC)));
        assert_eq!(binds.get(Action::Crouch, Slot::Keys), Some(Bind::Key(KeyCode::Space)));
        let mut loaded = Bindings::default();
        for line in binds.save_lines().lines() {
            let (key, value) = line.split_once('=').unwrap();
            loaded.load_line(key, value);
        }
        assert_eq!(loaded, binds);
    }

    #[test]
    fn a_saved_x_binding_survives_introducing_scope_zoom() {
        let mut binds = Bindings::default();
        binds.load_line("bind.killstreak", "X");
        binds.keep_scope_binding_unique();
        assert_eq!(binds.get(Action::Killstreak, Slot::Keys), Some(Bind::Key(KeyCode::KeyX)));
        assert_eq!(binds.get(Action::ScopeZoom, Slot::Keys), Some(Bind::Key(KeyCode::KeyO)));
    }

    #[test]
    fn pad_buttons_rebind_and_shared_ones_name_their_owner() {
        let mut binds = Bindings::default();
        assert_eq!(binds.pad_label(Action::Reload, PadFamily::PlayStation), "SQUARE");
        binds.set(Action::Melee, Bind::Pad(GamepadButton::RightTrigger));
        assert_eq!(binds.pad_label(Action::Gear, PadFamily::Xbox), "R3");
        binds.set(Action::Reload, Bind::Pad(GamepadButton::DPadUp));
        assert_eq!(binds.pad_label(Action::Reload, PadFamily::Xbox), "D-PAD UP");
        // Nothing on the pad does this: name the key.
        assert_eq!(binds.pad_label(Action::Chat, PadFamily::Xbox), "T");
    }
}
