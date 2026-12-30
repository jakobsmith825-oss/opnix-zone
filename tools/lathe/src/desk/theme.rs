//! How the desk looks: its letters, its colors, and small pieces used all over it.

use bevy_egui::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Response, RichText, Sense, Stroke, TextStyle, Ui, Vec2, WidgetText, vec2};
use super::icons::{self, Icon};
use oz_core::strokes::build_plain;
use std::sync::Arc;

/// Glowing metal: what is chosen, and what is most useful to press.
pub const HOT: Color32 = Color32::from_rgb(255, 138, 48);
/// The way it goes: play, new, right.
pub const GO: Color32 = Color32::from_rgb(110, 214, 120);
/// What is wrong, or takes something away.
pub const BAD: Color32 = Color32::from_rgb(255, 98, 86);
/// Words to be read.
pub const INK: Color32 = Color32::from_rgb(230, 233, 240);
/// Words that are not the matter at hand: names of rows, closed tabs.
pub const SOFT: Color32 = Color32::from_rgb(184, 191, 206);
/// Words that explain.
pub const DIM: Color32 = Color32::from_rgb(139, 147, 166);
/// What cannot be pressed now, and hints in empty fields.
pub const FAINT: Color32 = Color32::from_rgb(92, 99, 117);
/// Behind everything.
pub const BASE: Color32 = Color32::from_rgb(21, 23, 30);
/// Panels.
pub const PANEL: Color32 = Color32::from_rgb(28, 31, 40);
/// What one writes in.
pub const WELL: Color32 = Color32::from_rgb(15, 17, 22);
/// Buttons.
pub const PLATE: Color32 = Color32::from_rgb(45, 50, 64);
/// A button one points at.
pub const OVER: Color32 = Color32::from_rgb(60, 67, 86);
/// Behind what is chosen.
pub const LIT: Color32 = Color32::from_rgb(88, 53, 31);
/// Headings of the parts of a panel.
pub const STRIP: Color32 = Color32::from_rgb(38, 42, 54);
/// How round corners are, in points.
pub const ROUND: f32 = 5.0;
/// The three directions: x, y, z.
pub const AXES: [Color32; 3] = [Color32::from_rgb(255, 92, 92), Color32::from_rgb(126, 214, 92), Color32::from_rgb(92, 150, 255)];

/// Small heavier letters, for headings.
pub fn heavy(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("heavy".into()))
}
/// Letters of code.
pub fn code(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

/// Gives the desk its letters and colors.
pub fn dress(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::empty();
    for (name, weight, even) in [("plain", 74.0, false), ("heavy", 112.0, false), ("code", 70.0, true)] {
        fonts.font_data.insert(name.into(), Arc::new(FontData::from_owned(build_plain(name, weight, even))));
    }
    fonts.families.insert(FontFamily::Proportional, vec!["plain".into()]);
    fonts.families.insert(FontFamily::Monospace, vec!["code".into()]);
    fonts.families.insert(FontFamily::Name("heavy".into()), vec!["heavy".into()]);
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|s| {
        s.text_styles = [(TextStyle::Small, FontId::proportional(10.5)), (TextStyle::Body, FontId::proportional(12.5)), (TextStyle::Button, FontId::proportional(12.5)), (TextStyle::Heading, heavy(16.0)), (TextStyle::Monospace, code(13.0))].into();
        s.spacing.item_spacing = vec2(6.0, 4.0);
        s.spacing.button_padding = vec2(9.0, 4.5);
        s.spacing.interact_size = vec2(36.0, 22.0);
        s.spacing.combo_height = 320.0;
        s.spacing.slider_rail_height = 4.0;
        s.spacing.indent = 14.0;
        s.spacing.scroll = egui::style::ScrollStyle::solid();
        s.spacing.scroll.bar_width = 6.0;
        s.spacing.menu_margin = Margin::same(6);
        s.interaction.tooltip_delay = 0.35;
        s.interaction.selectable_labels = false;
        s.animation_time = 0.09;
        let v = &mut s.visuals;
        *v = egui::Visuals::dark();
        v.override_text_color = Some(INK);
        v.panel_fill = PANEL;
        v.window_fill = Color32::from_rgb(33, 37, 48);
        v.window_corner_radius = CornerRadius::same(9);
        v.menu_corner_radius = CornerRadius::same(7);
        v.window_stroke = Stroke::new(1.0, Color32::from_rgb(70, 78, 96));
        v.extreme_bg_color = WELL;
        v.faint_bg_color = Color32::from_rgb(36, 40, 50);
        v.selection.bg_fill = LIT;
        v.slider_trailing_fill = true;
        v.handle_shape = egui::style::HandleShape::Circle;
        v.selection.stroke = Stroke::new(1.0, HOT);
        v.hyperlink_color = HOT;
        let round = CornerRadius::same(ROUND as u8);
        for (w, fill, edge) in [
            (&mut v.widgets.noninteractive, PANEL, Color32::from_rgb(52, 58, 72)),
            (&mut v.widgets.inactive, PLATE, Color32::TRANSPARENT),
            (&mut v.widgets.hovered, OVER, Color32::from_rgb(84, 93, 117)),
            (&mut v.widgets.active, LIT, HOT),
            (&mut v.widgets.open, Color32::from_rgb(58, 65, 82), Color32::from_rgb(90, 98, 120)),
        ] {
            w.bg_fill = fill;
            w.weak_bg_fill = fill;
            w.bg_stroke = Stroke::new(1.0, edge);
            w.fg_stroke = Stroke::new(1.0, INK);
            w.corner_radius = round;
            w.expansion = 0.0;
        }
    });
}

/// Words that explain, small and dim.
pub fn dim(text: impl Into<String>) -> RichText {
    RichText::new(text).color(DIM).size(11.5)
}
/// The heading of a panel.
pub fn head(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(heavy(12.5)).color(HOT));
}
/// How a button is dressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// Like all the others.
    Plain,
    /// Only seen as a button when one points at it.
    Quiet,
    /// One of several, and it is the one.
    On,
    /// What is most useful to press.
    Hot,
    /// Goes.
    Go,
    /// Ends something.
    Bad,
}

/// A button with a small picture before its words, or with nothing else on it.
pub fn press(ui: &mut Ui, icon: impl Into<Option<Icon>>, text: &str, how: Press) -> Response {
    press_wide(ui, icon, text, how, Vec2::ZERO)
}
/// The same, at least so wide and tall, with its words in the middle.
pub fn press_wide(ui: &mut Ui, icon: impl Into<Option<Icon>>, text: &str, how: Press, least: Vec2) -> Response {
    /// Its height, the picture's, and the room between and around them, in points.
    const TALL: f32 = 24.0;
    const PICTURE: f32 = 14.0;
    const GAP: f32 = 6.0;
    const SIDE: f32 = 9.0;
    let icon = icon.into();
    let strong = matches!(how, Press::Hot | Press::Go | Press::Bad);
    let galley = ui.painter().layout_no_wrap(text.to_string(), if strong { heavy(13.0) } else { FontId::proportional(12.5) }, Color32::PLACEHOLDER);
    let words = galley.size().x;
    let inner = icon.map_or(0.0, |_| PICTURE) + if icon.is_some() && !text.is_empty() { GAP } else { 0.0 } + words;
    let side = if text.is_empty() { (TALL - PICTURE) * 0.5 } else { SIDE };
    let (rect, r) = ui.allocate_exact_size(vec2(inner + side * 2.0, TALL).max(least), Sense::click());
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), text));
    if !ui.is_rect_visible(rect) {
        return r;
    }
    let (over, down) = (r.hovered() || r.has_focus(), r.is_pointer_button_down_on());
    let own = match how { Press::Hot => HOT, Press::Go => GO, Press::Bad => BAD, Press::On => LIT, Press::Plain => PLATE, Press::Quiet => Color32::TRANSPARENT };
    let fill = match (strong, down, over) {
        (true, true, _) => own.gamma_multiply(0.8),
        (true, _, true) => own.lerp_to_gamma(Color32::WHITE, 0.22),
        (false, true, _) => LIT,
        (false, _, true) if how != Press::On => OVER,
        _ => own,
    };
    let ink = if !ui.is_enabled() { FAINT } else if strong { BASE } else if how == Press::On { HOT } else if how == Press::Quiet && !over { SOFT } else { INK };
    ui.painter().rect_filled(rect, ROUND, fill);
    let mut x = rect.center().x - inner * 0.5;
    if let Some(icon) = icon {
        icons::draw(ui.painter(), icon, egui::pos2(x + PICTURE * 0.5, rect.center().y), PICTURE, ink);
        x += PICTURE + GAP;
    }
    ui.painter().galley(egui::pos2(x, rect.center().y - galley.size().y * 0.5), galley, ink);
    r
}
/// A button that opens a list.
pub fn menu(ui: &mut Ui, icon: impl Into<Option<Icon>>, text: &str, add: impl FnOnce(&mut Ui)) -> Response {
    let r = press(ui, icon, text, Press::Plain);
    egui::Popup::menu(&r).show(add);
    r
}
/// One of several that can be on, as they stand side by side above a view.
pub fn tool(ui: &mut Ui, on: bool, icon: impl Into<Option<Icon>>, text: &str) -> Response {
    press(ui, icon, text, if on { Press::On } else { Press::Quiet })
}
/// A button that is the thing to press.
pub fn hot(ui: &mut Ui, icon: impl Into<Option<Icon>>, text: &str) -> Response {
    press(ui, icon, text, Press::Hot)
}
/// A tab: lit when it is the one that is open.
pub fn tab(ui: &mut Ui, on: bool, icon: Icon, text: &str) -> Response {
    let r = press(ui, icon, text, if on { Press::On } else { Press::Quiet });
    if on {
        ui.painter().hline(r.rect.x_range().shrink(4.0), r.rect.bottom() + 3.0, Stroke::new(2.0, HOT));
    }
    r
}
/// A small button with only a picture.
pub fn sign(ui: &mut Ui, icon: Icon, about: &str) -> Response {
    press(ui, icon, "", Press::Quiet).on_hover_text(about)
}
/// Part of a panel under a heading that opens and closes it.
pub fn section(ui: &mut Ui, title: &str, open: bool, add: impl FnOnce(&mut Ui)) {
    section_as(ui, title, title, open, add);
}
/// One whose heading changes: `key` is what it stays.
pub fn section_as(ui: &mut Ui, key: &str, title: &str, open: bool, add: impl FnOnce(&mut Ui)) {
    /// The height of a heading, in points.
    const TALL: f32 = 24.0;
    // (The same for all nodes: what one has closed stays closed.)
    let id = egui::Id::new(("section", key));
    let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, open);
    ui.add_space(3.0);
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), TALL), Sense::click());
    ui.painter().rect_filled(rect, ROUND, if r.hovered() { OVER } else { STRIP });
    icons::draw(ui.painter(), if state.is_open() { Icon::Down } else { Icon::Right }, rect.left_center() + vec2(12.0, 0.0), 10.0, DIM);
    ui.painter().text(rect.left_center() + vec2(23.0, 0.0), egui::Align2::LEFT_CENTER, title, heavy(12.0), INK);
    if r.clicked() {
        state.toggle(ui);
    }
    state.show_body_unindented(ui, |ui| {
        ui.add_space(2.0);
        add(ui);
        ui.add_space(3.0);
    });
}
/// One line to write in, as high as a button and with its words in the middle.
pub fn line<'t>(text: &'t mut String, hint: &str) -> egui::TextEdit<'t> {
    egui::TextEdit::singleline(text).hint_text(RichText::new(hint).color(FAINT)).desired_width(f32::INFINITY).min_size(vec2(0.0, 24.0)).vertical_align(egui::Align::Center).margin(Margin::symmetric(7, 2))
}
/// Yes or no, as a switch.
pub fn tick(ui: &mut Ui, on: &mut bool) -> Response {
    /// How wide and tall it is, and how much its knob is smaller, in points.
    const SIZE: Vec2 = Vec2::new(30.0, 16.0);
    const EDGE: f32 = 2.5;
    let (whole, mut r) = ui.allocate_exact_size(vec2(SIZE.x, 20.0), Sense::click());
    if r.clicked() {
        *on = !*on;
        r.mark_changed();
    }
    r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), *on, ""));
    let rect = egui::Rect::from_center_size(whole.center(), SIZE);
    let k = ui.ctx().animate_bool(r.id, *on);
    let half = SIZE.y * 0.5;
    ui.painter().rect_filled(rect, half, (if r.hovered() { OVER } else { PLATE }).lerp_to_gamma(HOT, k));
    ui.painter().circle_filled(egui::pos2(egui::lerp(rect.left() + half..=rect.right() - half, k), rect.center().y), half - EDGE, SOFT.lerp_to_gamma(BASE, k));
    r
}
/// One of several that can be on.
pub fn choice(ui: &mut Ui, on: bool, text: impl Into<WidgetText>) -> Response {
    ui.add(egui::Button::selectable(on, text))
}

/// A color as egui has it, from one that is stored.
pub fn paint(c: glam::Vec3) -> Color32 {
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgb(b(c.x), b(c.y), b(c.z))
}
/// A color to choose; true when it was changed.
pub fn color(ui: &mut Ui, c: &mut glam::Vec3) -> bool {
    // (As on the screen, which is how colors are kept: egui's other button takes them for light.)
    let mut rgb = paint(*c).to_array()[..3].try_into().unwrap_or([0; 3]);
    let changed = ui.color_edit_button_srgb(&mut rgb).changed();
    if changed {
        *c = glam::Vec3::from(rgb.map(|v| v as f32 / 255.0));
    }
    changed
}

/// The colors of the kinds' signs, by what they are for.
pub fn of_group(g: oz_lathe::kinds::Group) -> Color32 {
    use oz_lathe::kinds::Group::*;
    match g {
        Order => Color32::from_rgb(190, 196, 208),
        Look => Color32::from_rgb(255, 190, 92),
        Physics => Color32::from_rgb(104, 190, 255),
        Play => Color32::from_rgb(140, 226, 128),
        Screen => Color32::from_rgb(214, 150, 255),
    }
}
/// The picture of a kind in the color of what it is for.
pub fn kind_sign(ui: &mut Ui, kind: oz_lathe::kinds::Kind) -> Response {
    let (rect, r) = ui.allocate_exact_size(Vec2::new(18.0, 20.0), Sense::hover());
    icons::draw(ui.painter(), Icon::Kind(kind), rect.center(), 15.0, of_group(kind.facts().group));
    r
}
