//! The desk's small pictures: one for every kind of node, every workspace and what is done most
//! often. Each is a few strokes on a sheet of 16 by 16, and so is sharp at any size.

use bevy_egui::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};
use oz_lathe::{doc::Shelf, kinds::Kind};

/// How wide the sheet is they are drawn on.
const SHEET: f32 = 16.0;
/// How wide a stroke is on it.
const PEN: f32 = 1.5;
/// And at least, in points: thinner ones look gray.
const LEAST: f32 = 1.3;

/// One stroke of a picture.
enum S {
    /// From point to point.
    Line(&'static [(f32, f32)]),
    /// The same, back to its beginning.
    Loop(&'static [(f32, f32)]),
    /// Filled; it must not be dented.
    Full(&'static [(f32, f32)]),
    /// A ring: its middle, and how far around it.
    Ring(f32, f32, f32),
    /// A filled one.
    Dot(f32, f32, f32),
}
use S::{Dot, Full, Line, Loop, Ring};

/// A small picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    /// A kind of node.
    Kind(Kind),
    /// What is on a shelf.
    Shelf(Shelf),
    /// The settings of the game.
    Game,
    /// The manual.
    Help,
    /// Goes.
    Play,
    /// Ends.
    Stop,
    /// Waits.
    Halt,
    /// The whole game.
    Whole,
    /// Takes the last change back.
    Undo,
    /// And does it again.
    Redo,
    /// One more.
    Plus,
    /// Takes away.
    Cross,
    /// Is drawn.
    Eye,
    /// Is not drawn.
    Shut,
    /// Before others.
    Up,
    /// A branch that is open.
    Down,
    /// A branch that is closed.
    Right,
    /// The other way.
    Left,
    /// The left is the right.
    Flip,
    /// Looks for something.
    Find,
    /// Chooses.
    Pick,
    /// Moves.
    Move,
    /// Turns.
    Turn,
    /// Draws.
    Pen,
    /// Paints.
    Brush,
    /// What is there on both sides.
    Both,
    /// The key before.
    First,
    /// The key after.
    Last,
    /// Makes larger.
    Size,
    /// A game one has made.
    Folder,
    /// Leaves.
    Leave,
    /// Back to what is usual.
    Back,
    /// By chance.
    Dice,
    /// To the next line.
    Over,
    /// Into what a line calls.
    Into,
    /// Out of a function.
    Out,
    /// Fastened.
    Lock,
    /// It is the one.
    Check,
}

/// All that are not of a kind of node or a shelf.
pub const OWN: [Icon; 36] = [Icon::Game, Icon::Help, Icon::Play, Icon::Stop, Icon::Halt, Icon::Whole, Icon::Undo, Icon::Redo, Icon::Plus, Icon::Cross, Icon::Eye, Icon::Shut, Icon::Up, Icon::Down, Icon::Right, Icon::Left, Icon::Flip, Icon::Find, Icon::Pick, Icon::Move, Icon::Turn, Icon::Pen, Icon::Brush, Icon::Both, Icon::First, Icon::Last, Icon::Size, Icon::Folder, Icon::Leave, Icon::Back, Icon::Dice, Icon::Over, Icon::Into, Icon::Out, Icon::Lock, Icon::Check];

const EYE: S = Loop(&[(1.5, 8.0), (4.5, 4.6), (8.0, 3.6), (11.5, 4.6), (14.5, 8.0), (11.5, 11.4), (8.0, 12.4), (4.5, 11.4)]);

fn strokes(icon: Icon) -> &'static [S] {
    match icon {
        Icon::Kind(k) => match k {
            Kind::Group => &[Loop(&[(2.0, 4.0), (6.0, 4.0), (7.5, 6.0), (14.0, 6.0), (14.0, 13.0), (2.0, 13.0)])],
            Kind::Scene => &[Loop(&[(2.0, 6.5), (14.0, 6.5), (14.0, 13.5), (2.0, 13.5)]), Line(&[(2.0, 6.0), (13.5, 2.8)]), Line(&[(5.5, 5.0), (7.0, 2.9)]), Line(&[(9.5, 4.0), (11.0, 1.8)])],
            Kind::Sky => &[Dot(8.0, 8.0, 3.0), Line(&[(8.0, 1.5), (8.0, 3.2)]), Line(&[(8.0, 12.8), (8.0, 14.5)]), Line(&[(1.5, 8.0), (3.2, 8.0)]), Line(&[(12.8, 8.0), (14.5, 8.0)]), Line(&[(3.4, 3.4), (4.6, 4.6)]), Line(&[(11.4, 11.4), (12.6, 12.6)]), Line(&[(3.4, 12.6), (4.6, 11.4)]), Line(&[(11.4, 4.6), (12.6, 3.4)])],
            Kind::Robot => &[Loop(&[(3.0, 5.0), (13.0, 5.0), (13.0, 13.0), (3.0, 13.0)]), Dot(6.0, 8.5, 1.2), Dot(10.0, 8.5, 1.2), Line(&[(8.0, 5.0), (8.0, 2.5)]), Dot(8.0, 2.2, 1.0)],
            Kind::Start => &[Line(&[(4.0, 14.5), (4.0, 2.0)]), Full(&[(4.0, 2.0), (13.5, 5.2), (4.0, 8.8)])],
            Kind::Spawner => &[Ring(8.0, 8.0, 5.8), Line(&[(8.0, 5.0), (8.0, 11.0)]), Line(&[(5.0, 8.0), (11.0, 8.0)])],
            Kind::Camera => &[Loop(&[(1.8, 4.5), (10.5, 4.5), (10.5, 11.5), (1.8, 11.5)]), Full(&[(10.5, 8.0), (14.4, 4.8), (14.4, 11.2)])],
            Kind::Timer => &[Ring(8.0, 9.0, 5.2), Line(&[(8.0, 5.8), (8.0, 9.0), (10.4, 10.4)]), Line(&[(6.2, 1.8), (9.8, 1.8)])],
            Kind::Model => &[Loop(&[(8.0, 1.6), (13.8, 4.8), (13.8, 11.2), (8.0, 14.4), (2.2, 11.2), (2.2, 4.8)]), Line(&[(2.2, 4.8), (8.0, 8.0), (13.8, 4.8)]), Line(&[(8.0, 8.0), (8.0, 14.4)])],
            Kind::Sprite => &[Full(&[(5.0, 2.0), (11.0, 2.0), (11.0, 5.0), (5.0, 5.0)]), Full(&[(2.0, 5.0), (14.0, 5.0), (14.0, 11.0), (2.0, 11.0)]), Full(&[(2.0, 11.0), (5.0, 11.0), (5.0, 14.0), (2.0, 14.0)]), Full(&[(11.0, 11.0), (14.0, 11.0), (14.0, 14.0), (11.0, 14.0)])],
            Kind::Words => &[Line(&[(3.0, 3.0), (13.0, 3.0)]), Line(&[(8.0, 3.0), (8.0, 13.5)]), Line(&[(5.8, 13.5), (10.2, 13.5)])],
            Kind::Lamp => &[Ring(8.0, 6.4, 4.6), Line(&[(6.0, 13.0), (10.0, 13.0)]), Line(&[(6.8, 15.0), (9.2, 15.0)])],
            Kind::Sparks => &[Full(&[(6.0, 2.0), (7.5, 6.5), (6.0, 11.0), (4.5, 6.5)]), Full(&[(1.5, 6.5), (6.0, 5.0), (10.5, 6.5), (6.0, 8.0)]), Dot(12.6, 3.4, 1.2), Dot(12.0, 12.2, 1.7)],
            Kind::Land => &[Line(&[(1.0, 13.0), (5.5, 5.0), (8.5, 10.0), (11.0, 7.0), (15.0, 13.0), (1.0, 13.0)]), Dot(12.0, 3.4, 1.5)],
            Kind::Sound => &[Full(&[(1.8, 6.0), (4.4, 6.0), (4.4, 10.0), (1.8, 10.0)]), Full(&[(4.4, 6.0), (8.2, 2.6), (8.2, 13.4), (4.4, 10.0)]), Line(&[(10.6, 5.6), (11.7, 8.0), (10.6, 10.4)]), Line(&[(12.8, 3.6), (14.6, 8.0), (12.8, 12.4)])],
            Kind::Label => &[Line(&[(3.6, 12.6), (8.0, 3.2), (12.4, 12.6)]), Line(&[(5.4, 9.2), (10.6, 9.2)])],
            Kind::Bar => &[Loop(&[(1.5, 5.5), (14.5, 5.5), (14.5, 10.5), (1.5, 10.5)]), Full(&[(3.2, 7.1), (9.0, 7.1), (9.0, 8.9), (3.2, 8.9)])],
            Kind::Panel => &[Loop(&[(2.0, 3.0), (14.0, 3.0), (14.0, 13.0), (2.0, 13.0)]), Line(&[(2.0, 6.0), (14.0, 6.0)])],
            Kind::Picture => &[Loop(&[(2.0, 3.0), (14.0, 3.0), (14.0, 13.0), (2.0, 13.0)]), Line(&[(2.0, 11.4), (6.0, 7.4), (9.0, 10.4), (11.0, 8.6), (14.0, 11.2)]), Dot(10.8, 5.6, 1.1)],
            Kind::Choices => &[Dot(3.4, 4.0, 1.3), Dot(3.4, 8.0, 1.3), Dot(3.4, 12.0, 1.3), Line(&[(6.8, 4.0), (14.0, 4.0)]), Line(&[(6.8, 8.0), (14.0, 8.0)]), Line(&[(6.8, 12.0), (14.0, 12.0)])],
            Kind::Stack => &[Loop(&[(2.0, 2.0), (14.0, 2.0), (14.0, 5.2), (2.0, 5.2)]), Loop(&[(2.0, 6.6), (14.0, 6.6), (14.0, 9.6), (2.0, 9.6)]), Loop(&[(2.0, 11.0), (14.0, 11.0), (14.0, 14.0), (2.0, 14.0)])],
            Kind::Menu => &[Loop(&[(2.0, 1.8), (14.0, 1.8), (14.0, 14.2), (2.0, 14.2)]), Full(&[(4.4, 4.2), (11.6, 4.2), (11.6, 6.4), (4.4, 6.4)]), Line(&[(4.6, 8.8), (11.4, 8.8)]), Line(&[(4.6, 11.4), (11.4, 11.4)])],
            Kind::Button => &[Loop(&[(1.6, 5.0), (14.4, 5.0), (14.4, 11.0), (1.6, 11.0)]), Line(&[(5.0, 8.0), (11.0, 8.0)])],
            Kind::Switch => &[Loop(&[(1.6, 6.8), (3.2, 4.6), (12.8, 4.6), (14.4, 6.8), (14.4, 9.2), (12.8, 11.4), (3.2, 11.4), (1.6, 9.2)]), Dot(11.0, 8.0, 2.1)],
            Kind::Slider => &[Line(&[(1.6, 8.0), (14.4, 8.0)]), Dot(9.8, 8.0, 2.8)],
            Kind::Field => &[Loop(&[(1.6, 4.6), (14.4, 4.6), (14.4, 11.4), (1.6, 11.4)]), Line(&[(4.6, 6.4), (4.6, 9.6)])],
            Kind::Tabs => &[Line(&[(1.8, 14.0), (1.8, 2.6), (7.4, 2.6), (7.4, 6.0), (14.2, 6.0), (14.2, 14.0), (1.8, 14.0)]), Line(&[(9.4, 3.4), (14.0, 3.4)])],
            Kind::Slots => &[Loop(&[(1.8, 1.8), (7.0, 1.8), (7.0, 7.0), (1.8, 7.0)]), Full(&[(9.0, 1.8), (14.2, 1.8), (14.2, 7.0), (9.0, 7.0)]), Loop(&[(1.8, 9.0), (7.0, 9.0), (7.0, 14.2), (1.8, 14.2)]), Loop(&[(9.0, 9.0), (14.2, 9.0), (14.2, 14.2), (9.0, 14.2)])],
            Kind::Dial => &[Ring(8.0, 8.0, 5.8), Line(&[(8.0, 8.0), (8.0, 3.6)]), Line(&[(8.0, 8.0), (11.4, 9.8)])],
            Kind::Radar => &[Ring(8.0, 8.0, 6.2), Ring(8.0, 8.0, 2.6), Dot(11.4, 5.0, 1.3), Line(&[(8.0, 8.0), (8.0, 1.8)])],
            Kind::Solid => &[Full(&[(2.8, 2.8), (13.2, 2.8), (13.2, 13.2), (2.8, 13.2)])],
            Kind::Mover => &[Loop(&[(2.0, 9.6), (14.0, 9.6), (14.0, 13.0), (2.0, 13.0)]), Line(&[(2.6, 5.0), (13.4, 5.0)]), Line(&[(4.8, 2.6), (2.4, 5.0), (4.8, 7.4)]), Line(&[(11.2, 2.6), (13.6, 5.0), (11.2, 7.4)])],
            Kind::Body => &[Ring(8.4, 9.0, 4.8), Line(&[(1.4, 4.0), (4.0, 4.0)]), Line(&[(2.6, 1.6), (6.4, 1.6)])],
            Kind::Walker => &[Dot(8.6, 2.8, 1.7), Line(&[(8.4, 5.6), (7.6, 9.4), (10.4, 11.6), (10.6, 14.6)]), Line(&[(7.6, 9.4), (6.2, 12.0), (3.6, 13.8)]), Line(&[(4.4, 8.4), (8.2, 6.2), (11.8, 8.2)])],
            Kind::Zone => &[Line(&[(2.0, 5.4), (2.0, 2.0), (5.4, 2.0)]), Line(&[(10.6, 2.0), (14.0, 2.0), (14.0, 5.4)]), Line(&[(14.0, 10.6), (14.0, 14.0), (10.6, 14.0)]), Line(&[(5.4, 14.0), (2.0, 14.0), (2.0, 10.6)]), Dot(8.0, 8.0, 1.6)],
            Kind::Grid => &[Loop(&[(2.0, 2.0), (14.0, 2.0), (14.0, 14.0), (2.0, 14.0)]), Line(&[(6.0, 2.0), (6.0, 14.0)]), Line(&[(10.0, 2.0), (10.0, 14.0)]), Line(&[(2.0, 6.0), (14.0, 6.0)]), Line(&[(2.0, 10.0), (14.0, 10.0)])],
            Kind::Joint => &[Ring(4.0, 12.0, 2.4), Ring(12.0, 4.0, 2.4), Line(&[(5.8, 10.2), (10.2, 5.8)])],
        },
        Icon::Shelf(s) => match s {
            Shelf::Scenes => strokes(Icon::Kind(Kind::Scene)),
            Shelf::Scripts => &[Line(&[(5.0, 3.6), (1.6, 8.0), (5.0, 12.4)]), Line(&[(11.0, 3.6), (14.4, 8.0), (11.0, 12.4)]), Line(&[(9.4, 2.8), (6.6, 13.2)])],
            Shelf::Models => strokes(Icon::Kind(Kind::Model)),
            Shelf::Sprites => strokes(Icon::Kind(Kind::Sprite)),
            Shelf::Sounds => strokes(Icon::Kind(Kind::Sound)),
            Shelf::Songs => &[Dot(4.4, 12.2, 2.1), Dot(11.8, 10.8, 2.1), Line(&[(6.2, 12.0), (6.2, 3.6), (13.6, 2.0), (13.6, 10.6)]), Line(&[(6.2, 6.2), (13.6, 4.6)])],
            Shelf::Tiles => strokes(Icon::Kind(Kind::Grid)),
        },
        Icon::Game => &[Loop(&[(4.0, 4.4), (12.0, 4.4), (14.6, 7.0), (14.6, 11.4), (12.8, 12.4), (10.4, 10.0), (5.6, 10.0), (3.2, 12.4), (1.4, 11.4), (1.4, 7.0)]), Line(&[(5.0, 5.8), (5.0, 8.6)]), Line(&[(3.6, 7.2), (6.4, 7.2)]), Dot(11.0, 7.2, 1.1)],
        Icon::Help => &[Line(&[(4.8, 5.4), (5.4, 3.4), (8.0, 2.4), (10.6, 3.4), (11.2, 5.6), (9.8, 7.4), (8.0, 8.6), (8.0, 10.6)]), Dot(8.0, 13.6, 1.1)],
        Icon::Play => &[Full(&[(4.0, 2.4), (13.4, 8.0), (4.0, 13.6)])],
        Icon::Stop => &[Full(&[(3.4, 3.4), (12.6, 3.4), (12.6, 12.6), (3.4, 12.6)])],
        Icon::Halt => &[Full(&[(3.6, 3.0), (6.6, 3.0), (6.6, 13.0), (3.6, 13.0)]), Full(&[(9.4, 3.0), (12.4, 3.0), (12.4, 13.0), (9.4, 13.0)])],
        Icon::Whole => &[Loop(&[(1.6, 2.8), (14.4, 2.8), (14.4, 11.4), (1.6, 11.4)]), Line(&[(5.0, 14.2), (11.0, 14.2)]), Full(&[(6.4, 4.8), (10.6, 7.1), (6.4, 9.4)])],
        Icon::Undo => &[Line(&[(5.6, 2.6), (2.2, 6.0), (5.6, 9.4)]), Line(&[(2.6, 6.0), (10.0, 6.0), (12.8, 7.2), (13.8, 9.6), (12.8, 12.0), (10.0, 13.2), (6.4, 13.2)])],
        Icon::Redo => &[Line(&[(10.4, 2.6), (13.8, 6.0), (10.4, 9.4)]), Line(&[(13.4, 6.0), (6.0, 6.0), (3.2, 7.2), (2.2, 9.6), (3.2, 12.0), (6.0, 13.2), (9.6, 13.2)])],
        Icon::Plus => &[Line(&[(8.0, 2.8), (8.0, 13.2)]), Line(&[(2.8, 8.0), (13.2, 8.0)])],
        Icon::Cross => &[Line(&[(3.8, 3.8), (12.2, 12.2)]), Line(&[(12.2, 3.8), (3.8, 12.2)])],
        Icon::Eye => &[EYE, Dot(8.0, 8.0, 2.1)],
        Icon::Shut => &[EYE, Line(&[(3.0, 13.6), (13.0, 2.4)])],
        Icon::Up => &[Line(&[(3.8, 10.4), (8.0, 6.0), (12.2, 10.4)])],
        Icon::Down => &[Line(&[(3.8, 6.0), (8.0, 10.4), (12.2, 6.0)])],
        Icon::Right => &[Line(&[(6.0, 3.8), (10.4, 8.0), (6.0, 12.2)])],
        Icon::Left => &[Line(&[(10.0, 3.8), (5.6, 8.0), (10.0, 12.2)])],
        Icon::Flip => &[Line(&[(8.0, 1.6), (8.0, 14.4)]), Loop(&[(6.0, 4.0), (6.0, 12.0), (1.6, 12.0)]), Full(&[(10.0, 4.0), (10.0, 12.0), (14.4, 12.0)])],
        Icon::Find => &[Ring(6.8, 6.8, 4.4), Line(&[(10.2, 10.2), (14.0, 14.0)])],
        Icon::Pick => &[Loop(&[(3.6, 1.8), (12.8, 9.0), (8.6, 9.6), (11.0, 13.8), (9.0, 14.8), (6.8, 10.4), (3.6, 13.0)])],
        Icon::Move => &[Line(&[(8.0, 1.6), (8.0, 14.4)]), Line(&[(1.6, 8.0), (14.4, 8.0)]), Line(&[(6.0, 3.6), (8.0, 1.6), (10.0, 3.6)]), Line(&[(6.0, 12.4), (8.0, 14.4), (10.0, 12.4)]), Line(&[(3.6, 6.0), (1.6, 8.0), (3.6, 10.0)]), Line(&[(12.4, 6.0), (14.4, 8.0), (12.4, 10.0)])],
        Icon::Turn => &[Line(&[(12.8, 5.0), (10.4, 3.0), (7.4, 2.6), (4.4, 4.2), (2.8, 7.4), (3.6, 10.8), (6.2, 13.0), (9.6, 13.2), (12.4, 11.4), (13.4, 9.0)]), Line(&[(13.4, 1.8), (13.0, 5.4), (9.4, 5.2)])],
        Icon::Pen => &[Loop(&[(10.6, 2.2), (13.8, 5.4), (5.6, 13.6), (2.0, 14.0), (2.4, 10.4)]), Line(&[(8.8, 4.0), (12.0, 7.2)])],
        Icon::Brush => &[Line(&[(14.0, 2.0), (7.8, 8.4)]), Full(&[(6.2, 7.6), (8.6, 10.0), (6.6, 13.2), (1.8, 14.2), (3.6, 9.4)])],
        Icon::Both => &[Line(&[(8.0, 1.8), (8.0, 14.2)]), Ring(3.8, 8.0, 2.4), Ring(12.2, 8.0, 2.4)],
        Icon::First => &[Line(&[(3.6, 3.0), (3.6, 13.0)]), Full(&[(12.6, 3.0), (12.6, 13.0), (5.6, 8.0)])],
        Icon::Last => &[Line(&[(12.4, 3.0), (12.4, 13.0)]), Full(&[(3.4, 3.0), (3.4, 13.0), (10.4, 8.0)])],
        Icon::Size => &[Loop(&[(2.0, 8.6), (7.4, 8.6), (7.4, 14.0), (2.0, 14.0)]), Line(&[(8.6, 7.4), (13.8, 2.2)]), Line(&[(9.6, 2.2), (13.8, 2.2), (13.8, 6.4)])],
        Icon::Folder => strokes(Icon::Kind(Kind::Group)),
        Icon::Leave => &[Line(&[(9.0, 2.4), (2.6, 2.4), (2.6, 13.6), (9.0, 13.6)]), Line(&[(6.4, 8.0), (14.0, 8.0)]), Line(&[(11.0, 5.0), (14.0, 8.0), (11.0, 11.0)])],
        Icon::Back => &[Line(&[(7.2, 3.4), (2.6, 8.0), (7.2, 12.6)]), Line(&[(2.8, 8.0), (13.4, 8.0)])],
        Icon::Over => &[Line(&[(2.0, 9.0), (3.6, 5.4), (8.0, 3.6), (12.0, 5.4), (13.6, 8.6)]), Line(&[(10.2, 7.6), (13.7, 8.8), (15.0, 5.4)]), Dot(8.0, 12.0, 1.8)],
        Icon::Into => &[Line(&[(8.0, 1.6), (8.0, 8.8)]), Line(&[(4.8, 5.8), (8.0, 9.0), (11.2, 5.8)]), Dot(8.0, 13.0, 1.8)],
        Icon::Check => &[Line(&[(3.0, 8.6), (6.6, 12.0), (13.0, 4.6)])],
        Icon::Lock => &[Loop(&[(3.5, 7.5), (12.5, 7.5), (12.5, 14.0), (3.5, 14.0)]), Line(&[(5.2, 7.5), (5.2, 4.2), (6.6, 2.4), (9.4, 2.4), (10.8, 4.2), (10.8, 7.5)]), Dot(8.0, 10.8, 1.2)],
        Icon::Out => &[Line(&[(8.0, 9.4), (8.0, 2.2)]), Line(&[(4.8, 5.2), (8.0, 2.0), (11.2, 5.2)]), Dot(8.0, 13.0, 1.8)],
        Icon::Dice => &[Loop(&[(2.4, 2.4), (13.6, 2.4), (13.6, 13.6), (2.4, 13.6)]), Dot(5.4, 5.4, 1.2), Dot(10.6, 5.4, 1.2), Dot(8.0, 8.0, 1.2), Dot(5.4, 10.6, 1.2), Dot(10.6, 10.6, 1.2)],
    }
}

/// Draws one: its middle, how large it is in points, and its color.
pub fn draw(painter: &Painter, icon: Icon, middle: Pos2, size: f32, color: Color32) {
    let k = size / SHEET;
    let from = Rect::from_center_size(middle, vec2(size, size)).min;
    let at = |(x, y): (f32, f32)| pos2(from.x + x * k, from.y + y * k);
    let px = painter.pixels_per_point();
    // (A stroke of nearly two pixels becomes one of two, and so on.)
    const NEARLY: f32 = 1.6;
    let wide = (PEN * k).max(LEAST) * px;
    let wide = if wide > NEARLY { wide.round() } else { wide };
    let pen = Stroke::new(wide / px, color);
    let odd = wide <= NEARLY || wide as i32 % 2 == 1;
    let mid = |v: f32| if odd { ((v * px).floor() + 0.5) / px } else { (v * px).round() / px };
    let edge = |v: f32| (v * px).round() / px;
    // Upright and level strokes run along the middle of a row of pixels, and filled shapes end
    // where one ends. Between two rows they would be twice as wide and half as bright.
    let even = |p: &[(f32, f32)], round: bool, to: &dyn Fn(f32) -> f32| -> Vec<Pos2> {
        let many = p.len();
        p.iter().enumerate().map(|(i, a)| {
            let beside = [if i > 0 { Some(p[i - 1]) } else if round { Some(p[many - 1]) } else { None }, if i + 1 < many { Some(p[i + 1]) } else if round { Some(p[0]) } else { None }];
            let mut to_ = at(*a);
            if beside.iter().flatten().any(|b| b.0 == a.0) {
                to_.x = to(to_.x);
            }
            if beside.iter().flatten().any(|b| b.1 == a.1) {
                to_.y = to(to_.y);
            }
            to_
        }).collect()
    };
    for s in strokes(icon) {
        match s {
            Line(p) => {
                painter.add(Shape::line(even(p, false, &mid), pen));
            }
            Loop(p) => {
                painter.add(Shape::closed_line(even(p, true, &mid), pen));
            }
            Full(p) => {
                painter.add(Shape::convex_polygon(even(p, true, &edge), color, Stroke::NONE));
            }
            Ring(x, y, r) => {
                painter.circle_stroke(at((*x, *y)), r * k, pen);
            }
            Dot(x, y, r) => {
                painter.circle_filled(at((*x, *y)), r * k, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_has_a_picture_that_stays_on_its_sheet() {
        for icon in Kind::ALL.iter().map(|k| Icon::Kind(*k)).chain(Shelf::ALL.map(Icon::Shelf)).chain(OWN) {
            assert!(!strokes(icon).is_empty(), "{icon:?}");
            let on = |v: f32| (0.0..=SHEET).contains(&v);
            for s in strokes(icon) {
                assert!(match s { Line(p) | Loop(p) | Full(p) => p.len() > 1 && p.iter().all(|p| on(p.0) && on(p.1)), Ring(x, y, r) | Dot(x, y, r) => on(x - r) && on(x + r) && on(y - r) && on(y + r) }, "{icon:?}");
            }
        }
    }
}
