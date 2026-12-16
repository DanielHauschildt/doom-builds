//! Chapter 10.5: intermission.
use crate::data::*;
use crate::game::*;
use crate::sound::Origin;
use crate::video::*;

#[derive(Clone, Copy, PartialEq, Default)]
enum State { #[default] StatCount, ShowNextLoc, NoState }
#[derive(Clone, Copy)]
struct WAnim { period: i32, n: i32, x: i32, y: i32, next: Option<i32>, ctr: i32, nexttic: i32 }
#[derive(Default)]
pub struct Wi {
    wbs: WbStart, state: State, accel: bool, cnt: i32, bcnt: i32, pointer: bool, anims: Vec<WAnim>,
    sp: i32, pause: i32, kills: [i32; 4], items: [i32; 4], secret: [i32; 4], frags: [i32; 4], time: i32, par: i32,
    dofrags: i32, dm_frags: [[i32; 4]; 4], dm_totals: [i32; 4],
}
const NODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)]];
fn anims(ep: i32) -> Vec<WAnim> {
    let a = |period, n, (x, y), next| WAnim { period, n, x, y, next, ctr: -1, nexttic: 0 };
    match ep {
        0 => [(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)].map(|p| a(11, 3, p, None)).to_vec(),
        1 => {
            let mut v: Vec<_> = (1..=7).map(|d| a(11, 1, (128, 136), Some(d))).collect();
            v.push(a(11, 3, (192, 144), Some(8))); v.push(a(11, 1, (128, 136), Some(8)));
            v
        }
        _ => { let mut v = [(104, 168), (40, 136), (160, 96), (104, 80), (120, 32)].map(|p| a(11, 3, p, None)).to_vec(); v.push(a(8, 3, (40, 0), None)); v }
    }
}
impl Wi {
    fn fragsum(&self, p: usize) -> i32 {
        (0..4).filter(|&i| self.wbs.plyr[i].ingame && i != p).map(|i| self.wbs.plyr[p].frags[i]).sum::<i32>() - self.wbs.plyr[p].frags[p]
    }
    /// Percentages (kills, items, secrets) player `i` ends with.
    fn target(&self, i: usize, k: usize) -> i32 {
        let (w, p) = (&self.wbs, &self.wbs.plyr[i]);
        match k { 0 => p.skills * 100 / w.maxkills, 1 => p.sitems * 100 / w.maxitems, _ => p.ssecret * 100 / w.maxsecret }
    }
    fn counter(&mut self, k: usize) -> &mut [i32; 4] { match k { 0 => &mut self.kills, 1 => &mut self.items, _ => &mut self.secret } }
}
impl Game {
    fn wisnd(&mut self, s: usize) { self.start_sound(Origin::None, s); }
    pub fn wi_start(&mut self) {
        let mut w = self.wminfo;
        w.maxkills = if w.maxkills == 0 { 1 } else { w.maxkills };
        w.maxitems = if w.maxitems == 0 { 1 } else { w.maxitems };
        w.maxsecret = if w.maxsecret == 0 { 1 } else { w.maxsecret };
        if self.version < Version::Ultimate && w.epsd > 2 { w.epsd -= 3; }
        let (net, dm) = (self.netgame, self.deathmatch != 0);
        let v = &mut self.ui.wi;
        *v = Wi { wbs: w, dofrags: v.dofrags, sp: 1, pause: 35, time: -1, par: -1, ..Wi::default() };
        if !net && !dm { v.kills = [-1; 4]; v.items = [-1; 4]; v.secret = [-1; 4]; }
        if net && !dm {
            for i in 0..4 { if w.plyr[i].ingame { v.dofrags += v.fragsum(i); } }
            v.dofrags = (v.dofrags != 0) as i32;
        }
        self.wi_init_anims();
    }
    fn wi_init_anims(&mut self) {
        let ep = self.ui.wi.wbs.epsd;
        if self.commercial() || ep > 2 { return; }
        let mut a = anims(ep);
        for x in a.iter_mut() { x.nexttic = self.ui.wi.bcnt + 1 + if x.next.is_none() { self.m_random() % x.period } else { 0 }; }
        self.ui.wi.anims = a;
    }
    fn wi_update_anims(&mut self) {
        let v = &mut self.ui.wi;
        for (i, a) in v.anims.iter_mut().enumerate() {
            if v.bcnt != a.nexttic { continue; }
            match a.next {
                None => { a.ctr = (a.ctr + 1) % a.n; a.nexttic = v.bcnt + a.period; }
                Some(d) => if !(v.state == State::StatCount && i == 7) && v.wbs.next == d { a.ctr = (a.ctr + 1).min(a.n - 1); a.nexttic = v.bcnt + a.period; }
            }
        }
    }
    pub fn wi_ticker(&mut self) {
        self.ui.wi.bcnt += 1;
        if self.ui.wi.bcnt == 1 { self.change_music(if self.commercial() { mus_dm2int } else { mus_inter }, true); }
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            let p = &mut self.players[i];
            let (a, u) = (p.cmd.buttons & BT_ATTACK != 0, p.cmd.buttons & BT_USE != 0);
            if (a && !p.attackdown) || (u && !p.usedown) { self.ui.wi.accel = true; }
            p.attackdown = a; p.usedown = u;
        }
        self.wi_update_anims();
        match self.ui.wi.state {
            State::StatCount => if self.deathmatch != 0 { self.wi_dm() } else { self.wi_stats() },
            State::ShowNextLoc => {
                let v = &mut self.ui.wi;
                v.cnt -= 1;
                if v.cnt == 0 || v.accel { self.wi_nostate(); } else { v.pointer = (v.cnt & 31) < 20; }
            }
            State::NoState => { self.ui.wi.cnt -= 1; if self.ui.wi.cnt == 0 { self.world_done(); } }
        }
    }
    fn wi_nostate(&mut self) { let v = &mut self.ui.wi; v.state = State::NoState; v.accel = false; v.cnt = 10; }
    fn wi_next(&mut self) {
        if self.commercial() { self.wi_nostate(); return; }
        let v = &mut self.ui.wi;
        v.state = State::ShowNextLoc; v.accel = false; v.cnt = 140;
        self.wi_init_anims();
    }
    /// Single player and cooperative counting share everything but the rows and the last states.
    fn wi_stats(&mut self) {
        let net = self.netgame;
        let who: Vec<usize> = if net { (0..4).filter(|&i| self.playeringame[i]).collect() } else { vec![self.ui.wi.wbs.pnum] };
        let v = &mut self.ui.wi;
        let (t, p) = (v.wbs.plyr[v.wbs.pnum].stime / 35, v.wbs.partime / 35);
        if v.accel && v.sp != 10 {
            v.accel = false;
            for &i in &who { for k in 0..3 { let x = v.target(i, k); v.counter(k)[i] = x; } if net && v.dofrags != 0 { v.frags[i] = v.fragsum(i); } }
            v.time = t; v.par = p; v.sp = 10;
            self.wisnd(sfx_barexp);
        }
        let v = &mut self.ui.wi;
        let tick = v.bcnt & 3 == 0;
        match v.sp {
            2 | 4 | 6 => {
                let k = (v.sp / 2 - 1) as usize;
                let mut busy = false;
                for &i in &who {
                    let x = v.target(i, k);
                    let c = &mut v.counter(k)[i];
                    *c += 2;
                    if *c >= x { *c = x; } else { busy = true; }
                }
                if tick { self.wisnd(sfx_pistol); }
                if !busy {
                    self.wisnd(sfx_barexp);
                    let v = &mut self.ui.wi;
                    v.sp += if net && v.sp == 6 && v.dofrags == 0 { 3 } else { 1 };
                }
            }
            8 if net => {
                if tick { self.wisnd(sfx_pistol); }
                let v = &mut self.ui.wi;
                let mut busy = false;
                for &i in &who { let x = v.fragsum(i); v.frags[i] += 1; if v.frags[i] >= x { v.frags[i] = x; } else { busy = true; } }
                if !busy { self.wisnd(sfx_pldeth); self.ui.wi.sp += 1; }
            }
            8 => {
                if tick { self.wisnd(sfx_pistol); }
                let v = &mut self.ui.wi;
                v.time = (v.time + 3).min(t);
                v.par = (v.par + 3).min(p);
                if v.par >= p && v.time >= t { self.wisnd(sfx_barexp); self.ui.wi.sp += 1; }
            }
            10 => if v.accel { self.wisnd(sfx_sgcock); self.wi_next(); }
            _ => { v.pause -= 1; if v.pause == 0 { v.sp += 1; v.pause = 35; } }
        }
    }
    fn wi_dm(&mut self) {
        let v = &mut self.ui.wi;
        if v.accel && v.sp != 4 {
            v.accel = false;
            for i in 0..4 { if v.wbs.plyr[i].ingame { v.dm_frags[i] = v.wbs.plyr[i].frags; v.dm_totals[i] = v.fragsum(i); } }
            v.sp = 4;
            self.wisnd(sfx_barexp);
        }
        let v = &mut self.ui.wi;
        match v.sp {
            2 => {
                let tick = v.bcnt & 3 == 0;
                let mut busy = false;
                for i in 0..4 {
                    if !v.wbs.plyr[i].ingame { continue; }
                    for j in 0..4 {
                        let t = v.wbs.plyr[i].frags[j];
                        if v.wbs.plyr[j].ingame && v.dm_frags[i][j] != t {
                            v.dm_frags[i][j] = (v.dm_frags[i][j] + if t < 0 { -1 } else { 1 }).clamp(-99, 99);
                            busy = true;
                        }
                    }
                    v.dm_totals[i] = v.fragsum(i).clamp(-99, 99);
                }
                if tick { self.wisnd(sfx_pistol); }
                if !busy { self.wisnd(sfx_barexp); self.ui.wi.sp += 1; }
            }
            4 => if v.accel { self.wisnd(sfx_slop); self.wi_next(); }
            _ => { v.pause -= 1; if v.pause == 0 { v.sp += 1; v.pause = 35; } }
        }
    }

    // ---- drawing
    fn wi_num(&mut self, mut x: i32, y: i32, n: i32, digits: i32) -> i32 {
        let fw = self.pw("WINUM0");
        let neg = n < 0;
        let mut n = n.abs();
        if n == 1994 { return 0; }
        let d = if digits < 0 { n.to_string().len() as i32 } else { digits };
        for _ in 0..d { x -= fw; self.patch(x, y, &format!("WINUM{}", n % 10)); n /= 10; }
        if neg { x -= 8; self.patch(x, y, "WIMINUS"); }
        x
    }
    fn wi_percent(&mut self, x: i32, y: i32, p: i32) { if p >= 0 { self.patch(x, y, "WIPCNT"); self.wi_num(x, y, p, -1); } }
    fn wi_time(&mut self, mut x: i32, y: i32, t: i32) {
        if t < 0 { return; }
        if t > 3599 { let w = self.pw("WISUCKS"); self.patch(x - w, y, "WISUCKS"); return; }
        let mut div = 1;
        loop {
            x = self.wi_num(x, y, (t / div) % 60, 2) - self.pw("WICOLON");
            div *= 60;
            if div == 60 || t / div != 0 { self.patch(x, y, "WICOLON"); }
            if t / div == 0 { return; }
        }
    }
    fn wi_centered(&mut self, y: i32, n: &str) { let x = (320 - self.pw(n)) / 2; self.patch(x, y, n); }
    fn wi_lname(&self, m: i32) -> String { if self.commercial() { format!("CWILV{m:02}") } else { format!("WILV{}{m}", self.ui.wi.wbs.epsd) } }
    fn wi_title(&mut self, entering: bool) {
        let w = self.ui.wi.wbs;
        let l = self.wi_lname(if entering { w.next } else { w.last });
        if self.wad.check(&l) < 0 { return; }
        let y = 2 + (5 * self.ph(&l)) / 4;
        if entering { self.wi_centered(2, "WIENTER"); self.wi_centered(y, &l); } else { self.wi_centered(2, &l); self.wi_centered(y, "WIF"); }
    }
    fn wi_node(&mut self, n: i32, c: &[&str]) {
        let Some(&(x, y)) = NODES[self.ui.wi.wbs.epsd as usize].get(n as usize) else { return };
        for p in c {
            let d = self.wad.named(p);
            let (l, t) = (x - patch_left(d), y - patch_top(d));
            if l >= 0 && l + patch_w(d) < 320 && t >= 0 && t + patch_h(d) < 200 { self.patch(x, y, p); return; }
        }
    }
    pub fn wi_drawer(&mut self) {
        let ep = self.ui.wi.wbs.epsd;
        let commercial = self.commercial();
        let bg = if commercial || ep > 2 { "INTERPIC".to_string() } else { format!("WIMAP{ep}") };
        self.patch(0, 0, &bg);
        for i in 0..self.ui.wi.anims.len() {
            let a = self.ui.wi.anims[i];
            if a.ctr >= 0 { self.patch(a.x, a.y, &format!("WIA{ep}{:02}{:02}", if ep == 1 && i == 8 { 4 } else { i }, a.ctr)); }
        }
        match self.ui.wi.state {
            State::StatCount => { self.wi_title(false); if self.deathmatch != 0 { self.wi_draw_dm() } else if self.netgame { self.wi_draw_net() } else { self.wi_draw_sp() } }
            s => {
                let w = self.ui.wi.wbs;
                if !commercial && ep <= 2 {
                    for i in 0..=(if w.last == 8 { w.next - 1 } else { w.last }) { self.wi_node(i, &["WISPLAT"]); }
                    if w.didsecret { self.wi_node(8, &["WISPLAT"]); }
                    if s == State::NoState || self.ui.wi.pointer { self.wi_node(w.next, &["WIURH0", "WIURH1"]); }
                }
                if !commercial || w.next != 30 { self.wi_title(true); }
            }
        }
    }
    fn wi_draw_sp(&mut self) {
        let lh = 3 * self.ph("WINUM0") / 2;
        let m = self.ui.wi.wbs.pnum;
        let v = &self.ui.wi;
        let (k, i, s, t, p, ep) = (v.kills[m], v.items[m], v.secret[m], v.time, v.par, v.wbs.epsd);
        for (n, (name, c)) in [("WIOSTK", k), ("WIOSTI", i), ("WISCRT2", s)].into_iter().enumerate() {
            let y = 50 + n as i32 * lh;
            self.patch(50, y, name);
            self.wi_percent(270, y, c);
        }
        self.patch(16, 168, "WITIME");
        self.wi_time(144, 168, t);
        if ep < 3 { self.patch(176, 168, "WIPAR"); self.wi_time(304, 168, p); }
    }
    fn wi_draw_net(&mut self) {
        let df = self.ui.wi.dofrags != 0;
        let x0 = 32 + self.pw("STFST01") / 2 + if df { 0 } else { 32 };
        for (i, n) in ["WIOSTK", "WIOSTI", "WIOSTS", "WIFRGS"].into_iter().enumerate() {
            if i == 3 && !df { break; }
            let w = self.pw(n);
            self.patch(x0 + 64 * (i as i32 + 1) - w, 50, n);
        }
        let mut y = 50 + self.ph("WIOSTK");
        let pw = self.pw("WIPCNT");
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            let b = format!("STPB{i}");
            let x = x0 - self.pw(&b);
            self.patch(x, y, &b);
            if i == self.ui.wi.wbs.pnum { self.patch(x, y, "STFST01"); }
            let v = &self.ui.wi;
            let (c, f) = ([v.kills[i], v.items[i], v.secret[i]], v.frags[i]);
            for k in 0..3 { self.wi_percent(x0 + 64 * (k as i32 + 1) - pw, y + 10, c[k]); }
            if df { self.wi_num(x0 + 256, y + 10, f, -1); }
            y += 33;
        }
    }
    fn wi_draw_dm(&mut self) {
        let w = self.pw("WIMSTT");
        self.patch(269 - w / 2, 45, "WIMSTT");
        self.patch(10, 100, "WIKILRS");
        self.patch(5, 50, "WIVCTMS");
        let nw = self.pw("WINUM0");
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            let (x, y) = (82 + 40 * i as i32, 68 + 33 * i as i32);
            let b = format!("STPB{i}");
            let h = self.pw(&b) / 2;
            self.patch(x - h, 35, &b); self.patch(42 - h, y, &b);
            if i == self.ui.wi.wbs.pnum { self.patch(x - h, 35, "STFDEAD0"); self.patch(42 - h, y, "STFST01"); }
            for j in 0..4 { if self.playeringame[j] { let n = self.ui.wi.dm_frags[i][j]; self.wi_num(82 + 40 * j as i32 + nw, y + 10, n, 2); } }
            let n = self.ui.wi.dm_totals[i];
            self.wi_num(269 + nw, y + 10, n, 2);
        }
    }
}
