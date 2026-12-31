//! The first page: games one has made, new ones, and the demos to open and take apart.

use super::parts::{Tip};
use super::{Desk, Hear, Space, icons::{self, Icon}, theme::{self, Press}};
use crate::{demos::DEMOS, draw::{Drawer, How}, player};
use bevy::prelude::World;
use bevy_egui::egui::{self, Color32, RichText, Sense, Stroke, vec2};
use oz_arcade::prelude::*;
use gos_core::{doc::Shelf, kinds::Kind, project::Project, scene::{Node, Scene}, stage::Stage};
use std::{path::PathBuf, sync::Arc};
use theme::{DIM, HOT, INK};

/// The list, and what stands behind it.
#[derive(Default)]
pub struct Home {
    made: Option<Vec<(PathBuf, String, String)>>,
    title: String,
    start: usize,
    back: Option<(Stage, Drawer)>,
    clock: f32,
}

/// Where games are kept: a folder for each.
pub fn folder() -> Option<PathBuf> {
    oz_arcade::save::home().map(|h| h.join("projects"))
}

/// What a new game can begin with.
const STARTS: &[(&str, &str, Icon, fn(&str) -> Project)] = &[
    ("3D", "A robot, ground, light, and a camera behind it", Icon::Kind(Kind::Model), Project::fresh),
    ("From the side", "Flat, with a grid to lay", Icon::Kind(Kind::Sprite), |t| from(t, "side")),
    ("First person", "Through your own eyes", Icon::Eye, |t| from(t, "look")),
    ("From above", "Seen from high up", Icon::Kind(Kind::Grid), |t| from(t, "above")),
    ("Nothing", "One empty scene", Icon::Kind(Kind::Zone), |t| {
        let mut p = Project::fresh(t);
        p.scenes = [("main".to_string(), Scene::new(Node::new(Kind::Group, "Main")))].into();
        p.scripts.clear();
        p
    }),
];

/// The usual new game, seen and walked in another way.
fn from(title: &str, how: &str) -> Project {
    let mut p = Project::fresh(title);
    for s in p.scenes.values_mut() {
        for n in &mut s.nodes {
            match n.kind {
                Kind::Camera => {
                    n.set("view", match how { "side" => "side", "look" => "eyes", _ => "above" });
                }
                Kind::Walker if how != "above" => {
                    n.set("moves", how);
                }
                Kind::Sky if how == "side" => {
                    n.set("flat", true);
                }
                _ => {}
            }
        }
    }
    p
}

impl Desk {
    fn look_for_games(&mut self) {
        let mut all: Vec<_> = folder().and_then(|f| std::fs::read_dir(f).ok()).into_iter().flatten().flatten().filter_map(|e| {
            let (p, _) = Project::load(&e.path()).ok()?;
            let when = e.metadata().and_then(|m| m.modified()).ok();
            Some((when, e.path(), p.about.title, format!("{} scenes, {} scripts, {} models", p.scenes.len(), p.scripts.len(), p.models.len())))
        }).collect();
        all.sort_by_key(|a| std::cmp::Reverse(a.0));
        self.home.made = Some(all.into_iter().map(|(_, p, t, a)| (p, t, a)).collect());
    }

    pub(super) fn home_page(&mut self, ui: &mut egui::Ui) {
        if self.home.made.is_none() {
            self.look_for_games();
        }
        let whole = ui.max_rect();
        let page = egui::Rect::from_center_size(whole.center(), vec2((whole.width() - 40.0).min(1_120.0), (whole.height() - 36.0).min(720.0)));
        ui.painter().rect_filled(whole, 0.0, Color32::from_black_alpha(120));
        let mut open = None;
        let mut new = None;
        let mut play = None;
        ui.scope_builder(egui::UiBuilder::new().max_rect(page), |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("GOS-ENGINE").font(theme::heavy(40.0)).color(HOT));
                ui.vertical(|ui| {
                    ui.add_space(20.0);
                    ui.label(RichText::new("Make a game").font(theme::heavy(15.0)).color(INK));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::press(ui, Icon::Leave, &theme::nice(oz_shell::quit_label()), Press::Plain).clicked() {
                        self.leave = Some(oz_shell::Leave::Home);
                    }
                });
            });
            let card = egui::Frame::new().fill(Color32::from_rgba_unmultiplied(31, 35, 44, 238)).corner_radius(10).inner_margin(14);
            let tall = ui.available_height() - 34.0;
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                let third = (page.width() - 24.0) / 3.0 - 28.0;
                card.show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(third);
                        ui.set_height(tall);
                        theme::head(ui, "New game");
                        ui.add(theme::line(&mut self.home.title, "Its name").font(theme::heavy(15.0)));
                        ui.add_space(4.0);
                        for (i, (name, about, icon, _)) in STARTS.iter().enumerate() {
                            let (r, hit) = ui.allocate_exact_size(vec2(third, 50.0), Sense::click());
                            let on = self.home.start == i;
                            ui.painter().rect_filled(r, 6.0, if on { theme::PLATE } else if hit.hovered() { theme::STRIP } else { theme::WELL });
                            if on {
                                ui.painter().rect_stroke(r, 6.0, Stroke::new(1.5, HOT), egui::StrokeKind::Inside);
                            }
                            icons::draw(ui.painter(), *icon, r.left_center() + vec2(24.0, 0.0), 22.0, if on { HOT } else { DIM });
                            ui.painter().text(r.left_top() + vec2(48.0, 8.0), egui::Align2::LEFT_TOP, name, theme::heavy(14.0), if on { HOT } else { INK });
                            ui.painter().text(r.left_bottom() + vec2(48.0, -7.0), egui::Align2::LEFT_BOTTOM, about, egui::FontId::proportional(12.0), DIM);
                            if hit.clicked() {
                                self.home.start = i;
                            }
                        }
                        ui.add_space(6.0);
                        if theme::press_wide(ui, Icon::Plus, "Make it", Press::Hot, vec2(third, 36.0)).clicked() {
                            let title = if self.home.title.trim().is_empty() { "My game" } else { self.home.title.trim() };
                            new = Some((STARTS[self.home.start].3)(&title.to_uppercase()));
                        }
                    });
                });
                card.show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(third);
                        ui.set_height(tall);
                        theme::head(ui, "Your games");
                        egui::ScrollArea::vertical().auto_shrink(false).id_salt("made").show(ui, |ui| {
                            let made = self.home.made.as_deref().unwrap_or_default();
                            for (path, title, about) in made {
                                let (r, hit) = ui.allocate_exact_size(vec2(third - 10.0, 50.0), Sense::click());
                                ui.painter().rect_filled(r, 6.0, if hit.hovered() { theme::PLATE } else { theme::WELL });
                                icons::draw(ui.painter(), Icon::Folder, r.left_center() + vec2(24.0, 0.0), 20.0, HOT);
                                ui.painter().with_clip_rect(r).text(r.left_top() + vec2(48.0, 8.0), egui::Align2::LEFT_TOP, title, theme::heavy(14.0), INK);
                                ui.painter().with_clip_rect(r).text(r.left_bottom() + vec2(48.0, -7.0), egui::Align2::LEFT_BOTTOM, about, egui::FontId::proportional(12.0), DIM);
                                if hit.tip(path.display().to_string()).clicked() {
                                    open = Some(path.clone());
                                }
                            }
                            if made.is_empty() {
                                ui.label(theme::dim("What you make is listed here. Take a demo apart, or begin with something new."));
                            }
                        });
                    });
                });
                card.show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(third);
                        ui.set_height(tall);
                        theme::head(ui, "Demos to take apart");
                        egui::ScrollArea::vertical().auto_shrink(false).id_salt("demos").show(ui, |ui| {
                            for d in DEMOS {
                                egui::Frame::new().fill(theme::WELL).corner_radius(6).inner_margin(8).show(ui, |ui| {
                                    ui.set_width(third - 28.0);
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(theme::nice(d.id)).font(theme::heavy(14.0)).color(INK));
                                        ui.label(RichText::new(d.kind).size(12.0).color(HOT));
                                    });
                                    ui.add(egui::Label::new(theme::dim(d.teaches)).wrap());
                                    ui.horizontal(|ui| {
                                        if theme::press(ui, Icon::Play, "Play", Press::Plain).clicked() {
                                            play = Some((d.make)());
                                        }
                                        if theme::press(ui, Icon::Folder, "Open a copy", Press::Quiet).clicked() {
                                            new = Some((d.make)());
                                        }
                                    });
                                });
                            }
                        });
                    });
                });
            });
        });
        if let Some(p) = open {
            self.hear.push(Hear::Click(1));
            self.load(p);
        } else if let Some(p) = new {
            self.hear.push(Hear::Click(1));
            self.found(&p);
        } else if let Some(p) = play {
            self.leave = Some(oz_shell::Leave::To(player::place_of(player::Ticket { project: Arc::new(p), desk: Some(PathBuf::new()), join: None })));
        }
    }

    /// A demo behind the first page, seen from slowly around it.
    pub(super) fn home_scene(&mut self, dt: f32, easel: &mut Easel, sparks: &mut Sparks) {
        const FAR: f32 = 17.0;
        let h = &mut self.home;
        h.clock += dt;
        let (stage, drawer) = h.back.get_or_insert_with(|| {
            let p = Arc::new((crate::demos::find("coin_dash").unwrap_or(&DEMOS[0]).make)());
            let mut s = Stage::new(p.clone(), 1);
            s.open(&p.about.start);
            (s, Drawer::default())
        });
        stage.lives.values_mut().for_each(|l| l.clock += dt);
        let turn = Quat::from_euler(EulerRot::YXZ, 0.5 + h.clock * 0.05, -0.28, 0.0);
        let sight = gos_core::eye::View { at: Vec3::Y * 1.5 + turn * Vec3::Z * FAR, turn, ..Default::default() };
        drawer.draw(stage, &sight, How { k: 1.0, dt }, easel, sparks);
    }
}

/// Words for scripts that take pictures: `demo 0` opens a copy of one, `space 3` a workspace,
/// `choose 5` a node, `run`, `halt`; `program` makes the game one file of its own.
pub const WORDS: [(&str, fn(&mut World, &[f32])); 12] = [
    ("demo", |w, n| {
        let p = (DEMOS[n.first().map_or(0, |k| *k as usize).min(DEMOS.len() - 1)].make)();
        w.non_send_mut::<Desk>().found(&p);
    }),
    ("space", |w: &mut World, n| {
        let mut d = w.non_send_mut::<Desk>();
        let s = super::SPACES[n.first().map_or(0, |k| *k as usize).min(super::SPACES.len() - 1)].0;
        d.space = s;
        if let (Space::Bench(shelf), Some(i)) = (s, n.get(1)) && let Some(name) = d.project.names(shelf).into_iter().nth(*i as usize) {
            d.show(shelf, &name);
        }
    }),
    // The lists of the side: a new model of this sort.
    ("newmodel", |w, n| {
        let mut d = w.non_send_mut::<Desk>();
        let (name, make) = gos_core::kit::STARTERS[n.first().map_or(0, |k| *k as usize).min(gos_core::kit::STARTERS.len() - 1)];
        let m = make();
        d.put(Shelf::Models, name, &m);
        d.settle(false);
        d.show(Shelf::Models, name);
    }),
    ("choose", |w, n| w.non_send_mut::<Desk>().chosen = n.iter().map(|k| *k as u32).collect()),
    ("gallery", |w, n| w.non_send_mut::<Desk>().gallery = Some(super::gallery::Gallery::new(n.first().map_or(0, |k| *k as usize)))),
    ("run", |w, _| w.non_send_mut::<Desk>().play(false)),
    ("program", |w, _| {
        w.non_send_mut::<Desk>().ship();
    }),
    // `stopat 12` stops the open script at that line, `go 0..3` goes on, over, into and out, and
    // `line 12` puts the cursor there.
    ("stopat", |w, n| {
        let mut d = w.non_send_mut::<Desk>();
        if let Some(name) = d.opened(Shelf::Scripts) {
            n.iter().for_each(|l| d.toggle_stop(&name, *l as u32));
        }
    }),
    ("go", |w, n| {
        use gos_core::debug::Go;
        let how = [Go::On, Go::Over, Go::Into, Go::Out][n.first().map_or(0, |k| *k as usize).min(3)];
        w.non_send_mut::<Desk>().go_on(how);
    }),
    ("line", |w, n| {
        let mut d = w.non_send_mut::<Desk>();
        if let (Some(name), Some(l)) = (d.opened(Shelf::Scripts), n.first()) {
            d.go_to(&name, *l as usize);
        }
    }),
    ("halt", |w, _| w.non_send_mut::<Desk>().stop()),
    ("open", |w, n| {
        let mut d = w.non_send_mut::<Desk>();
        if let Some(name) = d.project.names(Shelf::Scenes).into_iter().nth(n.first().map_or(0, |k| *k as usize)) {
            d.show(Shelf::Scenes, &name);
        }
    }),
];
