//! Chapter 10 §5 — intermission.
use crate::defs::*;
use crate::game::Game;
use crate::info::*;
use crate::video::patch_header;

const TICRATE: i32 = 35;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Phase { #[default] StatCount, ShowNextLoc, NoState }

#[derive(Clone, Copy, PartialEq, Eq)]
enum AnimType { Always, Level }

#[derive(Clone, Copy)]
struct AnimDef { ty: AnimType, period: i32, nanims: i32, x: i32, y: i32, data1: i32 }

const fn al(period: i32, x: i32, y: i32) -> AnimDef { AnimDef { ty: AnimType::Always, period, nanims: 3, x, y, data1: 0 } }
const fn lv(nanims: i32, x: i32, y: i32, data1: i32) -> AnimDef { AnimDef { ty: AnimType::Level, period: 11, nanims, x, y, data1 } }

const ANIMS0: [AnimDef; 10] = [
    al(11, 224, 104), al(11, 184, 160), al(11, 112, 136), al(11, 72, 112), al(11, 88, 96),
    al(11, 64, 48), al(11, 192, 40), al(11, 136, 16), al(11, 80, 16), al(11, 64, 24),
];
const ANIMS1: [AnimDef; 9] = [
    lv(1, 128, 136, 1), lv(1, 128, 136, 2), lv(1, 128, 136, 3), lv(1, 128, 136, 4), lv(1, 128, 136, 5),
    lv(1, 128, 136, 6), lv(1, 128, 136, 7), lv(3, 192, 144, 8), lv(1, 128, 136, 8),
];
const ANIMS2: [AnimDef; 6] = [al(11, 104, 168), al(11, 40, 136), al(11, 160, 96), al(11, 104, 80), al(11, 120, 32), al(8, 40, 0)];

fn anim_defs(epsd: i32) -> &'static [AnimDef] {
    match epsd { 0 => &ANIMS0, 1 => &ANIMS1, 2 => &ANIMS2, _ => &[] }
}

const LNODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

#[derive(Default)]
pub struct State {
    pub phase: Phase,
    /// Wish to hurry.
    pub accelerate: bool,
    /// Intermission clock.
    pub bcnt: i32,
    pub cnt: i32,
    pub sp_state: i32,
    pub ng_state: i32,
    pub dm_state: i32,
    pub cnt_pause: i32,
    pub cnt_kills: [i32; MAXPLAYERS],
    pub cnt_items: [i32; MAXPLAYERS],
    pub cnt_secret: [i32; MAXPLAYERS],
    pub cnt_frags: [i32; MAXPLAYERS],
    pub cnt_time: i32,
    pub cnt_par: i32,
    pub dm_frags: [[i32; MAXPLAYERS]; MAXPLAYERS],
    pub dm_totals: [i32; MAXPLAYERS],
    /// Pointer visible; kept from one intermission to the next.
    pub pointeron: bool,
    /// Animation picture (-1 = invisible) and next tic.
    pub anim_ctr: Vec<i32>,
    pub anim_next: Vec<i32>,
}

impl Game {
    fn wi_frag_sum(&self, p: usize) -> i32 {
        let mut f = 0;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && i != p { f += self.wminfo.plyr[p].frags[i]; }
        }
        f - self.wminfo.plyr[p].frags[p]
    }

    pub fn wi_start(&mut self) {
        self.st_level_end();
        let w = &mut self.wminfo;
        if w.maxkills == 0 { w.maxkills = 1; }
        if w.maxitems == 0 { w.maxitems = 1; }
        if w.maxsecret == 0 { w.maxsecret = 1; }
        let s = &mut self.ui.wi;
        s.accelerate = false;
        s.cnt = 0;
        s.bcnt = 0;
        if self.deathmatch != 0 {
            s.phase = Phase::StatCount;
            s.dm_state = 1;
            s.cnt_pause = TICRATE;
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    for j in 0..MAXPLAYERS { if self.playeringame[j] { s.dm_frags[i][j] = 0; } }
                    s.dm_totals[i] = 0;
                }
            }
        } else if self.netgame {
            s.phase = Phase::StatCount;
            s.ng_state = 1;
            s.cnt_pause = TICRATE;
            let mut dofrags = 0;
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] { continue; }
                let s = &mut self.ui.wi;
                s.cnt_kills[i] = 0;
                s.cnt_items[i] = 0;
                s.cnt_secret[i] = 0;
                s.cnt_frags[i] = 0;
                dofrags += self.wi_frag_sum(i);
            }
            // The flag of the last cooperative intermission is added in (an original mistake).
            dofrags += self.coop_frags_shown as i32;
            self.coop_frags_shown = dofrags != 0;
        } else {
            s.phase = Phase::StatCount;
            s.sp_state = 1;
            s.cnt_kills[0] = -1;
            s.cnt_items[0] = -1;
            s.cnt_secret[0] = -1;
            s.cnt_time = -1;
            s.cnt_par = -1;
            s.cnt_pause = TICRATE;
        }
        self.wi_init_animated_back();
    }

    fn wi_anims_active(&self) -> bool { self.gamemode != GameMode::Commercial && self.wminfo.epsd <= 2 && self.wminfo.epsd >= 0 }

    fn wi_init_animated_back(&mut self) {
        if !self.wi_anims_active() { return; }
        let defs = anim_defs(self.wminfo.epsd);
        self.ui.wi.anim_ctr = vec![-1; defs.len()];
        self.ui.wi.anim_next = vec![0; defs.len()];
        for (i, a) in defs.iter().enumerate() {
            let bcnt = self.ui.wi.bcnt;
            self.ui.wi.anim_next[i] = match a.ty {
                AnimType::Always => bcnt + 1 + (self.m_random() % a.period),
                AnimType::Level => bcnt + 1,
            };
        }
    }

    fn wi_update_animated_back(&mut self) {
        if !self.wi_anims_active() { return; }
        let defs = anim_defs(self.wminfo.epsd);
        let s = &mut self.ui.wi;
        if s.anim_ctr.len() != defs.len() { return; }
        for (i, a) in defs.iter().enumerate() {
            if s.bcnt != s.anim_next[i] { continue; }
            match a.ty {
                AnimType::Always => {
                    s.anim_ctr[i] += 1;
                    if s.anim_ctr[i] >= a.nanims { s.anim_ctr[i] = 0; }
                    s.anim_next[i] = s.bcnt + a.period;
                }
                AnimType::Level => {
                    if !(s.phase == Phase::StatCount && i == 7) && self.wminfo.next == a.data1 {
                        s.anim_ctr[i] += 1;
                        if s.anim_ctr[i] == a.nanims { s.anim_ctr[i] -= 1; }
                        s.anim_next[i] = s.bcnt + a.period;
                    }
                }
            }
        }
    }

    fn wi_init_show_next_loc(&mut self) {
        let s = &mut self.ui.wi;
        s.phase = Phase::ShowNextLoc;
        s.accelerate = false;
        s.cnt = 4 * TICRATE;
        self.wi_init_animated_back();
    }

    fn wi_init_no_state(&mut self) {
        let s = &mut self.ui.wi;
        s.phase = Phase::NoState;
        s.accelerate = false;
        s.cnt = 10;
    }

    fn wi_next_phase_after_stats(&mut self) {
        if self.gamemode == GameMode::Commercial { self.wi_init_no_state(); } else { self.wi_init_show_next_loc(); }
    }

    fn snd(&mut self, sfx: usize) { self.start_sound(SoundOrigin::None, sfx); }

    pub fn wi_ticker(&mut self) {
        self.ui.wi.bcnt += 1;
        if self.ui.wi.bcnt == 1 {
            let m = if self.gamemode == GameMode::Commercial { "dm2int" } else { "inter" };
            self.start_music_by_name(m, true);
        }
        // §5.2 step 2: buttons.
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] { continue; }
            let b = self.players[i].cmd.buttons;
            let p = &mut self.players[i];
            if b & BT_ATTACK != 0 {
                if !p.attackdown { self.ui.wi.accelerate = true; }
                p.attackdown = true;
            } else {
                p.attackdown = false;
            }
            if b & BT_USE != 0 {
                if !p.usedown { self.ui.wi.accelerate = true; }
                p.usedown = true;
            } else {
                p.usedown = false;
            }
        }
        match self.ui.wi.phase {
            Phase::StatCount => {
                if self.deathmatch != 0 { self.wi_update_dm_stats(); }
                else if self.netgame { self.wi_update_ng_stats(); }
                else { self.wi_update_stats(); }
            }
            Phase::ShowNextLoc => {
                self.wi_update_animated_back();
                self.ui.wi.cnt -= 1;
                if self.ui.wi.cnt == 0 || self.ui.wi.accelerate {
                    self.wi_init_no_state();
                } else {
                    self.ui.wi.pointeron = (self.ui.wi.cnt & 31) < 20;
                }
            }
            Phase::NoState => {
                self.wi_update_animated_back();
                self.ui.wi.cnt -= 1;
                if self.ui.wi.cnt == 0 { self.g_world_done(); }
            }
        }
    }

    fn wi_update_stats(&mut self) {
        self.wi_update_animated_back();
        let me = self.wminfo.pnum;
        let pl = self.wminfo.plyr[me];
        let gk = pl.skills * 100 / self.wminfo.maxkills;
        let gi = pl.sitems * 100 / self.wminfo.maxitems;
        let gs = pl.ssecret * 100 / self.wminfo.maxsecret;
        let gt = pl.stime / TICRATE;
        let gp = self.wminfo.partime / TICRATE;
        let bcnt = self.ui.wi.bcnt;
        if self.ui.wi.accelerate && self.ui.wi.sp_state != 10 {
            let s = &mut self.ui.wi;
            s.accelerate = false;
            s.cnt_kills[0] = gk;
            s.cnt_items[0] = gi;
            s.cnt_secret[0] = gs;
            s.cnt_time = gt;
            s.cnt_par = gp;
            s.sp_state = 10;
            self.snd(SFX_BAREXP);
        }
        let st = self.ui.wi.sp_state;
        if st == 2 || st == 4 || st == 6 {
            let (v, goal) = match st {
                2 => (&mut self.ui.wi.cnt_kills[0], gk),
                4 => (&mut self.ui.wi.cnt_items[0], gi),
                _ => (&mut self.ui.wi.cnt_secret[0], gs),
            };
            *v += 2;
            let reached = *v >= goal;
            if reached { *v = goal; }
            if bcnt & 3 == 0 { self.snd(SFX_PISTOL); }
            if reached {
                self.snd(SFX_BAREXP);
                self.ui.wi.sp_state += 1;
            }
        } else if st == 8 {
            if bcnt & 3 == 0 { self.snd(SFX_PISTOL); }
            let s = &mut self.ui.wi;
            s.cnt_time += 3;
            if s.cnt_time >= gt { s.cnt_time = gt; }
            s.cnt_par += 3;
            if s.cnt_par >= gp {
                s.cnt_par = gp;
                if s.cnt_time >= gt {
                    s.sp_state += 1;
                    self.snd(SFX_BAREXP);
                }
            }
        } else if st == 10 {
            if self.ui.wi.accelerate {
                self.snd(SFX_SGCOCK);
                self.wi_next_phase_after_stats();
            }
        } else if st & 1 != 0 {
            self.ui.wi.cnt_pause -= 1;
            if self.ui.wi.cnt_pause == 0 {
                self.ui.wi.sp_state += 1;
                self.ui.wi.cnt_pause = TICRATE;
            }
        }
    }

    fn wi_update_ng_stats(&mut self) {
        self.wi_update_animated_back();
        let dofrags = self.coop_frags_shown;
        let w = self.wminfo;
        let bcnt = self.ui.wi.bcnt;
        if self.ui.wi.accelerate && self.ui.wi.ng_state != 10 {
            self.ui.wi.accelerate = false;
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] { continue; }
                let fs = self.wi_frag_sum(i);
                let s = &mut self.ui.wi;
                s.cnt_kills[i] = w.plyr[i].skills * 100 / w.maxkills;
                s.cnt_items[i] = w.plyr[i].sitems * 100 / w.maxitems;
                s.cnt_secret[i] = w.plyr[i].ssecret * 100 / w.maxsecret;
                if dofrags { s.cnt_frags[i] = fs; }
            }
            self.snd(SFX_BAREXP);
            self.ui.wi.ng_state = 10;
        }
        let st = self.ui.wi.ng_state;
        if st == 2 || st == 4 || st == 6 {
            if bcnt & 3 == 0 { self.snd(SFX_PISTOL); }
            let mut still = false;
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] { continue; }
                let (v, goal) = match st {
                    2 => (&mut self.ui.wi.cnt_kills[i], w.plyr[i].skills * 100 / w.maxkills),
                    4 => (&mut self.ui.wi.cnt_items[i], w.plyr[i].sitems * 100 / w.maxitems),
                    _ => (&mut self.ui.wi.cnt_secret[i], w.plyr[i].ssecret * 100 / w.maxsecret),
                };
                *v += 2;
                if *v >= goal { *v = goal; } else { still = true; }
            }
            if !still {
                self.snd(SFX_BAREXP);
                self.ui.wi.ng_state += if st == 6 { 1 + 2 * (!dofrags) as i32 } else { 1 };
            }
        } else if st == 8 {
            if bcnt & 3 == 0 { self.snd(SFX_PISTOL); }
            let mut still = false;
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] { continue; }
                let fs = self.wi_frag_sum(i);
                let v = &mut self.ui.wi.cnt_frags[i];
                *v += 1;
                if *v >= fs { *v = fs; } else { still = true; }
            }
            if !still {
                self.snd(SFX_PLDETH);
                self.ui.wi.ng_state += 1;
            }
        } else if st == 10 {
            if self.ui.wi.accelerate {
                self.snd(SFX_SGCOCK);
                self.wi_next_phase_after_stats();
            }
        } else if st & 1 != 0 {
            self.ui.wi.cnt_pause -= 1;
            if self.ui.wi.cnt_pause == 0 {
                self.ui.wi.ng_state += 1;
                self.ui.wi.cnt_pause = TICRATE;
            }
        }
    }

    fn wi_update_dm_stats(&mut self) {
        self.wi_update_animated_back();
        let w = self.wminfo;
        let bcnt = self.ui.wi.bcnt;
        if self.ui.wi.accelerate && self.ui.wi.dm_state != 4 {
            self.ui.wi.accelerate = false;
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] { continue; }
                for j in 0..MAXPLAYERS {
                    if self.playeringame[j] { self.ui.wi.dm_frags[i][j] = w.plyr[i].frags[j]; }
                }
                self.ui.wi.dm_totals[i] = self.wi_frag_sum(i);
            }
            self.snd(SFX_BAREXP);
            self.ui.wi.dm_state = 4;
        }
        let st = self.ui.wi.dm_state;
        if st == 2 {
            if bcnt & 3 == 0 { self.snd(SFX_PISTOL); }
            let mut still = false;
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] { continue; }
                for j in 0..MAXPLAYERS {
                    if self.playeringame[j] && self.ui.wi.dm_frags[i][j] != w.plyr[i].frags[j] {
                        let v = &mut self.ui.wi.dm_frags[i][j];
                        if w.plyr[i].frags[j] < 0 { *v -= 1; } else { *v += 1; }
                        *v = (*v).clamp(-99, 99);
                        still = true;
                    }
                }
                self.ui.wi.dm_totals[i] = self.wi_frag_sum(i).clamp(-99, 99);
            }
            if !still {
                self.snd(SFX_BAREXP);
                self.ui.wi.dm_state += 1;
            }
        } else if st == 4 {
            if self.ui.wi.accelerate {
                self.snd(SFX_SLOP);
                self.wi_next_phase_after_stats();
            }
        } else if st & 1 != 0 {
            self.ui.wi.cnt_pause -= 1;
            if self.ui.wi.cnt_pause == 0 {
                self.ui.wi.dm_state += 1;
                self.ui.wi.cnt_pause = TICRATE;
            }
        }
    }

    // ---------------- drawing ----------------

    fn wi_lname(&self, map: i32) -> String {
        if self.gamemode == GameMode::Commercial { format!("CWILV{:02}", map) } else { format!("WILV{}{}", self.wminfo.epsd, map) }
    }

    fn wi_draw_centered(&mut self, y: i32, name: &str) {
        let w = self.lump_width(name);
        self.draw_patch_name((320 - w) / 2, y, name);
    }

    /// "Finished" (§5.3).
    fn wi_draw_lf(&mut self) {
        let last = self.wminfo.last;
        let mut y = 2;
        if self.gamemode != GameMode::Commercial || last < 32 {
            let n = self.wi_lname(last);
            self.wi_draw_centered(y, &n);
            y += 5 * self.lump_height(&n) / 4;
        } else if last > 32 {
            crate::wad::fatal(&format!("WI_drawLF: no name for map {}", last + 1));
        }
        self.wi_draw_centered(y, "WIF");
    }

    /// "Entering" (§5.3).
    fn wi_draw_el(&mut self) {
        let n = self.wi_lname(self.wminfo.next);
        self.wi_draw_centered(2, "WIENTER");
        let y = 2 + 5 * self.lump_height(&n) / 4;
        self.wi_draw_centered(y, &n);
    }

    /// Number by §5.3; `digits` < 0 = as many as needed. Returns the new left x.
    fn wi_draw_num(&mut self, x: i32, y: i32, n: i32, digits: i32) -> i32 {
        let fw = self.lump_width("WINUM0");
        let mut digits = digits;
        let mut n = n;
        if digits < 0 {
            if n == 0 { digits = 1; } else {
                digits = 0;
                let mut t = n;
                while t != 0 { t /= 10; digits += 1; }
            }
        }
        let neg = n < 0;
        if neg { n = n.wrapping_neg(); }
        if n == 1994 { return 0; }
        let mut x = x;
        while digits > 0 {
            digits -= 1;
            x -= fw;
            self.draw_patch_name(x, y, &format!("WINUM{}", (n % 10).abs()));
            n /= 10;
        }
        if neg && self.wad.check_num("WIMINUS").is_some() {
            x -= 8;
            self.draw_patch_name(x, y, "WIMINUS");
        }
        x
    }

    fn wi_draw_percent(&mut self, x: i32, y: i32, p: i32) {
        if p < 0 { return; }
        self.draw_patch_name(x, y, "WIPCNT");
        self.wi_draw_num(x, y, p, -1);
    }

    fn wi_draw_time(&mut self, x: i32, y: i32, t: i32) {
        if t < 0 { return; }
        if t <= 61 * 59 {
            let cw = self.lump_width("WICOLON");
            let mut x = x;
            let mut div = 1;
            loop {
                let n = (t / div) % 60;
                x = self.wi_draw_num(x, y, n, 2) - cw;
                div *= 60;
                if div == 60 || t / div != 0 { self.draw_patch_name(x, y, "WICOLON"); }
                if t / div == 0 { break; }
            }
        } else {
            let w = self.lump_width("WISUCKS");
            self.draw_patch_name(x - w, y, "WISUCKS");
        }
    }

    fn wi_draw_background(&mut self) {
        let bg = if self.gamemode == GameMode::Commercial || !(0..=2).contains(&self.wminfo.epsd) {
            "INTERPIC".to_string()
        } else {
            format!("WIMAP{}", self.wminfo.epsd)
        };
        self.draw_patch_name(0, 0, &bg);
        if !self.wi_anims_active() { return; }
        let epsd = self.wminfo.epsd;
        let defs = anim_defs(epsd);
        for (i, a) in defs.iter().enumerate() {
            let Some(&c) = self.ui.wi.anim_ctr.get(i) else { continue };
            if c < 0 { continue; }
            let j = if epsd == 1 && i == 8 { 4 } else { i };
            self.draw_patch_name(a.x, a.y, &format!("WIA{}{:02}{:02}", epsd, j, c));
        }
    }

    /// Draws a mark on a map of the episode if one of `names` fits (§5.7).
    fn wi_draw_on_lnode(&mut self, n: i32, names: &[&str]) {
        let (nx, ny) = LNODES[self.wminfo.epsd as usize][n.clamp(0, 8) as usize];
        for name in names {
            let (w, h, lo, to) = patch_header(&self.wad.lump_name(name));
            let left = nx - lo;
            let top = ny - to;
            if left >= 0 && left + w < 320 && top >= 0 && top + h < 200 {
                self.draw_patch_name(nx, ny, name);
                return;
            }
        }
    }

    fn wi_draw_show_next_loc(&mut self) {
        self.wi_draw_background();
        if self.gamemode != GameMode::Commercial {
            if self.wminfo.epsd > 2 || self.wminfo.epsd < 0 {
                self.wi_draw_el();
                return;
            }
            let last = if self.wminfo.last == 8 { self.wminfo.next - 1 } else { self.wminfo.last };
            for i in 0..=last { self.wi_draw_on_lnode(i, &["WISPLAT"]); }
            if self.wminfo.didsecret { self.wi_draw_on_lnode(8, &["WISPLAT"]); }
            if self.ui.wi.pointeron { self.wi_draw_on_lnode(self.wminfo.next, &["WIURH0", "WIURH1"]); }
        }
        if self.gamemode != GameMode::Commercial || self.wminfo.next != 30 { self.wi_draw_el(); }
    }

    fn wi_draw_stats(&mut self) {
        let lh = 3 * self.lump_height("WINUM0") / 2;
        self.wi_draw_background();
        self.wi_draw_lf();
        let s = &self.ui.wi;
        let (k, it, se, t, p) = (s.cnt_kills[0], s.cnt_items[0], s.cnt_secret[0], s.cnt_time, s.cnt_par);
        self.draw_patch_name(50, 50, "WIOSTK");
        self.wi_draw_percent(270, 50, k);
        self.draw_patch_name(50, 50 + lh, "WIOSTI");
        self.wi_draw_percent(270, 50 + lh, it);
        self.draw_patch_name(50, 50 + 2 * lh, "WISCRT2");
        self.wi_draw_percent(270, 50 + 2 * lh, se);
        self.draw_patch_name(16, 168, "WITIME");
        self.wi_draw_time(144, 168, t);
        if self.wminfo.epsd < 3 {
            self.draw_patch_name(176, 168, "WIPAR");
            self.wi_draw_time(304, 168, p);
        }
    }

    fn wi_draw_ng_stats(&mut self) {
        let dofrags = self.coop_frags_shown;
        let star_w = self.lump_width("STFST01");
        let l = 32 + star_w / 2 + if dofrags { 0 } else { 32 };
        let pw = self.lump_width("WIPCNT");
        self.wi_draw_background();
        self.wi_draw_lf();
        let items = if self.wad.check_num("WIOBJ").is_some() { "WIOBJ" } else { "WIOSTI" };
        let kw = self.lump_width("WIOSTK");
        self.draw_patch_name(l + 64 - kw, 50, "WIOSTK");
        let iw = self.lump_width(items);
        self.draw_patch_name(l + 128 - iw, 50, items);
        let sw = self.lump_width("WIOSTS");
        self.draw_patch_name(l + 192 - sw, 50, "WIOSTS");
        if dofrags {
            let fw = self.lump_width("WIFRGS");
            self.draw_patch_name(l + 256 - fw, 50, "WIFRGS");
        }
        let mut y = 50 + self.lump_height("WIOSTK");
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] { continue; }
            let pn = format!("STPB{}", i);
            let w = self.lump_width(&pn);
            self.draw_patch_name(l - w, y, &pn);
            if i == self.wminfo.pnum { self.draw_patch_name(l - w, y, "STFST01"); }
            let s = &self.ui.wi;
            let (k, it, se, fr) = (s.cnt_kills[i], s.cnt_items[i], s.cnt_secret[i], s.cnt_frags[i]);
            self.wi_draw_percent(l + 64 - pw, y + 10, k);
            self.wi_draw_percent(l + 128 - pw, y + 10, it);
            self.wi_draw_percent(l + 192 - pw, y + 10, se);
            if dofrags { self.wi_draw_num(l + 256, y + 10, fr, -1); }
            y += 33;
        }
    }

    fn wi_draw_dm_stats(&mut self) {
        self.wi_draw_background();
        self.wi_draw_lf();
        let tw = self.lump_width("WIMSTT");
        self.draw_patch_name(269 - tw / 2, 45, "WIMSTT");
        self.draw_patch_name(10, 100, "WIKILRS");
        self.draw_patch_name(5, 50, "WIVCTMS");
        for i in 0..MAXPLAYERS {
            let x = 82 + 40 * i as i32;
            let y = 68 + 33 * i as i32;
            if self.playeringame[i] {
                let pn = format!("STPB{}", i);
                let w = self.lump_width(&pn);
                self.draw_patch_name(x - w / 2, 35, &pn);
                self.draw_patch_name(42 - w / 2, y, &pn);
                if i == self.wminfo.pnum {
                    self.draw_patch_name(x - w / 2, 35, "STFDEAD0");
                    self.draw_patch_name(42 - w / 2, y, "STFST01");
                }
            }
        }
        let nw = self.lump_width("WINUM0");
        for i in 0..MAXPLAYERS {
            let y = 68 + 10 + 33 * i as i32;
            if !self.playeringame[i] { continue; }
            for j in 0..MAXPLAYERS {
                let x = 82 + 40 * j as i32;
                if self.playeringame[j] {
                    let v = self.ui.wi.dm_frags[i][j];
                    self.wi_draw_num(x + nw, y, v, 2);
                }
            }
            let t = self.ui.wi.dm_totals[i];
            self.wi_draw_num(269 + nw, y, t, 2);
        }
    }

    pub fn wi_drawer(&mut self) {
        match self.ui.wi.phase {
            Phase::StatCount => {
                if self.deathmatch != 0 { self.wi_draw_dm_stats(); }
                else if self.netgame { self.wi_draw_ng_stats(); }
                else { self.wi_draw_stats(); }
            }
            Phase::ShowNextLoc => self.wi_draw_show_next_loc(),
            Phase::NoState => {
                self.ui.wi.pointeron = true;
                self.wi_draw_show_next_loc();
            }
        }
    }
}
