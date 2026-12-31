//! What scripts said and got wrong, and the bar at the bottom of the desk.

use super::parts::{self, Slide, Tip};
use super::icons::{self, Icon};
use super::{Desk, Space, theme};
use bevy_egui::egui::{self, RichText};
use oz_arcade::controls::Menu;
use gos_core::{doc::Shelf, script::Said};
use theme::{BAD, GO, INK};

impl Desk {
    /// The bar at the bottom: hints, how much has been said, and all of it when it is open.
    pub(super) fn foot(&mut self, ui: &mut egui::Ui, menu: &Menu) {
        egui::Panel::bottom("foot").exact_size(30.0).frame(egui::Frame::new().fill(theme::BASE).inner_margin(egui::Margin::symmetric(8, 2))).show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                let wrong = self.log.iter().filter(|l| l.wrong).count();
                let words = if wrong > 0 { format!("Output: {wrong} wrong") } else { format!("Output  {}", self.log.len()) };
                if theme::press(ui, None, &words, if self.output { theme::Press::On } else if wrong > 0 { theme::Press::Bad } else { theme::Press::Quiet }).clicked() {
                    self.output = !self.output;
                }
                let hint = self.hint(menu);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if self.ears.lost {
                        ui.label(RichText::new("No sound device found").size(13.0).color(BAD)).tip("gos-engine could not open anything that plays sound. Check that speakers or headphones are connected and chosen in your system's settings, then start gos-engine again.");
                    }
                    let mut v = self.loud.0;
                    if ui.add(Slide::new(&mut v, 0.0..=1.0).step_by(0.05).wide(74.0).bare()).tip("How loud everything is").changed() {
                        self.loud.1 = Some(v);
                    }
                    let (rect, r) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
                    icons::draw(ui.painter(), Icon::Shelf(Shelf::Sounds), rect.center(), 15.0, if v <= 0.0 { BAD } else if r.hovered() { INK } else { theme::DIM });
                    if r.tip(if v <= 0.0 { "Silent. Click to hear again" } else { "Click for silence" }).clicked() {
                        self.loud.1 = Some(if v > 0.0 { 0.0 } else { 0.8 });
                    }
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| ui.add(egui::Label::new(theme::dim(hint)).truncate()));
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
            return format!("Playing. {} gives the pointer back", if pad { menu.family.label(oz_arcade::prelude::GamepadButton::Start) } else { "Esc" });
        }
        if self.session.is_some() {
            return if self.halt().is_some() { "F5 go on   F10 over   F11 into   Shift+F11 out   F8 stop playing" } else { "Click into the view to go on playing" }.into();
        }
        if pad {
            let l = |b| menu.family.label(b);
            use oz_arcade::prelude::GamepadButton as G;
            return format!("{} click   {} back   {} menu   {}/{} workspace   {}/{} zoom   hold {} choose more", l(G::South), l(G::East), l(G::West), l(G::LeftTrigger), l(G::RightTrigger), l(G::LeftTrigger2), l(G::RightTrigger2), l(G::RightThumb));
        }
        match self.space {
            Space::Scene if self.screen.on => "Drag widgets, also into each other   pull the knobs to size   double click to write   arrows nudge   Ctrl no steps   B world".into(),
            Space::Scene => "Right mouse + WASD fly   middle turn   wheel zoom   F find   Q W E R tools   M ruler   Ctrl+A add   Ctrl+/ all keys".into(),
            Space::Bench(Shelf::Scripts) => "Ctrl+Alt+F go to   Ctrl+F find   F12 where it is made   F9 stop here   F5 play   right click for more".into(),
            Space::Bench(Shelf::Models) => match (self.model.clip.is_some(), self.model.hand) {
                (true, _) => "Pull hands, feet and body into place   E rings   space play   , . Key to key   K key   Ctrl+C/V copy keys   Del remove",
                (_, super::model::Hand::Shape) => "Drag pieces over the model   Shift choose more   W E R handles   P draw   B paint   M both sides   Ctrl+D one more   F find",
                _ => "V back to shaping   [ ] width   M both sides   right mouse turns   Ctrl+Z takes back",
            }.into(),
            Space::Bench(Shelf::Sprites) => "B pen   E rub   D shade   G fill   V choose a part   Alt take color   [ ] width   wheel zoom   middle push   Ctrl+C/V between sprites".into(),
            Space::Bench(Shelf::Sounds) => "Space play   drag a number   right click back to usual   Ctrl+Z takes back".into(),
            Space::Bench(Shelf::Songs) => "Space play and stop   click a note in   drag to move or hold   right click takes away   Ctrl+Z takes back".into(),
            _ => "Ctrl+Shift+P find anything   Ctrl+/ all keys".into(),
        }
    }

    fn said(&mut self, ui: &mut egui::Ui) {
        let mut go = None;
        let mut wipe = false;
let mut copy = false;
        egui::Panel::right("wipe").resizable(false).exact_size(76.0).show_separator_line(false).frame(egui::Frame::NONE).show(ui, |ui| {
            wipe = theme::press(ui, None, "Clear", theme::Press::Quiet).tip("Ctrl+Shift+K").clicked();
            copy = ui.add_enabled_ui(!self.log.is_empty(), |ui| theme::press(ui, None, "Copy", theme::Press::Quiet)).inner.tip("Copies all of it").clicked();
        });
        if copy {
            let line = |s: &Said| s.place.as_ref().map_or_else(|| s.text.clone(), |(script, line)| format!("{script}:{line} {}", s.text));
            ui.ctx().copy_text(self.log.iter().map(line).collect::<Vec<_>>().join("\n"));
            self.say(format!("{} lines copied", self.log.len()), false);
        }
        egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink(false).show(ui, |ui| {
            if self.log.is_empty() {
                ui.label(theme::dim("What scripts print, and what went wrong, is shown here."));
            }
            for Said { text, wrong, place, times } in &self.log {
                ui.horizontal_top(|ui| {
                    if let Some((script, line)) = place && parts::link(ui, format!("{script}:{line}"), theme::HOT, theme::code(12.5)).tip("Shows that line").clicked() {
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
