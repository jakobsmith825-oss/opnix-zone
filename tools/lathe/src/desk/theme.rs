//! How the desk looks: its letters, its colors, and small pieces used all over it.

use bevy_egui::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Response, RichText, Sense, Stroke, TextStyle, Ui, Vec2, WidgetText, vec2};
use oz_core::strokes::build_plain;
use std::sync::Arc;

/// Glowing metal: what is chosen, and what is most useful to press.
pub const HOT: Color32 = Color32::from_rgb(255, 138, 48);
/// The way it goes: play, new, right.
pub const GO: Color32 = Color32::from_rgb(110, 214, 120);
/// What is wrong, or takes something away.
pub const BAD: Color32 = Color32::from_rgb(255, 98, 86);
/// Words to be read.
pub const INK: Color32 = Color32::from_rgb(222, 226, 234);
/// Words that explain.
pub const DIM: Color32 = Color32::from_rgb(140, 149, 164);
/// Behind everything.
pub const BASE: Color32 = Color32::from_rgb(24, 27, 34);
/// Panels.
pub const PANEL: Color32 = Color32::from_rgb(31, 35, 44);
/// What one writes in.
pub const WELL: Color32 = Color32::from_rgb(18, 20, 26);
/// Buttons.
pub const PLATE: Color32 = Color32::from_rgb(48, 54, 67);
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
        s.spacing.button_padding = vec2(8.0, 3.5);
        s.spacing.interact_size = vec2(36.0, 21.0);
        s.spacing.indent = 14.0;
        s.spacing.scroll = egui::style::ScrollStyle::solid();
        s.spacing.scroll.bar_width = 7.0;
        s.spacing.menu_margin = Margin::same(6);
        s.interaction.tooltip_delay = 0.35;
        s.interaction.selectable_labels = false;
        s.animation_time = 0.09;
        let v = &mut s.visuals;
        *v = egui::Visuals::dark();
        v.override_text_color = Some(INK);
        v.panel_fill = PANEL;
        v.window_fill = Color32::from_rgb(37, 42, 53);
        v.window_stroke = Stroke::new(1.0, Color32::from_rgb(70, 78, 96));
        v.extreme_bg_color = WELL;
        v.faint_bg_color = Color32::from_rgb(36, 40, 50);
        v.selection.bg_fill = Color32::from_rgb(150, 76, 22);
        v.selection.stroke = Stroke::new(1.0, HOT);
        v.hyperlink_color = HOT;
        let round = CornerRadius::same(4);
        for (w, fill, edge) in [
            (&mut v.widgets.noninteractive, PANEL, Color32::from_rgb(52, 58, 72)),
            (&mut v.widgets.inactive, PLATE, Color32::TRANSPARENT),
            (&mut v.widgets.hovered, Color32::from_rgb(64, 72, 90), Color32::from_rgb(110, 120, 145)),
            (&mut v.widgets.active, Color32::from_rgb(150, 76, 22), HOT),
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
/// A button that is the thing to press.
pub fn hot(ui: &mut Ui, text: &str) -> Response {
    ui.add(egui::Button::new(RichText::new(text).font(heavy(13.0)).color(BASE)).fill(HOT))
}
/// A tab: lit when it is the one that is open.
pub fn tab(ui: &mut Ui, on: bool, text: &str) -> Response {
    let words = RichText::new(text).font(heavy(12.5)).color(if on { HOT } else { DIM });
    let r = ui.add(egui::Button::new(words).fill(if on { WELL } else { Color32::TRANSPARENT }).stroke(Stroke::NONE));
    if on {
        ui.painter().hline(r.rect.x_range(), r.rect.bottom() - 1.0, Stroke::new(2.0, HOT));
    }
    r
}
/// A small square button with one sign.
pub fn sign(ui: &mut Ui, sign: &str, about: &str) -> Response {
    ui.add(egui::Button::new(RichText::new(sign).font(heavy(12.0))).min_size(Vec2::splat(21.0))).on_hover_text(about)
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
    let mut rgb = c.to_array();
    let changed = ui.color_edit_button_rgb(&mut rgb).changed();
    if changed {
        *c = rgb.into();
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
/// The sign of a kind on a small plate.
pub fn kind_sign(ui: &mut Ui, kind: oz_lathe::kinds::Kind) -> Response {
    let (rect, r) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
    let c = of_group(kind.facts().group);
    ui.painter().rect_filled(rect, 3.0, c.gamma_multiply(0.2));
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, kind.facts().sign, heavy(10.5), c);
    r
}
