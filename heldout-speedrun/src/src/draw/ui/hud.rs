//! Message line, chat line and map title (chapter 10 §2.1).
use super::Font;
use crate::draw::video::Screen;
use crate::game::Game;

/// HU_Drawer: message, chat line, and the map title with the automap open.
pub fn draw(g: &Game, font: &Font, scr: &mut Screen) {
    let hu = &g.ui.hu;
    if hu.message_on {
        font.draw_line(g, scr, 0, 0, &hu.message_line, false);
    }
    if hu.chat_on {
        font.draw_line(g, scr, 0, font.height + 1, &hu.chat_line, true);
    }
    if g.ui.am.active {
        font.draw_line(g, scr, 0, 167 - font.height, &hu.map_title, false);
    }
}
