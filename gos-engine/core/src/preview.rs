//! What scripts build before a game begins, for whoever makes it: a script that has a function
//! `preview` runs it at the desk, by itself and beside everything else, and what it spawned and laid
//! stands in the view. It is only shown: nothing of it gets into the project.

use crate::{
    act::Acting,
    kinds::Kind,
    laid::{Laid, Light},
    project::Project,
    scene::{Id, Node},
    script::{Heart, Said, facts},
    stage::{DT, Stage},
};
use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

/// The function that builds what is shown.
pub const HOOK: &str = "preview";
/// A preview that is not done after so long is shown as far as it has come.
const LONGEST: Duration = Duration::from_secs(20);
/// The same in seconds of the game, for one that waits.
const LATEST: f32 = 120.0;

/// The way to a node of the scene from the top: which node of which scene on each step. It is still
/// right when something else has been put in.
type Way = Vec<(Arc<str>, Id)>;

/// What a scene's scripts have built.
#[derive(Default)]
pub struct Preview {
    /// Nodes that were spawned, those they stand in first.
    pub nodes: Vec<Node>,
    /// Those of the scene itself that the rest is about.
    ways: HashMap<Id, Way>,
    /// Grids, as they were laid.
    pub laid: Vec<(Id, Laid, Option<Light>)>,
    /// How models hold their limbs.
    pub acting: Vec<(Id, Acting)>,
    /// Words in the world with variables in them, as they are with those. (Often that is nothing yet.)
    pub words: Vec<(Id, String)>,
    /// What went wrong, and what was printed.
    pub said: Vec<Said>,
}

/// The scripts of a scene, and of what is put in it.
fn scripts<'a>(project: &'a Project, scene: &str, seen: &mut Vec<String>, out: &mut Vec<&'a str>) {
    if seen.iter().any(|s| s == scene) {
        return;
    }
    seen.push(scene.into());
    for n in project.scenes.get(scene).into_iter().flat_map(|s| &s.nodes) {
        out.extend(project.scripts.get(&n.script).map(String::as_str));
        if n.kind == Kind::Scene {
            scripts(project, n.word("scene"), seen, out);
        }
    }
}

/// What lies in a grid before anybody has touched it.
fn first_cells(n: &Node) -> Laid {
    n.get("cells").cells().iter().map(|c| (c.at, (c.tile, c.turn))).collect()
}

/// Whether a script builds something at the desk.
pub fn builds(text: &str) -> bool {
    text.contains(HOOK) && facts(text).functions.iter().any(|f| f.0 == HOOK)
}

/// Whether there is anything to run for this scene.
pub fn wanted(project: &Project, scene: &str) -> bool {
    let (mut seen, mut all) = (Vec::new(), Vec::new());
    scripts(project, scene, &mut seen, &mut all);
    let named = || seen.iter().filter_map(|s| project.scenes.get(s)).flat_map(|s| &s.nodes).any(|n| n.kind == Kind::Words && n.word("text").contains('{'));
    all.iter().any(|t| builds(t)) || !all.is_empty() && named()
}

/// Runs it. It may take seconds, so not where somebody waits for a picture; `stop` ends it early.
pub fn make(project: Arc<Project>, scene: &str, stop: &AtomicBool) -> Preview {
    let began = Instant::now();
    let heart = Heart::maker(project.clone());
    let built = heart.begin_preview(scene);
    let mut clock = 0.0;
    while heart.busy() && clock < LATEST && began.elapsed() < LONGEST && !stop.load(Ordering::Relaxed) {
        clock += DT;
        heart.go_on_preview();
    }
    let (mut stage, mut said) = heart.end_preview();
    let mut out = Preview::default();
    let mut about: Vec<Id> = Vec::new();
    let ways: HashMap<Id, Way> = stage.lives.keys().filter(|id| **id <= built).map(|id| (*id, stage.way_to(*id))).collect();
    // (A script that builds nothing here may well not run without a player.)
    let (mut seen, mut all) = (Vec::new(), Vec::new());
    scripts(&project, scene, &mut seen, &mut all);
    if all.iter().any(|t| builds(t)) {
        out.said = std::mem::take(&mut said);
    }
    for (id, l) in &mut stage.lives {
        if *id > built && !l.node.kind.flat() {
            about.push(l.node.parent);
            out.nodes.push(l.node.clone());
        }
        if let Some(laid) = l.laid.take().filter(|laid| *id > built || laid.iter().ne(first_cells(&l.node).iter())) {
            out.laid.push((*id, laid, l.light.take()));
        }
        if !l.acting.acts.is_empty() || !l.acting.holds.is_empty() {
            out.acting.push((*id, std::mem::take(&mut l.acting)));
        }
        if let Some(words) = l.shown.take().filter(|_| l.node.kind == Kind::Words) {
            out.words.push((*id, words));
        }
    }
    about.extend(out.laid.iter().map(|l| l.0).chain(out.acting.iter().map(|a| a.0)).chain(out.words.iter().map(|w| w.0)));
    out.ways = ways.into_iter().filter(|(id, _)| about.contains(id)).collect();
    out
}

impl Preview {
    /// Whether it looks the same as another one.
    pub fn like(&self, other: &Self) -> bool {
        let poses = |p: &Self| p.acting.iter().map(|(id, a)| (*id, a.acts.len(), a.holds.len())).collect::<Vec<_>>();
        self.nodes == other.nodes && self.ways == other.ways && self.words == other.words && poses(self) == poses(other)
            && self.laid.len() == other.laid.len() && self.laid.iter().zip(&other.laid).all(|(a, b)| a.0 == b.0 && a.1 == b.1)
    }
}

impl Stage {
    fn way_to(&self, id: Id) -> Way {
        let mut way: Way = std::iter::successors(self.lives.get(&id), |l| self.lives.get(&l.node.parent)).map(|l| l.from.clone()).collect();
        way.reverse();
        way
    }
    fn at_way(&self, way: &Way) -> Option<Id> {
        let (first, rest) = way.split_first()?;
        let mut at = Some(self.top).filter(|t| self.lives.get(t).is_some_and(|l| l.from == *first))?;
        for step in rest {
            at = *self.lives.get(&at)?.kids.iter().find(|k| self.lives.get(k).is_some_and(|l| l.from == *step))?;
        }
        Some(at)
    }

    /// Shows what scripts have built in this scene, which has just been opened and is only looked at.
    pub fn show(&mut self, made: &Preview) {
        let mut known: HashMap<Id, Id> = made.ways.iter().filter_map(|(id, way)| Some((*id, self.at_way(way)?))).collect();
        let nobody: Arc<str> = "".into();
        for n in &made.nodes {
            let Some(parent) = known.get(&n.parent).copied() else { continue };
            // (It is of no scene: a click chooses what it stands in.)
            known.insert(n.id, self.plant(n.clone(), parent, (nobody.clone(), 0), None));
        }
        let here = |id: &Id| known.get(id).copied();
        for (id, laid, light) in &made.laid {
            if let Some(id) = here(id) {
                self.relay(id, laid.clone(), light.clone());
            }
        }
        for (id, acting) in &made.acting {
            if let Some(l) = here(id).and_then(|id| self.lives.get_mut(&id)) {
                l.acting = acting.clone();
            }
        }
        for (id, words) in &made.words {
            if let Some(l) = here(id).and_then(|id| self.lives.get_mut(&id)) {
                l.shown = Some(words.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Scene;

    fn made(text: &str) -> (Arc<Project>, Preview) {
        let mut p = Project::fresh("TRY");
        let mut top = Node::new(Kind::Group, "Main");
        top.script = "world".into();
        let mut main = Scene::new(top);
        main.add(1, Node::new(Kind::Grid, "Ground"));
        main.add(1, Node::new(Kind::Group, "Pieces"));
        p.scenes.insert("main".into(), main);
        p.scenes.insert("block".into(), Scene::new(Node::new(Kind::Solid, "Block")));
        p.scripts.insert("world".into(), text.into());
        let p = Arc::new(p);
        let out = make(p.clone(), "main", &AtomicBool::new(false));
        (p, out)
    }

    #[test]
    fn what_a_script_builds_is_seen_at_the_desk() {
        let (mut p, out) = made("function preview()\n for i = 1, 3 do world.spawn('block', vec(i, 0, 0), self:find('Pieces')) wait(0.5) end\n self:find('Ground'):fill(vec(0, 0, 0), vec(3, 0, 3), 'brick') self:find('Ground'):mark()\nend\nfunction start() self:find('Pieces'):remove() end\nfunction tick() error('no') end");
        assert!(wanted(&p, "main") && out.said.is_empty(), "{:?}", out.said);
        assert_eq!(out.nodes.len(), 3);
        // (Somebody has put something in meanwhile, before all the rest.)
        let main = Arc::make_mut(&mut p).scenes.get_mut("main").unwrap();
        main.add(1, Node::new(Kind::Lamp, "Lamp"));
        let lamp = main.nodes.pop().unwrap();
        main.nodes.insert(1, lamp);
        let mut s = Stage::new(p, 1);
        s.open("main");
        let before = s.lives.len();
        s.show(&out);
        assert_eq!(s.lives.len(), before + 3);
        assert_eq!(s.lives.values().find(|l| l.node.kind == Kind::Grid).unwrap().laid.as_ref().unwrap().len(), 16);
        assert!(s.lives.values().filter(|l| l.node.kind == Kind::Solid).all(|l| l.from.0.is_empty()));
    }

    #[test]
    fn one_that_goes_wrong_or_never_ends_harms_nobody() {
        let (_, out) = made("function preview() world.spawn('block', vec(0, 0, 0)) error('OH NO') end");
        assert_eq!(out.nodes.len(), 1, "as far as it came");
        assert!(out.said.iter().any(|s| s.wrong && s.text.contains("OH NO")));
        let (_, out) = made("function preview() while true do wait(1) end end");
        assert!(out.nodes.is_empty());
        let (p, out) = made("function start() error('ONLY WHEN IT PLAYS') end");
        assert!(!wanted(&p, "main") && out.said.is_empty());
    }
}
