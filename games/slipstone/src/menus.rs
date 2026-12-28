use bevy::prelude::*;
#[derive(Resource, Default)]
pub struct Pages;
impl Pages {
    pub fn open(&self) -> bool { false }
    pub fn halts(&self) -> bool { false }
    pub fn pause(&mut self) {}
    pub fn showcase(&self) -> Option<Transform> { None }
}
