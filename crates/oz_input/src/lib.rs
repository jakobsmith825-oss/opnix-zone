//! `oz_input` - controllers, keyboards and mice, handled the same way in every game.
//!
//! Games ask questions about *actions*; this crate knows about devices:
//!
//! * [`bind`] - keys and mouse buttons with names, for rebinding and prompts.
//! * [`pad`] - gamepad buttons: what they are called on the pad in the player's hands
//!   (Xbox, PlayStation or Nintendo names), and a remap that any game can sit on top of.
//! * [`stick`] - deadzones and response curves.
//! * [`nav`] - menu movement from stick, D-pad and keys: one step per push, repeating when held.
//! * [`device`] - which device is in use, without flickering between two.
//! * [`actions`] - a whole action map (two keys and a pad button per action), rebindable and saved.
//! * [`rumble`] - short pulses, scaled by the player's setting.

pub mod actions;
pub mod bind;
pub mod device;
pub mod nav;
pub mod pad;
pub mod rumble;
pub mod stick;
