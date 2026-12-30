//! What scripts said and got wrong, and the bar at the bottom of the desk.

use super::{Desk, Space, theme};
use bevy_egui::egui::{self, RichText};
use oz_arcade::controls::Menu;
use oz_lathe::{doc::Shelf, script::Said};
use theme::{BAD, GO, INK};

impl Desk {
    /// The bar at the bottom: hints, how much has been said, and all of it when it is open.
    pub(super) fn foot(&mut self, ui: &mut egui::Ui, menu: &Menu) {
        egui::Panel::bottom("foot").exact_size(24.0).frame(egui::Frame::new().fill(theme::BASE).inner_margin(egui::Margin::symmetric(8, 2))).show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                let wrong = self.log.iter().filter(|l| l.wrong).count();
                let words = if wrong > 0 { RichText::new(format!("OUTPUT: {wrong} WRONG")).color(BAD) } else { RichText::new(format!("OUTPUT ({})", self.log.len())) };
                if theme::choice(ui, self.output, words).clicked() {
                    self.output = !self.output;
                }
                ui.label(theme::dim(self.hint(menu)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(theme::dim(if self.unsaved.is_some() { "CHANGED" } else { "SAVED" }));
                });
            });
        });
        if self.output {
            egui::Panel::bottom("output").resizable(true).default_size(120.0).size_range(50.0..=420.0).frame(egui::Frame::new().fill(theme::WELL).inner_margin(6)).show(ui, |ui| self.said(ui));
        }
    }

    fn hint(&self, menu: &Menu) -> String {
        let pad = menu.device.is_pad();
        if self.held {
            return format!("PLAYING. {} GIVES THE POINTER BACK", if pad { menu.family.label(oz_arcade::prelude::GamepadButton::Start) } else { "ESC" });
        }
        if self.session.is_some() {
            return if self.halt().is_some() { "F5 GO ON   F10 OVER   F11 INTO   SHIFT+F11 OUT   F8 STOP PLAYING" } else { "CLICK INTO THE VIEW TO GO ON PLAYING" }.into();
        }
        if pad {
            let l = |b| menu.family.label(b);
            use oz_arcade::prelude::GamepadButton as G;
            return format!("{} CLICK   {} BACK   {} MENU   {}/{} WORKSPACE   {}/{} ZOOM   HOLD {} CHOOSE MORE", l(G::South), l(G::East), l(G::West), l(G::LeftTrigger), l(G::RightTrigger), l(G::LeftTrigger2), l(G::RightTrigger2), l(G::RightThumb));
        }
        match self.space {
            Space::Scene if self.screen.on => "DRAG WIDGETS, ALSO INTO EACH OTHER   PULL THE KNOBS TO SIZE   DOUBLE CLICK TO WRITE   ARROWS NUDGE   CTRL NO STEPS   B WORLD".into(),
            Space::Scene => "RIGHT MOUSE + WASD FLY   MIDDLE TURN   WHEEL ZOOM   F FIND   Q W E R TOOLS   SHIFT+A ADD".into(),
            Space::Bench(Shelf::Scripts) => "CTRL+P GO TO   CTRL+F FIND   F12 WHERE IT IS MADE   F9 STOP HERE   F5 PLAY   RIGHT CLICK FOR MORE".into(),
            Space::Bench(Shelf::Models) => match (self.model.clip.is_some(), self.model.hand) {
                (true, _) => "PULL HANDS, FEET AND BODY INTO PLACE   E RINGS   SPACE PLAY   , . KEY TO KEY   CTRL+C/V COPY KEYS   DEL REMOVE",
                (_, super::model::Hand::Shape) => "DRAG PIECES OVER THE MODEL   SHIFT CHOOSE MORE   W E R HANDLES   P DRAW   B PAINT   M BOTH SIDES   CTRL+D ONE MORE   F FIND",
                _ => "V BACK TO SHAPING   [ ] WIDTH   M BOTH SIDES   RIGHT MOUSE TURNS   CTRL+Z TAKES BACK",
            }.into(),
            Space::Bench(Shelf::Sprites) => "B PEN   E RUB   D SHADE   G FILL   V CHOOSE A PART   ALT TAKE COLOR   [ ] WIDTH   WHEEL ZOOM   MIDDLE PUSH   CTRL+C/V BETWEEN SPRITES".into(),
            _ => String::new(),
        }
    }

    fn said(&mut self, ui: &mut egui::Ui) {
        let mut go = None;
        let mut wipe = false;
        egui::Panel::right("wipe").resizable(false).exact_size(64.0).show_separator_line(false).frame(egui::Frame::NONE).show(ui, |ui| wipe = theme::press(ui, None, "CLEAR", theme::Press::Quiet).clicked());
        egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink(false).show(ui, |ui| {
            if self.log.is_empty() {
                ui.label(theme::dim("What scripts print, and what went wrong, is shown here."));
            }
            for Said { text, wrong, place, times } in &self.log {
                ui.horizontal_top(|ui| {
                    if let Some((script, line)) = place && ui.link(RichText::new(format!("{script}:{line}")).font(theme::code(12.0))).on_hover_text("Shows that line").clicked() {
                        go = Some((script.clone(), *line));
                    }
                    let many = if *times > 1 { format!("  x{times}") } else { String::new() };
                    ui.add(egui::Label::new(RichText::new(format!("{text}{many}")).font(theme::code(12.0)).color(if *wrong { BAD } else if text.starts_with('>') { GO } else { INK })).wrap());
                });
            }
        });
        if wipe {
            self.log.clear();
        }
        if let Some((script, line)) = go {
            self.show(Shelf::Scripts, &script);
            self.code.go(line as usize);
        }
    }
}
