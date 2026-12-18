//! Composition of each picture (chapter 10 §0.4, chapter 09 §13-§14) and the melt (§7).
use super::*;
use crate::render::{Camera, Cfg, Renderer};

pub struct Display {
    pub scr: Scr,
    /// final picture: 320x200 in view 0, 640x400 in views 1 to 3
    pub out: Vec<u8>,
    pub out_w: usize,
    pub out_h: usize,
    r0: Renderer,
    pub vs: crate::views::ViewRender,
    wipegamestate: Option<GameState>,
    oldgamestate: Option<GameState>,
    borderdrawcount: i32,
    menuactivestate: bool,
    viewactivestate: bool,
    inhelpscreensstate: bool,
    fullscreen: bool,
    back: Vec<u8>,
    melt: Option<Melt>,
    last_view: i32,
    lasttic: i64,
}

struct Melt {
    old: Vec<u8>,
    new: Vec<u8>,
    y: Vec<i32>,
}

impl Default for Display {
    fn default() -> Self {
        Self::new()
    }
}

impl Display {
    pub fn new() -> Display {
        Display {
            scr: Scr::default(),
            out: vec![0; SW * SH],
            out_w: SW,
            out_h: SH,
            r0: Renderer::new(Cfg::classic(9, false)),
            vs: crate::views::ViewRender::new(),
            wipegamestate: Some(GameState::DemoScreen),
            oldgamestate: None,
            borderdrawcount: 0,
            menuactivestate: false,
            viewactivestate: false,
            inhelpscreensstate: false,
            fullscreen: false,
            back: vec![0; SW * 168],
            melt: None,
            last_view: 0,
            lasttic: 0,
        }
    }

    pub fn melting(&self) -> bool {
        self.melt.is_some()
    }

    fn fill_back_screen(&mut self, g: &mut Game) {
        let c = self.r0.cfg;
        if c.w * c.d == 320 {
            return;
        }
        let name = if g.mode == Mode::Commercial { "GRNROCK" } else { "FLOOR7_2" };
        let fl = g.res.flat_num(name);
        let data = g.res.flat_data(fl).to_vec();
        let mut s = Scr::default();
        s.fill_flat(&data, 0, 0, 320, 168);
        let (wx, wy, vw, vh) = (c.winx, c.winy, c.w * c.d, c.h);
        let p = |g: &mut Game, n: &str| g.patch(n);
        let t = p(g, "brdr_t");
        let b = p(g, "brdr_b");
        let mut x = 0;
        while x < vw {
            s.draw_patch(wx + x, wy - 8, &t, false);
            s.draw_patch(wx + x, wy + vh, &b, false);
            x += 8;
        }
        let l = p(g, "brdr_l");
        let r = p(g, "brdr_r");
        let mut y = 0;
        while y < vh {
            s.draw_patch(wx - 8, wy + y, &l, false);
            s.draw_patch(wx + vw, wy + y, &r, false);
            y += 8;
        }
        for (n, x, y) in [("brdr_tl", wx - 8, wy - 8), ("brdr_tr", wx + vw, wy - 8), ("brdr_bl", wx - 8, wy + vh), ("brdr_br", wx + vw, wy + vh)] {
            let pp = p(g, n);
            s.draw_patch(x, y, &pp, false);
        }
        self.back.copy_from_slice(&s.pix[..SW * 168]);
    }

    fn erase(&mut self, ofs: usize, n: usize) {
        for i in ofs..(ofs + n).min(SW * 168) {
            self.scr.pix[i] = self.back[i];
        }
    }

    fn draw_view_border(&mut self) {
        let c = self.r0.cfg;
        if c.w * c.d == 320 {
            return;
        }
        for y in 0..168 {
            for x in 0..320 {
                if y < c.winy || y >= c.winy + c.h || x < c.winx || x >= c.winx + c.w * c.d {
                    let i = (y * 320 + x) as usize;
                    self.scr.pix[i] = self.back[i];
                }
            }
        }
    }

    fn camera(g: &Game) -> Camera {
        let p = &g.players[g.displayplayer];
        let (x, y, a) = match p.mo {
            Some(m) => {
                let m = &g.mobjs[m as usize];
                (m.x, m.y, m.angle)
            }
            None => (0, 0, 0),
        };
        Camera {
            x,
            y,
            z: p.viewz,
            angle: a,
            extralight: p.extralight,
            fixedcolormap: p.fixedcolormap,
            psprites: Some(g.displayplayer),
            body: None,
            mark_only: false,
        }
    }

    /// The renderer of view 0 marks lines as seen.
    fn view0(&mut self, g: &mut Game, draw: bool) {
        let cam = Self::camera(g);
        self.r0.render(g, cam, &mut self.scr.pix, draw);
        for &l in &self.r0.seen {
            g.lines[l].flags |= ML_MAPPED;
        }
    }

    /// D_Display. `realtic` is the time step now (for -devparm).
    pub fn draw(&mut self, g: &mut Game, realtic: i64) {
        if g.nodraw {
            return;
        }
        let view = g.views.view;
        if view != self.last_view {
            if view == 0 {
                self.scr.pix.iter_mut().for_each(|p| *p = 0);
                g.ui.st.firsttime = true;
                self.oldgamestate = None;
                self.borderdrawcount = 3;
            }
            self.last_view = view;
        }
        if g.ui.setsizeneeded {
            g.ui.setsizeneeded = false;
            self.r0.set_cfg(Cfg::classic(g.ui.screenblocks, g.ui.detail_low));
            self.oldgamestate = None;
            self.borderdrawcount = 3;
        }
        let wipe = g.ui.force_wipe || Some(g.gamestate) != self.wipegamestate;
        g.ui.force_wipe = false;
        let old = if wipe { Some(self.out.clone()) } else { None };
        if view != 0 {
            self.draw_views(g, wipe);
        } else {
            self.draw_classic(g, wipe);
        }
        if g.devparm {
            let n = (realtic - self.lasttic).clamp(0, 20) as usize;
            for i in 0..20 {
                let c = if i < n { 255 } else { 0 };
                let x = i * 4;
                if self.out_w == 640 {
                    for dy in 0..2 {
                        for dx in 0..2 {
                            self.out[(398 + dy) * 640 + x * 2 + dx] = c;
                        }
                    }
                } else {
                    self.out[199 * 320 + x] = c;
                }
            }
        }
        self.lasttic = realtic;
        if let Some(old) = old {
            let mut y = vec![0i32; 320];
            y[0] = -(g.rng.m_random() % 16);
            for i in 1..320 {
                let r = (g.rng.m_random() % 3) - 1;
                y[i] = y[i - 1] + r;
                if y[i] > 0 {
                    y[i] = 0;
                } else if y[i] == -16 {
                    y[i] = -15;
                }
            }
            let old = if old.len() == self.out.len() { old } else { resize(&old, self.out_w) };
            self.melt = Some(Melt { old, new: self.out.clone(), y });
        }
    }

    fn draw_classic(&mut self, g: &mut Game, wipe: bool) {
        self.out_w = SW;
        self.out_h = SH;
        self.scr.track = false;
        let c = self.r0.cfg;
        let level = g.gamestate == GameState::Level && g.gametic != 0;
        if level && !g.ui.automapactive && c.winx != 0 {
            // §0.5 behind texts
            let fh = g.font_height();
            for ly in [0, fh + 1] {
                for y in ly..ly + fh + 1 {
                    let yo = (y * 320) as usize;
                    if y < c.winy || y >= c.winy + c.h {
                        self.erase(yo, 320);
                    } else {
                        self.erase(yo, c.winx as usize);
                        self.erase(yo + (c.winx + c.w) as usize, c.winx as usize);
                    }
                }
            }
        }
        let mut scr = std::mem::take(&mut self.scr);
        match g.gamestate {
            GameState::Level => {
                if g.gametic != 0 {
                    if g.ui.automapactive {
                        g.am_drawer(&mut scr);
                    }
                    let mut redrawsbar = wipe || (c.h != 200 && self.fullscreen);
                    if self.inhelpscreensstate && !g.ui.inhelpscreens {
                        redrawsbar = true;
                    }
                    g.st_drawer(&mut scr, c.h == 200, redrawsbar);
                    self.fullscreen = c.h == 200;
                }
            }
            GameState::Intermission => g.wi_drawer(&mut scr),
            GameState::Finale => g.f_drawer(&mut scr),
            GameState::DemoScreen => {
                let p = g.patch(g.pagename);
                scr.draw_patch(0, 0, &p, false);
            }
        }
        self.scr = scr;
        if level && !g.ui.automapactive {
            self.view0(g, true);
        }
        let mut scr = std::mem::take(&mut self.scr);
        if level {
            g.hu_drawer(&mut scr);
        }
        self.scr = scr;
        if Some(g.gamestate) != self.oldgamestate && g.gamestate != GameState::Level {
            g.ui.palette = 0;
        }
        if g.gamestate == GameState::Level && self.oldgamestate != Some(GameState::Level) {
            self.viewactivestate = false;
            self.fill_back_screen(g);
        }
        if g.gamestate == GameState::Level && !g.ui.automapactive && c.w * c.d != 320 {
            if g.ui.menuactive || self.menuactivestate || !self.viewactivestate {
                self.borderdrawcount = 3;
            }
            if self.borderdrawcount > 0 {
                self.draw_view_border();
                self.borderdrawcount -= 1;
            }
        }
        self.menuactivestate = g.ui.menuactive;
        self.viewactivestate = g.ui.viewactive;
        self.inhelpscreensstate = g.ui.inhelpscreens;
        self.oldgamestate = Some(g.gamestate);
        self.wipegamestate = Some(g.gamestate);
        let mut scr = std::mem::take(&mut self.scr);
        if g.paused {
            let y = if g.ui.automapactive { 4 } else { c.winy + 4 };
            let p = g.patch("m_pause");
            scr.draw_patch(c.winx + (c.w * c.d - 68) / 2, y, &p, false);
        }
        g.m_drawer(&mut scr);
        self.scr = scr;
        self.out = self.scr.pix.clone();
    }

    fn draw_views(&mut self, g: &mut Game, _wipe: bool) {
        self.out_w = 640;
        self.out_h = 400;
        if self.out.len() != 640 * 400 {
            self.out = vec![0; 640 * 400];
        }
        let level = g.gamestate == GameState::Level && g.gametic != 0;
        let mut scr = std::mem::take(&mut self.scr);
        scr.track = false;
        let mut level_view = false;
        match g.gamestate {
            GameState::Level => {
                if g.gametic != 0 {
                    if g.ui.automapactive {
                        g.am_drawer(&mut scr);
                    } else {
                        level_view = true;
                    }
                    g.ui.st.firsttime = true;
                    g.st_drawer(&mut scr, false, true);
                }
            }
            GameState::Intermission => g.wi_drawer(&mut scr),
            GameState::Finale => g.f_drawer(&mut scr),
            GameState::DemoScreen => {
                let p = g.patch(g.pagename);
                scr.draw_patch(0, 0, &p, false);
            }
        }
        if level_view {
            // lines seen by view 0
            self.scr = scr;
            self.view0(g, false);
            scr = std::mem::take(&mut self.scr);
            self.vs.render(g, &mut self.out);
        }
        scr.mask.iter_mut().for_each(|m| *m = false);
        scr.track = true;
        if level {
            g.hu_drawer(&mut scr);
        }
        if Some(g.gamestate) != self.oldgamestate && g.gamestate != GameState::Level {
            g.ui.palette = 0;
        }
        self.oldgamestate = Some(g.gamestate);
        self.wipegamestate = Some(g.gamestate);
        self.menuactivestate = g.ui.menuactive;
        self.viewactivestate = g.ui.viewactive;
        if g.paused {
            let y = 4;
            let p = g.patch("m_pause");
            scr.draw_patch((320 - 68) / 2, y, &p, false);
        }
        g.m_drawer(&mut scr);
        scr.track = false;
        // compose
        for y in 0..400 {
            for x in 0..640 {
                let si = (y / 2) * 320 + x / 2;
                if !level_view || y >= 336 || scr.mask[si] {
                    self.out[y * 640 + x] = scr.pix[si];
                }
            }
        }
        self.scr = scr;
    }

    /// Melt steps; returns true when the melt is over. The menu is drawn over each refresh.
    pub fn melt_step(&mut self, g: &mut Game, steps: i32) -> bool {
        let m = match self.melt.as_mut() {
            Some(m) => m,
            None => return true,
        };
        let s = self.out_w / 320;
        let mut done = true;
        for _ in 0..steps.max(1) {
            for i in 0..160 {
                let y = &mut m.y[i];
                if *y < 0 {
                    *y += 1;
                    done = false;
                } else if *y < 200 {
                    let mut dy = if *y < 16 { *y + 1 } else { 8 };
                    if *y + dy >= 200 {
                        dy = 200 - *y;
                    }
                    *y += dy;
                    done = false;
                }
            }
        }
        let (w, h) = (self.out_w, self.out_h);
        for i in 0..160 {
            let f = (m.y[i].max(0) as usize) * s;
            for x in i * 2 * s..(i + 1) * 2 * s {
                for yy in 0..h {
                    self.out[yy * w + x] = if yy < f { m.new[yy * w + x] } else { m.old[(yy - f) * w + x] };
                }
            }
        }
        // menu over every refresh
        if g.ui.menuactive || g.ui.menu.message.is_some() {
            let mut scr = std::mem::take(&mut self.scr);
            scr.mask.iter_mut().for_each(|m| *m = false);
            scr.track = true;
            g.m_drawer(&mut scr);
            scr.track = false;
            for yy in 0..h {
                for x in 0..w {
                    let si = (yy / s) * 320 + x / s;
                    if scr.mask[si] {
                        self.out[yy * w + x] = scr.pix[si];
                    }
                }
            }
            self.scr = scr;
        }
        if done {
            self.melt = None;
        }
        done
    }

    /// RGB palette for the display (§1.3 of chapter 09)
    pub fn palette_rgb(g: &Game) -> Vec<u8> {
        let pal = g.ui.palette.clamp(0, 13) as usize;
        let base = &g.res.playpal[pal * 768..pal * 768 + 768];
        let gamma = &crate::data::GAMMA[g.ui.usegamma.clamp(0, 4) as usize];
        base.iter().map(|&c| (gamma[c as usize] as u8) & !3).collect()
    }

    pub fn rgb(&self, g: &Game) -> Vec<u8> {
        let pal = Self::palette_rgb(g);
        let mut v = Vec::with_capacity(self.out.len() * 3);
        for &c in &self.out {
            let i = c as usize * 3;
            v.extend_from_slice(&pal[i..i + 3]);
        }
        v
    }
}

fn resize(old: &[u8], w: usize) -> Vec<u8> {
    let ow = if old.len() == 320 * 200 { 320 } else { 640 };
    let oh = old.len() / ow;
    let h = if w == 640 { 400 } else { 200 };
    let mut v = vec![0; w * h];
    for y in 0..h {
        for x in 0..w {
            v[y * w + x] = old[(y * oh / h) * ow + x * ow / w];
        }
    }
    v
}
