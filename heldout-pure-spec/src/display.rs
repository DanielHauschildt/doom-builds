//! Putting a picture together (spec chapter 10 section 0.4, chapter 09 sections 1, 2 and 14).
use crate::game::*;
use crate::textures::Pic;
use std::collections::HashMap;
use std::rc::Rc;


pub struct Display {
    pics: HashMap<String, Option<Rc<Pic>>>,
    /// phase of the last picture, None after a change of the view size
    oldphase: Option<Phase>,
    wipephase: Phase,
    pub inhelp: bool,
    inhelpstate: bool,
    menustate: bool,
    viewstate: bool,
    fullscreen: bool,
    borderdrawcount: i32,
    pub screenblocks: i32,
    pub detail: i32,
    pub setsize: bool,
    /// the view border for the current size
    pub border: Vec<u8>,
    /// the picture before the melt
    pub wipestart: Vec<u8>,
    /// set if the last picture began with a melt
    pub wiped: bool,
    pub wipeofs: Vec<i32>,
    pub gamma: usize,
}

impl Default for Display {
    fn default() -> Display {
        Display {
            pics: HashMap::new(),
            oldphase: Some(Phase::Demo),
            wipephase: Phase::Demo,
            inhelp: false,
            inhelpstate: false,
            menustate: false,
            viewstate: false,
            fullscreen: false,
            borderdrawcount: 0,
            screenblocks: 9,
            detail: 0,
            setsize: true,
            border: vec![0; 320 * 168],
            wipestart: Vec::new(),
            wiped: false,
            wipeofs: Vec::new(),
            gamma: 0,
        }
    }
}

impl Game {
    // ---- pictures ----
    pub fn pic_opt(&mut self, name: &str) -> Option<Rc<Pic>> {
        if let Some(p) = self.disp.pics.get(name) {
            return p.clone();
        }
        let p = self.wad.find(name).map(|l| Rc::new(Pic::new(self.wad.data(l))));
        self.disp.pics.insert(name.to_string(), p.clone());
        p
    }
    pub fn pic(&mut self, name: &str) -> Rc<Pic> {
        match self.pic_opt(name) {
            Some(p) => p,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", name.to_uppercase())),
        }
    }
    pub fn draw_name(&mut self, x: i32, y: i32, name: &str) {
        let p = self.pic(name);
        self.draw_pic(x, y, &p);
    }
    pub fn draw_pic(&mut self, x: i32, y: i32, p: &Pic) {
        blit(&mut self.screen, x, y, p, false);
    }

    /// Width of a text in the small font.
    pub fn text_width(&mut self, t: &str) -> i32 {
        t.chars().map(|c| self.font(c).map_or(4, |p| p.width)).sum()
    }
    pub fn font(&mut self, c: char) -> Option<Rc<Pic>> {
        let c = c.to_ascii_uppercase();
        if ('!'..='_').contains(&c) {
            Some(self.pic(&format!("STCFN{:03}", c as u32)))
        } else {
            None
        }
    }
    pub fn font_height(&mut self) -> i32 {
        self.pic("STCFN033").height
    }

    // ---- the whole picture ----
    pub fn display(&mut self) {
        if self.disp.setsize {
            self.disp.setsize = false;
            let (b, d) = (self.disp.screenblocks, self.disp.detail);
            let mut r = self.rend.take().unwrap_or_default();
            r.set_view_size(b, d);
            self.rend = Some(r);
            self.fill_border();
            self.disp.oldphase = None;
            self.disp.borderdrawcount = 3;
        }
        let wipe = self.wipe_force || self.phase != self.disp.wipephase;
        self.wipe_force = false;
        if wipe {
            self.disp.wipestart = self.screen.clone();
        }
        let (vw, vh, vx, vy, rw) = {
            let r = self.rend.as_ref().unwrap();
            (r.scaledviewwidth, r.viewheight, r.viewwindowx, r.viewwindowy, r.viewwidth)
        };
        let level = self.phase == Phase::Level && self.gametic != 0;
        if level && !self.am.active && vx != 0 {
            let lh = self.font_height() + 1;
            for y0 in [0, lh] {
                for y in y0..y0 + lh {
                    if y < vy || y >= vy + vh {
                        self.restore(y, 0, 320);
                    } else {
                        self.restore(y, 0, vx);
                        self.restore(y, vx + rw, vx);
                    }
                }
            }
        }
        match self.phase {
            Phase::Level => {
                if level {
                    if self.am.active {
                        self.am_drawer();
                    }
                    let mut redraw = wipe || (vh != 200 && self.disp.fullscreen);
                    if self.disp.inhelpstate && !self.disp.inhelp {
                        redraw = true;
                    }
                    self.st_drawer(vh == 200, redraw);
                    self.disp.fullscreen = vh == 200;
                }
            }
            Phase::Intermission => self.wi_drawer(),
            Phase::Finale => self.f_drawer(),
            Phase::Demo => self.draw_name(0, 0, self.pagename),
        }
        if level && !self.am.active {
            let mut r = self.rend.take().unwrap();
            r.render_player_view(self);
            self.rend = Some(r);
        }
        if level {
            self.hu_drawer();
        }
        let oldlevel = self.disp.oldphase == Some(Phase::Level);
        if self.phase != Phase::Level && self.disp.oldphase != Some(self.phase) {
            self.palette = 0;
        }
        if self.phase == Phase::Level && !oldlevel {
            self.disp.viewstate = false;
        }
        if self.phase == Phase::Level && !self.am.active && vw != 320 {
            if self.menu.active || self.disp.menustate || !self.disp.viewstate {
                self.disp.borderdrawcount = 3;
            }
            if self.disp.borderdrawcount != 0 {
                self.disp.borderdrawcount -= 1;
                for y in 0..168 {
                    if y < vy || y >= vy + vh {
                        self.restore(y, 0, 320);
                    } else {
                        self.restore(y, 0, vx);
                        self.restore(y, vx + vw, 320 - vx - vw);
                    }
                }
            }
        }
        self.disp.menustate = self.menu.active;
        self.disp.viewstate = self.viewactive;
        self.disp.inhelpstate = self.disp.inhelp;
        self.disp.oldphase = Some(self.phase);
        self.disp.wipephase = self.phase;
        if self.paused {
            let y = if self.am.active { 4 } else { vy + 4 };
            self.draw_name(vx + (vw - 68) / 2, y, "M_PAUSE");
        }
        self.m_drawer();
        self.disp.wiped = wipe;
        if wipe {
            // 320 display draws, of which 160 count
            let mut v = vec![-(self.mrnd() % 16)];
            for i in 1..320 {
                let r = self.mrnd() % 3 - 1;
                let n = v[i - 1] + r;
                v.push(if n > 0 { 0 } else if n == -16 { -15 } else { n });
            }
            v.truncate(160);
            self.disp.wipeofs = v;
        }
    }

    fn restore(&mut self, y: i32, x: i32, n: i32) {
        let a = (y * 320 + x) as usize;
        let b = a + n as usize;
        if b <= self.disp.border.len() {
            self.screen[a..b].copy_from_slice(&self.disp.border[a..b]);
        }
    }

    fn fill_border(&mut self) {
        let (vw, vh, vx, vy) = {
            let r = self.rend.as_ref().unwrap();
            (r.scaledviewwidth, r.viewheight, r.viewwindowx, r.viewwindowy)
        };
        if vw == 320 {
            return;
        }
        let name = if self.commercial() { "GRNROCK" } else { "FLOOR7_2" };
        let mut b = vec![0u8; 64000];
        tile(&mut b[..320 * 168], self.wad.lump(name));
        let mut put = |g: &mut Game, x, y, n: &str| {
            let p = g.pic(n);
            blit(&mut b, x, y, &p, false);
        };
        let mut x = 0;
        while x < vw {
            put(self, vx + x, vy - 8, "BRDR_T");
            x += 8;
        }
        x = 0;
        while x < vw {
            put(self, vx + x, vy + vh, "BRDR_B");
            x += 8;
        }
        let mut y = 0;
        while y < vh {
            put(self, vx - 8, vy + y, "BRDR_L");
            y += 8;
        }
        y = 0;
        while y < vh {
            put(self, vx + vw, vy + y, "BRDR_R");
            y += 8;
        }
        put(self, vx - 8, vy - 8, "BRDR_TL");
        put(self, vx + vw, vy - 8, "BRDR_TR");
        put(self, vx - 8, vy + vh, "BRDR_BL");
        put(self, vx + vw, vy + vh, "BRDR_BR");
        b.truncate(320 * 168);
        self.disp.border = b;
    }

    /// The 768 bytes of the palette as it is shown.
    pub fn shown_palette(&self) -> Vec<u8> {
        let p = self.wad.lump("PLAYPAL");
        let g = &crate::tables::GAMMA[self.disp.gamma];
        p[self.palette * 768..self.palette * 768 + 768].iter().map(|&c| g[c as usize] & 0xfc).collect()
    }

    /// A picture of the screen as a PPM file.
    pub fn screenshot(&mut self) {
        for i in 0..100 {
            let n = format!("DOOM{:02}.ppm", i);
            if !std::path::Path::new(&n).exists() {
                let pal = self.shown_palette();
                let mut d = b"P6\n320 200\n255\n".to_vec();
                for &c in &self.screen {
                    d.extend_from_slice(&pal[c as usize * 3..c as usize * 3 + 3]);
                }
                let _ = std::fs::write(n, d);
                return;
            }
        }
    }
}

pub fn tile(dst: &mut [u8], flat: &[u8]) {
    for (i, d) in dst.iter_mut().enumerate() {
        let (x, y) = (i % 320, i / 320);
        *d = flat[(y & 63) * 64 + (x & 63)];
    }
}

/// Draws a picture on a 320 x 200 screen.
pub fn blit(dst: &mut [u8], x: i32, y: i32, p: &Pic, mirrored: bool) {
    let (x, y) = (x - p.left, y - p.top);
    if x < 0 || y < 0 || x + p.width > 320 || y + p.height > 200 {
        crate::fatal(&format!("Bad V_DrawPatch x={} y={} patch.width={} patch.height={}", x, y, p.width, p.height));
    }
    for c in 0..p.width {
        let mut o = p.col(if mirrored { p.width - 1 - c } else { c });
        while p.data[o] != 255 {
            let (top, n) = (p.data[o] as i32, p.data[o + 1] as usize);
            for k in 0..n {
                let d = ((y + top) as usize + k) * 320 + (x + c) as usize;
                if let Some(d) = dst.get_mut(d) {
                    *d = p.data[o + 3 + k];
                }
            }
            o += n + 4;
        }
    }
}
