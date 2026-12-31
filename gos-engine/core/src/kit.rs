//! What models are put together from besides plain forms: stuffs to make a piece of, ready parts
//! such as eyes, legs, wheels and windows, and whole models to begin with. All of it is made of
//! ordinary pieces and limbs, and can be changed like anything else.

use crate::{model::{Form, Model, PAPER, Part}, moves};
use Form::{Ball, Block, Cone, Gem, Outline, Ring, Rod, Spun};

/// Something to make a piece of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stuff {
    /// What it is called.
    pub name: &'static str,
    /// Its color.
    pub color: &'static str,
    /// Its surface; one of [`crate::assets::SURFACES`].
    pub surface: &'static str,
    /// Whether it is polished metal.
    pub metal: bool,
    /// How brightly it shines by itself.
    pub glow: f32,
}

const fn stuff(name: &'static str, color: &'static str, surface: &'static str, metal: bool, glow: f32) -> Stuff {
    Stuff { name, color, surface, metal, glow }
}

/// The stuffs there are.
pub const STUFFS: &[Stuff] = &[
    stuff("steel", "#c4ccd8", "plain", true, 0.0), stuff("dark iron", "#5a6068", "plain", true, 0.0), stuff("gold", "#ffc24a", "plain", true, 0.0), stuff("copper", "#e08a5a", "plain", true, 0.0),
    stuff("plate", "#8a94a4", "panel", false, 0.0), stuff("rust", "#9a5a3a", "corroded", false, 0.0), stuff("wood", "#a8743e", "grain", false, 0.0), stuff("planks", "#8a5e38", "planks", false, 0.0),
    stuff("stone", "#9094a0", "stone", false, 0.0), stuff("brick", "#b05a44", "brick", false, 0.0), stuff("plaster", "#e8e0d0", "plaster", false, 0.0), stuff("roof tiles", "#a84a3a", "tiles", false, 0.0),
    stuff("cloth", "#b03a48", "fabric", false, 0.0), stuff("leather", "#6a4228", "fabric", false, 0.0), stuff("skin", "#e8b088", "plain", false, 0.0), stuff("bone", "#f0e8d0", "plain", false, 0.0),
    stuff("leaves", "#4a9a44", "foliage", false, 0.0), stuff("earth", "#7a5a40", "ground", false, 0.0), stuff("sand", "#e0c48a", "sand", false, 0.0), stuff("snow", "#f0f6ff", "plaster", false, 0.0),
    stuff("rubber", "#26262c", "plain", false, 0.0), stuff("paint", "#e0503c", "enamel", false, 0.0), stuff("warm light", "#ffb84a", "plain", false, 2.4), stuff("cold light", "#4ad8ff", "plain", false, 2.4),
];

impl Stuff {
    /// Makes a piece of it.
    pub fn on(&self, p: &mut Part) {
        p.color = crate::value::color(self.color).unwrap_or(p.color);
        (p.surface, p.metal, p.glow, p.fade) = (self.surface.into(), self.metal, self.glow, None);
    }
}

/// A ready part. It is made standing on 0, with +y away from what it is put on; what is meant for
/// a wall has its upper side toward +z.
#[derive(Clone, Copy)]
pub struct Piece {
    /// What it is called.
    pub name: &'static str,
    /// It is laid flat on what it is put on; otherwise it stands upright, or hangs.
    pub leans: bool,
    /// Makes it.
    pub make: fn() -> Model,
}

/// Ready parts of one sort.
pub struct Drawer {
    /// What they are for.
    pub name: &'static str,
    /// The parts.
    pub pieces: &'static [Piece],
}

const fn flat(name: &'static str, make: fn() -> Model) -> Piece {
    Piece { name, leans: true, make }
}
const fn upright(name: &'static str, make: fn() -> Model) -> Piece {
    Piece { name, leans: false, make }
}

/// All ready parts.
pub const KIT: &[Drawer] = &[
    Drawer { name: "FACE", pieces: &[flat("eye", eye), flat("angry eye", angry_eye), flat("lamp eye", lamp_eye), flat("smile", smile), flat("jaws", jaws), flat("nose", nose), flat("ear", ear), flat("horn", horn), flat("spikes", spikes), flat("hair", hair)] },
    Drawer { name: "BODY", pieces: &[upright("arm", arm), upright("robot arm", robot_arm), upright("leg", leg), upright("robot leg", robot_leg), upright("paw", paw), upright("wing", wing), upright("bat wing", bat_wing), upright("tail", tail)] },
    Drawer { name: "MACHINE", pieces: &[flat("wheel", wheel), flat("gear", gear), flat("bolts", bolts), flat("vent", vent), flat("light", headlight), flat("dish", dish), flat("antenna", antenna), flat("cannon", cannon), flat("engine", engine), upright("rotor", rotor)] },
    Drawer { name: "HOUSE", pieces: &[flat("window", window), flat("door", door), upright("stairs", stairs), upright("winding stair", winding), upright("column", column), upright("roof", roof), upright("fence", fence), upright("chimney", chimney), flat("lantern", lantern), upright("battlement", battlement)] },
    Drawer { name: "NATURE", pieces: &[upright("flower", flower), upright("mushroom", mushroom), upright("grass", grass), upright("bush", bush), upright("palm", palm), upright("rock", rock), flat("crystals", crystals), flat("branch", branch)] },
    Drawer { name: "GEAR", pieces: &[upright("sword", sword), upright("axe", axe), upright("staff", staff), flat("shield", shield), upright("crown", crown), upright("helmet", helmet), upright("barrel", barrel), upright("chest", chest)] },
];

/// A ready part by its name.
pub fn piece(name: &str) -> Option<&'static Piece> {
    KIT.iter().flat_map(|d| d.pieces).find(|p| p.name == name)
}

// ---- Faces ------------------------------------------------------------------------------------

fn eye() -> Model {
    Model::of(vec![
        Part::new(Ball, [0.0, 0.01, 0.0], [0.20, 0.14, 0.22], "#f8f6f0").named("eyeball"),
        Part::new(Ball, [0.0, 0.055, 0.0], [0.115, 0.06, 0.13], "#2f7ad8").named("iris"),
        Part::new(Ball, [0.0, 0.074, 0.0], [0.06, 0.035, 0.072], "#0a0a10").named("pupil"),
        Part::new(Ball, [-0.022, 0.082, 0.03], [0.026, 0.02, 0.026], "#ffffff").lit(1.0).named("glint"),
    ])
}
fn angry_eye() -> Model {
    let mut m = eye();
    m.parts[1].color = crate::value::color("#ffb020").unwrap_or_default();
    m.parts.push(Part::new(Ball, [0.0, 0.035, 0.085], [0.26, 0.15, 0.13], "#3a2a34").turned(0.0, 18.0, 0.0).named("lid"));
    m
}
fn lamp_eye() -> Model {
    Model::of(vec![
        Part::new(Spun, [0.0, 0.03, 0.0], [0.2, 0.06, 0.2], "#5a6068").lined(&[(0.0, -0.5), (0.5, -0.5), (0.5, 0.3), (0.42, 0.5), (0.34, 0.5), (0.34, 0.1), (0.0, 0.1)], false).metal().named("socket"),
        Part::new(Ball, [0.0, 0.035, 0.0], [0.13, 0.07, 0.13], "#4ad8ff").lit(2.6).named("lamp"),
    ])
}
fn smile() -> Model {
    Model::of(vec![Part::tube(&[[-0.15, 0.005, 0.045], [-0.08, 0.02, -0.02], [0.0, 0.025, -0.04], [0.08, 0.02, -0.02], [0.15, 0.005, 0.045]], 0.032, 1.0, "#3a1420").named("mouth")])
}
fn jaws() -> Model {
    Model::of(vec![
        Part::new(Ball, [0.0, 0.0, 0.0], [0.40, 0.10, 0.15], "#2a0a12").named("mouth"),
        Part::new(Cone, [-0.13, 0.04, 0.035], [0.05, 0.08, 0.05], "#f8f2e0").turned(-90.0, 0.0, 0.0).row(5, [0.065, 0.0, 0.0]).named("upper teeth"),
        Part::new(Cone, [-0.10, 0.04, -0.045], [0.045, 0.06, 0.045], "#f8f2e0").turned(90.0, 0.0, 0.0).row(4, [0.066, 0.0, 0.0]).named("lower teeth"),
    ])
}
fn nose() -> Model {
    Model::of(vec![Part::new(Ball, [0.0, 0.03, 0.0], [0.12, 0.11, 0.09], "#2a2028").named("nose"), Part::new(Ball, [-0.02, 0.075, 0.02], [0.03, 0.015, 0.02], "#c8c0d0").named("shine")])
}
fn ear() -> Model {
    Model::of(vec![
        Part::new(Outline, [0.0, 0.14, 0.0], [0.17, 0.34, 0.06], "#c87a3a").like("leaf").round(0.9).named("ear"),
        Part::new(Outline, [0.0, 0.13, -0.025], [0.10, 0.22, 0.03], "#f0b8a0").like("leaf").round(0.9).named("inner ear"),
    ])
}
fn horn() -> Model {
    Model::of(vec![Part::tube(&[[0.0, -0.03, 0.0], [0.03, 0.12, 0.02], [0.11, 0.24, 0.05], [0.13, 0.38, 0.0]], 0.13, 0.08, "#e8dcc0").fade("#6a4a38").named("horn")])
}
fn spikes() -> Model {
    Model::of(vec![Part { grow: 0.86, ..Part::new(Cone, [0.0, 0.08, 0.0], [0.09, 0.24, 0.12], "#e8dcc0").row(5, [0.0, 0.0, 0.12]).named("spikes") }])
}
fn hair() -> Model {
    let lock = |x: f32, z: f32, lean: f32| Part::tube(&[[x, 0.0, z], [x * 1.6, 0.14, z * 1.2 + 0.03], [x * 2.2 + lean, 0.24, z * 1.4 + 0.12]], 0.15, 0.1, "#6a3a1e").named("lock");
    Model::of(vec![lock(0.0, 0.0, 0.03), lock(0.10, 0.04, 0.02), lock(-0.10, 0.04, -0.02), lock(0.05, -0.09, 0.05), lock(-0.06, -0.09, -0.03), lock(0.04, 0.14, 0.0), lock(-0.05, 0.13, -0.04)])
}

// ---- Bodies -----------------------------------------------------------------------------------

fn arm() -> Model {
    Model::of(vec![
        Part::new(Ball, [0.0, -0.01, 0.0], [0.17; 3], "#b03a48").on("arm_right").named("shoulder"),
        Part::new(Rod, [0.02, -0.13, 0.0], [0.13, 0.24, 0.13], "#b03a48").taper(0.92).turned(0.0, 0.0, 5.0).on("arm_right").named("sleeve"),
        Part::new(Rod, [0.035, -0.32, -0.005], [0.085, 0.18, 0.085], "#e8b088").on("hand_right").named("forearm"),
        Part::new(Ball, [0.035, -0.44, -0.01], [0.115, 0.125, 0.12], "#e8b088").on("hand_right").named("hand"),
        Part::new(Ball, [0.0, -0.43, -0.055], [0.05, 0.09, 0.05], "#e8b088").turned(30.0, 0.0, 0.0).on("hand_right").named("thumb"),
    ]).limb("arm_right", "", [0.0, 0.0, 0.0]).limb("hand_right", "arm_right", [0.03, -0.25, 0.0])
}
fn robot_arm() -> Model {
    Model::of(vec![
        Part::new(Ball, [0.02, 0.0, 0.0], [0.22; 3], "#e0503c").of("enamel").on("arm_right").named("shoulder"),
        Part::new(Rod, [0.05, -0.16, 0.0], [0.09, 0.24, 0.09], "#5a6068").metal().on("arm_right").named("upper arm"),
        Part::new(Ring, [0.05, -0.12, 0.0], [0.13, 0.035, 0.13], "#c4ccd8").metal().row(3, [0.0, -0.05, 0.0]).on("arm_right").named("hose"),
        Part::new(Block, [0.05, -0.38, 0.0], [0.17, 0.22, 0.17], "#e0503c").of("enamel").round(0.5).on("hand_right").named("forearm"),
        Part::new(Block, [0.05, -0.54, -0.055], [0.04, 0.13, 0.035], "#c4ccd8").metal().turned(10.0, 0.0, 0.0).round(0.5).ring(3, 1, [0.05, 0.0, 0.0]).on("hand_right").named("fingers"),
    ]).limb("arm_right", "", [0.0, 0.0, 0.0]).limb("hand_right", "arm_right", [0.05, -0.28, 0.0])
}
fn leg() -> Model {
    Model::of(vec![
        Part::new(Rod, [0.0, -0.11, 0.0], [0.14, 0.24, 0.15], "#3a4a7a").taper(1.2).on("leg_right").named("thigh"),
        Part::new(Rod, [0.0, -0.31, 0.0], [0.12, 0.18, 0.13], "#3a4a7a").taper(1.1).on("shin_right").named("shin"),
        Part::new(Rod, [0.0, -0.37, 0.0], [0.16, 0.12, 0.17], "#6a4228").taper(1.1).on("shin_right").named("boot"),
        Part::new(Ball, [0.0, -0.455, -0.05], [0.17, 0.12, 0.29], "#6a4228").on("shin_right").named("foot"),
    ]).limb("leg_right", "", [0.0, 0.0, 0.0]).limb("shin_right", "leg_right", [0.0, -0.22, 0.0])
}
fn robot_leg() -> Model {
    Model::of(vec![
        Part::new(Ball, [0.0, 0.0, 0.0], [0.16; 3], "#5a6068").metal().on("leg_right").named("hip"),
        Part::new(Rod, [0.0, -0.14, 0.0], [0.09, 0.24, 0.09], "#5a6068").metal().on("leg_right").named("thigh"),
        Part::new(Ball, [0.0, -0.26, 0.0], [0.13; 3], "#c4ccd8").metal().on("shin_right").named("knee"),
        Part::new(Block, [0.0, -0.40, 0.0], [0.17, 0.22, 0.19], "#e0503c").of("enamel").round(0.5).taper(0.85).on("shin_right").named("shin"),
        Part::new(Block, [0.0, -0.545, -0.04], [0.21, 0.09, 0.34], "#5a6068").metal().round(0.7).on("shin_right").named("foot"),
    ]).limb("leg_right", "", [0.0, 0.0, 0.0]).limb("shin_right", "leg_right", [0.0, -0.26, 0.0])
}
fn paw() -> Model {
    Model::of(vec![
        Part::new(Rod, [0.0, -0.13, 0.0], [0.12, 0.30, 0.13], "#c87a3a").taper(1.35).on("fore_right").named("leg"),
        Part::new(Ball, [0.0, -0.31, -0.03], [0.15, 0.11, 0.19], "#f4e8d8").on("fore_right").named("paw"),
    ]).limb("fore_right", "", [0.0, 0.0, 0.0])
}
fn wing() -> Model {
    let row = |n: u32, x: f32, long: f32, z: f32, ink: &str, name: &str| {
        let mut p = Part::new(Outline, [x, 0.08 - long * 0.36, z], [0.24, long, 0.03], ink).like("leaf").round(0.8).turned(0.0, 0.0, 4.0).row(n, [0.095, 0.02, 0.003]).on("wing_right").named(name);
        p.line.iter_mut().for_each(|v| v.x *= 1.7);
        p.swing.z = 7.0;
        p.hub = glam::Vec3::new(x, 0.1, 0.0);
        p
    };
    Model::of(vec![
        Part::tube(&[[0.0, 0.0, 0.0], [0.24, 0.16, 0.0], [0.5, 0.2, 0.0], [0.78, 0.12, 0.0]], 0.12, 0.35, "#f4f0e8").on("wing_right").named("bone"),
        row(8, 0.10, 0.66, 0.02, "#c4cce0", "long feathers"),
        row(8, 0.10, 0.40, -0.012, "#f4f0e8", "short feathers"),
    ]).limb("wing_right", "", [0.0, 0.0, 0.0])
}
fn bat_wing() -> Model {
    Model::of(vec![
        Part::new(Outline, [0.52, 0.14, 0.0], [1.04, 0.86, 0.025], "#8a2a34").lined(&[(-0.5, -0.12), (-0.25, 0.32), (0.02, 0.5), (0.5, 0.24), (0.34, 0.0), (0.24, -0.26), (0.08, -0.12), (-0.04, -0.42), (-0.18, -0.2), (-0.32, -0.44)], false).on("wing_right").named("skin"),
        Part::tube(&[[0.0, 0.03, 0.0], [0.26, 0.42, 0.0], [0.54, 0.56, 0.0], [1.02, 0.34, 0.0]], 0.09, 0.25, "#4a1a24").on("wing_right").named("arm"),
        Part::tube(&[[0.54, 0.56, 0.0], [0.66, 0.24, 0.0], [0.76, -0.07, 0.0]], 0.045, 0.4, "#4a1a24").on("wing_right").named("finger"),
        Part::tube(&[[0.54, 0.56, 0.0], [0.52, 0.16, 0.0], [0.48, -0.2, 0.0]], 0.045, 0.4, "#4a1a24").on("wing_right").named("finger"),
        Part::new(Cone, [0.55, 0.63, 0.0], [0.05, 0.14, 0.05], "#f0e8d0").on("wing_right").named("claw"),
    ]).limb("wing_right", "", [0.0, 0.0, 0.0])
}
fn tail() -> Model {
    Model::of(vec![
        Part::tube(&[[0.0, 0.0, -0.05], [0.0, -0.02, 0.18], [0.0, 0.08, 0.40], [0.0, 0.28, 0.52]], 0.15, 0.7, "#c87a3a").on("tail").named("tail"),
        Part::new(Ball, [0.0, 0.32, 0.53], [0.15, 0.24, 0.15], "#f4e8d8").turned(14.0, 0.0, 0.0).on("tail").named("tip"),
    ]).limb("tail", "", [0.0, 0.0, 0.0])
}

// ---- Machines ---------------------------------------------------------------------------------

fn wheel() -> Model {
    Model::of(vec![
        Part::new(Spun, [0.0, 0.10, 0.0], [0.66, 0.24, 0.66], "#26262c").like("wheel").on("wheel_right").named("tyre"),
        Part::new(Block, [0.0, 0.10, 0.325], [0.24, 0.24, 0.05], "#1c1c22").round(0.4).ring(16, 1, [0.0; 3]).on("wheel_right").named("tread"),
        Part::new(Spun, [0.0, 0.17, 0.0], [0.38, 0.10, 0.38], "#c4ccd8").lined(&[(0.0, -0.5), (0.5, -0.5), (0.5, 0.5), (0.42, 0.4), (0.36, -0.1), (0.14, 0.0), (0.12, 0.42), (0.0, 0.5)], false).metal().on("wheel_right").named("rim"),
        Part::new(Rod, [0.0, 0.17, 0.115], [0.035, 0.05, 0.035], "#5a6068").metal().ring(5, 1, [0.0; 3]).on("wheel_right").named("nuts"),
    ]).limb("wheel_right", "", [0.0, 0.10, 0.0])
}
fn gear() -> Model {
    let mut g = Part::new(Outline, [0.0, 0.05, 0.0], [0.5, 0.5, 0.09], "#ffc24a").like("gear").turned(90.0, 0.0, 0.0).round(0.3).metal().on("gear_right").named("gear");
    g.line = crate::model::gear(12);
    Model::of(vec![
        g,
        Part::new(Rod, [0.0, 0.05, 0.11], [0.11, 0.2, 0.11], "#8a6a2a").ring(5, 1, [0.0; 3]).hole().on("gear_right").named("holes"),
        Part::new(Rod, [0.0, 0.07, 0.0], [0.12, 0.12, 0.12], "#5a6068").metal().on("gear_right").named("axle"),
    ]).limb("gear_right", "", [0.0, 0.05, 0.0])
}
fn bolts() -> Model {
    Model::of(vec![Part::new(Ball, [0.0, 0.0, 0.16], [0.05, 0.045, 0.05], "#c4ccd8").metal().ring(8, 1, [0.0; 3]).named("bolts")])
}
fn vent() -> Model {
    Model::of(vec![
        Part::new(Block, [0.0, 0.015, 0.0], [0.34, 0.05, 0.26], "#5a6068").metal().round(0.5).named("plate"),
        Part::new(Block, [0.0, 0.05, -0.08], [0.26, 0.06, 0.022], "#14141a").row(5, [0.0, 0.0, 0.04]).hole().named("slits"),
        Part::new(Block, [0.0, 0.012, 0.0], [0.25, 0.03, 0.18], "#ff7a2a").lit(0.9).named("heat"),
    ])
}
fn headlight() -> Model {
    Model::of(vec![
        Part::new(Spun, [0.0, 0.03, 0.0], [0.24, 0.10, 0.24], "#c4ccd8").lined(&[(0.0, -0.5), (0.36, -0.5), (0.5, 0.2), (0.5, 0.5), (0.42, 0.5), (0.40, 0.2), (0.0, 0.0)], true).metal().named("bowl"),
        Part::new(Ball, [0.0, 0.05, 0.0], [0.18, 0.05, 0.18], "#ffe8b0").lit(2.8).named("lamp"),
    ])
}
fn dish() -> Model {
    Model::of(vec![
        Part::new(Rod, [0.0, 0.10, 0.0], [0.05, 0.22, 0.05], "#5a6068").metal().named("mast"),
        Part::new(Spun, [0.0, 0.26, 0.0], [0.46, 0.14, 0.46], "#e8ecf4").lined(&[(0.0, -0.5), (0.3, -0.24), (0.5, 0.5), (0.47, 0.5), (0.28, -0.12), (0.0, -0.34)], true).named("dish"),
        Part::new(Rod, [0.0, 0.32, 0.0], [0.016, 0.18, 0.016], "#5a6068").metal().named("feed"),
        Part::new(Ball, [0.0, 0.42, 0.0], [0.05; 3], "#ff5a4a").lit(2.4).named("tip"),
    ])
}
fn antenna() -> Model {
    Model::of(vec![
        Part::new(Spun, [0.0, 0.02, 0.0], [0.12, 0.06, 0.12], "#5a6068").like("dome").metal().named("foot"),
        Part::new(Rod, [0.0, 0.17, 0.0], [0.024, 0.28, 0.024], "#c4ccd8").metal().named("rod"),
        Part::new(Ball, [0.0, 0.33, 0.0], [0.075; 3], "#ff5a4a").lit(2.6).named("light"),
    ])
}
fn cannon() -> Model {
    Model::of(vec![
        Part::new(Spun, [0.0, 0.24, 0.0], [0.24, 0.56, 0.24], "#5a6068").lined(&[(0.0, -0.5), (0.5, -0.5), (0.5, -0.3), (0.36, -0.26), (0.32, 0.24), (0.42, 0.28), (0.42, 0.5), (0.0, 0.5)], false).metal().named("barrel"),
        Part::new(Rod, [0.0, 0.46, 0.0], [0.12, 0.3, 0.12], "#14141a").hole().named("bore"),
        Part::new(Ring, [0.0, 0.16, 0.0], [0.21, 0.03, 0.21], "#ffc24a").metal().row(3, [0.0, 0.07, 0.0]).named("bands"),
    ])
}
fn engine() -> Model {
    Model::of(vec![
        Part::new(Spun, [0.0, 0.16, 0.0], [0.42, 0.42, 0.42], "#8a94a4").lined(&[(0.0, -0.5), (0.34, -0.5), (0.3, -0.24), (0.34, -0.1), (0.5, 0.5), (0.45, 0.5), (0.28, -0.06), (0.0, -0.16)], false).metal().named("bell"),
        Part::new(Ring, [0.0, 0.03, 0.0], [0.33, 0.045, 0.33], "#ffc24a").metal().named("band"),
        Part::new(Spun, [0.0, 0.36, 0.0], [0.28, 0.56, 0.28], "#4ab8ff").like("drop").lit(3.0).named("flame"),
    ])
}
fn rotor() -> Model {
    Model::of(vec![
        Part::new(Rod, [0.0, 0.08, 0.0], [0.06, 0.2, 0.06], "#5a6068").metal().named("mast"),
        Part::new(Ball, [0.0, 0.18, 0.0], [0.12, 0.09, 0.12], "#c4ccd8").metal().on("rotor").named("hub"),
        Part::new(Outline, [0.0, 0.19, 0.42], [0.13, 0.78, 0.02], "#3a3a44").like("blade").turned(78.0, 0.0, 0.0).ring(3, 1, [0.0; 3]).on("rotor").named("blades"),
    ]).limb("rotor", "", [0.0, 0.18, 0.0])
}

// ---- Houses -----------------------------------------------------------------------------------

fn window() -> Model {
    Model::of(vec![
        Part::new(Block, [0.0, -0.06, 0.0], [0.50, 0.36, 0.62], "#6a4a34").hole().named("hole"),
        Part::new(Block, [0.0, -0.09, 0.0], [0.50, 0.02, 0.62], "#ffc86a").lit(1.3).named("light behind"),
        Part::new(Block, [-0.27, 0.02, 0.0], [0.07, 0.12, 0.74], "#f0e8d8").round(0.3).row(2, [0.54, 0.0, 0.0]).named("frame"),
        Part::new(Block, [0.0, 0.02, 0.34], [0.60, 0.12, 0.07], "#f0e8d8").round(0.3).named("frame"),
        Part::new(Block, [0.0, 0.05, -0.35], [0.70, 0.20, 0.07], "#f0e8d8").round(0.3).named("sill"),
        Part::new(Block, [0.0, 0.0, 0.0], [0.035, 0.05, 0.62], "#f0e8d8").named("bar"),
        Part::new(Block, [0.0, 0.0, 0.05], [0.50, 0.05, 0.035], "#f0e8d8").named("bar"),
    ])
}
fn door() -> Model {
    let arch = |size: [f32; 3], y: f32, ink: &str| Part::new(Outline, [0.0, y, 0.0], size, ink).like("arch").turned(90.0, 0.0, 180.0);
    Model::of(vec![
        arch([0.94, 1.66, 0.16], 0.02, "#8a8e98").of("stone").round(0.3).named("frame"),
        arch([0.72, 1.52, 0.5], 0.0, "#4a3020").hole().named("hole"),
        arch([0.72, 1.52, 0.06], -0.01, "#8a5230").of("planks").named("door"),
        Part::new(Block, [0.0, 0.025, -0.42], [0.70, 0.03, 0.06], "#3a3a44").metal().row(2, [0.0, 0.0, 0.7]).named("hinges"),
        Part::new(Ball, [0.24, 0.05, -0.02], [0.08; 3], "#ffc24a").metal().named("knob"),
    ])
}
fn stairs() -> Model {
    Model::of(vec![Part::new(Block, [0.0, 0.08, -0.6], [1.1, 0.16, 0.3], "#9094a0").of("stone").round(0.15).row(6, [0.0, 0.16, 0.25]).named("steps")])
}
fn winding() -> Model {
    let mut step = Part::new(Block, [0.52, 0.06, 0.0], [0.86, 0.10, 0.36], "#a8743e").of("grain").round(0.2).row(20, [0.0, 0.15, 0.0]).named("steps");
    step.swing.y = 24.0;
    let mut post = Part::new(Rod, [0.90, 0.36, 0.0], [0.035, 0.56, 0.035], "#5a6068").metal().row(20, [0.0, 0.15, 0.0]).named("posts");
    post.swing.y = 24.0;
    let mut rail = Part::new(Block, [0.90, 0.65, 0.0], [0.05, 0.05, 0.42], "#5a3820").turned(21.0, 0.0, 0.0).round(0.8).row(20, [0.0, 0.15, 0.0]).named("rail");
    rail.swing.y = 24.0;
    Model::of(vec![Part::new(Rod, [0.0, 1.65, 0.0], [0.18, 3.3, 0.18], "#9094a0").of("stone").named("middle"), step, post, rail])
}
fn column() -> Model {
    Model::of(vec![
        Part::new(Spun, [0.0, 1.2, 0.0], [0.6, 2.4, 0.6], "#e0dcd0").lined(&[(0.0, -0.5), (0.5, -0.5), (0.5, -0.46), (0.42, -0.44), (0.40, -0.42), (0.36, -0.40), (0.34, 0.0), (0.30, 0.40), (0.38, 0.42), (0.46, 0.46), (0.46, 0.47), (0.0, 0.47)], false).of("stone").named("column"),
        Part::new(Block, [0.0, 2.36, 0.0], [0.66, 0.10, 0.66], "#e0dcd0").of("stone").round(0.2).named("top"),
        Part::new(Rod, [0.0, 1.2, 0.18], [0.05, 1.9, 0.05], "#b8b4a8").ring(14, 1, [0.0; 3]).hole().named("grooves"),
    ])
}
fn roof() -> Model {
    let mut tiles = Part::new(Block, [0.62, 0.02, 0.0], [0.34, 0.06, 2.5], "#a84a3a").of("tiles").turned(0.0, 0.0, -45.0).round(0.3).row(6, [-0.175, 0.175, 0.0]).both().named("tiles");
    tiles.at.x = 1.05;
    Model::of(vec![
        Part::new(Outline, [0.0, 0.5, 0.0], [2.0, 1.0, 2.2], "#e8e0d0").lined(&[(-0.5, -0.5), (0.5, -0.5), (0.0, 0.5)], false).of("plaster").named("gable"),
        tiles,
        Part::new(Rod, [0.0, 1.08, 0.0], [0.14, 2.54, 0.14], "#7a3428").turned(90.0, 0.0, 0.0).named("ridge"),
    ])
}
fn fence() -> Model {
    Model::of(vec![
        Part::new(Outline, [-0.8, 0.45, 0.0], [0.14, 0.9, 0.05], "#a8743e").lined(&[(-0.5, -0.5), (0.5, -0.5), (0.5, 0.36), (0.0, 0.5), (-0.5, 0.36)], false).of("grain").row(9, [0.2, 0.0, 0.0]).named("boards"),
        Part::new(Block, [0.0, 0.28, 0.05], [1.8, 0.09, 0.05], "#8a5e38").of("grain").row(2, [0.0, 0.36, 0.0]).named("rails"),
    ])
}
fn chimney() -> Model {
    Model::of(vec![
        Part::new(Block, [0.0, 0.4, 0.0], [0.36, 0.9, 0.36], "#b05a44").of("brick").named("chimney"),
        Part::new(Block, [0.0, 0.86, 0.0], [0.46, 0.10, 0.46], "#9094a0").of("stone").round(0.3).named("rim"),
        Part::new(Block, [0.0, 0.8, 0.0], [0.22, 0.7, 0.22], "#1a1418").hole().named("flue"),
    ])
}
fn lantern() -> Model {
    Model::of(vec![
        Part::tube(&[[0.0, 0.0, 0.10], [0.0, 0.14, 0.18], [0.0, 0.24, 0.12]], 0.035, 1.0, "#3a3a44").metal().named("arm"),
        Part::new(Cone, [0.0, 0.24, 0.07], [0.24, 0.10, 0.24], "#3a3a44").turned(90.0, 0.0, 0.0).metal().named("hood"),
        Part::new(Rod, [0.0, 0.24, -0.07], [0.12, 0.18, 0.12], "#ffb84a").turned(90.0, 0.0, 0.0).lit(2.8).named("light"),
        Part::new(Rod, [0.0, 0.24, -0.17], [0.19, 0.03, 0.19], "#3a3a44").turned(90.0, 0.0, 0.0).metal().named("foot"),
    ])
}
fn battlement() -> Model {
    Model::of(vec![
        Part::new(Spun, [0.0, 0.2, 0.0], [2.2, 0.4, 2.2], "#9094a0").lined(&[(0.40, -0.5), (0.5, -0.1), (0.5, 0.5), (0.40, 0.5)], false).of("stone").named("walk"),
        Part::new(Block, [0.0, 0.56, 0.99], [0.34, 0.34, 0.22], "#9094a0").of("stone").round(0.1).ring(10, 1, [0.0; 3]).named("teeth"),
    ])
}

// ---- Nature -----------------------------------------------------------------------------------

fn flower() -> Model {
    Model::of(vec![
        Part::tube(&[[0.0, 0.0, 0.0], [0.03, 0.22, 0.01], [0.0, 0.46, -0.02]], 0.035, 0.8, "#3a8a3a").named("stem"),
        Part::new(Outline, [0.09, 0.16, 0.0], [0.09, 0.22, 0.02], "#4aa44a").like("leaf").turned(20.0, 0.0, -50.0).ring(2, 1, [0.0; 3]).named("leaves"),
        Part::new(Ball, [0.0, 0.47, 0.10], [0.11, 0.035, 0.17], "#ff7ac0").fade("#ffd0e8").turned(-18.0, 0.0, 0.0).ring(7, 1, [0.0; 3]).named("petals"),
        Part::new(Ball, [0.0, 0.485, 0.0], [0.10, 0.07, 0.10], "#ffd23c").named("middle"),
    ])
}
fn mushroom() -> Model {
    Model::of(vec![
        Part::new(Spun, [0.0, 0.2, 0.0], [0.26, 0.42, 0.26], "#f0e8d8").lined(&[(0.0, -0.5), (0.5, -0.5), (0.36, -0.2), (0.3, 0.5), (0.0, 0.5)], true).named("stem"),
        Part::new(Spun, [0.0, 0.46, 0.0], [0.62, 0.32, 0.62], "#d8343c").lined(&[(0.0, -0.34), (0.3, -0.36), (0.5, -0.5), (0.46, 0.0), (0.26, 0.4), (0.0, 0.5)], true).named("cap"),
        Part::new(Ball, [0.0, 0.53, 0.225], [0.11, 0.08, 0.05], "#f8f0e0").turned(-42.0, 0.0, 0.0).ring(5, 1, [0.0; 3]).named("spots"),
        Part::new(Ball, [0.02, 0.61, 0.02], [0.12, 0.04, 0.12], "#f8f0e0").named("spot"),
    ])
}
fn grass() -> Model {
    let blade = |x: f32, z: f32, y: f32, tall: f32, lean: f32, ink: &str| Part::new(Cone, [x, tall * 0.5, z], [0.05, tall, 0.018], "#3a7a34").fade(ink).turned(0.0, y, 0.0).bent(lean, 0.0).named("blade");
    Model::of(vec![blade(0.0, 0.0, 0.0, 0.42, 30.0, "#a8d860"), blade(0.05, 0.03, 80.0, 0.34, 50.0, "#8ac850"), blade(-0.05, 0.02, 160.0, 0.38, 44.0, "#a8d860"), blade(0.02, -0.05, 250.0, 0.30, 58.0, "#8ac850"), blade(-0.03, -0.04, 310.0, 0.36, 36.0, "#c0e070")])
}
fn bush() -> Model {
    let puff = |at: [f32; 3], r: f32, ink: &str| Part::new(Ball, at, [r, r * 0.86, r], ink).of("foliage").named("leaves");
    Model::of(vec![puff([0.0, 0.3, 0.0], 0.7, "#3a7a3a"), puff([0.3, 0.24, 0.1], 0.5, "#468a40"), puff([-0.28, 0.24, -0.06], 0.52, "#2f6a36"), puff([0.05, 0.26, -0.3], 0.46, "#4a9a44"), puff([-0.06, 0.48, 0.06], 0.42, "#5aac4c"), Part::new(Ball, [0.0, 0.40, 0.32], [0.06; 3], "#e8343c").ring(7, 1, [0.0; 3]).named("berries")])
}
fn palm() -> Model {
    Model::of(vec![
        Part::tube(&[[0.0, 0.0, 0.0], [0.12, 0.7, 0.0], [0.34, 1.4, 0.0], [0.66, 2.0, 0.0]], 0.24, 0.6, "#8a6a44").of("grain").named("trunk"),
        Part::new(Outline, [0.66, 2.34, 0.0], [0.34, 1.1, 0.03], "#3f9a4a").like("leaf").turned(55.0, 0.0, 0.0).ring(8, 1, [0.66, 2.0, 0.0]).named("leaves"),
        Part::new(Ball, [0.66, 1.93, 0.13], [0.16; 3], "#5a3820").ring(3, 1, [0.66, 0.0, 0.0]).named("coconuts"),
    ])
}
fn rock() -> Model {
    Model::of(vec![
        Part::new(Block, [0.0, 0.26, 0.0], [0.8, 0.62, 0.66], "#868a96").turned(8.0, 24.0, 6.0).round(0.35).taper(0.7).of("stone").named("rock"),
        Part::new(Block, [0.36, 0.14, 0.14], [0.44, 0.36, 0.42], "#767a88").turned(-6.0, 60.0, 10.0).round(0.35).taper(0.75).of("stone").named("rock"),
        Part::new(Block, [-0.32, 0.11, 0.22], [0.36, 0.28, 0.34], "#9498a4").turned(4.0, 110.0, -8.0).round(0.35).taper(0.7).of("stone").named("rock"),
    ])
}
fn crystals() -> Model {
    let spike = |x: f32, z: f32, tall: f32, tx: f32, tz: f32| Part::new(Gem, [x, tall * 0.36, z], [tall * 0.26, tall, tall * 0.26], "#3a5af0").fade("#8af4ff").lit(1.5).turned(tx, 20.0, tz).named("crystal");
    Model::of(vec![spike(0.0, 0.0, 0.62, 4.0, 2.0), spike(0.14, 0.04, 0.42, 8.0, -24.0), spike(-0.14, 0.03, 0.46, 6.0, 22.0), spike(0.03, -0.14, 0.36, -26.0, 0.0), spike(0.0, 0.15, 0.34, 28.0, -4.0)])
}
fn branch() -> Model {
    Model::of(vec![
        Part::tube(&[[0.0, -0.04, 0.0], [0.02, 0.24, 0.04], [0.10, 0.46, 0.14]], 0.09, 0.4, "#6a4a34").of("grain").named("branch"),
        Part::new(Ball, [0.11, 0.50, 0.15], [0.34, 0.26, 0.34], "#4a9a44").of("foliage").named("leaves"),
        Part::new(Ball, [-0.02, 0.36, 0.05], [0.22, 0.18, 0.22], "#3a7a3a").of("foliage").named("leaves"),
    ])
}

// ---- Gear -------------------------------------------------------------------------------------

fn sword() -> Model {
    Model::of(vec![
        Part::new(Outline, [0.0, 0.76, 0.0], [0.15, 1.08, 0.05], "#d8e0ec").lined(&[(-0.5, -0.5), (0.5, -0.5), (0.42, 0.36), (0.0, 0.5), (-0.42, 0.36)], false).round(1.0).metal().named("blade"),
        Part::new(Outline, [0.0, 0.62, 0.0], [0.035, 0.7, 0.054], "#5ad8ff").like("leaf").lit(1.8).named("rune"),
        Part::new(Outline, [0.0, 0.2, 0.0], [0.44, 0.13, 0.09], "#ffc24a").lined(&[(-0.5, 0.5), (-0.42, 0.0), (0.0, -0.5), (0.42, 0.0), (0.5, 0.5), (0.3, 0.26), (0.0, 0.16), (-0.3, 0.26)], false).round(0.5).metal().named("guard"),
        Part::new(Rod, [0.0, 0.07, 0.0], [0.055, 0.24, 0.055], "#5a3020").of("fabric").named("grip"),
        Part::new(Ring, [0.0, 0.0, 0.0], [0.068, 0.016, 0.068], "#ffc24a").metal().row(4, [0.0, 0.045, 0.0]).named("wire"),
        Part::new(Gem, [0.0, -0.08, 0.0], [0.10, 0.12, 0.10], "#e0343c").metal().named("pommel"),
    ])
}
fn axe() -> Model {
    Model::of(vec![
        Part::new(Rod, [0.0, 0.5, 0.0], [0.06, 1.1, 0.06], "#8a5e38").of("grain").named("shaft"),
        Part::new(Outline, [0.17, 0.86, 0.0], [0.40, 0.46, 0.09], "#c4ccd8").lined(&[(-0.5, -0.2), (-0.1, -0.22), (0.3, -0.5), (0.48, -0.2), (0.5, 0.0), (0.48, 0.2), (0.3, 0.5), (-0.1, 0.22), (-0.5, 0.2)], false).round(1.0).metal().named("head"),
        Part::new(Cone, [-0.10, 0.86, 0.0], [0.10, 0.2, 0.10], "#c4ccd8").turned(0.0, 0.0, 90.0).metal().named("spike"),
        Part::new(Ring, [0.0, 0.06, 0.0], [0.075, 0.025, 0.075], "#5a3020").row(4, [0.0, 0.05, 0.0]).named("wrap"),
    ])
}
fn staff() -> Model {
    Model::of(vec![
        Part::tube(&[[0.0, 0.0, 0.0], [0.02, 0.5, 0.0], [-0.01, 1.0, 0.0], [0.0, 1.3, 0.0]], 0.06, 1.1, "#6a4a34").of("grain").named("shaft"),
        Part::tube(&[[0.0, 1.28, 0.0], [0.13, 1.4, 0.0], [0.13, 1.58, 0.0], [0.03, 1.68, 0.0]], 0.05, 0.3, "#6a4a34").of("grain").ring(3, 1, [0.0; 3]).named("claws"),
        Part::new(Ball, [0.0, 1.5, 0.0], [0.17; 3], "#a05aff").lit(2.6).named("orb"),
    ])
}
fn shield() -> Model {
    let of = |size: [f32; 3], y: f32, ink: &str| Part::new(Outline, [0.0, y, 0.0], size, ink).like("shield").turned(90.0, 0.0, 180.0);
    Model::of(vec![
        of([0.66, 0.86, 0.06], 0.03, "#c4ccd8").round(0.8).metal().named("rim"),
        of([0.56, 0.74, 0.08], 0.04, "#2f5ab8").of("enamel").round(0.5).named("field"),
        Part::new(Outline, [0.0, 0.085, 0.04], [0.30, 0.30, 0.05], "#ffc24a").like("star").turned(90.0, 0.0, 180.0).round(0.7).metal().named("star"),
    ])
}
fn crown() -> Model {
    Model::of(vec![
        Part::new(Spun, [0.0, 0.05, 0.0], [0.42, 0.11, 0.42], "#ffc24a").lined(&[(0.44, -0.5), (0.5, -0.4), (0.5, 0.5), (0.44, 0.5)], false).metal().named("band"),
        Part::new(Cone, [0.0, 0.16, 0.195], [0.10, 0.16, 0.05], "#ffc24a").metal().ring(8, 1, [0.0; 3]).named("points"),
        Part::new(Ball, [0.0, 0.245, 0.195], [0.045; 3], "#f8f6f0").ring(8, 1, [0.0; 3]).named("pearls"),
        Part::new(Gem, [0.0, 0.05, 0.215], [0.07, 0.08, 0.04], "#e0343c").lit(0.5).ring(4, 1, [0.0; 3]).named("jewels"),
    ])
}
fn helmet() -> Model {
    Model::of(vec![
        Part::new(Spun, [0.0, 0.2, 0.0], [0.52, 0.44, 0.56], "#c4ccd8").lined(&[(0.42, -0.5), (0.5, -0.4), (0.48, 0.1), (0.3, 0.42), (0.0, 0.5)], true).metal().named("helmet"),
        Part::new(Block, [0.0, 0.17, -0.26], [0.38, 0.05, 0.2], "#101018").round(0.3).hole().named("slit"),
        Part::new(Ball, [0.0, 0.16, -0.02], [0.44, 0.34, 0.46], "#101018").named("dark"),
        Part::new(Block, [0.0, 0.2, -0.27], [0.045, 0.34, 0.05], "#ffc24a").metal().round(0.5).named("nose guard"),
        Part::tube(&[[0.0, 0.36, -0.2], [0.0, 0.52, -0.05], [0.0, 0.50, 0.18], [0.0, 0.30, 0.36]], 0.11, 0.3, "#d8343c").of("fabric").named("plume"),
    ])
}
fn barrel() -> Model {
    Model::of(vec![
        Part::new(Spun, [0.0, 0.4, 0.0], [0.66, 0.8, 0.66], "#a8743e").lined(&[(0.0, -0.44), (0.38, -0.44), (0.40, -0.5), (0.5, 0.0), (0.40, 0.5), (0.38, 0.44), (0.0, 0.44)], true).of("planks").named("barrel"),
        Part::new(Ring, [0.0, 0.16, 0.0], [0.65, 0.05, 0.65], "#5a6068").metal().row(2, [0.0, 0.48, 0.0]).named("hoops"),
    ])
}
fn chest() -> Model {
    Model::of(vec![
        Part::new(Block, [0.0, 0.2, 0.0], [0.9, 0.4, 0.56], "#8a5230").of("planks").round(0.12).named("box"),
        Part::new(Rod, [0.0, 0.4, 0.0], [0.56, 0.9, 0.56], "#9a6038").of("planks").turned(0.0, 0.0, 90.0).on("lid").named("lid"),
        Part::new(Block, [-0.33, 0.21, 0.0], [0.07, 0.42, 0.59], "#ffc24a").metal().round(0.2).row(2, [0.66, 0.0, 0.0]).named("bands"),
        Part::new(Ring, [-0.33, 0.4, 0.0], [0.60, 0.05, 0.60], "#ffc24a").turned(0.0, 0.0, 90.0).metal().row(2, [0.66, 0.0, 0.0]).on("lid").named("bands"),
        Part::new(Block, [0.0, 0.38, -0.29], [0.15, 0.17, 0.05], "#ffc24a").metal().round(0.4).named("lock"),
        Part::new(Rod, [0.0, 0.37, -0.32], [0.035, 0.04, 0.035], "#14141a").turned(90.0, 0.0, 0.0).named("keyhole"),
    ]).limb("lid", "", [0.0, 0.4, 0.26])
}

// ---- Whole models -----------------------------------------------------------------------------

/// Models to begin with.
pub const STARTERS: &[(&str, fn() -> Model)] = &[("block", block), ("hero", hero), ("robot", robot), ("fox", fox), ("dragon", dragon), ("car", car), ("spaceship", ship), ("house", house), ("tree", tree), ("paper hero", paper_hero), ("paper bird", paper_bird)];

fn block() -> Model {
    Model::of(vec![Part::new(Block, [0.0, 0.5, 0.0], [1.0, 1.0, 1.0], "#ff8a30")])
}

/// Puts a ready part into a model: its foot at a place, turned so many degrees, so large. What it
/// has on its right is there on the left as well if `both`.
pub fn put(into: &mut Model, piece: Model, at: [f32; 3], turn: [f32; 3], size: f32, limb: &str, both: bool) {
    place(into, piece, at.into(), crate::scene::spin(turn.into()), size, limb, both);
}

/// The same, turned any way. Gives the numbers of the new pieces.
pub fn place(into: &mut Model, piece: Model, at: glam::Vec3, turn: glam::Quat, size: f32, limb: &str, both: bool) -> std::ops::Range<usize> {
    use crate::{model::{Limb, across}, scene::{degrees, spin}};
    let left = at.x < 0.0;
    // Pieces that belong together are chosen together.
    let group = if piece.parts.len() > 1 { into.parts.iter().map(|p| p.group).max().unwrap_or(0) + 1 } else { 0 };
    let side = |name: &str| if left { across(name) } else { name.to_string() };
    // A second arm is another arm; the other half of a pair fits in where its place is free.
    let mut names: Vec<(String, String)> = Vec::new();
    for l in &piece.limbs {
        let stem = side(&l.name);
        let free = |n: &str| !into.limbs.iter().any(|o| o.name == n);
        let name = (1..).map(|i| if i == 1 { stem.clone() } else { match (stem.strip_suffix("_left"), stem.strip_suffix("_right")) { (Some(s), _) => format!("{s}{i}_left"), (_, Some(s)) => format!("{s}{i}_right"), _ => format!("{stem}{i}") } }).find(|n| free(n) && (!both || free(&across(n)))).unwrap_or_default();
        names.push((l.name.clone(), name));
    }
    let named = |n: &str| names.iter().find(|k| k.0 == n).map_or_else(|| limb.to_string(), |k| k.1.clone());
    let to = |p: glam::Vec3| at + turn * (p * size);
    for l in &piece.limbs {
        let new = Limb { name: named(&l.name), from: named(&l.from), joint: to(l.joint) };
        if both && across(&new.name) != new.name {
            into.limbs.push(Limb { name: across(&new.name), from: across(&new.from), joint: new.joint * glam::Vec3::new(-1.0, 1.0, 1.0) });
        }
        into.limbs.push(new);
    }
    let first = into.parts.len();
    for p in piece.parts {
        // (On the left it is made the other way round.)
        let p = if left { let q = p.other_side(); Part { limb: p.limb.clone(), mirror: p.mirror, step: p.step * glam::Vec3::new(-1.0, 1.0, 1.0), swing: p.swing * glam::Vec3::new(1.0, -1.0, -1.0), hub: p.hub * glam::Vec3::new(-1.0, 1.0, 1.0), ..q } } else { p };
        let swing = spin(p.swing);
        into.parts.push(Part {
            at: to(p.at), turn: degrees(turn * spin(p.turn)), size: p.size * size, thick: p.thick * size, limb: named(&p.limb), mirror: p.mirror || both, group,
            step: turn * p.step * size, swing: degrees(turn * swing * turn.inverse()), hub: to(p.hub), ..p
        });
    }
    first..into.parts.len()
}

/// With every movement its limbs can make.
fn alive(mut m: Model, names: &[&str]) -> Model {
    m.clips = names.iter().map(|n| moves::make(&m, n)).collect();
    m
}
const WALKER: [&str; 5] = ["idle", "walk", "run", "jump", "attack"];

fn hero() -> Model {
    let mut m = Model::of(vec![
        Part::new(Spun, [0.0, 0.80, 0.0], [0.46, 0.56, 0.34], "#b03a48").lined(&[(0.0, -0.5), (0.5, -0.5), (0.42, -0.1), (0.46, 0.2), (0.36, 0.42), (0.0, 0.5)], true).of("fabric").named("tunic"),
        Part::new(Ring, [0.0, 0.70, 0.0], [0.43, 0.075, 0.33], "#6a4228").named("belt"),
        Part::new(Block, [0.0, 0.70, -0.165], [0.10, 0.09, 0.035], "#ffc24a").metal().round(0.5).named("buckle"),
        Part::new(Rod, [0.0, 1.09, 0.0], [0.13, 0.12, 0.13], "#e8b088").on("head").named("neck"),
        Part::new(Ball, [0.0, 1.31, -0.01], [0.40, 0.42, 0.40], "#e8b088").on("head").named("head"),
        Part::new(Ball, [0.0, 1.39, 0.035], [0.45, 0.38, 0.42], "#6a3a1e").on("head").named("hair"),
        Part::new(Ball, [0.0, 1.29, -0.21], [0.055, 0.05, 0.06], "#e09a74").on("head").named("nose"),
        Part::new(Ring, [0.0, 1.07, 0.0], [0.34, 0.10, 0.32], "#2f8a8a").of("fabric").named("scarf"),
        Part::tube(&[[0.05, 1.06, 0.14], [0.10, 0.92, 0.27], [0.08, 0.72, 0.31]], 0.11, 0.7, "#2f8a8a").of("fabric").named("scarf end"),
    ]).limb("head", "", [0.0, 1.06, 0.0]);
    put(&mut m, eye(), [0.085, 1.30, -0.185], [-90.0, 0.0, 0.0], 0.52, "head", true);
    put(&mut m, smile(), [0.0, 1.215, -0.175], [-80.0, 0.0, 0.0], 0.42, "head", false);
    put(&mut m, hair(), [0.0, 1.53, -0.05], [-34.0, 0.0, 0.0], 0.72, "head", false);
    put(&mut m, arm(), [0.235, 1.0, 0.0], [0.0; 3], 0.95, "", true);
    put(&mut m, leg(), [0.105, 0.50, 0.0], [0.0; 3], 1.0, "", true);
    alive(m, &WALKER)
}

/// Pieces cut out of paper, one in front of another, each with a white edge around it as if it had
/// been cut out with scissors.
struct Scissors(Model);
impl Scissors {
    /// A piece along this line: `at` is (how far in front, how high), its box is (long, high).
    fn cut(&mut self, name: &str, limb: &str, layer: f32, at: (f32, f32), size: (f32, f32), line: &[(f32, f32)], ink: &str) {
        /// How wide the white edge is, in metres, and how thick paper is against its colors.
        const EDGE: f32 = 0.035;
        const UNDER: f32 = 0.6;
        let one = |size: (f32, f32), thick: f32, ink: &str| {
            let p = Part::new(Outline, [layer * PAPER, at.1, -at.0], [size.0, size.1, thick], ink).lined(line, true).turned(0.0, 90.0, 0.0).on(limb).named(name);
            if layer > 0.0 { p.both() } else { p }
        };
        self.0.parts.push(one((size.0 + EDGE, size.1 + EDGE), PAPER * UNDER, "#f4f0e6"));
        self.0.parts.push(one(size, PAPER, ink));
    }
    /// The same without an edge, for eyes and buttons on another piece.
    fn on(&mut self, name: &str, limb: &str, layer: f32, at: (f32, f32), size: (f32, f32), line: &[(f32, f32)], ink: &str) {
        self.0.parts.push(Part::new(Outline, [layer * PAPER, at.1, -at.0], [size.0, size.1, PAPER], ink).lined(line, true).turned(0.0, 90.0, 0.0).both().on(limb).named(name));
    }
}
/// An egg; and the same narrower at one end, for arms and legs.
const EGG: &[(f32, f32)] = &[(0.0, -0.5), (0.36, -0.36), (0.5, 0.0), (0.36, 0.36), (0.0, 0.5), (-0.36, 0.36), (-0.5, 0.0), (-0.36, -0.36)];
const CLUB: &[(f32, f32)] = &[(0.0, -0.5), (0.42, -0.4), (0.48, -0.2), (0.34, 0.3), (0.0, 0.5), (-0.34, 0.3), (-0.48, -0.2), (-0.42, -0.4)];

fn paper_hero() -> Model {
    let mut s = Scissors(Model { flat: true, ..Model::default() }.limb("head", "", [0.0, 0.98, 0.0]).limb("arm_right", "", [0.06, 0.88, 0.02]).limb("arm_left", "", [-0.06, 0.88, 0.02]).limb("leg_right", "", [0.02, 0.46, 0.0]).limb("leg_left", "", [-0.02, 0.46, 0.0]));
    s.cut("scarf end", "", 0.0, (-0.30, 0.90), (0.40, 0.16), &[(0.5, 0.3), (0.1, 0.5), (-0.5, 0.2), (-0.3, 0.0), (-0.5, -0.4), (0.0, -0.3), (0.5, -0.4)], "#e0503c");
    s.cut("leg", "leg_right", 1.0, (0.02, 0.24), (0.17, 0.46), CLUB, "#2a3a6a");
    s.cut("boot", "leg_right", 2.0, (0.05, 0.07), (0.27, 0.15), &[(-0.5, -0.5), (0.4, -0.5), (0.5, -0.2), (0.2, 0.1), (0.0, 0.5), (-0.5, 0.5)], "#6a4228");
    s.cut("tunic", "", 3.0, (0.0, 0.70), (0.48, 0.58), &[(-0.5, -0.5), (0.0, -0.44), (0.5, -0.5), (0.42, 0.1), (0.24, 0.5), (-0.24, 0.5), (-0.42, 0.1)], "#3a9a6a");
    s.on("belt", "", 3.6, (0.0, 0.62), (0.46, 0.07), &[(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)], "#6a4228");
    s.cut("head", "head", 4.0, (0.02, 1.26), (0.56, 0.52), EGG, "#f0c09a");
    s.cut("hair", "head", 5.0, (-0.03, 1.42), (0.62, 0.32), &[(-0.5, -0.5), (-0.24, -0.36), (0.0, -0.1), (0.24, -0.06), (0.5, -0.2), (0.4, 0.3), (0.0, 0.5), (-0.4, 0.3)], "#8a4a22");
    s.on("eye", "head", 6.0, (0.14, 1.25), (0.07, 0.14), EGG, "#241a24");
    s.on("cheek", "head", 5.0, (0.10, 1.13), (0.11, 0.07), EGG, "#e88a7a");
    s.on("scarf", "", 6.0, (0.0, 0.98), (0.36, 0.13), EGG, "#e0503c");
    s.cut("arm", "arm_right", 7.0, (-0.02, 0.72), (0.16, 0.38), CLUB, "#4cc07a");
    s.cut("hand", "arm_right", 8.0, (-0.02, 0.53), (0.15, 0.15), EGG, "#f0c09a");
    alive(s.0, &["idle", "walk", "run", "jump", "attack", "hurt"])
}
fn paper_bird() -> Model {
    let mut s = Scissors(Model { flat: true, ..Model::default() }.limb("head", "", [0.0, 0.62, -0.16]).limb("jaw", "head", [0.0, 0.66, -0.34]).limb("tail", "", [0.0, 0.48, 0.28]).limb("wing_right", "", [0.08, 0.56, -0.02]).limb("wing_left", "", [-0.08, 0.56, -0.02]));
    s.cut("tail", "tail", 0.0, (-0.42, 0.50), (0.38, 0.26), &[(0.5, 0.0), (-0.3, 0.5), (-0.2, 0.12), (-0.5, 0.0), (-0.2, -0.12), (-0.3, -0.5)], "#2a62c8");
    s.cut("body", "", 1.0, (0.0, 0.46), (0.64, 0.46), EGG, "#3a8ae8");
    s.on("belly", "", 1.6, (0.06, 0.37), (0.38, 0.24), EGG, "#f4e8c8");
    s.cut("lower beak", "jaw", 1.0, (0.42, 0.64), (0.16, 0.08), &[(-0.5, 0.5), (0.5, 0.4), (0.0, -0.4), (-0.5, -0.5)], "#e08a1a");
    s.cut("beak", "head", 2.0, (0.44, 0.70), (0.22, 0.12), &[(-0.5, -0.5), (0.5, -0.3), (0.1, 0.4), (-0.5, 0.5)], "#ffb02a");
    s.cut("head", "head", 3.0, (0.20, 0.74), (0.38, 0.36), EGG, "#4a9af4");
    s.on("eye", "head", 4.0, (0.27, 0.78), (0.10, 0.12), EGG, "#ffffff");
    s.on("pupil", "head", 5.0, (0.29, 0.78), (0.05, 0.07), EGG, "#141420");
    s.cut("wing", "wing_right", 5.0, (-0.10, 0.46), (0.42, 0.26), &[(0.5, 0.4), (0.0, 0.5), (-0.5, 0.0), (-0.3, -0.1), (-0.4, -0.4), (0.0, -0.4), (0.3, -0.2)], "#2a62c8");
    alive(s.0, &["idle", "fly", "walk"])
}
fn robot() -> Model {
    let mut m = Model::of(vec![
        Part::new(Block, [0.0, 0.92, 0.0], [0.62, 0.58, 0.44], "#e0503c").of("enamel").round(0.45).taper(1.12).named("body"),
        Part::new(Block, [0.0, 0.60, 0.0], [0.40, 0.12, 0.32], "#5a6068").metal().round(0.5).named("hips"),
        Part::new(Block, [0.0, 0.95, -0.22], [0.34, 0.26, 0.08], "#26282e").round(0.4).named("screen"),
        Part::tube(&[[-0.12, 0.95, -0.265], [-0.04, 0.95, -0.265], [-0.01, 1.03, -0.265], [0.03, 0.88, -0.265], [0.06, 0.95, -0.265], [0.12, 0.95, -0.265]], 0.018, 1.0, "#5affa0").lit(2.4).named("pulse"),
        Part::new(Rod, [0.0, 1.27, 0.0], [0.20, 0.12, 0.20], "#5a6068").metal().on("head").named("neck"),
        Part::new(Block, [0.0, 1.49, 0.0], [0.52, 0.36, 0.40], "#e8ecf4").of("enamel").round(0.6).on("head").named("head"),
        Part::new(Block, [0.0, 1.50, -0.18], [0.42, 0.18, 0.08], "#16181e").round(0.8).on("head").named("visor"),
        Part::new(Rod, [0.28, 1.49, 0.0], [0.16, 0.08, 0.16], "#e0503c").turned(0.0, 0.0, 90.0).both().on("head").named("ears"),
    ]).limb("head", "", [0.0, 1.24, 0.0]);
    put(&mut m, lamp_eye(), [0.10, 1.50, -0.205], [-90.0, 0.0, 0.0], 0.6, "head", true);
    put(&mut m, antenna(), [0.13, 1.66, 0.0], [0.0, 0.0, -8.0], 0.8, "head", false);
    put(&mut m, robot_arm(), [0.38, 1.10, 0.0], [0.0; 3], 1.0, "", true);
    put(&mut m, robot_leg(), [0.15, 0.59, 0.0], [0.0; 3], 1.0, "", true);
    put(&mut m, bolts(), [0.0, 1.0, 0.225], [90.0, 0.0, 0.0], 0.9, "", false);
    alive(m, &WALKER)
}
fn fox() -> Model {
    let fur = |form: Form, at: [f32; 3], size: [f32; 3]| Part::new(form, at, size, "#d8743a");
    let mut m = Model::of(vec![
        fur(Ball, [0.0, 0.56, 0.02], [0.38, 0.38, 0.84]).named("body"),
        Part::new(Ball, [0.0, 0.52, -0.30], [0.30, 0.34, 0.26], "#f8f0e4").named("chest"),
        Part::tube(&[[0.0, 0.62, -0.28], [0.0, 0.78, -0.40]], 0.24, 0.9, "#d8743a").on("head").named("neck"),
        fur(Ball, [0.0, 0.88, -0.46], [0.38, 0.32, 0.34]).on("head").named("head"),
        Part::new(Ball, [0.075, 0.82, -0.56], [0.17, 0.14, 0.20], "#f8f0e4").both().on("head").named("cheeks"),
        Part::new(Cone, [0.0, 0.83, -0.68], [0.17, 0.26, 0.13], "#f8f0e4").turned(-90.0, 0.0, 0.0).on("head").named("snout"),
        Part::new(Ball, [0.0, 0.84, -0.80], [0.07, 0.06, 0.06], "#2a2028").on("head").named("nose"),
        Part::tube(&[[0.0, 0.60, 0.38], [0.0, 0.60, 0.60], [0.0, 0.72, 0.84], [0.0, 0.94, 0.98]], 0.15, 1.7, "#d8743a").on("tail").named("tail"),
        Part::new(Ball, [0.0, 1.02, 1.01], [0.23, 0.30, 0.24], "#f8f0e4").turned(24.0, 0.0, 0.0).on("tail").named("tip"),
    ]).limb("head", "", [0.0, 0.66, -0.28]).limb("tail", "", [0.0, 0.60, 0.38]).soft(0.05).skin();
    let mut e = eye();
    e.parts.iter_mut().for_each(|p| p.hard = true);
    e.parts.remove(0);
    put(&mut m, e, [0.105, 0.915, -0.605], [-90.0, 0.0, 0.0], 0.85, "head", true);
    put(&mut m, ear(), [0.11, 1.0, -0.42], [0.0, 0.0, -14.0], 0.9, "head", true);
    put(&mut m, paw(), [0.12, 0.42, -0.26], [0.0; 3], 1.12, "", true);
    let mut hind = paw();
    hind.limbs[0].name = "hind_right".into();
    hind.parts.iter_mut().for_each(|p| p.limb = "hind_right".into());
    put(&mut m, hind, [0.13, 0.42, 0.30], [0.0; 3], 1.12, "", true);
    alive(m, &WALKER)
}
fn dragon() -> Model {
    let skin = |line: &[[f32; 3]], thick: f32, taper: f32| Part::tube(line, thick, taper, "#3a9a5a");
    let mut m = Model::of(vec![
        Part::new(Ball, [0.0, 0.86, 0.1], [0.72, 0.70, 1.20], "#3a9a5a").named("body"),
        Part::new(Ball, [0.0, 0.74, -0.04], [0.56, 0.56, 1.0], "#f0d890").named("belly"),
        skin(&[[0.0, 1.0, -0.36], [0.0, 1.26, -0.66], [0.0, 1.56, -0.74], [0.0, 1.74, -0.84]], 0.38, 0.62).on("neck").named("neck"),
        Part::new(Ball, [0.0, 1.84, -0.94], [0.40, 0.36, 0.46], "#3a9a5a").on("head").named("head"),
        Part::new(Ball, [0.0, 1.78, -1.18], [0.28, 0.19, 0.40], "#48b068").on("head").named("snout"),
        Part::new(Ball, [0.07, 1.86, -1.32], [0.07, 0.06, 0.08], "#2a6a44").both().on("head").named("nostrils"),
        Part::new(Ball, [0.0, 1.69, -1.12], [0.22, 0.10, 0.40], "#f0d890").hard().on("jaw").named("jaw"),
        skin(&[[0.0, 0.84, 0.56], [0.0, 0.62, 0.98], [0.0, 0.40, 1.40], [0.0, 0.42, 1.86], [0.0, 0.62, 2.20]], 0.44, 0.12).on("tail").named("tail"),
    ]).limb("neck", "", [0.0, 1.02, -0.36]).limb("head", "neck", [0.0, 1.74, -0.82]).limb("jaw", "head", [0.0, 1.72, -0.96]).limb("tail", "", [0.0, 0.84, 0.56]).soft(0.06).skin();
    let mut e = angry_eye();
    e.parts.iter_mut().for_each(|p| p.hard = true);
    put(&mut m, e, [0.155, 1.90, -1.06], [-70.0, -38.0, 0.0], 0.72, "head", true);
    let mut h = horn();
    h.parts[0].hard = true;
    put(&mut m, h, [0.10, 1.98, -0.86], [40.0, 0.0, -14.0], 1.1, "head", true);
    let teeth = Part::new(Cone, [0.085, 1.695, -1.30], [0.035, 0.08, 0.035], "#f8f2e0").turned(180.0, 0.0, 0.0).row(4, [0.006, 0.0, 0.07]).both().hard().on("head").named("teeth");
    let back = |many: u32, at: [f32; 3], step: [f32; 3], limb: &str| Part::new(Outline, at, [0.24, 0.24, 0.06], "#e0843a").lined(&[(-0.5, -0.5), (0.5, -0.5), (0.0, 0.5)], false).turned(0.0, 90.0, 26.0).hard().row(many, step).on(limb).named("back plates");
    m.parts.push(teeth);
    m.parts.push(Part { size: glam::Vec3::new(0.26, 0.30, 0.06), ..back(5, [0.0, 1.25, -0.24], [0.0, -0.012, 0.19], "") });
    m.parts.push(Part { grow: 0.86, ..back(6, [0.0, 0.94, 0.80], [0.0, -0.085, 0.20], "tail") });
    m.parts.push(Part::new(Outline, [0.0, 0.70, 2.28], [0.36, 0.40, 0.07], "#e0843a").like("arrow").turned(0.0, 90.0, 58.0).hard().on("tail").named("tail tip"));
    let mut w = bat_wing();
    w.parts.iter_mut().for_each(|p| p.hard = true);
    put(&mut m, w, [0.24, 1.14, 0.02], [0.0, -14.0, 14.0], 1.45, "", true);
    for (name, z) in [("fore_right", -0.26), ("hind_right", 0.46)] {
        let l = Model::of(vec![
            Part::new(Ball, [0.02, -0.06, 0.0], [0.26, 0.36, 0.34], "#3a9a5a").on(name).named("thigh"),
            Part::new(Rod, [0.04, -0.34, 0.0], [0.15, 0.36, 0.17], "#3a9a5a").on(name).named("leg"),
            Part::new(Ball, [0.04, -0.53, -0.06], [0.23, 0.14, 0.32], "#3a9a5a").on(name).named("foot"),
            Part::new(Cone, [-0.03, -0.555, -0.23], [0.055, 0.12, 0.055], "#f8f2e0").turned(-90.0, 0.0, 0.0).row(3, [0.07, 0.0, 0.0]).hard().on(name).named("claws"),
        ]).limb(name, "", [0.0, 0.0, 0.0]);
        put(&mut m, l, [0.27, 0.61, z], [0.0; 3], 1.0, "", true);
    }
    alive(m, &["idle", "walk", "run", "fly", "attack"])
}
fn car() -> Model {
    let red = |at: [f32; 3], size: [f32; 3]| Part::new(Block, at, size, "#e0503c").of("enamel");
    let mut m = Model::of(vec![
        red([0.0, 0.52, 0.0], [1.30, 0.40, 2.80]).round(0.6).named("body"),
        Part::new(Outline, [0.0, 0.90, 0.16], [1.60, 0.52, 1.10], "#1c2430").lined(&[(-0.5, -0.5), (0.5, -0.5), (0.32, 0.4), (0.24, 0.5), (-0.14, 0.5), (-0.24, 0.42)], false).turned(0.0, -90.0, 0.0).round(0.12).metal().named("glass"),
        red([0.0, 1.15, 0.20], [1.06, 0.07, 0.80]).round(0.9).named("roof"),
        Part::new(Ball, [0.68, 0.36, -0.86], [0.44, 0.84, 0.84], "#26262c").both().hole().named("wheel arch"),
        Part::new(Ball, [0.68, 0.36, 0.86], [0.44, 0.84, 0.84], "#26262c").both().hole().named("wheel arch"),
        Part::new(Block, [0.0, 0.38, -1.40], [1.20, 0.14, 0.14], "#c4ccd8").metal().round(0.8).named("bumper"),
        Part::new(Block, [0.0, 0.38, 1.40], [1.20, 0.14, 0.14], "#c4ccd8").metal().round(0.8).named("bumper"),
        Part::new(Block, [-0.18, 0.56, -1.39], [0.05, 0.14, 0.06], "#c4ccd8").metal().row(8, [0.052, 0.0, 0.0]).named("grille"),
        Part::new(Block, [0.42, 0.60, 1.385], [0.26, 0.09, 0.06], "#ff3a2a").lit(1.8).round(0.6).both().named("tail lights"),
        Part::new(Block, [0.0, 0.86, 1.18], [1.24, 0.05, 0.26], "#26262c").round(0.8).named("spoiler"),
        Part::new(Block, [0.42, 0.78, 1.20], [0.05, 0.16, 0.14], "#26262c").both().named("spoiler foot"),
        Part::new(Block, [0.0, 0.724, -0.82], [0.20, 0.02, 1.02], "#f8f4ec").round(0.4).named("stripe"),
        Part::new(Block, [0.71, 0.84, -0.32], [0.16, 0.11, 0.08], "#e0503c").of("enamel").round(0.7).both().named("mirrors"),
    ]);
    put(&mut m, headlight(), [0.46, 0.58, -1.36], [-90.0, 0.0, 0.0], 1.0, "", true);
    for z in [-0.86, 0.86] {
        put(&mut m, wheel(), [0.50, 0.33, z], [0.0, 0.0, -90.0], 1.0, "", true);
    }
    alive(m, &["walk", "run"])
}
fn ship() -> Model {
    let mut m = Model::of(vec![
        Part::new(Spun, [0.0, 0.7, 0.0], [0.86, 3.1, 0.66], "#e8ecf4").lined(&[(0.0, -0.5), (0.30, -0.5), (0.42, -0.4), (0.5, -0.1), (0.40, 0.2), (0.2, 0.42), (0.0, 0.5)], true).of("enamel").turned(-90.0, 0.0, 0.0).named("hull"),
        Part::new(Ball, [0.0, 0.94, -0.42], [0.44, 0.40, 0.98], "#1a3a5a").metal().named("canopy"),
        Part::new(Ring, [0.0, 0.7, 0.62], [0.88, 0.08, 0.70], "#e0503c").of("enamel").turned(-90.0, 0.0, 0.0).row(2, [0.0, 0.0, 0.2]).named("stripes"),
        Part::new(Outline, [0.98, 0.62, 0.62], [1.30, 1.36, 0.08], "#c4ccd8").lined(&[(-0.5, -0.4), (-0.5, 0.5), (0.5, -0.24), (0.5, -0.5), (0.2, -0.44)], false).turned(-90.0, 0.0, -4.0).round(0.8).metal().both().named("wing"),
        Part::new(Block, [1.62, 0.60, 0.98], [0.10, 0.12, 0.74], "#e0503c").of("enamel").round(0.7).both().named("wing tip"),
        Part::new(Outline, [0.0, 1.16, 1.12], [0.72, 0.70, 0.07], "#e0503c").lined(&[(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (0.2, 0.5)], false).of("enamel").turned(0.0, -90.0, 0.0).round(0.8).named("fin"),
    ]);
    put(&mut m, engine(), [0.0, 0.7, 1.44], [90.0, 0.0, 0.0], 1.1, "", false);
    put(&mut m, engine(), [0.50, 0.60, 1.10], [90.0, 0.0, 0.0], 0.8, "", true);
    put(&mut m, cannon(), [1.18, 0.60, 0.42], [-90.0, 0.0, 0.0], 0.9, "", true);
    m
}
fn house() -> Model {
    let mut m = Model::of(vec![
        Part::new(Block, [0.0, 0.12, 0.0], [3.3, 0.24, 2.9], "#868a96").of("stone").round(0.1).named("foot"),
        Part::new(Block, [0.0, 1.2, 0.0], [3.0, 2.0, 2.6], "#e8dcc0").of("plaster").named("walls"),
        Part::new(Outline, [0.0, 2.75, 0.0], [3.0, 1.1, 2.6], "#e8dcc0").lined(&[(-0.5, -0.5), (0.5, -0.5), (0.0, 0.5)], false).of("plaster").named("gable"),
        Part::new(Block, [1.53, 2.32, 0.0], [0.42, 0.09, 3.1], "#a84a3a").of("tiles").turned(0.0, 0.0, -36.0).round(0.3).row(6, [-0.29, 0.213, 0.0]).both().named("roof"),
        Part::new(Rod, [0.0, 3.40, 0.0], [0.2, 3.16, 0.2], "#7a3428").turned(90.0, 0.0, 0.0).named("ridge"),
        Part::new(Block, [1.44, 1.2, 1.24], [0.18, 2.0, 0.18], "#6a4a34").of("grain").row(2, [0.0, 0.0, -2.48]).both().named("posts"),
        Part::new(Block, [0.0, 2.16, -1.29], [3.06, 0.18, 0.12], "#6a4a34").of("grain").row(2, [0.0, 0.0, 2.58]).named("beams"),
        Part::new(Block, [0.0, 0.11, -1.75], [1.2, 0.22, 0.42], "#9094a0").of("stone").round(0.2).named("step"),
    ]);
    put(&mut m, door(), [0.0, 1.06, -1.3], [-90.0, 0.0, 0.0], 1.0, "", false);
    put(&mut m, window(), [0.98, 1.3, -1.3], [-90.0, 0.0, 0.0], 0.9, "", true);
    put(&mut m, window(), [0.0, 2.72, -1.3], [-90.0, 0.0, 0.0], 0.7, "", false);
    put(&mut m, chimney(), [0.8, 2.7, 0.5], [0.0; 3], 1.2, "", false);
    put(&mut m, lantern(), [0.56, 1.72, -1.3], [-90.0, 0.0, 0.0], 0.8, "", false);
    m
}
fn tree() -> Model {
    let root = |a: [f32; 3], b: [f32; 3]| Part::tube(&[[0.0, 0.5, 0.0], a, b], 0.34, 0.25, "#6a4a34").of("grain").named("root");
    let arm = |a: [f32; 3], b: [f32; 3], c: [f32; 3]| Part::tube(&[a, b, c], 0.22, 0.4, "#6a4a34").of("grain").named("branch");
    let puff = |at: [f32; 3], r: f32, ink: &str, top: &str| Part::new(Ball, at, [r, r * 0.8, r], ink).fade(top).of("foliage").named("leaves");
    Model::of(vec![
        Part::tube(&[[0.0, 0.0, 0.0], [0.06, 0.8, 0.02], [-0.05, 1.5, 0.0], [0.03, 2.3, 0.0]], 0.52, 0.5, "#6a4a34").of("grain").named("trunk"),
        root([0.22, 0.2, 0.08], [0.62, 0.0, 0.2]), root([-0.2, 0.2, 0.14], [-0.5, 0.0, 0.42]), root([-0.12, 0.2, -0.2], [-0.4, 0.0, -0.52]), root([0.16, 0.2, -0.2], [0.42, 0.0, -0.5]),
        arm([-0.03, 1.4, 0.0], [0.4, 1.8, 0.1], [0.86, 2.3, 0.2]), arm([-0.02, 1.6, 0.0], [-0.46, 1.9, -0.1], [-0.9, 2.3, -0.2]), arm([0.0, 1.7, 0.0], [0.05, 2.1, -0.4], [0.1, 2.5, -0.8]),
        puff([0.0, 3.1, 0.0], 1.9, "#2f6a34", "#6ab84c"), puff([0.95, 2.6, 0.2], 1.35, "#2a6230", "#58a844"), puff([-0.98, 2.6, -0.2], 1.4, "#2a6230", "#5cac46"), puff([0.1, 2.7, -0.95], 1.3, "#2f6a34", "#6ab84c"), puff([-0.1, 2.75, 0.9], 1.25, "#27582c", "#54a040"), puff([0.35, 3.7, -0.15], 1.1, "#3a7a3a", "#8ad05a"),
        Part::new(Ball, [0.0, 2.34, 1.2], [0.19, 0.2, 0.19], "#e8343c").ring(7, 1, [0.0; 3]).named("apples"),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::SURFACES;

    #[test]
    fn everything_ready_made_is_whole() {
        let all = KIT.iter().flat_map(|d| d.pieces).map(|p| (p.name, (p.make)())).chain(STARTERS.iter().map(|s| (s.0, (s.1)())));
        for (name, m) in all {
            assert!(!m.parts.is_empty(), "{name}");
            for p in &m.parts {
                assert!(SURFACES.contains(&p.surface.as_str()), "{name}: {}", p.surface);
                assert!(p.limb.is_empty() || m.limbs.iter().any(|l| l.name == p.limb), "{name}: nothing is called {}", p.limb);
                assert!(p.at.is_finite() && p.size.min_element() > 0.0, "{name}");
            }
            for l in &m.limbs {
                assert!(l.from.is_empty() || m.limbs.iter().any(|o| o.name == l.from), "{name}: {} hangs from nothing", l.name);
            }
            assert_eq!(m.clone().sane(), m, "{name}");
        }
        assert!(STUFFS.iter().all(|s| SURFACES.contains(&s.surface) && crate::value::color(s.color).is_some()));
    }

    #[test]
    fn arms_come_in_pairs_and_a_second_pair_has_its_own_names() {
        let mut m = Model::default();
        put(&mut m, arm(), [0.3, 1.0, 0.0], [0.0; 3], 1.0, "", true);
        put(&mut m, arm(), [-0.3, 0.7, 0.0], [0.0; 3], 1.0, "", true);
        let names: Vec<&str> = m.limbs.iter().map(|l| l.name.as_str()).collect();
        for n in ["arm_left", "arm_right", "hand_left", "hand_right", "arm2_left", "arm2_right"] {
            assert!(names.contains(&n), "{names:?}");
        }
        let joint = |n: &str| m.limbs.iter().find(|l| l.name == n).unwrap().joint;
        assert!((joint("arm2_left").x + 0.3).abs() < 1e-6 && (joint("arm2_right").x - 0.3).abs() < 1e-6);
        assert_eq!(m.limbs.iter().find(|l| l.name == "hand2_left").unwrap().from, "arm2_left");
        assert_ne!(m.parts[0].group, m.parts.last().unwrap().group);
    }
}
