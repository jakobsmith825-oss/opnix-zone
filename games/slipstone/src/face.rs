//! Slipstone's lettering: the framework's strokes, upright and leaning.

use bevy::prelude::*;
use oz_core::strokes::build;

#[derive(Resource, Clone)]
pub struct Faces {
    pub text: Handle<Font>,
    /// Heavy and leaning: titles and clocks.
    pub loud: Handle<Font>,
}

pub fn install(app: &mut App) {
    let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
    let mut add = |bytes: Vec<u8>| Font::try_from_bytes(bytes).map(|f| fonts.add(f)).unwrap_or_default();
    let faces = Faces { text: add(build("Slipstone", 84.0, 0.0)), loud: add(build("Slipstone Loud", 142.0, 0.2)) };
    app.insert_resource(faces);
}

#[cfg(test)]
mod tests {
    #[test]
    fn both_faces_are_valid_fonts() {
        for bytes in [oz_core::strokes::build("A", 84.0, 0.0), oz_core::strokes::build("B", 142.0, 0.2)] {
            assert!(bevy::prelude::Font::try_from_bytes(bytes).is_ok());
        }
    }
}
