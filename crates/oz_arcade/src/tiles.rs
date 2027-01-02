//! A bag or a stash as a page: kinds of things along the top, a field of pictures, all about the chosen one
//! beside it, and what one has on along the bottom. A page asks for it with [`View::pack`].

use crate::{
    face::Faces,
    snap::Snaps,
    ui::{Button, Choice, DIM, GLASS, INK, Item, Line, PANEL, Press, Sheet, View, cap, paint, text, words},
};
use bevy::prelude::*;
use std::iter::Peekable;

/// What such a page has besides its things.
#[derive(Clone, Debug, PartialEq)]
pub struct Pack<A> {
    /// What is looked for, as the shell has it; the page only fills in the rest.
    pub search: String,
    /// It is being typed.
    pub typing: bool,
    /// The buttons for searching and for the next order.
    pub keys: (String, String),
    /// What they may be sorted by, and which it is.
    pub sorts: Vec<(String, bool)>,
    /// At the top right: money, and the like.
    pub corner: String,
    /// Said where there is nothing.
    pub empty: String,
    /// What one has on, in groups; the first of each is the large one.
    pub belt: Vec<Vec<Item<A>>>,
    /// Keeps the middle of the picture free, for something that stands there: fewer rows, and all of it low.
    pub stage: bool,
}

impl<A> Pack<A> {
    /// So many rows are in sight.
    pub fn rows(&self) -> usize {
        if self.stage { ROWS / 2 } else { ROWS }
    }
}

impl<A> Default for Pack<A> {
    fn default() -> Self {
        Self { search: String::new(), typing: false, keys: default(), sorts: Vec::new(), corner: String::new(), empty: "NOTHING HERE".into(), belt: Vec::new(), stage: false }
    }
}

/// Things beside each other, and rows of them in sight.
pub const ACROSS: usize = 9;
pub const ROWS: usize = 4;
/// What [`Item::picture`] is called where it is shown large.
pub const LARGE: &str = "/large";

const TILE: f32 = 76.0;
const GAP: f32 = 7.0;
const PAD: f32 = 14.0;
const WIDE: f32 = ACROSS as f32 * (TILE + GAP) - GAP + 2.0 * PAD;
/// Of the page: what is chosen stands in a panel beside them.
const ALL: f32 = WIDE + 8.0 + 340.0;
const SMALL: f32 = 13.0;
/// So much is left free at most, where something stands.
const STAGE: f32 = 330.0;

/// The first thing to show: a whole row. Keys keep the cursor in sight; the mouse moves it only with the wheel.
pub fn first(was: usize, cursor: usize, count: usize, rows: usize, loose: bool) -> usize {
    let most = count.div_ceil(ACROSS).saturating_sub(rows);
    let (was, row) = (was / ACROSS, cursor / ACROSS);
    (if loose { was } else { was.clamp((row + 1).saturating_sub(rows), row) }).min(most) * ACROSS
}

fn glass(faces: &Faces, high: Val, wide: Val) -> (Node, BackgroundColor) {
    (Node { width: wide, height: high, border_radius: faces.round(10.0), padding: UiRect::all(Val::Px(PAD)), flex_direction: FlexDirection::Column, overflow: Overflow::clip(), ..default() }, BackgroundColor(paint(GLASS, PANEL + 0.06)))
}

fn chip(to: &mut ChildSpawnerCommands, faces: &Faces, press: Press, words: &str, on: bool, accent: Vec3, high: f32, bare: bool) {
    let back = if on { paint(accent, 1.0) } else if bare { Color::NONE } else { paint(INK, 0.13) };
    to.spawn((press, Button, Node { border_radius: faces.round(6.0), height: Val::Px(high), padding: UiRect::horizontal(Val::Px(8.0)), align_items: AlignItems::Center, ..default() }, BackgroundColor(back)))
        .with_child(text(faces, words, if bare { 14.0 } else { SMALL }, if on { Vec3::ZERO } else { INK }, false));
}

/// A picture in its frame. Its rarity, or whatever its color says, is a strip below and a breath behind it.
fn tile<A>(faces: &Faces, snaps: &Snaps, item: &Item<A>, on: bool, accent: Vec3, size: f32, number: Option<usize>, tile: &mut EntityCommands) {
    let color = item.color.unwrap_or(Vec3::splat(0.5));
    let picture = item.picture.as_ref().and_then(|p| snaps.get(p));
    tile.insert((
        Node { width: Val::Px(size), height: Val::Px(size), border: UiRect::all(Val::Px(3.0)), border_radius: faces.round(8.0), align_items: AlignItems::Center, justify_content: JustifyContent::Center, flex_shrink: 0.0, ..default() },
        BackgroundColor(paint(GLASS.lerp(color, if on { 0.42 } else if item.locked { 0.03 } else { 0.16 }), 0.88)),
        BorderColor::all(if on { paint(INK, 1.0) } else if item.marked { paint(accent, 1.0) } else { paint(INK, if item.locked { 0.10 } else { 0.28 }) }),
    ))
    .with_children(|t| {
        let inside = size - 6.0;
        if let Some(picture) = picture {
            let side = inside * 0.94;
            t.spawn((ImageNode::new(picture.clone()), Node { width: Val::Px(side), height: Val::Px(side), position_type: PositionType::Absolute, left: Val::Px((inside - side) * 0.5), top: Val::Px((inside - side) * 0.5 - size * 0.03), ..default() }));
        } else if !item.label.is_empty() {
            // (Room for what stands in the corner.)
            let below = if item.value.is_empty() { 0.0 } else { 18.0 };
            t.spawn(Node { width: Val::Px(inside - 4.0), margin: UiRect::bottom(Val::Px(below)), justify_content: JustifyContent::Center, ..default() }).with_children(|c| {
                c.spawn(text(faces, item.label.clone(), SMALL, if item.locked { DIM } else { INK }, false)).insert(TextLayout::justify(Justify::Center));
            });
        }
        if item.color.is_some() && !item.locked {
            t.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(6.0), right: Val::Px(6.0), bottom: Val::Px(0.0), height: Val::Px(3.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(paint(color, 1.0))));
        }
        let corner = |top: bool, left: bool| Node { position_type: PositionType::Absolute, top: if top { Val::Px(1.0) } else { Val::Auto }, bottom: if top { Val::Auto } else { Val::Px(4.0) }, left: if left { Val::Px(3.0) } else { Val::Auto }, right: if left { Val::Auto } else { Val::Px(4.0) }, ..default() };
        let shadow = || TextShadow { offset: Vec2::splat(1.5), color: paint(Vec3::ZERO, 0.9) };
        if let Some(number) = number {
            t.spawn(corner(true, true)).with_child((text(faces, number.to_string(), SMALL, INK, true), shadow()));
        }
        if !item.more.is_empty() {
            t.spawn((Node { padding: UiRect::horizontal(Val::Px(4.0)), border_radius: faces.round(4.0), ..corner(true, true) }, BackgroundColor(paint(accent, 1.0)))).with_child(text(faces, item.more.clone(), SMALL, Vec3::ZERO, false));
        }
        if !item.value.is_empty() {
            t.spawn(corner(false, false)).with_child((text(faces, item.value.clone(), SMALL, INK, false), shadow()));
        }
    });
}

/// Words, but a measure and its bar share one line: there is not much room below a picture.
fn about(to: &mut ChildSpawnerCommands, faces: &Faces, lines: &mut Peekable<std::slice::Iter<Line>>) {
    while let Some(l) = lines.next() {
        let Some(k) = lines.peek().and_then(|next| next.bar).filter(|_| l.bar.is_none() && !l.right.is_empty()) else {
            words(to, faces, l);
            continue;
        };
        let ink = lines.next().map_or(INK, |bar| bar.color);
        to.spawn(Node { align_items: AlignItems::Center, height: Val::Px(21.0), column_gap: Val::Px(8.0), ..default() }).with_children(|r| {
            r.spawn(Node { width: Val::Px(122.0), flex_shrink: 0.0, ..default() }).with_child(text(faces, l.text.clone(), 14.0, l.color, false));
            r.spawn((Node { border_radius: BorderRadius::MAX, flex_grow: 1.0, height: Val::Px(7.0), ..default() }, BackgroundColor(paint(INK, 0.12)))).with_child((Node { border_radius: BorderRadius::MAX, width: Val::Percent(k * 100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(paint(ink, 1.0))));
            r.spawn(Node { min_width: Val::Px(56.0), flex_shrink: 0.0, justify_content: JustifyContent::FlexEnd, ..default() }).with_child(text(faces, l.right.clone(), 14.0, l.color, false));
        });
    }
}

pub(crate) fn draw<A>(commands: &mut Commands, faces: &Faces, snaps: &Snaps, view: &View<A>, pack: &Pack<A>, cursor: usize, first: usize, camera: Entity) {
    let a = view.accent;
    let rows = pack.rows();
    let high = rows as f32 * (TILE + GAP) + 2.0 * PAD + 44.0;
    let page = Node { width: Val::Percent(100.0), height: Val::Percent(100.0), position_type: PositionType::Absolute, flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::Center, row_gap: Val::Px(8.0), ..default() };
    commands.spawn((Sheet, UiTargetCamera(camera), page)).with_children(|page| {
        // What this is, what is looked for, and the kinds.
        page.spawn(glass(faces, Val::Auto, Val::Px(ALL))).with_children(|top| {
            top.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, margin: UiRect::bottom(Val::Px(9.0)), ..default() }).with_children(|row| {
                row.spawn(Node { flex_basis: Val::Px(0.0), flex_grow: 1.0, ..default() }).with_child(text(faces, view.title.clone(), 30.0, INK, true));
                let (looks, ink) = if pack.typing { (format!("{}_", pack.search), INK) } else if pack.search.is_empty() { (format!("SEARCH [{}]", pack.keys.0), INK) } else { (format!("{}   [{}]", pack.search, pack.keys.0), a) };
                row.spawn((Press::Search, Button, Node { width: Val::Px(270.0), height: Val::Px(34.0), border: UiRect::all(Val::Px(2.0)), border_radius: faces.round(6.0), padding: UiRect::horizontal(Val::Px(11.0)), align_items: AlignItems::Center, overflow: Overflow::clip(), ..default() }, BackgroundColor(paint(INK, 0.16)), BorderColor::all(if pack.typing { paint(a, 1.0) } else { Color::NONE })))
                    .with_child(text(faces, looks, 16.0, ink, false));
                row.spawn(Node { flex_basis: Val::Px(0.0), flex_grow: 1.0, justify_content: JustifyContent::FlexEnd, ..default() }).with_child(text(faces, pack.corner.clone(), 17.0, a.lerp(INK, 0.25), false));
            });
            top.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() }).with_children(|row| {
                row.spawn((Press::Turn(-1), Button, Node::default())).with_children(|c| cap(c, faces, &view.turners.0, ""));
                for (n, (name, on)) in view.tabs.iter().enumerate() {
                    chip(row, faces, Press::Tab(n), name, *on, a, 34.0, true);
                }
                row.spawn((Press::Turn(1), Button, Node::default())).with_children(|c| cap(c, faces, &view.turners.1, ""));
            });
        });
        if pack.stage {
            page.spawn(Node { flex_grow: 1.0, max_height: Val::Px(STAGE), ..default() });
        }
        page.spawn(Node { width: Val::Px(ALL), height: Val::Px(high), column_gap: Val::Px(8.0), ..default() }).with_children(|body| {
            body.spawn(glass(faces, Val::Percent(100.0), Val::Px(WIDE))).with_children(|left| {
                left.spawn(Node { flex_wrap: FlexWrap::Wrap, align_content: AlignContent::FlexStart, column_gap: Val::Px(GAP), row_gap: Val::Px(GAP), flex_grow: 1.0, ..default() }).with_children(|grid| {
                    if view.items.is_empty() {
                        grid.spawn(text(faces, pack.empty.clone(), 17.0, INK, false));
                    }
                    for (i, item) in view.items.iter().enumerate().skip(first).take(ACROSS * rows) {
                        tile(faces, snaps, item, i == cursor, a, TILE, None, &mut grid.spawn((Choice(i), Button)));
                    }
                });
                left.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(6.0), height: Val::Px(34.0), flex_shrink: 0.0, ..default() }).with_children(|row| {
                    row.spawn(text(faces, format!("[{}] SORT BY ", pack.keys.1), SMALL, DIM.lerp(INK, 0.4), false));
                    for (n, (name, on)) in pack.sorts.iter().enumerate() {
                        chip(row, faces, Press::Sort(n), name, *on, a, 34.0, false);
                    }
                    row.spawn(Node { flex_grow: 1.0, ..default() });
                    let below = view.items.len().saturating_sub(first + ACROSS * rows);
                    for (many, by, way) in [(first, -1, "ABOVE"), (below, 1, "BELOW")] {
                        if many > 0 {
                            chip(row, faces, Press::More(by), &format!("{many} {way}"), false, a, 34.0, false);
                        }
                    }
                });
            });
            body.spawn(glass(faces, Val::Percent(100.0), Val::Auto)).insert(Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), row_gap: Val::Px(3.0), ..glass(faces, Val::Percent(100.0), Val::Auto).0 }).with_children(|right| {
                let picture = view.items.get(cursor).and_then(|i| i.picture.as_ref()).and_then(|p| snaps.get(&format!("{p}{LARGE}")).or(snaps.get(p)));
                if let Some(picture) = picture.filter(|_| !pack.stage) {
                    right.spawn(Node { justify_content: JustifyContent::Center, flex_shrink: 0.0, ..default() }).with_child((ImageNode::new(picture.clone()), Node { width: Val::Px(136.0), height: Val::Px(136.0), ..default() }));
                }
                about(right, faces, &mut view.side.iter().peekable());
            });
        });
        // What one has on.
        if !pack.belt.is_empty() {
            page.spawn(Node { column_gap: Val::Px(20.0), align_items: AlignItems::FlexEnd, ..default() }).with_children(|belt| {
                let mut n = 0;
                for (g, group) in pack.belt.iter().enumerate() {
                    belt.spawn(Node { column_gap: Val::Px(4.0), align_items: AlignItems::FlexEnd, ..default() }).with_children(|row| {
                        for (i, item) in group.iter().enumerate() {
                            tile(faces, snaps, item, false, a, if i == 0 { 60.0 } else { 46.0 }, (i == 0).then_some(g + 1), &mut row.spawn((Press::Belt(n), Button)));
                            n += 1;
                        }
                    });
                }
            });
        }
        page.spawn(Node { width: Val::Px(ALL), column_gap: Val::Px(12.0), align_items: AlignItems::Center, height: Val::Px(34.0), ..default() }).with_children(|foot| crate::ui::hints(foot, faces, view));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cursor_is_always_in_sight_and_rows_are_whole() {
        for count in [0, 1, 9, 36, 37, 100] {
            let mut was = 0;
            for cursor in (0..count).chain((0..count).rev()) {
                was = first(was, cursor, count, ROWS, false);
                assert!(was.is_multiple_of(ACROSS) && (was..was + ACROSS * ROWS).contains(&cursor), "{cursor} of {count}: {was}");
            }
            // The wheel never goes past the end.
            assert!(first(1000, 0, count, ROWS, true) <= count.saturating_sub(1));
        }
    }
}
