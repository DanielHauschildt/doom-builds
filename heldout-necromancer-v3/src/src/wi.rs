//! Intermission (spec 10 §10.5).
use crate::game::*;
use crate::tables::*;

const LNODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];
/// (level-triggered next map or -1 = always, period, frames, x, y)
type AnimDef = (i32, i32, i32, i32, i32);
const ANIMS: [&[AnimDef]; 3] = [
    &[(-1, 11, 3, 224, 104), (-1, 11, 3, 184, 160), (-1, 11, 3, 112, 136), (-1, 11, 3, 72, 112), (-1, 11, 3, 88, 96),
      (-1, 11, 3, 64, 48), (-1, 11, 3, 192, 40), (-1, 11, 3, 136, 16), (-1, 11, 3, 80, 16), (-1, 11, 3, 64, 24)],
    &[(1, 11, 1, 128, 136), (2, 11, 1, 128, 136), (3, 11, 1, 128, 136), (4, 11, 1, 128, 136), (5, 11, 1, 128, 136),
      (6, 11, 1, 128, 136), (7, 11, 1, 128, 136), (8, 11, 3, 192, 144), (8, 11, 1, 128, 136)],
    &[(-1, 11, 3, 104, 168), (-1, 11, 3, 40, 136), (-1, 11, 3, 160, 96), (-1, 11, 3, 104, 80), (-1, 11, 3, 120, 32), (-1, 8, 3, 40, 0)],
];

#[derive(Clone, Copy, PartialEq)]
enum State { StatCount, ShowNextLoc, NoState }

pub struct Wi {
    state: State, accelerate: bool, cnt: i32, bcnt: i32, wbs: WbStart, st: i32, pause: i32,
    kills: [i32; 4], items: [i32; 4], secret: [i32; 4], frags: [i32; 4], time: i32, par: i32, dofrags: bool,
    dm_frags: [[i32; 4]; 4], dm_totals: [i32; 4], anims: [(i32, i32); 10], pointeron: bool,
}
impl Wi {
    pub fn new() -> Wi {
        Wi {
            state: State::NoState, accelerate: false, cnt: 0, bcnt: 0, wbs: WbStart::default(), st: 0, pause: 0, kills: [0; 4], items: [0; 4],
            secret: [0; 4], frags: [0; 4], time: 0, par: 0, dofrags: false, dm_frags: [[0; 4]; 4], dm_totals: [0; 4], anims: [(-1, 0); 10], pointeron: false,
        }
    }
    fn frag_sum(&self, p: usize) -> i32 {
        (0..4).map(|i| if i == p { -self.wbs.plyr[p].frags[p] } else if self.wbs.plyr[i].present { self.wbs.plyr[p].frags[i] } else { 0 }).sum()
    }
}
fn pct(n: i32, max: i32) -> i32 { n * 100 / max }

impl Game {
    pub fn wi_start(&mut self) {
        let mut w = self.wminfo;
        if w.maxkills == 0 { w.maxkills = 1; }
        if w.maxitems == 0 { w.maxitems = 1; }
        if w.maxsecret == 0 { w.maxsecret = 1; }
        if self.gameversion < EXE_ULTIMATE && w.epsd > 2 { w.epsd -= 3; }
        self.wminfo = w;
        let s = &mut self.wi;
        s.wbs = w;
        s.accelerate = false;
        s.cnt = 0;
        s.bcnt = 0;
        s.state = State::StatCount;
        s.st = 1;
        s.pause = 35;
        if self.deathmatch != 0 {
            s.dm_frags = [[0; 4]; 4];
            s.dm_totals = [0; 4];
        } else if self.netgame {
            s.kills = [0; 4];
            s.items = [0; 4];
            s.secret = [0; 4];
            s.frags = [0; 4];
            let sum: i32 = (0..4).filter(|&i| w.plyr[i].present).map(|i| s.frag_sum(i)).sum();
            s.dofrags = s.dofrags as i32 + sum != 0;
        } else {
            s.kills[0] = -1;
            s.items[0] = -1;
            s.secret[0] = -1;
            s.time = -1;
            s.par = -1;
        }
        self.wi_init_anims();
    }
    fn wi_anims(&self) -> &'static [AnimDef] {
        if self.gamemode == COMMERCIAL || self.wi.wbs.epsd > 2 { &[] } else { ANIMS[self.wi.wbs.epsd as usize] }
    }
    fn wi_init_anims(&mut self) {
        for (i, a) in self.wi_anims().iter().enumerate() {
            let r = if a.0 < 0 { self.m_random() % a.1 } else { 0 };
            self.wi.anims[i] = (-1, self.wi.bcnt + 1 + r);
        }
    }
    fn wi_update_anims(&mut self) {
        for (i, a) in self.wi_anims().iter().enumerate() {
            let s = &mut self.wi;
            if s.bcnt != s.anims[i].1 { continue; }
            if a.0 < 0 {
                s.anims[i] = ((s.anims[i].0 + 1) % a.2, s.bcnt + a.1);
            } else if !(s.state == State::StatCount && i == 7) && s.wbs.next == a.0 {
                s.anims[i] = ((s.anims[i].0 + 1).min(a.2 - 1), s.bcnt + a.1);
            }
        }
    }
    fn wi_nostate(&mut self) { self.wi.state = State::NoState; self.wi.accelerate = false; self.wi.cnt = 10; }
    fn wi_leave_stats(&mut self, snd: i32) {
        self.start_sound(Origin::None, snd);
        if self.gamemode == COMMERCIAL {
            self.wi_nostate();
        } else {
            self.wi.state = State::ShowNextLoc;
            self.wi.accelerate = false;
            self.wi.cnt = 140;
            self.wi_init_anims();
        }
    }
    fn wi_pause(&mut self) {
        self.wi.pause -= 1;
        if self.wi.pause == 0 { self.wi.st += 1; self.wi.pause = 35; }
    }
    fn wi_tick_sound(&mut self) { if self.wi.bcnt & 3 == 0 { self.start_sound(Origin::None, sfx_pistol); } }

    fn wi_update_stats(&mut self) {
        let w = self.wi.wbs;
        let p = w.plyr[w.pnum];
        let (k, i, s) = (pct(p.skills, w.maxkills), pct(p.sitems, w.maxitems), pct(p.ssecret, w.maxsecret));
        let (t, par) = (p.stime / 35, w.partime / 35);
        if self.wi.accelerate && self.wi.st != 10 {
            let q = &mut self.wi;
            q.accelerate = false;
            q.kills[0] = k;
            q.items[0] = i;
            q.secret[0] = s;
            q.time = t;
            q.par = par;
            q.st = 10;
            self.start_sound(Origin::None, sfx_barexp);
        }
        match self.wi.st {
            st @ (2 | 4 | 6) => {
                let q = &mut self.wi;
                let (c, target) = match st { 2 => (&mut q.kills[0], k), 4 => (&mut q.items[0], i), _ => (&mut q.secret[0], s) };
                *c += 2;
                let done = *c >= target;
                if done { *c = target; }
                self.wi_tick_sound();
                if done { self.start_sound(Origin::None, sfx_barexp); self.wi.st += 1; }
            }
            8 => {
                self.wi_tick_sound();
                let q = &mut self.wi;
                q.time = (q.time + 3).min(t);
                q.par += 3;
                if q.par >= par {
                    q.par = par;
                    if q.time >= t { q.st += 1; self.start_sound(Origin::None, sfx_barexp); }
                }
            }
            10 => if self.wi.accelerate { self.wi_leave_stats(sfx_sgcock) },
            st if st & 1 != 0 => self.wi_pause(),
            _ => {}
        }
    }
    fn wi_update_netgame(&mut self) {
        let w = self.wi.wbs;
        let target = |g: &Game, st: i32, i: usize| {
            let p = &w.plyr[i];
            match st { 2 => pct(p.skills, w.maxkills), 4 => pct(p.sitems, w.maxitems), 6 => pct(p.ssecret, w.maxsecret), _ => g.wi.frag_sum(i) }
        };
        if self.wi.accelerate && self.wi.st != 10 {
            self.wi.accelerate = false;
            for i in 0..4 {
                if !w.plyr[i].present { continue; }
                self.wi.kills[i] = target(self, 2, i);
                self.wi.items[i] = target(self, 4, i);
                self.wi.secret[i] = target(self, 6, i);
                if self.wi.dofrags { self.wi.frags[i] = target(self, 8, i); }
            }
            self.start_sound(Origin::None, sfx_barexp);
            self.wi.st = 10;
        }
        match self.wi.st {
            st @ (2 | 4 | 6 | 8) => {
                self.wi_tick_sound();
                let mut ticking = false;
                for i in 0..4 {
                    if !w.plyr[i].present { continue; }
                    let t = target(self, st, i);
                    let q = &mut self.wi;
                    let (c, step) = match st { 2 => (&mut q.kills[i], 2), 4 => (&mut q.items[i], 2), 6 => (&mut q.secret[i], 2), _ => (&mut q.frags[i], 1) };
                    *c += step;
                    if *c >= t { *c = t; } else { ticking = true; }
                }
                if !ticking {
                    self.start_sound(Origin::None, if st == 8 { sfx_pldeth } else { sfx_barexp });
                    self.wi.st += if st == 6 && !self.wi.dofrags { 3 } else { 1 };
                }
            }
            10 => if self.wi.accelerate { self.wi_leave_stats(sfx_sgcock) },
            st if st & 1 != 0 => self.wi_pause(),
            _ => {}
        }
    }
    fn wi_update_deathmatch(&mut self) {
        let w = self.wi.wbs;
        if self.wi.accelerate && self.wi.st != 4 {
            self.wi.accelerate = false;
            for i in 0..4 {
                if !w.plyr[i].present { continue; }
                for j in 0..4 { if w.plyr[j].present { self.wi.dm_frags[i][j] = w.plyr[i].frags[j]; } }
                self.wi.dm_totals[i] = self.wi.frag_sum(i);
            }
            self.start_sound(Origin::None, sfx_barexp);
            self.wi.st = 4;
        }
        match self.wi.st {
            2 => {
                self.wi_tick_sound();
                let mut ticking = false;
                for i in 0..4 {
                    if !w.plyr[i].present { continue; }
                    for j in 0..4 {
                        let f = w.plyr[i].frags[j];
                        if w.plyr[j].present && self.wi.dm_frags[i][j] != f {
                            let d = &mut self.wi.dm_frags[i][j];
                            *d = (*d + if f < 0 { -1 } else { 1 }).clamp(-99, 99);
                            ticking = true;
                        }
                    }
                    self.wi.dm_totals[i] = self.wi.frag_sum(i).clamp(-99, 99);
                }
                if !ticking { self.start_sound(Origin::None, sfx_barexp); self.wi.st += 1; }
            }
            4 => if self.wi.accelerate { self.wi_leave_stats(sfx_slop) },
            st if st & 1 != 0 => self.wi_pause(),
            _ => {}
        }
    }

    pub fn wi_ticker(&mut self) {
        self.wi.bcnt += 1;
        if self.wi.bcnt == 1 { self.change_music(if self.gamemode == COMMERCIAL { mus_dm2int } else { mus_inter }); }
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            let p = &mut self.players[i];
            let b = p.cmd.buttons as i32;
            if b & BT_ATTACK != 0 { if !p.attackdown { self.wi.accelerate = true; } p.attackdown = true; } else { p.attackdown = false; }
            if b & BT_USE != 0 { if !p.usedown { self.wi.accelerate = true; } p.usedown = true; } else { p.usedown = false; }
        }
        self.wi_update_anims();
        match self.wi.state {
            State::StatCount => if self.deathmatch != 0 { self.wi_update_deathmatch() } else if self.netgame { self.wi_update_netgame() } else { self.wi_update_stats() },
            State::ShowNextLoc => {
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 || self.wi.accelerate { self.wi_nostate(); } else { self.wi.pointeron = self.wi.cnt & 31 < 20; }
            }
            State::NoState => {
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 { self.world_done(); }
            }
        }
    }

    // ---- drawing
    fn wi_background(&mut self) {
        let e = self.wi.wbs.epsd;
        if self.gamemode == COMMERCIAL || e > 2 { self.patch(0, 0, 0, "INTERPIC"); } else { self.patch(0, 0, 0, &format!("WIMAP{}", e)); }
        for (i, a) in self.wi_anims().iter().enumerate() {
            let c = self.wi.anims[i].0;
            if c >= 0 { self.patch(a.3, a.4, 0, &format!("WIA{}{:02}{:02}", e, if e == 1 && i == 8 { 4 } else { i }, c)); }
        }
    }
    fn wi_lname(&self, n: i32) -> String {
        if self.gamemode == COMMERCIAL { format!("CWILV{:02}", n) } else { format!("WILV{}{}", self.wi.wbs.epsd, n) }
    }
    fn wi_centered(&mut self, y: i32, name: &str) -> i32 {
        if self.wad.check_num(name).is_none() { return 0; }
        let (w, h) = self.patch_size(name);
        self.patch((320 - w) / 2, y, 0, name);
        h
    }
    fn wi_num(&mut self, mut x: i32, y: i32, mut n: i32, mut digits: i32) -> i32 {
        let fw = self.patch_size("WINUM0").0;
        if digits < 0 { digits = n.abs().to_string().len() as i32; }
        let neg = n < 0;
        n = n.abs();
        if n == 1994 { return 0; }
        for _ in 0..digits {
            x -= fw;
            self.patch(x, y, 0, &format!("WINUM{}", n % 10));
            n /= 10;
        }
        if neg { x -= 8; self.patch(x, y, 0, "WIMINUS"); }
        x
    }
    fn wi_percent(&mut self, x: i32, y: i32, p: i32) {
        if p < 0 { return; }
        self.patch(x, y, 0, "WIPCNT");
        self.wi_num(x, y, p, -1);
    }
    fn wi_time(&mut self, mut x: i32, y: i32, t: i32) {
        if t < 0 { return; }
        if t > 61 * 59 {
            let w = self.patch_size("WISUCKS").0;
            self.patch(x - w, y, 0, "WISUCKS");
            return;
        }
        let mut div = 1;
        loop {
            x = self.wi_num(x, y, t / div % 60, 2) - self.patch_size("WICOLON").0;
            div *= 60;
            if div == 60 || t / div != 0 { self.patch(x, y, 0, "WICOLON"); }
            if t / div == 0 { break; }
        }
    }
    fn wi_draw_lf(&mut self) {
        let n = self.wi_lname(self.wi.wbs.last);
        let h = self.wi_centered(2, &n);
        self.wi_centered(2 + 5 * h / 4, "WIF");
    }
    fn wi_draw_el(&mut self) {
        self.wi_centered(2, "WIENTER");
        let n = self.wi_lname(self.wi.wbs.next);
        if self.wad.check_num(&n).is_none() { return; }
        let h = self.patch_size(&n).1;
        self.wi_centered(2 + 5 * h / 4, &n);
    }
    fn wi_on_lnode(&mut self, n: i32, names: &[&str]) {
        let (x, y) = LNODES[self.wi.wbs.epsd as usize][n as usize];
        for name in names {
            let d = self.wad.lump(name);
            let r = |o| crate::wad::rd_i16(d, o);
            let (l, t) = (x - r(4), y - r(6));
            if l >= 0 && l + r(0) < 320 && t >= 0 && t + r(2) < 200 { self.patch(x, y, 0, name); return; }
        }
    }
    pub fn wi_drawer(&mut self) {
        self.wi_background();
        let w = self.wi.wbs;
        if self.wi.state != State::StatCount {
            if self.wi.state == State::NoState { self.wi.pointeron = true; }
            if self.gamemode != COMMERCIAL {
                if w.epsd > 2 { self.wi_draw_el(); return; }
                let last = if w.last == 8 { w.next - 1 } else { w.last };
                for i in 0..=last { self.wi_on_lnode(i, &["WISPLAT"]); }
                if w.didsecret { self.wi_on_lnode(8, &["WISPLAT"]); }
                if self.wi.pointeron { self.wi_on_lnode(w.next, &["WIURH0", "WIURH1"]); }
            }
            if self.gamemode != COMMERCIAL || w.next != 30 { self.wi_draw_el(); }
            return;
        }
        self.wi_draw_lf();
        let nw = self.patch_size("WINUM0");
        if self.deathmatch != 0 {
            let tw = self.patch_size("WIMSTT").0;
            self.patch(269 - tw / 2, 45, 0, "WIMSTT");
            self.patch(10, 100, 0, "WIKILRS");
            self.patch(5, 50, 0, "WIVCTMS");
            for i in 0..4i32 {
                if !w.plyr[i as usize].present { continue; }
                let (x, y) = (82 + 40 * i, 68 + 33 * i);
                let n = format!("STPB{}", i);
                let pw = self.patch_size(&n).0;
                self.patch(x - pw / 2, 35, 0, &n);
                self.patch(42 - pw / 2, y, 0, &n);
                if i as usize == w.pnum {
                    self.patch(x - pw / 2, 35, 0, "STFDEAD0");
                    self.patch(42 - pw / 2, y, 0, "STFST01");
                }
                for j in 0..4i32 {
                    if w.plyr[j as usize].present { self.wi_num(82 + 40 * j + nw.0, 78 + 33 * i, self.wi.dm_frags[i as usize][j as usize], 2); }
                }
                self.wi_num(269 + nw.0, 78 + 33 * i, self.wi.dm_totals[i as usize], 2);
            }
        } else if self.netgame {
            let sx = 32 + self.patch_size("STFST01").0 / 2 + if self.wi.dofrags { 0 } else { 32 };
            for (n, k) in [("WIOSTK", 64), ("WIOSTI", 128), ("WIOSTS", 192), ("WIFRGS", 256)] {
                if k == 256 && !self.wi.dofrags { continue; }
                let pw = self.patch_size(n).0;
                self.patch(sx + k - pw, 50, 0, n);
            }
            let mut y = 50 + self.patch_size("WIOSTK").1;
            let pw = self.patch_size("WIPCNT").0;
            for i in 0..4 {
                if !w.plyr[i].present { continue; }
                let n = format!("STPB{}", i);
                let bw = self.patch_size(&n).0;
                self.patch(sx - bw, y, 0, &n);
                if i == w.pnum { self.patch(sx - bw, y, 0, "STFST01"); }
                self.wi_percent(sx + 64 - pw, y + 10, self.wi.kills[i]);
                self.wi_percent(sx + 128 - pw, y + 10, self.wi.items[i]);
                self.wi_percent(sx + 192 - pw, y + 10, self.wi.secret[i]);
                if self.wi.dofrags { self.wi_num(sx + 256, y + 10, self.wi.frags[i], -1); }
                y += 33;
            }
        } else {
            let lh = 3 * nw.1 / 2;
            self.patch(50, 50, 0, "WIOSTK");
            self.wi_percent(270, 50, self.wi.kills[0]);
            self.patch(50, 50 + lh, 0, "WIOSTI");
            self.wi_percent(270, 50 + lh, self.wi.items[0]);
            self.patch(50, 50 + 2 * lh, 0, "WISCRT2");
            self.wi_percent(270, 50 + 2 * lh, self.wi.secret[0]);
            self.patch(16, 168, 0, "WITIME");
            self.wi_time(144, 168, self.wi.time);
            if w.epsd < 3 {
                self.patch(176, 168, 0, "WIPAR");
                self.wi_time(304, 168, self.wi.par);
            }
        }
    }
}
