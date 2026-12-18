//! One picture: D_Display (10 §0.4), title pages, intermission and finale drawing, the melt.
use crate::defs::*;
use crate::finale::*;
use crate::game::*;
use crate::render::{SCREENHEIGHT, SCREENWIDTH};
use crate::wi::*;

#[derive(Default)]
pub struct DispState {
    pub oldgamestate: Option<GameState>,
    pub wipegamestate: Option<GameState>,
    pub fullscreen: bool,
    pub menuactivestate: bool,
    pub viewactivestate: bool,
    pub inhelpscreensstate: bool,
    pub palette: i32,
    pub melt: Option<Vec<i32>>,
    pub melt_old: Vec<u8>,
    pub melt_new: Vec<u8>,
    pub laststage: i32,
    pub devlast: Option<i64>,
}

impl Game {
    /// Draws one picture into `self.r.screen`. Returns true if a melt started.
    pub fn d_display(&mut self) -> bool {
        if self.r.setsizeneeded {
            self.r_execute_set_view_size();
            self.ui.disp.oldgamestate = None;
            self.ui.border_count = 3;
        }
        let gs = self.gamestate;
        // before the first picture the kind of screen counts as "title page" (10 §0.4)
        let wipe = self.ui.force_wipe || self.ui.disp.wipegamestate.unwrap_or(GameState::DemoScreen) != gs;
        self.ui.force_wipe = false;
        if wipe { self.ui.disp.melt_old = self.r.screen.clone(); }
        if gs == GameState::Level && self.gametic != 0 { self.hu_erase(); }
        let mut redrawsbar = false;
        match gs {
            GameState::Level => {
                if self.gametic != 0 {
                    if self.automapactive { self.am_drawer(); }
                    if wipe || (self.r.viewheight != 200 && self.ui.disp.fullscreen) { redrawsbar = true; }
                    if self.ui.disp.inhelpscreensstate && !self.ui.menu_inhelp() { redrawsbar = true; }
                    let fs = self.r.viewheight == 200;
                    self.st_drawer(fs, redrawsbar);
                    self.ui.disp.fullscreen = fs;
                }
            }
            GameState::Intermission => self.wi_drawer(),
            GameState::Finale => self.f_drawer(),
            GameState::DemoScreen => {
                let p = self.pagename.clone();
                self.draw_patch(0, 0, &p);
            }
        }
        if gs == GameState::Level && !self.automapactive && self.gametic != 0 {
            let dp = self.displayplayer;
            self.r_render_player_view(dp);
        }
        if gs == GameState::Level && self.gametic != 0 { self.hu_drawer(); }
        if Some(gs) != self.ui.disp.oldgamestate && gs != GameState::Level { self.ui.disp.palette = 0; }
        if gs == GameState::Level && self.ui.disp.oldgamestate != Some(GameState::Level) {
            self.ui.disp.viewactivestate = false;
            self.fill_back_screen();
        }
        if gs == GameState::Level && !self.automapactive && self.r.scaledviewwidth != 320 {
            if self.menuactive || self.ui.disp.menuactivestate || !self.ui.disp.viewactivestate { self.ui.border_count = 3; }
            if self.ui.border_count != 0 {
                self.draw_view_border();
                self.ui.border_count -= 1;
            }
        }
        self.ui.disp.menuactivestate = self.menuactive;
        self.ui.disp.viewactivestate = self.viewactive;
        self.ui.disp.inhelpscreensstate = self.ui.menu_inhelp();
        self.ui.disp.oldgamestate = Some(gs);
        self.ui.disp.wipegamestate = Some(gs);
        if gs == GameState::Level {
            if self.ui.palette_reset { self.ui.palette_reset = false; self.ui.st.palette = -1; self.ui.disp.palette = 0; }
            let want = self.ui.st.want_palette;
            if want != self.ui.st.palette {
                self.ui.st.palette = want;
                self.ui.disp.palette = want;
            }
        }
        if self.paused {
            let y = if self.automapactive { 4 } else { self.r.viewwindowy + 4 };
            let x = self.r.viewwindowx + (self.r.scaledviewwidth - 68) / 2;
            self.draw_patch(x, y, "M_PAUSE");
        }
        self.m_drawer();
        if wipe {
            // melt: 320 display draws
            let mut y = vec![0i32; SCREENWIDTH];
            y[0] = -(self.rng.m_random() % 16);
            for i in 1..SCREENWIDTH {
                let r = (self.rng.m_random() % 3) - 1;
                y[i] = y[i - 1] + r;
                if y[i] > 0 { y[i] = 0; } else if y[i] == -16 { y[i] = -15; }
            }
            self.ui.disp.melt_new = self.r.screen.clone();
            self.ui.disp.melt = Some(y);
            return true;
        }
        false
    }

    /// One step of the melt. Returns true when done. Writes the mixed picture into `out`.
    pub fn melt_step(&mut self, ticks: i32, out: &mut Vec<u8>) -> bool {
        let y = match &mut self.ui.disp.melt { Some(y) => y, None => return true };
        let mut done = true;
        for _ in 0..ticks.max(1) {
            for i in 0..SCREENWIDTH / 2 {
                if y[i] < 0 {
                    y[i] += 1;
                    done = false;
                } else if y[i] < 200 {
                    let mut dy = if y[i] < 16 { y[i] + 1 } else { 8 };
                    if y[i] + dy >= 200 { dy = 200 - y[i]; }
                    y[i] += dy;
                    done = false;
                }
            }
        }
        out.clear();
        out.resize(SCREENWIDTH * SCREENHEIGHT, 0);
        let (old, new) = (&self.ui.disp.melt_old, &self.ui.disp.melt_new);
        for band in 0..SCREENWIDTH / 2 {
            let f = y[band].max(0) as usize;
            for x in [band * 2, band * 2 + 1] {
                for row in 0..SCREENHEIGHT {
                    out[row * SCREENWIDTH + x] = if row < f { new[row * SCREENWIDTH + x] } else { old[(row - f) * SCREENWIDTH + x] };
                }
            }
        }
        if done {
            self.ui.disp.melt = None;
            self.r.screen = self.ui.disp.melt_new.clone();
        }
        done
    }

    /// -devparm: dots in row 199 for the real tics since the last picture, drawn over everything (09 §1.3).
    pub fn dev_dots(&mut self, now: i64) {
        if !self.opts.devparm { return; }
        let tics = self.ui.disp.devlast.map_or(0, |l| (now - l).clamp(0, 20)) as usize;
        self.ui.disp.devlast = Some(now);
        for i in 0..20 {
            self.r.screen[(SCREENHEIGHT - 1) * SCREENWIDTH + i * 4] = if i < tics { 255 } else { 0 };
        }
    }

    pub fn fill_back_screen(&mut self) {
        if self.r.scaledviewwidth == 320 { return; }
        let name = if self.mode == GameMode::Commercial { "GRNROCK" } else { "FLOOR7_2" };
        let flat = self.wad.lump_name(name).to_vec();
        let mut bs = vec![0u8; SCREENWIDTH * SCREENHEIGHT];
        Game::tile_flat(&mut bs, &flat, 168);
        let (l, t) = (self.r.viewwindowx, self.r.viewwindowy);
        let (w, h) = (self.r.scaledviewwidth, self.r.viewheight);
        let pt = |g: &Game, n: &str| g.wad.lump_name(n).to_vec();
        let (top, bot, left, right) = (pt(self, "BRDR_T"), pt(self, "BRDR_B"), pt(self, "BRDR_L"), pt(self, "BRDR_R"));
        let mut x = 0;
        while x < w {
            Game::draw_patch_buf(&mut bs, &top, l + x, t - 8, false);
            Game::draw_patch_buf(&mut bs, &bot, l + x, t + h, false);
            x += 8;
        }
        let mut y = 0;
        while y < h {
            Game::draw_patch_buf(&mut bs, &left, l - 8, t + y, false);
            Game::draw_patch_buf(&mut bs, &right, l + w, t + y, false);
            y += 8;
        }
        let c = [("BRDR_TL", l - 8, t - 8), ("BRDR_TR", l + w, t - 8), ("BRDR_BL", l - 8, t + h), ("BRDR_BR", l + w, t + h)];
        for (n, x, y) in c {
            let p = pt(self, n);
            Game::draw_patch_buf(&mut bs, &p, x, y, false);
        }
        self.ui.backscreen = bs;
    }

    fn draw_view_border(&mut self) {
        if self.r.scaledviewwidth == 320 || self.ui.backscreen.is_empty() { return; }
        let bs = &self.ui.backscreen;
        for y in 0..168usize {
            for x in 0..SCREENWIDTH {
                let inside = (x as i32) >= self.r.viewwindowx && (x as i32) < self.r.viewwindowx + self.r.scaledviewwidth
                    && (y as i32) >= self.r.viewwindowy && (y as i32) < self.r.viewwindowy + self.r.viewheight;
                if !inside { self.r.screen[y * SCREENWIDTH + x] = bs[y * SCREENWIDTH + x]; }
            }
        }
    }

    // ------------------------------------------------------------ intermission
    fn wi_lname(&self, map: i32) -> String {
        if self.mode == GameMode::Commercial { format!("CWILV{:02}", map) } else { format!("WILV{}{}", self.ui.wi.epsd, map) }
    }

    fn wi_draw_num(&mut self, mut x: i32, y: i32, n: i32, digits: i32) -> i32 {
        let fw = self.patch_info_name("WINUM0").width;
        let mut digits = digits;
        if digits < 0 {
            if n == 0 { digits = 1; } else {
                digits = 0;
                let mut t = n;
                while t != 0 { t /= 10; digits += 1; }
            }
        }
        let neg = n < 0;
        let mut n = if neg { n.wrapping_neg() } else { n };
        if n == 1994 { return 0; }
        while digits > 0 {
            x -= fw;
            self.draw_patch(x, y, &format!("WINUM{}", n % 10));
            n /= 10;
            digits -= 1;
        }
        if neg && self.wad.check_num("WIMINUS").is_some() {
            x -= 8;
            self.draw_patch(x, y, "WIMINUS");
        }
        x
    }

    fn wi_draw_percent(&mut self, x: i32, y: i32, p: i32) {
        if p < 0 { return; }
        self.draw_patch(x, y, "WIPCNT");
        self.wi_draw_num(x, y, p, -1);
    }

    fn wi_draw_time(&mut self, mut x: i32, y: i32, t: i32) {
        if t < 0 { return; }
        if t <= 61 * 59 {
            let mut div = 1;
            loop {
                let n = (t / div) % 60;
                x = self.wi_draw_num(x, y, n, 2) - self.patch_info_name("WICOLON").width;
                div *= 60;
                if div == 60 || t / div != 0 { self.draw_patch(x, y, "WICOLON"); }
                if t / div == 0 { break; }
            }
        } else {
            let w = self.patch_info_name("WISUCKS").width;
            self.draw_patch(x - w, y, "WISUCKS");
        }
    }

    fn wi_slam(&mut self) {
        let bg = if self.mode == GameMode::Commercial || (self.version >= GameVersion::Ultimate && self.ui.wi.epsd == 3) || self.ui.wi.epsd > 2 {
            "INTERPIC".to_string()
        } else {
            format!("WIMAP{}", self.ui.wi.epsd)
        };
        self.draw_patch(0, 0, &bg);
        // animations
        if self.mode != GameMode::Commercial && self.ui.wi.epsd <= 2 {
            let anims = self.ui.wi.anims.clone();
            let e = self.ui.wi.epsd;
            for (i, a) in anims.iter().enumerate() {
                if a.ctr >= 0 {
                    let j = if e == 1 && i == 8 { 4 } else { i };
                    self.draw_patch(a.x, a.y, &format!("WIA{}{:02}{:02}", e, j, a.ctr));
                }
            }
        }
    }

    fn wi_draw_lf(&mut self) {
        let last = self.wminfo.last;
        let mut y = 2;
        if self.mode != GameMode::Commercial || last < 32 {
            let n = self.wi_lname(last);
            let pi = self.patch_info_name(&n);
            self.draw_patch((320 - pi.width) / 2, y, &n);
            y += (5 * pi.height) / 4;
            let w = self.patch_info_name("WIF").width;
            self.draw_patch((320 - w) / 2, y, "WIF");
        } else if last == 32 {
            let w = self.patch_info_name("WIF").width;
            self.draw_patch((320 - w) / 2, y, "WIF");
        } else {
            fatal("WI_drawLF: bad map");
        }
    }

    fn wi_draw_el(&mut self) {
        let mut y = 2;
        let w = self.patch_info_name("WIENTER").width;
        self.draw_patch((320 - w) / 2, y, "WIENTER");
        let n = self.wi_lname(self.wminfo.next);
        let pi = self.patch_info_name(&n);
        y += (5 * pi.height) / 4;
        self.draw_patch((320 - pi.width) / 2, y, &n);
    }

    fn wi_draw_on_lnode(&mut self, n: i32, names: &[&str]) {
        const LNODES: [[(i32, i32); 9]; 3] = [
            [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
            [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
            [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
        ];
        let e = self.ui.wi.epsd as usize;
        if e > 2 || n < 0 || n > 8 { return; }
        let (x, y) = LNODES[e][n as usize];
        for name in names {
            let pi = self.patch_info_name(name);
            let left = x - pi.left;
            let top = y - pi.top;
            if left >= 0 && left + pi.width < 320 && top >= 0 && top + pi.height < 200 {
                self.draw_patch(x, y, name);
                return;
            }
        }
    }

    fn wi_draw_show_next_loc(&mut self) {
        self.wi_slam();
        if self.mode != GameMode::Commercial {
            if self.ui.wi.epsd > 2 {
                self.wi_draw_el();
                return;
            }
            let last = if self.wminfo.last == 8 { self.wminfo.next - 1 } else { self.wminfo.last };
            for i in 0..=last { self.wi_draw_on_lnode(i, &["WISPLAT"]); }
            if self.wminfo.didsecret { self.wi_draw_on_lnode(8, &["WISPLAT"]); }
            if self.ui.wi.pointeron { let n = self.wminfo.next; self.wi_draw_on_lnode(n, &["WIURH0", "WIURH1"]); }
        }
        if self.mode != GameMode::Commercial || self.wminfo.next != 30 { self.wi_draw_el(); }
    }

    pub fn wi_drawer(&mut self) {
        match self.ui.wi.state {
            WiState::StatCount => {
                if self.opts.deathmatch != 0 { self.wi_draw_dm(); } else if self.opts.netgame { self.wi_draw_net(); } else { self.wi_draw_stats(); }
            }
            WiState::ShowNextLoc => self.wi_draw_show_next_loc(),
            WiState::NoState => {
                self.ui.wi.pointeron = true;
                self.wi_draw_show_next_loc();
            }
        }
    }

    fn wi_draw_stats(&mut self) {
        let lh = (3 * self.patch_info_name("WINUM0").height) / 2;
        self.wi_slam();
        self.wi_draw_lf();
        let w = self.ui.wi.clone();
        self.draw_patch(50, 50, "WIOSTK");
        self.wi_draw_percent(270, 50, w.cnt_kills[0]);
        self.draw_patch(50, 50 + lh, "WIOSTI");
        self.wi_draw_percent(270, 50 + lh, w.cnt_items[0]);
        self.draw_patch(50, 50 + 2 * lh, "WISCRT2");
        self.wi_draw_percent(270, 50 + 2 * lh, w.cnt_secret[0]);
        self.draw_patch(16, 168, "WITIME");
        self.wi_draw_time(144, 168, w.cnt_time);
        if self.wminfo.epsd < 3 {
            self.draw_patch(176, 168, "WIPAR");
            self.wi_draw_time(304, 168, w.cnt_par);
        }
    }

    fn wi_draw_net(&mut self) {
        let w = self.ui.wi.clone();
        let star = self.patch_info_name("STFST01");
        let pw = self.patch_info_name("WIPCNT").width;
        let sx = 32 + star.width / 2 + if w.dofrags == 0 { 32 } else { 0 };
        self.wi_slam();
        self.wi_draw_lf();
        let items = if self.wad.check_num("WIOBJ").is_some() { "WIOBJ" } else { "WIOSTI" };
        let hk = self.patch_info_name("WIOSTK");
        self.draw_patch(sx + 64 - hk.width, 50, "WIOSTK");
        let wi = self.patch_info_name(items).width;
        self.draw_patch(sx + 128 - wi, 50, items);
        let ws = self.patch_info_name("WIOSTS").width;
        self.draw_patch(sx + 192 - ws, 50, "WIOSTS");
        if w.dofrags != 0 {
            let wf = self.patch_info_name("WIFRGS").width;
            self.draw_patch(sx + 256 - wf, 50, "WIFRGS");
        }
        let mut y = 50 + hk.height;
        for i in 0..4 {
            if !self.wminfo.plyr[i].in_ { continue; }
            let mut x = sx;
            let pn = format!("STPB{}", i);
            let pwid = self.patch_info_name(&pn).width;
            self.draw_patch(x - pwid, y, &pn);
            if i == self.wminfo.pnum { self.draw_patch(x - pwid, y, "STFST01"); }
            x += 64;
            self.wi_draw_percent(x - pw, y + 10, w.cnt_kills[i]);
            x += 64;
            self.wi_draw_percent(x - pw, y + 10, w.cnt_items[i]);
            x += 64;
            self.wi_draw_percent(x - pw, y + 10, w.cnt_secret[i]);
            x += 64;
            if w.dofrags != 0 { self.wi_draw_num(x, y + 10, w.cnt_frags[i], -1); }
            y += 33;
        }
    }

    fn wi_draw_dm(&mut self) {
        let w = self.ui.wi.clone();
        self.wi_slam();
        self.wi_draw_lf();
        let t = self.patch_info_name("WIMSTT");
        self.draw_patch(269 - t.width / 2, 45, "WIMSTT");
        self.draw_patch(10, 100, "WIKILRS");
        self.draw_patch(5, 50, "WIVCTMS");
        for i in 0..4 {
            let x = 82 + 40 * i as i32;
            let y = 68 + 33 * i as i32;
            if self.wminfo.plyr[i].in_ {
                let pn = format!("STPB{}", i);
                let pi = self.patch_info_name(&pn);
                self.draw_patch(x - pi.width / 2, 35, &pn);
                self.draw_patch(42 - pi.width / 2, y, &pn);
                if i == self.wminfo.pnum {
                    self.draw_patch(x - pi.width / 2, 35, "STFDEAD0");
                    self.draw_patch(42 - pi.width / 2, y, "STFST01");
                }
            }
        }
        let nw = self.patch_info_name("WINUM0").width;
        for i in 0..4 {
            if !self.wminfo.plyr[i].in_ { continue; }
            let y = 68 + 33 * i as i32 + 10;
            let mut x = 82;
            for j in 0..4 {
                if self.wminfo.plyr[j].in_ { self.wi_draw_num(x + nw, y, w.dm_frags[i][j], 2); }
                x += 40;
            }
            self.wi_draw_num(269 + nw, y, w.dm_totals[i], 2);
        }
    }

    // ------------------------------------------------------------ finale
    pub fn f_drawer(&mut self) {
        let f = self.ui.finale.clone();
        match f.stage {
            FinaleStage::Cast => {
                let bg = self.bgflats.get("BGCASTCALL").cloned().unwrap_or_else(|| "BOSSBACK".into());
                self.draw_patch(0, 0, &bg);
                let name = self.txt(CASTORDER[f.castnum].1);
                let mut width = 0;
                for ch in name.chars() {
                    let c = ch.to_ascii_uppercase() as i32 - 33;
                    if c < 0 || c >= 63 { width += 4; } else { width += self.patch_info_name(&format!("STCFN{:03}", c + 33)).width; }
                }
                self.draw_text_line(160 - width / 2, 180, &name);
                let st = self.states[f.caststate as usize];
                let sd = &self.sprites[st.sprite as usize];
                if let Some(fr) = sd.frames.get((st.frame & 0x7fff) as usize) {
                    let (lump, flip) = (fr.lump[0], fr.flip[0]);
                    let l = (self.firstspritelump + lump) as usize;
                    self.draw_patch_lump(160, 170, l, flip);
                }
            }
            FinaleStage::Text => {
                let flat = match self.wad.check_num(&f.flat) { Some(l) => self.wad.lump(l).to_vec(), None => vec![0; 4096] };
                Game::tile_flat(&mut self.r.screen, &flat, 200);
                let mut cx = 10;
                let mut cy = 10;
                let count = ((f.count - 10) / 3).max(0);
                for ch in f.text.chars().take(count as usize) {
                    if ch == '\n' { cx = 10; cy += 11; continue; }
                    let c = ch.to_ascii_uppercase() as i32 - 33;
                    if c < 0 || c >= 63 { cx += 4; continue; }
                    let name = format!("STCFN{:03}", c + 33);
                    let w = self.patch_info_name(&name).width;
                    if cx + w > 320 { break; }
                    self.draw_patch(cx, cy, &name);
                    cx += w;
                }
            }
            FinaleStage::ArtScreen => match self.gameepisode {
                1 => { let n = if self.version >= GameVersion::Ultimate { "CREDIT" } else { "HELP2" }; self.draw_patch(0, 0, n); }
                2 => self.draw_patch(0, 0, "VICTORY2"),
                3 => self.bunny_scroll(),
                4 => self.draw_patch(0, 0, "ENDPIC"),
                _ => {}
            },
        }
    }

    fn bunny_scroll(&mut self) {
        let p1 = self.wad.lump_name("PFUB2").to_vec();
        let p2 = self.wad.lump_name("PFUB1").to_vec();
        let fc = self.ui.finale.count;
        let scrolled = (320 - (fc - 230) / 2).clamp(0, 320);
        for x in 0..320 {
            let (p, col) = if x + scrolled < 320 { (&p1, x + scrolled) } else { (&p2, x + scrolled - 320) };
            let co = 8 + 4 * col as usize;
            if co + 4 > p.len() { continue; }
            let mut ofs = u32::from_le_bytes([p[co], p[co + 1], p[co + 2], p[co + 3]]) as usize;
            while ofs < p.len() && p[ofs] != 0xff {
                let top = p[ofs] as usize;
                let len = p[ofs + 1] as usize;
                for k in 0..len {
                    let yy = top + k;
                    if yy < 200 { if let Some(&v) = p.get(ofs + 3 + k) { self.r.screen[yy * 320 + x as usize] = v; } }
                }
                ofs += len + 4;
            }
        }
        if fc < 1130 { return; }
        if fc < 1180 {
            self.draw_patch((320 - 13 * 8) / 2, (200 - 8 * 8) / 2, "END0");
            self.ui.disp.laststage = 0;
            return;
        }
        let stage = ((fc - 1180) / 5).min(6);
        if stage > self.ui.disp.laststage {
            self.start_sound(SoundOrigin::None, crate::info::SFX_PISTOL);
            self.ui.disp.laststage = stage;
        }
        self.draw_patch((320 - 13 * 8) / 2, (200 - 8 * 8) / 2, &format!("END{}", stage));
    }
}
