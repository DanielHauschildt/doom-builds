// Saved games (chapter 12 §4-6).
use crate::defs::GameAction;
use crate::game::G;

pub fn do_load_game(g: &mut G) {
    g.gameaction = GameAction::Nothing;
}
pub fn do_save_game(g: &mut G) {
    g.gameaction = GameAction::Nothing;
}
