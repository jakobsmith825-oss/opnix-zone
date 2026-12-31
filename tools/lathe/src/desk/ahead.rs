//! What scripts build is seen while a game is made: their `preview` runs on a thread of its own,
//! and the view shows what came of it.

use super::{Desk, Space, egui, icons::{self, Icon}, theme};
use egui::{Align2, vec2};
use oz_lathe::preview::{self, Preview};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc::{Receiver, TryRecvError, channel},
};

/// So long nothing has to be changed before it is built anew, in seconds.
const CALM: f32 = 0.35;

/// Which scene, and how the project was then.
type State = (String, u64);

struct Job {
    what: State,
    comes: Receiver<Preview>,
    stop: Arc<AtomicBool>,
}
impl Drop for Job {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// What is shown ahead of the game.
pub struct Ahead {
    /// Whether it is wanted at all.
    pub on: bool,
    made: Option<(String, Preview)>,
    job: Option<Job>,
    /// What it was last built for.
    done: Option<State>,
    asked: Option<State>,
    calm: f32,
}
impl Default for Ahead {
    fn default() -> Self {
        Self { on: true, made: None, job: None, done: None, asked: None, calm: 0.0 }
    }
}
impl Ahead {
    /// What is shown in this scene.
    pub fn of(&self, scene: &str) -> Option<&Preview> {
        self.made.as_ref().filter(|m| self.on && m.0 == scene).map(|m| &m.1)
    }
}

impl Desk {
    /// Sees to it that what is shown is of now.
    pub(super) fn build_ahead(&mut self, dt: f32) {
        let now: State = (self.scene.clone(), self.edition);
        if let Some(job) = &self.ahead.job {
            match job.comes.try_recv() {
                _ if job.what.0 != now.0 || !self.ahead.on => self.ahead.job = None,
                Ok(new) => {
                    let what = job.what.clone();
                    self.ahead.job = None;
                    self.built_ahead(what, new);
                }
                Err(TryRecvError::Disconnected) => (self.ahead.done, self.ahead.job) = (Some(job.what.clone()), None),
                Err(TryRecvError::Empty) => {}
            }
        }
        if !self.ahead.on || self.space != Space::Scene || self.ahead.done.as_ref() == Some(&now) || self.ahead.job.is_some() {
            return;
        }
        let other = self.ahead.done.as_ref().is_none_or(|d| d.0 != now.0);
        if self.ahead.asked.as_ref() != Some(&now) {
            (self.ahead.asked, self.ahead.calm) = (Some(now.clone()), 0.0);
        }
        self.ahead.calm += dt;
        if self.ahead.calm < CALM && !other {
            return;
        }
        if !preview::wanted(&self.project, &now.0) {
            if self.ahead.of(&now.0).is_some() {
                self.stage = None;
            }
            (self.ahead.made, self.ahead.done) = (None, Some(now));
            return;
        }
        let (send, comes) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let (project, scene, halt) = (self.project.clone(), now.0.clone(), stop.clone());
        std::thread::spawn(move || {
            // (Nobody may listen any more, and that is well.)
            let _ = send.send(preview::make(project, &scene, &halt));
        });
        self.ahead.job = Some(Job { what: now, comes, stop });
    }

    fn built_ahead(&mut self, what: State, mut new: Preview) {
        let said = std::mem::take(&mut new.said);
        // (The same trouble again is no news.)
        for s in said {
            if !self.log.iter().rev().take(20).any(|l| l.text == s.text && l.place == s.place) {
                self.log.push(s);
            }
        }
        let same = self.ahead.made.as_ref().is_some_and(|m| m.0 == what.0 && m.1.like(&new));
        if !same {
            self.ahead.made = Some((what.0.clone(), new));
            self.stage = None;
        }
        self.ahead.done = Some(what);
    }

    /// Says that something is on its way, for as long as it is.
    pub(super) fn building_note(&self, painter: &egui::Painter) {
        if self.ahead.job.is_none() {
            return;
        }
        let words = painter.layout_no_wrap("Building what scripts show".into(), egui::FontId::proportional(13.0), theme::INK);
        let sheet = egui::Rect::from_min_size(self.pane.left_bottom() + vec2(10.0, -36.0), vec2(words.size().x + 38.0, 26.0));
        painter.rect_filled(sheet, 6.0, egui::Color32::from_black_alpha(190));
        icons::draw(painter, Icon::Turn, sheet.left_center() + vec2(16.0, 0.0), 13.0, theme::HOT);
        painter.text(sheet.left_center() + vec2(28.0, 0.0), Align2::LEFT_CENTER, "Building what scripts show", egui::FontId::proportional(13.0), theme::INK);
        painter.ctx().request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_script_builds_stands_in_the_view_and_not_in_the_project() {
        let mut d = Desk::new();
        d.project = Arc::new((crate::demos::find("moonboxes").unwrap().make)());
        d.scene = "main".into();
        let before = d.project.clone();
        for _ in 0..500 {
            d.build_ahead(0.1);
            if d.ahead.job.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        d.staged();
        assert!(d.stage.as_ref().unwrap().2.lives.len() > 45);
        assert_eq!(before.scenes, d.project.scenes);
        d.ahead.on = false;
        d.stage = None;
        d.staged();
        assert!(d.stage.as_ref().unwrap().2.lives.len() < 20);
    }

    #[test]
    fn every_demo_shows_what_it_builds_without_trouble() {
        for (demo, scene) in crate::demos::DEMOS.iter().flat_map(|d| (d.make)().scenes.into_keys().map(move |s| (d, s))) {
            let p = Arc::new((demo.make)());
            if !preview::wanted(&p, &scene) {
                continue;
            }
            let began = std::time::Instant::now();
            let made = preview::make(p, &scene, &AtomicBool::new(false));
            let cells: usize = made.laid.iter().map(|l| l.1.len()).sum();
            println!("{} {scene}: {} nodes, {cells} cells, {} words, {:.1} s", demo.id, made.nodes.len(), made.words.len(), began.elapsed().as_secs_f32());
            assert!(made.said.iter().all(|s| !s.wrong), "{} {scene}: {:?}", demo.id, made.said);
            assert!(demo.id != "brightholm" || cells > 100_000, "the island is there");
        }
    }
}
