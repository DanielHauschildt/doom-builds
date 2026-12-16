//! One picture (chapter 10 §0.4, §0.5, §7)
use crate::game::*;

pub struct Display {
    /// view size or detail changed
    pub resize: bool,
    /// phase of the last picture
    old: Option<Phase>,
    border: i32,
    menu_was: bool,
    view_was: bool,
    help_was: bool,
    fullscreen: bool,
    /// the picture before a melt, and the offsets of the bands
    pub melt: Option<(Vec<u8>, Vec<i32>)>,
}
impl Display {
    pub fn new() -> Display {
        Display {
            resize: true,
            old: Some(Phase::Title),
            border: 0,
            menu_was: false,
            view_was: false,
            help_was: false,
            fullscreen: false,
            melt: None,
        }
    }
}
impl Game {
    pub fn display(&mut self) {
        if self.disp.resize {
            self.disp.resize = false;
            let mut r = std::mem::take(&mut self.r);
            r.set_size(self, self.menu.blocks, self.menu.detail);
            self.r = r;
            self.disp.border = 3;
            self.disp.view_was = false;
            if self.disp.old != Some(Phase::Level) {
                // only the border depends on it
            }
        }
        let melt = std::mem::take(&mut self.wipe_level) || self.disp.old != Some(self.phase);
        let oldscr = melt.then(|| self.v.scr.clone());
        let level = self.phase == Phase::Level;
        let play = level && self.gametic != 0;
        let small = self.r.vw != 320;
        if play && !self.am.active && small {
            self.erase_texts();
        }
        match self.phase {
            Phase::Level if play => {
                if self.am.active {
                    self.am_draw();
                }
                let full = self.r.h == 200;
                let redraw = melt || (!full && self.disp.fullscreen) || (self.disp.help_was && !self.menu.help);
                self.st_draw(full, redraw);
                self.disp.fullscreen = full;
                if !self.am.active {
                    let mut r = std::mem::take(&mut self.r);
                    let scr = std::mem::take(&mut self.v.scr);
                    let (scr, seen) = r.draw_view(self, scr);
                    self.v.scr = scr;
                    self.r = r;
                    for l in seen {
                        self.l.lines[l].flags |= ML_MAPPED;
                    }
                }
                self.hu_draw();
            }
            Phase::Level => {}
            Phase::Intermission => self.wi_draw(),
            Phase::Finale => self.f_draw(),
            Phase::Title => {
                let p = self.page.clone();
                if !p.is_empty() {
                    self.draw(&p, 0, 0);
                }
            }
        }
        if self.disp.old != Some(self.phase) {
            if level {
                self.disp.view_was = false;
            } else {
                self.v.pal = 0;
            }
        }
        if level && !self.am.active && small {
            if self.menuactive || self.disp.menu_was || !self.disp.view_was {
                self.disp.border = 3;
            }
            if self.disp.border > 0 {
                self.disp.border -= 1;
                self.draw_border();
            }
        }
        self.disp.menu_was = self.menuactive;
        self.disp.view_was = self.viewactive;
        self.disp.help_was = self.menu.help;
        self.disp.old = Some(self.phase);
        if self.paused {
            let y = if self.am.active { 4 } else { self.r.wy + 4 };
            self.draw("M_PAUSE", self.r.wx + (self.r.vw - 68) / 2, y);
        }
        self.menu_draw();
        if let Some(o) = oldscr {
            // 160 bands, but 320 draws
            let mut y = vec![-(self.mrandom() % 16)];
            for i in 1..320 {
                let v = y[i - 1] + self.mrandom() % 3 - 1;
                y.push(if v > 0 {
                    0
                } else if v == -16 {
                    -15
                } else {
                    v
                });
            }
            y.truncate(160);
            self.disp.melt = Some((o, y));
        }
    }
    fn restore_rows(&mut self, y: i32, x: i32, n: i32) {
        let a = (y * 320 + x) as usize;
        let b = a + n as usize;
        self.v.scr[a..b].copy_from_slice(&self.r.border[a..b]);
    }
    fn erase_texts(&mut self) {
        let h = self.font_height() + 1;
        for y in 0..2 * h {
            if y < self.r.wy || y >= self.r.wy + self.r.h {
                self.restore_rows(y, 0, 320);
            } else {
                self.restore_rows(y, 0, self.r.wx);
                self.restore_rows(y, self.r.wx + self.r.w, self.r.wx);
            }
        }
    }
    fn draw_border(&mut self) {
        for y in 0..168 {
            if y < self.r.wy || y >= self.r.wy + self.r.h {
                self.restore_rows(y, 0, 320);
            } else {
                self.restore_rows(y, 0, self.r.wx);
                self.restore_rows(y, self.r.wx + self.r.vw, self.r.wx);
            }
        }
    }
    /// one step of the melt; false: no band moved
    pub fn melt_step(y: &mut [i32]) -> bool {
        let mut moved = false;
        for v in y {
            if *v < 200 {
                moved = true;
                *v = (*v + if *v < 0 {
                    1
                } else if *v < 16 {
                    *v + 1
                } else {
                    8
                })
                .min(200);
            }
        }
        moved
    }
    pub fn melt_picture(old: &[u8], new: &[u8], y: &[i32]) -> Vec<u8> {
        let mut s = new.to_vec();
        for r in 0..200 {
            for x in 0..320 {
                let f = y[x / 2].max(0) as usize;
                if r >= f {
                    s[r * 320 + x] = old[(r - f) * 320 + x];
                }
            }
        }
        s
    }
}
