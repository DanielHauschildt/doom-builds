//! DOOM engine written from the spec (NECROMANCER variant).
#![allow(clippy::too_many_arguments)]
mod am;
mod deh;
mod display;
mod enemy;
mod finale;
mod game;
mod gfx;
mod hash;
mod hu;
mod input;
mod inter;
mod level;
mod map;
mod math;
mod menu;
mod mobj;
mod pspr;
mod render;
mod sound;
mod spec;
mod st;
mod strings_data;
mod saveg;
#[cfg(test)]
mod tests;
mod sdl;
mod play;
mod tables;
mod user;
mod video;
mod wad;
mod wi;
mod cheat;
mod output;

mod startup;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    std::process::exit(startup::run(args));
}
