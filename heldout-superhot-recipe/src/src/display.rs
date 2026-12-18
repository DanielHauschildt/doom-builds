// Composing a picture (spec chapter 10 §0.4, chapter 09 §13-14).
use crate::game::*;
use crate::video::*;

pub struct DisplayState {
    pub wipegamestate: Option<GameState>, // None: the next picture melts
    pub oldgamestate: Option<GameState>,
    pub fullscreen: bool,
    pub borderdrawcount: i32,
    pub menuactivestate: bool,
    pub viewactivestate: bool,
    pub inhelpscreensstate: bool,
    pub inhelpscreens: bool,
    pub nodraw: bool,
    /// Melt in progress: offsets of the 160 strips.
    pub melt: Option<Vec<i32>>,
}

impl Default for DisplayState {
    fn default() -> Self {
        DisplayState {
            wipegamestate: Some(GameState::DemoScreen),
            oldgamestate: None,
            fullscreen: false,
            borderdrawcount: 0,
            menuactivestate: false,
            viewactivestate: false,
            inhelpscreensstate: false,
            inhelpscreens: false,
            nodraw: false,
            melt: None,
        }
    }
}

impl Game {
    /// Fills the back screen with the border pattern (spec 09 §14.1).
    pub fn fill_back_screen(&mut self) {
        let r = &self.rend;
        if r.scaledviewwidth == 320 {
            return;
        }
        let flatname = if self.gamemode == GameMode::Commercial { "GRNROCK" } else { "FLOOR7_2" };
        let flat = self.wad.lump_by_name(flatname).to_vec();
        let bs = &mut self.backscreen;
        for y in 0..168 {
            for x in 0..320 {
                bs[y * 320 + x] = flat.get((y & 63) * 64 + (x & 63)).copied().unwrap_or(0);
            }
        }
        let (l, t) = (r.viewwindowx, r.viewwindowy);
        let rr = l + r.scaledviewwidth - 1;
        let b = t + r.viewheight - 1;
        let mut draw = |x: i32, y: i32, name: &str, bs: &mut Vec<u8>| {
            let p = self.wad.lump_by_name(name);
            draw_patch_buf(bs, 320, 200, x, y, p, false, name);
        };
        let mut x = l;
        while x <= rr {
            draw(x, t - 8, "BRDR_T", bs);
            x += 8;
        }
        let mut x = l;
        while x <= rr {
            draw(x, b + 1, "BRDR_B", bs);
            x += 8;
        }
        let mut y = t;
        while y <= b {
            draw(l - 8, y, "BRDR_L", bs);
            y += 8;
        }
        let mut y = t;
        while y <= b {
            draw(rr + 1, y, "BRDR_R", bs);
            y += 8;
        }
        draw(l - 8, t - 8, "BRDR_TL", bs);
        draw(rr + 1, t - 8, "BRDR_TR", bs);
        draw(l - 8, b + 1, "BRDR_BL", bs);
        draw(rr + 1, b + 1, "BRDR_BR", bs);
    }

    /// Copies the whole border from the back screen (rows 0..167 outside the view).
    pub fn draw_view_border(&mut self) {
        let r = &self.rend;
        if r.scaledviewwidth == 320 {
            return;
        }
        let (vx, vy, vw, vh) = (r.viewwindowx as usize, r.viewwindowy as usize, r.scaledviewwidth as usize, r.viewheight as usize);
        for y in 0..168 {
            let o = y * 320;
            if y < vy || y >= vy + vh {
                self.video.screen[o..o + 320].copy_from_slice(&self.backscreen[o..o + 320]);
            } else {
                self.video.screen[o..o + vx].copy_from_slice(&self.backscreen[o..o + vx]);
                let s = o + vx + vw;
                self.video.screen[s..o + 320].copy_from_slice(&self.backscreen[s..o + 320]);
            }
        }
    }

    fn page_drawer(&mut self) {
        let p = self.pagename.clone();
        self.video.draw_patch(&self.wad, 0, 0, &p);
    }

    /// Draws one picture. Returns true if it begins with a melt.
    pub fn display(&mut self) -> bool {
        let nodraw = self.disp.nodraw;
        if self.rend.setsizeneeded {
            self.rend.execute_set_view_size();
            self.disp.oldgamestate = None;
            self.disp.borderdrawcount = 3;
        }
        if self.wipe_pending {
            self.wipe_pending = false;
            self.disp.wipegamestate = None;
        }
        let wipe = self.disp.wipegamestate != Some(self.gamestate);
        if wipe && !nodraw {
            self.video.wipe_start.copy_from_slice(&self.video.screen);
        }
        if !nodraw {
            if self.gamestate == GameState::Level && self.gametic != 0 {
                self.hu_erase();
            }
            match self.gamestate {
                GameState::Level => {
                    if self.gametic != 0 {
                        if self.automapactive {
                            self.am_drawer();
                        }
                        let vh200 = self.rend.viewheight == 200;
                        let mut redrawsbar = wipe || (!vh200 && self.disp.fullscreen);
                        if self.disp.inhelpscreensstate && !self.disp.inhelpscreens {
                            redrawsbar = true;
                        }
                        self.st_drawer(vh200, redrawsbar);
                        self.disp.fullscreen = vh200;
                    }
                }
                GameState::Intermission => self.wi_drawer(),
                GameState::Finale => self.f_drawer(),
                GameState::DemoScreen => self.page_drawer(),
            }
            if self.gamestate == GameState::Level && !self.automapactive && self.gametic != 0 {
                let mut screen = std::mem::take(&mut self.video.screen);
                self.render_player_view(&mut screen);
                self.video.screen = screen;
            }
            if self.gamestate == GameState::Level && self.gametic != 0 {
                self.hu_drawer();
            }
        } else if self.gamestate == GameState::Level && self.gametic != 0 {
            // keep the bar's palette logic
            self.st_palette_stuff();
        }
        if self.disp.oldgamestate != Some(self.gamestate) && self.gamestate != GameState::Level {
            self.video.palette = 0;
        }
        if self.gamestate == GameState::Level && self.disp.oldgamestate != Some(GameState::Level) {
            self.disp.viewactivestate = false;
            if !nodraw {
                self.fill_back_screen();
            }
        }
        if self.gamestate == GameState::Level && !self.automapactive && self.rend.scaledviewwidth != 320 {
            if self.menuactive || self.disp.menuactivestate || !self.disp.viewactivestate {
                self.disp.borderdrawcount = 3;
            }
            if self.disp.borderdrawcount != 0 {
                if !nodraw {
                    self.draw_view_border();
                }
                self.disp.borderdrawcount -= 1;
            }
        }
        self.disp.menuactivestate = self.menuactive;
        self.disp.viewactivestate = self.viewactive;
        self.disp.inhelpscreensstate = self.disp.inhelpscreens;
        self.disp.oldgamestate = Some(self.gamestate);
        self.disp.wipegamestate = Some(self.gamestate);
        if !nodraw {
            if self.paused {
                let y = if self.automapactive { 4 } else { self.rend.viewwindowy + 4 };
                let x = self.rend.viewwindowx + (self.rend.scaledviewwidth - 68) / 2;
                self.video.draw_patch(&self.wad, x, y, "M_PAUSE");
            }
            self.m_drawer();
        }
        if wipe {
            // the melt's start values: 320 display draws
            let mut y = vec![0i32; 320];
            y[0] = -(self.rng.m_random() % 16);
            for i in 1..320 {
                let r = (self.rng.m_random() % 3) - 1;
                y[i] = y[i - 1] + r;
                if y[i] > 0 {
                    y[i] = 0;
                } else if y[i] == -16 {
                    y[i] = -15;
                }
            }
            y.truncate(160);
            self.disp.melt = Some(y);
        }
        wipe
    }

    /// One step of the melt. Returns true when done. `out` receives the picture to show.
    pub fn melt_step(&mut self, out: &mut [u8]) -> bool {
        let Some(y) = self.disp.melt.as_mut() else { return true };
        let mut done = true;
        for v in y.iter_mut() {
            if *v < 0 {
                *v += 1;
                done = false;
            } else if *v < 200 {
                let dy = if *v < 16 { *v + 1 } else { 8 };
                *v = (*v + dy).min(200);
                done = false;
            }
        }
        let new = &self.video.screen;
        let old = &self.video.wipe_start;
        for (i, &v) in y.iter().enumerate() {
            let f = v.max(0) as usize;
            for x in [2 * i, 2 * i + 1] {
                for row in 0..200 {
                    out[row * 320 + x] = if row < f { new[row * 320 + x] } else { old[(row - f) * 320 + x] };
                }
            }
        }
        if done {
            self.disp.melt = None;
        }
        done
    }
}
