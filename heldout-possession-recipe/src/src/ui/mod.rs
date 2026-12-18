//! Status bar, messages, automap, menus, intermission, finale, screen melt (chapter 10).
//! Logic and drawing into the 320x200 `Screen`; no SDL here.
pub mod stbar;
pub mod hud;
pub mod automap;
pub mod menu;
pub mod intermission;
pub mod finale;
pub mod display;
pub mod font;

use crate::event::Event;
use crate::game::*;

/// Who gets a report (chapter 01 §2.2). Returns true if a UI part kept it; otherwise the
/// platform passes it to the player's controls.
pub fn responder(g: &mut Game, f: &mut display::Frontend, ev: &Event) -> bool {
    if menu::responder(g, f, ev) { return true; }
    if g.gamestate == GameState::Level {
        if let Event::KeyDown(sc, _) = *ev {
            if sc as i32 == f.settings.key_spy && (g.deathmatch == 0 || g.singledemo) {
                loop {
                    g.displayplayer = (g.displayplayer + 1) % 4;
                    if g.playeringame[g.displayplayer] || g.displayplayer == g.consoleplayer { break; }
                }
                return true;
            }
        }
    }
    // title loop
    if (g.demoplayback || g.gamestate == GameState::DemoScreen) && g.gameaction == GameAction::Nothing && !g.singledemo {
        let open = match *ev { Event::KeyDown(..) => true, Event::Mouse(b, _, _) | Event::Joystick(b, _, _) => b != 0, _ => false };
        if open { menu::start_control_panel(g, f); return true; }
        return false_dropped();
    }
    if g.gamestate == GameState::Level {
        if hud::responder(g, f, ev) { return true; }
        if let Event::KeyDown(_, ch) = *ev { if ch != 0 { g.cheat_responder(ch); } }
        if automap::responder(g, f, ev) { return true; }
    }
    if g.gamestate == GameState::Finale && finale::responder(g, ev) { return true; }
    false
}

/// Reports during the title loop that don't open the menu are dropped (never reach the controls).
fn false_dropped() -> bool { true }
