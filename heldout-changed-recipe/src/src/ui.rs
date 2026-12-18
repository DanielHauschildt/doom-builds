// Everything drawn on the 320x200 screen: status bar, messages, border, melt, intermission,
// finale, title pages, pause sign (chapters 09 §13-14 and 10). The menu draws itself in menu.rs.
use crate::game::*;
use crate::hud::*;
use crate::render::{Renderer, SCREENHEIGHT, SCREENWIDTH};
use crate::wad::{rd_i16, rd_i32, Wad};
use crate::wi::{anim_table, WiStage};
use std::collections::HashMap;

pub struct Ui {
    pub r: Renderer,
    pub patches: HashMap<String, Option<usize>>,
    pub stbg: Vec<u8>,      // the empty status bar, 320 x 32
    pub backscreen: Vec<u8>, // border pattern, 320 x 168
    pub cur_palette: i32,  // palette shown now
    pub st_palette: i32,   // palette number the status bar remembers (-1 forgotten)
    pub st_firsttime: bool,
    pub fullscreen: bool,
    pub old_arms: [i32; 6],
    pub old_face: i32,
    pub old_keys: [i32; 3],
    pub old_armsbg: i32,
    pub oldgamestate: Option<GameState>,
    pub viewactivestate: bool,
    pub menuactivestate: bool,
    pub inhelpscreens: bool,
    pub inhelpscreensstate: bool,
    pub borderdrawcount: i32,
    pub setsizeneeded: bool,
    pub setblocks: i32,
    pub setdetail: i32,
    pub gamma: usize,
    pub wipe: Option<Melt>,
    pub fonth: i32,
}

pub struct Melt {
    pub old: Vec<u8>,
    pub new: Vec<u8>,
    pub y: Vec<i32>,
}

pub fn patch_dims(d: &[u8]) -> (i32, i32, i32, i32) {
    if d.len() < 8 {
        return (0, 0, 0, 0);
    }
    (rd_i16(d, 0), rd_i16(d, 2), rd_i16(d, 4), rd_i16(d, 6))
}

/// Draws a picture at x,y (offsets applied). Fatal if it doesn't fit.
pub fn draw_patch_buf(buf: &mut [u8], pitch: usize, rows: usize, d: &[u8], x: i32, y: i32, flip: bool) {
    let (w, h, lo, to) = patch_dims(d);
    let x0 = x - lo;
    let y0 = y - to;
    if x0 < 0 || x0 + w > pitch as i32 || y0 < 0 || y0 + h > rows as i32 {
        crate::fatal(&format!("Bad V_DrawPatch (x={}, y={}, w={}, h={})", x0, y0, w, h));
    }
    for col in 0..w {
        let sc = if flip { w - 1 - col } else { col };
        let co = 8 + 4 * sc as usize;
        if co + 4 > d.len() {
            continue;
        }
        let mut p = rd_i32(d, co) as usize;
        loop {
            let Some(&td) = d.get(p) else { break };
            if td == 0xff {
                break;
            }
            let len = *d.get(p + 1).unwrap_or(&0) as usize;
            for k in 0..len {
                let yy = y0 + td as i32 + k as i32;
                if yy >= 0 && (yy as usize) < rows {
                    buf[yy as usize * pitch + (x0 + col) as usize] = *d.get(p + 3 + k).unwrap_or(&0);
                }
            }
            p += len + 4;
        }
    }
}

impl Ui {
    pub fn new(g: &Game) -> Ui {
        let r = Renderer::new(&g.wad, &g.textures, g.firstflat, g.numflats);
        let mut ui = Ui {
            r,
            patches: HashMap::new(),
            stbg: vec![0; SCREENWIDTH * 32],
            backscreen: vec![0; SCREENWIDTH * 168],
            cur_palette: 0,
            st_palette: -1,
            st_firsttime: true,
            fullscreen: false,
            old_arms: [-1; 6],
            old_face: -1,
            old_keys: [-1; 3],
            old_armsbg: -1,
            oldgamestate: None,
            viewactivestate: false,
            menuactivestate: false,
            inhelpscreens: false,
            inhelpscreensstate: false,
            borderdrawcount: 3,
            setsizeneeded: false,
            setblocks: 9,
            setdetail: 0,
            gamma: 0,
            wipe: None,
            fonth: 7,
        };
        ui.oldgamestate = Some(GameState::DemoScreen);
        if let Some(l) = ui.lump(g, "STCFN033") {
            ui.fonth = patch_dims(g.wad.lump(l)).1;
        }
        ui
    }

    pub fn lump(&mut self, g: &Game, name: &str) -> Option<usize> {
        if let Some(v) = self.patches.get(name) {
            return *v;
        }
        let v = g.wad.check_num(name);
        self.patches.insert(name.to_string(), v);
        v
    }

    pub fn patch<'a>(&mut self, g: &'a Game, name: &str) -> &'a [u8] {
        match self.lump(g, name) {
            Some(l) => g.wad.lump(l),
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", name)),
        }
    }

    pub fn draw(&mut self, g: &Game, name: &str, x: i32, y: i32) {
        let d = self.patch(g, name);
        draw_patch_buf(&mut self.r.screen, SCREENWIDTH, SCREENHEIGHT, d, x, y, false);
    }

    pub fn draw_flip(&mut self, g: &Game, name: &str, x: i32, y: i32) {
        let d = self.patch(g, name);
        draw_patch_buf(&mut self.r.screen, SCREENWIDTH, SCREENHEIGHT, d, x, y, true);
    }

    pub fn width_of(&mut self, g: &Game, name: &str) -> i32 { patch_dims(self.patch(g, name)).0 }
    pub fn height_of(&mut self, g: &Game, name: &str) -> i32 { patch_dims(self.patch(g, name)).1 }

    fn font_char(&self, c: char) -> Option<String> {
        let c = c.to_ascii_uppercase() as u32;
        if (33..=95).contains(&c) {
            Some(format!("STCFN{:03}", c))
        } else {
            None
        }
    }

    pub fn text_width(&mut self, g: &Game, s: &str) -> i32 {
        let mut w = 0;
        for c in s.chars() {
            match self.font_char(c) {
                Some(n) => w += self.width_of(g, &n),
                None => w += 4,
            }
        }
        w
    }

    /// One line of text (message, chat, title): stops at the right edge.
    pub fn draw_text_line(&mut self, g: &Game, s: &str, x0: i32, y: i32) {
        let mut x = x0;
        for c in s.chars().take(80) {
            match self.font_char(c) {
                Some(n) => {
                    let w = self.width_of(g, &n);
                    if x + w > SCREENWIDTH as i32 {
                        break;
                    }
                    self.draw(g, &n, x, y);
                    x += w;
                }
                None => {
                    x += 4;
                    if x >= SCREENWIDTH as i32 {
                        break;
                    }
                }
            }
        }
    }

    /// Text with line breaks (menus, questions): each line from x0.
    pub fn draw_text_block(&mut self, g: &Game, s: &str, x0: i32, y0: i32) {
        let mut x = x0;
        let mut y = y0;
        for c in s.chars() {
            if c == '\n' {
                x = x0;
                y += self.fonth + 1;
                continue;
            }
            match self.font_char(c) {
                Some(n) => {
                    let w = self.width_of(g, &n);
                    if x + w > SCREENWIDTH as i32 {
                        break;
                    }
                    self.draw(g, &n, x, y);
                    x += w;
                }
                None => x += 4,
            }
        }
    }

    // ---------------- palette ----------------
    pub fn rgb(&self, g: &Game, out: &mut [u8]) {
        let pal = &self.r.palette[(self.cur_palette as usize * 768).min(self.r.palette.len() - 768)..];
        let gt = &crate::tables::GAMMATABLE[self.gamma];
        let _ = g;
        for (i, &c) in self.r.screen.iter().enumerate() {
            let p = c as usize * 3;
            out[i * 3] = gt[pal[p] as usize] & !3;
            out[i * 3 + 1] = gt[pal[p + 1] as usize] & !3;
            out[i * 3 + 2] = gt[pal[p + 2] as usize] & !3;
        }
    }

    fn st_palette_stuff(&mut self, g: &Game) {
        let p = &g.players[g.consoleplayer];
        let mut cnt = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            let bzc = 12 - (p.powers[PW_STRENGTH] >> 6);
            if bzc > cnt {
                cnt = bzc;
            }
        }
        let palette = if cnt != 0 {
            ((cnt + 7) >> 3).min(7) + 1
        } else if p.bonuscount != 0 {
            ((p.bonuscount + 7) >> 3).min(3) + 9
        } else if p.powers[PW_IRONFEET] > 4 * 32 || p.powers[PW_IRONFEET] & 8 != 0 {
            13
        } else {
            0
        };
        if palette != self.st_palette {
            self.st_palette = palette;
            self.cur_palette = palette;
        }
    }

    // ---------------- status bar ----------------
    fn copy_bg(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for yy in y.max(168)..(y + h).min(200) {
            for xx in x.max(0)..(x + w).min(320) {
                self.r.screen[yy as usize * 320 + xx as usize] = self.stbg[(yy - 168) as usize * 320 + xx as usize];
            }
        }
    }

    fn st_refresh_background(&mut self, g: &Game) {
        if self.lump(g, "STBAR").is_some() {
            let d = self.patch(g, "STBAR");
            draw_patch_buf(&mut self.stbg, 320, 32, d, 0, 0, false);
        } else {
            let d = self.patch(g, "STMBARL");
            draw_patch_buf(&mut self.stbg, 320, 32, d, 0, 0, false);
            let d = self.patch(g, "STMBARR");
            draw_patch_buf(&mut self.stbg, 320, 32, d, 104, 0, false);
        }
        if g.netgame {
            let n = format!("STFB{}", g.consoleplayer_at_start);
            let d = self.patch(g, &n);
            draw_patch_buf(&mut self.stbg, 320, 32, d, 143, 0, false);
        }
        self.r.screen[168 * 320..].copy_from_slice(&self.stbg);
    }

    fn st_num(&mut self, g: &Game, x: i32, y: i32, mut num: i32, digits: i32, big: bool) {
        let prefix = if big { "STTNUM" } else { "STYSNUM" };
        let (w, h, _, _) = patch_dims(self.patch(g, &format!("{}0", prefix)));
        let neg = num < 0;
        if neg {
            if digits == 2 && num < -9 {
                num = -9;
            } else if digits == 3 && num < -99 {
                num = -99;
            }
            num = -num;
        }
        let x0 = x - digits * w;
        self.copy_bg(x0, y, w * digits, h);
        if num == 1994 {
            return;
        }
        let mut x = x;
        if num == 0 {
            self.draw(g, &format!("{}0", prefix), x - w, y);
        }
        let mut d = digits;
        while num != 0 && d > 0 {
            x -= w;
            self.draw(g, &format!("{}{}", prefix, num % 10), x, y);
            num /= 10;
            d -= 1;
        }
        if neg && self.lump(g, "STTMINUS").is_some() {
            self.draw(g, "STTMINUS", x - 8, y);
        }
    }

    fn face_name(i: i32) -> String {
        if i == ST_GODFACE {
            return "STFGOD0".into();
        }
        if i == ST_DEADFACE {
            return "STFDEAD0".into();
        }
        let p = i / 8;
        match i % 8 {
            0..=2 => format!("STFST{}{}", p, i % 8),
            3 => format!("STFTR{}0", p),
            4 => format!("STFTL{}0", p),
            5 => format!("STFOUCH{}", p),
            6 => format!("STFEVL{}", p),
            _ => format!("STFKILL{}", p),
        }
    }

    fn key_name(i: i32) -> String { format!("STKEYS{}", i) }

    fn multicon(&mut self, g: &Game, refresh: bool, old: i32, new: i32, x: i32, y: i32, name: &dyn Fn(i32) -> String) -> i32 {
        if (old != new || refresh) && new != -1 {
            if old != -1 {
                let (w, h, lo, to) = patch_dims(self.patch(g, &name(old)));
                self.copy_bg(x - lo, y - to, w, h);
            }
            self.draw(g, &name(new), x, y);
            return new;
        }
        old
    }

    fn st_drawer(&mut self, g: &Game, fullscreen: bool, refresh: bool) {
        let statusbaron = !fullscreen || g.automapactive;
        self.st_firsttime = self.st_firsttime || refresh;
        self.st_palette_stuff(g);
        let refresh = self.st_firsttime;
        if refresh {
            self.st_firsttime = false;
            if statusbaron {
                self.st_refresh_background(g);
            }
        }
        if !statusbaron {
            return;
        }
        let p = &g.players[g.consoleplayer];
        let dm = g.deathmatch != 0;
        // ready ammo
        let am = g.info.weaponinfo[p.readyweapon as usize].ammo;
        let ready = if am < 0 || am >= 4 { 1994 } else { p.ammo[am as usize] };
        self.st_num(g, 44, 171, ready, 3, true);
        let ys = [173, 179, 191, 185];
        for i in 0..4 {
            self.st_num(g, 288, ys[i], p.ammo[i], 3, false);
            self.st_num(g, 314, ys[i], p.maxammo[i], 3, false);
        }
        if refresh {
            self.draw(g, "STTPRCNT", 90, 171);
        }
        self.st_num(g, 90, 171, p.health, 3, true);
        if refresh {
            self.draw(g, "STTPRCNT", 221, 171);
        }
        self.st_num(g, 221, 171, p.armorpoints, 3, true);
        // arms background
        if !dm {
            if self.old_armsbg != 1 || refresh {
                self.draw(g, "STARMS", 104, 168);
                self.old_armsbg = 1;
            }
            for i in 0..6 {
                let v = p.weaponowned[i + 1] as i32;
                let ii = i as i32;
                let nm = move |v: i32| if v != 0 { format!("STYSNUM{}", ii + 2) } else { format!("STGNUM{}", ii + 2) };
                self.old_arms[i] = self.multicon(g, refresh, self.old_arms[i], v, 111 + (i as i32 % 3) * 12, 172 + (i as i32 / 3) * 10, &nm);
            }
        }
        let f = g.st.faceindex;
        self.old_face = self.multicon(g, refresh, self.old_face, f, 143, 168, &Self::face_name);
        for i in 0..3 {
            let k = g.st.keyboxes[i];
            self.old_keys[i] = self.multicon(g, refresh, self.old_keys[i], k, 239, 171 + 10 * i as i32, &Self::key_name);
        }
        if dm {
            self.st_num(g, 138, 171, g.st.frags, 2, true);
        }
    }

    /// The local player's body was created (ST_Start).
    fn st_start(&mut self) {
        self.st_firsttime = true;
        self.st_palette = -1;
        self.cur_palette = 0;
        self.old_arms = [-1; 6];
        self.old_face = -1;
        self.old_keys = [-1; 3];
        self.old_armsbg = -1;
    }

    // ---------------- border ----------------
    fn fill_back_screen(&mut self, g: &Game) {
        if self.r.scaledviewwidth == 320 {
            return;
        }
        let name = if g.is_commercial() { "GRNROCK" } else { "FLOOR7_2" };
        let flat: Vec<u8> = match g.wad.check_num(name) {
            Some(l) => g.wad.lump(l).to_vec(),
            None => vec![0; 4096],
        };
        for y in 0..168usize {
            for x in 0..320usize {
                self.backscreen[y * 320 + x] = *flat.get(((y & 63) << 6) + (x & 63)).unwrap_or(&0);
            }
        }
        let vx = self.r.viewwindowx;
        let vy = self.r.viewwindowy;
        let sw = self.r.scaledviewwidth;
        let vh = self.r.viewheight;
        let mut put = |ui: &mut Ui, n: &str, x: i32, y: i32| {
            let d = ui.patch(g, n);
            draw_patch_buf(&mut ui.backscreen, 320, 168, d, x, y, false);
        };
        let mut x = 0;
        while x < sw {
            put(self, "BRDR_T", vx + x, vy - 8);
            put(self, "BRDR_B", vx + x, vy + vh);
            x += 8;
        }
        let mut y = 0;
        while y < vh {
            put(self, "BRDR_L", vx - 8, vy + y);
            put(self, "BRDR_R", vx + sw, vy + y);
            y += 8;
        }
        put(self, "BRDR_TL", vx - 8, vy - 8);
        put(self, "BRDR_TR", vx + sw, vy - 8);
        put(self, "BRDR_BL", vx - 8, vy + vh);
        put(self, "BRDR_BR", vx + sw, vy + vh);
    }

    fn video_erase(&mut self, ofs: usize, count: usize) {
        for i in ofs..(ofs + count).min(320 * 168) {
            self.r.screen[i] = self.backscreen[i];
        }
    }

    fn draw_view_border(&mut self) {
        if self.r.scaledviewwidth == 320 {
            return;
        }
        let vx = self.r.viewwindowx as usize;
        let vy = self.r.viewwindowy as usize;
        let sw = self.r.scaledviewwidth as usize;
        let vh = self.r.viewheight as usize;
        for y in 0..168usize {
            if y < vy || y >= vy + vh {
                self.video_erase(y * 320, 320);
            } else {
                self.video_erase(y * 320, vx);
                self.video_erase(y * 320 + vx + sw, 320 - vx - sw);
            }
        }
    }

    fn hu_erase_line(&mut self, y0: i32) {
        let lh = self.fonth + 1;
        let vx = self.r.viewwindowx as usize;
        let vy = self.r.viewwindowy;
        for y in y0..y0 + lh {
            if y < 0 || y >= 168 {
                continue;
            }
            let ofs = y as usize * 320;
            if y < vy || y >= vy + self.r.viewheight {
                self.video_erase(ofs, 320);
            } else {
                self.video_erase(ofs, vx);
                // uses the view width in view columns (wrong in low detail, kept)
                self.video_erase(ofs + vx + self.r.viewwidth as usize, vx);
            }
        }
    }

    // ---------------- the whole picture ----------------
    /// D_Display. Returns true if the picture begins with a melt (self.wipe is then set up).
    pub fn display(&mut self, g: &mut Game, menu: &mut crate::menu::Menu) -> bool {
        if self.setsizeneeded {
            self.setsizeneeded = false;
            self.r.set_view_size(self.setblocks, self.setdetail);
            self.oldgamestate = None;
            self.borderdrawcount = 3;
        }
        if g.statusbar_reset {
            g.statusbar_reset = false;
            self.st_start();
        }
        if g.am_request_st_refresh {
            g.am_request_st_refresh = false;
            self.st_firsttime = true;
        }
        let wipe = g.wipegamestate != Some(g.gamestate) || g.force_wipe;
        g.force_wipe = false;
        let old = if wipe { Some(self.r.screen.clone()) } else { None };
        let level = g.gamestate == GameState::Level;
        let narrow = self.r.scaledviewwidth != 320;
        if level && g.gametic != 0 && !g.automapactive && narrow {
            // §0.5: message line and chat line, whether a chat is open or not
            self.hu_erase_line(0);
            self.hu_erase_line(self.fonth + 1);
        }
        match g.gamestate {
            GameState::Level => {
                if g.gametic != 0 {
                    if g.automapactive {
                        crate::automap::draw(self, g);
                    }
                    let vh200 = self.r.viewheight == 200;
                    let mut redrawsbar = wipe || (!vh200 && self.fullscreen);
                    if self.inhelpscreensstate && !self.inhelpscreens {
                        redrawsbar = true;
                    }
                    self.st_drawer(g, vh200, redrawsbar);
                    self.fullscreen = vh200;
                }
            }
            GameState::Intermission => self.wi_drawer(g),
            GameState::Finale => self.f_drawer(g),
            GameState::DemoScreen => {
                let n = g.title.pagename.clone();
                if !n.is_empty() {
                    self.draw(g, &n, 0, 0);
                }
            }
        }
        if level && !g.automapactive && g.gametic != 0 {
            let wp: *const Wad = &g.wad;
            self.r.render_player_view(g, wp);
        }
        if level && g.gametic != 0 {
            // HU_Drawer
            if g.hu.message_on {
                let m = g.hu.message.clone();
                self.draw_text_line(g, &m, 0, 0);
            }
            if g.hu.chat_on {
                let m = format!("{}_", g.hu.chat_line);
                let y = self.fonth + 1;
                self.draw_text_line(g, &m, 0, y);
            }
            if g.automapactive {
                let t = g.hu.title.clone();
                let y = 167 - self.fonth;
                self.draw_text_line(g, &t, 0, y);
            }
        }
        if Some(g.gamestate) != self.oldgamestate && !level {
            self.cur_palette = 0;
            self.st_palette = -1;
        }
        let first_level_picture = level && self.oldgamestate != Some(GameState::Level);
        if first_level_picture {
            self.fill_back_screen(g);
        }
        if level && !g.automapactive && narrow {
            // §0.5: menu open or just closed, first picture after the automap was closed with its key,
            // first picture of a level after another kind of screen, and every picture in which the
            // mark "automap hides the view" is set
            if g.menuactive || self.menuactivestate || g.am_closed_by_key || first_level_picture || !g.viewactive {
                self.borderdrawcount = 3;
            }
            if self.borderdrawcount != 0 {
                self.draw_view_border();
                self.borderdrawcount -= 1;
            }
        }
        self.menuactivestate = g.menuactive;
        self.viewactivestate = g.viewactive;
        g.am_closed_by_key = false;
        self.inhelpscreensstate = self.inhelpscreens;
        self.oldgamestate = Some(g.gamestate);
        g.wipegamestate = Some(g.gamestate);
        if g.paused {
            let y = if g.automapactive { 4 } else { self.r.viewwindowy + 4 };
            let x = self.r.viewwindowx + (self.r.scaledviewwidth - 68) / 2;
            self.draw(g, "M_PAUSE", x, y);
        }
        self.inhelpscreens = false;
        menu.drawer(self, g);
        if let Some(old) = old {
            // the melt: 320 display draws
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
            y.truncate(160);
            let new = self.r.screen.clone();
            self.r.screen.copy_from_slice(&old);
            self.wipe = Some(Melt { old, new, y });
            return true;
        }
        false
    }

    /// One step of the melt; returns true when nothing changed (done).
    pub fn melt_step(&mut self, ticks: i32) -> bool {
        let Some(m) = self.wipe.as_mut() else { return true };
        let mut done = true;
        for _ in 0..ticks.max(1) {
            for i in 0..160 {
                if m.y[i] < 0 {
                    m.y[i] += 1;
                    done = false;
                } else if m.y[i] < 200 {
                    let dy = if m.y[i] < 16 { m.y[i] + 1 } else { 8 };
                    m.y[i] = (m.y[i] + dy).min(200);
                    done = false;
                }
            }
        }
        // compose
        for i in 0..160 {
            let v = m.y[i].max(0) as usize;
            for x in [2 * i, 2 * i + 1] {
                for yy in 0..200usize {
                    self.r.screen[yy * 320 + x] = if yy < v { m.new[yy * 320 + x] } else { m.old[(yy - v) * 320 + x] };
                }
            }
        }
        if done {
            let m = self.wipe.take().unwrap();
            self.r.screen.copy_from_slice(&m.new);
        }
        done
    }

    // ---------------- intermission ----------------
    fn wi_num(&mut self, g: &Game, mut x: i32, y: i32, mut n: i32, mut digits: i32) -> i32 {
        let fw = self.width_of(g, "WINUM0");
        if digits < 0 {
            if n == 0 {
                digits = 1;
            } else {
                digits = 0;
                let mut t = n;
                while t != 0 {
                    t /= 10;
                    digits += 1;
                }
            }
        }
        let neg = n < 0;
        if neg {
            n = -n;
        }
        if n == 1994 {
            return 0;
        }
        while digits > 0 {
            digits -= 1;
            x -= fw;
            self.draw(g, &format!("WINUM{}", n % 10), x, y);
            n /= 10;
        }
        if neg && self.lump(g, "WIMINUS").is_some() {
            x -= 8;
            self.draw(g, "WIMINUS", x, y);
        }
        x
    }

    fn wi_percent(&mut self, g: &Game, x: i32, y: i32, p: i32) {
        if p < 0 {
            return;
        }
        self.draw(g, "WIPCNT", x, y);
        self.wi_num(g, x, y, p, -1);
    }

    fn wi_time(&mut self, g: &Game, mut x: i32, y: i32, t: i32) {
        if t < 0 {
            return;
        }
        if t <= 61 * 59 {
            let cw = self.width_of(g, "WICOLON");
            let mut div = 1;
            loop {
                let n = (t / div) % 60;
                x = self.wi_num(g, x, y, n, 2) - cw;
                div *= 60;
                if div == 60 || t / div != 0 {
                    self.draw(g, "WICOLON", x, y);
                }
                if t / div == 0 {
                    break;
                }
            }
        } else {
            let w = self.width_of(g, "WISUCKS");
            self.draw(g, "WISUCKS", x - w, y);
        }
    }

    fn lname(g: &Game, n: i32) -> String {
        if g.is_commercial() {
            format!("CWILV{:02}", n)
        } else {
            format!("WILV{}{}", g.wminfo.epsd, n)
        }
    }

    fn wi_draw_lf(&mut self, g: &Game) {
        let mut y = 2;
        let last = g.wminfo.last;
        if !g.is_commercial() || last < 32 {
            let n = Self::lname(g, last);
            let (w, h, _, _) = patch_dims(self.patch(g, &n));
            self.draw(g, &n, (320 - w) / 2, y);
            y += (5 * h) / 4;
            let fw = self.width_of(g, "WIF");
            self.draw(g, "WIF", (320 - fw) / 2, y);
        } else if last == 32 {
            let fw = self.width_of(g, "WIF");
            self.draw(g, "WIF", (320 - fw) / 2, y);
        } else {
            crate::fatal(&format!("WI_drawLF: Bad map number {}", last));
        }
    }

    fn wi_draw_el(&mut self, g: &Game) {
        let mut y = 2;
        let ew = self.width_of(g, "WIENTER");
        self.draw(g, "WIENTER", (320 - ew) / 2, y);
        let n = Self::lname(g, g.wminfo.next);
        let (w, h, _, _) = patch_dims(self.patch(g, &n));
        y += (5 * h) / 4;
        self.draw(g, &n, (320 - w) / 2, y);
    }

    fn wi_on_lnode(&mut self, g: &Game, n: i32, names: &[&str]) {
        const LNODES: [[(i32, i32); 9]; 3] = [
            [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
            [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
            [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
        ];
        let e = g.wminfo.epsd as usize;
        if e > 2 || !(0..9).contains(&n) {
            return;
        }
        let (px, py) = LNODES[e][n as usize];
        for nm in names {
            let (w, h, lo, to) = patch_dims(self.patch(g, nm));
            let left = px - lo;
            let top = py - to;
            if left >= 0 && left + w < 320 && top >= 0 && top + h < 200 {
                self.draw(g, nm, px, py);
                return;
            }
        }
    }

    fn wi_drawer(&mut self, g: &mut Game) {
        // background
        let bg = if g.is_commercial() || g.wminfo.epsd > 2 { "INTERPIC".to_string() } else { format!("WIMAP{}", g.wminfo.epsd) };
        self.draw(g, &bg, 0, 0);
        // animations
        if !g.is_commercial() && g.wminfo.epsd <= 2 {
            let t = anim_table(g.wminfo.epsd);
            for (i, a) in t.iter().enumerate() {
                if i >= g.wi.anims.len() {
                    break;
                }
                let ctr = g.wi.anims[i].ctr;
                if ctr >= 0 {
                    let idx = if g.wminfo.epsd == 1 && i == 8 { 4 } else { i };
                    let n = format!("WIA{}{:02}{:02}", g.wminfo.epsd, idx, ctr);
                    self.draw(g, &n, a.2, a.3);
                }
            }
        }
        match g.wi.stage {
            WiStage::StatCount => match g.wi.mode {
                2 => self.wi_draw_dm(g),
                1 => self.wi_draw_coop(g),
                _ => self.wi_draw_sp(g),
            },
            WiStage::ShowNextLoc | WiStage::NoState => {
                if g.wi.stage == WiStage::NoState {
                    g.wi.pointeron = true;
                }
                if !g.is_commercial() {
                    if g.wminfo.epsd > 2 {
                        self.wi_draw_el(g);
                        return;
                    }
                    let last = if g.wminfo.last == 8 { g.wminfo.next - 1 } else { g.wminfo.last };
                    for i in 0..=last {
                        self.wi_on_lnode(g, i, &["WISPLAT"]);
                    }
                    if g.wminfo.didsecret {
                        self.wi_on_lnode(g, 8, &["WISPLAT"]);
                    }
                    if g.wi.pointeron {
                        self.wi_on_lnode(g, g.wminfo.next, &["WIURH0", "WIURH1"]);
                    }
                }
                if !g.is_commercial() || g.wminfo.next != 30 {
                    self.wi_draw_el(g);
                }
            }
        }
    }

    fn wi_draw_sp(&mut self, g: &Game) {
        let lh = (3 * self.height_of(g, "WINUM0")) / 2;
        self.wi_draw_lf(g);
        self.draw(g, "WIOSTK", 50, 50);
        self.wi_percent(g, 270, 50, g.wi.cnt_kills[0]);
        self.draw(g, "WIOSTI", 50, 50 + lh);
        self.wi_percent(g, 270, 50 + lh, g.wi.cnt_items[0]);
        self.draw(g, "WISCRT2", 50, 50 + 2 * lh);
        self.wi_percent(g, 270, 50 + 2 * lh, g.wi.cnt_secret[0]);
        self.draw(g, "WITIME", 16, 168);
        self.wi_time(g, 144, 168, g.wi.cnt_time);
        if g.wminfo.epsd < 3 {
            self.draw(g, "WIPAR", 176, 168);
            self.wi_time(g, 304, 168, g.wi.cnt_par);
        }
    }

    fn wi_draw_coop(&mut self, g: &Game) {
        let pwidth = self.width_of(g, "WIPCNT");
        self.wi_draw_lf(g);
        let star_w = self.width_of(g, "STFST01");
        let statsx = 32 + star_w / 2 + if g.wi.dofrags { 0 } else { 32 };
        let kw = self.width_of(g, "WIOSTK");
        self.draw(g, "WIOSTK", statsx + 64 - kw, 50);
        let items = if self.lump(g, "WIOBJ").is_some() { "WIOBJ" } else { "WIOSTI" };
        let iw = self.width_of(g, items);
        self.draw(g, items, statsx + 128 - iw, 50);
        let sw = self.width_of(g, "WIOSTS");
        self.draw(g, "WIOSTS", statsx + 192 - sw, 50);
        if g.wi.dofrags {
            let fw = self.width_of(g, "WIFRGS");
            self.draw(g, "WIFRGS", statsx + 256 - fw, 50);
        }
        let mut y = 50 + self.height_of(g, "WIOSTK");
        for i in 0..4 {
            if !g.playeringame[i] {
                continue;
            }
            let mut x = statsx;
            let pn = format!("STPB{}", i);
            let pw = self.width_of(g, &pn);
            self.draw(g, &pn, x - pw, y);
            if i == g.consoleplayer {
                self.draw(g, "STFST01", x - pw, y);
            }
            x += 64;
            self.wi_percent(g, x - pwidth, y + 10, g.wi.cnt_kills[i]);
            x += 64;
            self.wi_percent(g, x - pwidth, y + 10, g.wi.cnt_items[i]);
            x += 64;
            self.wi_percent(g, x - pwidth, y + 10, g.wi.cnt_secret[i]);
            x += 64;
            if g.wi.dofrags {
                self.wi_num(g, x, y + 10, g.wi.cnt_frags[i], -1);
            }
            y += 33;
        }
    }

    fn wi_draw_dm(&mut self, g: &Game) {
        self.wi_draw_lf(g);
        let tw = self.width_of(g, "WIMSTT");
        self.draw(g, "WIMSTT", 269 - tw / 2, 45);
        self.draw(g, "WIKILRS", 10, 100);
        self.draw(g, "WIVCTMS", 5, 50);
        let mut x = 82;
        let mut y = 68;
        for i in 0..4 {
            if g.playeringame[i] {
                let pn = format!("STPB{}", i);
                let pw = self.width_of(g, &pn);
                self.draw(g, &pn, x - pw / 2, 35);
                self.draw(g, &pn, 42 - pw / 2, y);
                if i == g.consoleplayer {
                    self.draw(g, "STFDEAD0", x - pw / 2, 35);
                    self.draw(g, "STFST01", 42 - pw / 2, y);
                }
            }
            x += 40;
            y += 33;
        }
        let w = self.width_of(g, "WINUM0");
        let mut y = 78;
        for i in 0..4 {
            let mut x = 82;
            if g.playeringame[i] {
                for j in 0..4 {
                    if g.playeringame[j] {
                        self.wi_num(g, x + w, y, g.wi.dm_frags[i][j], 2);
                    }
                    x += 40;
                }
                self.wi_num(g, 269 + w, y, g.wi.dm_totals[i], 2);
            }
            y += 33;
        }
    }

    // ---------------- finale ----------------
    fn f_drawer(&mut self, g: &mut Game) {
        match g.fin.stage {
            2 => self.cast_drawer(g),
            0 => self.text_write(g),
            _ => {
                match g.gameepisode {
                    1 => {
                        let n = if g.version >= Version::Ultimate { "CREDIT" } else { "HELP2" };
                        self.draw(g, n, 0, 0);
                    }
                    2 => self.draw(g, "VICTORY2", 0, 0),
                    3 => self.bunny_scroll(g),
                    4 => self.draw(g, "ENDPIC", 0, 0),
                    _ => {}
                }
            }
        }
    }

    fn text_write(&mut self, g: &Game) {
        let flat: Vec<u8> = match g.wad.check_num(&g.fin.flat) {
            Some(l) => g.wad.lump(l).to_vec(),
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", g.fin.flat)),
        };
        for y in 0..200usize {
            for x in 0..320usize {
                self.r.screen[y * 320 + x] = *flat.get(((y & 63) << 6) + (x & 63)).unwrap_or(&0);
            }
        }
        let mut cx = 10;
        let mut cy = 10;
        let mut count = (g.fin.count - 10) / 3;
        if count < 0 {
            count = 0;
        }
        let text = g.fin.text.clone();
        let mut it = text.chars();
        while count > 0 {
            count -= 1;
            let Some(c) = it.next() else { break };
            if c == '\n' {
                cx = 10;
                cy += 11;
                continue;
            }
            match self.font_char(c) {
                None => {
                    cx += 4;
                }
                Some(n) => {
                    let w = self.width_of(g, &n);
                    if cx + w > 320 {
                        break;
                    }
                    self.draw(g, &n, cx, cy);
                    cx += w;
                }
            }
        }
    }

    fn draw_patch_col(&mut self, d: &[u8], x: usize, col: i32) {
        let co = 8 + 4 * col as usize;
        if co + 4 > d.len() {
            return;
        }
        let mut p = rd_i32(d, co) as usize;
        loop {
            let Some(&td) = d.get(p) else { break };
            if td == 0xff {
                break;
            }
            let len = *d.get(p + 1).unwrap_or(&0) as usize;
            for k in 0..len {
                let yy = td as usize + k;
                if yy < 200 {
                    self.r.screen[yy * 320 + x] = *d.get(p + 3 + k).unwrap_or(&0);
                }
            }
            p += len + 4;
        }
    }

    fn bunny_scroll(&mut self, g: &mut Game) {
        let p1 = self.patch(g, "PFUB2");
        let p2 = self.patch(g, "PFUB1");
        let mut scrolled = 320 - (g.fin.count - 230) / 2;
        scrolled = scrolled.clamp(0, 320);
        for x in 0..320 {
            if x + scrolled < 320 {
                self.draw_patch_col(p1, x as usize, x + scrolled);
            } else {
                self.draw_patch_col(p2, x as usize, x + scrolled - 320);
            }
        }
        if g.fin.count < 1130 {
            return;
        }
        if g.fin.count < 1180 {
            self.draw(g, "END0", 108, 68);
            g.fin.laststage = 0;
            return;
        }
        let stage = ((g.fin.count - 1180) / 5).min(6);
        if stage > g.fin.laststage {
            g.start_sound(SoundOrigin::None, crate::tables::sfx::PISTOL);
            g.fin.laststage = stage;
        }
        self.draw(g, &format!("END{}", stage), 108, 68);
    }

    fn cast_drawer(&mut self, g: &Game) {
        let bg = g.info.bgflats.get("BGCASTCALL").cloned().unwrap_or_else(|| "BOSSBACK".to_string());
        self.draw(g, &bg, 0, 0);
        let name = g.text(crate::finale::CAST[g.fin.castnum].1);
        let w = self.text_width(g, &name);
        let mut cx = 160 - w / 2;
        for c in name.chars() {
            match self.font_char(c) {
                None => cx += 4,
                Some(n) => {
                    let cw = self.width_of(g, &n);
                    self.draw(g, &n, cx, 180);
                    cx += cw;
                }
            }
        }
        let st = g.info.states[g.fin.caststate as usize];
        let sprite = st.sprite as usize;
        let frame = (st.frame & 0x7fff) as usize;
        if sprite >= self.r.sprites.len() || frame >= self.r.sprites[sprite].frames.len() {
            return;
        }
        let sf = self.r.sprites[sprite].frames[frame];
        let lump = self.r.firstspritelump + sf.lump[0] as usize;
        let d = g.wad.lump(lump);
        draw_patch_buf(&mut self.r.screen, 320, 200, d, 160, 170, sf.flip[0]);
    }
}
