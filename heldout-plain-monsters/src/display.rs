//! D_Display: composes one frame into screen 0 (spec/01 §4.4, 09 §13-15, 10 §10.0).
use crate::game::*;

#[derive(Default)]
pub struct DisplayState {
    wipegamestate: Option<GameState>,
    oldgamestate: Option<GameState>,
    menuactive: bool,
    viewactive: bool,
    inhelp: bool,
    fullscreen: bool,
    borderdrawcount: i32,
    /// melt column offsets of the last wipe
    pub melt: Vec<i32>,
}

impl Game {
    /// Draws a frame. Returns true if a screen melt from `screens[2]` to it is due.
    pub fn d_display(&mut self) -> bool {
        let level = self.gamestate == GameState::Level;
        let mut d = std::mem::take(&mut self.disp);
        if self.r.setsizeneeded {
            self.r.execute_set_view_size();
            d.oldgamestate = None;
            d.borderdrawcount = 3;
        }
        // Before the first frame the "previous" state counts as the demo screen.
        let wipe = self.gamestate != d.wipegamestate.unwrap_or(GameState::DemoScreen) || self.wipe_pending;
        self.wipe_pending = false;
        if wipe {
            let [a, _, b, ..] = &mut self.r.screens;
            b.copy_from_slice(a);
        }
        match self.gamestate {
            GameState::Level => {
                self.hu_erase();
                if self.automapactive {
                    self.am_drawer();
                }
                let full = self.r.viewheight == 200;
                let redraw = wipe || (!full && d.fullscreen) || (d.inhelp && !self.menu.inhelp);
                self.st_drawer(full, redraw);
                d.fullscreen = full;
            }
            GameState::Intermission => self.wi_drawer(),
            GameState::Finale => self.f_drawer(),
            GameState::DemoScreen => self.draw(0, 0, self.pagename),
        }
        if level {
            if !self.automapactive {
                self.r_render_view();
            }
            self.hu_drawer();
        }
        let changed = Some(self.gamestate) != d.oldgamestate;
        if changed && !level {
            self.r.palette = 0;
        }
        if changed && level {
            d.viewactive = false;
            self.fill_back_screen();
        }
        if level && !self.automapactive && self.r.scaledviewwidth != 320 {
            if self.menu.active || d.menuactive || !d.viewactive {
                d.borderdrawcount = 3;
            }
            if d.borderdrawcount > 0 {
                self.r.draw_view_border();
                d.borderdrawcount -= 1;
            }
        }
        d.menuactive = self.menu.active;
        d.viewactive = self.viewactive;
        d.inhelp = self.menu.inhelp;
        d.oldgamestate = Some(self.gamestate);
        d.wipegamestate = Some(self.gamestate);
        if self.paused {
            let y = if self.automapactive { 4 } else { self.r.viewwindowy + 4 };
            self.draw(self.r.viewwindowx + (self.r.scaledviewwidth - 68) / 2, y, "M_PAUSE");
        }
        self.m_drawer();
        if wipe {
            // wipe_initMelt: always 320 M_Random calls
            d.melt.clear();
            d.melt.push(-(self.m_random() % 16));
            for i in 1..320 {
                let r = self.m_random() % 3 - 1;
                d.melt.push((d.melt[i - 1] + r).clamp(-15, 0));
            }
        }
        self.disp = d;
        wipe
    }
    /// R_FillBackScreen
    pub fn fill_back_screen(&mut self) {
        let (w, h) = (self.r.scaledviewwidth, self.r.viewheight);
        if w == 320 {
            return;
        }
        let (wx, wy) = (self.r.viewwindowx, self.r.viewwindowy);
        let flat = self.wad.lump(if self.commercial() { "GRNROCK" } else { "FLOOR7_2" });
        for (i, p) in self.r.screens[1][..320 * 168].iter_mut().enumerate() {
            *p = flat[(i / 320 & 63) * 64 + (i % 320 & 63)];
        }
        let mut put = |x, y, n: &str| self.r.draw_patch(x, y, 1, self.wad.lump(n), false);
        for x in (0..w).step_by(8) {
            put(wx + x, wy - 8, "BRDR_T");
        }
        for x in (0..w).step_by(8) {
            put(wx + x, wy + h, "BRDR_B");
        }
        for y in (0..h).step_by(8) {
            put(wx - 8, wy + y, "BRDR_L");
        }
        for y in (0..h).step_by(8) {
            put(wx + w, wy + y, "BRDR_R");
        }
        put(wx - 8, wy - 8, "BRDR_TL");
        put(wx + w, wy - 8, "BRDR_TR");
        put(wx - 8, wy + h, "BRDR_BL");
        put(wx + w, wy + h, "BRDR_BR");
    }
}

/// One tic of wipe_doMelt on `scr`; returns true when finished.
pub fn melt_step(y: &mut [i32], start: &[u8], end: &[u8], scr: &mut [u8]) -> bool {
    let mut done = true;
    for i in 0..160 {
        if y[i] < 0 {
            y[i] += 1;
        } else if y[i] < 200 {
            let dy = (if y[i] < 16 { y[i] + 1 } else { 8 }).min(200 - y[i]);
            y[i] += dy;
        } else {
            continue;
        }
        done = false;
        let top = y[i].max(0) as usize;
        for row in 0..200 {
            let d = row * 320 + i * 2;
            let s = if row < top { &end[d..d + 2] } else { &start[d - top * 320..d - top * 320 + 2] };
            scr[d..d + 2].copy_from_slice(s);
        }
    }
    done
}
