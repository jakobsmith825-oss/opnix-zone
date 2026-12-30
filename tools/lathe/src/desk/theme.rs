//! How the desk looks: its letters, its colors, and small pieces used all over it.

use bevy_egui::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Response, RichText, Sense, Stroke, TextStyle, Ui, Vec2, vec2};
use super::{icons::{self, Icon}, parts::{self, Tip}};
use oz_core::letters::Face;
use std::sync::Arc;

/// Glowing metal: what is chosen, and what is most useful to press.
pub const HOT: Color32 = Color32::from_rgb(255, 146, 64);
/// The way it goes: play, new, right.
pub const GO: Color32 = Color32::from_rgb(96, 202, 122);
/// What is wrong, or takes something away.
pub const BAD: Color32 = Color32::from_rgb(244, 104, 96);
/// Words to be read.
pub const INK: Color32 = Color32::from_rgb(234, 237, 243);
/// Words that are not the matter at hand: names of rows, closed tabs.
pub const SOFT: Color32 = Color32::from_rgb(188, 194, 207);
/// Words that explain.
pub const DIM: Color32 = Color32::from_rgb(146, 153, 170);
/// What cannot be pressed now, and hints in empty fields.
pub const FAINT: Color32 = Color32::from_rgb(98, 105, 122);
/// Behind everything.
pub const BASE: Color32 = Color32::from_rgb(17, 19, 24);
/// Panels.
pub const PANEL: Color32 = Color32::from_rgb(25, 28, 35);
/// What lies over the others: lists, tips, sheets.
pub const CARD: Color32 = Color32::from_rgb(31, 35, 44);
/// What one writes in.
pub const WELL: Color32 = Color32::from_rgb(16, 18, 23);
/// Buttons.
pub const PLATE: Color32 = Color32::from_rgb(42, 47, 58);
/// A button one points at.
pub const OVER: Color32 = Color32::from_rgb(55, 61, 76);
/// Behind what is chosen.
pub const LIT: Color32 = Color32::from_rgb(64, 45, 33);
/// Thin lines around and between things.
pub const EDGE: Color32 = Color32::from_rgb(46, 51, 63);
/// The same around what one points at.
pub const EDGE_OVER: Color32 = Color32::from_rgb(74, 82, 101);
/// How far a slider is.
pub const BAR: Color32 = Color32::from_rgb(74, 55, 44);
/// The same when one points at it.
pub const BAR_OVER: Color32 = Color32::from_rgb(98, 69, 50);
/// Headings of the parts of a panel.
pub const STRIP: Color32 = Color32::from_rgb(32, 36, 45);
/// How round corners are, in points.
pub const ROUND: f32 = 6.0;
/// The three directions: x, y, z.
pub const AXES: [Color32; 3] = [Color32::from_rgb(244, 96, 96), Color32::from_rgb(122, 208, 98), Color32::from_rgb(96, 152, 250)];

/// A name as it is shown: `dust_rally` is "Dust rally".
pub fn nice(name: impl AsRef<str>) -> String {
    let name = name.as_ref().replace('_', " ");
    let name = if name.chars().any(char::is_lowercase) { name } else { name.to_lowercase() };
    let mut c = name.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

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
    for (name, face) in [("plain", Face::PLAIN), ("heavy", Face::HEAVY), ("code", Face::CODE)] {
        fonts.font_data.insert(name.into(), Arc::new(FontData::from_owned(face.build(name))));
    }
    fonts.families.insert(FontFamily::Proportional, vec!["plain".into()]);
    fonts.families.insert(FontFamily::Monospace, vec!["code".into()]);
    fonts.families.insert(FontFamily::Name("heavy".into()), vec!["heavy".into()]);
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|s| {
        s.text_styles = [(TextStyle::Small, FontId::proportional(11.5)), (TextStyle::Body, FontId::proportional(13.5)), (TextStyle::Button, FontId::proportional(13.5)), (TextStyle::Heading, heavy(17.0)), (TextStyle::Monospace, code(13.5))].into();
        s.spacing.item_spacing = vec2(7.0, 5.0);
        s.spacing.button_padding = vec2(10.0, 5.0);
        s.spacing.interact_size = vec2(36.0, 24.0);
        s.spacing.indent = 14.0;
        s.spacing.scroll = egui::style::ScrollStyle::thin();
        s.spacing.scroll.bar_width = 7.0;
        s.spacing.scroll.floating_width = 3.0;
        s.spacing.scroll.floating_allocated_width = 7.0;
        s.spacing.menu_margin = Margin::same(6);
        s.interaction.tooltip_delay = 0.35;
        s.interaction.selectable_labels = false;
        s.animation_time = 0.1;
        let v = &mut s.visuals;
        *v = egui::Visuals::dark();
        v.override_text_color = Some(INK);
        v.panel_fill = PANEL;
        v.window_fill = CARD;
        v.window_corner_radius = CornerRadius::same(10);
        v.menu_corner_radius = CornerRadius::same(9);
        v.window_stroke = Stroke::new(1.0, EDGE_OVER);
        v.popup_shadow = egui::Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(110) };
        v.extreme_bg_color = WELL;
        v.faint_bg_color = Color32::from_rgb(36, 40, 50);
        v.selection.bg_fill = LIT;
        v.slider_trailing_fill = true;
        v.handle_shape = egui::style::HandleShape::Circle;
        v.selection.stroke = Stroke::new(1.0, HOT);
        v.hyperlink_color = HOT;
        let round = CornerRadius::same(ROUND as u8);
        for (w, fill, edge) in [
            (&mut v.widgets.noninteractive, PANEL, EDGE),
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
    RichText::new(text).color(DIM).size(12.5)
}
/// The heading of a panel.
pub fn head(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(heavy(14.0)).color(INK));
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
    const TALL: f32 = super::parts::TALL;
    const PICTURE: f32 = 14.0;
    const GAP: f32 = 7.0;
    const SIDE: f32 = 10.0;
    let icon = icon.into();
    let strong = matches!(how, Press::Hot | Press::Go | Press::Bad);
    let galley = ui.painter().layout_no_wrap(text.to_string(), if strong { heavy(13.5) } else { FontId::proportional(13.5) }, Color32::PLACEHOLDER);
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
    if how == Press::Plain {
        ui.painter().rect_stroke(rect, ROUND, Stroke::new(1.0, if over { EDGE_OVER } else { EDGE }), egui::StrokeKind::Inside);
    }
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
/// A small button with only a picture.
pub fn sign(ui: &mut Ui, icon: Icon, about: &str) -> Response {
    press(ui, icon, "", Press::Quiet).tip(about)
}
/// Part of a panel under a heading that opens and closes it.
pub fn section(ui: &mut Ui, title: &str, open: bool, add: impl FnOnce(&mut Ui)) {
    section_as(ui, title, title, open, add);
}
/// One whose heading changes: `key` is what it stays.
pub fn section_as(ui: &mut Ui, key: &str, title: &str, open: bool, add: impl FnOnce(&mut Ui)) {
    /// The height of a heading, in points.
    const TALL: f32 = 26.0;
    // (The same for all nodes: what one has closed stays closed.)
    let id = egui::Id::new(("section", key));
    let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, open);
    ui.add_space(3.0);
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), TALL), Sense::click());
    ui.painter().rect_filled(rect, ROUND, if r.hovered() { OVER } else { STRIP });
    icons::draw(ui.painter(), if state.is_open() { Icon::Down } else { Icon::Right }, rect.left_center() + vec2(12.0, 0.0), 10.0, DIM);
    ui.painter().text(rect.left_center() + vec2(24.0, 0.0), egui::Align2::LEFT_CENTER, title, heavy(13.0), INK);
    if r.clicked() {
        state.toggle(ui);
    }
    state.show_body_unindented(ui, |ui| {
        ui.add_space(2.0);
        add(ui);
        ui.add_space(3.0);
    });
}
/// One line to write in.
pub fn line<'t>(text: &'t mut String, hint: &str) -> parts::Line<'t> {
    parts::Line::new(text, hint)
}
/// Yes or no, as a switch.
pub fn tick(ui: &mut Ui, on: &mut bool) -> Response {
    /// How wide and tall it is, and how much its knob is smaller, in points.
    const SIZE: Vec2 = Vec2::new(34.0, 18.0);
    const EDGE: f32 = 2.5;
    let (whole, mut r) = ui.allocate_exact_size(vec2(SIZE.x, 24.0), Sense::click());
    if r.clicked() {
        *on = !*on;
        r.mark_changed();
    }
    r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), *on, ""));
    let rect = egui::Rect::from_center_size(whole.center(), SIZE);
    let k = ui.ctx().animate_bool(r.id, *on);
    let half = SIZE.y * 0.5;
    ui.painter().rect_filled(rect, half, (if r.hovered() { EDGE_OVER } else { OVER }).lerp_to_gamma(HOT, k));
    ui.painter().circle_filled(egui::pos2(egui::lerp(rect.left() + half..=rect.right() - half, k), rect.center().y), half - EDGE, INK.lerp_to_gamma(BASE, k));
    r
}
/// One of several that can be on.
pub fn choice(ui: &mut Ui, on: bool, text: impl AsRef<str>) -> Response {
    press(ui, None, text.as_ref(), if on { Press::On } else { Press::Quiet })
}

/// A color as egui has it, from one that is stored.
pub fn paint(c: glam::Vec3) -> Color32 {
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgb(b(c.x), b(c.y), b(c.z))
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
