//! What is on the glass while driving: light plates with dark writing, and keycaps for only
//! those controls the machine is wired to.

use crate::{drive::{Preview, winners}};
use bevy::{prelude::*, window::PrimaryWindow};
use oz_brick::{build::Source, control::Ctl, levels};

const PLATE: Color = Color::srgb(0.98, 0.97, 0.94);
const INK: Color = Color::srgb(0.12, 0.14, 0.18);
const SOFT: Color = Color::srgb(0.36, 0.39, 0.44);
const YELLOW: Color = Color::srgb(1.0, 0.80, 0.12);
const RED: Color = Color::srgb(0.86, 0.20, 0.16);
const GREEN: Color = Color::srgb(0.16, 0.62, 0.30);
const DIM: Color = Color::srgb(0.80, 0.79, 0.76);

#[derive(Component)]
pub struct Hud;

/// The bits that change all the time.
#[derive(Component)]
pub enum Live {
    Clock,
    /// How far along the level.
    Way,
    /// A keycap that lights while its control is pushed.
    Cap(Vec<Ctl>),
}

struct Pen<'a, 'w> {
    c: &'a mut ChildSpawnerCommands<'w>,
    font: &'a Handle<Font>,
}

impl Pen<'_, '_> {
    fn text(&mut self, say: impl Into<String>, size: f32, colour: Color) -> EntityCommands<'_> {
        self.c.spawn((Text::new(say), TextFont { font: self.font.clone(), font_size: size, ..default() }, TextColor(colour)))
    }

    /// A box with things inside.
    fn node(&mut self, node: Node, look: impl Bundle, inside: impl FnOnce(&mut Pen)) {
        let font = self.font;
        self.c.spawn((node, look)).with_children(|c| inside(&mut Pen { c, font }));
    }

    fn plate(&mut self, node: Node, colour: Color, inside: impl FnOnce(&mut Pen)) {
        self.node(node, (BackgroundColor(colour), BorderRadius::all(Val::Px(10.0)), BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.35), Val::Px(0.0), Val::Px(4.0), Val::Px(0.0), Val::Px(8.0))), inside);
    }

    fn row(&mut self, gap: f32, inside: impl FnOnce(&mut Pen)) {
        self.node(Node { align_items: AlignItems::Center, column_gap: Val::Px(gap), ..default() }, (), inside);
    }

    fn cap(&mut self, name: &str, live: Option<Vec<Ctl>>) {
        let node = Node { min_width: Val::Px(34.0), height: Val::Px(34.0), padding: UiRect::horizontal(Val::Px(8.0)), border: UiRect { left: Val::Px(2.0), right: Val::Px(2.0), top: Val::Px(2.0), bottom: Val::Px(5.0) }, align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() };
        let font = self.font;
        let mut e = self.c.spawn((node, BackgroundColor(Color::WHITE), BorderColor(SOFT), BorderRadius::all(Val::Px(7.0))));
        e.with_children(|c| { Pen { c, font }.text(name, 17.0, INK); });
        if let Some(l) = live { e.insert(Live::Cap(l)); }
    }

    fn hint(&mut self, caps: &[&str], what: &str) {
        self.row(6.0, |p| {
            for c in caps { p.cap(c, None) }
            p.text(what, 18.0, INK).insert(Node { margin: UiRect { left: Val::Px(4.0), right: Val::Px(10.0), ..default() }, ..default() });
        });
    }
}

fn padding(x: f32, y: f32) -> UiRect {
    UiRect::axes(Val::Px(x), Val::Px(y))
}

/// Short enough for a keycap.
fn cap_name(c: Ctl, key: &str, pad: bool) -> String {
    if !pad {
        return match key { "UP" => "↑".into(), "DOWN" => "↓".into(), "LEFT" => "←".into(), "RIGHT" => "→".into(), "SPACE" => "Space".into(), k => k.into() };
    }
    match c {
        Ctl::LUp => "Stick ↑", Ctl::LDown => "Stick ↓", Ctl::LLeft => "Stick ←", Ctl::LRight => "Stick →",
        c => c.name(),
    }.into()
}

/// Lays the plates out again, but only when what they say has changed.
pub fn draw(mut commands: Commands, p: Res<Preview>, old: Query<Entity, With<Hud>>, mut was: Local<String>, window: Single<&Window, With<PrimaryWindow>>, mut scale: ResMut<UiScale>) {
    let fit = (window.height() / 900.0).min(window.width() / 1400.0).max(0.55) * p.settings.ui_scale;
    if (scale.0 - fit).abs() > 0.01 { scale.0 = fit }
    let Some(play) = &p.play else { return };
    let (done, fell) = (play.now.finished[0], play.now.fell[0]);
    let now = format!("{} {} {} {} {} {done:?} {fell}", p.level, p.machine, p.auto, p.help, p.pad);
    if now == *was { return }
    *was = now;
    for e in &old { commands.entity(e).despawn() }
    let level = levels::number(p.level);
    let build = &play.builds[0];
    let parts = build.parts.len();
    // `font::install` put ours where the default one lives.
    let font = &Handle::default();
    let sheet = |node: Node| (Hud, Node { position_type: PositionType::Absolute, ..node });
    let spawn = |commands: &mut Commands, node: Node, inside: &dyn Fn(&mut Pen)| {
        commands.spawn(sheet(node)).with_children(|c| inside(&mut Pen { c, font }));
    };

    // Which level.
    spawn(&mut commands, Node { left: Val::Px(22.0), top: Val::Px(26.0), align_items: AlignItems::Stretch, column_gap: Val::Px(8.0), ..default() }, &|p| {
        p.plate(Node { width: Val::Px(74.0), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() }, YELLOW, |q| {
            for x in [10.0, 42.0] {
                q.node(Node { position_type: PositionType::Absolute, left: Val::Px(x), top: Val::Px(-7.0), width: Val::Px(22.0), height: Val::Px(8.0), ..default() }, (BackgroundColor(YELLOW), BorderRadius::top(Val::Px(4.0))), |_| {});
            }
            q.text(play.level.to_string(), 38.0, INK);
        });
        p.plate(Node { flex_direction: FlexDirection::Column, padding: padding(18.0, 10.0), row_gap: Val::Px(3.0), ..default() }, PLATE, |q| {
            q.text(level.name, 28.0, INK);
            q.text(level.place.name(), 17.0, SOFT);
        });
    });

    // The clock and how far there is to go.
    spawn(&mut commands, Node { width: Val::Percent(100.0), top: Val::Px(20.0), justify_content: JustifyContent::Center, ..default() }, &|p| {
        p.plate(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, padding: padding(20.0, 8.0), row_gap: Val::Px(6.0), width: Val::Px(230.0), ..default() }, PLATE, |q| {
            q.text("0.0", 38.0, INK).insert(Live::Clock);
            q.node(Node { width: Val::Percent(100.0), height: Val::Px(10.0), ..default() }, (BackgroundColor(DIM), BorderRadius::MAX), |q| {
                q.c.spawn((Node { width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(GREEN), BorderRadius::MAX, Live::Way));
            });
        });
    });

    // The three stars.
    let stars = [("Reach the flag".to_string(), done.is_some()), (format!("{} parts or fewer", level.par_parts), done.is_some() && parts <= level.par_parts), (format!("Under {:.0} seconds", level.par_time), done.is_some_and(|t| t <= level.par_time))];
    spawn(&mut commands, Node { right: Val::Px(22.0), top: Val::Px(20.0), ..default() }, &|p| {
        p.plate(Node { flex_direction: FlexDirection::Column, padding: padding(18.0, 12.0), row_gap: Val::Px(6.0), ..default() }, PLATE, |q| {
            for (what, won) in &stars {
                q.row(10.0, |q| {
                    q.text(if *won { "★" } else { "☆" }, 22.0, if *won { Color::srgb(0.90, 0.60, 0.0) } else { SOFT });
                    q.text(what.as_str(), 18.0, INK);
                });
            }
        });
    });

    // What the machine listens to.
    let wired: Vec<_> = build.channels.iter().enumerate().filter(|(i, _)| build.wires.iter().any(|w| w.from == Source::Channel(*i as u8))).collect();
    let key = |c: Ctl| cap_name(c, p.settings.key(c), p.pad);
    let (auto, pad) = (p.auto, p.pad);
    let many = winners(play.level).len();
    let number = p.machine + 1;
    spawn(&mut commands, Node { left: Val::Px(22.0), bottom: Val::Px(22.0), ..default() }, &|p| {
        p.plate(Node { flex_direction: FlexDirection::Column, padding: padding(16.0, 12.0), row_gap: Val::Px(8.0), ..default() }, PLATE, |q| {
            q.text(if auto { format!("Machine {number} of {many} is driving itself") } else { format!("Machine {number} of {many},  {parts} parts") }, 17.0, SOFT);
            for (_, ch) in &wired {
                q.row(6.0, |q| {
                    q.text(ch.name.as_str(), 20.0, INK).insert(Node { width: Val::Px(74.0), ..default() });
                    for side in [&ch.minus, &ch.plus] {
                        if let Some(c) = side.first() { q.cap(&key(*c), Some(side.clone())) }
                    }
                });
            }
        });
    });

    // The rest of the keys.
    let brief: &[(&[&str], &str)] = if pad { &[(&["D-pad ←", "→"], "Level"), (&["D-pad ↑"], "Machine"), (&["Back"], "Restart"), (&["Start"], "More")] } else { &[(&["1", "2"], "Level"), (&["Tab"], "Machine"), (&["R"], "Restart"), (&["H"], "More")] };
    let more: &[(&[&str], &str)] = if pad { &[(&["D-pad ↓"], "Watch it drive itself"), (&["Right stick"], "Look around")] } else { &[(&["P"], "Watch it drive itself"), (&["Drag"], "Look around"), (&["Wheel"], "Zoom"), (&["F2"], "Faster picture"), (&["F11"], "Full screen"), (&["Esc"], "Quit")] };
    let help = p.help;
    spawn(&mut commands, Node { right: Val::Px(22.0), bottom: Val::Px(22.0), ..default() }, &|p| {
        p.plate(Node { flex_direction: FlexDirection::Column, padding: padding(14.0, 10.0), row_gap: Val::Px(8.0), ..default() }, PLATE, |q| {
            if help { for (caps, what) in more { q.hint(caps, what) } }
            q.row(4.0, |q| for (caps, what) in brief { q.hint(caps, what) });
        });
    });

    if done.is_some() || fell {
        let won = stars.iter().filter(|s| s.1).count();
        spawn(&mut commands, Node { width: Val::Percent(100.0), top: Val::Percent(27.0), justify_content: JustifyContent::Center, ..default() }, &|p| {
            p.plate(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, padding: padding(40.0, 18.0), row_gap: Val::Px(10.0), ..default() }, PLATE, |q| {
                if let Some(t) = done {
                    q.text(format!("{}{}", "★".repeat(won), "☆".repeat(3 - won)), 46.0, Color::srgb(0.90, 0.60, 0.0));
                    q.text(format!("Made it in {t:.1} seconds"), 32.0, INK);
                    q.hint(&[if pad { "A" } else { "Enter" }], "Next level");
                } else {
                    q.text("Down it goes!", 34.0, RED);
                    q.text("Back to the start in a moment", 18.0, SOFT);
                }
            });
        });
    }
}

pub fn tick(p: Res<Preview>, mut live: Query<(&Live, Option<&mut Text>, &mut Node, Option<&mut BackgroundColor>)>) {
    let Some(play) = &p.play else { return };
    let level = levels::number(play.level);
    let pad = play.sim.as_ref().map(|s| s.machines[0].pad).unwrap_or_default();
    for (l, text, mut node, colour) in &mut live {
        match l {
            Live::Clock => {
                let say = format!("{:.1}", play.now.finished[0].unwrap_or(play.now.time));
                if let Some(mut t) = text && t.0 != say { t.0 = say }
            }
            Live::Way => {
                let from = level.start.x;
                let way = if play.now.finished[0].is_some() { 1.0 } else { ((play.now.focus[0].x - from) / (level.goal.lo.x - from)).clamp(0.0, 1.0) };
                node.width = Val::Percent((way * 200.0).round() / 2.0);
            }
            Live::Cap(controls) => {
                let on = controls.iter().any(|c| pad.get(*c) > 0.1);
                if let Some(mut c) = colour { c.set_if_neq(BackgroundColor(if on { YELLOW } else { Color::WHITE })); }
            }
        }
    }
}
