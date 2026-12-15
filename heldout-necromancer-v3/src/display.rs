//! D_Display: composition of one frame, and the bookkeeping of the screen melt (spec 09 §13-15, 10 §10.0).
use crate::game::*;
use crate::render::Renderer;

pub struct Display {
    pub rend: Renderer, pub screenblocks: i32, pub detail: i32, pub setsizeneeded: bool, pub forcewipe: bool, pub inhelpscreens: bool,
    /// Column offsets of a melt that was just started (screens 2 and 3 hold its start and end).
    pub melt: Option<Vec<i32>>,
    wipegamestate: i32, oldgamestate: i32, viewactivestate: bool, menuactivestate: bool, inhelpstate: bool, fullscreen: bool, borderdraw: i32,
}
impl Display {
    pub fn new() -> Display {
        Display {
            rend: Renderer::new(), screenblocks: 9, detail: 0, setsizeneeded: true, forcewipe: false, inhelpscreens: false, melt: None,
            wipegamestate: GS_DEMOSCREEN, oldgamestate: -1, viewactivestate: false, menuactivestate: false, inhelpstate: false, fullscreen: false, borderdraw: 0,
        }
    }
}

impl Game {
    pub fn display(&mut self) {
        if self.disp.setsizeneeded {
            let (b, d) = (self.disp.screenblocks, self.disp.detail);
            self.disp.rend.set_view_size(b, d);
            self.disp.setsizeneeded = false;
            self.disp.oldgamestate = -1;
            self.disp.borderdraw = 3;
        }
        let wipe = self.gamestate != self.disp.wipegamestate || self.disp.forcewipe;
        self.disp.forcewipe = false;
        if wipe { self.gfx.screens[2] = self.gfx.screens[0].clone(); }
        let level = self.gamestate == GS_LEVEL && self.gametic != 0;
        if level { self.hu_erase(); }
        match self.gamestate {
            GS_LEVEL if level => {
                if self.automapactive { self.am_drawer(); }
                let full = self.disp.rend.viewheight == 200;
                let redraw = wipe || (!full && self.disp.fullscreen) || (self.disp.inhelpstate && !self.disp.inhelpscreens);
                self.st_drawer(full, redraw);
                self.disp.fullscreen = full;
            }
            GS_INTERMISSION => self.wi_drawer(),
            GS_FINALE => self.f_drawer(),
            GS_DEMOSCREEN => { let n = self.pagename.clone(); self.patch(0, 0, 0, &n); }
            _ => {}
        }
        if level && !self.automapactive {
            let mut r = std::mem::take(&mut self.disp.rend);
            r.render_player_view(self);
            self.disp.rend = r;
        }
        if level { self.hu_drawer(); }
        if self.gamestate != self.disp.oldgamestate && self.gamestate != GS_LEVEL { self.gfx.palette = 0; }
        if self.gamestate == GS_LEVEL && self.disp.oldgamestate != GS_LEVEL {
            self.disp.viewactivestate = false;
            self.fill_back_screen();
        }
        if self.gamestate == GS_LEVEL && !self.automapactive && self.disp.rend.scaledviewwidth != 320 {
            if self.menuactive || self.disp.menuactivestate || !self.disp.viewactivestate { self.disp.borderdraw = 3; }
            if self.disp.borderdraw > 0 { self.draw_view_border(); self.disp.borderdraw -= 1; }
        }
        self.disp.menuactivestate = self.menuactive;
        self.disp.viewactivestate = self.viewactive;
        self.disp.inhelpstate = self.disp.inhelpscreens;
        self.disp.oldgamestate = self.gamestate;
        self.disp.wipegamestate = self.gamestate;
        if self.paused {
            let r = &self.disp.rend;
            let (x, y) = (r.viewwindowx + (r.scaledviewwidth - 68) / 2, if self.automapactive { 4 } else { r.viewwindowy + 4 });
            self.patch(x, y, 0, "M_PAUSE");
        }
        self.m_drawer();
        if wipe {
            self.gfx.screens[3] = self.gfx.screens[0].clone();
            let mut y = vec![-(self.m_random() % 16)];
            for i in 1..320 {
                let v = y[i - 1] + self.m_random() % 3 - 1;
                y.push(if v > 0 { 0 } else if v == -16 { -15 } else { v });
            }
            self.disp.melt = Some(y);
        }
    }
    fn fill_back_screen(&mut self) {
        let (vx, vy, vw, vh) = (self.disp.rend.viewwindowx, self.disp.rend.viewwindowy, self.disp.rend.scaledviewwidth, self.disp.rend.viewheight);
        if vw == 320 { return; }
        let n = self.wad.get_num(if self.gamemode == COMMERCIAL { "GRNROCK" } else { "FLOOR7_2" });
        let flat = self.wad.data(n);
        for y in 0..168 { for x in 0..320 { self.gfx.screens[1][y * 320 + x] = flat[(y & 63) * 64 + (x & 63)]; } }
        for x in (0..vw).step_by(8) { self.patch(vx + x, vy - 8, 1, "BRDR_T"); }
        for x in (0..vw).step_by(8) { self.patch(vx + x, vy + vh, 1, "BRDR_B"); }
        for y in (0..vh).step_by(8) { self.patch(vx - 8, vy + y, 1, "BRDR_L"); }
        for y in (0..vh).step_by(8) { self.patch(vx + vw, vy + y, 1, "BRDR_R"); }
        self.patch(vx - 8, vy - 8, 1, "BRDR_TL");
        self.patch(vx + vw, vy - 8, 1, "BRDR_TR");
        self.patch(vx - 8, vy + vh, 1, "BRDR_BL");
        self.patch(vx + vw, vy + vh, 1, "BRDR_BR");
    }
    fn draw_view_border(&mut self) {
        let (vw, vh) = (self.disp.rend.scaledviewwidth as usize, self.disp.rend.viewheight as usize);
        let (top, side) = ((168 - vh) / 2, (320 - vw) / 2);
        let (a, b) = self.gfx.screens.split_at_mut(1);
        let mut erase = |o: usize, n: usize| a[0][o..o + n].copy_from_slice(&b[0][o..o + n]);
        erase(0, top * 320 + side);
        erase((vh + top) * 320 - side, top * 320 + side);
        for i in 0..vh - 1 { erase((top + i) * 320 + 320 - side, 2 * side); }
    }
    /// One wipe_doMelt step on screen 0; true when the melt is complete.
    pub fn melt_step(&mut self) -> bool {
        let Some(mut y) = self.disp.melt.take() else { return true };
        let mut done = true;
        let (dst, rest) = self.gfx.screens.split_at_mut(1);
        for i in 0..160 {
            if y[i] < 0 {
                y[i] += 1;
                done = false;
            } else if y[i] < 200 {
                let dy = (if y[i] < 16 { y[i] + 1 } else { 8 }).min(200 - y[i]);
                y[i] += dy;
                done = false;
            }
            let top = y[i].max(0) as usize;
            for r in 0..200 {
                let (s, sr) = if r < top { (&rest[2], r) } else { (&rest[1], r - top) };
                for k in 0..2 { dst[0][r * 320 + 2 * i + k] = s[sr * 320 + 2 * i + k]; }
            }
        }
        if !done { self.disp.melt = Some(y); }
        done
    }
}
