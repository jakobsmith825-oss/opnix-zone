//! Making a program of a game: for which computers, what is missing for that, what would go wrong,
//! and where it is when it is done.

use super::parts;
use super::parts::{Tip};
use super::{Desk, icons::Icon, theme::{self, Press}};
use crate::export::{self, Making, Target};
use bevy_egui::egui::{self, vec2};
use gos_core::{doc::Shelf, kinds::Kind, project::Project};
use oz_net::fetch::Fetch;
use std::path::PathBuf;

/// How it goes with one kind of program.
#[derive(Default)]
struct Way {
    /// The gos-engine it is made from is here.
    ready: bool,
    making: Option<Making>,
    fetching: Option<Fetch>,
    end: Option<Result<PathBuf, String>>,
}

/// The box in which programs are made.
#[derive(Default)]
pub struct Ship {
    open: bool,
    ways: [Way; Target::ALL.len()],
    /// What would go wrong in the game, and where that is.
    wrong: Vec<(String, Option<(Shelf, String)>)>,
}

/// What somebody who starts this game would stumble over.
fn faults(p: &Project) -> Vec<(String, Option<(Shelf, String)>)> {
    let mut out = Vec::new();
    for (name, text) in &p.scripts {
        if let Some(e) = gos_core::script::check(name, text) {
            out.push((format!("{name}: {}", e.text), Some((Shelf::Scripts, name.clone()))));
        }
    }
    let first = p.about.levels.first().unwrap_or(&p.about.start);
    match p.scenes.get(first) {
        None => out.push((format!("The first scene, {first}, is not there"), None)),
        Some(s) if p.about.most > 0 && !s.nodes.iter().any(|n| n.kind == Kind::Start) => out.push((format!("Nobody can begin in {first}: it has no Start"), Some((Shelf::Scenes, first.clone())))),
        _ => {}
    }
    out
}

impl Desk {
    /// Opens the box.
    pub(super) fn ship(&mut self) {
        self.settle(false);
        self.save();
        self.ship.open = true;
        self.ship.wrong = faults(&self.project);
        for (way, target) in self.ship.ways.iter_mut().zip(Target::ALL) {
            way.ready = target.base().is_some();
            way.end = None;
        }
    }
    /// What its programs are called: as its folder is.
    fn ship_name(&self) -> String {
        self.folder.as_ref().and_then(|f| f.file_name()).map_or_else(|| "game".into(), |n| n.to_string_lossy().into_owned())
    }

    pub(super) fn ship_box(&mut self, ctx: &egui::Context) {
        if !self.ship.open {
            return;
        }
        let (project, name) = (self.project.clone(), self.ship_name());
        let (mut go, mut close) = (None, false);
        let ship = &mut self.ship;
        let modal = egui::Modal::new("ship".into()).frame(parts::card()).show(ctx, |ui| {
            ui.set_width(540.0);
            theme::head(ui, "Make a program of it");
            ui.label(theme::dim("One file that anybody can start, without gos-engine. It has the menus, settings, controllers and rooms for friends in it."));
            if !ship.wrong.is_empty() {
                ui.add_space(6.0);
                theme::head(ui, "Look at this first");
                for (words, place) in &ship.wrong {
                    let r = ui.add(egui::Label::new(egui::RichText::new(words).color(theme::BAD)).sense(egui::Sense::click()));
                    if place.is_some() && r.on_hover_cursor(egui::CursorIcon::PointingHand).tip("Goes there").clicked() {
                        go.clone_from(place);
                    }
                }
            }
            for (way, target) in ship.ways.iter_mut().zip(Target::ALL) {
                ui.add_space(6.0);
                egui::Frame::new().fill(theme::PLATE.gamma_multiply(0.55)).stroke((1.0, theme::EDGE)).corner_radius(6.0).inner_margin(10.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width(350.0);
                            ui.label(egui::RichText::new(target.title()).font(theme::heavy(14.0)));
                            ui.label(theme::dim(target.about()));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| button(ui, way, target, &project, &name));
                    });
                    state(ui, way);
                });
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let all = ship.ways.iter().all(|w| w.making.is_none());
                if ui.add_enabled_ui(all, |ui| theme::press(ui, None, "All that are ready", Press::Plain)).inner.tip("One after the other is made").clicked() {
                    for (way, target) in ship.ways.iter_mut().zip(Target::ALL).filter(|(w, _)| w.ready) {
                        (way.making, way.end) = (Some(Making::begin(project.clone(), name.clone(), target)), None);
                    }
                }
                if theme::press(ui, Icon::Folder, "Open the folder", Press::Plain).tip("Where the programs are").clicked()
                    && let Some(f) = export::programs()
                {
                    let _ = std::fs::create_dir_all(&f);
                    oz_shell::outside::open(&f);
                }
                close = theme::press(ui, None, "Close", Press::Plain).clicked();
            });
        });
        for way in &mut ship.ways {
            if let Some(end) = way.making.as_ref().and_then(Making::end) {
                (way.making, way.end) = (None, Some(end));
            }
        }
        if let Some((shelf, what)) = go {
            self.show(shelf, &what);
            close = true;
        }
        if close || modal.should_close() {
            self.ship.open = false;
        }
    }
}

/// What can be done about one kind now.
fn button(ui: &mut egui::Ui, way: &mut Way, target: Target, project: &std::sync::Arc<Project>, name: &str) {
    if way.making.is_some() || way.fetching.is_some() {
        parts::busy(ui);
    } else if way.ready {
        if theme::press(ui, Icon::Play, "Make it", Press::Hot).clicked() {
            (way.making, way.end) = (Some(Making::begin(project.clone(), name.into(), target)), None);
        }
    } else if theme::press(ui, Icon::Down, "Fetch gos-engine for it", Press::Plain).tip("Such a program is gos-engine for that system with your game in it. This fetches it, once, from where gos-engine is published").clicked() {
        (way.fetching, way.end) = (target.fetch(), None);
    }
}

/// How far it is, where it is, or what went wrong.
fn state(ui: &mut egui::Ui, way: &mut Way) {
    if let Some(f) = &way.fetching {
        let wide = ui.available_width();
        parts::progress(ui, f.share().unwrap_or(0.0), wide);
        if let Some(end) = f.end() {
            way.fetching = None;
            way.ready = Target::ALL.iter().any(|t| t.base().is_some_and(|b| Some(&b) == end.as_ref().ok()));
            way.end = match end {
                Ok(_) if way.ready => None,
                Ok(_) => Some(Err("What is published there is of another version than this gos-engine".into())),
                Err(e) => Some(Err(format!("It could not be fetched: {e}"))),
            };
        }
    }
    match &way.end {
        Some(Ok(file)) => {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Done").color(theme::GO));
                let size = std::fs::metadata(file).map_or(0, |m| m.len());
                /// Bytes in a megabyte.
                const MEGA: u64 = 1_000_000;
                ui.label(theme::dim(format!("{} MB", size / MEGA)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::press(ui, Icon::Folder, "Show it", Press::Plain).clicked() {
                        oz_shell::outside::show(file);
                    }
                });
            });
            ui.add(egui::Label::new(egui::RichText::new(file.display().to_string()).font(theme::code(11.0)).color(theme::SOFT)).wrap());
        }
        Some(Err(e)) => {
            ui.add(egui::Label::new(egui::RichText::new(e).color(theme::BAD)).wrap());
            if !way.ready && let Some(b) = export::bases() {
                ui.add(egui::Label::new(theme::dim(format!("Or put it there yourself: {}", b.display()))).wrap());
            }
        }
        None => {}
    }
    ui.allocate_space(vec2(0.0, 0.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_nobody_can_begin_is_noticed() {
        for d in crate::demos::DEMOS {
            assert_eq!(faults(&(d.make)()), vec![], "{}", d.id);
        }
        let mut p = Project::fresh("X");
        p.scripts.insert("bad".into(), "function (".into());
        p.about.start = "nowhere".into();
        let found = faults(&p);
        assert_eq!((found.len(), found[0].1.clone()), (2, Some((Shelf::Scripts, "bad".into()))));
    }
}
