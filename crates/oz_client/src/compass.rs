//! The compass along the top of a battlefield: which way you look, in words and degrees to call
//! out, with the points, what teammates have marked, and your friends by name.
//!
//! North is up on every map (negative z). A friend is a person on your side, not a bot: they have
//! a colour of their own here, over their heads, on the minimap and on the field map.

use crate::{
    ClientSet,
    comms::Marker,
    hud::set,
    lobby::TEAM_COLORS,
    settings::Settings,
    ui::{self, Screen},
    view::WorldCamera,
};
use bevy::prelude::*;
use oz_sim::{bots::FIRST_BOT_ID, objective::letter, prelude::*};

/// How wide the strip is, and how much of the way round it shows.
const WIDTH: f32 = 600.0;
const SPAN: f32 = 150.0;
const HEIGHT: f32 = 60.0;
/// From the top of the screen.
const TOP: f32 = 6.0;
/// What else sits at the top moves down by this much.
const ROOM: f32 = 62.0;
/// Degrees between two lines on it.
const STEP: usize = 15;
const TICKS: usize = 360 / STEP;
/// Most marks on it at once.
const MARKS: usize = 24;
/// Bots of your side show by name only this near, and only so many.
const NEAR: f32 = 60.0;
const NEAR_COUNT: usize = 3;
/// Friends nearer than this are not pointed at.
const BESIDE: f32 = 4.0;
/// Letters are about this wide in the font names are written in; and room between two names.
const LETTER: f32 = 7.5;
const GAP: f32 = 8.0;
/// The rows of names, from the top of the strip.
const LANES: [f32; 2] = [32.0, 46.0];

const BACK: Color = Color::srgba(0.02, 0.04, 0.06, 0.74);
/// Fainter under the names, but dark enough to read them on against any sky.
const NAMES_BACK: Color = Color::srgba(0.02, 0.04, 0.06, 0.68);
const LINE: Color = Color::srgba(0.80, 0.86, 0.86, 0.55);
const NOBODY: Color = Color::srgb(0.82, 0.84, 0.86);
/// What teammates mark.
const CALLED: Color = Color::srgb(1.0, 0.82, 0.30);

/// A dark edge for small words: the usual shadow is too far off for them.
pub const EDGE: TextShadow = TextShadow { offset: Vec2::splat(1.0), color: Color::srgba(0.0, 0.0, 0.0, 0.85) };

/// The colour of friends, everywhere.
pub fn friend_color(settings: &Settings) -> Color {
    // (Blue and gold are for those who cannot tell greens apart.)
    if settings.blue_gold_markers { Color::WHITE } else { Color::srgb(0.66, 1.0, 0.32) }
}

/// Is that a person on my side?
pub fn is_friend(them: &Player, me: &Player) -> bool {
    them.id < FIRST_BOT_ID && them.id != me.id && them.team == me.team
}

/// Metres as they are said: in fives, and in tens once it is far.
pub fn metres(far: f32) -> String {
    let step = if far < 100.0 { 5.0 } else { 10.0 };
    format!("{:.0} M", (far / step).round() * step)
}

/// Degrees clockwise from north, of a way across the ground.
fn bearing(way: Vec2) -> f32 {
    way.x.atan2(-way.y).to_degrees().rem_euclid(360.0)
}

/// How far to the right of `heading` that is: -180 to 180.
fn turn(bearing: f32, heading: f32) -> f32 {
    (bearing - heading + 180.0).rem_euclid(360.0) - 180.0
}

fn word(degrees: usize) -> String {
    match degrees {
        0 => "N".into(),
        45 => "NE".into(),
        90 => "E".into(),
        135 => "SE".into(),
        180 => "S".into(),
        225 => "SW".into(),
        270 => "W".into(),
        315 => "NW".into(),
        other => format!("{other}"),
    }
}

/// Something on the compass.
#[derive(Clone, Debug, PartialEq)]
struct Mark {
    /// Degrees from north.
    bearing: f32,
    /// In a box on the line: a point's letter.
    letter: String,
    /// Under the line.
    name: String,
    color: Color,
    /// Out of sight it waits at the end nearest to it.
    stays: bool,
}

/// Where a mark is drawn.
#[derive(Clone, Debug, PartialEq)]
struct Placed {
    /// From the middle of the strip.
    x: f32,
    /// What is written, and in which of [`LANES`]; nothing where there is no room.
    name: Option<(String, usize)>,
}

/// Puts marks on the strip, the most important first: names never write over each other.
fn arrange(marks: &[Mark], heading: f32) -> Vec<Option<Placed>> {
    let half = SPAN * 0.5;
    let mut taken: [Vec<(f32, f32)>; 2] = default();
    marks
        .iter()
        .map(|mark| {
            let off = turn(mark.bearing, heading);
            if off.abs() > half && !mark.stays {
                return None;
            }
            let x = off.clamp(-half, half) / SPAN * WIDTH;
            if mark.name.is_empty() {
                return Some(Placed { x, name: None });
            }
            let name = if off < -half {
                format!("< {}", mark.name)
            } else if off > half {
                format!("{} >", mark.name)
            } else {
                mark.name.clone()
            };
            let wide = name.chars().count() as f32 * LETTER;
            // (Whole on the strip, also at its ends.)
            let middle = x.clamp((wide - WIDTH) * 0.5, (WIDTH - wide) * 0.5);
            let (from, to) = (middle - (wide + GAP) * 0.5, middle + (wide + GAP) * 0.5);
            let lane = (0..LANES.len()).find(|l| taken[*l].iter().all(|(a, b)| to <= *a || from >= *b));
            if let Some(lane) = lane {
                taken[lane].push((from, to));
            }
            Some(Placed { x: middle, name: lane.map(|lane| (name, lane)) })
        })
        .collect()
}

#[derive(Component)]
enum Bit {
    Strip,
    Tick(usize),
    Heading,
    Box(usize),
    Letter(usize),
    Name(usize),
}

/// Something else at the top of the screen, which makes room for the compass.
#[derive(Component)]
pub struct Below {
    /// How far down it is without one.
    at: f32,
    /// It keeps to the safe area by itself (it is in the HUD's root).
    safe: bool,
}

impl Below {
    /// Something in the HUD's root.
    pub fn hud(at: f32) -> Self {
        Self { at, safe: true }
    }

    /// Something right on the screen.
    pub fn screen(at: f32) -> Self {
        Self { at, safe: false }
    }
}

pub struct CompassPlugin;

impl Plugin for CompassPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(MatchPhase::Active), spawn)
            .add_systems(Update, update.in_set(ClientSet::Present).after(crate::spectate::Spectating).after(crate::view::FollowPlayer).run_if(in_state(MatchPhase::Active)));
    }
}

fn text(word: String, size: f32, color: Color) -> impl Bundle {
    (Text::new(word), TextFont { font_size: FontSize::Px(size), ..default() }, TextColor(color), EDGE, TextLayout::no_wrap())
}

fn spawn(mut commands: Commands) {
    // Everything on it is centred on a column without a width.
    let column = |top: f32| Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(top), width: Val::Px(0.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() };
    commands
        .spawn((MatchEntity, Bit::Strip, Visibility::Hidden, GlobalZIndex(crate::layers::MODE), Node { position_type: PositionType::Absolute, top: Val::Px(TOP), width: Val::Percent(100.0), justify_content: JustifyContent::Center, ..default() }))
        .with_children(|across| {
            across
                .spawn((Node { width: Val::Px(WIDTH), height: Val::Px(HEIGHT), overflow: Overflow::clip_x(), ..default() },))
                .with_children(|strip| {
                    strip.spawn((Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Px(29.0), border: UiRect::bottom(Val::Px(1.0)), ..default() }, BackgroundColor(BACK), BorderColor::all(LINE)));
                    strip.spawn((Node { position_type: PositionType::Absolute, top: Val::Px(29.0), width: Val::Percent(100.0), bottom: Val::Px(0.0), ..default() }, BackgroundColor(NAMES_BACK)));
                    for i in 0..TICKS {
                        let degrees = i * STEP;
                        let (size, color) = match degrees {
                            d if d.is_multiple_of(90) => (17.0, ui::TEXT),
                            d if d.is_multiple_of(45) => (14.0, ui::TEXT),
                            _ => (oz_core::legible::LEAST_PIXELS, ui::DIM),
                        };
                        strip.spawn((Bit::Tick(i), Visibility::Hidden, Node { height: Val::Px(29.0), justify_content: JustifyContent::SpaceBetween, ..column(0.0) })).with_children(|tick| {
                            tick.spawn(text(word(degrees), size, color));
                            tick.spawn((Node { width: Val::Px(2.0), height: Val::Px(if degrees.is_multiple_of(45) { 7.0 } else { 4.0 }), ..default() }, BackgroundColor(LINE)));
                        });
                    }
                    for i in 0..MARKS {
                        strip
                            .spawn((Bit::Box(i), Visibility::Hidden, Node { position_type: PositionType::Absolute, top: Val::Px(7.0), min_width: Val::Px(19.0), height: Val::Px(19.0), margin: UiRect::left(Val::Px(-9.5)), border: UiRect::all(Val::Px(2.0)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }, BackgroundColor(Color::srgb(0.03, 0.05, 0.07)), BorderColor::all(NOBODY)))
                            .with_children(|b| {
                                b.spawn((Bit::Letter(i), text(String::new(), oz_core::legible::LEAST_PIXELS, Color::WHITE)));
                            });
                    }
                    for i in 0..MARKS {
                        strip.spawn((Bit::Name(i), Visibility::Hidden, text(String::new(), oz_core::legible::LEAST_PIXELS, Color::WHITE), Node { position_type: PositionType::Absolute, ..default() }));
                    }
                    // Straight ahead.
                    strip.spawn(Node { left: Val::Px(WIDTH * 0.5), ..column(0.0) }).with_children(|middle| {
                        middle
                            .spawn((Node { min_width: Val::Px(44.0), height: Val::Px(22.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.0)), ..default() }, BackgroundColor(Color::srgb(0.03, 0.05, 0.07)), BorderColor::all(ui::ACCENT)))
                            .with_children(|b| {
                                b.spawn((Bit::Heading, text(String::new(), 15.0, ui::ACCENT)));
                            });
                        middle.spawn((Node { width: Val::Px(3.0), height: Val::Px(8.0), ..default() }, BackgroundColor(ui::ACCENT)));
                    });
                });
        });
}

/// What there is to show, the most important first.
fn marks(eye: Vec2, state: &MatchState, me: &Player, people: &[(&Player, Vec3)], called: &[(&Marker, String)], friend: Color) -> Vec<Mark> {
    let to = |at: Vec3| (bearing(at.xz() - eye), at.xz().distance(eye));
    let mut out = Vec::new();
    for (marker, by) in called {
        let (bearing, far) = to(marker.at);
        out.push(Mark { bearing, letter: "!".into(), name: format!("{by}: {} {}", marker.signal.label(), metres(far)), color: CALLED, stays: true });
    }
    let named = |friends: bool| {
        let mut list: Vec<_> = people.iter().filter(|(p, _)| p.id != me.id && p.team == me.team && is_friend(p, me) == friends).map(|(p, at)| (to(*at), *p)).collect();
        list.sort_by(|a, b| a.0.1.total_cmp(&b.0.1));
        list
    };
    // (Who sits beside you needs no pointing out.)
    for ((bearing, far), p) in named(true).into_iter().filter(|((_, far), _)| *far > BESIDE) {
        let down = state.is_downed(p.id);
        let name = if down { format!("{} IS DOWN", p.name) } else { format!("{} {}", p.name, metres(far)) };
        out.push(Mark { bearing, letter: String::new(), name, color: if down { ui::WARN } else { friend }, stays: true });
    }
    for (i, point) in state.obj.points.iter().enumerate() {
        let color = TEAM_COLORS.get(usize::from(point.owner)).copied().unwrap_or(NOBODY);
        out.push(Mark { bearing: to(point.at).0, letter: letter(i).into(), name: String::new(), color: if point.contested { ui::WARN } else { color }, stays: false });
    }
    for ((bearing, _), p) in named(false).into_iter().filter(|((_, far), _)| *far < NEAR).take(NEAR_COUNT) {
        out.push(Mark { bearing, letter: String::new(), name: p.name.clone(), color: TEAM_COLORS[usize::from(me.team.min(1))].with_alpha(0.75), stays: false });
    }
    out.truncate(MARKS);
    out
}

#[allow(clippy::too_many_arguments)]
fn update(
    (state, rules, settings, screen, killcam): (Res<MatchState>, Res<Rules>, Res<Settings>, Res<Screen>, Res<crate::killcam::KillCam>),
    camera: Query<&Transform, With<WorldCamera>>,
    local: Query<&Player, With<LocalPlayer>>,
    people: Query<(&Player, &Transform, &Health), Without<WorldCamera>>,
    called: Query<&Marker>,
    mut bits: Query<(&Bit, &mut Node, &mut Visibility, Option<&mut BorderColor>), Without<Below>>,
    mut words: Query<(&Bit, &mut Text, &mut TextColor)>,
    mut below: Query<(&Below, &mut Node), Without<Bit>>,
) {
    let up = rules.battle && settings.compass;
    let inset = Val::Vh(f32::from(settings.hud_inset));
    for (below, mut node) in &mut below {
        set(&mut node.top, Val::Px(below.at + if up { ROOM } else { 0.0 }));
        if !below.safe {
            set(&mut node.margin.top, inset);
        }
    }
    let on = up && matches!(*screen, Screen::None | Screen::Chat) && !killcam.playing();
    let (Ok(eye), true) = (camera.single(), on) else {
        for (bit, _, mut shown, _) in &mut bits {
            if matches!(bit, Bit::Strip) {
                shown.set_if_neq(Visibility::Hidden);
            }
        }
        return;
    };
    let ahead = eye.forward().as_vec3().xz();
    // (Looking straight up or down: whichever way the head is.)
    let heading = bearing(if ahead.length_squared() > 1e-4 { ahead } else { eye.up().as_vec3().xz() });
    let list = local.single().map_or_else(
        |_| Vec::new(),
        |me| {
            let people: Vec<_> = people.iter().filter(|(.., health)| health.alive()).map(|(p, t, _)| (p, t.translation)).collect();
            let called: Vec<_> = called.iter().map(|m| (m, if m.by == me.id { "YOU".to_string() } else { state.roster.iter().find(|r| r.id == m.by).map_or(String::new(), |r| r.name.clone()) })).collect();
            marks(eye.translation.xz(), &state, me, &people, &called, friend_color(&settings))
        },
    );
    let placed = arrange(&list, heading);
    let spot = |i: usize| placed.get(i).and_then(|p| p.as_ref());
    let show = |on: bool| if on { Visibility::Inherited } else { Visibility::Hidden };
    for (bit, mut node, mut shown, border) in &mut bits {
        let (on, x) = match *bit {
            Bit::Strip => {
                set(&mut node.margin.top, inset);
                shown.set_if_neq(Visibility::Inherited);
                continue;
            }
            Bit::Tick(i) => {
                let off = turn((i * STEP) as f32, heading);
                (off.abs() < SPAN * 0.5, off / SPAN * WIDTH)
            }
            Bit::Box(i) => {
                if let (Some(mark), Some(mut border)) = (list.get(i), border) {
                    set(&mut *border, BorderColor::all(mark.color));
                }
                (spot(i).is_some() && !list[i].letter.is_empty(), spot(i).map_or(0.0, |p| p.x))
            }
            Bit::Name(i) => {
                let name = spot(i).and_then(|p| Some((p.x, p.name.as_ref()?)));
                if let Some((_, (name, lane))) = name {
                    set(&mut node.top, Val::Px(LANES[*lane]));
                    set(&mut node.margin, UiRect::left(Val::Px(-(name.chars().count() as f32) * LETTER * 0.5)));
                }
                (name.is_some(), name.map_or(0.0, |(x, _)| x))
            }
            Bit::Heading | Bit::Letter(_) => continue,
        };
        shown.set_if_neq(show(on));
        if on {
            set(&mut node.left, Val::Px((WIDTH * 0.5 + x).round()));
        }
    }
    for (bit, mut text, mut color) in &mut words {
        match *bit {
            Bit::Heading => set(&mut text.0, format!("{:03.0}", heading.round() % 360.0)),
            Bit::Letter(i) => {
                if let Some(mark) = list.get(i) {
                    set(&mut text.0, mark.letter.clone());
                    set(&mut color.0, mark.color);
                }
            }
            Bit::Name(i) => {
                if let (Some((name, _)), Some(mark)) = (spot(i).and_then(|p| p.name.as_ref()), list.get(i)) {
                    set(&mut text.0, name.clone());
                    set(&mut color.0, mark.color);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(bearing: f32, name: &str, stays: bool) -> Mark {
        Mark { bearing, letter: String::new(), name: name.into(), color: Color::WHITE, stays }
    }

    #[test]
    fn names_can_be_read_against_any_sky() {
        use bevy::color::ColorToComponents;
        use oz_core::legible::{WRITING, contrast_on_glass};
        let flat = |c: Color| c.to_srgba().to_f32_array_no_alpha().into();
        for writing in [Color::srgb(0.66, 1.0, 0.32), Color::WHITE, CALLED, ui::TEXT] {
            let contrast = contrast_on_glass(flat(writing), flat(NAMES_BACK), NAMES_BACK.alpha());
            assert!(contrast > WRITING, "{writing:?}: {contrast}");
        }
    }

    #[test]
    fn north_is_up_the_map_and_degrees_go_clockwise() {
        for (way, degrees) in [((0.0, -1.0), 0.0), ((1.0, 0.0), 90.0), ((0.0, 1.0), 180.0), ((-1.0, 0.0), 270.0)] {
            assert!((bearing(Vec2::from(way)) - degrees).abs() < 0.01, "{way:?}");
        }
        assert_eq!(turn(10.0, 350.0), 20.0);
        assert_eq!(turn(350.0, 10.0), -20.0);
    }

    #[test]
    fn a_friend_behind_you_waits_at_the_nearer_end_and_a_bot_does_not() {
        let placed = arrange(&[named(120.0, "MAYA 40 M", true), named(240.0, "KIT 90 M", true), named(180.0, "BOT", false)], 0.0);
        let (right, left) = (placed[0].as_ref().unwrap(), placed[1].as_ref().unwrap());
        assert_eq!(right.name.as_ref().unwrap().0, "MAYA 40 M >");
        assert_eq!(left.name.as_ref().unwrap().0, "< KIT 90 M");
        assert!(right.x > 0.0 && right.x < WIDTH * 0.5 && left.x < 0.0 && left.x > -WIDTH * 0.5);
        assert!(placed[2].is_none());
    }

    #[test]
    fn names_never_write_over_each_other() {
        let crowd: Vec<Mark> = (0..6).map(|i| named(i as f32 * 2.0, "SOMEBODY 100 M", true)).collect();
        let placed = arrange(&crowd, 0.0);
        let rows: Vec<_> = placed.iter().flatten().filter_map(|p| p.name.as_ref().map(|n| (n.1, p.x))).collect();
        assert_eq!(rows.len(), 2, "one in each row, the first two");
        assert!(rows[0].0 != rows[1].0);
        assert!(placed.iter().all(|p| p.is_some()), "the rest still have their place");
    }
}
