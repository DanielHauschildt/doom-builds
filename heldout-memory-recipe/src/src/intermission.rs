// wi_stuff.c: intermission screen
use crate::defs::*;
use crate::game::Game;
use crate::info::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum WiState { #[default] StatCount, ShowNextLoc, NoState }

#[derive(Clone, Copy, PartialEq)]
enum AnimType { Always, Random, Level }

#[derive(Clone, Copy)]
struct AnimDef { ty: AnimType, period: i32, nanims: i32, x: i32, y: i32, data1: i32, data2: i32 }

const fn ad(ty: AnimType, period: i32, nanims: i32, x: i32, y: i32, data1: i32) -> AnimDef {
    AnimDef { ty, period, nanims, x, y, data1, data2: 0 }
}
use AnimType::*;
const T3: i32 = TICRATE / 3;
static EPSD0: [AnimDef; 10] = [
    ad(Always, T3, 3, 224, 104, 0), ad(Always, T3, 3, 184, 160, 0), ad(Always, T3, 3, 112, 136, 0),
    ad(Always, T3, 3, 72, 112, 0), ad(Always, T3, 3, 88, 96, 0), ad(Always, T3, 3, 64, 48, 0),
    ad(Always, T3, 3, 192, 40, 0), ad(Always, T3, 3, 136, 16, 0), ad(Always, T3, 3, 80, 16, 0),
    ad(Always, T3, 3, 64, 24, 0),
];
static EPSD1: [AnimDef; 9] = [
    ad(Level, T3, 1, 128, 136, 1), ad(Level, T3, 1, 128, 136, 2), ad(Level, T3, 1, 128, 136, 3),
    ad(Level, T3, 1, 128, 136, 4), ad(Level, T3, 1, 128, 136, 5), ad(Level, T3, 1, 128, 136, 6),
    ad(Level, T3, 1, 128, 136, 7), ad(Level, T3, 3, 192, 144, 8), ad(Level, T3, 1, 128, 136, 8),
];
static EPSD2: [AnimDef; 6] = [
    ad(Always, T3, 3, 104, 168, 0), ad(Always, T3, 3, 40, 136, 0), ad(Always, T3, 3, 160, 96, 0),
    ad(Always, T3, 3, 104, 80, 0), ad(Always, T3, 3, 120, 32, 0), ad(Always, TICRATE / 4, 3, 40, 0, 0),
];
static LNODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

fn anims_for(epsd: i32) -> &'static [AnimDef] {
    match epsd { 0 => &EPSD0, 1 => &EPSD1, 2 => &EPSD2, _ => &[] }
}

#[derive(Default)]
pub struct Intermission {
    pub state: WiState,
    pub wbs: WbStart,
    pub acceleratestage: bool,
    pub me: usize,
    pub cnt: i32,
    pub bcnt: i32,
    pub sp_state: i32,
    pub cnt_kills: i32,
    pub cnt_items: i32,
    pub cnt_secret: i32,
    pub cnt_time: i32,
    pub cnt_par: i32,
    pub cnt_pause: i32,
    pub snl_pointeron: bool,
    pub anim_ctr: [i32; 10],
    pub anim_nexttic: [i32; 10],
}

impl Game {
    pub fn wi_start(&mut self, mut wbs: WbStart) {
        let wi = &mut self.wi;
        wi.acceleratestage = false;
        wi.cnt = 0;
        wi.bcnt = 0;
        wi.me = wbs.pnum;
        if wbs.maxkills == 0 { wbs.maxkills = 1; }
        if wbs.maxitems == 0 { wbs.maxitems = 1; }
        if wbs.maxsecret == 0 { wbs.maxsecret = 1; }
        if self.gamemode != GameMode::Retail && wbs.epsd > 2 { wbs.epsd -= 3; }
        wi.wbs = wbs;
        // only single player stats are implemented (WI_initStats)
        wi.state = WiState::StatCount;
        wi.sp_state = 1;
        wi.cnt_kills = -1;
        wi.cnt_items = -1;
        wi.cnt_secret = -1;
        wi.cnt_time = -1;
        wi.cnt_par = -1;
        wi.cnt_pause = TICRATE;
        self.wi_init_animated_back();
    }

    fn wi_init_animated_back(&mut self) {
        if self.commercial() || self.wi.wbs.epsd > 2 { return; }
        let anims = anims_for(self.wi.wbs.epsd);
        for (i, a) in anims.iter().enumerate() {
            self.wi.anim_ctr[i] = -1;
            let bcnt = self.wi.bcnt;
            self.wi.anim_nexttic[i] = match a.ty {
                Always => bcnt + 1 + (self.m_random() % a.period),
                Random => bcnt + 1 + a.data2 + (self.m_random() % a.data1),
                Level => bcnt + 1,
            };
        }
    }

    fn wi_update_animated_back(&mut self) {
        if self.commercial() || self.wi.wbs.epsd > 2 { return; }
        let anims = anims_for(self.wi.wbs.epsd);
        let bcnt = self.wi.bcnt;
        for (i, a) in anims.iter().enumerate() {
            if bcnt != self.wi.anim_nexttic[i] { continue; }
            match a.ty {
                Always => {
                    self.wi.anim_ctr[i] += 1;
                    if self.wi.anim_ctr[i] >= a.nanims { self.wi.anim_ctr[i] = 0; }
                    self.wi.anim_nexttic[i] = bcnt + a.period;
                }
                Random => {
                    self.wi.anim_ctr[i] += 1;
                    if self.wi.anim_ctr[i] == a.nanims {
                        self.wi.anim_ctr[i] = -1;
                        self.wi.anim_nexttic[i] = bcnt + a.data2 + (self.m_random() % a.data1);
                    } else {
                        self.wi.anim_nexttic[i] = bcnt + a.period;
                    }
                }
                Level => {
                    if !(self.wi.state == WiState::StatCount && i == 7) && self.wi.wbs.next == a.data1 {
                        self.wi.anim_ctr[i] += 1;
                        if self.wi.anim_ctr[i] == a.nanims { self.wi.anim_ctr[i] -= 1; }
                        self.wi.anim_nexttic[i] = bcnt + a.period;
                    }
                }
            }
        }
    }

    fn wi_check_for_accelerate(&mut self) {
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] { continue; }
            let p = &mut self.players[i];
            if p.cmd.buttons & BT_ATTACK != 0 {
                if !p.attackdown { self.wi.acceleratestage = true; }
                p.attackdown = true;
            } else {
                p.attackdown = false;
            }
            if p.cmd.buttons & BT_USE != 0 {
                if !p.usedown { self.wi.acceleratestage = true; }
                p.usedown = true;
            } else {
                p.usedown = false;
            }
        }
    }

    fn wi_init_show_next_loc(&mut self) {
        self.wi.state = WiState::ShowNextLoc;
        self.wi.acceleratestage = false;
        self.wi.cnt = 4 * TICRATE;
        self.wi_init_animated_back();
    }

    fn wi_init_no_state(&mut self) {
        self.wi.state = WiState::NoState;
        self.wi.acceleratestage = false;
        self.wi.cnt = 10;
    }

    fn wi_update_stats(&mut self) {
        self.wi_update_animated_back();
        let me = self.wi.me;
        let pl = self.wi.wbs.plyr[me];
        let wbs = self.wi.wbs;
        let kills = (pl.skills * 100) / wbs.maxkills;
        let items = (pl.sitems * 100) / wbs.maxitems;
        let secret = (pl.ssecret * 100) / wbs.maxsecret;
        if self.wi.acceleratestage && self.wi.sp_state != 10 {
            self.wi.acceleratestage = false;
            self.wi.cnt_kills = kills;
            self.wi.cnt_items = items;
            self.wi.cnt_secret = secret;
            self.wi.cnt_time = pl.stime / TICRATE;
            if wbs.partime != -1 { self.wi.cnt_par = wbs.partime / TICRATE; }
            self.s_start_sound(None, SFX_BAREXP);
            self.wi.sp_state = 10;
        }
        let bcnt = self.wi.bcnt;
        match self.wi.sp_state {
            2 => {
                self.wi.cnt_kills += 2;
                if bcnt & 3 == 0 { self.s_start_sound(None, SFX_PISTOL); }
                if self.wi.cnt_kills >= kills {
                    self.wi.cnt_kills = kills;
                    self.s_start_sound(None, SFX_BAREXP);
                    self.wi.sp_state += 1;
                }
            }
            4 => {
                self.wi.cnt_items += 2;
                if bcnt & 3 == 0 { self.s_start_sound(None, SFX_PISTOL); }
                if self.wi.cnt_items >= items {
                    self.wi.cnt_items = items;
                    self.s_start_sound(None, SFX_BAREXP);
                    self.wi.sp_state += 1;
                }
            }
            6 => {
                self.wi.cnt_secret += 2;
                if bcnt & 3 == 0 { self.s_start_sound(None, SFX_PISTOL); }
                if self.wi.cnt_secret >= secret {
                    self.wi.cnt_secret = secret;
                    self.s_start_sound(None, SFX_BAREXP);
                    self.wi.sp_state += 1;
                }
            }
            8 => {
                if bcnt & 3 == 0 { self.s_start_sound(None, SFX_PISTOL); }
                self.wi.cnt_time += 3;
                if self.wi.cnt_time >= pl.stime / TICRATE { self.wi.cnt_time = pl.stime / TICRATE; }
                self.wi.cnt_par += 3;
                if self.wi.cnt_par >= wbs.partime / TICRATE {
                    self.wi.cnt_par = wbs.partime / TICRATE;
                    if self.wi.cnt_time >= pl.stime / TICRATE {
                        self.s_start_sound(None, SFX_BAREXP);
                        self.wi.sp_state += 1;
                    }
                }
            }
            10 => {
                if self.wi.acceleratestage {
                    self.s_start_sound(None, SFX_SGCOCK);
                    if self.commercial() { self.wi_init_no_state(); } else { self.wi_init_show_next_loc(); }
                }
            }
            s if s & 1 != 0 => {
                self.wi.cnt_pause -= 1;
                if self.wi.cnt_pause == 0 {
                    self.wi.sp_state += 1;
                    self.wi.cnt_pause = TICRATE;
                }
            }
            _ => {}
        }
    }

    pub fn wi_ticker(&mut self) {
        self.wi.bcnt += 1;
        if self.wi.bcnt == 1 {
            let m = if self.commercial() { "dm2int" } else { "inter" };
            self.s_start_music(m);
        }
        self.wi_check_for_accelerate();
        match self.wi.state {
            WiState::StatCount => self.wi_update_stats(),
            WiState::ShowNextLoc => {
                self.wi_update_animated_back();
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 || self.wi.acceleratestage {
                    self.wi_init_no_state();
                } else {
                    self.wi.snl_pointeron = (self.wi.cnt & 31) < 20;
                }
            }
            WiState::NoState => {
                self.wi_update_animated_back();
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 {
                    self.g_world_done();
                }
            }
        }
    }

    // ---------------- drawing ----------------

    fn wi_lname(&self, map: i32) -> String {
        if self.commercial() { format!("CWILV{:02}", map) } else { format!("WILV{}{}", self.wi.wbs.epsd, map) }
    }

    fn wi_slam_background(&mut self) {
        let name = if self.commercial() || (self.gamemode == GameMode::Retail && self.wi.wbs.epsd >= 3) {
            "INTERPIC".to_string()
        } else {
            format!("WIMAP{}", self.wi.wbs.epsd)
        };
        self.v_draw_patch(0, 0, &name);
    }

    fn wi_draw_animated_back(&mut self) {
        if self.commercial() || self.wi.wbs.epsd > 2 { return; }
        let e = self.wi.wbs.epsd;
        for (j, a) in anims_for(e).iter().enumerate() {
            let c = self.wi.anim_ctr[j];
            if c >= 0 {
                // the "mondo hack": episode 2 anim 8 reuses anim 4's graphics
                let (jj, cc) = if e == 1 && j == 8 { (4, c) } else { (j, c) };
                self.v_draw_patch(a.x, a.y, &format!("WIA{}{:02}{:02}", e, jj, cc));
            }
        }
    }

    fn wi_draw_num(&mut self, mut x: i32, y: i32, mut n: i32, mut digits: i32) -> i32 {
        let fw = self.patch_size("WINUM0").0;
        if digits < 0 {
            if n == 0 { digits = 1; } else {
                digits = 0;
                let mut t = n;
                while t != 0 { t /= 10; digits += 1; }
            }
        }
        let neg = n < 0;
        if neg { n = -n; }
        if n == 1994 { return 0; }
        while digits > 0 {
            digits -= 1;
            x -= fw;
            self.v_draw_patch(x, y, &format!("WINUM{}", n % 10));
            n /= 10;
        }
        if neg {
            x -= 8;
            self.v_draw_patch(x, y, "WIMINUS");
        }
        x
    }

    fn wi_draw_percent(&mut self, x: i32, y: i32, p: i32) {
        if p < 0 { return; }
        self.v_draw_patch(x, y, "WIPCNT");
        self.wi_draw_num(x, y, p, -1);
    }

    fn wi_draw_time(&mut self, mut x: i32, y: i32, t: i32) {
        if t < 0 { return; }
        if t <= 61 * 59 {
            let cw = self.patch_size("WICOLON").0;
            let mut div = 1;
            loop {
                let n = (t / div) % 60;
                x = self.wi_draw_num(x, y, n, 2) - cw;
                div *= 60;
                if div == 60 || t / div != 0 {
                    self.v_draw_patch(x, y, "WICOLON");
                }
                if t / div == 0 { break; }
            }
        } else {
            let w = self.patch_size("WISUCKS").0;
            self.v_draw_patch(x - w, y, "WISUCKS");
        }
    }

    fn wi_draw_centered(&mut self, y: i32, name: &str) -> i32 {
        let (w, h) = self.patch_size(name);
        self.v_draw_patch((SCREENWIDTH as i32 - w) / 2, y, name);
        h
    }

    fn wi_draw_lf(&mut self) {
        let n = self.wi_lname(if self.commercial() { self.wi.wbs.last } else { self.wi.wbs.last });
        let n = if self.commercial() { self.wi_lname(self.wi.wbs.last) } else { n };
        let h = self.wi_draw_centered(2, &n);
        self.wi_draw_centered(2 + (5 * h) / 4, "WIF");
    }

    fn wi_draw_el(&mut self) {
        let h = self.wi_draw_centered(2, "WIENTER");
        let n = self.wi_lname(self.wi.wbs.next);
        self.wi_draw_centered(2 + (5 * h) / 4, &n);
    }

    fn wi_draw_on_lnode(&mut self, n: usize, names: &[&str]) {
        let e = self.wi.wbs.epsd as usize;
        if e > 2 || n > 8 { return; }
        let (lx, ly) = LNODES[e][n];
        for name in names {
            let Some(p) = self.wad.try_lump(name) else { continue };
            if p.len() < 8 { continue; }
            let left = lx - crate::rdata::patch_left(p);
            let top = ly - crate::rdata::patch_top(p);
            let right = left + crate::rdata::patch_width(p);
            let bottom = top + crate::rdata::patch_height(p);
            if left >= 0 && right < SCREENWIDTH as i32 && top >= 0 && bottom < SCREENHEIGHT as i32 {
                self.v_draw_patch(lx, ly, name);
                return;
            }
        }
    }

    fn wi_draw_show_next_loc(&mut self) {
        self.wi_slam_background();
        self.wi_draw_animated_back();
        if !self.commercial() {
            if self.wi.wbs.epsd > 2 {
                self.wi_draw_el();
                return;
            }
            let last = if self.wi.wbs.last == 8 { self.wi.wbs.next - 1 } else { self.wi.wbs.last };
            for i in 0..=last.max(-1) {
                self.wi_draw_on_lnode(i as usize, &["WISPLAT"]);
            }
            if self.wi.wbs.didsecret {
                self.wi_draw_on_lnode(8, &["WISPLAT"]);
            }
            if self.wi.snl_pointeron {
                let n = self.wi.wbs.next as usize;
                self.wi_draw_on_lnode(n, &["WIURH0", "WIURH1"]);
            }
        }
        if !self.commercial() || self.wi.wbs.next != 30 {
            self.wi_draw_el();
        }
    }

    pub fn wi_drawer(&mut self) {
        match self.wi.state {
            WiState::StatCount => {
                let lh = (3 * self.patch_size("WINUM0").1) / 2;
                self.wi_slam_background();
                self.wi_draw_animated_back();
                self.wi_draw_lf();
                self.v_draw_patch(50, 50, "WIOSTK");
                let (k, it, s, t, p) = (self.wi.cnt_kills, self.wi.cnt_items, self.wi.cnt_secret, self.wi.cnt_time, self.wi.cnt_par);
                self.wi_draw_percent(320 - 50, 50, k);
                self.v_draw_patch(50, 50 + lh, "WIOSTI");
                self.wi_draw_percent(320 - 50, 50 + lh, it);
                self.v_draw_patch(50, 50 + 2 * lh, "WISCRT2");
                self.wi_draw_percent(320 - 50, 50 + 2 * lh, s);
                self.v_draw_patch(16, 168, "WITIME");
                self.wi_draw_time(160 - 16, 168, t);
                if self.wi.wbs.epsd < 3 {
                    self.v_draw_patch(160 + 16, 168, "WIPAR");
                    self.wi_draw_time(320 - 16, 168, p);
                }
            }
            WiState::ShowNextLoc => self.wi_draw_show_next_loc(),
            WiState::NoState => {
                self.wi.snl_pointeron = true;
                self.wi_draw_show_next_loc();
            }
        }
    }
}
