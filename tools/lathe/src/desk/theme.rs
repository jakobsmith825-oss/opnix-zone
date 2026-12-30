//! How the desk looks: its letters, its colors, and small pieces used all over it.

use bevy_egui::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Response, RichText, Sense, Stroke, TextStyle, Ui, Vec2, vec2};
use super::{icons::{self, Icon}, parts::{self, Tip}};
use bevy_egui::egui::epaint::text::{FontTweak, HintingTarget, SmoothHinting};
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
pub const DIM: Color32 = Color32::from_rgb(158, 166, 184);
/// What cannot be pressed now, and hints in empty fields.
pub const FAINT: Color32 = Color32::from_rgb(112, 120, 139);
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
pub const LIT: Color32 = Color32::from_rgb(72, 46, 34);
/// Thin lines around and between things.
pub const EDGE: Color32 = Color32::from_rgb(52, 58, 72);
/// The same around what one points at.
pub const EDGE_OVER: Color32 = Color32::from_rgb(74, 82, 101);
/// The bright edge along the top of what stands out, as if a lamp hung over the desk.
pub const SHINE: Color32 = Color32::from_rgb(70, 78, 95);
/// The cool end of what glows: where [`HOT`] fades to.
pub const EMBER: Color32 = Color32::from_rgb(214, 74, 48);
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
        /// How much lower letters stand than a font has them by itself, by their size: so the
        /// middle of a capital is the middle of its line, and words are in the middle of buttons.
        const LOWER: f32 = 0.09;
        // Upright strokes are laid on whole pixels too, not only level ones: sharp letters are
        // easier to read than evenly spaced ones.
        let sharp = SmoothHinting { preserve_linear_metrics: false, ..Default::default() };
        let tweak = FontTweak { y_offset_factor: LOWER, hinting_target: HintingTarget::Smooth(sharp), ..Default::default() };
        fonts.font_data.insert(name.into(), Arc::new(FontData::from_owned(face.build(name)).tweak(tweak)));
    }
    fonts.families.insert(FontFamily::Proportional, vec!["plain".into()]);
    fonts.families.insert(FontFamily::Monospace, vec!["code".into()]);
    fonts.families.insert(FontFamily::Name("heavy".into()), vec!["heavy".into()]);
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|s| {
        s.text_styles = [(TextStyle::Small, FontId::proportional(12.0)), (TextStyle::Body, FontId::proportional(14.0)), (TextStyle::Button, FontId::proportional(14.0)), (TextStyle::Heading, heavy(17.0)), (TextStyle::Monospace, code(14.0))].into();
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
        v.selection.bg_fill = Color32::from_rgb(122, 66, 34);
        v.text_cursor.stroke = Stroke::new(1.5, HOT);
        // (Still to be read: one wants to know what it is that cannot be done.)
        v.disabled_alpha = 0.55;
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
    RichText::new(text).color(DIM).size(13.0)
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
    const PICTURE: f32 = 15.0;
    const GAP: f32 = 7.0;
    const SIDE: f32 = 10.0;
    let icon = icon.into();
    let strong = matches!(how, Press::Hot | Press::Go | Press::Bad);
    let galley = ui.painter().layout_no_wrap(text.to_string(), if strong { heavy(14.0) } else { FontId::proportional(14.0) }, Color32::PLACEHOLDER);
    let words = galley.size().x;
    let inner = icon.map_or(0.0, |_| PICTURE) + if icon.is_some() && !text.is_empty() { GAP } else { 0.0 } + words;
    let side = if text.is_empty() { (TALL - PICTURE) * 0.5 } else { SIDE };
    let (rect, r) = ui.allocate_exact_size(vec2(inner + side * 2.0, TALL).max(least), Sense::click());
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), text));
    if !ui.is_rect_visible(rect) {
        return r;
    }
    let (over, down) = (parts::is_over(&r), parts::is_down(&r));
    // (What cannot be pressed does not shine.)
    let (strong, how) = if ui.is_enabled() { (strong, how) } else { (false, if strong { Press::Plain } else { how }) };
    let own = match how { Press::Hot => HOT, Press::Go => GO, Press::Bad => BAD, Press::On => LIT, Press::Plain => PLATE, Press::Quiet => Color32::TRANSPARENT };
    // (Colors come and go softly under the hand; a press answers at once.)
    let k = ui.ctx().animate_bool_with_time(r.id.with("over"), over, super::parts::QUICK);
    let ink = if strong { BASE } else if how == Press::On { HOT } else if how == Press::Quiet { SOFT.lerp_to_gamma(INK, k) } else { INK };
    let p = ui.painter();
    match how {
        _ if strong => {
            let (top, low) = if down { (own.gamma_multiply(0.72), own.gamma_multiply(0.84)) } else { (own.lerp_to_gamma(Color32::WHITE, 0.16 + 0.16 * k), own.lerp_to_gamma(BASE, 0.12 * (1.0 - k))) };
            parts::shade(p, rect, ROUND, top, low, true);
            parts::shine(p, rect, ROUND, Color32::WHITE.gamma_multiply(if down { 0.0 } else { 0.38 }));
        }
        Press::On => {
            parts::glow(p, rect, ROUND, 0.10 * k);
            p.rect_stroke(rect, ROUND, Stroke::new(1.0, HOT.gamma_multiply(0.45 + 0.3 * k)), egui::StrokeKind::Inside);
        }
        Press::Quiet => {
            p.rect_filled(rect, ROUND, if down { LIT } else { OVER.gamma_multiply(k) });
        }
        _ => parts::plate(p, rect, k, down),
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
    parts::popup(&r).show(|ui| {
        // (As wide as its words need, and no more.)
        ui.set_max_width(parts::MENU);
        add(ui);
    });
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
    let over = parts::is_over(&r);
    let k = ui.ctx().animate_bool_with_time(r.id.with("over"), over, parts::QUICK);
    // (Fades to the right: a heading, and no button.)
    parts::shade(ui.painter(), rect, ROUND, STRIP.lerp_to_gamma(OVER, k), STRIP.gamma_multiply(0.25).lerp_to_gamma(OVER, k * 0.6), false);
    parts::chevron(ui.painter(), rect.left_center() + vec2(12.0, 0.0), state.openness(ui.ctx()), if over { HOT } else { DIM });
    ui.painter().text(rect.left_center() + vec2(24.0, 0.0), egui::Align2::LEFT_CENTER, title, heavy(14.0), INK);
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
    const SIZE: Vec2 = Vec2::new(36.0, 20.0);
    const RIM: f32 = 3.0;
    let (whole, mut r) = ui.allocate_exact_size(vec2(SIZE.x, parts::TALL), Sense::click());
    if r.clicked() {
        *on = !*on;
        r.mark_changed();
    }
    r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), *on, ""));
    let rect = egui::Rect::from_center_size(whole.center(), SIZE);
    let k = ui.ctx().animate_bool(r.id, *on);
    let over = ui.ctx().animate_bool_with_time(r.id.with("over"), parts::is_over(&r), parts::QUICK);
    let half = SIZE.y * 0.5;
    let p = ui.painter();
    p.rect(rect, half, WELL, Stroke::new(1.0, EDGE_OVER.lerp_to_gamma(SOFT, over * 0.5)), egui::StrokeKind::Inside);
    if k > 0.0 {
        parts::shade(p, rect, half, EMBER.lerp_to_gamma(HOT, 0.35 + 0.4 * over).gamma_multiply(k), HOT.lerp_to_gamma(Color32::WHITE, 0.15 * over).gamma_multiply(k), false);
    }
    // The knob: a little wider while it is held, with a shadow under it.
    let wide = half - RIM + if parts::is_down(&r) { 1.0 } else { 0.0 };
    let at = egui::pos2(egui::lerp(rect.left() + half..=rect.right() - half, k), rect.center().y);
    p.circle_filled(at + vec2(0.0, 1.0), wide + 0.5, Color32::from_black_alpha(90));
    p.circle_filled(at, wide, DIM.lerp_to_gamma(Color32::WHITE, k.max(over * 0.6)));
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
