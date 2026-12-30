//! Changes to a project, as messages. Making one gives the ones that take it back, which is
//! undo; sending them to friends is building together.

use crate::{doc::Shelf, project::{About, Project}, scene::{Id, Node}};
use serde::{Deserialize, Serialize};

/// One change.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Edit {
    /// A node is now like this: a new one, or one there was. `before` is the number of the one
    /// it comes before among those it stands with; none is last, or where it was.
    Node {
        /// Which scene.
        scene: String,
        /// All of it.
        node: Box<Node>,
        /// Whom it comes before.
        before: Option<Id>,
    },
    /// A node goes, and all that is in it.
    Cut {
        /// Which scene.
        scene: String,
        /// Its number.
        id: Id,
    },
    /// Something on a shelf is now like this, in the words of its file; none is gone.
    Thing {
        /// Which shelf.
        shelf: Shelf,
        /// Its name there.
        name: String,
        /// Its file.
        text: Option<String>,
    },
    /// What the game says about itself.
    About(Box<About>),
}

/// In place of a brother: behind all of them.
pub const LAST: Id = 0;

impl Edit {
    /// Changes of the same thing follow each other while a slider is pulled; they are one.
    fn key(&self) -> (u8, String, Id) {
        match self {
            Edit::Node { scene, node, .. } => (0, scene.clone(), node.id),
            Edit::Cut { scene, id } => (1, scene.clone(), *id),
            Edit::Thing { shelf, name, .. } => (2 + *shelf as u8, name.clone(), 0),
            Edit::About(_) => (20, String::new(), 0),
        }
    }
}

impl Project {
    /// Makes one change, and gives those that take it back. One that cannot be made changes nothing.
    pub fn change(&mut self, edit: &Edit) -> Vec<Edit> {
        match edit {
            Edit::Node { scene, node, before } => {
                let Some(s) = self.scenes.get_mut(scene) else { return Vec::new() };
                let was = s.nodes.iter().position(|n| n.id == node.id);
                // Nobody stands in nothing, or in themselves.
                let top = s.nodes.first().map_or(0, |n| n.id);
                if node.id == 0 || (node.parent == 0) != (node.id == top) || (node.parent != 0 && (s.node(node.parent).is_none() || s.within(node.parent, node.id))) {
                    return Vec::new();
                }
                let mut node = (**node).clone();
                for (name, v) in std::mem::take(&mut node.props) {
                    node.set(&name, v);
                }
                // (In front of itself is where it is.)
                let before = &before.filter(|b| *b != node.id);
                let back = match was {
                    Some(i) => {
                        let old = s.nodes[i].clone();
                        let next = Some(s.nodes[i + 1..].iter().find(|n| n.parent == old.parent).map_or(LAST, |n| n.id));
                        if before.is_none() && old.parent == node.parent {
                            s.nodes[i] = node;
                            return vec![Edit::Node { scene: scene.clone(), node: Box::new(old), before: None }];
                        }
                        s.nodes.remove(i);
                        Edit::Node { scene: scene.clone(), node: Box::new(old), before: next }
                    }
                    None => Edit::Cut { scene: scene.clone(), id: node.id },
                };
                let at = before.and_then(|b| s.nodes.iter().position(|n| n.id == b)).unwrap_or(s.nodes.len());
                s.nodes.insert(at, node);
                // (What is in it must come after it.)
                *s = std::mem::take(s).sane();
                vec![back]
            }
            Edit::Cut { scene, id } => {
                let Some(s) = self.scenes.get_mut(scene) else { return Vec::new() };
                if s.top().is_none_or(|t| t.id == *id) || s.node(*id).is_none() {
                    return Vec::new();
                }
                let gone = s.branch(*id);
                let back = gone.iter().filter_map(|g| {
                    let i = s.nodes.iter().position(|n| n.id == *g)?;
                    let node = s.nodes[i].clone();
                    let before = if g == id { s.nodes[i + 1..].iter().find(|n| n.parent == node.parent).map(|n| n.id) } else { None };
                    Some(Edit::Node { scene: scene.clone(), node: Box::new(node), before })
                }).collect();
                s.nodes.retain(|n| !gone.contains(&n.id));
                back
            }
            Edit::Thing { shelf, name, text } => {
                let was = self.text(*shelf, name);
                if was == *text || self.put(*shelf, name, text.as_deref()).is_err() {
                    return Vec::new();
                }
                vec![Edit::Thing { shelf: *shelf, name: name.clone(), text: was }]
            }
            Edit::About(about) => {
                let was = std::mem::replace(&mut self.about, (**about).clone());
                vec![Edit::About(Box::new(was))]
            }
        }
    }
    /// Makes all of these, and gives those that take them back, in the order to be made.
    pub fn change_all(&mut self, edits: &[Edit]) -> Vec<Edit> {
        let mut back: Vec<Vec<Edit>> = edits.iter().map(|e| self.change(e)).collect();
        self.dress();
        back.reverse();
        back.into_iter().flatten().collect()
    }
}

/// What can be taken back, and made again.
#[derive(Default)]
pub struct History {
    done: Vec<Vec<Edit>>,
    undone: Vec<Vec<Edit>>,
    /// What each of them was, in words.
    names: (Vec<String>, Vec<String>),
    /// Changes go into the last step as long as they are of the same things and this is on.
    open: bool,
}

/// How many steps are kept.
const STEPS: usize = 300;

impl History {
    /// Remembers what takes a change back. `more`: it belongs to the one before, as while a
    /// slider is pulled.
    pub fn keep(&mut self, back: Vec<Edit>, more: bool) {
        if back.is_empty() {
            return;
        }
        self.forget();
        let same = self.done.last().is_some_and(|last| last.len() == back.len() && last.iter().zip(&back).all(|(a, b)| a.key() == b.key()));
        if !(more && self.open && same) {
            self.push(back);
        }
        self.open = more;
    }
    /// The same for a pull of a brush: whatever it does until the hand is lifted is one step.
    pub fn join(&mut self, mut back: Vec<Edit>, more: bool) {
        if back.is_empty() {
            return;
        }
        self.forget();
        match self.done.last_mut().filter(|_| self.open) {
            Some(last) => {
                back.append(last);
                *last = back;
            }
            None => self.push(back),
        }
        self.open = more;
    }
    fn push(&mut self, back: Vec<Edit>) {
        self.done.push(back);
        self.names.0.push(String::new());
        if self.done.len() > STEPS {
            self.done.remove(0);
            self.names.0.remove(0);
        }
    }
    fn forget(&mut self) {
        self.undone.clear();
        self.names.1.clear();
    }
    /// Says what the last step was, if that has not been said.
    pub fn name(&mut self, words: impl FnOnce() -> String) {
        if let Some(n) = self.names.0.last_mut().filter(|n| n.is_empty()) {
            *n = words();
        }
    }
    /// The steps that can be taken back and those that can be made again, in words, the nearest
    /// first.
    pub fn names(&self) -> (impl Iterator<Item = &String>, impl Iterator<Item = &String>) {
        (self.names.0.iter().rev(), self.names.1.iter().rev())
    }
    /// What comes next is a step of its own: the slider was let go.
    pub fn close(&mut self) {
        self.open = false;
    }
    /// The changes that take the last step back. They have to be made with [`History::undid`].
    pub fn undo(&mut self) -> Option<Vec<Edit>> {
        self.open = false;
        self.done.pop()
    }
    /// The changes that make the last one taken back again.
    pub fn redo(&mut self) -> Option<Vec<Edit>> {
        self.open = false;
        self.undone.pop()
    }
    /// What takes back what was just taken back.
    pub fn undid(&mut self, back: Vec<Edit>) {
        self.undone.push(back);
        self.names.1.extend(self.names.0.pop());
    }
    /// What takes back what was made again.
    pub fn redid(&mut self, back: Vec<Edit>) {
        self.done.push(back);
        self.names.0.extend(self.names.1.pop());
    }
    /// How much there is to take back, and to make again.
    pub fn depth(&self) -> (usize, usize) {
        (self.done.len(), self.undone.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kinds::Kind;
    use oz_core::rng::Rng;

    #[test]
    fn steps_have_names_that_go_with_them() {
        let mut p = Project::fresh("T");
        let mut h = History::default();
        for n in ["a", "b", "c"] {
            let back = p.change_all(&[Edit::Thing { shelf: Shelf::Scripts, name: n.into(), text: Some(String::new()) }]);
            h.keep(back, false);
            h.name(|| n.to_string());
            h.name(|| "never".into());
        }
        let back = h.undo().unwrap();
        let again = p.change_all(&back);
        h.undid(again);
        let (done, undone) = h.names();
        assert_eq!((done.cloned().collect::<Vec<_>>(), undone.cloned().collect::<Vec<_>>()), (vec!["b".to_string(), "a".into()], vec!["c".to_string()]));
        let again = h.redo().unwrap();
        let back = p.change_all(&again);
        h.redid(back);
        assert_eq!((h.names().0.next().unwrap().as_str(), h.names().1.count(), h.depth()), ("c", 0, (3, 0)));
    }

    #[test]
    fn everything_can_be_taken_back() {
        let mut p = Project::fresh("T");
        let mut r = Rng::new(4);
        let mut steps = Vec::new();
        for i in 0..400 {
            let was = p.clone();
            let s = p.scenes["main"].clone();
            let some = s.nodes[r.below(s.nodes.len())].clone();
            let other = s.nodes[r.below(s.nodes.len())].id;
            let scene = "main".to_string();
            let edit = match r.below(6) {
                0 | 1 => Edit::Node { scene, node: Box::new(Node { id: s.free(), parent: some.id, ..Node::new(Kind::Lamp, format!("L{i}")) }), before: None },
                2 => Edit::Node { scene, node: Box::new(Node { parent: other, ..some }), before: s.kids(other).next().map(|n| n.id) },
                3 => Edit::Cut { scene, id: some.id },
                4 => Edit::Thing { shelf: Shelf::Scripts, name: format!("s{}", r.below(4)), text: r.chance(0.6).then(|| format!("-- {i}")) },
                _ => Edit::Node { scene, node: Box::new(some.put(i as f32, 0.0, 0.0)), before: None },
            };
            let back = p.change(&edit);
            assert_eq!(p.clone().sane().scenes, p.scenes, "still in order after {edit:?}");
            steps.push((was, back));
        }
        for (was, back) in steps.into_iter().rev() {
            p.change_all(&back);
            assert_eq!(p.scenes["main"].nodes.len(), was.scenes["main"].nodes.len());
            for n in &was.scenes["main"].nodes {
                assert_eq!(p.scenes["main"].node(n.id), Some(n));
                let order = |p: &Project| p.scenes["main"].kids(n.id).map(|k| k.id).collect::<Vec<_>>();
                assert_eq!(order(&p), order(&was));
            }
            assert_eq!(p.scripts, was.scripts);
        }
    }
}
