//! Everything drawn besides the 3D view (chapter 10, chapter 09 §1, §2, §13, §14). No SDL here.
//! The picture is 320x200 palette indices.
mod level;
mod pages;

use crate::game::{Game, GameState};
use crate::wad::Wad;
use std::collections::HashMap;
use std::rc::Rc;

pub const SW: i32 = 320;
pub const SH: i32 = 200;

/// A graphic in the picture format of chapter 03.
pub struct Patch {
    pub width: i32,
    pub height: i32,
    pub left: i32,
    pub top: i32,
    data: Vec<u8>,
}

impl Patch {
    pub fn parse(d: &[u8]) -> Option<Patch> {
        if d.len() < 8 {
            return None;
        }
        let width = i16::from_le_bytes([d[0], d[1]]) as i32;
        let height = i16::from_le_bytes([d[2], d[3]]) as i32;
        let left = i16::from_le_bytes([d[4], d[5]]) as i32;
        let top = i16::from_le_bytes([d[6], d[7]]) as i32;
        if width < 0 || d.len() < 8 + 4 * width as usize {
            return None;
        }
        Some(Patch { width, height, left, top, data: d.to_vec() })
    }

    /// Calls f(row, color) for every pixel of column c (row from the top of the patch).
    fn column(&self, c: i32, mut f: impl FnMut(i32, u8)) {
        let d = &self.data;
        let o = 8 + 4 * c as usize;
        let mut p = u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]) as usize;
        while p < d.len() && d[p] != 0xff {
            if p + 2 >= d.len() {
                break;
            }
            let top = d[p] as i32;
            let len = d[p + 1] as usize;
            for i in 0..len {
                if let Some(&c) = d.get(p + 3 + i) {
                    f(top + i as i32, c);
                }
            }
            p += len + 4;
        }
    }
}

/// Draw a patch at (x, y), offsets applied, clipped to the buffer (width 320, `h` rows).
pub fn draw_patch_buf(buf: &mut [u8], h: i32, x: i32, y: i32, p: &Patch, flipped: bool) {
    let x0 = x - p.left;
    let y0 = y - p.top;
    for c in 0..p.width {
        let sx = if flipped { x0 + p.width - 1 - c } else { x0 + c };
        if !(0..SW).contains(&sx) {
            continue;
        }
        p.column(c, |r, col| {
            let sy = y0 + r;
            if (0..h).contains(&sy) {
                buf[(sy * SW + sx) as usize] = col;
            }
        });
    }
}

/// M_StringWidth: width of a text in the font (§0.3).
pub fn font_string_width(wad: &Wad, s: &str) -> i32 {
    let mut w = 0;
    for b in s.bytes() {
        let c = b.to_ascii_uppercase() as i32;
        if (33..=95).contains(&c) {
            w += wad
                .check_num(&format!("STCFN{:03}", c))
                .map(|l| {
                    let d = wad.lump(l);
                    if d.len() >= 2 {
                        i16::from_le_bytes([d[0], d[1]]) as i32
                    } else {
                        4
                    }
                })
                .unwrap_or(4);
        } else {
            w += 4;
        }
    }
    w
}

pub struct Screen {
    cache: HashMap<String, Option<Rc<Patch>>>,
    /// border pattern (screen 1), 320x200
    background: Vec<u8>,
    /// empty status bar (screen 4), 320x200, rows 168..199 used
    sbar_bg: Vec<u8>,
    // view size in effect
    size_applied: bool,
    setblocks: i32,
    setdetail: i32,
    pub scaledviewwidth: i32,
    pub viewheight: i32,
    pub viewwidth: i32,
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    // display state (D_Display)
    wipegamestate: Option<GameState>,
    oldgamestate: Option<GameState>,
    viewactivestate: bool,
    menuactivestate: bool,
    inhelpscreensstate: bool,
    inhelpscreens: bool,
    fullscreen: bool,
    borderdrawcount: i32,
    // status bar widgets
    st_generation: u32,
    st_arms_old: [i32; 6],
    st_face_old: i32,
    st_keys_old: [i32; 3],
    /// player number of the local player at program start (face background)
    start_consoleplayer: usize,
    // melt
    melt_start: Vec<u8>,
    melt_end: Vec<u8>,
    melt_y: [i32; 160],
    pub melting: bool,
    last_realtics: i64,
}

impl Screen {
    pub fn new(game: &Game) -> Screen {
        Screen {
            cache: HashMap::new(),
            background: vec![0; (SW * SH) as usize],
            sbar_bg: vec![0; (SW * SH) as usize],
            size_applied: false,
            setblocks: 0,
            setdetail: 0,
            scaledviewwidth: 320,
            viewheight: 200,
            viewwidth: 320,
            viewwindowx: 0,
            viewwindowy: 0,
            wipegamestate: Some(GameState::DemoScreen),
            oldgamestate: None,
            viewactivestate: false,
            menuactivestate: false,
            inhelpscreensstate: false,
            inhelpscreens: false,
            fullscreen: false,
            borderdrawcount: 0,
            st_generation: game.st.generation.wrapping_sub(1),
            st_arms_old: [-1; 6],
            st_face_old: -1,
            st_keys_old: [-1; 3],
            start_consoleplayer: game.consoleplayer,
            melt_start: vec![0; (SW * SH) as usize],
            melt_end: vec![0; (SW * SH) as usize],
            melt_y: [0; 160],
            melting: false,
            last_realtics: game.realtics_now,
        }
    }

    /// A graphic by name, None if the game file lacks it.
    pub fn patch(&mut self, wad: &Wad, name: &str) -> Option<Rc<Patch>> {
        let key = name.to_ascii_uppercase();
        if let Some(p) = self.cache.get(&key) {
            return p.clone();
        }
        let p = wad.check_num(&key).and_then(|l| Patch::parse(wad.lump(l))).map(Rc::new);
        self.cache.insert(key, p.clone());
        p
    }

    /// Draw the graphic `name` at (x, y) on the picture, if it exists.
    pub fn put(&mut self, wad: &Wad, fb: &mut [u8], x: i32, y: i32, name: &str) {
        if let Some(p) = self.patch(wad, name) {
            draw_patch_buf(fb, SH, x, y, &p, false);
        }
    }

    pub fn patch_width(&mut self, wad: &Wad, name: &str) -> i32 {
        self.patch(wad, name).map(|p| p.width).unwrap_or(0)
    }
    pub fn patch_height(&mut self, wad: &Wad, name: &str) -> i32 {
        self.patch(wad, name).map(|p| p.height).unwrap_or(0)
    }

    pub fn font_height(&mut self, wad: &Wad) -> i32 {
        self.patch_height(wad, "STCFN033")
    }

    /// Palette number (0..13) to show now (chapter 10 §1.5).
    pub fn palette(&self, game: &Game) -> usize {
        game.st.shown_palette.min(13)
    }

    /// The view window from chapter 09 §2: (x, y, width, height) on the screen.
    pub fn view_window(&self) -> (i32, i32, i32, i32) {
        (self.viewwindowx, self.viewwindowy, self.scaledviewwidth, self.viewheight)
    }

    fn execute_set_view_size(&mut self, game: &Game) {
        self.size_applied = true;
        self.setblocks = game.settings.screenblocks.clamp(3, 11);
        self.setdetail = game.settings.detaillevel.clamp(0, 1);
        if self.setblocks == 11 {
            self.scaledviewwidth = SW;
            self.viewheight = SH;
        } else {
            self.scaledviewwidth = self.setblocks * 32;
            self.viewheight = (self.setblocks * 168 / 10) & !7;
        }
        self.viewwidth = self.scaledviewwidth >> self.setdetail;
        self.viewwindowx = (SW - self.scaledviewwidth) >> 1;
        self.viewwindowy = if self.scaledviewwidth == SW { 0 } else { (SH - 32 - self.viewheight) >> 1 };
    }

    /// R_FillBackScreen (chapter 09 §14.1).
    fn fill_back_screen(&mut self, game: &Game) {
        if self.scaledviewwidth == SW {
            return;
        }
        let wad = game.wad.clone();
        let name = if game.mode == crate::game::Mode::Commercial { "GRNROCK" } else { "FLOOR7_2" };
        if let Some(l) = wad.check_num(name) {
            let src = wad.lump(l);
            if src.len() >= 4096 {
                for y in 0..(SH - 32) {
                    for x in 0..SW {
                        self.background[(y * SW + x) as usize] = src[(((y & 63) << 6) + (x & 63)) as usize];
                    }
                }
            }
        }
        let (vx, vy, vw, vh) = (self.viewwindowx, self.viewwindowy, self.scaledviewwidth, self.viewheight);
        let mut bg = std::mem::take(&mut self.background);
        let mut put = |s: &mut Screen, x: i32, y: i32, n: &str| {
            if let Some(p) = s.patch(&wad, n) {
                draw_patch_buf(&mut bg, SH, x, y, &p, false);
            }
        };
        let mut x = 0;
        while x < vw {
            put(self, vx + x, vy - 8, "BRDR_T");
            x += 8;
        }
        let mut x = 0;
        while x < vw {
            put(self, vx + x, vy + vh, "BRDR_B");
            x += 8;
        }
        let mut y = 0;
        while y < vh {
            put(self, vx - 8, vy + y, "BRDR_L");
            y += 8;
        }
        let mut y = 0;
        while y < vh {
            put(self, vx + vw, vy + y, "BRDR_R");
            y += 8;
        }
        put(self, vx - 8, vy - 8, "BRDR_TL");
        put(self, vx + vw, vy - 8, "BRDR_TR");
        put(self, vx - 8, vy + vh, "BRDR_BL");
        put(self, vx + vw, vy + vh, "BRDR_BR");
        self.background = bg;
    }

    /// R_VideoErase: copy `len` pixels at offset `ofs` from the border pattern.
    fn video_erase(&self, fb: &mut [u8], ofs: i32, len: i32) {
        let a = ofs.clamp(0, SW * SH) as usize;
        let b = (ofs + len).clamp(0, SW * SH) as usize;
        if a < b {
            fb[a..b].copy_from_slice(&self.background[a..b]);
        }
    }

    /// R_DrawViewBorder: everything outside the view in rows 0..167 gets the border pattern.
    fn draw_view_border(&self, fb: &mut [u8]) {
        if self.scaledviewwidth == SW {
            return;
        }
        for y in 0..(SH - 32) {
            for x in 0..SW {
                let inside = x >= self.viewwindowx
                    && x < self.viewwindowx + self.scaledviewwidth
                    && y >= self.viewwindowy
                    && y < self.viewwindowy + self.viewheight;
                if !inside {
                    let i = (y * SW + x) as usize;
                    fb[i] = self.background[i];
                }
            }
        }
    }

    /// HU_Erase (chapter 10 §0.5 "behind texts").
    fn hu_erase(&mut self, game: &Game, fb: &mut [u8]) {
        if game.automapactive || self.viewwindowx == 0 {
            return;
        }
        let fh = self.font_height(&game.wad);
        for line_y in [0, fh + 1] {
            for y in line_y..line_y + fh + 1 {
                if y < self.viewwindowy || y >= self.viewwindowy + self.viewheight {
                    self.video_erase(fb, y * SW, SW);
                } else {
                    self.video_erase(fb, y * SW, self.viewwindowx);
                    self.video_erase(fb, y * SW + self.viewwindowx + self.viewwidth, self.viewwindowx);
                }
            }
        }
    }

    /// HUlib_drawTextLine: a line of text at (x, y) in the font, with an optional cursor.
    pub fn draw_text_line(&mut self, wad: &Wad, fb: &mut [u8], x0: i32, y: i32, text: &str, cursor: bool) {
        let mut x = x0;
        for b in text.bytes().take(80) {
            let c = b.to_ascii_uppercase() as i32;
            if c != 32 && (33..=95).contains(&c) {
                let name = format!("STCFN{:03}", c);
                let w = self.patch_width(wad, &name);
                if x + w > SW {
                    break;
                }
                self.put(wad, fb, x, y, &name);
                x += w;
            } else {
                x += 4;
                if x >= SW {
                    break;
                }
            }
        }
        if cursor && x + self.patch_width(wad, "STCFN095") <= SW {
            self.put(wad, fb, x, y, "STCFN095");
        }
    }

    /// HU_Drawer: message, chat line, map title (§2.1).
    fn hu_draw(&mut self, game: &Game, fb: &mut [u8]) {
        let wad = game.wad.clone();
        let fh = self.font_height(&wad);
        if game.hu.message_on {
            self.draw_text_line(&wad, fb, 0, 0, &game.hu.message, false);
        }
        if game.hu.chat_on {
            self.draw_text_line(&wad, fb, 0, fh + 1, &game.hu.chat_line, true);
        }
        if game.automapactive {
            self.draw_text_line(&wad, fb, 0, 167 - fh, &game.hu.map_title, false);
        }
    }

    /// The text of VARIANT §5.
    fn draw_loop_text(&mut self, game: &Game, fb: &mut [u8]) {
        let Some(text) = game.timeloop_hud_text() else { return };
        let (r, t) = if game.automapactive {
            (SW, 0)
        } else {
            (self.viewwindowx + self.scaledviewwidth, self.viewwindowy)
        };
        let w = font_string_width(&game.wad, &text);
        let wad = game.wad.clone();
        self.draw_text_line(&wad, fb, r - 2 - w, t + 2, &text, false);
    }

    /// Draw one picture (chapter 10 §0.4, chapter 09 §13). Returns true if a melt started with it;
    /// then call `melt_step` until it returns true.
    pub fn draw(&mut self, game: &mut Game, view: &mut dyn FnMut(&Game, &mut [u8]), fb: &mut [u8]) -> bool {
        let wad = game.wad.clone();
        if game.wipe_requested {
            game.wipe_requested = false;
            if self.wipegamestate == Some(GameState::Level) {
                self.wipegamestate = None;
            }
        }
        if game.fi.force_wipe {
            game.fi.force_wipe = false;
            self.wipegamestate = None;
        }
        if game.menu.gamma_reset {
            game.menu.gamma_reset = false;
            game.st.shown_palette = 0;
        }
        let mut redrawsbar = false;
        // 1. view size
        if game.menu.setsize_needed
            || !self.size_applied
            || game.settings.screenblocks != self.setblocks
            || game.settings.detaillevel != self.setdetail
        {
            game.menu.setsize_needed = false;
            self.execute_set_view_size(game);
            self.oldgamestate = None;
            self.borderdrawcount = 3;
        }
        // 2. melt?
        let wipe = Some(game.gamestate) != self.wipegamestate;
        if wipe {
            self.melt_start.copy_from_slice(fb);
        }
        let level = game.gamestate == GameState::Level;
        if level && game.gametic != 0 {
            self.hu_erase(game, fb);
        }
        // 4. the screen itself
        match game.gamestate {
            GameState::Level => {
                if game.gametic != 0 {
                    if game.automapactive {
                        self.am_draw(game, fb);
                    }
                    if wipe || (self.viewheight != 200 && self.fullscreen) {
                        redrawsbar = true;
                    }
                    if self.inhelpscreensstate && !self.inhelpscreens {
                        redrawsbar = true;
                    }
                    let fs = self.viewheight == 200;
                    self.st_draw(game, fb, fs, redrawsbar);
                    self.fullscreen = fs;
                }
            }
            GameState::Intermission => self.wi_draw(game, fb),
            GameState::Finale => self.f_draw(game, fb),
            GameState::DemoScreen => {
                let name = game.pagename.clone();
                self.put(&wad, fb, 0, 0, &name);
            }
        }
        if level && !game.automapactive && game.gametic != 0 {
            view(game, fb);
        }
        if level && game.gametic != 0 {
            self.draw_loop_text(game, fb);
            self.hu_draw(game, fb);
        }
        // 5. palette 0 for a new kind of screen
        if Some(game.gamestate) != self.oldgamestate && !level {
            game.st.shown_palette = 0;
        }
        // 6. view border
        if level && self.oldgamestate != Some(GameState::Level) {
            self.viewactivestate = false;
            self.fill_back_screen(game);
        }
        if level && !game.automapactive && self.scaledviewwidth != SW {
            if game.menuactive || self.menuactivestate || !self.viewactivestate {
                self.borderdrawcount = 3;
            }
            if self.borderdrawcount > 0 {
                self.draw_view_border(fb);
                self.borderdrawcount -= 1;
            }
        }
        self.menuactivestate = game.menuactive;
        self.viewactivestate = game.viewactive;
        self.inhelpscreensstate = self.inhelpscreens;
        self.oldgamestate = Some(game.gamestate);
        self.wipegamestate = Some(game.gamestate);
        // 7. pause
        if game.paused {
            let y = if game.automapactive { 4 } else { self.viewwindowy + 4 };
            self.put(&wad, fb, self.viewwindowx + (self.scaledviewwidth - 68) / 2, y, "M_PAUSE");
        }
        // 8. menu
        self.m_draw(game, fb);
        // devparm dots
        if game.devparm {
            let n = (game.realtics_now - self.last_realtics).clamp(0, 20) as i32;
            for i in 0..20 {
                fb[(199 * SW + i * 4) as usize] = if i < n { 255 } else { 0 };
            }
        }
        self.last_realtics = game.realtics_now;
        if wipe {
            self.melt_end.copy_from_slice(fb);
            // start values: 320 display draws (§7)
            let mut y = [0i32; 320];
            y[0] = -(game.rng.m_random() % 16);
            for i in 1..320 {
                let r = game.rng.m_random() % 3 - 1;
                y[i] = y[i - 1] + r;
                if y[i] > 0 {
                    y[i] = 0;
                } else if y[i] == -16 {
                    y[i] = -15;
                }
            }
            self.melt_y.copy_from_slice(&y[..160]);
            self.melting = true;
            // the old picture is shown again first
            fb.copy_from_slice(&self.melt_start);
            return true;
        }
        false
    }

    /// During a melt: advance it by `tics` steps (at least one) and write the melted picture into fb,
    /// with the menu on top. Returns true when the melt is finished.
    pub fn melt_step(&mut self, game: &mut Game, tics: i32, fb: &mut [u8]) -> bool {
        if !self.melting {
            return true;
        }
        let mut done = true;
        for _ in 0..tics.max(1) {
            for v in self.melt_y.iter_mut() {
                if *v < 0 {
                    *v += 1;
                    done = false;
                } else if *v < SH {
                    let mut dy = if *v < 16 { *v + 1 } else { 8 };
                    if *v + dy >= SH {
                        dy = SH - *v;
                    }
                    *v += dy;
                    done = false;
                }
            }
        }
        for (band, &v) in self.melt_y.iter().enumerate() {
            let v = v.max(0);
            for x in [band as i32 * 2, band as i32 * 2 + 1] {
                for y in 0..SH {
                    let i = (y * SW + x) as usize;
                    fb[i] = if y < v { self.melt_end[i] } else { self.melt_start[((y - v) * SW + x) as usize] };
                }
            }
        }
        self.m_draw(game, fb);
        if done {
            self.melting = false;
        }
        done
    }
}
