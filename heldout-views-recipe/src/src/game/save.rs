//! Saved games (chapter 12 §4-§6).
use super::*;

impl Game {
    pub fn do_save_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        // saving is written by crate::savegame (kept separate to keep this file small)
        crate::savegame::save(self);
    }

    pub fn do_load_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        crate::savegame::load(self);
    }
}
