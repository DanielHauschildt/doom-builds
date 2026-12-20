//! Speedrun engine for the Freedoom game files ("Ghostrun").
mod game;
mod draw;
mod platform;
mod engine;
mod frontend;
mod autopilot;
mod shots;
mod window;

/// Fatal error (chapter 00 §5): message on stderr, exit status 1. A
/// recording that is being made is still written.
pub fn fatal(msg: &str) -> ! {
    engine::on_fatal();
    eprintln!("Error: {}", msg);
    std::process::exit(1);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    engine::run(args);
}
