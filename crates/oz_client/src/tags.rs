//! Name tags: teammates' names float over their heads, and an enemy's name
//! shows when your crosshair is on them and nothing is in the way. In a battle your friends
//! (people, not bots) show in their own colour however far off they are, through everything.

use crate::{ClientSet, compass::{EDGE, friend_color, is_friend, metres}, lobby::TEAM_COLORS, settings::Settings, ui::{self, Screen}, view::WorldCamera};
use bevy::prelude::*;
use crate::hud::set;
use oz_sim::prelude::*;

const POOL: usize = 16;
const TEAM_RANGE: f32 = 70.0;
/// In a battle there are so many bots that only the names of the nearest are of use.
const CROWD_RANGE: f32 = 25.0;
const ENEMY_RANGE: f32 = 90.0;
/// A friend further off than this also shows how far it is.
const FAR: f32 = 25.0;
/// A friend's far name in the way of the crosshair fades to this.
const AIMED_ALPHA: f32 = 0.35;
/// A friend's name and diamond stand this much higher, clear of their head, in pixels.
const LIFT: f32 = 24.0;
/// Behind a friend's name, so that it reads against anything.
const PLATE: Color = Color::srgba(0.02, 0.04, 0.06, 0.55);
/// Names on top of each other (in one vehicle, say) are stacked: how near counts, and the step, in pixels.
const STACK: Vec2 = Vec2::new(110.0, 17.0);

#[derive(Component)]
struct Tag(usize);

/// The diamond under a friend's name.
#[derive(Component)]
struct Diamond;

pub struct TagsPlugin;

impl Plugin for TagsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(MatchPhase::Active), spawn_tags).add_systems(Update, place_tags.in_set(ClientSet::Present).after(crate::spectate::Spectating).run_if(in_state(MatchPhase::Active)));
    }
}

fn spawn_tags(mut commands: Commands) {
    for i in 0..POOL {
        commands
            .spawn((MatchEntity, Tag(i), Node { position_type: PositionType::Absolute, width: Val::Px(220.0), margin: UiRect::left(Val::Px(-110.0)), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(3.0), ..default() }, Visibility::Hidden, GlobalZIndex(crate::layers::NAMES)))
            .with_children(|tag| {
                tag.spawn((Text::new(""), TextFont { font_size: FontSize::Px(13.0), ..default() }, TextColor(Color::WHITE), EDGE, TextLayout::justify(Justify::Center), BackgroundColor(Color::NONE)));
                tag.spawn((Diamond, Node { width: Val::Px(7.0), height: Val::Px(7.0), border: UiRect::all(Val::Px(1.0)), display: Display::None, ..default() }, BorderColor::all(Color::BLACK), BackgroundColor(Color::WHITE), UiTransform::from_rotation(Rot2::FRAC_PI_4)));
            });
    }
}

#[allow(clippy::too_many_arguments)]
fn place_tags(
    screen: Res<Screen>,
    (rules, state, settings, ui_scale): (Res<Rules>, Res<MatchState>, Res<Settings>, Res<UiScale>),
    statics: Res<Statics>,
    window: Query<&Window, With<bevy::window::PrimaryWindow>>,
    camera: Query<(&Camera, &GlobalTransform), With<WorldCamera>>,
    local: Query<&Player, With<LocalPlayer>>,
    others: Query<(&Player, &Transform, &PlayerInput, &Health), Without<LocalPlayer>>,
    mut tags: Query<(&Tag, &mut Node, &mut Visibility, &mut GlobalZIndex, &Children), Without<Diamond>>,
    mut texts: Query<(&mut Text, &mut TextColor, &mut BackgroundColor), Without<Diamond>>,
    mut diamonds: Query<(&mut Node, &mut BackgroundColor), With<Diamond>>,
    smokes: Query<(&Transform, &SmokeCloud)>,
) {
    let (Ok((camera, view)), Ok(me)) = (camera.single(), local.single()) else { return };
    let eye = view.translation();
    let forward = view.forward().as_vec3();
    let team_range = if rules.battle { CROWD_RANGE } else { TEAM_RANGE };
    // Where, what, its colour, whether it is a friend's, and how far.
    let mut shown: Vec<(Vec3, String, Color, bool, f32)> = Vec::new();
    if matches!(*screen, Screen::None | Screen::Chat) {
        for (player, transform, input, health) in &others {
            if !health.alive() {
                continue;
            }
            let head = transform.translation + Vec3::Y * (stance::eye(input.stance) + 0.55);
            let to = head - eye;
            let distance = to.length();
            let friend = !rules.pvp || player.team == me.team;
            let aimed = to.normalize_or_zero().dot(forward) > 0.9985;
            let visible = || statics.raycast(eye, to / distance.max(1e-3), distance).is_none() && !smoke_between(smokes, eye, head);
            if rules.battle && is_friend(player, me) {
                let down = state.is_downed(player.id);
                let name = if down { format!("{} IS DOWN  {}", player.name, metres(distance)) } else if distance > FAR { format!("{}  {}", player.name, metres(distance)) } else { player.name.clone() };
                let color = if down { ui::WARN } else { friend_color(&settings) };
                shown.push((head, name, if aimed && distance > FAR { color.with_alpha(AIMED_ALPHA) } else { color }, true, distance));
            } else if friend && distance < team_range || !friend && aimed && distance < ENEMY_RANGE && visible() {
                let color = if friend { TEAM_COLORS[(player.team as usize).min(1)] } else { Color::srgb(1.0, 0.35, 0.3) };
                shown.push((head, player.name.clone(), color, false, distance));
            }
        }
    }
    // Only what is on the screen takes a place; friends first, then whoever is nearest.
    shown.sort_by(|a, b| b.3.cmp(&a.3).then(a.4.total_cmp(&b.4)));
    // (The world may be drawn smaller than the window: the window is what counts.)
    let across = window.single().map_or(Vec2::new(1280.0, 720.0), |w| Vec2::new(w.width(), w.height())) / ui_scale.0.max(0.1);
    let mut placed: Vec<(Vec2, &str, Color, bool)> = Vec::new();
    for (at, name, color, friend, _) in &shown {
        let Some(ndc) = camera.world_to_ndc(view, *at).filter(|ndc| ndc.z > 0.0 && ndc.z < 1.0 && ndc.x.abs() < 1.1 && ndc.y.abs() < 1.1) else { continue };
        let mut spot = Vec2::new(ndc.x + 1.0, 1.0 - ndc.y) * 0.5 * across;
        if *friend {
            spot.y -= LIFT;
            while let Some(other) = placed.iter().find(|p| p.3 && ((p.0 - spot).abs() - STACK).max_element() < -0.01) {
                spot.y = other.0.y - STACK.y;
            }
        }
        placed.push((spot, name, *color, *friend));
        if placed.len() == POOL {
            break;
        }
    }
    for (tag, mut node, mut visibility, mut layer, children) in &mut tags {
        let Some((spot, name, color, friend)) = placed.get(tag.0) else {
            if *visibility != Visibility::Hidden {
                *visibility = Visibility::Hidden;
            }
            continue;
        };
        *visibility = Visibility::Inherited;
        // (Friends' names over everybody else's.)
        set(&mut layer.0, if *friend { crate::layers::FRIENDS } else { crate::layers::NAMES });
        node.left = Val::Px(spot.x);
        node.top = Val::Px(spot.y);
        if let Some((mut node, mut tint)) = children.get(1).and_then(|c| diamonds.get_mut(*c).ok()) {
            set(&mut node.display, if *friend { Display::Flex } else { Display::None });
            set(&mut tint.0, *color);
        }
        if let Some(&child) = children.first()
            && let Ok((mut text, mut tint, mut plate)) = texts.get_mut(child) {
                if text.0 != **name {
                    text.0 = name.to_string();
                }
                tint.0 = *color;
                set(&mut plate.0, if *friend { PLATE } else { Color::NONE });
            }
    }
}
