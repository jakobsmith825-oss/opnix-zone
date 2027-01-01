//! The lettering of the arcade games: strokes on a small grid, thickened and leaned over in code.

use bevy::prelude::*;
use oz_core::strokes::build;

#[derive(Resource, Clone)]
pub struct Faces {
    pub text: Handle<Font>,
    /// Heavy and leaning: titles and clocks.
    pub loud: Handle<Font>,
    /// Soft corners and thin edges everywhere, to go with round letters. See [`soften`].
    pub soft: bool,
}

impl Faces {
    /// How round a corner is that is drawn with this many pixels.
    pub(crate) fn corner(&self, usual: f32) -> f32 {
        /// Less than this is a detail, like the end of a bar.
        const DETAIL: f32 = 5.0;
        if self.soft && usual >= DETAIL { usual * 2.0 } else { usual }
    }
    /// The same for a whole box.
    pub(crate) fn round(&self, usual: f32) -> BorderRadius {
        BorderRadius::all(Val::Px(self.corner(usual)))
    }
}

/// For a game that wants it soft: round letters, round corners, thin edges. Call it after the app is made.
pub fn soften(app: &mut App) {
    use oz_core::letters::Face;
    let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
    let mut add = |face: Face, name: &str| fonts.add(Font::from_bytes(face.build(name)));
    let faces = Faces { text: add(Face::ROUND, "Arcade Round"), loud: add(Face::ROUND_HEAVY, "Arcade Round Heavy"), soft: true };
    app.insert_resource(faces);
}

/// The weight of the strokes of the plain and of the loud letters.
const PLAIN: f32 = 84.0;
const LOUD: f32 = 142.0;

/// How wide words are in one of the two usual faces (not the soft ones), when they are this tall.
pub fn long(text: &str, tall: f32, loud: bool) -> f32 {
    oz_core::strokes::long(text, if loud { LOUD } else { PLAIN }) * tall
}

pub fn install(app: &mut App) {
    let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
    let mut add = |bytes: Vec<u8>| fonts.add(Font::from_bytes(bytes));
    let faces = Faces { text: add(build("Arcade", PLAIN, 0.0)), loud: add(build("Arcade Loud", LOUD, 0.2)), soft: false };
    app.insert_resource(faces);
}

#[cfg(test)]
mod tests {
    #[test]
    fn all_faces_are_valid_fonts() {
        use oz_core::letters::Face;
        for bytes in [super::build("A", 84.0, 0.0), super::build("B", 142.0, 0.2), Face::ROUND.build("C"), Face::ROUND_HEAVY.build("D")] {
            let mut fonts = bevy::text::FontCx::default();
            let families = fonts.collection.register_fonts(bytes.into(), None);
            assert!(families.len() == 1 && !families[0].1.is_empty());
        }
    }
}
