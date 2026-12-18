//! Hellgate — a Doom-compatible engine with the Possession variant.
pub mod args;
pub mod data;
pub mod fixed;
pub mod wad;
pub mod info;
pub mod gfx;
pub mod game;
pub mod sound;
pub mod audio;
pub mod ui;
pub mod input;
pub mod video;
pub mod png;
pub mod event;
pub mod render;
pub mod bot;
pub mod start;
pub mod platform;

pub const ENGINE_NAME: &str = "Hellgate";

/// A fatal error: message and exit (ends a recording first).
pub fn fatal(msg: &str) -> ! {
    start::on_fatal();
    eprintln!("{}: fatal error: {}", ENGINE_NAME, msg);
    std::process::exit(1);
}

fn main() {
    start::main();
}
