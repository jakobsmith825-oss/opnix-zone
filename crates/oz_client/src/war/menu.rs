//! The field menu: put works up, buy kit, and the battle map with everywhere you can deploy.
//! It opens on its key in play, and on the map by itself while you are down.

use crate::{
    ClientSet,
    input::Controls,
    lobby::TEAM_COLORS,
    settings::Settings,
    shop_ui::{self, Item, Price},
    stations::Placement,
    tactical::MinimapImage,
    ui::{self, Act, ActEvent, Order, Screen, UiDirty},
};
use bevy::prelude::*;
use oz_sim::{
    objective::letter,
    prelude::*,
    war::{KITS, WORKS, WarOrder, WorkKind, deploy, deploy_choices, friends, vehicle},
};

pub const BUILD: usize = 0;
pub const BUY: usize = 1;
pub const MAP: usize = 2;
const PAGES: [&str; 3] = ["BUILD", "BUY", "MAP AND DEPLOYMENT"];
/// The battle map's side on screen.
const SIDE: f32 = 540.0;
/// Most places to come back at that the list beside the map has room for.
const LISTED: usize = 12;
/// With more than this many in it, the lines that explain them give way.
const EXPLAINED: usize = 9;
/// And most friends in it: the others are on the map.
const FRIENDS_LISTED: usize = 7;
const DOTS: usize = 128;
/// How much of a friend's name is on the map.
const NAME_LETTERS: usize = 10;

/// How long after going down the map comes up: a look at what happened first.
const LOOK_SECONDS: f32 = 1.3;
/// Whoever does not say DEPLOY comes back by itself after this long past the respawn delay.
const DECIDE_SECONDS: f32 = 45.0;
/// From here on it is counted down.
const HURRY_SECONDS: f32 = 10.0;
/// With less than this to go the respawn delay is over, and only waits for you.
pub(crate) const READY: f32 = 0.01;

/// Down in a battle: has the player said that they want back in?
#[derive(Resource, Default)]
pub struct Going(pub bool);

/// Being down, on this machine.
#[derive(Default)]
struct Down {
    /// The map has come up for this death.
    shown: bool,
    seconds: f32,
    jump_was: bool,
}

/// The line that counts down to coming back.

#[derive(Component)]
struct Countdown;

/// How long the respawn has waited for the player to decide.
#[derive(Resource, Default)]
struct Waited(f32);

/// A friend on the map, by name: also moved every frame.
#[derive(Component)]
struct Friend(u8);

/// Someone (or something) on the map, moved every frame.
#[derive(Component)]
struct Dot(usize);

pub struct WarMenuPlugin;

impl Plugin for WarMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Going>().init_resource::<Waited>().add_systems(
            Update,
            actions
                .in_set(ClientSet::Input)
                .after(crate::input::ReadDevices)
                .after(crate::stations::StationInput)
                .before(crate::menu::MenuActions)
                .run_if(in_state(MatchPhase::Active))
                .run_if(oz_sim::war::battle),
        )
        .add_systems(Update, live.after(crate::menu::BuildScreens).in_set(ClientSet::Present).run_if(in_state(MatchPhase::Active)).run_if(oz_sim::war::battle));
    }
}

/// What a deployment choice is called, and where it is.
fn place(state: &MatchState, map: &Map, team: u8, choice: u16) -> Option<(String, String, Vec2)> {
    let base = |team: u8| oz_sim::player::base_centre(map, team);
    let name = |i: usize| map.war.as_ref().and_then(|w| w.points.get(i)).map_or("", |p| p.0);
    Some(match choice {
        deploy::AUTO => ("AS NEAR THE FIGHTING AS IS SAFE".into(), "Picked for you each time".into(), base(team)?),
        deploy::HQ => ("HEADQUARTERS".into(), "Always open. The motor pool is here".into(), base(team)?),
        c if c >= deploy::FRIEND => {
            let friend = state.roster.iter().find(|r| Some(r.id) == deploy::friend(c))?;
            let how = if !friend.alive || state.is_downed(friend.id) { "Down right now: as near as is safe" } else if state.war.seat(friend.id).is_some() { "Aboard with them, if a seat is free" } else { "Beside them, unless enemies are on them" };
            (format!("WITH {}", friend.name), how.into(), base(team)?)
        }
        c if c >= deploy::CARRIER => {
            let v = state.war.vehicle(c - deploy::CARRIER)?;
            ("TROOP CARRIER".into(), "Beside your side's carrier, wherever it is".into(), v.pos.xz())
        }
        c if c >= deploy::GARRISON => {
            let w = state.war.works.iter().find(|w| w.id == c - deploy::GARRISON)?;
            let near = state.obj.points.iter().enumerate().min_by(|(_, a), (_, b)| a.at.distance(w.at).total_cmp(&b.at.distance(w.at))).map_or("", |(i, _)| name(i));
            let by = state.roster.iter().find(|r| r.id == w.owner).map_or("", |r| r.name.as_str());
            (format!("GARRISON BY {near}"), format!("Put up by {by}"), w.at.xz())
        }
        c => {
            let i = (c - deploy::POINT) as usize;
            let p = state.obj.points.get(i)?;
            (format!("{}  {}", letter(i), name(i)), "A point your side holds".into(), p.at.xz())
        }
    })
}

#[allow(clippy::too_many_arguments)]
fn actions(
    mut controls: ResMut<Controls>,
    state: Res<MatchState>,
    mut screen: ResMut<Screen>,
    mut dirty: ResMut<UiDirty>,
    mut placing: ResMut<Placement>,
    me: Query<(&Player, &Health), With<LocalPlayer>>,
    (killcam, spectate): (Res<crate::killcam::KillCam>, Res<crate::spectate::Spectate>),
    mut events: MessageReader<ActEvent>,
    mut orders: MessageWriter<CommandEvent>,
    mut down: Local<Down>,
    (mut going, mut waited, focused, mut request): (ResMut<Going>, ResMut<Waited>, Res<ui::Focused>, ResMut<ui::FocusRequest>),
    // What the page showed.
    mut last: Local<Option<(u16, u16, (bool, bool), Vec<u16>, Vec<(u8, bool)>, Vec<(u8, bool, bool)>)>>,
    time: Res<Time>,
) {
    let Ok((me, health)) = me.single() else { return };
    let alive = health.alive();
    if alive {
        if down.shown && matches!(*screen, Screen::Field { page: MAP }) {
            *screen = Screen::None;
        }
        *down = Down::default();
        (going.0, waited.0) = (false, 0.0);
    } else if state.phase == Phase::Live && !spectate.observing {
        // The map comes up once there has been a look at what happened.
        down.seconds += time.delta_secs();
        let watching = killcam.holds_respawn();
        if !down.shown && down.seconds > LOOK_SECONDS && !watching && matches!(*screen, Screen::None | Screen::Field { .. }) {
            down.shown = true;
            *screen = Screen::Field { page: MAP };
            dirty.0 = true;
            // Whoever does not care where only has to press.
            request.0 = Some(Act::DeployNow);
        }
        if me.respawn < READY && !watching {
            waited.0 += time.delta_secs();
        }
        // With the map put away: jump goes. (Not the press that ended the kill cam.)
        let jump = controls.jump && !down.jump_was && *screen == Screen::None && down.shown && !watching;
        down.jump_was = controls.jump;
        if jump || waited.0 > DECIDE_SECONDS {
            going.0 = true;
        }
    }
    let Screen::Field { page } = *screen else {
        *last = None;
        events.clear();
        if controls.field && *screen == Screen::None && !state.over() && state.phase == Phase::Live && !spectate.enabled && !killcam.playing() && placing.work.is_none() {
            *screen = Screen::Field { page: if alive { BUILD } else { MAP } };
            controls.inspect = false;
            controls.field = false;
            controls.ui = default();
        }
        return;
    };
    if state.over() {
        *screen = Screen::None;
        return;
    }
    let now = (state.war.funds(me.id), state.war.deploy_choice(me.id), (alive, going.0), deploy_choices(&state, me.team.min(1)), state.obj.points.iter().map(|p| (p.owner, p.contested)).collect::<Vec<_>>(), friends(&state, me.team, me.id).map(|r| (r.id, r.alive && !state.is_downed(r.id), state.war.seat(r.id).is_some())).collect::<Vec<_>>());
    if last.as_ref() != Some(&now) {
        if last.is_some() {
            dirty.0 = true;
            // Friends come and go in the list: stay on what was chosen in it.
            if request.0.is_none() {
                request.0 = focused.0.clone();
            }
        }
        *last = Some(now);
    }
    if controls.field {
        *screen = Screen::None;
        controls.field = false;
        return;
    }
    for ActEvent(act) in events.read() {
        match act {
            Act::Raise(kind) if alive && state.war.seat(me.id).is_none() => {
                placing.work = Some(*kind);
                (placing.spin, placing.spot, placing.why) = (0.0, None, None);
                *screen = Screen::None;
            }
            Act::Raise(_) => {
                orders.write(CommandEvent { player: me.id, command: PlayerCommand::War(WarOrder::Build { kind: WorkKind::Sandbags, at: Vec3::ZERO, turn: 0 }) });
            }
            Act::DeployNow if !alive => going.0 = true,
            Act::Order(command @ PlayerCommand::War(war)) => {
                // The place that is chosen already, once more: go. Another: there is time again.
                if let (WarOrder::Deploy(choice), false) = (war, alive) {
                    going.0 = *choice == state.war.deploy_choice(me.id);
                }
                orders.write(CommandEvent { player: me.id, command: command.clone() });
                // A strike is aimed with the killstreak key; get out of its way.
                if matches!(war, WarOrder::Buy(_)) && state.war.funds(me.id) < 20 {
                    dirty.0 = true;
                }
            }
            Act::Page(i) => *screen = Screen::Field { page: *i },
            Act::Tab(step) => *screen = Screen::Field { page: (page as i32 + step).rem_euclid(PAGES.len() as i32) as usize },
            Act::Back => *screen = Screen::None,
            _ => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build(
    mut commands: Commands,
    screen: Res<Screen>,
    dirty: Res<UiDirty>,
    state: Option<Res<MatchState>>,
    map: Option<Res<Map>>,
    (controls, settings, going): (Res<Controls>, Res<Settings>, Res<Going>),
    me: Query<(&Player, &Health), With<LocalPlayer>>,
    images: Query<(&MinimapImage, &ImageNode)>,
) {
    let Screen::Field { page } = *screen else { return };
    if !dirty.0 {
        return;
    }
    let (Some(state), Some(map), Ok((me, health))) = (state, map, me.single()) else { return };
    let funds = state.war.funds(me.id);
    let team = me.team.min(1);
    let wallet = format!("{funds} SUPPLIES");
    let mut order = Order::default();
    let order = &mut order;
    let subtitle = if health.alive() { "SUPPLIES COME IN FOR KILLS, CAPTURES, WRECKED ARMOUR AND EVERY POINT YOUR SIDE HOLDS" } else { "PICK WHERE YOU COME BACK, THEN DEPLOY. PRESS A PLACE TWICE TO GO AT ONCE" };
    let width = if page == BUILD { 860.0 } else { 1010.0 };
    shop_ui::window(&mut commands, width, "FIELD ORDERS", subtitle, &wallet, |body| {
        shop_ui::tabs(body, order, &PAGES, page, Act::Page);
        match page {
            BUILD => {
                for def in &WORKS {
                    let seconds = if def.build.fract() > 0.0 { format!("UP IN {:.1} S", def.build) } else { format!("UP IN {:.0} S", def.build) };
                    shop_ui::row(body, order, Item::new(def.name, Price::cost(u32::from(def.cost), "SUP", u32::from(funds)), Act::Raise(def.kind)).tag(seconds).detail(def.blurb));
                }
                let turn = if controls.gamepad { controls.pad(GamepadButton::North) } else { settings.bindings.label(crate::bindings::Action::Reload) };
                shop_ui::note(body, format!("PICK ONE, THEN PLACE IT WHERE YOU LOOK. [{turn}] TURNS IT. ENEMY FIRE WEARS WORKS DOWN; EXPLOSIVES DO IT FASTER."), ui::DIM);
            }
            BUY => {
                // Side by side: in one column they would run off a small screen.
                body.spawn(Node { column_gap: Val::Px(18.0), ..default() }).with_children(|split| {
                    for half in KITS.chunks(KITS.len().div_ceil(2)) {
                        split.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: Val::Px(0.0), row_gap: Val::Px(2.0), ..default() }).with_children(|list| {
                            for def in half {
                                shop_ui::row(list, order, Item::new(def.name, Price::cost(u32::from(def.cost), "SUP", u32::from(funds)), Act::Order(PlayerCommand::War(WarOrder::Buy(def.kit)))).detail(def.blurb));
                            }
                        });
                    }
                });
                let call = if controls.gamepad { controls.pad(GamepadButton::DPadRight) } else { settings.bindings.label(crate::bindings::Action::Killstreak) };
                shop_ui::note(body, format!("[{call}] CALLS IN A UAV, DROP, SENTRY OR STRIKE ONCE YOU HAVE BOUGHT IT."), ui::DIM);
            }
            _ => {
                body.spawn((Countdown, Text::new(""), TextFont { font_size: FontSize::Px(17.0), ..default() }, TextColor(ui::TEXT)));
                body.spawn(Node { column_gap: Val::Px(14.0), ..default() }).with_children(|split| {
                    let chosen = state.war.deploy_choice(me.id);
                    let with: Vec<u16> = friends(&state, team, me.id).map(|r| deploy::FRIEND + u16::from(r.id)).collect();
                    let choices: Vec<u16> = [deploy::AUTO].into_iter().chain(with.iter().copied()).chain(deploy_choices(&state, team)).collect();
                    // With a long list the headquarters still have their place in it.
                    let places = LISTED - 2 - with.len().min(FRIENDS_LISTED);
                    let others = deploy_choices(&state, team).into_iter().filter(|c| *c != deploy::HQ).take(places);
                    let listed = [deploy::AUTO].into_iter().chain(with.iter().copied().take(FRIENDS_LISTED)).chain(others).chain([deploy::HQ]);
                    // Somewhere that is gone (or lost) is as good as no choice.
                    let chosen = if choices.contains(&chosen) { chosen } else { deploy::AUTO };
                    let act = |c: u16| Act::Order(PlayerCommand::War(WarOrder::Deploy(c)));
                    split.spawn(Node { width: Val::Px(410.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), ..default() }).with_children(|list| {
                        if !health.alive() {
                            ui::primary(list, order, if going.0 { "DEPLOYING" } else { "DEPLOY" }, Act::DeployNow, Val::Percent(100.0), IVec2::ZERO);
                        }
                        shop_ui::section(list, "WHERE YOU COME BACK");
                        let long = listed.clone().count() > EXPLAINED;
                        for c in listed {
                            let Some((name, detail, _)) = place(&state, &map, team, c) else { continue };
                            let mark = if c == chosen { Price::Tag("CHOSEN".into(), ui::GOOD) } else { Price::Tag(String::new(), ui::DIM) };
                            shop_ui::slim_row(list, order, Item::new(name, mark, act(c)).detail(if long { String::new() } else { detail }));
                        }
                    });
                    let Some((image, picture)) = images.iter().next() else { return };
                    let extent = image.extent;
                    let at = |p: Vec2| (Val::Percent((p.x + extent) / (2.0 * extent) * 100.0), Val::Percent((p.y + extent) / (2.0 * extent) * 100.0));
                    split
                        .spawn((Node { width: Val::Px(SIDE), height: Val::Px(SIDE), border: UiRect::all(Val::Px(2.0)), overflow: Overflow::clip(), ..default() }, BorderColor::all(Color::srgba(0.45, 0.88, 0.95, 0.35)), BackgroundColor(Color::srgb(0.05, 0.08, 0.08))))
                        .with_children(|sheet| {
                            sheet.spawn((ImageNode::new(picture.image.clone()), Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }));
                            for i in 0..DOTS {
                                sheet.spawn((Dot(i), Node { position_type: PositionType::Absolute, width: Val::Px(6.0), height: Val::Px(6.0), margin: UiRect::new(Val::Px(-3.0), Val::ZERO, Val::Px(-3.0), Val::ZERO), border_radius: BorderRadius::all(Val::Px(3.0)), ..default() }, BackgroundColor(Color::WHITE), Visibility::Hidden));
                            }
                            let mut flag = |p: Vec2, word: &str, color: Color, choice: Option<u16>| {
                                let (left, top) = at(p);
                                let on = choice == Some(chosen) && choice != Some(deploy::AUTO);
                                ui::map_button(sheet, left, top, word, color, on, choice.map(act));
                            };
                            for (i, p) in state.obj.points.iter().enumerate() {
                                let c = deploy::POINT + i as u16;
                                let color = if p.owner < 2 { TEAM_COLORS[p.owner as usize] } else { Color::srgb(0.82, 0.84, 0.86) };
                                flag(p.at.xz(), letter(i), color, choices.contains(&c).then_some(c));
                            }
                            for side in 0..2u8 {
                                if let Some(p) = oz_sim::player::base_centre(&map, side) {
                                    flag(p, "HQ", TEAM_COLORS[side as usize], (side == team).then_some(deploy::HQ));
                                }
                            }
                            for w in state.war.works.iter().filter(|w| w.kind == WorkKind::Garrison && w.team == team) {
                                let c = deploy::GARRISON + w.id;
                                flag(w.at.xz(), "G", TEAM_COLORS[team as usize], choices.contains(&c).then_some(c));
                            }
                            for v in state.war.vehicles.iter().filter(|v| v.kind == vehicle::Kind::Carrier && v.team == team && v.hp > 0.0) {
                                let c = deploy::CARRIER + v.id;
                                if choices.contains(&c) {
                                    flag(v.pos.xz(), "C", TEAM_COLORS[team as usize], Some(c));
                                }
                            }
                            for r in friends(&state, team, me.id) {
                                let c = deploy::FRIEND + u16::from(r.id);
                                let name: String = r.name.chars().take(NAME_LETTERS).collect();
                                let button = ui::map_button(sheet, Val::Px(0.0), Val::Px(0.0), &name, crate::compass::friend_color(&settings), c == chosen, Some(act(c)));
                                sheet.commands().entity(button).insert((Friend(r.id), Visibility::Hidden));
                            }
                        });
                });
            }
        }
    });
}

/// What the map says about coming back.
fn wait_line(respawn: f32, going: bool, waited: f32) -> String {
    let left = DECIDE_SECONDS - waited;
    match (respawn < READY, going) {
        (false, false) => format!("READY IN {:.0}", respawn.ceil()),
        (false, true) => format!("DEPLOYING IN {:.0}", respawn.ceil()),
        (true, true) => "DEPLOYING".into(),
        (true, false) if left < HURRY_SECONDS => format!("DEPLOYS BY ITSELF IN {:.0}", left.max(0.0).ceil()),
        (true, false) => "READY WHEN YOU ARE".into(),
    }
}

/// The map's people and the countdown, every frame.
fn live(
    state: Res<MatchState>,
    screen: Res<Screen>,
    players: Query<(&Player, &Transform, &Health, Has<LocalPlayer>)>,
    images: Query<&MinimapImage>,
    (going, waited): (Res<Going>, Res<Waited>),
    mut dots: Query<(&Dot, &mut Node, &mut BackgroundColor, &mut Visibility)>,
    mut named: Query<(&Friend, &mut Node, &mut Visibility), Without<Dot>>,
    mut lines: Query<&mut Text, With<Countdown>>,
) {
    if !matches!(*screen, Screen::Field { page: MAP }) {
        return;
    }
    let (Some((me, _, health, _)), Some(image)) = (players.iter().find(|(.., local)| *local), images.iter().next()) else { return };
    let team = me.team.min(1);
    if let Ok(mut line) = lines.single_mut() {
        crate::hud::set(&mut line.0, if health.alive() { "YOU ARE IN THE FIELD: THIS IS FOR NEXT TIME".to_string() } else { wait_line(me.respawn, going.0, waited.0) });
    }
    let friend = TEAM_COLORS[team as usize];
    let uav = state.uav[team as usize] > 0.0 || state.sweep[team as usize] > 0.0;
    let mut spots: Vec<(Vec2, Color, f32)> = state.war.vehicles.iter().filter(|v| v.hp > 0.0 && v.kind.mobile() && v.team == team).map(|v| (v.pos.xz(), friend.with_alpha(0.55), 11.0)).collect();
    spots.extend(players.iter().filter(|(p, _, h, local)| h.alive() && !local && (p.team.min(1) == team || uav)).map(|(p, t, ..)| (t.translation.xz(), TEAM_COLORS[p.team.min(1) as usize], 6.0)));
    if let Some((_, t, ..)) = players.iter().find(|(_, _, h, local)| *local && h.alive()) {
        spots.push((t.translation.xz(), Color::srgb(1.0, 0.96, 0.72), 9.0));
    }
    let extent = image.extent;
    let across = |v: f32| Val::Percent((v + extent) / (2.0 * extent) * 100.0);
    for (friend, mut node, mut shown) in &mut named {
        let at = players.iter().find(|(p, _, h, _)| p.id == friend.0 && h.alive()).map(|(_, t, ..)| t.translation.xz());
        shown.set_if_neq(if at.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(at) = at {
            crate::hud::set(&mut node.left, across(at.x));
            crate::hud::set(&mut node.top, across(at.y));
        }
    }
    for (dot, mut node, mut color, mut shown) in &mut dots {
        let Some((p, tint, size)) = spots.get(dot.0) else {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        };
        shown.set_if_neq(Visibility::Inherited);
        crate::hud::set(&mut node.left, across(p.x));
        crate::hud::set(&mut node.top, across(p.y));
        crate::hud::set(&mut node.width, Val::Px(*size));
        crate::hud::set(&mut node.height, Val::Px(*size));
        crate::hud::set(&mut color.0, *tint);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_map_says_what_it_waits_for() {
        assert_eq!(wait_line(3.2, false, 0.0), "READY IN 4");
        assert_eq!(wait_line(3.2, true, 0.0), "DEPLOYING IN 4");
        assert_eq!(wait_line(0.001, false, 1.0), "READY WHEN YOU ARE");
        assert_eq!(wait_line(0.001, false, DECIDE_SECONDS - 4.5), "DEPLOYS BY ITSELF IN 5");
        // The host's own limit is only for a game that never says it.
        const { assert!(DECIDE_SECONDS < oz_sim::player::CHOICE_HOLD) };
    }
}
