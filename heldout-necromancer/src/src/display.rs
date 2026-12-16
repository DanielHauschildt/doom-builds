//! D_Display: composes one frame (spec ch01 §4.4, ch09 §13-§15, ch10 §10.0).
use crate::game::*;
use crate::level::ML_MAPPED;

#[derive(Default)]
pub struct Display {
    viewactivestate: bool,
    menuactivestate: bool,
    inhelpstate: bool,
    pub inhelpscreens: bool,
    fullscreen: bool,
    oldgamestate: Option<Gs>,
    borderdrawcount: i32,
}

impl Game {
    /// Draws the current state into screen 0. Returns true when the frame starts a melt; the
    /// old screen is then in screen 2 and the melt's start columns are returned in `melt`.
    pub fn display(&mut self) -> Option<Vec<i32>> {
        let mut redrawsbar = false;
        if self.r.setsizeneeded {
            self.r.execute_set_view_size();
            self.disp.oldgamestate = None;
            self.disp.borderdrawcount = 3;
        }
        let level = self.gamestate == Gs::Level;
        let wipe = self.wipegamestate != Some(self.gamestate);
        if wipe {
            let (a, b) = self.vid.screens.split_at_mut(2);
            b[0].copy_from_slice(&a[0]);
        }
        if level && self.gametic != 0 {
            self.hu_erase();
        }
        match self.gamestate {
            Gs::Level => {
                if self.gametic != 0 {
                    if self.am.active {
                        self.am_drawer();
                    }
                    let full = self.r.viewheight == 200;
                    redrawsbar |= wipe || (!full && self.disp.fullscreen);
                    redrawsbar |= self.disp.inhelpstate && !self.disp.inhelpscreens;
                    self.st_drawer(full, redrawsbar);
                    self.disp.fullscreen = full;
                }
            }
            Gs::Intermission => self.wi_drawer(),
            Gs::Finale => self.f_drawer(),
            Gs::DemoScreen => {
                let n = self.pagename;
                self.vid.patch(&self.wad, n, 0, 0, 0);
            }
        }
        if level && !self.am.active && self.gametic != 0 {
            let mut r = std::mem::take(&mut self.r);
            let mut scr = std::mem::take(&mut self.vid.screens[0]);
            r.render_player_view(self, &mut scr, self.displayplayer);
            for &l in &r.mapped {
                self.lv.lines[l].flags |= ML_MAPPED;
            }
            self.vid.screens[0] = scr;
            self.r = r;
        }
        if level && self.gametic != 0 {
            self.hu_drawer();
        }
        if !level && self.disp.oldgamestate != Some(self.gamestate) {
            self.vid.palette = 0;
        }
        if level && self.disp.oldgamestate != Some(Gs::Level) {
            self.disp.viewactivestate = false;
            self.fill_back_screen();
        }
        if level && !self.am.active && self.r.scaledviewwidth != 320 {
            if self.menu.active || self.disp.menuactivestate || !self.disp.viewactivestate {
                self.disp.borderdrawcount = 3;
            }
            if self.disp.borderdrawcount != 0 {
                self.draw_view_border();
                self.disp.borderdrawcount -= 1;
            }
        }
        self.disp.menuactivestate = self.menu.active;
        self.disp.viewactivestate = self.viewactive;
        self.disp.inhelpstate = self.disp.inhelpscreens;
        self.disp.oldgamestate = Some(self.gamestate);
        self.wipegamestate = Some(self.gamestate);
        if self.paused {
            let y = if self.am.active { 4 } else { self.r.viewwindowy + 4 };
            let x = self.r.viewwindowx + (self.r.scaledviewwidth - 68) / 2;
            self.vid.patch(&self.wad, "M_PAUSE", 0, x, y);
        }
        if !wipe {
            self.m_drawer();
            return None;
        }
        // wipe_initMelt: 320 random numbers even though only 160 columns are used
        let mut y = vec![0i32; 320];
        y[0] = -(self.m_random() % 16);
        for i in 1..320 {
            let r = self.m_random() % 3 - 1;
            y[i] = (y[i - 1] + r).min(0);
            if y[i] == -16 {
                y[i] = -15;
            }
        }
        self.m_drawer();
        Some(y)
    }

    /// R_FillBackScreen
    pub fn fill_back_screen(&mut self) {
        let (vw, vh) = (self.r.scaledviewwidth, self.r.viewheight);
        if vw == 320 {
            return;
        }
        let (x0, y0) = (self.r.viewwindowx, self.r.viewwindowy);
        let flat = if self.commercial() { "GRNROCK" } else { "FLOOR7_2" };
        self.vid.tile(&self.wad, flat, 1, 168);
        let mut p = |n, x, y| self.vid.patch(&self.wad, n, 1, x, y);
        for x in (0..vw).step_by(8) {
            p("BRDR_T", x0 + x, y0 - 8);
        }
        for x in (0..vw).step_by(8) {
            p("BRDR_B", x0 + x, y0 + vh);
        }
        for y in (0..vh).step_by(8) {
            p("BRDR_L", x0 - 8, y0 + y);
        }
        for y in (0..vh).step_by(8) {
            p("BRDR_R", x0 + vw, y0 + y);
        }
        p("BRDR_TL", x0 - 8, y0 - 8);
        p("BRDR_TR", x0 + vw, y0 - 8);
        p("BRDR_BL", x0 - 8, y0 + vh);
        p("BRDR_BR", x0 + vw, y0 + vh);
    }

    /// R_DrawViewBorder
    fn draw_view_border(&mut self) {
        let vh = self.r.viewheight;
        let top = (168 - vh) / 2;
        let side = (320 - self.r.scaledviewwidth) / 2;
        self.vid.erase(0, top * 320 + side);
        self.vid.erase((vh + top) * 320 - side, top * 320 + side);
        let mut ofs = top * 320 + 320 - side;
        for _ in 1..vh {
            self.vid.erase(ofs, 2 * side);
            ofs += 320;
        }
    }
}

/// One step of wipe_doMelt on 160 column pairs; returns true when finished.
pub fn melt_step(y: &mut [i32], start: &[u8], end: &[u8], out: &mut [u8]) -> bool {
    let mut done = true;
    for (i, y) in y[..160].iter_mut().enumerate() {
        if *y < 0 {
            *y += 1;
            done = false;
        } else if *y < 200 {
            let dy = if *y < 16 { *y + 1 } else { 8 };
            *y = (*y + dy).min(200);
            done = false;
        }
        let edge = (*y).max(0) as usize;
        for r in 0..200 {
            let o = r * 320 + 2 * i;
            let (s, q) = if r < edge { (end, o) } else { (start, o - edge * 320) };
            out[o..o + 2].copy_from_slice(&s[q..q + 2]);
        }
    }
    done
}

impl Game {
    /// Forces the border background to be redrawn (after loading a game).
    pub fn disp_reset(&mut self) {
        if !self.opts.nodraw {
            self.r.execute_set_view_size();
            self.fill_back_screen();
            self.disp.borderdrawcount = 3;
            self.st.firsttime = true;
        }
    }
}
