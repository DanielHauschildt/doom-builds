//! Clock and program end.
use crate::game::Game;
use std::sync::OnceLock;
use std::time::Instant;

static START: OnceLock<Instant> = OnceLock::new();

pub fn now_ms() -> u64 {
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

pub fn on_quit(g: &mut Game) { g.save_settings(); }
