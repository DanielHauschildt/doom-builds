//! The engine "Gloam": game, drawing and sound mixing, without any window system.
pub mod data;
pub mod config;
pub mod dehacked;
pub mod fixed;
pub mod game;
pub mod render;
pub mod png;
pub mod res;
pub mod savegame;
pub mod sound;
pub mod startup;
pub mod ui;
pub mod views;
pub mod wad;

use std::sync::Mutex;

/// Called on a fatal error, for example to write a recording that is being made.
pub static FATAL_HOOK: Mutex<Option<Box<dyn Fn() + Send>>> = Mutex::new(None);

pub fn fatal(s: &str) -> ! {
    if let Ok(h) = FATAL_HOOK.lock() {
        if let Some(f) = h.as_ref() {
            f();
        }
    }
    eprintln!("{}", s);
    std::process::exit(1);
}
