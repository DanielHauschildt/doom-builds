//! The game rules: everything that decides the game state, without any drawing, window or sound device.
#![allow(clippy::too_many_arguments, clippy::collapsible_if, clippy::collapsible_else_if)]
pub mod am;
pub mod cheat;
pub mod deh;
pub mod demo;
pub mod enemy;
pub mod finale;
pub mod game;
pub mod hash;
pub mod hu;
pub mod inter;
pub mod level;
pub mod map;
pub mod math;
pub mod menu;
pub mod mixer;
pub mod mobj;
pub mod player;
pub mod res;
pub mod save;
pub mod settings;
pub mod sound;
pub mod spec;
pub mod st;
pub mod tables;
pub mod types;
pub mod wad;
pub mod weapon;
pub mod wi;

pub use types::*;

/// A fatal error (chapter 00 §5). It is thrown as a panic, so that the program around the game can finish
/// a recording and show the message.
pub struct Fatal(pub String);
pub fn fatal(msg: impl Into<String>) -> ! {
    std::panic::panic_any(Fatal(msg.into()))
}
