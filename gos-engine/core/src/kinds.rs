//! Every kind of node there is. **A new kind is one entry here**, and code in [`crate::stage`]
//! or in the drawing that does something with it: the inspector, the files, the scripts, the
//! network and the manual read the entry.

use crate::{doc::{Prop, Shelf, Signal, Sort}, props, signals, value::Value};
use std::sync::OnceLock;
use serde::{Deserialize, Serialize};

/// What there is to know of a kind.
pub struct Facts {
    /// Its name.
    pub name: &'static str,
    /// What it is for.
    pub about: &'static str,
    /// Which part of the list it is found in.
    pub group: Group,
    /// What it is called in Godot, for whoever comes from there.
    pub godot: &'static str,
    /// Its properties, in sets that several kinds may share.
    pub props: &'static [&'static [Prop]],
    /// What happens to it.
    pub signals: &'static [Signal],
}

/// The parts of the list of kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    /// What holds a scene together.
    Order,
    /// What is seen.
    Look,
    /// What is solid, moves and falls.
    Physics,
    /// What makes a game out of it.
    Play,
    /// What lies flat over the picture.
    Screen,
}

impl Group {
    /// All, in order.
    pub const ALL: [Group; 5] = [Group::Order, Group::Look, Group::Physics, Group::Play, Group::Screen];
    /// Its heading.
    pub fn title(self) -> &'static str {
        ["ORDER", "LOOK", "PHYSICS", "PLAY", "SCREEN"][self as usize]
    }
}

macro_rules! kinds {
    ($($(#[doc = $about:literal])+ $name:ident in $group:ident, godot $godot:literal, props [$($props:expr),* $(,)?], signals [$($signals:tt)*];)*) => {
        /// A kind of node.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        pub enum Kind { $($(#[doc = $about])+ $name),* }

        impl Kind {
            /// All of them, in the order they are listed.
            pub const ALL: &'static [Kind] = &[$(Kind::$name),*];
            /// What there is to know of it.
            pub fn facts(self) -> &'static Facts {
                static FACTS: &[Facts] = &[$(Facts { name: stringify!($name), about: concat!($($about, "\n"),+).trim_ascii(), group: Group::$group, godot: $godot, props: &[$($props),*], signals: signals!($($signals)*) }),*];
                &FACTS[self as usize]
            }
        }
    };
}

/// What takes up room.
const SHAPE: &[Prop] = props! {
    /// Its form for bumping into things. `model` takes the box around its model.
    shape: Sort::Pick(&["box", "ball", "can", "capsule", "ramp", "model"]) => "box",
    /// Its measures in metres, before the node's own size is counted.
    size: Sort::Vec => [1.0, 1.0, 1.0],
};

/// How something solid looks.
const DRESS: &[Prop] = props! {
    /// A model to show instead of the plain form.
    model: Sort::Of(Shelf::Models) => "",
    /// Its color, or what its model's colors are multiplied by.
    color: Sort::Color => "white",
    /// What it is made of, as far as one can see.
    surface: Sort::Pick(crate::assets::SURFACES) => "plain",
    /// How brightly it shines by itself. 0 is not at all; above 1 it burns.
    glow: Sort::Number(0.0, 12.0, 0.1) => 0.0,
    /// It is only light in the air: one sees through it, and it throws no shadow. For beams, ghosts
    /// and force fields.
    airy: Sort::Flag => false,
    /// It throws a shadow.
    shadow: Sort::Flag => true,
};

/// What anything that is touched is like.
const TOUCH: &[Prop] = props! {
    /// How much it holds on to what slides over it. 0 is ice.
    grip: Sort::Number(0.0, 2.0, 0.05) => 0.7,
    /// How much it throws back what hits it. 1 gives back everything.
    bounce: Sort::Number(0.0, 1.5, 0.05) => 0.0,
};

/// Where something hangs on the screen.
const HANG: &[Prop] = props! {
    /// The corner, side or middle of the screen it hangs from.
    anchor: Sort::Pick(&["top left", "top", "top right", "left", "middle", "right", "bottom left", "bottom", "bottom right"]) => "top left",
    /// How far right and down from there, on a screen 1280 wide and 720 high.
    offset: Sort::Vec => [24.0, 24.0, 0.0],
};

/// How several things stand together.
const PILE: &[Prop] = props! {
    /// Under each other, side by side, or in rows of so many.
    way: Sort::Pick(&["down", "across", "rows"]) => "down",
    /// With `rows`: how many stand side by side.
    columns: Sort::Number(1.0, 20.0, 1.0) => 3.0,
    /// How far they are from each other.
    gap: Sort::Number(0.0, 200.0, 1.0) => 10.0,
    /// How far they stay away from its edge.
    pad: Sort::Number(0.0, 200.0, 1.0) => 18.0,
    /// Where each stands if there is more room than it needs, or that it takes all of it.
    line: Sort::Pick(&["start", "middle", "end", "fill"]) => "fill",
    /// Written above them.
    title: Sort::Text => "",
    /// How wide and how high it is at least.
    measure: Sort::Vec => [0.0, 0.0, 0.0],
    /// The color of the plate behind them.
    color: Sort::Color => "#0a0e18",
    /// How much the plate covers. 0 is no plate.
    cover: Sort::Number(0.0, 1.0, 0.05) => 0.85,
    /// How round its corners are.
    round: Sort::Number(0.0, 100.0, 1.0) => 14.0,
    /// The color of the title, and of what is lit in it.
    accent: Sort::Color => "gold",
};

/// How something to press looks.
const FACE: &[Prop] = props! {
    /// How tall its letters are.
    tall: Sort::Number(8.0, 120.0, 1.0) => 20.0,
    /// Its color.
    color: Sort::Color => "#1c2434",
    /// The color of its words.
    ink: Sort::Color => "white",
    /// How round its corners are.
    round: Sort::Number(0.0, 100.0, 1.0) => 8.0,
};

kinds! {
    /// Holds other nodes together. Move it and they all move.
    Group in Order, godot "Node3D", props [], signals [];

    /// Puts another scene here, as often as you like: a tree, an enemy, a room.
    Scene in Order, godot "PackedScene", props [props! {
        /// Which scene.
        scene: Sort::Of(Shelf::Scenes) => "",
    }], signals [];

    /// Air, light and sound of the place, and the rules of its world. One to a scene.
    Sky in Order, godot "WorldEnvironment", props [props! {
        /// What is seen overhead, and the light that comes from it. `own` takes the colors below; `hours` goes by `hour`, from day to night.
        look: Sort::Pick(&["day", "dusk", "night", "space", "storm", "toxic", "candy", "snow", "own", "hours"]) => "day",
        /// With `hours`: the time of day. The sun rises at 6, stands highest at 12 and sets at 18; then the moon comes. Scripts let it pass.
        hour: Sort::Number(0.0, 24.0, 0.1) => 9.0,
        /// With `own`: the color straight up.
        top: Sort::Color => "#2a5ab0",
        /// With `own`: the color where the sky meets the ground. The haze has it too.
        rim: Sort::Color => "#c8dcf0",
        /// How bright the sun or moon is, against what is usual for this look.
        sun: Sort::Number(0.0, 3.0, 0.05) => 1.0,
        /// How high the sun stands, in degrees. Low is long shadows.
        sun_height: Sort::Number(2.0, 90.0, 1.0) => 48.0,
        /// The direction the sun comes from, in degrees around.
        sun_turn: Sort::Number(0.0, 360.0, 1.0) => 35.0,
        /// How much light comes from all of the sky. Less is darker shadows.
        fill: Sort::Number(0.0, 3.0, 0.05) => 1.0,
        /// How far one can see through the haze, in metres.
        haze: Sort::Number(8.0, 2000.0, 1.0) => 260.0,
        /// The music here.
        song: Sort::Of(Shelf::Songs) => "",
        /// How much of the song's drums and bass is heard at first. Scripts change it with `sound.heat`.
        heat: Sort::Number(0.0, 1.0, 0.05) => 0.4,
        /// How strongly everything falls, in metres a second, every second.
        gravity: Sort::Number(-60.0, 60.0, 0.1) => 22.0,
        /// A flat world, for games seen from the side: nothing leaves the plane it stands on.
        flat: Sort::Flag => false,
        /// Below this height things are gone, and players come back to their start.
        floor: Sort::Number(-1000.0, 1000.0, 1.0) => -30.0,
    }], signals [];

    /// Shows a model, and plays its movements.
    Model in Look, godot "MeshInstance3D + AnimationPlayer", props [props! {
        /// Which model.
        model: Sort::Of(Shelf::Models) => "",
        /// What its colors are multiplied by.
        color: Sort::Color => "white",
        /// How brightly it shines by itself.
        glow: Sort::Number(0.0, 12.0, 0.1) => 0.0,
        /// It is only light in the air: one sees through it, and it throws no shadow. For beams and ghosts.
        airy: Sort::Flag => false,
        /// The movement it makes, from the model's own list.
        clip: Sort::Text => "",
        /// How fast it makes it.
        pace: Sort::Number(0.0, 8.0, 0.05) => 1.0,
        /// Whether it throws a shadow.
        shadow: Sort::Flag => true,
        /// The limb of the model it stands in that it goes along with: a sword in `arm_right`.
        limb: Sort::Text => "",
        /// How its limbs are held, which scripts write with `reach`, `aim` and `bend`: `hand_right reach 1 2 3 | head look 0 1 5`.
        pose: Sort::Text => "",
    }], signals [
        /// A movement that does not go round has ended.
        clip_done(clip: "string"),
        /// A moment marked in a movement was passed: a foot came down, a blow landed.
        cue(name: "string", clip: "string")
    ];

    /// Shows a picture made of pixels, standing in the world. Give it thickness and it is a toy.
    Sprite in Look, godot "AnimatedSprite2D / Sprite3D", props [props! {
        /// Which sprite.
        sprite: Sort::Of(Shelf::Sprites) => "",
        /// The movement it makes, from the sprite's own list. Empty shows the first picture.
        clip: Sort::Text => "",
        /// How many of its pixels make a metre.
        pixels: Sort::Number(1.0, 128.0, 1.0) => 16.0,
        /// How thick it is, in pixels. 0 is paper.
        thick: Sort::Number(0.0, 16.0, 0.5) => 1.0,
        /// Which way it looks: as it was turned, always at the camera, or at it but upright.
        facing: Sort::Pick(&["still", "camera", "upright"]) => "still",
        /// Mirrored, left and right.
        flip: Sort::Flag => false,
        /// What its colors are multiplied by.
        color: Sort::Color => "white",
        /// How brightly it shines by itself.
        glow: Sort::Number(0.0, 12.0, 0.1) => 0.0,
    }], signals [];

    /// Words that stand in the world.
    Words in Look, godot "Label3D", props [props! {
        /// What they say.
        text: Sort::Text => "HELLO",
        /// How tall a letter is, in metres.
        tall: Sort::Number(0.05, 20.0, 0.05) => 0.5,
        /// Their color.
        color: Sort::Color => "white",
        /// How brightly they shine by themselves.
        glow: Sort::Number(0.0, 12.0, 0.1) => 1.0,
        /// Which way they look.
        facing: Sort::Pick(&["still", "camera", "upright"]) => "still",
    }], signals [];

    /// Light from one place. Put it where something seems to shine.
    Lamp in Look, godot "OmniLight3D", props [props! {
        /// Its color.
        color: Sort::Color => "#ffc47a",
        /// How strong it is. A candle is 20, a street lamp 400.
        power: Sort::Number(0.0, 5000.0, 5.0) => 160.0,
        /// How far it reaches, in metres.
        reach: Sort::Number(0.5, 200.0, 0.5) => 14.0,
        /// How much it flickers, like a flame.
        flicker: Sort::Number(0.0, 1.0, 0.05) => 0.0,
    }], signals [];

    /// Sparks, smoke, rain: many small things that come from here.
    Sparks in Look, godot "GPUParticles3D", props [props! {
        /// What they are like.
        look: Sort::Pick(&["sparks", "fire", "smoke", "magic", "dust", "fountain", "rain", "snow", "bubbles"]) => "sparks",
        /// Their color. White leaves each look the color it has.
        color: Sort::Color => "white",
        /// How many a second.
        rate: Sort::Number(0.0, 400.0, 1.0) => 30.0,
        /// How large they are.
        scale: Sort::Number(0.1, 10.0, 0.1) => 1.0,
        /// How fast they fly.
        speed: Sort::Number(0.0, 10.0, 0.1) => 1.0,
        /// How wide the place is they come from, in metres.
        spread: Sort::Number(0.0, 60.0, 0.1) => 0.2,
        /// Whether they come at all.
        on: Sort::Flag => true,
    }], signals [];

    /// The land: hills from a number, with a flat place in the middle to build on if you like.
    Land in Look, godot "Terrain3D", props [props! {
        /// How far it reaches from one side to the other, in metres.
        wide: Sort::Number(8.0, 600.0, 1.0) => 120.0,
        /// How high the hills go, in metres.
        high: Sort::Number(0.0, 120.0, 0.5) => 9.0,
        /// How far apart they are, in metres.
        apart: Sort::Number(4.0, 300.0, 1.0) => 42.0,
        /// Another number is another land.
        seed: Sort::Number(0.0, 9999.0, 1.0) => 1.0,
        /// How far from the middle it stays flat, in metres.
        flat: Sort::Number(0.0, 300.0, 1.0) => 12.0,
        /// A road: it goes from place to place, and the ground is as high there as these are.
        /// It may go back on itself, for a crossing.
        road: Sort::Points => Vec::<glam::Vec3>::new(),
        /// How wide the road is, in metres.
        road_wide: Sort::Number(0.5, 40.0, 0.1) => 3.0,
        /// The color of the road.
        road_color: Sort::Color => "#a88c62",
        /// Its color low down.
        low: Sort::Color => "#4f8a3c",
        /// Its color on top.
        top: Sort::Color => "#b8b0a0",
        /// How high water stands. Below the lowest ground there is none.
        water: Sort::Number(-200.0, 120.0, 0.1) => -200.0,
        /// What it is made of, as far as one can see.
        surface: Sort::Pick(crate::assets::SURFACES) => "ground",
    }], signals [];

    /// A sound that is heard from here.
    Sound in Look, godot "AudioStreamPlayer3D", props [props! {
        /// Which sound.
        sound: Sort::Of(Shelf::Sounds) => "",
        /// Plays it as soon as it is there.
        now: Sort::Flag => true,
        /// Seconds until it plays again; 0 plays it once.
        again: Sort::Number(0.0, 120.0, 0.05) => 0.0,
        /// How loud.
        volume: Sort::Number(0.0, 2.0, 0.05) => 1.0,
        /// How high. 2 is an octave up.
        pitch: Sort::Number(0.3, 3.0, 0.05) => 1.0,
        /// Heard everywhere, not only from here.
        everywhere: Sort::Flag => false,
    }], signals [];

    /// A wall, a floor, a crate that does not move. A script may move it, and then it carries what stands on it.
    Solid in Physics, godot "StaticBody3D / AnimatableBody3D", props [SHAPE, DRESS, TOUCH, props! {
        /// Can be jumped through from below, and stood on.
        one_way: Sort::Flag => false,
    }], signals [
        /// Something ran into it, or stands on it.
        touch(other: "Node")
    ];

    /// A solid that moves along its path by itself: a lift, a platform, a saw.
    Mover in Physics, godot "AnimatableBody3D + PathFollow3D", props [SHAPE, DRESS, TOUCH, props! {
        /// The places it goes to, counted from where it stands.
        path: Sort::Points => vec![glam::Vec3::ZERO, glam::Vec3::new(4.0, 0.0, 0.0)],
        /// Metres a second.
        speed: Sort::Number(0.0, 60.0, 0.1) => 2.5,
        /// Seconds it waits at each place.
        rest: Sort::Number(0.0, 30.0, 0.1) => 0.5,
        /// There and back, round and round, or once.
        way: Sort::Pick(&["there and back", "round", "once"]) => "there and back",
        /// Starts and stops softly.
        soft: Sort::Flag => true,
        /// How fast it turns, in degrees a second around each axis.
        spin: Sort::Vec => [0.0, 0.0, 0.0],
        /// Whether it goes.
        on: Sort::Flag => true,
        /// Can be jumped through from below, and stood on.
        one_way: Sort::Flag => false,
    }], signals [
        /// It has come to one of its places.
        arrive(place: "number"),
        /// Something ran into it, or stands on it.
        touch(other: "Node")
    ];

    /// Falls, rolls, tips over and is pushed about.
    Body in Physics, godot "RigidBody3D", props [SHAPE, DRESS, TOUCH, props! {
        /// How heavy it is, in kilograms.
        mass: Sort::Number(0.01, 10000.0, 0.1) => 10.0,
        /// How soon it stops flying by itself.
        drag: Sort::Number(0.0, 20.0, 0.05) => 0.05,
        /// How soon it stops turning by itself.
        turn_drag: Sort::Number(0.0, 20.0, 0.05) => 0.3,
        /// How much of the world's gravity it feels.
        weight: Sort::Number(-4.0, 4.0, 0.05) => 1.0,
        /// Never tips over.
        upright: Sort::Flag => false,
        /// Looks more often where it is, so that it never flies through a wall. For small quick things.
        quick: Sort::Flag => false,
    }], signals [
        /// It has hit something: what, and how hard, in metres a second.
        touch(other: "Node", speed: "number")
    ];

    /// Someone who walks, runs and jumps: a player or an enemy. Moves by itself if you say how.
    Walker in Physics, godot "CharacterBody3D", props [props! {
        /// Who moves it: nobody but the script, or its player: in all directions, only from side
        /// to side, where one looks (first person), like a car, or flying.
        moves: Sort::Pick(&["script", "free", "side", "look", "drive", "fly"]) => "free",
        /// Metres a second.
        speed: Sort::Number(0.0, 60.0, 0.1) => 6.0,
        /// How quickly it gets there and stops. Low is ice.
        snap: Sort::Number(0.5, 40.0, 0.5) => 12.0,
        /// How high it jumps, in metres. 0: it cannot.
        jump: Sort::Number(0.0, 40.0, 0.1) => 2.0,
        /// How many jumps before it has to land.
        jumps: Sort::Number(1.0, 9.0, 1.0) => 1.0,
        /// How much of its speed it can change in the air.
        air: Sort::Number(0.0, 1.0, 0.05) => 0.6,
        /// How much of the world's gravity it feels.
        weight: Sort::Number(-4.0, 4.0, 0.05) => 1.0,
        /// How tall it is, in metres.
        tall: Sort::Number(0.2, 20.0, 0.05) => 1.7,
        /// How far it reaches to each side, in metres.
        wide: Sort::Number(0.05, 10.0, 0.05) => 0.35,
        /// The highest step it takes without a jump, in metres.
        step: Sort::Number(0.0, 3.0, 0.05) => 0.4,
        /// Turns to where it goes.
        faces: Sort::Flag => true,
        /// The button that makes it jump.
        jump_with: Sort::Text => "jump",
        /// How hard it pushes bodies it runs into.
        push: Sort::Number(0.0, 10.0, 0.1) => 1.0,
        /// Others can walk through it.
        ghost: Sort::Flag => false,
    }], signals [
        /// It has left the ground with a jump.
        jumped(),
        /// It has come down: how fast it fell, in metres a second.
        landed(speed: "number"),
        /// It ran into something.
        touch(other: "Node"),
        /// It is where `walker:go` sent it.
        arrived(),
        /// It fell off the world.
        fell()
    ];

    /// A place that notices who comes in and goes out: a coin, a door, a finish line.
    Zone in Physics, godot "Area3D", props [SHAPE, props! {
        /// Only notices things of this group. Empty notices all.
        only: Sort::Text => "",
        /// Notices walls and floors too. For arrows and shots, which are zones that fly.
        walls: Sort::Flag => false,
    }], signals [
        /// Something came in.
        enter(other: "Node"),
        /// Something went out.
        leave(other: "Node")
    ];

    /// A world of cells, painted with tiles: levels from the side, houses, whole block worlds.
    Grid in Physics, godot "GridMap / TileMapLayer", props [props! {
        /// The set of tiles it is laid with. Empty is the set every project has.
        tiles: Sort::Of(Shelf::Tiles) => "",
        /// How large one cell is, in metres.
        cell: Sort::Number(0.1, 16.0, 0.1) => 1.0,
        /// What is laid. Paint it in the view.
        cells: Sort::Cells => Vec::<crate::value::Cell>::new(),
        /// Is only seen: nobody bumps into it. For what lies behind or in front.
        ghost: Sort::Flag => false,
        /// Light falls into it from above, and shines from tiles that cast it, but not through what is dense: caves
        /// are dark. For worlds of blocks; these may be very large, too. Tiles can be seen through here, and be crossed pictures.
        lit: Sort::Flag => false,
        /// When it is `lit`: what is further away than this is not drawn, in metres. 0 draws all of it.
        far: Sort::Number(0.0, 2000.0, 1.0) => 0.0,
        /// What its colors are multiplied by. Darker is farther away.
        color: Sort::Color => "white",
    }], signals [];

    /// Holds two bodies together, and may be a motor.
    Joint in Physics, godot "HingeJoint3D, ...", props [props! {
        /// How they are held: turning like a wheel, swinging any way, on a spring, sliding, on a rope, or stiff.
        how: Sort::Pick(&["hinge", "ball", "spring", "slide", "rope", "stiff"]) => "hinge",
        /// The first body. Empty is the node this one hangs under.
        a: Sort::Node => "",
        /// The second body. Empty is the world itself.
        b: Sort::Node => "",
        /// The direction of the axle, or the way it slides.
        axis: Sort::Vec => [0.0, 0.0, 1.0],
        /// How far apart, for a spring or a rope, in metres.
        length: Sort::Number(0.0, 100.0, 0.1) => 1.0,
        /// How strong the spring or the motor is.
        power: Sort::Number(0.0, 10000.0, 1.0) => 200.0,
        /// How fast the motor turns or slides. 0 with no power turns freely.
        motor: Sort::Number(-100.0, 100.0, 0.1) => 0.0,
    }], signals [];

    /// A jointed robot that runs, jumps and falls by itself when it stands in a walker. Wears its player's color.
    Robot in Play, godot "", props [props! {
        /// Its color. White is the color of its player.
        color: Sort::Color => "white",
        /// What it does. `auto` follows what its walker does.
        pose: Sort::Pick(&["auto", "wave", "fall", "slide", "sit"]) => "auto",
        /// The face on its screen.
        face: Sort::Number(0.0, 7.0, 1.0) => 0.0,
    }], signals [];

    /// Where players come in. Each gets the scene, on a place of their own beside the others.
    /// Who stands here while you build is only shown: change them in that scene.
    Start in Play, godot "MultiplayerSpawner", props [props! {
        /// What a player is: a scene, usually with a `Walker` on top.
        scene: Sort::Of(Shelf::Scenes) => "",
        /// How far apart they stand, in metres.
        apart: Sort::Number(0.0, 20.0, 0.1) => 1.2,
        /// Only for players of this team. 0 is for all.
        team: Sort::Number(0.0, 8.0, 1.0) => 0.0,
    }], signals [];

    /// Puts a scene in, again and again: enemies, meteors, customers.
    Spawner in Play, godot "", props [props! {
        /// Which scene.
        scene: Sort::Of(Shelf::Scenes) => "",
        /// Seconds between two.
        every: Sort::Number(0.05, 600.0, 0.05) => 3.0,
        /// How many there may be at once.
        most: Sort::Number(1.0, 500.0, 1.0) => 5.0,
        /// How many altogether. 0 never ends.
        total: Sort::Number(0.0, 10000.0, 1.0) => 0.0,
        /// How far from here they may appear, in metres.
        spread: Sort::Number(0.0, 200.0, 0.1) => 0.0,
        /// Whether it works.
        on: Sort::Flag => true,
    }], signals [
        /// It has put one in.
        spawned(node: "Node"),
        /// The last one is in, and gone.
        empty()
    ];

    /// The eye. One that stands in a player's scene is that player's own.
    Camera in Play, godot "Camera3D + SpringArm3D", props [props! {
        /// How it looks: from where it stands; after somebody; from behind, turned by hand;
        /// out of their eyes; from the side; from above. What stands in the camera is seen by those
        /// who look out of their eyes too: a gun, a torch.
        view: Sort::Pick(&["still", "follow", "behind", "eyes", "side", "above"]) => "still",
        /// Whom it looks after. Empty is the player, or all players together.
        after: Sort::Node => "",
        /// How far away, in metres.
        far: Sort::Number(0.0, 200.0, 0.1) => 7.0,
        /// How far above their feet it looks, in metres.
        lift: Sort::Number(-20.0, 50.0, 0.05) => 1.4,
        /// How much is seen from side to side, in degrees.
        wide: Sort::Number(20.0, 130.0, 1.0) => 80.0,
        /// Nothing gets smaller with distance, as on a drawing. Good from the side and above.
        flat: Sort::Flag => false,
        /// How softly it comes after. 0 is stuck to them.
        soft: Sort::Number(0.0, 2.0, 0.02) => 0.12,
        /// How far it looks ahead of someone who runs, in metres.
        ahead: Sort::Number(0.0, 20.0, 0.1) => 0.0,
        /// What stands between it and whom it looks after turns see-through: trees, posts, roofs.
        /// Walls that can be walked into still push it nearer from behind.
        through: Sort::Flag => true,
        /// The mouse is a pointer while one plays, for games of building and choosing: `player:over` says
        /// what it points at, and buttons and quick `Slots` on the screen can be clicked without a menu.
        points: Sort::Flag => false,
        /// Used now. The first that is on is taken.
        on: Sort::Flag => true,
    }], signals [];

    /// Counts down, and says when it is over.
    Timer in Play, godot "Timer", props [props! {
        /// How long, in seconds.
        seconds: Sort::Number(0.01, 3600.0, 0.05) => 1.0,
        /// Starts again when it is over.
        again: Sort::Flag => true,
        /// Whether it runs.
        on: Sort::Flag => true,
    }], signals [
        /// The time is over.
        done()
    ];

    /// Words on the screen.
    Label in Screen, godot "Label", props [HANG, props! {
        /// What they say. `{score}` shows the variable `score` of this node, or of one it stands in;
        /// `[jump]` shows the key or the pad button that is `jump` for whoever reads it.
        text: Sort::Text => "SCORE {score}",
        /// How tall they are.
        tall: Sort::Number(8.0, 200.0, 1.0) => 26.0,
        /// Their color.
        color: Sort::Color => "white",
        /// The heavy, leaning letters.
        loud: Sort::Flag => false,
        /// How much they cover.
        cover: Sort::Number(0.0, 1.0, 0.05) => 1.0,
    }], signals [];

    /// A bar that is more or less full: health, fuel, time.
    Bar in Screen, godot "ProgressBar", props [HANG, props! {
        /// Which variable of this node, or of one it stands in, it shows. Empty shows `full`.
        shows: Sort::Text => "",
        /// How full it is, from 0 to `most`.
        full: Sort::Number(0.0, 1000000.0, 0.1) => 1.0,
        /// When it is full.
        most: Sort::Number(0.001, 1000000.0, 0.1) => 1.0,
        /// How long and how high.
        measure: Sort::Vec => [220.0, 14.0, 0.0],
        /// Its color.
        color: Sort::Color => "lime",
    }], signals [];

    /// A plain plate behind other things on the screen.
    Panel in Screen, godot "Panel", props [HANG, props! {
        /// How wide and how high.
        measure: Sort::Vec => [260.0, 80.0, 0.0],
        /// Its color.
        color: Sort::Color => "#0a0e18",
        /// How much it covers.
        cover: Sort::Number(0.0, 1.0, 0.05) => 0.7,
        /// How round its corners are.
        round: Sort::Number(0.0, 100.0, 1.0) => 10.0,
    }], signals [];

    /// A sprite on the screen.
    Picture in Screen, godot "TextureRect", props [HANG, props! {
        /// Which sprite.
        sprite: Sort::Of(Shelf::Sprites) => "",
        /// The movement it makes. Empty shows the first picture.
        clip: Sort::Text => "",
        /// How large each of its pixels is.
        scale: Sort::Number(1.0, 40.0, 1.0) => 4.0,
        /// How often it is shown side by side, as for lives. A variable's name works as well.
        times: Sort::Text => "1",
    }], signals [];

    /// Things to choose from, with a controller, the keys or the mouse. Everybody waits while it is open.
    Choices in Screen, godot "VBoxContainer of Buttons", props [HANG, props! {
        /// What there is to choose, parted by `|`.
        items: Sort::Text => "YES | NO",
        /// What is written above.
        title: Sort::Text => "",
        /// Words between the title and the choices, as long as you like.
        words: Sort::Text => "",
        /// Whether it is on the screen.
        open: Sort::Flag => true,
        /// Its color.
        color: Sort::Color => "gold",
    }], signals [
        /// Somebody chose: which one, counted from 1, its words, and who.
        choose(index: "number", item: "string", player: "Player")
    ];

    /// Puts what is in it side by side, under each other or in rows, so that nothing has to be placed by hand.
    Stack in Screen, godot "VBoxContainer / HBoxContainer / GridContainer", props [HANG, PILE], signals [];

    /// A page with buttons and more in it, for a controller, the keys or the mouse: a main menu, a
    /// shop, settings. Set `open` and it comes up.
    Menu in Screen, godot "CanvasLayer with Controls", props [HANG, PILE, props! {
        /// Whether it is on the screen.
        open: Sort::Flag => true,
        /// Who stands still while it is open: everybody, the player who has it open, or nobody.
        stops: Sort::Pick(&["everybody", "me", "nobody"]) => "everybody",
        /// The button of the game that brings it up, by its name in GAME: a bag, a map. Empty: none.
        key: Sort::Text => "",
        /// It goes away when BACK is pressed.
        back: Sort::Flag => true,
        /// How dark all behind it gets.
        dim: Sort::Number(0.0, 1.0, 0.05) => 0.45,
    }], signals [
        /// Somebody left it with BACK.
        closed(player: "Player")
    ];

    /// Something to press in a `Menu`.
    Button in Screen, godot "Button", props [HANG, FACE, props! {
        /// What is written on it. `{gold}` shows a variable, as in a Label.
        text: Sort::Text => "PLAY",
        /// A sprite in front of the words.
        sprite: Sort::Of(Shelf::Sprites) => "",
        /// How wide and how high at least.
        measure: Sort::Vec => [220.0, 44.0, 0.0],
        /// Whether it can be pressed. If not it is faint.
        on: Sort::Flag => true,
        /// What it does by itself, without a script: goes to another scene, begins this one anew,
        /// opens another menu, or shuts the one it is in.
        does: Sort::Pick(&["only tells", "go", "again", "open", "shut"]) => "only tells",
        /// With `go`: which scene.
        scene: Sort::Of(Shelf::Scenes) => "",
        /// With `open`: which menu. The one it is in stays behind it.
        menu: Sort::Node => "",
    }], signals [
        /// Somebody pressed it.
        press(player: "Player")
    ];

    /// On or off, in a `Menu`.
    Switch in Screen, godot "CheckButton", props [HANG, FACE, props! {
        /// What is written beside it.
        text: Sort::Text => "SOUND",
        /// Whether it is on.
        on: Sort::Flag => true,
        /// How wide and how high at least.
        measure: Sort::Vec => [220.0, 40.0, 0.0],
    }], signals [
        /// Somebody switched it.
        change(on: "boolean", player: "Player")
    ];

    /// A number to be pulled up and down, in a `Menu`.
    Slider in Screen, godot "HSlider", props [HANG, FACE, props! {
        /// What is written above it.
        text: Sort::Text => "VOLUME",
        /// The number.
        value: Sort::Number(-1000000.0, 1000000.0, 0.1) => 5.0,
        /// The lowest it goes.
        low: Sort::Number(-1000000.0, 1000000.0, 0.1) => 0.0,
        /// The highest.
        high: Sort::Number(-1000000.0, 1000000.0, 0.1) => 10.0,
        /// How far it goes at once.
        step: Sort::Number(0.001, 1000000.0, 0.1) => 1.0,
        /// How wide and how high.
        measure: Sort::Vec => [220.0, 48.0, 0.0],
    }], signals [
        /// Somebody pulled it.
        change(value: "number", player: "Player")
    ];

    /// A line to write into, in a `Menu`. With a controller up and down go through the letters.
    Field in Screen, godot "LineEdit", props [HANG, FACE, props! {
        /// What stands in it while it is empty.
        text: Sort::Text => "YOUR NAME",
        /// What was written.
        value: Sort::Text => "",
        /// How many letters it takes.
        most: Sort::Number(1.0, 60.0, 1.0) => 12.0,
        /// How wide and how high.
        measure: Sort::Vec => [260.0, 44.0, 0.0],
    }], signals [
        /// Somebody has written something and is done.
        change(value: "string", player: "Player")
    ];

    /// Pages behind each other, in a `Menu`: the first tab shows the first thing in it, the second the second.
    Tabs in Screen, godot "TabContainer", props [HANG, FACE, props! {
        /// What is written on them, parted by `|`.
        items: Sort::Text => "ITEMS | MAP | QUESTS",
        /// Which is open, counted from 1.
        at: Sort::Number(1.0, 20.0, 1.0) => 1.0,
        /// How wide and how high each tab is.
        measure: Sort::Vec => [120.0, 36.0, 0.0],
    }], signals [
        /// Somebody opened another.
        choose(index: "number", item: "string", player: "Player")
    ];

    /// Rows of places with things in them: a bag, a hotbar, a shop. In a `Menu` they can be chosen.
    Slots in Screen, godot "GridContainer of TextureButtons", props [HANG, FACE, props! {
        /// What is in them, parted by `|`: names of sprites, with how many. `sword | potion*3 | | key`. With a minus in front it is faint. `{bag}` shows a variable.
        items: Sort::Text => "",
        /// How many places there are.
        many: Sort::Number(1.0, 100.0, 1.0) => 8.0,
        /// How many stand side by side.
        columns: Sort::Number(1.0, 20.0, 1.0) => 4.0,
        /// How large each is.
        large: Sort::Number(16.0, 200.0, 1.0) => 56.0,
        /// How far they are from each other.
        gap: Sort::Number(0.0, 60.0, 1.0) => 6.0,
        /// The place that is lit, counted from 1; 0 for none. For a hotbar.
        at: Sort::Number(0.0, 100.0, 1.0) => 0.0,
        /// Not in a `Menu`: while one plays, `at` is moved with the number keys, the wheel and the
        /// shoulder buttons of a controller. `choose` tells of it.
        quick: Sort::Flag => false,
    }], signals [
        /// Somebody chose one: which place, what is in it, and who.
        choose(index: "number", item: "string", player: "Player"),
        /// The light went to a place in a `Menu`: which, what is in it, and whose it is. For words about it.
        look(index: "number", item: "string", player: "Player")
    ];

    /// A ring that is more or less full: a clock, a charge, what is left until it can be used again.
    Dial in Screen, godot "TextureProgressBar (radial)", props [HANG, props! {
        /// Which variable of this node, or of one it stands in, it shows. Empty shows `full`.
        shows: Sort::Text => "",
        /// How full it is, from 0 to `most`.
        full: Sort::Number(0.0, 1000000.0, 0.1) => 1.0,
        /// When it is full.
        most: Sort::Number(0.001, 1000000.0, 0.1) => 1.0,
        /// How large it is from side to side.
        large: Sort::Number(16.0, 600.0, 1.0) => 80.0,
        /// How thick the ring is.
        thick: Sort::Number(1.0, 100.0, 1.0) => 12.0,
        /// Its color.
        color: Sort::Color => "cyan",
        /// A sprite in the middle.
        sprite: Sort::Of(Shelf::Sprites) => "",
    }], signals [];

    /// A small map from above, with a dot for everything of some groups. The player is in the middle.
    Radar in Screen, godot "SubViewport minimap", props [HANG, props! {
        /// What is shown: a group and its color, parted by `|`. `enemy red | coin gold`.
        groups: Sort::Text => "enemy red | coin gold",
        /// How far it sees, in metres.
        reach: Sort::Number(1.0, 1000.0, 1.0) => 30.0,
        /// How wide and how high.
        measure: Sort::Vec => [150.0, 150.0, 0.0],
        /// How round its corners are.
        round: Sort::Number(0.0, 300.0, 1.0) => 75.0,
        /// It turns with the player: ahead is up.
        turns: Sort::Flag => true,
        /// Its color.
        color: Sort::Color => "#0e1a22",
        /// How much it covers.
        cover: Sort::Number(0.0, 1.0, 0.05) => 0.75,
    }], signals [];
}

impl Kind {
    /// By its name.
    pub fn named(name: &str) -> Option<Kind> {
        Kind::ALL.iter().copied().find(|k| k.facts().name == name)
    }
    /// All its properties.
    pub fn props(self) -> impl Iterator<Item = &'static Prop> {
        self.facts().props.iter().flat_map(|s| s.iter())
    }
    /// One of them.
    pub fn prop(self, name: &str) -> Option<&'static Prop> {
        self.props().find(|p| p.name == name)
    }
    /// What a property is unless somebody changes it, without making it anew each time.
    pub fn usual(self, name: &str) -> &'static Value {
        static ALL: OnceLock<Vec<Vec<(&'static str, Value)>>> = OnceLock::new();
        static NONE: Value = Value::Number(0.0);
        let all = ALL.get_or_init(|| Kind::ALL.iter().map(|k| k.props().map(|p| (p.name, p.usual())).collect()).collect());
        all[self as usize].iter().find(|p| p.0 == name).map_or(&NONE, |p| &p.1)
    }
    /// Lies flat on the screen and has no place in the world.
    pub fn flat(self) -> bool {
        self.facts().group == Group::Screen
    }
    /// Something a hand does something with, in a `Menu`.
    pub fn handled(self) -> bool {
        matches!(self, Kind::Button | Kind::Switch | Kind::Slider | Kind::Field | Kind::Tabs | Kind::Slots)
    }
    /// Says itself where what is in it stands on the screen.
    pub fn piles(self) -> bool {
        matches!(self, Kind::Stack | Kind::Menu | Kind::Tabs)
    }
    /// Has a `shape` others bump into.
    pub fn solid(self) -> bool {
        matches!(self, Kind::Solid | Kind::Mover | Kind::Body)
    }
}

impl Prop {
    /// What it is unless somebody changes it, as the property holds it.
    pub fn usual(&self) -> Value {
        (self.usual)().fit(self.sort).unwrap_or(Value::Number(0.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_is_explained_and_starts_out_right() {
        for kind in Kind::ALL {
            let f = kind.facts();
            assert!(f.about.len() > 10 && Kind::named(f.name) == Some(*kind), "{}", f.name);
            let mut seen = std::collections::HashSet::new();
            for p in kind.props() {
                assert!(seen.insert(p.name), "{}.{} twice", f.name, p.name);
                assert!(p.about.len() > 5, "{}.{}", f.name, p.name);
                assert!((p.usual)().fit(p.sort).is_some(), "{}.{} starts out as something it cannot be", f.name, p.name);
            }
        }
    }
}
