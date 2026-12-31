//! How gos-engine stands on the shelf of all games: the king of the big demo, half way through being
//! made, with the three arrows one moves things with.

use crate::{demos, shapes, tune};
use oz_arcade::{easel::Easel, prelude::*};
use gos_core::assets::{Form, Model, Part, Sound};

/// The model on the table.
const WORK: &str = "king";
/// How long the arrows are, and how thick, in metres.
const ARROW: (f32, f32) = (1.5, 0.05);

/// A model as it stands when nothing moves.
fn still(easel: &mut Easel, name: &str, model: &Model, at: Transform) {
    for limb in std::iter::once("").chain(model.limbs.iter().map(|l| l.name.as_str())) {
        let piece = format!("{name}/{limb}");
        easel.shape(&piece, shapes::limb(model, limb));
        easel.put(&piece, at, Paint::Own);
    }
}

/// The king and the arrows. About three metres high, facing -Z as all models do.
pub fn work(easel: &mut Easel) {
    let project = demos::lanternwood::make();
    if let Some(king) = project.models.get(WORK) {
        still(easel, WORK, king, Transform::from_scale(Vec3::splat(1.35)));
    }
}

/// The three arrows, and the grid they stand on.
pub fn arrows(easel: &mut Easel) {
    let (long, thick) = ARROW;
    let mut parts = Vec::new();
    for (color, turn, way) in [("#ff4a4a", [0.0, 0.0, -90.0], Vec3::X), ("#5aff6a", [0.0; 3], Vec3::Y), ("#4a8aff", [90.0, 0.0, 0.0], Vec3::Z)] {
        let [x, y, z] = turn;
        parts.push(Part::new(Form::Rod, (way * long * 0.5).to_array(), [thick, long, thick], color).turned(x, y, z).lit(2.2));
        parts.push(Part::new(Form::Cone, (way * long).to_array(), [thick * 4.0, thick * 7.0, thick * 4.0], color).turned(x, y, z).lit(2.2));
    }
    still(easel, "arrows", &Model::of(parts), Transform::IDENTITY);
}

/// What is heard when it is picked, a WAV file.
pub fn call() -> Vec<u8> {
    tune::sound(&Sound::preset("coin", 3))
}
