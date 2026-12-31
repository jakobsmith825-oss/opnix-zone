//! `gos_core` - the heart of gos-engine, the program games are made with: projects, nodes, physics,
//! scripts and co-op, without a screen. The design is in `docs/GOS_ENGINE.md`.
//!
//! * [`doc`], [`value`] - what a documented thing is, and what a property can hold.
//! * [`kinds`], [`scene`] - every kind of node, and the trees they stand in.
//! * [`assets`], [`project`] - models, sprites, sounds, songs, tiles; a whole game and its folder.
//! * [`edit`] - changes as messages: undo, and building together.
//! * [`stage`], [`stride`], [`land`], [`way`] - a game that runs, how walkers go, its ground, and
//!   finding the way over it.
//! * [`eye`] - what each player sees it from.
//! * [`api`], [`script`] - what scripts can call, and the engine that runs them.
//! * [`preview`] - what scripts build at the desk already, before anybody plays.
//! * [`debug`] - stopping a game in the middle of a line, and looking around in it.
//! * [`net`] - what goes between the host and guests.
//! * [`guide`], [`book`] - the manual: what is told, and what is listed, made from all of the above.

pub mod api;
pub mod assets;
pub mod book;
pub mod debug;
pub mod doc;
pub mod edit;
pub mod eye;
pub mod guide;
pub mod kinds;
pub mod land;
pub mod act;
pub mod model;
pub mod kit;
pub mod laid;
pub mod moves;
pub mod net;
pub mod preview;
pub mod project;
pub mod scene;
pub mod script;
pub mod stage;
pub mod stride;
pub mod value;
pub mod way;
