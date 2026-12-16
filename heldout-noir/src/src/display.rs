//! D_Display: composes one frame (spec 01 §4.4, 09 §13-15, 10 "Per frame").
use crate::game::*;
use crate::menu::Menu;
use crate::render::Render;
use crate::video::*;

pub struct Display {
    pub v: Video,
    pub r: Render,
    oldgamestate: Option<GameState>,
    viewactivestate: bool,
    menuactivestate: bool,
    fullscreen: bool,
    inhelp: bool,
    borderdrawcount: i32,
}

impl Display {
    pub fn new(g: &Game, blocks: i32, detail: i32) -> Display {
        Display {
            v: Video::new(), r: Render::new(g, blocks, detail), oldgamestate: None, viewactivestate: false,
            menuactivestate: false, fullscreen: false, inhelp: false, borderdrawcount: 0,
        }
    }

    /// Draws a frame. Returns true if a melt was started (its M_Random draws are done; the caller
    /// either steps it or calls `wipe_finish`).
    pub fn draw(&mut self, g: &mut Game, menu: Option<&Menu>) -> bool {
        let Display { v, r, .. } = self;
        if r.setsizeneeded {
            r.execute_set_view_size();
            self.oldgamestate = None;
            self.borderdrawcount = 3;
        }
        let wipe = g.wipegamestate != Some(g.gamestate);
        if wipe {
            v.wipe_start();
        }
        let level = g.gamestate == GameState::Level && g.gametic != 0;
        match g.gamestate {
            GameState::Level if level => {
                g.hu_erase(v, r);
                if g.automapactive {
                    g.am_drawer(v);
                }
                let inhelp = menu.is_some_and(|m| m.in_help(g));
                let full = r.viewheight == 200;
                let redraw = wipe || (!full && self.fullscreen) || (self.inhelp && !inhelp);
                self.inhelp = inhelp;
                g.st_drawer(v, full, redraw);
                self.fullscreen = full;
            }
            GameState::Level => {}
            GameState::Intermission => g.wi_drawer(v),
            GameState::Finale => g.f_drawer(v, r),
            GameState::DemoScreen => v.named(g, 0, 0, 0, g.pagename),
        }
        if level {
            if !g.automapactive {
                r.render_player_view(g, g.displayplayer, &mut v.screens[0]);
                for &l in &r.mapped {
                    g.lines[l].flags |= ML_MAPPED;
                }
            }
            g.hu_drawer(v);
        }
        let inlevel = g.gamestate == GameState::Level;
        if !inlevel && self.oldgamestate != Some(g.gamestate) {
            v.palnum = 0;
        }
        if inlevel && self.oldgamestate != Some(GameState::Level) {
            self.viewactivestate = false;
            r.fill_back_screen(g, v);
        }
        if inlevel && !g.automapactive && r.scaledviewwidth != 320 {
            if g.menuactive || self.menuactivestate || !self.viewactivestate {
                self.borderdrawcount = 3;
            }
            if self.borderdrawcount != 0 {
                r.draw_view_border(v);
                self.borderdrawcount -= 1;
            }
        }
        self.menuactivestate = g.menuactive;
        self.viewactivestate = g.viewactive;
        self.oldgamestate = Some(g.gamestate);
        g.wipegamestate = Some(g.gamestate);
        if g.paused {
            let y = if g.automapactive { 4 } else { r.viewwindowy + 4 };
            v.named(g, r.viewwindowx + (r.scaledviewwidth - 68) / 2, y, 0, "M_PAUSE");
        }
        if let Some(m) = menu {
            m.drawer(g, v);
        }
        if wipe {
            v.wipe_begin_melt(g);
        }
        wipe
    }
}
