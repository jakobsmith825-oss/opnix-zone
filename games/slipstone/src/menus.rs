use bevy::prelude::*;
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Page { Tools, Workshop, Pause }
#[derive(Resource, Default)]
pub struct Pages { stack: Vec<Page> }
impl Pages {
    pub fn open(&self) -> bool { !self.stack.is_empty() }
    pub fn halts(&self) -> bool { self.open() }
    pub fn pause(&mut self) { self.push(Page::Pause) }
    pub fn push(&mut self, p: Page) { self.stack.push(p) }
    pub fn close(&mut self) { self.stack.clear() }
    pub fn home(&mut self, p: Page) { self.stack = vec![p] }
    pub fn showcase(&self) -> Option<Transform> { None }
}
