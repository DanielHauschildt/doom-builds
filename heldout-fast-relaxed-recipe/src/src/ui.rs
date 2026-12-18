// Everything drawn besides the 3D view (chapter 10), from a snapshot (`Picture`).
use crate::assets::{rd16, rd32, Assets};
use crate::defs::*;
use crate::flow::WiState;
use crate::render::{Frame3D, Level, Renderer, SCREENHEIGHT, SCREENWIDTH};
use crate::wad::Wad;
use std::sync::Arc;

pub const FBSIZE: usize = SCREENWIDTH * SCREENHEIGHT;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Level,
    Inter,
    Finale,
    Page,
}

#[derive(Clone)]
pub struct SBarPic {
    pub ready_ammo: i32, // 1994 = nothing
    pub ammo: [i32; 4],
    pub maxammo: [i32; 4],
    pub health: i32,
    pub armor: i32,
    pub weaponowned: [bool; 9],
    pub faceindex: i32,
    pub keyboxes: [i32; 3],
    pub frags: i32,
    pub deathmatch: bool,
    pub netgame: bool,
}

#[derive(Clone)]
pub struct LevelPic {
    pub level: Arc<Level>,
    pub f3d: Frame3D,
    pub sbar: Option<SBarPic>,
    pub message: Option<String>,
}

#[derive(Clone)]
pub struct InterPic {
    pub inter: crate::flow::Inter,
    pub wminfo: WbStart,
    pub commercial: bool,
    pub deathmatch: bool,
    pub netgame: bool,
    pub playeringame: [bool; 4],
}

#[derive(Clone)]
pub struct FinalePic {
    pub stage: i32,
    pub count: i32,
    pub text: String,
    pub flat: String,
    pub episode: i32,
    pub retail: bool,
    pub cast_name: String,
    pub cast_sprite: i32,
    pub cast_frame: i32,
    pub castback: String,
}

#[derive(Clone)]
pub enum Scene {
    Level(Box<LevelPic>),
    Inter(Box<InterPic>),
    Finale(Box<FinalePic>),
    Page(Option<String>),
}

#[derive(Clone)]
pub struct Picture {
    pub gametic: i32,
    pub kind: Kind,
    pub palette: u8,
    pub paused: bool,
    /// start offsets of the melt, when this picture begins with one
    pub melt: Option<Box<[i32; 160]>>,
    pub scene: Scene,
}

pub struct Ui {
    pub wad: &'static Wad,
    pub assets: &'static Assets,
    pub r: Renderer,
    commercial: bool,
    tallnum: [usize; 10],
    tallpercent: usize,
    shortnum: [usize; 10],
    sttminus: Option<usize>,
    stbar: Option<usize>,
    stmbarl: usize,
    stmbarr: usize,
    stfb0: usize,
    starms: usize,
    arms: [[usize; 2]; 6],
    faces: Vec<usize>,
    keys: [usize; 6],
    font: [Option<usize>; 63],
    pause: Option<usize>,
    border: Option<Vec<u8>>, // cached border pattern for the current view size
    border_for: (i32, i32),
    /// empty status bar (rows 168..199)
    sbar_bg: Vec<u8>,
    /// a level picture before the view: border pattern and empty bar, zeros elsewhere
    template: Option<Vec<u8>>,
    templated: bool,
}

fn find(wad: &Wad, name: &str) -> usize {
    wad.get(name)
}

impl Ui {
    pub fn new(wad: &'static Wad, assets: &'static Assets, commercial: bool) -> Ui {
        let tallnum = std::array::from_fn(|i| find(wad, &format!("STTNUM{}", i)));
        let shortnum = std::array::from_fn(|i| find(wad, &format!("STYSNUM{}", i)));
        let arms = std::array::from_fn(|i| {
            [find(wad, &format!("STGNUM{}", i + 2)), find(wad, &format!("STYSNUM{}", i + 2))]
        });
        let mut faces = Vec::new();
        for p in 0..5 {
            for s in 0..3 {
                faces.push(find(wad, &format!("STFST{}{}", p, s)));
            }
            faces.push(find(wad, &format!("STFTR{}0", p)));
            faces.push(find(wad, &format!("STFTL{}0", p)));
            faces.push(find(wad, &format!("STFOUCH{}", p)));
            faces.push(find(wad, &format!("STFEVL{}", p)));
            faces.push(find(wad, &format!("STFKILL{}", p)));
        }
        faces.push(find(wad, "STFGOD0"));
        faces.push(find(wad, "STFDEAD0"));
        let keys = std::array::from_fn(|i| find(wad, &format!("STKEYS{}", i)));
        let font = std::array::from_fn(|i| wad.check(&format!("STCFN{:03}", i + 33)));
        let mut ui = Ui {
            wad,
            assets,
            r: Renderer::new(wad, assets),
            commercial,
            tallnum,
            tallpercent: find(wad, "STTPRCNT"),
            shortnum,
            sttminus: wad.check("STTMINUS"),
            stbar: wad.check("STBAR"),
            stmbarl: wad.check("STMBARL").unwrap_or(0),
            stmbarr: wad.check("STMBARR").unwrap_or(0),
            stfb0: wad.check("STFB0").unwrap_or(0),
            starms: find(wad, "STARMS"),
            arms,
            faces,
            keys,
            font,
            pause: wad.check("M_PAUSE"),
            border: None,
            border_for: (-1, -1),
            sbar_bg: Vec::new(),
            template: None,
            templated: false,
        };
        // the empty bar, drawn once
        let mut fb = vec![0u8; FBSIZE];
        match ui.stbar {
            Some(l) => draw_patch(&mut fb, 0, 168, wad.data(l), false),
            None => {
                draw_patch(&mut fb, 0, 168, wad.data(ui.stmbarl), false);
                draw_patch(&mut fb, 104, 168, wad.data(ui.stmbarr), false);
            }
        }
        ui.sbar_bg = fb[168 * SCREENWIDTH..].to_vec();
        ui
    }

    fn patch(&self, lump: usize) -> &'static [u8] {
        self.wad.data(lump)
    }

    fn pn(&self, name: &str) -> &'static [u8] {
        self.wad.data_by_name(name)
    }

    /// Start a picture: for levels with bar and border from the template, else from zeros.
    pub fn prepare(&mut self, pic: &Picture, fb: &mut [u8]) {
        self.templated = false;
        if let Scene::Level(lp) = &pic.scene {
            if lp.sbar.is_some() && self.r.scaledviewwidth < 320 && pic.gametic != 0 {
                if self.template.is_none() || self.border_for != (self.r.scaledviewwidth, self.r.viewheight) {
                    let mut t = vec![0u8; FBSIZE];
                    self.draw_border(&mut t);
                    t[168 * SCREENWIDTH..].copy_from_slice(&self.sbar_bg);
                    self.template = Some(t);
                }
                fb.copy_from_slice(self.template.as_ref().unwrap());
                self.templated = true;
                return;
            }
        }
        fb.fill(0);
    }

    /// Draw a complete picture into `fb` (the melt is handled by the caller).
    pub fn draw(&mut self, pic: &Picture, fb: &mut [u8]) {
        match &pic.scene {
            Scene::Level(lp) => self.draw_level(pic, lp, fb),
            Scene::Inter(ip) => self.draw_inter(ip, fb),
            Scene::Finale(fp) => self.draw_finale(fp, fb),
            Scene::Page(name) => {
                if let Some(n) = name {
                    draw_patch(fb, 0, 0, self.pn(n), false);
                }
            }
        }
        if pic.paused {
            if let Some(p) = self.pause {
                let (x, y) = if pic.kind == Kind::Level {
                    (self.r.viewwindowx + (self.r.scaledviewwidth - 68) / 2, self.r.viewwindowy + 4)
                } else {
                    ((320 - 68) / 2, 4)
                };
                draw_patch(fb, x, y, self.patch(p), false);
            }
        }
    }

    fn draw_level(&mut self, pic: &Picture, lp: &LevelPic, fb: &mut [u8]) {
        if pic.gametic == 0 {
            return;
        }
        let pu = crate::prof::Scope::new(22);
        if let Some(sb) = &lp.sbar {
            self.draw_sbar(sb, fb);
        }
        drop(pu);
        self.r.render_view(&lp.level, &lp.f3d, fb);
        let _pu = crate::prof::Scope::new(22);
        if self.r.scaledviewwidth < 320 && !self.templated {
            self.draw_border(fb);
        }
        if let Some(m) = &lp.message {
            self.draw_text_line(fb, 0, 0, m);
        }
    }

    // ---------------- border ----------------

    fn draw_border(&mut self, fb: &mut [u8]) {
        let key = (self.r.scaledviewwidth, self.r.viewheight);
        if self.border_for != key || self.border.is_none() {
            let mut b = vec![0u8; 168 * SCREENWIDTH];
            let flat = self.pn(if self.commercial { "GRNROCK" } else { "FLOOR7_2" });
            for y in 0..168 {
                for x in 0..SCREENWIDTH {
                    b[y * SCREENWIDTH + x] = *flat.get(((y & 63) << 6) + (x & 63)).unwrap_or(&0);
                }
            }
            let l = self.r.viewwindowx;
            let t = self.r.viewwindowy;
            let r = l + self.r.scaledviewwidth - 1;
            let bt = t + self.r.viewheight - 1;
            let mut full = vec![0u8; FBSIZE];
            full[..168 * SCREENWIDTH].copy_from_slice(&b);
            let mut x = l;
            while x <= r {
                draw_patch(&mut full, x, t - 8, self.pn("BRDR_T"), false);
                draw_patch(&mut full, x, bt + 1, self.pn("BRDR_B"), false);
                x += 8;
            }
            let mut y = t;
            while y <= bt {
                draw_patch(&mut full, l - 8, y, self.pn("BRDR_L"), false);
                draw_patch(&mut full, r + 1, y, self.pn("BRDR_R"), false);
                y += 8;
            }
            draw_patch(&mut full, l - 8, t - 8, self.pn("BRDR_TL"), false);
            draw_patch(&mut full, r + 1, t - 8, self.pn("BRDR_TR"), false);
            draw_patch(&mut full, l - 8, bt + 1, self.pn("BRDR_BL"), false);
            draw_patch(&mut full, r + 1, bt + 1, self.pn("BRDR_BR"), false);
            b.copy_from_slice(&full[..168 * SCREENWIDTH]);
            self.border = Some(b);
            self.border_for = key;
        }
        let b = self.border.as_ref().unwrap();
        let l = self.r.viewwindowx as usize;
        let t = self.r.viewwindowy as usize;
        let w = self.r.scaledviewwidth as usize;
        let h = self.r.viewheight as usize;
        for y in 0..168 {
            let row = y * SCREENWIDTH;
            if y < t || y >= t + h {
                fb[row..row + SCREENWIDTH].copy_from_slice(&b[row..row + SCREENWIDTH]);
            } else {
                fb[row..row + l].copy_from_slice(&b[row..row + l]);
                fb[row + l + w..row + SCREENWIDTH].copy_from_slice(&b[row + l + w..row + SCREENWIDTH]);
            }
        }
    }

    // ---------------- status bar (10 §1, drawn completely: VARIANT §1) ----------------

    fn draw_num(&self, fb: &mut [u8], x: i32, y: i32, digits: i32, num: i32, set: &[usize; 10]) {
        let w = rd16(self.patch(set[0]), 0) as i32;
        let mut num = num;
        let neg = num < 0;
        if neg {
            if digits == 2 && num < -9 {
                num = -9;
            } else if digits == 3 && num < -99 {
                num = -99;
            }
            num = -num;
        }
        if num == 1994 {
            return;
        }
        let mut x = x;
        if num == 0 {
            draw_patch(fb, x - w, y, self.patch(set[0]), false);
        }
        let mut d = digits;
        while num != 0 && d > 0 {
            d -= 1;
            x -= w;
            draw_patch(fb, x, y, self.patch(set[(num % 10) as usize]), false);
            num /= 10;
        }
        if neg {
            if let Some(m) = self.sttminus {
                draw_patch(fb, x - 8, y, self.patch(m), false);
            }
        }
    }

    fn draw_sbar(&self, sb: &SBarPic, fb: &mut [u8]) {
        if !self.templated {
            fb[168 * SCREENWIDTH..].copy_from_slice(&self.sbar_bg);
        }
        if sb.netgame {
            draw_patch(fb, 143, 168, self.patch(self.stfb0), false);
        }
        let tall = &self.tallnum;
        self.draw_num(fb, 44, 171, 3, sb.ready_ammo, tall);
        const AMMO_Y: [i32; 4] = [173, 179, 191, 185];
        for i in 0..4 {
            self.draw_num(fb, 288, AMMO_Y[i], 3, sb.ammo[i], &self.shortnum);
            self.draw_num(fb, 314, AMMO_Y[i], 3, sb.maxammo[i], &self.shortnum);
        }
        draw_patch(fb, 90, 171, self.patch(self.tallpercent), false);
        self.draw_num(fb, 90, 171, 3, sb.health, tall);
        draw_patch(fb, 221, 171, self.patch(self.tallpercent), false);
        self.draw_num(fb, 221, 171, 3, sb.armor, tall);
        if !sb.deathmatch {
            draw_patch(fb, 104, 168, self.patch(self.starms), false);
            for i in 0..6 {
                let owned = sb.weaponowned[i + 1] as usize;
                draw_patch(fb, 111 + (i as i32 % 3) * 12, 172 + (i as i32 / 3) * 10, self.patch(self.arms[i][owned]), false);
            }
        }
        if sb.faceindex >= 0 && (sb.faceindex as usize) < self.faces.len() {
            draw_patch(fb, 143, 168, self.patch(self.faces[sb.faceindex as usize]), false);
        }
        for i in 0..3 {
            let k = sb.keyboxes[i];
            if k >= 0 {
                draw_patch(fb, 239, 171 + 10 * i as i32, self.patch(self.keys[k as usize]), false);
            }
        }
        if sb.deathmatch {
            self.draw_num(fb, 138, 171, 2, sb.frags, tall);
        }
    }

    // ---------------- texts ----------------

    fn font_patch(&self, c: u8) -> Option<&'static [u8]> {
        let c = c.to_ascii_uppercase();
        if (33..=95).contains(&c) {
            self.font[(c - 33) as usize].map(|l| self.patch(l))
        } else {
            None
        }
    }

    fn draw_text_line(&self, fb: &mut [u8], x0: i32, y: i32, s: &str) {
        let mut x = x0;
        for &c in s.as_bytes().iter().take(80) {
            match self.font_patch(c) {
                Some(p) => {
                    let w = rd16(p, 0) as i32;
                    if x + w > 320 {
                        break;
                    }
                    draw_patch(fb, x, y, p, false);
                    x += w;
                }
                None => {
                    x += 4;
                    if x >= 320 {
                        break;
                    }
                }
            }
        }
    }

    // ---------------- intermission (10 §5) ----------------

    fn wi_num(&self, fb: &mut [u8], x: i32, y: i32, n: i32, digits: i32) -> i32 {
        let num0 = self.pn("WINUM0");
        let fw = rd16(num0, 0) as i32;
        let mut digits = digits;
        let mut n = n;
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
        let mut x = x;
        while digits > 0 {
            digits -= 1;
            x -= fw;
            draw_patch(fb, x, y, self.pn(&format!("WINUM{}", n % 10)), false);
            n /= 10;
        }
        if neg {
            if let Some(m) = self.wad.check("WIMINUS") {
                x -= 8;
                draw_patch(fb, x, y, self.patch(m), false);
            }
        }
        x
    }

    fn wi_percent(&self, fb: &mut [u8], x: i32, y: i32, p: i32) {
        if p < 0 {
            return;
        }
        draw_patch(fb, x, y, self.pn("WIPCNT"), false);
        self.wi_num(fb, x, y, p, -1);
    }

    fn wi_time(&self, fb: &mut [u8], x: i32, y: i32, t: i32) {
        if t < 0 {
            return;
        }
        if t <= 61 * 59 {
            let colon = self.pn("WICOLON");
            let cw = rd16(colon, 0) as i32;
            let mut div = 1;
            let mut x = x;
            loop {
                let n = (t / div) % 60;
                x = self.wi_num(fb, x, y, n, 2) - cw;
                div *= 60;
                if div == 60 || t / div != 0 {
                    draw_patch(fb, x, y, colon, false);
                }
                if t / div == 0 {
                    break;
                }
            }
        } else {
            let s = self.pn("WISUCKS");
            draw_patch(fb, x - rd16(s, 0) as i32, y, s, false);
        }
    }

    fn lname(&self, ip: &InterPic, map: i32) -> &'static [u8] {
        if ip.commercial {
            self.pn(&format!("CWILV{:02}", map))
        } else {
            self.pn(&format!("WILV{}{}", ip.wminfo.epsd, map))
        }
    }

    fn wi_draw_lf(&self, ip: &InterPic, fb: &mut [u8]) {
        let y = 2;
        let fin = self.pn("WIF");
        let last = ip.wminfo.last;
        if !ip.commercial || last < 32 {
            let ln = self.lname(ip, last);
            draw_patch(fb, (320 - rd16(ln, 0) as i32) / 2, y, ln, false);
            let y = y + (5 * rd16(ln, 2) as i32) / 4;
            draw_patch(fb, (320 - rd16(fin, 0) as i32) / 2, y, fin, false);
        } else if last == 32 {
            draw_patch(fb, (320 - rd16(fin, 0) as i32) / 2, y, fin, false);
        } else {
            crate::fatal(&format!("WI_drawLF: bad map {}", last));
        }
    }

    fn wi_draw_el(&self, ip: &InterPic, fb: &mut [u8]) {
        let ent = self.pn("WIENTER");
        draw_patch(fb, (320 - rd16(ent, 0) as i32) / 2, 2, ent, false);
        let ln = self.lname(ip, ip.wminfo.next);
        let y = 2 + (5 * rd16(ln, 2) as i32) / 4;
        draw_patch(fb, (320 - rd16(ln, 0) as i32) / 2, y, ln, false);
    }

    fn wi_background(&self, ip: &InterPic, fb: &mut [u8]) {
        let name = if ip.commercial || ip.wminfo.epsd > 2 {
            "INTERPIC".to_string()
        } else {
            format!("WIMAP{}", ip.wminfo.epsd)
        };
        draw_patch(fb, 0, 0, self.pn(&name), false);
        if ip.commercial || ip.wminfo.epsd > 2 || ip.wminfo.epsd < 0 {
            return;
        }
        let list = crate::finale::WI_ANIMS[ip.wminfo.epsd as usize];
        for (i, an) in list.iter().enumerate() {
            let Some(&(_, ctr)) = ip.inter.anims.get(i) else { break };
            if ctr >= 0 {
                let name = if ip.wminfo.epsd == 1 && i == 8 {
                    format!("WIA1{:02}{:02}", 4, ctr)
                } else {
                    format!("WIA{}{:02}{:02}", ip.wminfo.epsd, i, ctr)
                };
                draw_patch(fb, an.x, an.y, self.pn(&name), false);
            }
        }
    }

    fn draw_on_lnode(&self, ip: &InterPic, fb: &mut [u8], n: i32, pics: &[&'static [u8]]) {
        const LNODES: [[(i32, i32); 9]; 3] = [
            [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
            [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
            [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
        ];
        if n < 0 || n > 8 {
            return;
        }
        let (lx, ly) = LNODES[ip.wminfo.epsd as usize][n as usize];
        for p in pics {
            let left = lx - rd16(p, 4) as i32;
            let top = ly - rd16(p, 6) as i32;
            let right = left + rd16(p, 0) as i32;
            let bottom = top + rd16(p, 2) as i32;
            if left >= 0 && right < 320 && top >= 0 && bottom < 200 {
                draw_patch(fb, lx, ly, p, false);
                return;
            }
        }
    }

    fn draw_inter(&self, ip: &InterPic, fb: &mut [u8]) {
        let it = &ip.inter;
        match it.state {
            WiState::StatCount => {
                self.wi_background(ip, fb);
                self.wi_draw_lf(ip, fb);
                if ip.deathmatch {
                    self.wi_draw_dm(ip, fb);
                } else if ip.netgame {
                    self.wi_draw_net(ip, fb);
                } else {
                    let num0 = self.pn("WINUM0");
                    let lh = 3 * rd16(num0, 2) as i32 / 2;
                    draw_patch(fb, 50, 50, self.pn("WIOSTK"), false);
                    self.wi_percent(fb, 270, 50, it.cnt_kills[0]);
                    draw_patch(fb, 50, 50 + lh, self.pn("WIOSTI"), false);
                    self.wi_percent(fb, 270, 50 + lh, it.cnt_items[0]);
                    draw_patch(fb, 50, 50 + 2 * lh, self.pn("WISCRT2"), false);
                    self.wi_percent(fb, 270, 50 + 2 * lh, it.cnt_secret[0]);
                    draw_patch(fb, 16, 168, self.pn("WITIME"), false);
                    self.wi_time(fb, 144, 168, it.cnt_time);
                    if ip.wminfo.epsd < 3 {
                        draw_patch(fb, 176, 168, self.pn("WIPAR"), false);
                        self.wi_time(fb, 304, 168, it.cnt_par);
                    }
                }
            }
            WiState::ShowNextLoc | WiState::NoState => {
                let pointer = it.state == WiState::NoState || it.pointeron;
                self.wi_background(ip, fb);
                if !ip.commercial {
                    if ip.wminfo.epsd > 2 {
                        self.wi_draw_el(ip, fb);
                        return;
                    }
                    let last = if ip.wminfo.last == 8 { ip.wminfo.next - 1 } else { ip.wminfo.last };
                    let splat = [self.pn("WISPLAT")];
                    for i in 0..=last {
                        self.draw_on_lnode(ip, fb, i, &splat);
                    }
                    if ip.wminfo.didsecret {
                        self.draw_on_lnode(ip, fb, 8, &splat);
                    }
                    if pointer {
                        let yah = [self.pn("WIURH0"), self.pn("WIURH1")];
                        self.draw_on_lnode(ip, fb, ip.wminfo.next, &yah);
                    }
                }
                if !ip.commercial || ip.wminfo.next != 30 {
                    self.wi_draw_el(ip, fb);
                }
            }
        }
    }

    fn wi_draw_net(&self, ip: &InterPic, fb: &mut [u8]) {
        let it = &ip.inter;
        let star = self.pn("STFST01");
        let pwidth = rd16(self.pn("WIPCNT"), 0) as i32;
        let dofrags = it.dofrags != 0;
        let statsx = 32 + rd16(star, 0) as i32 / 2 + if dofrags { 0 } else { 32 };
        let kills = self.pn("WIOSTK");
        let items = match self.wad.check("WIOBJ") {
            Some(l) => self.patch(l),
            None => self.pn("WIOSTI"),
        };
        let secret = self.pn("WIOSTS");
        draw_patch(fb, statsx + 64 - rd16(kills, 0) as i32, 50, kills, false);
        draw_patch(fb, statsx + 128 - rd16(items, 0) as i32, 50, items, false);
        draw_patch(fb, statsx + 192 - rd16(secret, 0) as i32, 50, secret, false);
        if dofrags {
            let fr = self.pn("WIFRGS");
            draw_patch(fb, statsx + 256 - rd16(fr, 0) as i32, 50, fr, false);
        }
        let mut y = 50 + rd16(kills, 2) as i32;
        for i in 0..4 {
            if !ip.playeringame[i] {
                continue;
            }
            let p = self.pn(&format!("STPB{}", i));
            let mut x = statsx;
            draw_patch(fb, x - rd16(p, 0) as i32, y, p, false);
            if i == ip.wminfo.pnum {
                draw_patch(fb, x - rd16(p, 0) as i32, y, star, false);
            }
            x += 64;
            self.wi_percent(fb, x - pwidth, y + 10, it.cnt_kills[i]);
            x += 64;
            self.wi_percent(fb, x - pwidth, y + 10, it.cnt_items[i]);
            x += 64;
            self.wi_percent(fb, x - pwidth, y + 10, it.cnt_secret[i]);
            x += 64;
            if dofrags {
                self.wi_num(fb, x, y + 10, it.cnt_frags[i], -1);
            }
            y += 33;
        }
    }

    fn wi_draw_dm(&self, ip: &InterPic, fb: &mut [u8]) {
        let it = &ip.inter;
        let total = self.pn("WIMSTT");
        draw_patch(fb, 269 - rd16(total, 0) as i32 / 2, 45, total, false);
        draw_patch(fb, 10, 100, self.pn("WIKILRS"), false);
        draw_patch(fb, 5, 50, self.pn("WIVCTMS"), false);
        let star = self.pn("STFST01");
        let bstar = self.pn("STFDEAD0");
        let mut x = 82;
        let mut y = 68;
        for i in 0..4 {
            if ip.playeringame[i] {
                let p = self.pn(&format!("STPB{}", i));
                let hw = rd16(p, 0) as i32 / 2;
                draw_patch(fb, x - hw, 35, p, false);
                draw_patch(fb, 42 - hw, y, p, false);
                if i == ip.wminfo.pnum {
                    draw_patch(fb, x - hw, 35, bstar, false);
                    draw_patch(fb, 42 - hw, y, star, false);
                }
            }
            x += 40;
            y += 33;
        }
        let w = rd16(self.pn("WINUM0"), 0) as i32;
        let mut y = 78;
        for i in 0..4 {
            let mut x = 82;
            if ip.playeringame[i] {
                for j in 0..4 {
                    if ip.playeringame[j] {
                        self.wi_num(fb, x + w, y, it.dm_frags[i][j], 2);
                    }
                    x += 40;
                }
                self.wi_num(fb, 269 + w, y, it.dm_totals[i], 2);
            }
            y += 33;
        }
    }

    // ---------------- finale (10 §6) ----------------

    fn text_width(&self, s: &str) -> i32 {
        s.bytes().map(|c| self.font_patch(c).map(|p| rd16(p, 0) as i32).unwrap_or(4)).sum()
    }

    fn draw_finale(&self, fp: &FinalePic, fb: &mut [u8]) {
        match fp.stage {
            0 => {
                let flat = self.wad.data_by_name(&fp.flat);
                for y in 0..200 {
                    for x in 0..320 {
                        fb[y * 320 + x] = *flat.get(((y & 63) << 6) + (x & 63)).unwrap_or(&0);
                    }
                }
                let mut cx = 10;
                let mut cy = 10;
                let mut count = (fp.count - 10) / 3;
                if count < 0 {
                    count = 0;
                }
                for &c in fp.text.as_bytes() {
                    if count == 0 {
                        break;
                    }
                    count -= 1;
                    if c == b'\n' {
                        cx = 10;
                        cy += 11;
                        continue;
                    }
                    match self.font_patch(c) {
                        None => cx += 4,
                        Some(p) => {
                            let w = rd16(p, 0) as i32;
                            if cx + w > 320 {
                                break;
                            }
                            draw_patch(fb, cx, cy, p, false);
                            cx += w;
                        }
                    }
                }
            }
            1 => match fp.episode {
                1 => draw_patch(fb, 0, 0, self.pn(if fp.retail { "CREDIT" } else { "HELP2" }), false),
                2 => draw_patch(fb, 0, 0, self.pn("VICTORY2"), false),
                3 => self.bunny(fp, fb),
                4 => draw_patch(fb, 0, 0, self.pn("ENDPIC"), false),
                _ => {}
            },
            _ => {
                draw_patch(fb, 0, 0, self.pn(&fp.castback), false);
                let width = self.text_width(&fp.cast_name);
                let mut cx = 160 - width / 2;
                for &c in fp.cast_name.as_bytes() {
                    match self.font_patch(c) {
                        None => cx += 4,
                        Some(p) => {
                            draw_patch(fb, cx, 180, p, false);
                            cx += rd16(p, 0) as i32;
                        }
                    }
                }
                let sd = &self.assets.sprites[fp.cast_sprite as usize];
                let sf = &sd.frames[(fp.cast_frame & 0x7fff) as usize];
                let lump = sf.lump[0];
                if lump >= 0 {
                    draw_patch(fb, 160, 170, self.patch(lump as usize), sf.flip[0]);
                }
            }
        }
    }

    fn bunny(&self, fp: &FinalePic, fb: &mut [u8]) {
        let p1 = self.pn("PFUB2");
        let p2 = self.pn("PFUB1");
        let scrolled = (320 - (fp.count - 230) / 2).clamp(0, 320);
        for x in 0..320 {
            if x + scrolled < 320 {
                draw_patch_col(fb, x, p1, x + scrolled);
            } else {
                draw_patch_col(fb, x, p2, x + scrolled - 320);
            }
        }
        if fp.count < 1130 {
            return;
        }
        if fp.count < 1180 {
            draw_patch(fb, 108, 68, self.pn("END0"), false);
            return;
        }
        let stage = ((fp.count - 1180) / 5).min(6);
        draw_patch(fb, 108, 68, self.pn(&format!("END{}", stage)), false);
    }
}

/// Draw a graphic (09 §1.2).
pub fn draw_patch(fb: &mut [u8], x: i32, y: i32, p: &[u8], flip: bool) {
    let w = rd16(p, 0) as i32;
    let h = rd16(p, 2) as i32;
    let x = x - rd16(p, 4) as i32;
    let y = y - rd16(p, 6) as i32;
    if x < 0 || x + w > 320 || y < 0 || y + h > 200 {
        crate::fatal(&format!("Bad V_DrawPatch: x={} y={} w={} h={}", x, y, w, h));
    }
    for col in 0..w {
        let sc = if flip { w - 1 - col } else { col };
        let mut o = rd32(p, 8 + 4 * sc as usize) as usize;
        let dx = (x + col) as usize;
        loop {
            if o >= p.len() {
                break;
            }
            let top = p[o];
            if top == 0xff {
                break;
            }
            let len = *p.get(o + 1).unwrap_or(&0) as usize;
            let mut dy = y as usize + top as usize;
            for k in 0..len {
                if dy < 200 {
                    fb[dy * 320 + dx] = *p.get(o + 3 + k).unwrap_or(&0);
                }
                dy += 1;
            }
            o += len + 4;
        }
    }
}

/// One column of a graphic, its offsets ignored (finale scroll).
fn draw_patch_col(fb: &mut [u8], x: i32, p: &[u8], col: i32) {
    let mut o = rd32(p, 8 + 4 * col as usize) as usize;
    loop {
        if o >= p.len() || p[o] == 0xff {
            break;
        }
        let top = p[o] as usize;
        let len = *p.get(o + 1).unwrap_or(&0) as usize;
        for k in 0..len {
            let dy = top + k;
            if dy < 200 {
                fb[dy * 320 + x as usize] = *p.get(o + 3 + k).unwrap_or(&0);
            }
        }
        o += len + 4;
    }
}

/// One melt step (09 §14.2). Returns true if a band changed.
pub fn melt_step(offs: &mut [i32; 160]) -> bool {
    let mut changed = false;
    for v in offs.iter_mut() {
        if *v < 0 {
            *v += 1;
            changed = true;
        } else if *v < 200 {
            let dy = if *v < 16 { *v + 1 } else { 8 };
            *v = (*v + dy).min(200);
            changed = true;
        }
    }
    changed
}

/// Compose a melt picture from old and new.
pub fn melt_compose(out: &mut [u8], old: &[u8], new: &[u8], offs: &[i32; 160]) {
    for (b, &v) in offs.iter().enumerate() {
        let v = v.clamp(0, 200) as usize;
        let x = b * 2;
        for y in 0..v {
            let i = y * 320 + x;
            out[i] = new[i];
            out[i + 1] = new[i + 1];
        }
        for y in v..200 {
            let i = y * 320 + x;
            let j = (y - v) * 320 + x;
            out[i] = old[j];
            out[i + 1] = old[j + 1];
        }
    }
}
