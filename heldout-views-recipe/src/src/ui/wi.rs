//! Intermission (chapter 10 §5).
use super::*;
use crate::sound::*;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum WiPhase {
    #[default]
    Stat,
    Next,
    End,
}

#[derive(Clone, Copy, Default)]
struct Anim {
    always: bool,
    period: i32,
    n: i32,
    loc: (i32, i32),
    data1: i32,
    ctr: i32,
    nexttic: i32,
}

#[derive(Default)]
pub struct WiState {
    pub phase: WiPhase,
    pub bcnt: i32,
    pub cnt: i32,
    pub accel: bool,
    pub st: i32,
    pub pause: i32,
    pub kills: [i32; 4],
    pub items: [i32; 4],
    pub secret: [i32; 4],
    pub frags: [i32; 4],
    pub time: i32,
    pub par: i32,
    pub dofrags: i32,
    pub pointeron: bool,
    pub dm_frags: [[i32; 4]; 4],
    pub dm_totals: [i32; 4],
    anims: Vec<Anim>,
    pub wbs: WbStart,
}

const LNODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

impl Game {
    fn wi_anims(&self) -> Vec<Anim> {
        let e = self.ui.wi.wbs.epsd;
        let a = |always, period, n, loc, data1| Anim { always, period, n, loc, data1, ctr: -1, nexttic: 0 };
        match e {
            0 => [(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)]
                .iter()
                .map(|&l| a(true, 11, 3, l, 0))
                .collect(),
            1 => {
                let mut v: Vec<Anim> = (1..=7).map(|d| a(false, 11, 1, (128, 136), d)).collect();
                v.push(a(false, 11, 3, (192, 144), 8));
                v.push(a(false, 11, 1, (128, 136), 8));
                v
            }
            2 => [(104, 168), (40, 136), (160, 96), (104, 80), (120, 32), (40, 0)]
                .iter()
                .enumerate()
                .map(|(i, &l)| a(true, if i == 5 { 8 } else { 11 }, 3, l, 0))
                .collect(),
            _ => vec![],
        }
    }

    fn wi_init_anims(&mut self) {
        if self.mode == Mode::Commercial || self.ui.wi.wbs.epsd > 2 {
            return;
        }
        let mut v = self.wi_anims();
        for a in v.iter_mut() {
            a.ctr = -1;
            if a.always {
                a.nexttic = self.ui.wi.bcnt + 1 + self.rng.m_random() % a.period;
            } else {
                a.nexttic = self.ui.wi.bcnt + 1;
            }
        }
        self.ui.wi.anims = v;
    }

    fn wi_update_anims(&mut self) {
        if self.mode == Mode::Commercial || self.ui.wi.wbs.epsd > 2 {
            return;
        }
        let w = &mut self.ui.wi;
        for i in 0..w.anims.len() {
            let a = &mut w.anims[i];
            if w.bcnt == a.nexttic {
                if a.always {
                    a.ctr += 1;
                    if a.ctr >= a.n {
                        a.ctr = 0;
                    }
                    a.nexttic = w.bcnt + a.period;
                } else if !(w.phase == WiPhase::Stat && i == 7) && w.wbs.next == a.data1 {
                    a.ctr += 1;
                    if a.ctr == a.n {
                        a.ctr -= 1;
                    }
                    a.nexttic = w.bcnt + a.period;
                }
            }
        }
    }

    pub fn wi_start(&mut self) {
        self.ui.viewactive = false;
        self.ui.st.st_palette = -1;
        self.ui.palette = 0;
        let mut wbs = self.wminfo.clone();
        if wbs.maxkills == 0 {
            wbs.maxkills = 1;
        }
        if wbs.maxitems == 0 {
            wbs.maxitems = 1;
        }
        if wbs.maxsecret == 0 {
            wbs.maxsecret = 1;
        }
        if self.mode != Mode::Retail && wbs.epsd > 2 {
            wbs.epsd -= 3;
        }
        let w = &mut self.ui.wi;
        w.wbs = wbs;
        w.accel = false;
        w.cnt = 0;
        w.bcnt = 0;
        w.phase = WiPhase::Stat;
        w.st = 1;
        w.pause = 35;
        if self.deathmatch != 0 {
            w.dm_frags = [[0; 4]; 4];
            w.dm_totals = [0; 4];
        } else if self.netgame {
            let mut s = 0;
            for i in 0..4 {
                if !self.playeringame[i] {
                    continue;
                }
                w.kills[i] = 0;
                w.items[i] = 0;
                w.secret[i] = 0;
                w.frags[i] = 0;
                s += frag_sum(&w.wbs, &self.playeringame, i);
            }
            if self.frags_shown_last {
                s += 1;
            }
            w.dofrags = (s != 0) as i32;
            self.frags_shown_last = s != 0;
        } else {
            w.kills = [-1; 4];
            w.items = [-1; 4];
            w.secret = [-1; 4];
            w.time = -1;
            w.par = -1;
        }
        self.wi_init_anims();
    }

    fn wi_init_next(&mut self) {
        self.ui.wi.phase = WiPhase::Next;
        self.ui.wi.accel = false;
        self.ui.wi.cnt = 140;
        self.wi_init_anims();
    }

    fn wi_init_end(&mut self) {
        self.ui.wi.phase = WiPhase::End;
        self.ui.wi.accel = false;
        self.ui.wi.cnt = 10;
    }

    fn wi_after_stats(&mut self) {
        if self.mode == Mode::Commercial {
            self.wi_init_end();
        } else {
            self.wi_init_next();
        }
    }

    pub fn wi_ticker(&mut self) {
        self.ui.wi.bcnt += 1;
        if self.ui.wi.bcnt == 1 {
            let m = if self.mode == Mode::Commercial { "dm2int" } else { "inter" };
            self.s_start_music(m, true);
        }
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let b = self.players[i].cmd.buttons;
            let p = &mut self.players[i];
            if b & BT_ATTACK != 0 {
                if !p.attackdown {
                    self.ui.wi.accel = true;
                }
                p.attackdown = true;
            } else {
                p.attackdown = false;
            }
            if b & BT_USE != 0 {
                if !p.usedown {
                    self.ui.wi.accel = true;
                }
                p.usedown = true;
            } else {
                p.usedown = false;
            }
        }
        self.wi_update_anims();
        match self.ui.wi.phase {
            WiPhase::Stat => {
                if self.deathmatch != 0 {
                    self.wi_update_dm();
                } else if self.netgame {
                    self.wi_update_net();
                } else {
                    self.wi_update_single();
                }
            }
            WiPhase::Next => {
                self.ui.wi.cnt -= 1;
                if self.ui.wi.cnt == 0 || self.ui.wi.accel {
                    self.wi_init_end();
                } else {
                    self.ui.wi.pointeron = (self.ui.wi.cnt & 31) < 20;
                }
            }
            WiPhase::End => {
                self.ui.wi.cnt -= 1;
                if self.ui.wi.cnt == 0 {
                    self.world_done();
                }
            }
        }
    }

    fn wi_pause(&mut self) {
        let w = &mut self.ui.wi;
        if w.st & 1 != 0 {
            w.pause -= 1;
            if w.pause == 0 {
                w.st += 1;
                w.pause = 35;
            }
        }
    }

    fn wi_update_single(&mut self) {
        let me = self.ui.wi.wbs.pnum;
        let w = &self.ui.wi;
        let p = &w.wbs.plyr[me];
        let gk = p.skills * 100 / w.wbs.maxkills;
        let gi = p.sitems * 100 / w.wbs.maxitems;
        let gs = p.ssecret * 100 / w.wbs.maxsecret;
        let gt = p.stime / 35;
        let gp = w.wbs.partime / 35;
        if w.accel && w.st != 10 {
            let w = &mut self.ui.wi;
            w.accel = false;
            w.kills[0] = gk;
            w.items[0] = gi;
            w.secret[0] = gs;
            w.time = gt;
            if w.wbs.partime != -1 {
                w.par = gp;
            }
            self.start_sound_none(SFX_BAREXP);
            self.ui.wi.st = 10;
        }
        let bc = self.ui.wi.bcnt;
        let st = self.ui.wi.st;
        let goals = [gk, gi, gs];
        if st == 2 || st == 4 || st == 6 {
            let idx = (st / 2 - 1) as usize;
            let w = &mut self.ui.wi;
            let v = match idx {
                0 => &mut w.kills[0],
                1 => &mut w.items[0],
                _ => &mut w.secret[0],
            };
            *v += 2;
            let done = *v >= goals[idx];
            if done {
                *v = goals[idx];
            }
            if bc & 3 == 0 {
                self.start_sound_none(SFX_PISTOL);
            }
            if done {
                self.start_sound_none(SFX_BAREXP);
                self.ui.wi.st += 1;
            }
        } else if st == 8 {
            if bc & 3 == 0 {
                self.start_sound_none(SFX_PISTOL);
            }
            let w = &mut self.ui.wi;
            w.time += 3;
            if w.time >= gt {
                w.time = gt;
            }
            w.par += 3;
            if w.par >= gp {
                w.par = gp;
                if w.time >= gt {
                    self.start_sound_none(SFX_BAREXP);
                    self.ui.wi.st += 1;
                }
            }
        } else if st == 10 {
            if self.ui.wi.accel {
                self.start_sound_none(SFX_SGCOCK);
                self.wi_after_stats();
            }
        } else {
            self.wi_pause();
        }
    }

    fn wi_update_net(&mut self) {
        let pig = self.playeringame;
        let w = &self.ui.wi;
        let goal = |i: usize, k: usize| -> i32 {
            let p = &w.wbs.plyr[i];
            match k {
                0 => p.skills * 100 / w.wbs.maxkills,
                1 => p.sitems * 100 / w.wbs.maxitems,
                2 => p.ssecret * 100 / w.wbs.maxsecret,
                _ => frag_sum(&w.wbs, &pig, i),
            }
        };
        let goals: Vec<[i32; 4]> = (0..4).map(|i| [goal(i, 0), goal(i, 1), goal(i, 2), goal(i, 3)]).collect();
        if w.accel && w.st != 10 {
            let w = &mut self.ui.wi;
            w.accel = false;
            for i in 0..4 {
                if !pig[i] {
                    continue;
                }
                w.kills[i] = goals[i][0];
                w.items[i] = goals[i][1];
                w.secret[i] = goals[i][2];
                if w.dofrags != 0 {
                    w.frags[i] = goals[i][3];
                }
            }
            self.start_sound_none(SFX_BAREXP);
            self.ui.wi.st = 10;
        }
        let st = self.ui.wi.st;
        let bc = self.ui.wi.bcnt;
        if st == 2 || st == 4 || st == 6 || st == 8 {
            if bc & 3 == 0 {
                self.start_sound_none(SFX_PISTOL);
            }
            let k = (st / 2 - 1) as usize;
            let mut ticking = false;
            let w = &mut self.ui.wi;
            for i in 0..4 {
                if !pig[i] {
                    continue;
                }
                let v = match k {
                    0 => &mut w.kills[i],
                    1 => &mut w.items[i],
                    2 => &mut w.secret[i],
                    _ => &mut w.frags[i],
                };
                *v += if k == 3 { 1 } else { 2 };
                if *v >= goals[i][k] {
                    *v = goals[i][k];
                } else {
                    ticking = true;
                }
            }
            if !ticking {
                if k == 3 {
                    self.start_sound_none(SFX_PLDETH);
                    self.ui.wi.st += 1;
                } else {
                    self.start_sound_none(SFX_BAREXP);
                    if k == 2 {
                        self.ui.wi.st += 1 + 2 * (self.ui.wi.dofrags == 0) as i32;
                    } else {
                        self.ui.wi.st += 1;
                    }
                }
            }
        } else if st == 10 {
            if self.ui.wi.accel {
                self.start_sound_none(SFX_SGCOCK);
                self.wi_after_stats();
            }
        } else {
            self.wi_pause();
        }
    }

    fn wi_update_dm(&mut self) {
        let pig = self.playeringame;
        let wbs = self.ui.wi.wbs.clone();
        if self.ui.wi.accel && self.ui.wi.st != 4 {
            let w = &mut self.ui.wi;
            w.accel = false;
            for i in 0..4 {
                if pig[i] {
                    for j in 0..4 {
                        if pig[j] {
                            w.dm_frags[i][j] = wbs.plyr[i].frags[j];
                        }
                    }
                    w.dm_totals[i] = frag_sum(&wbs, &pig, i);
                }
            }
            self.start_sound_none(SFX_BAREXP);
            self.ui.wi.st = 4;
        }
        let st = self.ui.wi.st;
        if st == 2 {
            if self.ui.wi.bcnt & 3 == 0 {
                self.start_sound_none(SFX_PISTOL);
            }
            let mut ticking = false;
            let w = &mut self.ui.wi;
            for i in 0..4 {
                if !pig[i] {
                    continue;
                }
                for j in 0..4 {
                    if pig[j] && w.dm_frags[i][j] != wbs.plyr[i].frags[j] {
                        if wbs.plyr[i].frags[j] < 0 {
                            w.dm_frags[i][j] -= 1;
                        } else {
                            w.dm_frags[i][j] += 1;
                        }
                        w.dm_frags[i][j] = w.dm_frags[i][j].clamp(-99, 99);
                        ticking = true;
                    }
                }
                w.dm_totals[i] = frag_sum(&wbs, &pig, i).clamp(-99, 99);
            }
            if !ticking {
                self.start_sound_none(SFX_BAREXP);
                self.ui.wi.st += 1;
            }
        } else if st == 4 {
            if self.ui.wi.accel {
                self.start_sound_none(SFX_SLOP);
                self.wi_after_stats();
            }
        } else {
            self.wi_pause();
        }
    }

    // ------------------------------------------------------------ drawing
    fn wi_num(&mut self, scr: &mut Scr, mut x: i32, y: i32, mut n: i32, mut digits: i32) -> i32 {
        let fw = self.patch("winum0").width();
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
            let p = self.patch(&format!("winum{}", n % 10));
            scr.draw_patch(x, y, &p, false);
            n /= 10;
        }
        if neg {
            if let Some(m) = self.patch_opt("wiminus") {
                x -= 8;
                scr.draw_patch(x, y, &m, false);
            }
        }
        x
    }

    fn wi_percent(&mut self, scr: &mut Scr, x: i32, y: i32, p: i32) {
        if p < 0 {
            return;
        }
        let pc = self.patch("wipcnt");
        scr.draw_patch(x, y, &pc, false);
        self.wi_num(scr, x, y, p, -1);
    }

    fn wi_time(&mut self, scr: &mut Scr, mut x: i32, y: i32, t: i32) {
        if t < 0 {
            return;
        }
        if t <= 3599 {
            let colon = self.patch("wicolon");
            let mut div = 1;
            loop {
                let n = (t / div) % 60;
                x = self.wi_num(scr, x, y, n, 2) - colon.width();
                div *= 60;
                if div == 60 || t / div != 0 {
                    scr.draw_patch(x, y, &colon, false);
                }
                if t / div == 0 {
                    break;
                }
            }
        } else {
            let s = self.patch("wisucks");
            scr.draw_patch(x - s.width(), y, &s, false);
        }
    }

    fn lname(&self, m: i32) -> String {
        if self.mode == Mode::Commercial {
            format!("cwilv{:02}", m)
        } else {
            format!("wilv{}{}", self.ui.wi.wbs.epsd, m)
        }
    }

    fn wi_draw_lf(&mut self, scr: &mut Scr) {
        let last = self.ui.wi.wbs.last;
        let fin = self.patch("wif");
        if self.mode != Mode::Commercial || last < 32 {
            let n = self.lname(last);
            let p = self.patch(&n);
            scr.draw_patch((320 - p.width()) / 2, 2, &p, false);
            let y = 2 + (5 * p.height()) / 4;
            scr.draw_patch((320 - fin.width()) / 2, y, &fin, false);
        } else if last == 32 {
            scr.draw_patch((320 - fin.width()) / 2, 2, &fin, false);
        } else {
            crate::fatal(&format!("WI_drawLF: bad map {}", last + 1));
        }
    }

    fn wi_draw_el(&mut self, scr: &mut Scr) {
        let next = self.ui.wi.wbs.next;
        if self.mode != Mode::Commercial || next != 30 {
            let e = self.patch("wienter");
            scr.draw_patch((320 - e.width()) / 2, 2, &e, false);
            let n = self.lname(next);
            let p = self.patch(&n);
            let y = 2 + (5 * p.height()) / 4;
            scr.draw_patch((320 - p.width()) / 2, y, &p, false);
        }
    }

    fn wi_on_lnode(&mut self, scr: &mut Scr, n: i32, names: &[&str]) {
        let (x, y) = LNODES[self.ui.wi.wbs.epsd as usize][n as usize];
        for nm in names {
            let p = self.patch(nm);
            let left = x - p.leftoffset();
            let top = y - p.topoffset();
            if left >= 0 && left + p.width() < 320 && top >= 0 && top + p.height() < 200 {
                scr.draw_patch(x, y, &p, false);
                return;
            }
        }
    }

    pub fn wi_drawer(&mut self, scr: &mut Scr) {
        let e = self.ui.wi.wbs.epsd;
        let bg = if self.mode != Mode::Commercial && e < 3 { format!("wimap{}", e) } else { "interpic".into() };
        let b = self.patch(&bg);
        scr.draw_patch(0, 0, &b, false);
        if self.mode != Mode::Commercial && e <= 2 {
            let anims = self.ui.wi.anims.clone();
            for (i, a) in anims.iter().enumerate() {
                if a.ctr >= 0 {
                    let idx = if e == 1 && i == 8 { 4 } else { i };
                    let p = self.patch(&format!("wia{}{:02}{:02}", e, idx, a.ctr));
                    scr.draw_patch(a.loc.0, a.loc.1, &p, false);
                }
            }
        }
        match self.ui.wi.phase {
            WiPhase::Stat => {
                if self.deathmatch != 0 {
                    self.wi_draw_dm(scr);
                } else if self.netgame {
                    self.wi_draw_net(scr);
                } else {
                    self.wi_draw_single(scr);
                }
            }
            WiPhase::Next | WiPhase::End => {
                if self.ui.wi.phase == WiPhase::End {
                    self.ui.wi.pointeron = true;
                }
                if self.mode != Mode::Commercial {
                    if e > 2 {
                        self.wi_draw_el(scr);
                        return;
                    }
                    let w = &self.ui.wi.wbs;
                    let last = if w.last == 8 { w.next - 1 } else { w.last };
                    let didsecret = w.didsecret;
                    let next = w.next;
                    for i in 0..=last {
                        self.wi_on_lnode(scr, i, &["wisplat"]);
                    }
                    if didsecret {
                        self.wi_on_lnode(scr, 8, &["wisplat"]);
                    }
                    if self.ui.wi.pointeron {
                        self.wi_on_lnode(scr, next, &["wiurh0", "wiurh1"]);
                    }
                }
                self.wi_draw_el(scr);
            }
        }
    }

    fn wi_draw_single(&mut self, scr: &mut Scr) {
        let lh = 3 * self.patch("winum0").height() / 2;
        self.wi_draw_lf(scr);
        let w = &self.ui.wi;
        let (k, i, s, t, p) = (w.kills[0], w.items[0], w.secret[0], w.time, w.par);
        for (n, (name, v)) in [("wiostk", k), ("wiosti", i), ("wiscrt2", s)].iter().enumerate() {
            let pt = self.patch(name);
            scr.draw_patch(50, 50 + n as i32 * lh, &pt, false);
            self.wi_percent(scr, 270, 50 + n as i32 * lh, *v);
        }
        let tp = self.patch("witime");
        scr.draw_patch(16, 168, &tp, false);
        self.wi_time(scr, 144, 168, t);
        if self.ui.wi.wbs.epsd < 3 {
            let pp = self.patch("wipar");
            scr.draw_patch(176, 168, &pp, false);
            self.wi_time(scr, 304, 168, p);
        }
    }

    fn wi_draw_net(&mut self, scr: &mut Scr) {
        let pw = self.patch("wipcnt").width();
        self.wi_draw_lf(scr);
        let star = self.patch("stfst01");
        let dofrags = self.ui.wi.dofrags;
        let sx = 32 + star.width() / 2 + 32 * (dofrags == 0) as i32;
        let kills = self.patch("wiostk");
        scr.draw_patch(sx + 64 - kills.width(), 50, &kills, false);
        let items = if self.wad.check_num("WIOBJ").is_some() { self.patch("wiobj") } else { self.patch("wiosti") };
        scr.draw_patch(sx + 128 - items.width(), 50, &items, false);
        let sec = self.patch("wiosts");
        scr.draw_patch(sx + 192 - sec.width(), 50, &sec, false);
        if dofrags != 0 {
            let f = self.patch("wifrgs");
            scr.draw_patch(sx + 256 - f.width(), 50, &f, false);
        }
        let mut y = 50 + kills.height();
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let p = self.patch(&format!("stpb{}", i));
            scr.draw_patch(sx - p.width(), y, &p, false);
            if i == self.ui.wi.wbs.pnum {
                scr.draw_patch(sx - p.width(), y, &star, false);
            }
            let w = &self.ui.wi;
            let vals = [w.kills[i], w.items[i], w.secret[i], w.frags[i]];
            let mut x = sx;
            for v in vals.iter().take(3) {
                x += 64;
                self.wi_percent(scr, x - pw, y + 10, *v);
            }
            x += 64;
            if dofrags != 0 {
                self.wi_num(scr, x, y + 10, vals[3], -1);
            }
            y += 33;
        }
    }

    fn wi_draw_dm(&mut self, scr: &mut Scr) {
        self.wi_draw_lf(scr);
        let t = self.patch("wimstt");
        scr.draw_patch(269 - t.width() / 2, 45, &t, false);
        let k = self.patch("wikilrs");
        scr.draw_patch(10, 100, &k, false);
        let v = self.patch("wivctms");
        scr.draw_patch(5, 50, &v, false);
        let me = self.ui.wi.wbs.pnum;
        for i in 0..4 {
            let x = 82 + 40 * i as i32;
            let y = 68 + 33 * i as i32;
            if self.playeringame[i] {
                let p = self.patch(&format!("stpb{}", i));
                scr.draw_patch(x - p.width() / 2, 35, &p, false);
                scr.draw_patch(42 - p.width() / 2, y, &p, false);
                if i == me {
                    let d = self.patch("stfdead0");
                    scr.draw_patch(x - p.width() / 2, 35, &d, false);
                    let s = self.patch("stfst01");
                    scr.draw_patch(42 - p.width() / 2, y, &s, false);
                }
            }
        }
        let fw = self.patch("winum0").width();
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let y = 68 + 33 * i as i32;
            for j in 0..4 {
                if self.playeringame[j] {
                    let v = self.ui.wi.dm_frags[i][j];
                    self.wi_num(scr, 82 + 40 * j as i32 + fw, y + 10, v, 2);
                }
            }
            let t = self.ui.wi.dm_totals[i];
            self.wi_num(scr, 269 + fw, y + 10, t, 2);
        }
    }
}

fn frag_sum(w: &WbStart, pig: &[bool; 4], i: usize) -> i32 {
    let mut f = 0;
    for p in 0..4 {
        if pig[p] && p != i {
            f += w.plyr[i].frags[p];
        }
    }
    f - w.plyr[i].frags[i]
}
